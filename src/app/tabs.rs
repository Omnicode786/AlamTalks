//! Optional conversation tabs own parked views, never additional backends.

use super::conversation_windows::ConversationWindow;
use super::*;
use crate::workspace::{ConversationKey, ConversationTab, WindowPlacement};

pub(crate) struct TabItem {
    pub key: ConversationKey,
    pub title: String,
    pub pinned: bool,
    pub selected: bool,
    pub detached: bool,
    pub unread: u32,
}

impl App {
    pub(super) fn prepare_tab_selection(&mut self, chat: &str) {
        if !self.settings.tabbed_conversations || self.is_detached_conversation() {
            return;
        }
        if self.open_chat.as_deref().is_some_and(|open| open != chat) {
            self.park_current_tab();
        }
        let key = ConversationKey {
            account: self.account().id.as_str().into(),
            chat: chat.into(),
        };
        if !self
            .conversation_windows
            .tabs
            .iter()
            .any(|tab| tab.key == key)
        {
            self.conversation_windows
                .tabs
                .push(ConversationTab { key, pinned: false });
            self.conversation_windows.dirty = true;
        }
    }

    pub(super) fn park_current_tab(&mut self) {
        if !self.settings.tabbed_conversations || self.is_detached_conversation() {
            return;
        }
        let Some(chat) = self.open_chat.clone() else {
            return;
        };
        let key = ConversationKey {
            account: self.account().id.as_str().into(),
            chat: chat.clone(),
        };
        if !self
            .conversation_windows
            .tabs
            .iter()
            .any(|tab| tab.key == key)
        {
            self.conversation_windows.tabs.push(ConversationTab {
                key: key.clone(),
                pinned: false,
            });
        }
        self.flush_open_draft();
        self.clear_receipt_subscription();
        self.stop_composing(&chat);
        self.player.stop();
        self.video.stop();
        self.recording = None;
        self.camera = None;
        let priority = self.open_draft_priority;
        let mut state = conversation_state::ConversationUiState::new(self.waker.clone());
        state.swap_with(self);
        state.window_focused = false;
        self.accounts[self.active].open_chat = None;
        self.conversation_windows.windows.insert(
            key.clone(),
            ConversationWindow {
                state,
                placement: WindowPlacement::default(),
                parked_tab: true,
                opened: true,
                draft_priority: priority,
                graphics_attached: false,
            },
        );
        self.conversation_windows
            .index
            .entry(key.account.clone())
            .or_default()
            .insert(chat, key);
        self.conversation_windows.dirty = true;
    }

    pub(crate) fn conversation_tabs(&self) -> Vec<TabItem> {
        self.conversation_windows
            .tabs
            .iter()
            .filter_map(|tab| {
                let account = self
                    .accounts
                    .iter()
                    .find(|account| account.id.as_str() == tab.key.account)?;
                let chat = account.chats.iter().find(|chat| chat.id == tab.key.chat)?;
                // Locked names are absent outside their authenticated folder.
                if chat.locked && !(account.id == self.account().id && self.locked_folder_open()) {
                    return None;
                }
                let selected = account.id == self.account().id
                    && self.open_chat.as_deref() == Some(&tab.key.chat);
                Some(TabItem {
                    key: tab.key.clone(),
                    title: chat.name.clone(),
                    pinned: tab.pinned,
                    selected,
                    detached: self
                        .conversation_windows
                        .windows
                        .get(&tab.key)
                        .is_some_and(|window| !window.parked_tab),
                    unread: chat.unread,
                })
            })
            .collect()
    }

    pub(super) fn close_conversation_tab(&mut self, key: &ConversationKey) {
        let Some(index) = self
            .conversation_windows
            .tabs
            .iter()
            .position(|tab| &tab.key == key)
        else {
            return;
        };
        if self.conversation_windows.tabs[index].pinned {
            return;
        }
        self.conversation_windows.tabs.remove(index);
        let selected = self.account().id.as_str() == key.account
            && self.open_chat.as_deref() == Some(&key.chat);
        if selected {
            self.close_open_chat();
        } else {
            self.close_conversation_window(key);
        }
        self.conversation_windows.dirty = true;
        if selected
            && let Some(next) = self
                .conversation_windows
                .tabs
                .get(index.min(self.conversation_windows.tabs.len().saturating_sub(1)))
                .cloned()
        {
            self.switch_account(&AccountId(next.key.account));
            self.open_chat(next.key.chat);
        }
    }

    pub(super) fn pin_conversation_tab(&mut self, key: &ConversationKey, pinned: bool) {
        if let Some(tab) = self
            .conversation_windows
            .tabs
            .iter_mut()
            .find(|tab| &tab.key == key)
        {
            tab.pinned = pinned;
            self.conversation_windows.dirty = true;
        }
    }

    pub(super) fn move_conversation_tab(&mut self, key: &ConversationKey, delta: isize) {
        if let Some(index) = self
            .conversation_windows
            .tabs
            .iter()
            .position(|tab| &tab.key == key)
        {
            let target = index
                .saturating_add_signed(delta)
                .min(self.conversation_windows.tabs.len() - 1);
            let tab = self.conversation_windows.tabs.remove(index);
            self.conversation_windows.tabs.insert(target, tab);
            self.conversation_windows.dirty = true;
        }
    }

    pub(crate) fn adjacent_conversation_tab(&self, step: isize) -> Option<ConversationKey> {
        let tabs = &self.conversation_windows.tabs;
        if tabs.is_empty() {
            return None;
        }
        let current = tabs
            .iter()
            .position(|tab| {
                tab.key.account == self.account().id.as_str()
                    && self.open_chat.as_deref() == Some(&tab.key.chat)
            })
            .unwrap_or(0);
        let next = (current as isize + step).rem_euclid(tabs.len() as isize) as usize;
        Some(tabs[next].key.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmarking_never_sends_a_whatsapp_star_and_does_not_duplicate_entries() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(AppDirs::under(root.path()), Settings::default());
        app.backend.record_demo_commands();
        let ctx = egui::Context::default();
        for _ in 0..2 {
            app.apply(
                Action::SetLocalBookmark {
                    chat: "fixture".into(),
                    message: "m1".into(),
                    saved: true,
                },
                &ctx,
            );
        }
        assert_eq!(
            app.account().settings.local_bookmarks,
            vec![("fixture".into(), "m1".into())]
        );
        assert!(app.backend.take_demo_commands().is_empty());
        app.apply(
            Action::SetLocalBookmark {
                chat: "fixture".into(),
                message: "m1".into(),
                saved: false,
            },
            &ctx,
        );
        assert!(app.account().settings.local_bookmarks.is_empty());
    }

    #[test]
    fn tabs_preserve_full_composer_ownership_and_pinned_tabs_require_unpinning() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(AppDirs::under(root.path()), Settings::default());
        app.settings.tabbed_conversations = true;
        let ctx = egui::Context::default();
        for name in ["a", "b"] {
            app.chats.push(Chat::new(name.into(), name.into()));
        }
        app.apply(Action::OpenChat("a".into()), &ctx);
        app.composer = "draft a".into();
        app.reply_to = Some("quoted-a".to_owned().into());
        app.scroll_anchor = Some("anchor-a".into());
        app.apply(Action::OpenChat("b".into()), &ctx);
        app.composer = "draft b".into();
        app.apply(Action::OpenChat("a".into()), &ctx);
        assert_eq!(app.composer, "draft a");
        assert_eq!(app.reply_to, Some("quoted-a".to_owned().into()));
        assert_eq!(app.scroll_anchor.as_deref(), Some("anchor-a"));
        let key = app.conversation_tabs()[0].key.clone();
        app.pin_conversation_tab(&key, true);
        app.close_conversation_tab(&key);
        assert_eq!(app.open_chat.as_deref(), Some("a"));
        app.pin_conversation_tab(&key, false);
        app.close_conversation_tab(&key);
        assert_eq!(app.open_chat.as_deref(), Some("b"));
        assert_eq!(app.composer, "draft b");
        assert_eq!(app.accounts.len(), 1);
    }
}

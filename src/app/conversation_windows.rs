//! Native conversation windows over the application's existing account engines.

use super::*;
use crate::workspace::{ConversationKey, ConversationTab, WindowPlacement, Workspace};
use std::collections::BTreeMap;

fn capture_geometry(ctx: &egui::Context, placement: &mut WindowPlacement) -> bool {
    // Context accessors take the same non-reentrant lock as input(). Read
    // zoom before borrowing input or the first native child frame deadlocks.
    let zoom = ctx.zoom_factor();
    let (size, position) = ctx.input(|input| {
        let viewport = input.viewport();
        (
            viewport
                .inner_rect
                .map(|inner| [inner.width() * zoom, inner.height() * zoom]),
            viewport
                .outer_rect
                .map(|outer| [outer.min.x * zoom, outer.min.y * zoom]),
        )
    });
    let mut changed = false;
    if let Some(size) = size
        && placement.size != Some(size)
    {
        placement.size = Some(size);
        changed = true;
    }
    if let Some(position) = position
        && placement.position != Some(position)
    {
        placement.position = Some(position);
        changed = true;
    }
    changed
}

pub(super) struct ConversationWindow {
    pub(super) state: conversation_state::ConversationUiState,
    pub(super) placement: WindowPlacement,
    pub(super) parked_tab: bool,
    pub(super) opened: bool,
    pub(super) draft_priority: bool,
    pub(super) graphics_attached: bool,
}

impl ConversationWindow {
    pub(super) fn viewport(key: &ConversationKey) -> egui::ViewportId {
        egui::ViewportId::from_hash_of(("alamtalk-chat", &key.account, &key.chat))
    }
}

#[derive(Default)]
pub(super) struct Runtime {
    pub(super) windows: BTreeMap<ConversationKey, ConversationWindow>,
    pub(super) tabs: Vec<ConversationTab>,
    pub(super) split: Option<crate::workspace::SplitLayout>,
    pub(super) split_regions: Vec<(egui::ViewportId, egui::Rect)>,
    pub(super) index: HashMap<String, HashMap<String, ConversationKey>>,
    pub(super) context: Option<ConversationKey>,
    pub(super) pending_main: Vec<(AccountId, Action)>,
    pub(super) closing: Vec<ConversationKey>,
    pub(super) closed_viewports: Vec<egui::ViewportId>,
    pub(super) focus: Vec<egui::ViewportId>,
    pub(super) pin_requests: Vec<ConversationKey>,
    pub(super) dirty: bool,
    pub(super) workspace_failed: bool,
    last_save: Option<Instant>,
    main_focused: bool,
    main_account: Option<AccountId>,
}

impl App {
    pub(crate) fn is_detached_conversation(&self) -> bool {
        self.conversation_windows.context.is_some()
    }

    fn conversation_key(&self, chat: &str) -> ConversationKey {
        ConversationKey {
            account: self.account().id.as_str().to_owned(),
            chat: chat.to_owned(),
        }
    }

    pub(super) fn detach_conversation(&mut self, chat: ChatId) {
        if self.app_lock.is_locked()
            || self.chat(&chat).is_none()
            || self
                .chat(&chat)
                .is_some_and(|row| self.is_community_parent(row))
            || self.chat(&chat).is_some_and(|row| row.locked) && !self.locked_folder_open()
        {
            return;
        }
        let key = self.conversation_key(&chat);
        if let Some(window) = self.conversation_windows.windows.get_mut(&key) {
            window.parked_tab = false;
            self.conversation_windows.dirty = true;
            self.conversation_windows
                .focus
                .push(ConversationWindow::viewport(&key));
            return;
        }
        let mut state = conversation_state::ConversationUiState::new(self.waker.clone());
        let opened = self.open_chat.as_deref() == Some(chat.as_str());
        let draft_priority = self.open_draft_priority;
        if opened {
            self.clear_receipt_subscription();
            self.flush_open_draft();
            state.swap_with(self);
            self.accounts[self.active].open_chat = None;
            self.accounts[self.active].settings.last_chat = None;
            self.accounts[self.active].settings_dirty = true;
            self.page = Page::Chats;
            self.sidebar_visible = true;
        }
        state.window_focused = false;
        self.conversation_windows.windows.insert(
            key.clone(),
            ConversationWindow {
                state,
                placement: WindowPlacement::default(),
                parked_tab: false,
                opened,
                draft_priority,
                graphics_attached: false,
            },
        );
        self.conversation_windows
            .index
            .entry(key.account.clone())
            .or_default()
            .insert(key.chat.clone(), key.clone());
        self.conversation_windows
            .focus
            .push(ConversationWindow::viewport(&key));
        self.conversation_windows.dirty = true;
        self.waker.wake();
    }

    /// Temporarily lend the existing renderer one window's state. The account
    /// and backend stay in their original allocations for the entire operation.
    pub(super) fn with_conversation_window<R>(
        &mut self,
        key: &ConversationKey,
        draw: impl FnOnce(&mut App, &mut ConversationWindow) -> R,
    ) -> Option<R> {
        let mut window = self.conversation_windows.windows.remove(key)?;
        let Some(index) = self
            .accounts
            .iter()
            .position(|account| account.id.as_str() == key.account)
        else {
            self.forget_conversation_window(key);
            return None;
        };
        let previous_active = self.active;
        let previous_context = self.conversation_windows.context.replace(key.clone());
        let previous_open = self.accounts[index].open_chat.clone();
        let previous_priority = self.accounts[index].open_draft_priority;
        let previous_last = self.accounts[index].settings.last_chat.clone();
        let previous_legacy_last = self.settings.last_chat.clone();
        self.active = index;
        window.state.swap_with(self);
        self.accounts[index].open_chat = Some(key.chat.clone());
        self.accounts[index].open_draft_priority = window.draft_priority;
        let _widget_ids = crate::ui::ids::enter(ConversationWindow::viewport(key));
        if !window.opened {
            self.open_draft_priority = self.parked_draft(&key.chat);
            self.composer = self.drafts.remove(&key.chat).unwrap_or_default();
            self.composer_mentions = self.draft_mentions.remove(&key.chat).unwrap_or_default();
            let attachments = self.attachment_drafts.remove(&key.chat).unwrap_or_default();
            self.pending = attachments.pending;
            self.pending_view_once = attachments.view_once;
            self.reply_to = attachments.quoting;
            self.ensure_loaded(&key.chat);
            self.backend.send(Command::LoadPins(key.chat.clone()));
            window.opened = true;
        }
        self.page = Page::Chats;
        self.sidebar_visible = false;
        let result = draw(self, &mut window);
        window.draft_priority = self.open_draft_priority;
        window.state.swap_with(self);
        self.accounts[index].open_chat = previous_open;
        self.accounts[index].open_draft_priority = previous_priority;
        self.accounts[index].settings.last_chat = previous_last;
        self.settings.last_chat = previous_legacy_last;
        self.active = previous_active;
        self.conversation_windows.context = previous_context;
        self.conversation_windows
            .windows
            .insert(key.clone(), window);
        Some(result)
    }

    pub(super) fn return_conversation_to_main(&mut self, chat: &str) -> bool {
        let key = self.conversation_key(chat);
        if self
            .conversation_windows
            .split
            .as_ref()
            .is_some_and(|split| split.key == key)
        {
            self.conversation_windows.split = None;
            self.conversation_windows.split_regions.clear();
        }
        if self
            .conversation_windows
            .windows
            .get(&key)
            .is_some_and(|window| !window.opened)
        {
            self.with_conversation_window(&key, |_, _| {});
        }
        let Some(mut window) = self.conversation_windows.windows.remove(&key) else {
            return false;
        };
        if let Some(index) = self.conversation_windows.index.get_mut(&key.account) {
            index.remove(&key.chat);
        }
        self.close_open_chat();
        window.state.swap_with(self);
        self.accounts[self.active].open_chat = Some(chat.to_owned());
        self.accounts[self.active].open_draft_priority = window.draft_priority;
        self.accounts[self.active].settings.last_chat = Some(chat.to_owned());
        self.accounts[self.active].settings_dirty = true;
        self.page = Page::Chats;
        self.sidebar_visible = true;
        self.focus_composer = true;
        self.conversation_windows
            .closed_viewports
            .push(ConversationWindow::viewport(&key));
        self.conversation_windows.dirty = true;
        self.waker.wake();
        true
    }

    pub(super) fn defer_detached_navigation(&mut self, action: &Action) -> bool {
        let Some(key) = self.conversation_windows.context.as_ref() else {
            return false;
        };
        if let Action::ReplyPrivately { chat, message } = action {
            self.conversation_windows.pending_main.push((
                self.account().id.clone(),
                Action::ReplyPrivatelyInMain {
                    chat: chat.clone(),
                    message: message.clone(),
                },
            ));
            return true;
        }
        let defer = match action {
            Action::OpenChat(chat)
            | Action::OpenMessage { chat, .. }
            | Action::PrefillComposer { chat, .. } => chat != &key.chat,
            Action::Open(_)
            | Action::SwitchAccount(_)
            | Action::StartChat { .. }
            | Action::NavigateBack
            | Action::NavigateForward
            | Action::SplitConversation(_, _)
            | Action::CloseSplit
            | Action::SetSplitAxis(_)
            | Action::OpenConversationTab(_)
            | Action::CloseConversationTab(_)
            | Action::SetConversationTabPinned(_, _)
            | Action::MoveConversationTab(_, _)
            | Action::ReturnConversationToMain(_)
            | Action::Quit
            | Action::HideWindow
            | Action::ShowWindow => true,
            Action::CloseChat | Action::CloseWindow => {
                self.conversation_windows.closing.push(key.clone());
                return true;
            }
            _ => false,
        };
        if defer {
            self.conversation_windows
                .pending_main
                .push((self.account().id.clone(), action.clone()));
        }
        defer
    }

    fn forget_conversation_window(&mut self, key: &ConversationKey) {
        self.conversation_windows.windows.remove(key);
        if let Some(index) = self.conversation_windows.index.get_mut(&key.account) {
            index.remove(&key.chat);
        }
        self.conversation_windows
            .closed_viewports
            .push(ConversationWindow::viewport(key));
        self.conversation_windows.dirty = true;
    }

    pub(super) fn close_conversation_window(&mut self, key: &ConversationKey) {
        let save = self
            .conversation_windows
            .windows
            .get(key)
            .is_some_and(|window| window.opened)
            && self.accounts.iter().any(|account| {
                account.id.as_str() == key.account
                    && account.chats.iter().any(|chat| chat.id == key.chat)
            });
        if save
            && self
                .conversation_windows
                .tabs
                .iter()
                .any(|tab| &tab.key == key)
        {
            self.with_conversation_window(key, |app, window| {
                app.flush_open_draft();
                app.stop_composing(&key.chat);
                app.player.stop();
                app.video.stop();
                app.recording = None;
                app.camera = None;
                app.window_focused = false;
                window.parked_tab = true;
                window.graphics_attached = false;
            });
            self.conversation_windows
                .closed_viewports
                .push(ConversationWindow::viewport(key));
            self.conversation_windows.dirty = true;
            return;
        }
        if !save {
            self.conversation_windows.tabs.retain(|tab| &tab.key != key);
        }
        if save {
            self.with_conversation_window(key, |app, _window| {
                app.flush_open_draft();
                app.close_open_chat();
            });
        }
        self.forget_conversation_window(key);
    }

    pub(super) fn remove_account_windows(&mut self, account: &AccountId) {
        let keys: Vec<_> = self
            .conversation_windows
            .windows
            .keys()
            .filter(|key| key.account == account.as_str())
            .cloned()
            .collect();
        for key in keys {
            self.forget_conversation_window(&key);
        }
        self.conversation_windows.index.remove(account.as_str());
        self.conversation_windows
            .tabs
            .retain(|tab| tab.key.account != account.as_str());
    }

    pub(super) fn secure_detached_windows(&mut self) {
        self.flush_detached_drafts();
        for window in self.conversation_windows.windows.values_mut() {
            window.state.window_focused = false;
            window.state.announcer.forget_private();
            window.state.recording = None;
            window.state.camera = None;
            window.state.camera_texture = None;
            window.state.player.stop();
            window.state.video.stop();
            window.state.voice_chat = None;
            window.state.voice_wanted = None;
            window.state.video_wanted = None;
            window.state.dropping = false;
            window
                .state
                .copy_rows
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clear();
        }
    }

    pub(crate) fn render_conversation_windows(&mut self, ctx: &egui::Context) {
        if self.is_detached_conversation() || ctx.embed_viewports() {
            return;
        }
        let keys: Vec<_> = self
            .conversation_windows
            .windows
            .iter()
            .filter(|(_, window)| !window.parked_tab)
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            let Some(window) = self.conversation_windows.windows.get_mut(&key) else {
                continue;
            };
            #[cfg(all(windows, not(test)))]
            if !window.graphics_attached {
                let scale =
                    ctx.input(|input| input.viewport().native_pixels_per_point.unwrap_or(1.0));
                window.placement.recover_on_windows(scale);
            }
            let placement = window.placement.clone();
            let title = if self.app_lock.is_locked() {
                "Alam Talk | Locked".to_owned()
            } else {
                self.accounts
                    .iter()
                    .find(|a| a.id.as_str() == key.account)
                    .filter(|a| !matches!(a.link, LinkStatus::LoggedOut))
                    .and_then(|a| a.chats.iter().find(|c| c.id == key.chat))
                    .map(|c| format!("{} | Alam Talk", c.name))
                    .unwrap_or_else(|| "Alam Talk".to_owned())
            };
            let level = if placement.always_on_top {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            let mut builder = egui::ViewportBuilder::default()
                .with_title(title)
                .with_inner_size(placement.size.unwrap_or([520.0, 700.0]))
                .with_min_inner_size([320.0, 360.0])
                .with_window_level(level)
                .with_active(false)
                .with_decorations(!self.settings.custom_titlebar);
            if let Some(position) = placement.position {
                builder = builder.with_position(position);
            }
            ctx.show_viewport_immediate(
                ConversationWindow::viewport(&key),
                builder,
                |ui, _class| {
                    let child_ctx = ui.ctx().clone();
                    let mut close = false;
                    self.with_conversation_window(&key, |app, window| {
                        if child_ctx.input(|i| i.viewport().close_requested()) {
                            close = true;
                            return;
                        }
                        if !window.graphics_attached {
                            app.video.attach(&child_ctx);
                            window.graphics_attached = true;
                        }
                        egui::Panel::top("detached-window-toolbar").show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .checkbox(&mut window.placement.always_on_top, "Always on top")
                                    .changed()
                                {
                                    app.conversation_windows.dirty = true;
                                    child_ctx.send_viewport_cmd(
                                        egui::ViewportCommand::WindowLevel(
                                            if window.placement.always_on_top {
                                                egui::WindowLevel::AlwaysOnTop
                                            } else {
                                                egui::WindowLevel::Normal
                                            },
                                        ),
                                    );
                                }
                                if ui
                                    .checkbox(&mut window.placement.compact, "Compact")
                                    .changed()
                                {
                                    let size = if window.placement.compact {
                                        egui::vec2(360.0, 480.0)
                                    } else {
                                        egui::vec2(520.0, 700.0)
                                    };
                                    child_ctx
                                        .send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                                    app.conversation_windows.dirty = true;
                                }
                                let dock = ui.add(
                                    egui::Button::new("Drag to dock").sense(egui::Sense::drag()),
                                );
                                dock.dnd_set_drag_payload(key.clone());
                                if ui.button("Return to main window").clicked() {
                                    app.actions
                                        .push(Action::ReturnConversationToMain(key.chat.clone()));
                                }
                            });
                        });
                        app.frame_ui(ui);
                        if let Some(index) = app
                            .conversation_windows
                            .pin_requests
                            .iter()
                            .position(|request| request == &key)
                        {
                            app.conversation_windows.pin_requests.remove(index);
                            window.placement.always_on_top = !window.placement.always_on_top;
                            app.conversation_windows.dirty = true;
                            child_ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                                if window.placement.always_on_top {
                                    egui::WindowLevel::AlwaysOnTop
                                } else {
                                    egui::WindowLevel::Normal
                                },
                            ));
                        }

                        if capture_geometry(&child_ctx, &mut window.placement) {
                            app.conversation_windows.dirty = true;
                        }
                    });
                    if close {
                        self.conversation_windows.closing.push(key.clone());
                    }
                },
            );
        }
        for key in std::mem::take(&mut self.conversation_windows.closing) {
            self.close_conversation_window(&key);
        }
        for (account, action) in std::mem::take(&mut self.conversation_windows.pending_main) {
            if self.main_native_hidden
                && matches!(
                    action,
                    Action::OpenChat(_)
                        | Action::OpenMessage { .. }
                        | Action::ReturnConversationToMain(_)
                )
            {
                self.main_native_hidden = false;
                ctx.send_viewport_cmd_to(
                    egui::ViewportId::ROOT,
                    egui::ViewportCommand::Visible(true),
                );
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
            }
            self.switch_account(&account);
            self.apply(action, ctx);
        }
        for viewport in std::mem::take(&mut self.conversation_windows.closed_viewports) {
            ctx.send_viewport_cmd_to(viewport, egui::ViewportCommand::Close);
            crate::transcript::unregister_rows(ctx, viewport);
            crate::ui::conversation::unregister_selection_view(ctx, viewport);
        }
        for viewport in std::mem::take(&mut self.conversation_windows.focus) {
            ctx.send_viewport_cmd_to(viewport, egui::ViewportCommand::Focus);
        }
        self.save_conversation_windows(Some(ctx));
    }
}

impl App {
    pub(super) fn restore_conversation_windows(&mut self) {
        let path = self.dirs.workspace_file();
        let saved = match Workspace::load(&path) {
            Ok(saved) => saved,
            Err(_) => {
                self.conversation_windows.workspace_failed = true;
                log::warn!("Workspace layout could not be restored; its file was preserved");
                return;
            }
        };
        self.conversation_windows.tabs = saved
            .tabs
            .iter()
            .filter(|tab| {
                self.accounts
                    .iter()
                    .any(|account| account.id.as_str() == tab.key.account)
            })
            .cloned()
            .collect();
        for (key, metadata) in saved.detached() {
            if metadata.parked_tab
                && self.accounts.iter().any(|account| {
                    account.id.as_str() == key.account
                        && account.open_chat.as_deref() == Some(key.chat.as_str())
                })
            {
                continue;
            }
            let Some(index) = self
                .accounts
                .iter()
                .position(|a| a.id.as_str() == key.account)
            else {
                continue;
            };
            self.conversation_windows
                .index
                .entry(key.account.clone())
                .or_default()
                .insert(key.chat.clone(), key.clone());
            if self.accounts[index].open_chat.as_deref() == Some(key.chat.as_str()) {
                self.accounts[index].open_chat = None;
                self.accounts[index].settings.last_chat = None;
                self.accounts[index].settings_dirty = true;
            }
            self.conversation_windows.windows.insert(
                key.clone(),
                ConversationWindow {
                    state: conversation_state::ConversationUiState::new(self.waker.clone()),
                    placement: metadata.placement.clone(),
                    parked_tab: metadata.parked_tab,
                    opened: false,
                    draft_priority: false,
                    graphics_attached: false,
                },
            );
        }
        self.conversation_windows.split = saved
            .split
            .filter(|split| self.conversation_windows.windows.contains_key(&split.key));
    }

    pub(super) fn save_conversation_windows(&mut self, ctx: Option<&egui::Context>) {
        if !self.conversation_windows.dirty || self.conversation_windows.workspace_failed {
            return;
        }
        if let (Some(ctx), Some(saved)) = (ctx, self.conversation_windows.last_save) {
            let remaining = Duration::from_secs(1).saturating_sub(saved.elapsed());
            if !remaining.is_zero() {
                ctx.request_repaint_after(remaining);
                return;
            }
        }
        let mut workspace = Workspace::default();
        workspace.tabs = self.conversation_windows.tabs.clone();
        workspace.split = self.conversation_windows.split.clone();
        for (key, window) in &self.conversation_windows.windows {
            let metadata = workspace.detach(key.clone());
            metadata.placement = window.placement.clone();
            metadata.parked_tab = window.parked_tab;
        }
        self.conversation_windows.last_save = Some(Instant::now());
        self.conversation_windows.dirty = false;
        if workspace.save(&self.dirs.workspace_file()).is_err() {
            log::warn!("Workspace layout could not be saved; the previous layout was preserved");
        }
    }

    pub(super) fn flush_detached_drafts(&mut self) {
        let keys: Vec<_> = self.conversation_windows.windows.keys().cloned().collect();
        for key in keys {
            self.with_conversation_window(&key, |app, _window| app.flush_open_draft());
        }
        self.save_conversation_windows(None);
    }

    pub(super) fn detached_windows_gone(&mut self) {
        self.flush_detached_drafts();
        self.conversation_windows.main_focused = false;
        for window in self.conversation_windows.windows.values_mut() {
            window.state.window_focused = false;
            window.state.recording = None;
            window.state.camera = None;
            window.state.camera_texture = None;
            window.state.picture_texture = None;
            window.state.image_preview = None;
            window.state.player.stop();
            window.state.video.stop();
            window.state.media_hold = None;
            window.state.voice_wanted = None;
            window.graphics_attached = false;
        }
    }
}

impl App {
    /// Route a backend update to its existing conversation owner. Shared
    /// account state is reduced exactly once, using the same backend event.
    pub(super) fn route_conversation_event(&mut self, event: Event) -> Result<(), Box<Event>> {
        let chat = match &event {
            Event::Incoming { chat, .. }
            | Event::Messages { chat, .. }
            | Event::HistoryUnavailable { chat, .. }
            | Event::ChatHits { chat, .. }
            | Event::ChatMedia { chat, .. }
            | Event::Stars { chat, .. }
            | Event::StarChanged { chat, .. }
            | Event::Pins { chat, .. }
            | Event::PinChanged { chat, .. }
            | Event::InteractiveReplyState { chat, .. }
            | Event::PollCreated { chat, .. }
            | Event::PollVoted { chat, .. }
            | Event::Picked { chat, .. }
            | Event::Typing { chat, .. }
            | Event::Media { chat, .. }
            | Event::DownloadProgress { chat, .. }
            | Event::DownloadCancelled { chat, .. }
            | Event::UploadProgress { chat, .. }
            | Event::Motion { chat, .. }
            | Event::OlderFetched { chat, .. }
            | Event::ChatSoundPicked { chat, .. }
            | Event::GroupInviteLink { chat, .. }
            | Event::GroupMembersAdded { chat, .. }
            | Event::GroupPermissionSaved { chat, .. }
            | Event::GroupMemberChanged { chat, .. }
            | Event::MessageDeleted { chat, .. }
            | Event::ChatRemoved { chat }
            | Event::ChatCleared { chat, .. } => Some(chat.as_str()),
            Event::ChatSharedChanged(chat) => Some(chat.as_str()),
            Event::MessageUpdated(message) => Some(message.chat.as_str()),
            Event::ChatUpdated(chat) => Some(chat.id.as_str()),
            Event::Receipts(receipts) => Some(receipts.chat.as_str()),
            _ => None,
        };
        let key = chat
            .map(|chat| self.conversation_key(chat))
            .filter(|key| self.conversation_windows.windows.contains_key(key))
            .or_else(|| match &event {
                Event::ChatShared { request, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && window.state.info_media_pending
                            && window.state.info_media_request == *request
                    })
                    .map(|(key, _)| key.clone()),
                Event::ContactReady { request, .. } | Event::ContactFailed { request, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && window.state.new_contact_request == Some(*request)
                    })
                    .map(|(key, _)| key.clone()),
                Event::GroupCreated { request, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && window.state.new_group_request == Some(*request)
                    })
                    .map(|(key, _)| key.clone()),
                Event::PictureInspected { target, .. }
                | Event::PictureEdited { target, .. }
                | Event::PicturePreviewReady { target, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && (window.state.pending.iter().any(|item| item.id == *target)
                                || window.state.picture_inspecting == Some(*target)
                                || window.state.picture_applying.contains_key(target))
                    })
                    .map(|(key, _)| key.clone()),
                Event::StickerPicture { request, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && window.state.sticker_picture_request == Some(*request)
                    })
                    .map(|(key, _)| key.clone()),
                Event::Gifs { request, .. } => self
                    .conversation_windows
                    .windows
                    .iter()
                    .find(|(key, window)| {
                        key.account == self.account().id.as_str()
                            && window.state.gif_pending
                            && window.state.gif_request == *request
                    })
                    .map(|(key, _)| key.clone()),
                _ => None,
            });
        let Some(key) = key else {
            return Err(Box::new(event));
        };
        let removed = matches!(event, Event::ChatRemoved { .. });
        self.with_conversation_window(&key, |app, _window| {
            let hidden = app.events_hidden;
            app.events_hidden = false;
            app.apply_backend_event(event, true);
            app.events_hidden = hidden;
        });
        if removed {
            self.conversation_windows.closing.push(key);
        }
        Ok(())
    }

    pub(super) fn share_detached_link_preview(
        &mut self,
        url: &str,
        preview: &Option<crate::model::ComposedPreview>,
    ) {
        let account = self.account().id.as_str();
        let keys: Vec<_> = self
            .conversation_windows
            .windows
            .keys()
            .filter(|key| key.account == account)
            .cloned()
            .collect();
        for key in keys {
            self.with_conversation_window(&key, |app, _window| {
                let hidden = app.events_hidden;
                app.events_hidden = false;
                app.link_preview_arrived(url.to_owned(), preview.clone());
                app.events_hidden = hidden;
            });
        }
    }

    pub(super) fn restore_detached_draft(&mut self, chat: &str, text: &str) -> bool {
        let key = self.conversation_key(chat);
        let Some(window) = self.conversation_windows.windows.get_mut(&key) else {
            return false;
        };
        if !window.opened {
            return false;
        }
        if window.state.editing.is_none() && window.state.composer.is_empty() {
            if window.state.pending.is_empty() {
                window.draft_priority = !text.trim().is_empty();
            }
            window.state.composer = text.to_owned();
        }
        true
    }

    pub(super) fn next_view_request(&mut self) -> u64 {
        self.ui_request_sequence = self.ui_request_sequence.wrapping_add(1);
        self.ui_request_sequence
    }
}

impl App {
    pub(super) fn detached_conversation_state(
        &self,
        chat: &str,
    ) -> Option<&conversation_state::ConversationUiState> {
        let key = self
            .conversation_windows
            .index
            .get(self.account().id.as_str())?
            .get(chat)?;
        Some(&self.conversation_windows.windows.get(key)?.state)
    }

    pub(super) fn detached_draft_priority(&self, chat: &str) -> Option<bool> {
        let key = self
            .conversation_windows
            .index
            .get(self.account().id.as_str())?
            .get(chat)?;
        Some(self.conversation_windows.windows.get(key)?.draft_priority)
    }
}

impl App {
    pub(super) fn refresh_conversation_focus(&mut self, ctx: &egui::Context) {
        if self.conversation_windows.windows.is_empty() {
            return;
        }
        let locked = self.app_lock.is_locked();
        self.conversation_windows.main_account = Some(self.account().id.clone());
        self.conversation_windows.main_focused = !locked
            && !self.window_hidden
            && ctx.input(|input| input.viewport().focused.unwrap_or(false));
        let split = self
            .has_split()
            .then(|| {
                self.conversation_windows
                    .split
                    .as_ref()
                    .map(|split| split.key.clone())
            })
            .flatten();
        for (key, window) in &mut self.conversation_windows.windows {
            let viewport = ConversationWindow::viewport(key);
            if split.as_ref() == Some(key) {
                window.state.window_focused = !locked
                    && ctx.input(|input| input.viewport().focused.unwrap_or(false))
                    && crate::ui::ids::active(ctx) == viewport;
                continue;
            }
            window.state.window_focused = !window.parked_tab
                && !locked
                && !self.window_hidden
                && ctx.input(|input| {
                    input
                        .raw
                        .viewports
                        .get(&viewport)
                        .and_then(|view| view.focused)
                        .unwrap_or(false)
                });
        }
    }

    pub(super) fn account_has_focused_conversation(&self, account: &AccountId) -> bool {
        (self.conversation_windows.main_focused
            && self.conversation_windows.main_account.as_ref() == Some(account))
            || self
                .conversation_windows
                .windows
                .iter()
                .any(|(key, window)| key.account == account.as_str() && window.state.window_focused)
            || self
                .conversation_windows
                .context
                .as_ref()
                .is_some_and(|key| key.account == account.as_str() && self.window_focused)
    }

    pub(super) fn has_native_conversation_windows(&self) -> bool {
        self.conversation_windows
            .windows
            .values()
            .any(|window| !window.parked_tab)
    }

    pub(super) fn has_conversation_windows(&self) -> bool {
        self.conversation_windows
            .windows
            .values()
            .any(|window| !window.parked_tab)
            || self.has_split()
            || self.is_detached_conversation()
    }

    pub(super) fn tick_conversation_windows(&mut self, ctx: &egui::Context) {
        let keys: Vec<_> = self
            .conversation_windows
            .windows
            .iter()
            .filter(|(_, window)| window.opened)
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            let split = self.has_split()
                && self
                    .conversation_windows
                    .split
                    .as_ref()
                    .is_some_and(|split| split.key == key);
            self.with_conversation_window(&key, |app, window| {
                if !window.parked_tab || split {
                    app.follow_receipts();
                } else {
                    app.clear_receipt_subscription();
                }
                app.tick_audio(ctx);
                app.tick_video(ctx);
                if app.composing
                    && app
                        .last_keystroke
                        .is_some_and(|last| last.elapsed() > COMPOSING_TIMEOUT)
                {
                    app.stop_composing(&key.chat);
                }
                app.hold_media();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_geometry_capture_does_not_reenter_the_context_lock() {
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let ctx = egui::Context::default();
            ctx.set_zoom_factor(1.5);
            let mut input = egui::RawInput::default();
            let viewport = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
            viewport.inner_rect = Some(egui::Rect::from_min_size(
                egui::pos2(10.0, 20.0),
                egui::vec2(520.0, 700.0),
            ));
            viewport.outer_rect = Some(egui::Rect::from_min_size(
                egui::pos2(8.0, 12.0),
                egui::vec2(524.0, 732.0),
            ));
            let mut placement = WindowPlacement::default();
            let mut output = ctx.run_ui(input, |ui| {
                assert!(capture_geometry(ui.ctx(), &mut placement));
                let zoom = ui.ctx().zoom_factor();
                let viewport = ui.ctx().input(|input| input.viewport().clone());
                let inner = viewport.inner_rect.unwrap();
                let outer = viewport.outer_rect.unwrap();
                assert_eq!(
                    placement.size,
                    Some([inner.width() * zoom, inner.height() * zoom])
                );
                assert_eq!(
                    placement.position,
                    Some([outer.min.x * zoom, outer.min.y * zoom])
                );
                assert!(!capture_geometry(ui.ctx(), &mut placement));
            });
            output.textures_delta.clear();
            sender.send(()).unwrap();
        });
        receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("native geometry capture must complete without a recursive context lock");
    }
}

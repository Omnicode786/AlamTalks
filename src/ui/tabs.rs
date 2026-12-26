//! Compact optional tab strip over the existing conversation workspace.

use crate::app::App;
use crate::model::{AccountId, Action, Page};
use crate::workspace::ConversationKey;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if !app.settings.tabbed_conversations || app.page != Page::Chats {
        return;
    }
    let tabs = app.conversation_tabs();
    if tabs.is_empty() {
        return;
    }
    let strip = egui::Panel::top("alamtalk-conversation-tabs").show(ui, |ui| {
        egui::ScrollArea::horizontal()
            .id_salt("conversation-tabs-scroll")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (index, tab) in tabs.iter().enumerate() {
                        ui.push_id((&tab.key.account, &tab.key.chat), |ui| {
                            let mut title = tab.title.clone();
                            if tab.pinned {
                                title.insert_str(0, "• ");
                            }
                            if tab.detached {
                                title.push_str(" ↗");
                            }
                            if tab.unread > 0 {
                                title.push_str(&format!(" ({})", tab.unread.min(999)));
                            }
                            let response = ui.add(
                                egui::Button::new(title)
                                    .selected(tab.selected)
                                    .sense(egui::Sense::click_and_drag()),
                            );
                            if response.clicked() {
                                app.actions.push(Action::SwitchAccount(AccountId(
                                    tab.key.account.clone(),
                                )));
                                app.actions.push(Action::OpenChat(tab.key.chat.clone()));
                            }
                            response.dnd_set_drag_payload(tab.key.clone());
                            if let Some(source) = response.dnd_release_payload::<ConversationKey>()
                                && let Some(from) = tabs.iter().position(|item| item.key == *source)
                            {
                                app.actions.push(Action::MoveConversationTab(
                                    (*source).clone(),
                                    index as isize - from as isize,
                                ));
                            }
                            response.context_menu(|ui| {
                                if ui
                                    .button(if tab.pinned { "Unpin tab" } else { "Pin tab" })
                                    .clicked()
                                {
                                    app.actions.push(Action::SetConversationTabPinned(
                                        tab.key.clone(),
                                        !tab.pinned,
                                    ));
                                    ui.close();
                                }
                                if ui.button("Open in separate window").clicked() {
                                    app.actions.push(Action::SwitchAccount(AccountId(
                                        tab.key.account.clone(),
                                    )));
                                    app.actions
                                        .push(Action::DetachConversation(tab.key.chat.clone()));
                                    ui.close();
                                }
                                if ui
                                    .add_enabled(!tab.pinned, egui::Button::new("Close tab"))
                                    .clicked()
                                {
                                    app.actions
                                        .push(Action::CloseConversationTab(tab.key.clone()));
                                    ui.close();
                                }
                            });
                            if !tab.pinned
                                && ui.small_button("×").on_hover_text("Close tab").clicked()
                            {
                                app.actions
                                    .push(Action::CloseConversationTab(tab.key.clone()));
                            }
                        });
                    }
                });
            });
    });
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::unique("alamtalk-tab-strip"), strip.response.rect)
    });
    if let Some(key) = strip.response.dnd_release_payload::<ConversationKey>() {
        app.actions
            .push(Action::SwitchAccount(AccountId(key.account.clone())));
        app.actions.push(Action::OpenChat(key.chat.clone()));
    }
}

/// A release outside the tab strip detaches the tab; a native chat dropped
/// over the main workspace docks. Neither operation submits a message.
pub fn finish_drag(app: &mut App, ctx: &egui::Context) {
    if app.is_detached_conversation() || app.app_lock.is_locked() {
        return;
    }
    let Some(payload) = egui::DragAndDrop::payload::<ConversationKey>(ctx) else {
        return;
    };
    if !ctx.input(|input| input.pointer.any_released()) {
        return;
    }
    let strip =
        ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::unique("alamtalk-tab-strip")));
    let point = ctx.input(|input| input.pointer.latest_pos());
    let outside = point
        .zip(strip)
        .is_none_or(|(point, strip)| !strip.contains(point));
    let detached = app
        .conversation_tabs()
        .iter()
        .any(|tab| tab.key == *payload && tab.detached);
    if outside || detached {
        egui::DragAndDrop::take_payload::<ConversationKey>(ctx);
        app.actions
            .push(Action::SwitchAccount(AccountId(payload.account.clone())));
        app.actions.push(if detached {
            Action::OpenChat(payload.chat.clone())
        } else {
            Action::DetachConversation(payload.chat.clone())
        });
    }
}

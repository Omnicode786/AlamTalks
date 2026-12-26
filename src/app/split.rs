//! Two independently owned conversation panes over shared account engines.
use super::conversation_windows::ConversationWindow;
use super::*;
use crate::workspace::{ConversationKey, SplitAxis, SplitLayout};

impl App {
    pub(crate) fn has_split(&self) -> bool {
        self.conversation_windows
            .split
            .as_ref()
            .is_some_and(|split| {
                self.page == Page::Chats
                    && split.key.account == self.account().id.as_str()
                    && self.conversation_windows.windows.contains_key(&split.key)
            })
    }

    pub(super) fn split_conversation(&mut self, chat: ChatId, axis: SplitAxis) {
        if self.app_lock.is_locked()
            || self.open_chat.as_deref() == Some(&chat)
            || self
                .chat(&chat)
                .is_none_or(|chat| !chat.can_send() || chat.locked)
        {
            return;
        }
        self.close_split();
        let key = ConversationKey {
            account: self.account().id.as_str().into(),
            chat: chat.clone(),
        };
        self.detach_conversation(chat);
        if let Some(window) = self.conversation_windows.windows.get_mut(&key) {
            window.parked_tab = true;
            self.conversation_windows
                .closed_viewports
                .push(ConversationWindow::viewport(&key));
            self.conversation_windows
                .focus
                .retain(|id| *id != ConversationWindow::viewport(&key));
            self.conversation_windows.split = Some(SplitLayout {
                key,
                axis,
                ratio: 0.5,
            });
            self.conversation_windows.dirty = true;
        }
    }

    pub(super) fn close_split(&mut self) {
        if let Some(split) = self.conversation_windows.split.take() {
            self.close_conversation_window(&split.key);
            self.conversation_windows.split_regions.clear();
            self.conversation_windows.dirty = true;
        }
    }

    pub(crate) fn view_accepts_input(&self, ctx: &egui::Context) -> bool {
        let view = crate::ui::ids::view(ctx);
        ctx.viewport_id() != egui::ViewportId::ROOT
            || !self.has_split() && !self.is_detached_conversation()
            || crate::ui::ids::active(ctx) == view
    }

    pub(super) fn prepare_split_input(&mut self, ctx: &egui::Context) {
        if !self.has_split() {
            crate::ui::ids::set_active(ctx, ctx.viewport_id());
            return;
        }
        let point = ctx.input(|input| {
            (input.pointer.any_pressed()
                || !input.raw.hovered_files.is_empty()
                || !input.raw.dropped_files.is_empty())
            .then(|| input.pointer.latest_pos())
            .flatten()
        });
        if let Some(point) = point {
            let view = self
                .conversation_windows
                .split_regions
                .iter()
                .find(|(_, rect)| rect.contains(point))
                .map_or(egui::ViewportId::ROOT, |(id, _)| *id);
            crate::ui::ids::set_active(ctx, view);
        }
    }

    pub(crate) fn render_split(&mut self, ui: &mut egui::Ui) {
        let Some(mut split) = self.conversation_windows.split.clone() else {
            return;
        };
        ui.horizontal(|ui| {
            if ui
                .selectable_label(split.axis == SplitAxis::Horizontal, "Side by side")
                .clicked()
            {
                self.actions
                    .push(Action::SetSplitAxis(SplitAxis::Horizontal));
            }
            if ui
                .selectable_label(split.axis == SplitAxis::Vertical, "Stacked")
                .clicked()
            {
                self.actions.push(Action::SetSplitAxis(SplitAxis::Vertical));
            }
            if ui.button("Close split").clicked() {
                self.actions.push(Action::CloseSplit);
            }
        });
        let all = ui.available_rect_before_wrap();
        let horizontal = split.axis == SplitAxis::Horizontal;
        let extent = if horizontal {
            all.width()
        } else {
            all.height()
        };
        let half = extent * split.ratio.clamp(0.25, 0.75);
        let mut first = all;
        let mut second = all;
        let mut divider = all;
        if horizontal {
            first.max.x = all.min.x + half - 3.0;
            second.min.x = all.min.x + half + 3.0;
            divider.min.x = first.max.x;
            divider.max.x = second.min.x;
        } else {
            first.max.y = all.min.y + half - 3.0;
            second.min.y = all.min.y + half + 3.0;
            divider.min.y = first.max.y;
            divider.max.y = second.min.y;
        }
        let response = ui.interact(
            divider,
            crate::ui::ids::unique("workspace-divider"),
            egui::Sense::drag(),
        );
        if response.dragged() && extent > 0.0 {
            let delta = response.drag_delta();
            split.ratio = (split.ratio + if horizontal { delta.x } else { delta.y } / extent)
                .clamp(0.25, 0.75);
            self.conversation_windows.split = Some(split.clone());
            self.conversation_windows.dirty = true;
        }
        ui.painter().rect_filled(divider, 0.0, self.palette.outline);
        let second_id = ConversationWindow::viewport(&split.key);
        self.conversation_windows.split_regions =
            vec![(egui::ViewportId::ROOT, first), (second_id, second)];
        let mut main_ui =
            ui.new_child(egui::UiBuilder::new().id_salt("split-main").max_rect(first));
        main_ui.set_clip_rect(first);
        crate::ui::show_split_pane(self, &mut main_ui);
        let mut second_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("split-secondary")
                .max_rect(second),
        );
        second_ui.set_clip_rect(second);
        self.with_conversation_window(&split.key, |app, _| app.frame_ui(&mut second_ui));
        // Secondary clipboard and selection registries are retained by logical
        // view id; the main renderer remains their native viewport owner.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_composers_keep_their_recipient_and_docking_returns_the_secondary_view() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(AppDirs::under(root.path()), Settings::default());
        let ctx = egui::Context::default();
        for name in ["10000000001@s.whatsapp.net", "10000000002@s.whatsapp.net"] {
            app.chats.push(Chat::new(name.into(), name.into()));
        }
        app.apply(Action::OpenChat("10000000001@s.whatsapp.net".into()), &ctx);
        app.composer = "main draft".into();
        app.split_conversation("10000000002@s.whatsapp.net".into(), SplitAxis::Horizontal);
        let key = app.conversation_windows.split.as_ref().unwrap().key.clone();
        app.with_conversation_window(&key, |view, _| {
            assert_eq!(
                view.open_chat.as_deref(),
                Some("10000000002@s.whatsapp.net")
            );
            view.composer = "secondary draft".into();
        });
        assert_eq!(app.open_chat.as_deref(), Some("10000000001@s.whatsapp.net"));
        assert_eq!(app.composer, "main draft");
        app.apply(Action::OpenChat("10000000002@s.whatsapp.net".into()), &ctx);
        assert_eq!(app.composer, "secondary draft");
        assert!(!app.has_split());
        assert_eq!(app.accounts.len(), 1);
    }
}

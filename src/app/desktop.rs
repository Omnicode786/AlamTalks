use super::*;

impl App {
    pub(super) fn poll_global_shortcut(&mut self, ctx: &egui::Context) {
        if self.global_shortcut_applied != self.settings.global_shortcut {
            self.global_hotkey = None;
            self.global_shortcut_error = None;
            self.global_shortcut_applied = self.settings.global_shortcut.clone();
            if !self.global_shortcut_applied.is_empty() {
                match crate::global_hotkey::GlobalHotkey::new(
                    &self.global_shortcut_applied,
                    self.waker.clone(),
                ) {
                    Ok(listener) => self.global_hotkey = Some(listener),
                    Err(error) => self.global_shortcut_error = Some(error),
                }
            }
        }
        let events: Vec<_> = self
            .global_hotkey
            .as_ref()
            .map(|listener| listener.poll().collect())
            .unwrap_or_default();
        for event in events {
            match event {
                crate::global_hotkey::Event::Ready(result) => {
                    self.global_shortcut_error = result.err()
                }
                crate::global_hotkey::Event::Show => self.apply(Action::ShowWindow, ctx),
            }
        }
    }
}

//! Configurable shortcuts only navigate the human-operated interface.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortcutCommand {
    Search,
    Composer,
    Bookmarks,
    NextTab,
    PreviousTab,
    Detach,
    PinWindow,
    Palette,
}
impl ShortcutCommand {
    pub const ALL: &[Self] = &[
        Self::Search,
        Self::Composer,
        Self::Bookmarks,
        Self::NextTab,
        Self::PreviousTab,
        Self::Detach,
        Self::PinWindow,
        Self::Palette,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Search => "Search conversations",
            Self::Composer => "Focus composer",
            Self::Bookmarks => "Local bookmarks",
            Self::NextTab => "Next tab",
            Self::PreviousTab => "Previous tab",
            Self::Detach => "Detach or dock conversation",
            Self::PinWindow => "Always on top",
            Self::Palette => "Command palette",
        }
    }
    pub fn default_chord(self) -> &'static str {
        match self {
            Self::Search => "Ctrl+K",
            Self::Composer => "Ctrl+L",
            Self::Bookmarks => "Ctrl+Shift+B",
            Self::NextTab => "Ctrl+Tab",
            Self::PreviousTab => "Ctrl+Shift+Tab",
            Self::Detach => "Ctrl+Shift+O",
            Self::PinWindow => "Ctrl+Shift+P",
            Self::Palette => "Ctrl+Shift+K",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub command: ShortcutCommand,
    pub chord: String,
}
pub fn defaults() -> Vec<Binding> {
    ShortcutCommand::ALL
        .iter()
        .map(|command| Binding {
            command: *command,
            chord: command.default_chord().into(),
        })
        .collect()
}
#[derive(Clone, Copy)]
pub struct Chord {
    pub modifiers: egui::Modifiers,
    pub key: egui::Key,
    pub virtual_key: u32,
}
pub fn parse(text: &str) -> Option<Chord> {
    let mut modifiers = egui::Modifiers::NONE;
    let mut key = None;
    for part in text.split('+').map(str::trim) {
        match part.to_ascii_uppercase().as_str() {
            "CTRL" | "CONTROL" => modifiers.ctrl = true,
            "SHIFT" => modifiers.shift = true,
            "ALT" => modifiers.alt = true,
            "WIN" | "SUPER" => modifiers.mac_cmd = true,
            name => {
                if key.is_some() {
                    return None;
                }
                key = Some(key_of(name)?);
            }
        }
    }
    let (key, virtual_key) = key?;
    Some(Chord {
        modifiers,
        key,
        virtual_key,
    })
}
fn key_of(name: &str) -> Option<(egui::Key, u32)> {
    Some(match name {
        "A" => (egui::Key::A, 65),
        "B" => (egui::Key::B, 66),
        "C" => (egui::Key::C, 67),
        "D" => (egui::Key::D, 68),
        "E" => (egui::Key::E, 69),
        "F" => (egui::Key::F, 70),
        "G" => (egui::Key::G, 71),
        "H" => (egui::Key::H, 72),
        "I" => (egui::Key::I, 73),
        "J" => (egui::Key::J, 74),
        "K" => (egui::Key::K, 75),
        "L" => (egui::Key::L, 76),
        "M" => (egui::Key::M, 77),
        "N" => (egui::Key::N, 78),
        "O" => (egui::Key::O, 79),
        "P" => (egui::Key::P, 80),
        "Q" => (egui::Key::Q, 81),
        "R" => (egui::Key::R, 82),
        "S" => (egui::Key::S, 83),
        "T" => (egui::Key::T, 84),
        "U" => (egui::Key::U, 85),
        "V" => (egui::Key::V, 86),
        "W" => (egui::Key::W, 87),
        "X" => (egui::Key::X, 88),
        "Y" => (egui::Key::Y, 89),
        "Z" => (egui::Key::Z, 90),
        "0" => (egui::Key::Num0, 48),
        "1" => (egui::Key::Num1, 49),
        "2" => (egui::Key::Num2, 50),
        "3" => (egui::Key::Num3, 51),
        "4" => (egui::Key::Num4, 52),
        "5" => (egui::Key::Num5, 53),
        "6" => (egui::Key::Num6, 54),
        "7" => (egui::Key::Num7, 55),
        "8" => (egui::Key::Num8, 56),
        "9" => (egui::Key::Num9, 57),
        "F1" => (egui::Key::F1, 112),
        "F2" => (egui::Key::F2, 113),
        "F3" => (egui::Key::F3, 114),
        "F4" => (egui::Key::F4, 115),
        "F5" => (egui::Key::F5, 116),
        "F6" => (egui::Key::F6, 117),
        "F7" => (egui::Key::F7, 118),
        "F8" => (egui::Key::F8, 119),
        "F9" => (egui::Key::F9, 120),
        "F10" => (egui::Key::F10, 121),
        "F11" => (egui::Key::F11, 122),
        "F12" => (egui::Key::F12, 123),
        "SPACE" => (egui::Key::Space, 32),
        "TAB" => (egui::Key::Tab, 9),
        "ENTER" => (egui::Key::Enter, 13),
        "ESC" | "ESCAPE" => (egui::Key::Escape, 27),
        _ => return None,
    })
}
// Egui's general consume_key accepts extra modifiers. Configurable shortcuts
// must be exact so Ctrl+L cannot consume Ctrl+Shift+L (Lock), or AltGr typing.
fn take_chord(input: &mut egui::InputState, chord: Chord) -> bool {
    let mut taken = false;
    input.events.retain(|event| {
        let matches = matches!(event, egui::Event::Key { key, pressed: true, modifiers, .. }
            if *key == chord.key
                && (modifiers.ctrl || modifiers.command && !chord.modifiers.mac_cmd) == chord.modifiers.ctrl
                && modifiers.shift == chord.modifiers.shift
                && modifiers.alt == chord.modifiers.alt
                && (modifiers.mac_cmd == chord.modifiers.mac_cmd || chord.modifiers.ctrl && modifiers.command));
        taken |= matches;
        !matches
    });
    taken
}

pub fn handle(app: &mut crate::app::App, ctx: &egui::Context) {
    if app.dialog.is_some()
        || app.camera.is_some()
        || app.image_preview.is_some()
        || app.picture_edit.is_some()
        || !ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }))
        })
    {
        return;
    }
    let mut bindings = app
        .settings
        .shortcut_bindings
        .iter()
        .filter_map(|binding| parse(&binding.chord).map(|chord| (chord, binding.command)))
        .collect::<Vec<_>>();
    bindings.sort_by_key(|(chord, _)| {
        std::cmp::Reverse(u8::from(chord.modifiers.shift) + u8::from(chord.modifiers.alt))
    });
    let popup_open = egui::Popup::is_any_open(ctx);
    let chosen = bindings
        .into_iter()
        // Focus navigation may leave a menu; the menu's existing focus-leave
        // handler then closes it without returning focus to its old opener.
        .filter(|(_, command)| {
            !popup_open || matches!(command, ShortcutCommand::Search | ShortcutCommand::Composer)
        })
        .filter_map(|(chord, command)| {
            ctx.input_mut(|input| take_chord(input, chord))
                .then_some(command)
        })
        .collect::<Vec<_>>();
    for command in chosen {
        let pending = actions(app, command);
        app.actions.extend(pending);
    }
}
pub fn actions(app: &crate::app::App, command: ShortcutCommand) -> Vec<crate::model::Action> {
    use crate::model::{AccountId, Action};
    match command {
        ShortcutCommand::Search => vec![Action::FocusSearch],
        ShortcutCommand::Composer => {
            if app.page == crate::model::Page::Chats && app.open_chat.is_some() {
                vec![Action::FocusComposer]
            } else {
                Vec::new()
            }
        }
        ShortcutCommand::Bookmarks => vec![Action::OpenLocalBookmarks],
        ShortcutCommand::Palette => vec![Action::ShowCommandPalette],
        ShortcutCommand::PinWindow => vec![Action::ToggleWindowPin],
        ShortcutCommand::Detach => app
            .open_chat
            .as_ref()
            .map(|chat| {
                vec![if app.is_detached_conversation() {
                    Action::ReturnConversationToMain(chat.clone())
                } else {
                    Action::DetachConversation(chat.clone())
                }]
            })
            .unwrap_or_default(),
        ShortcutCommand::NextTab | ShortcutCommand::PreviousTab => app
            .adjacent_conversation_tab(if command == ShortcutCommand::NextTab {
                1
            } else {
                -1
            })
            .map(|tab| {
                vec![
                    Action::SwitchAccount(AccountId(tab.account)),
                    Action::OpenChat(tab.chat),
                ]
            })
            .unwrap_or_default(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configurable_chords_preserve_lock_and_altgr_combinations() {
        let mut input = egui::InputState::default();
        input.events.push(egui::Event::Key {
            key: egui::Key::L,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
        });
        assert!(!take_chord(&mut input, parse("Ctrl+L").unwrap()));
        assert_eq!(input.events.len(), 1);
        assert!(take_chord(&mut input, parse("Ctrl+Shift+L").unwrap()));
        assert!(input.events.is_empty());
        input.events.push(egui::Event::Key {
            key: egui::Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::CTRL | egui::Modifiers::ALT,
        });
        assert!(!take_chord(&mut input, parse("Ctrl+K").unwrap()));
        assert_eq!(input.events.len(), 1);
    }

    #[test]
    fn all_default_shortcuts_parse_and_malformed_chords_are_rejected() {
        for binding in defaults() {
            assert!(parse(&binding.chord).is_some());
        }
        for bad in ["", "Ctrl", "Ctrl+A+B", "Ctrl+Unknown"] {
            assert!(parse(bad).is_none());
        }
        assert_eq!(parse("Ctrl+Shift+Space").unwrap().virtual_key, 32);
    }
}

//! Stable, account-scoped selection shared by the library and shared-media panes.
use crate::{
    internal_drag::Reference,
    model::{AccountId, Action, Message},
    theme::Palette,
};
use std::collections::HashSet;

#[derive(Clone, Default)]
struct Selection {
    items: HashSet<Reference>,
    anchor: Option<Reference>,
}
fn reference(row: &Message) -> Reference {
    Reference {
        chat: row.chat.clone(),
        message: row.id.clone(),
    }
}
fn key(account: &AccountId, scope: &str) -> egui::Id {
    egui::Id::new(("media-selection", account, scope))
}

pub fn toolbar(
    ui: &mut egui::Ui,
    account: &AccountId,
    scope: &str,
    rows: &[Message],
    palette: Palette,
) -> Vec<Action> {
    let id = key(account, scope);
    let mut selection = ui
        .ctx()
        .data(|data| data.get_temp::<Selection>(id))
        .unwrap_or_default();
    let allowed: HashSet<_> = rows.iter().map(reference).collect();
    selection.items.retain(|item| allowed.contains(item));
    let select_all = ui
        .input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::A))
        && !ui.ctx().wants_keyboard_input();
    let mut actions = Vec::new();
    ui.horizontal_wrapped(|ui| {
        if ui.button("Select all").clicked() || select_all {
            selection.items = allowed;
        }
        if !selection.items.is_empty() {
            ui.colored_label(
                palette.accent,
                format!("{} selected", selection.items.len()),
            );
            let ordered = || {
                rows.iter()
                    .map(reference)
                    .filter(|item| selection.items.contains(item))
                    .collect::<Vec<_>>()
            };
            if ui.button("Download").clicked() {
                actions.push(Action::DownloadReferences(ordered()));
            }
            if ui.button("Forward").clicked() {
                actions.push(Action::ShowReferenceForward(ordered()));
            }
            if ui.button("Copy").clicked() {
                ui.ctx().copy_text(
                    rows.iter()
                        .filter(|row| selection.items.contains(&reference(row)))
                        .map(|row| row.summary())
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
            if ui.button("Clear").clicked() {
                selection.items.clear();
            }
        }
    });
    ui.ctx().data_mut(|data| data.insert_temp(id, selection));
    actions
}

/// Returns true when selection/drag handled the click instead of navigation.
pub fn item(
    ui: &egui::Ui,
    scope: (&AccountId, &str),
    rows: &[Message],
    index: usize,
    response: &egui::Response,
    actions: &mut Vec<Action>,
    palette: Palette,
) -> bool {
    let Some(row) = rows.get(index) else {
        return false;
    };
    let id = key(scope.0, scope.1);
    let mut selected = ui
        .ctx()
        .data(|data| data.get_temp::<Selection>(id))
        .unwrap_or_default();
    let target = reference(row);
    let modifiers = ui.input(|input| input.modifiers);
    let selecting =
        !selected.items.is_empty() || modifiers.command || modifiers.ctrl || modifiers.shift;
    if response.clicked() && selecting {
        if modifiers.shift {
            let anchor = selected
                .anchor
                .as_ref()
                .and_then(|anchor| rows.iter().position(|row| reference(row) == *anchor))
                .unwrap_or(index);
            for row in &rows[anchor.min(index)..=anchor.max(index)] {
                selected.items.insert(reference(row));
            }
        } else {
            if !selected.items.remove(&target) {
                selected.items.insert(target.clone());
            }
            selected.anchor = Some(target.clone());
        }
    }
    if selected.items.contains(&target) {
        ui.painter().rect_stroke(
            response.rect.shrink(2.0),
            5.0,
            egui::Stroke::new(2.0, palette.accent),
            egui::StrokeKind::Inside,
        );
    }
    if response.drag_started() {
        let items = if selected.items.contains(&target) {
            rows.iter()
                .map(reference)
                .filter(|item| selected.items.contains(item))
                .collect()
        } else {
            vec![target]
        };
        actions.push(Action::BeginReferenceDrag(items));
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, selected));
    selecting || response.dragged()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_keys_separate_accounts_and_views() {
        let a = AccountId::from("1");
        let b = AccountId::from("2");
        assert_ne!(key(&a, "library"), key(&b, "library"));
        assert_ne!(key(&a, "media"), key(&a, "docs"));
    }
}

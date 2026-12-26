//! Ordered local pins. These never write WhatsApp app-state.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LocalPins(Vec<String>);

impl LocalPins {
    pub fn contains(&self, chat: &str) -> bool {
        self.0.iter().any(|id| id == chat)
    }

    pub fn set(&mut self, chat: String, pinned: bool) {
        self.0.retain(|id| id != &chat);
        if pinned {
            self.0.insert(0, chat);
        }
    }

    pub fn move_by(&mut self, chat: &str, delta: isize) {
        if let Some(index) = self.0.iter().position(|id| id == chat) {
            let target = index.saturating_add_signed(delta).min(self.0.len() - 1);
            let chat = self.0.remove(index);
            self.0.insert(target, chat);
        }
    }

    /// Build once per list sort, so an unlimited pin list never adds a scan
    /// to every comparison.
    pub fn positions(&self) -> HashMap<&str, usize> {
        self.0
            .iter()
            .enumerate()
            .map(|(i, id)| (id.as_str(), i))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_are_unlimited_unique_and_reorderable() {
        let mut pins = LocalPins::default();
        for i in 0..1000 {
            pins.set(i.to_string(), true);
        }
        pins.set("0".into(), true);
        assert_eq!(pins.positions().len(), 1000);
        assert_eq!(pins.positions()["0"], 0);
        pins.move_by("0", 1);
        assert_eq!(pins.positions()["0"], 1);
        pins.move_by("0", isize::MIN);
        assert_eq!(pins.positions()["0"], 0);
        pins.set("0".into(), false);
        assert!(!pins.contains("0"));
        pins.move_by("absent", 1);
    }
}

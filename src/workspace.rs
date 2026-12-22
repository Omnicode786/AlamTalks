//! Conversation ownership and workspace metadata. No backend or database is cloned.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ConversationKey {
    pub account: String,
    pub chat: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WindowPlacement {
    pub position: Option<[f32; 2]>,
    pub size: Option<[f32; 2]>,
    pub always_on_top: bool,
}

impl WindowPlacement {
    /// Keep a restored window visible after monitors or display scaling change.
    pub fn fit_work_area(&mut self, origin: [f32; 2], extent: [f32; 2]) {
        if origin.iter().chain(extent.iter()).any(|v| !v.is_finite())
            || extent.iter().any(|v| *v <= 0.0)
        {
            self.position = None;
            self.size = None;
            return;
        }
        let mut size = self.size.unwrap_or([520.0, 700.0]);
        for axis in 0..2 {
            if !size[axis].is_finite() {
                size[axis] = extent[axis];
            }
            size[axis] = size[axis].clamp(1.0, extent[axis]);
        }
        let mut position = self.position.unwrap_or(origin);
        for axis in 0..2 {
            if !position[axis].is_finite() {
                position[axis] = origin[axis];
            }
            position[axis] = position[axis]
                .clamp(origin[axis], origin[axis] + extent[axis] - size[axis]);
        }
        self.position = Some(position);
        self.size = Some(size);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DetachedConversation {
    pub placement: WindowPlacement,
}

/// BTreeMap prevents duplicate views and makes restoration deterministic.
/// Drafts, history and media stay in the account's existing stores.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(with = "entries")]
    detached: BTreeMap<ConversationKey, DetachedConversation>,
}

impl Workspace {
    pub fn detach(&mut self, key: ConversationKey) -> &mut DetachedConversation {
        self.detached.entry(key).or_default()
    }

    /// Selecting a detached contact in the main list transfers ownership back.
    pub fn return_to_main(&mut self, key: &ConversationKey) -> Option<DetachedConversation> {
        self.detached.remove(key)
    }

    pub fn detached(&self) -> impl Iterator<Item = (&ConversationKey, &DetachedConversation)> {
        self.detached.iter()
    }

    /// Unlinking one account must leave other accounts' windows intact.
    pub fn remove_account(&mut self, account: &str) {
        self.detached.retain(|key, _| key.account != account);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(account: &str) -> ConversationKey {
        ConversationKey {
            account: account.into(),
            chat: "same-chat".into(),
        }
    }

    #[test]
    fn detaching_twice_keeps_one_window_and_returning_removes_it() {
        let mut workspace = Workspace::default();
        workspace.detach(key("1")).placement.always_on_top = true;
        assert!(workspace.detach(key("1")).placement.always_on_top);
        assert_eq!(workspace.detached().count(), 1);
        assert!(workspace.return_to_main(&key("1")).is_some());
        assert!(workspace.return_to_main(&key("1")).is_none());
        assert_eq!(workspace.detached().count(), 0);
    }

    #[test]
    fn ownership_is_scoped_to_the_account() {
        let mut workspace = Workspace::default();
        workspace.detach(key("1"));
        workspace.detach(key("2"));
        workspace.remove_account("1");
        assert_eq!(workspace.detached().count(), 1);
        assert!(workspace.return_to_main(&key("2")).is_some());
    }

    #[test]
    fn disconnected_monitors_and_invalid_geometry_are_recovered() {
        let mut placement = WindowPlacement {
            position: Some([-9000.0, f32::NAN]),
            size: Some([2000.0, f32::INFINITY]),
            always_on_top: true,
        };
        placement.fit_work_area([0.0, 0.0], [1280.0, 720.0]);
        assert_eq!(placement.position, Some([0.0, 0.0]));
        assert_eq!(placement.size, Some([1280.0, 720.0]));
        assert!(placement.always_on_top);
    }
}

mod entries {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        values: &BTreeMap<ConversationKey, DetachedConversation>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        values.iter().collect::<Vec<_>>().serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<ConversationKey, DetachedConversation>, D::Error> {
        let values = Vec::<(ConversationKey, DetachedConversation)>::deserialize(deserializer)?;
        Ok(values.into_iter().collect())
    }
}

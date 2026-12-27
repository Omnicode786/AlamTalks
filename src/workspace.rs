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
    #[serde(default)]
    pub compact: bool,
}

impl WindowPlacement {
    /// Reconcile saved logical geometry with the nearest connected work area.
    /// See <https://learn.microsoft.com/en-us/windows/win32/gdi/positioning-objects-on-a-multiple-display-setup>.
    #[cfg(all(windows, not(test)))]
    pub fn recover_on_windows(&mut self, scale: f32) {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
        };
        let Some(position) = self.position else {
            return;
        };
        let size = self.size.unwrap_or([520.0, 700.0]);
        if !scale.is_finite()
            || scale <= 0.0
            || position
                .iter()
                .chain(size.iter())
                .any(|value| !value.is_finite())
        {
            self.position = None;
            self.size = None;
            return;
        }
        let rect = RECT {
            left: (position[0] * scale) as i32,
            top: (position[1] * scale) as i32,
            right: ((position[0] + size[0]) * scale) as i32,
            bottom: ((position[1] + size[1]) * scale) as i32,
        };
        let mut monitor = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: RECT and MONITORINFO are initialized and live for these
        // synchronous read-only calls. Monitor handles are borrowed from Windows.
        unsafe {
            let handle = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(handle, &mut monitor).as_bool() {
                self.fit_work_area(
                    [
                        monitor.rcWork.left as f32 / scale,
                        monitor.rcWork.top as f32 / scale,
                    ],
                    [
                        (monitor.rcWork.right - monitor.rcWork.left) as f32 / scale,
                        (monitor.rcWork.bottom - monitor.rcWork.top) as f32 / scale,
                    ],
                );
            }
        }
    }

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
            position[axis] =
                position[axis].clamp(origin[axis], origin[axis] + extent[axis] - size[axis]);
        }
        self.position = Some(position);
        self.size = Some(size);
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DetachedConversation {
    #[serde(default)]
    pub parked_tab: bool,
    pub placement: WindowPlacement,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationTab {
    pub key: ConversationKey,
    pub pinned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SplitLayout {
    pub key: ConversationKey,
    pub axis: SplitAxis,
    pub ratio: f32,
}

/// BTreeMap prevents duplicate views and makes restoration deterministic.
/// Drafts, history and media stay in the account's existing stores.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub split: Option<SplitLayout>,
    #[serde(default)]
    pub tabs: Vec<ConversationTab>,
    #[serde(with = "entries")]
    detached: BTreeMap<ConversationKey, DetachedConversation>,
}

impl Workspace {
    /// Load metadata without accepting a newer incompatible schema.
    pub fn load(path: &std::path::Path) -> anyhow::Result<Self> {
        #[derive(Deserialize)]
        struct Stored {
            schema_version: u32,
            workspace: Workspace,
        }
        let file = match std::fs::File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error.into()),
        };
        let stored: Stored = serde_json::from_reader(file)?;
        anyhow::ensure!(stored.schema_version == 1, "Unsupported workspace version");
        Ok(stored.workspace)
    }

    /// Atomically save layout metadata. Retain the previous metadata file for
    /// recovery. Drafts, credentials and conversation content never go here.
    pub fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        #[derive(Serialize)]
        struct Stored<'a> {
            schema_version: u32,
            workspace: &'a Workspace,
        }
        let parent = path
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Workspace has no folder"))?;
        std::fs::create_dir_all(parent)?;
        let mut staging = tempfile::NamedTempFile::new_in(parent)?;
        serde_json::to_writer(
            &mut staging,
            &Stored {
                schema_version: 1,
                workspace: self,
            },
        )?;
        staging.as_file().sync_all()?;
        if path.try_exists()? {
            let mut source = std::fs::File::open(path)?;
            let mut previous = tempfile::NamedTempFile::new_in(parent)?;
            std::io::copy(&mut source, &mut previous)?;
            previous.as_file().sync_all()?;
            previous.persist(path.with_extension("json.previous"))?;
        }
        staging.persist(path)?;
        Ok(())
    }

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
        self.tabs.retain(|tab| tab.key.account != account);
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
    fn saves_atomically_and_keeps_previous_layout_for_recovery() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("workspace.json");
        let mut first = Workspace::default();
        first.detach(key("1"));
        first.save(&path).unwrap();
        assert_eq!(Workspace::load(&path).unwrap(), first);
        let mut second = first.clone();
        second.detach(key("2"));
        second.save(&path).unwrap();
        assert_eq!(Workspace::load(&path).unwrap(), second);
        assert_eq!(
            Workspace::load(&path.with_extension("json.previous")).unwrap(),
            first
        );
        std::fs::write(
            &path,
            br#"{"schema_version":2,"workspace":{"detached":[]}}"#,
        )
        .unwrap();
        assert!(Workspace::load(&path).is_err());
        assert!(path.exists());
    }

    #[test]
    fn disconnected_monitors_and_invalid_geometry_are_recovered() {
        let mut placement = WindowPlacement {
            position: Some([-9000.0, f32::NAN]),
            size: Some([2000.0, f32::INFINITY]),
            always_on_top: true,
            compact: false,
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

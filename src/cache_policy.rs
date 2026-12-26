//! Bounded media cleanup. This module never receives archive or session paths.
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[derive(Default, Debug)]
pub struct Cleanup {
    pub before: u64,
    pub after: u64,
    pub removed: usize,
}

pub fn trim(
    root: &Path,
    limit: u64,
    protected: &HashSet<PathBuf>,
    grace: Duration,
) -> io::Result<Cleanup> {
    if limit == 0 || !root.try_exists()? {
        return Ok(Cleanup::default());
    }
    let root_metadata = std::fs::symlink_metadata(root)?;
    if link(&root_metadata) {
        return Err(io::Error::other("Cache root must not be a filesystem link"));
    }
    let root = root.canonicalize()?;
    let protected: HashSet<_> = protected
        .iter()
        .filter_map(|path| path.canonicalize().ok())
        .collect();
    let now = SystemTime::now();
    let mut folders = vec![root.clone()];
    let mut candidates = Vec::new();
    let mut report = Cleanup::default();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let metadata = std::fs::symlink_metadata(entry.path())?;
            if link(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                folders.push(entry.path());
                continue;
            }
            if !metadata.is_file() {
                continue;
            }
            let path = entry.path();
            report.before = report.before.saturating_add(metadata.len());
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let modified = metadata.modified().unwrap_or(now);
            if name.starts_with('.')
                || name.ends_with(".part")
                || protected.contains(&path)
                || now.duration_since(modified).unwrap_or_default() < grace
            {
                continue;
            }
            candidates.push((modified, path, metadata.len()));
        }
    }
    report.after = report.before;
    candidates.sort_unstable_by_key(|(modified, _, _)| *modified);
    for (_, path, size) in candidates {
        if report.after <= limit {
            break;
        }
        // Recheck containment and link state immediately before unlinking.
        if !path
            .canonicalize()
            .is_ok_and(|path| path.starts_with(&root))
            || std::fs::symlink_metadata(&path).is_ok_and(|metadata| link(&metadata))
        {
            continue;
        }
        if std::fs::remove_file(&path).is_ok() {
            report.after = report.after.saturating_sub(size);
            report.removed += 1;
        }
    }
    Ok(report)
}

fn link(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_preserves_protected_transfers_and_neighboring_account_data() {
        let temp = tempfile::tempdir().unwrap();
        let cache = temp.path().join("cache");
        std::fs::create_dir(&cache).unwrap();
        let keep = cache.join("keep.bin");
        let old = cache.join("old.bin");
        let transfer = cache.join(".incoming.part");
        for path in [&keep, &old, &transfer] {
            std::fs::write(path, [0; 100]).unwrap();
        }
        let archive = temp.path().join("archive.db");
        std::fs::write(&archive, b"fixture").unwrap();
        let report = trim(&cache, 150, &HashSet::from([keep.clone()]), Duration::ZERO).unwrap();
        assert_eq!(report.removed, 1);
        assert!(!old.exists());
        assert!(keep.exists() && transfer.exists() && archive.exists());
        assert_eq!(
            trim(&cache, 0, &HashSet::new(), Duration::ZERO)
                .unwrap()
                .removed,
            0
        );
    }
    #[test]
    fn recent_files_are_never_evicted_before_their_ui_can_take_ownership() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("recent.bin");
        std::fs::write(&path, [0; 100]).unwrap();
        assert_eq!(
            trim(temp.path(), 1, &HashSet::new(), Duration::from_secs(300))
                .unwrap()
                .removed,
            0
        );
        assert!(path.exists());
    }
}

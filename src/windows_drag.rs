//! Windows Shell drag source for already downloaded attachments.
//! Shell IDataObject provides native file formats to Explorer and compatible apps.

use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;

use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx, IDataObject};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, IDropSource, OleInitialize, OleUninitialize};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_DataObject, SHCreateShellItemArrayFromIDLists, SHDoDragDrop, SHParseDisplayName,
};
use windows::core::PCWSTR;

struct Ole;

impl Ole {
    fn initialize() -> windows::core::Result<Self> {
        // Called on the UI thread. Balance both S_OK and S_FALSE exactly once.
        unsafe { OleInitialize(None)? };
        Ok(Self)
    }
}

impl Drop for Ole {
    fn drop(&mut self) {
        unsafe { OleUninitialize() };
    }
}

struct ShellPath(*mut ITEMIDLIST);

impl Drop for ShellPath {
    fn drop(&mut self) {
        unsafe { CoTaskMemFree(Some(self.0.cast())) };
    }
}

fn data_object(paths: &[PathBuf]) -> anyhow::Result<IDataObject> {
    anyhow::ensure!(!paths.is_empty(), "No attachments selected");
    let mut identifiers = Vec::with_capacity(paths.len());
    for path in paths {
        let path = std::path::absolute(path)?;
        anyhow::ensure!(
            path.is_file(),
            "Only regular attachment files can be dragged"
        );
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut pointer = std::ptr::null_mut();
        unsafe {
            SHParseDisplayName(
                PCWSTR(wide.as_ptr()),
                None::<&IBindCtx>,
                &mut pointer,
                0,
                None,
            )?;
        }
        identifiers.push(ShellPath(pointer));
    }
    let pointers: Vec<*const ITEMIDLIST> = identifiers.iter().map(|p| p.0.cast_const()).collect();
    // The Shell copies the identifiers and owns the returned interfaces.
    let items = unsafe { SHCreateShellItemArrayFromIDLists(&pointers)? };
    Ok(unsafe { items.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)? })
}

/// Run the native, cancelable drag loop. Copy-only prevents targets moving or
/// deleting the cached original. This never sends a message or executes a file.
pub fn drag_files(paths: &[PathBuf]) -> anyhow::Result<()> {
    let _ole = Ole::initialize()?;
    // Hold read handles without FILE_SHARE_DELETE for the whole drag loop.
    // Concurrent cache cleanup cannot remove a file a drop target is reading.
    let _files: Vec<_> = paths
        .iter()
        .map(|path| {
            std::fs::OpenOptions::new()
                .read(true)
                .share_mode(3)
                .open(path)
        })
        .collect::<std::io::Result<_>>()?;
    let data = data_object(paths)?;
    unsafe { SHDoDragDrop(None, &data, None::<&IDropSource>, DROPEFFECT_COPY)? };
    Ok(())
}

/// Materialize the Shell's file clipboard formats before the STA thread exits.
pub fn copy_files(paths: &[PathBuf]) -> anyhow::Result<()> {
    let _ole = Ole::initialize()?;
    let data = data_object(paths)?;
    unsafe {
        windows::Win32::System::Ole::OleSetClipboard(&data)?;
        windows::Win32::System::Ole::OleFlushClipboard()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_accepts_unicode_files_from_different_folders() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a");
        let b = root.path().join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let first = a.join("sample-voice.txt");
        let second = b.join("sample-unicode-文書.txt");
        std::fs::write(&first, b"synthetic").unwrap();
        std::fs::write(&second, b"synthetic").unwrap();
        let _ole = Ole::initialize().unwrap();
        assert!(data_object(&[first, second]).is_ok());
        assert!(data_object(&[]).is_err());
        assert!(data_object(&[root.path().to_owned()]).is_err());
    }
}

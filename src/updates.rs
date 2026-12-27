//! Self-update from GitHub releases, through fastframe-update.
//!
//! The crate checks for a newer release, refuses package-managed copies,
//! downloads and verifies the update against the publisher signature, and
//! hands it to a helper that installs it and rolls back if it does not start.
//! Alam Talk keeps its names, its key, its proxy and its interface.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};
use fastframe_update::{MacConfig, ReqwestTransport, UpdateConfig};
mod service;
mod version_transport;
pub(crate) use service::dispatch;

/// Alam Talk's releases and the names its installations have had.
pub const CONFIG: UpdateConfig = UpdateConfig {
    // Cask and bundle names from before the rename. This also accepts
    // fastsapp-* marker files and `fastsapp <version>` answers, which no
    // release produces.
    legacy_names: &[],
    macos: MacConfig {
        bundle_ids: &["com.alamtalk.desktop"],
        executable_names: &[],
        legacy_bundle_names: &[],
    },
    publisher_key: Some(include_str!("../assets/update-public-key.hex")),
    portable_executable: if cfg!(windows) {
        Some("AlamTalk")
    } else {
        None
    },
    legacy_windows_installs: &["Programs/AlamTalk/AlamTalk.exe"],
    // The next release key, backed up outside GitHub. Releases stay signed
    // with the current key until installs trust this one too.
    additional_publisher_keys: &[],
    ..UpdateConfig::new(
        "Omnicode786/alam-ki-chats",
        "Alam Talk",
        "alamtalk",
        env!("CARGO_PKG_VERSION"),
    )
};

/// An updater on the proxy-aware reqwest client.
pub fn updater() -> anyhow::Result<Updater> {
    crate::proxy::https_ready();
    let mut builder = reqwest::blocking::Client::builder();
    builder = builder
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(900));
    if let Some(proxy) = crate::proxy::reqwest_proxy() {
        builder = builder.proxy(proxy);
    }
    Ok(Updater::new(
        CONFIG,
        version_transport::Versions(ReqwestTransport::new(builder)?),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_packages_ship_recognized_update_markers() {
        assert_eq!(
            include_str!("../packaging/windows/alamtalk-portable.txt").trim(),
            "alamtalk-portable-v1"
        );
        assert_eq!(
            include_str!("../packaging/windows/alamtalk-installer.txt").trim(),
            "alamtalk-installer-v1"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_packaged_markers_select_the_correct_update_strategy() {
        for (name, contents, kind) in [
            (
                "alamtalk-portable.txt",
                include_str!("../packaging/windows/alamtalk-portable.txt"),
                Kind::Portable,
            ),
            (
                "alamtalk-installer.txt",
                include_str!("../packaging/windows/alamtalk-installer.txt"),
                Kind::WindowsInstaller,
            ),
        ] {
            let folder = tempfile::tempdir().unwrap();
            let executable = folder.path().join("AlamTalk.exe");
            std::fs::write(&executable, b"synthetic executable").unwrap();
            std::fs::write(folder.path().join(name), contents).unwrap();
            let installation = updater().unwrap().installation_at(&executable).unwrap();
            assert_eq!(installation.kind, kind);
        }
    }

    #[test]
    fn update_config_is_valid() {
        CONFIG.validate().unwrap();
        assert_eq!(CONFIG.current_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(CONFIG.slug, "alamtalk");
        assert!(CONFIG.publisher_key.is_some());
    }

    #[test]
    fn the_updater_starts_on_github() {
        assert!(updater().unwrap().source().is_github());
    }
}

//! Isolated updater receiver used by Windows CI, never shipped in Alam Talk.
//! It exercises the production updater and key against the actual packages.
use anyhow::{Context, Result, ensure};
use fastframe_update::{ReqwestTransport, Source, Updater};

fn main() -> Result<()> {
    let mut config = alamtalk::updates::CONFIG;
    config.current_version = "0.0.0";
    let launch = fastframe_update::intercept(&config);
    let arguments: Vec<_> = launch
        .arguments
        .iter()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();
    if arguments.iter().any(|argument| argument == "--version") {
        println!("alamtalk {}", config.current_version);
        return Ok(());
    }
    if launch.error.is_some() {
        std::fs::write(
            std::env::current_exe()?.with_file_name("rollback-observed.txt"),
            b"restored",
        )?;
        return Ok(());
    }
    let feed = arguments.first().context("missing loopback fixture feed")?;
    let mode = arguments.get(1).context("missing fixture mode")?;
    let home = std::env::current_exe()?
        .parent()
        .context("missing installation folder")?
        .to_path_buf();
    // This tiny receiver represents a previous installed version. The payload
    // is the real release executable, not this test program or a mock helper.
    // It bypasses application startup, so initialize reqwest's TLS provider.
    alamtalk::proxy::https_ready();
    let updater = Updater::new(
        config,
        ReqwestTransport::new(reqwest::blocking::Client::builder())?,
    )
    .with_source(Source::local(feed)?);
    let release = updater
        .check()?
        .context("fixture did not offer a release")?;
    let downloaded = updater.download(&release, |_, _| {});
    if mode == "reject" {
        ensure!(downloaded.is_err(), "an invalid update was accepted");
        return Ok(());
    }
    let prepared = downloaded?;
    ensure!(
        prepared.version() == env!("CARGO_PKG_VERSION"),
        "wrong update version"
    );
    drop(prepared);
    // Simulate restarting after a silent download: use only the revalidated
    // staged package, without another network download.
    let prepared = updater
        .kept()?
        .context("signed staged package was not recovered")?;
    let arguments = if mode == "rollback" {
        vec!["--invalid-updater-smoke-option".to_owned()]
    } else {
        vec![
            "--demo".to_owned(),
            "--demo-shot".to_owned(),
            home.join("updated-frame.png")
                .to_string_lossy()
                .into_owned(),
            "--demo-shot-delay".to_owned(),
            "1000".to_owned(),
        ]
    };
    updater.handoff(prepared, arguments)?;
    // Exiting lets the real helper install, relaunch and require its receipt.
    Ok(())
}

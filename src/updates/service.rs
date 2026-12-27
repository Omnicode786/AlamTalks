//! Process-owned update work. Linking or removing an account cannot stop it.
use crate::backend::{Command, Event, Waker};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
enum Kind {
    Check,
    Inspect,
    Download,
    Install,
}

fn emit(events: &Sender<Event>, waker: &Waker, event: Event) {
    let _ = events.send(event);
    waker.wake();
}

pub(crate) fn dispatch(command: Command, events: Sender<Event>, waker: Waker) {
    let kind = match &command {
        Command::CheckForUpdates => Kind::Check,
        Command::InspectUpdate => Kind::Inspect,
        Command::DownloadUpdate { .. } => Kind::Download,
        Command::InstallUpdate { .. } => Kind::Install,
        _ => return,
    };
    let failed = events.clone();
    let failure_waker = waker.clone();
    let spawned = std::thread::Builder::new()
        .name("alamtalk-updater".into())
        .spawn(move || {
            let event = match command {
                Command::CheckForUpdates => {
                    let result = match super::updater().and_then(|updater| updater.check()) {
                        Ok(Some(release)) => {
                            emit(
                                &events,
                                &waker,
                                Event::UpdateAvailable {
                                    version: release.version,
                                    url: release.url,
                                },
                            );
                            Ok(())
                        }
                        Ok(None) => Ok(()),
                        Err(error) => Err(format!(
                            "Could not check for an Alam Talk update: {error:#}"
                        )),
                    };
                    Event::UpdateCheckFinished(result)
                }
                Command::InspectUpdate => Event::UpdateSupport(
                    super::updater()
                        .map_err(|error| format!("{error:#}"))
                        .and_then(|updater| {
                            updater.installation().map_err(|reason| reason.to_string())
                        }),
                ),
                Command::DownloadUpdate { release, source } => {
                    let mut last = Instant::now() - Duration::from_secs(1);
                    let result = super::updater()
                        .and_then(|updater| {
                            updater
                                .with_source(source)
                                .download(&release, |received, total| {
                                    if last.elapsed() < Duration::from_millis(100)
                                        && (total == 0 || received < total)
                                    {
                                        return;
                                    }
                                    last = Instant::now();
                                    emit(
                                        &events,
                                        &waker,
                                        Event::UpdateProgress { received, total },
                                    );
                                })
                        })
                        .map(Box::new)
                        .map_err(|error| format!("{error:#}"));
                    Event::UpdateDownloaded(result)
                }
                Command::InstallUpdate {
                    prepared,
                    arguments,
                } => Event::UpdateInstalling(
                    super::updater()
                        .and_then(|updater| updater.handoff(*prepared, arguments))
                        .map_err(|error| format!("{error:#}")),
                ),
                _ => return,
            };
            emit(&events, &waker, event);
        });
    if let Err(error) = spawned {
        let error = format!("Could not start the updater: {error}");
        let event = match kind {
            Kind::Check => Event::UpdateCheckFinished(Err(error)),
            Kind::Inspect => Event::UpdateSupport(Err(error)),
            Kind::Download => Event::UpdateDownloaded(Err(error)),
            Kind::Install => Event::UpdateInstalling(Err(error)),
        };
        emit(&failed, &failure_waker, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installation_inspection_does_not_require_an_account_worker() {
        let (events, results) = std::sync::mpsc::channel();
        dispatch(Command::InspectUpdate, events, Waker::default());
        assert!(matches!(
            results.recv_timeout(Duration::from_secs(10)).unwrap(),
            Event::UpdateSupport(_)
        ));
    }
}

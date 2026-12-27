//! Manual bulk downloads reuse the normal verified cache download path.
//! Folder copies are bounded, cancelable and published without overwriting.

use super::*;
use crate::internal_drag::Reference;
use crate::transfers::{Batch, Item, Metrics, Stage, Update};
use std::sync::atomic::{AtomicBool, Ordering};

impl Worker {
    pub(super) fn request_bulk_download(&mut self, items: Vec<Reference>) {
        if !self.privacy_ready || !self.chat_export.allowed || items.len() > 10000 {
            self.emit(Event::Error(
                crate::i18n::gettext(self.locale, "The selected attachments are unavailable")
                    .into_owned(),
            ));
            return;
        }
        let Some(request) = self.bulk_downloads.request() else {
            self.emit(Event::Info(
                crate::i18n::gettext(
                    self.locale,
                    "Finish or cancel an existing bulk transfer first",
                )
                .into_owned(),
            ));
            return;
        };
        let commands = self.commands.clone();
        tokio::spawn(async move {
            let folder = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .set_title("Save selected attachments")
                    .pick_folder()
            })
            .await
            .ok()
            .flatten();
            let _ = commands.send(Command::BatchFolderPicked {
                request,
                folder,
                items,
            });
        });
    }

    pub(super) fn start_bulk_download(
        &mut self,
        request: u64,
        folder: Option<PathBuf>,
        references: Vec<Reference>,
    ) {
        let mut seen = HashSet::new();
        self.prepare_bulk_download(Box::new(crate::transfers::Preparation {
            request,
            folder,
            remaining: references
                .into_iter()
                .filter(|reference| seen.insert(reference.clone()))
                .collect(),
            entries: Vec::new(),
        }));
    }

    pub(super) fn prepare_bulk_download(
        &mut self,
        mut preparation: Box<crate::transfers::Preparation>,
    ) {
        if !self.bulk_downloads.pending.contains(&preparation.request) {
            return;
        }
        if !self.privacy_ready || !self.chat_export.allowed || preparation.folder.is_none() {
            self.bulk_downloads.pending.remove(&preparation.request);
            return;
        }
        let started = Instant::now();
        for _ in 0..64 {
            if started.elapsed() >= Duration::from_millis(4) {
                break;
            }
            let Some(reference) = preparation.remaining.pop_front() else {
                break;
            };
            let visible =
                matches!(self.archive.chat(&reference.chat), Ok(Some(chat)) if !chat.locked);
            let message = visible
                .then(|| {
                    self.archive
                        .message(&reference.chat, &reference.message)
                        .ok()
                        .flatten()
                })
                .flatten();
            let Some(message) = message else {
                preparation.entries.push((
                    Item {
                        reference,
                        name: "Unavailable attachment".into(),
                        metrics: Default::default(),
                        stage: Stage::Failed,
                    },
                    None,
                ));
                continue;
            };
            let Some(media) = message.content.media() else {
                continue;
            };
            let name = match &message.content {
                Content::Document { file_name, .. } if !file_name.is_empty() => file_name.clone(),
                _ => media
                    .path
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| {
                        format!(
                            "Attachment-{}.{}",
                            message.timestamp,
                            extension_for(&media.mime, None)
                        )
                    }),
            };
            let cached = media.path.clone().filter(|path| path.is_file());
            let item = Item {
                reference,
                name,
                metrics: Metrics {
                    total: media.size,
                    ..Default::default()
                },
                stage: Stage::Queued,
            };
            preparation.entries.push((item, cached));
        }
        if !preparation.remaining.is_empty() {
            let _ = self.commands.send(Command::PrepareBatch(preparation));
            return;
        }
        let mut visible = HashMap::new();
        preparation.entries.retain(|(item, _)| *visible.entry(item.reference.chat.clone()).or_insert_with(|| matches!(self.archive.chat(&item.reference.chat), Ok(Some(chat)) if !chat.locked)));
        let references = self.bulk_downloads.start(
            preparation.request,
            preparation.folder,
            preparation.entries,
            self.events.clone(),
            self.waker.clone(),
        );
        self.bulk_downloads.waiting.extend(references);
        self.schedule_bulk_downloads();
    }

    pub(super) fn schedule_bulk_downloads(&mut self) {
        if !self.bulk_downloads.waiting.is_empty() && !self.bulk_downloads.pump_queued {
            self.bulk_downloads.pump_queued = true;
            let _ = self.commands.send(Command::PumpBulkDownloads);
        }
    }

    pub(super) fn pump_bulk_downloads(&mut self) {
        self.bulk_downloads.pump_queued = false;
        if !self.privacy_ready || !self.chat_export.allowed {
            self.bulk_downloads.cancel_all();
            return;
        }
        for _ in 0..4_usize.saturating_sub(self.download_tasks.len()) {
            let Some(reference) = self.bulk_downloads.waiting.pop_front() else {
                break;
            };
            if !self
                .bulk_downloads
                .jobs
                .values()
                .any(|job| job.needs(&reference))
            {
                continue;
            }
            self.download_media_owned(reference.chat, reference.message, None, true, false);
        }
        if self.download_tasks.len() < 4 {
            self.schedule_bulk_downloads();
        }
    }

    pub(super) fn cancel_download(&mut self, chat: ChatId, message: String) {
        let key = (chat.clone(), message.clone(), None);
        let Some(task) = self.download_tasks.remove(&key) else {
            return;
        };
        task.abort.abort();
        self.downloads.remove(&key);
        self.sticker_downloads
            .remove(&(chat.clone(), message.clone()));
        self.bulk_downloads.arrived(
            &Reference {
                chat: chat.clone(),
                message: message.clone(),
            },
            &Err("Transfer cancelled".into()),
        );
        self.emit(Event::DownloadCancelled { chat, message });
        self.schedule_bulk_downloads();
    }
}

#[derive(Default)]
pub(super) struct State {
    next: u64,
    pending: HashSet<u64>,
    jobs: HashMap<u64, Arc<Job>>,
    waiting: VecDeque<Reference>,
    pump_queued: bool,
}

struct Job {
    id: u64,
    folder: PathBuf,
    indices: HashMap<Reference, usize>,
    protected: std::sync::Mutex<HashSet<PathBuf>>,
    items: std::sync::Mutex<Vec<Item>>,
    last: std::sync::Mutex<Vec<Instant>>,
    cancelled: AtomicBool,
    copy: mpsc::UnboundedSender<(usize, PathBuf)>,
    events: std::sync::mpsc::Sender<Event>,
    waker: Waker,
}

impl State {
    pub(super) fn cancel_chat(&self, chat: &str) {
        for job in self
            .jobs
            .values()
            .filter(|job| job.indices.keys().any(|item| item.chat == chat))
        {
            job.cancelled.store(true, Ordering::Release);
            let pending: Vec<_> = job
                .items
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .iter()
                .enumerate()
                .filter(|(_, item)| !item.stage.finished())
                .map(|(index, item)| (index, item.metrics))
                .collect();
            for (index, metrics) in pending {
                job.publish(index, metrics, Stage::Cancelled, None);
            }
        }
    }
    pub(super) fn protected_paths(&self) -> Vec<PathBuf> {
        self.jobs
            .values()
            .filter(|job| !job.finished())
            .flat_map(|job| {
                job.protected
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .collect()
    }
    pub(super) fn cancel_all(&mut self) {
        self.pending.clear();
        self.waiting.clear();
        for id in self.jobs.keys().copied().collect::<Vec<_>>() {
            self.cancel(id);
        }
    }

    pub(super) fn request(&mut self) -> Option<u64> {
        self.jobs.retain(|_, job| !job.finished());
        if self.jobs.len() + self.pending.len() >= 3 {
            return None;
        }
        self.next = self.next.wrapping_add(1);
        self.pending.insert(self.next);
        Some(self.next)
    }

    pub(super) fn start(
        &mut self,
        id: u64,
        folder: Option<PathBuf>,
        entries: Vec<(Item, Option<PathBuf>)>,
        events: std::sync::mpsc::Sender<Event>,
        waker: Waker,
    ) -> Vec<Reference> {
        if !self.pending.remove(&id) {
            return Vec::new();
        }
        let Some(folder) = folder else {
            return Vec::new();
        };
        if entries.is_empty() {
            return Vec::new();
        }
        let (copy, receive) = mpsc::unbounded_channel();
        let items: Vec<_> = entries.iter().map(|(item, _)| item.clone()).collect();
        let _ = events.send(Event::BatchTransfer(Update::Started(Batch {
            id,
            folder: folder.clone(),
            items: items.clone(),
        })));
        waker.wake();
        let job = Arc::new(Job {
            protected: std::sync::Mutex::new(
                entries
                    .iter()
                    .filter_map(|(_, path)| path.clone())
                    .collect(),
            ),
            id,
            folder,
            indices: items
                .iter()
                .enumerate()
                .map(|(index, item)| (item.reference.clone(), index))
                .collect(),
            last: std::sync::Mutex::new(vec![Instant::now(); items.len()]),
            items: std::sync::Mutex::new(items),
            cancelled: AtomicBool::new(false),
            copy,
            events,
            waker,
        });
        let receive = Arc::new(tokio::sync::Mutex::new(receive));
        for _ in 0..2 {
            let receive = Arc::clone(&receive);
            let weak = Arc::downgrade(&job);
            tokio::spawn(async move {
                loop {
                    let request = { receive.lock().await.recv().await };
                    let Some((index, source)) = request else {
                        return;
                    };
                    let Some(job) = weak.upgrade() else {
                        return;
                    };
                    if job.cancelled.load(Ordering::Acquire) {
                        continue;
                    }
                    let _ = tokio::task::spawn_blocking(move || job.save(index, &source)).await;
                }
            });
        }
        let mut downloads = Vec::new();
        for (index, (item, cached)) in entries.into_iter().enumerate() {
            if let Some(cached) = cached {
                job.publish(index, item.metrics, Stage::Saving, None);
                let _ = job.copy.send((index, cached));
            } else if !item.stage.finished() {
                downloads.push(item.reference);
            }
        }
        self.jobs.insert(id, job);
        downloads
    }

    pub(super) fn progress(&self, reference: &Reference, metrics: Metrics) {
        for job in self.jobs.values() {
            if let Some(&index) = job.indices.get(reference) {
                job.publish(index, metrics, Stage::Downloading, None);
            }
        }
    }

    pub(super) fn arrived(&self, reference: &Reference, result: &Result<PathBuf, String>) {
        for job in self.jobs.values() {
            let Some(&index) = job.indices.get(reference) else {
                continue;
            };
            if !job.needs(reference) {
                continue;
            }
            match result {
                Ok(path) => {
                    job.protected
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .insert(path.clone());
                    let metrics =
                        job.items.lock().unwrap_or_else(|p| p.into_inner())[index].metrics;
                    job.publish(index, metrics, Stage::Saving, None);
                    let _ = job.copy.send((index, path.clone()));
                }
                Err(_) => job.publish(index, Default::default(), Stage::Failed, None),
            }
        }
    }

    pub(super) fn cancel(&mut self, id: u64) -> Vec<Reference> {
        self.pending.remove(&id);
        let Some(job) = self.jobs.get(&id) else {
            return Vec::new();
        };
        job.cancelled.store(true, Ordering::Release);
        let active: Vec<_> = job
            .items
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.stage.finished())
            .map(|(index, item)| (index, item.clone()))
            .collect();
        for (index, item) in &active {
            job.publish(*index, item.metrics, Stage::Cancelled, None);
        }
        let jobs = &self.jobs;
        self.waiting
            .retain(|reference| jobs.values().any(|job| job.needs(reference)));
        active
            .into_iter()
            .map(|(_, item)| item.reference)
            .filter(|reference| {
                !self
                    .jobs
                    .iter()
                    .any(|(&other_id, other)| other_id != id && other.needs(reference))
            })
            .collect()
    }
}

impl Drop for State {
    fn drop(&mut self) {
        for job in self.jobs.values() {
            job.cancelled.store(true, Ordering::Release);
        }
    }
}

impl Job {
    fn finished(&self) -> bool {
        self.items
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .all(|item| item.stage.finished())
    }

    fn needs(&self, reference: &Reference) -> bool {
        if self.cancelled.load(Ordering::Acquire) {
            return false;
        }
        self.indices.get(reference).is_some_and(|&index| {
            matches!(
                self.items.lock().unwrap_or_else(|p| p.into_inner())[index].stage,
                Stage::Queued | Stage::Downloading
            )
        })
    }

    fn publish(&self, index: usize, metrics: Metrics, stage: Stage, saved_name: Option<String>) {
        let mut items = self.items.lock().unwrap_or_else(|p| p.into_inner());
        let item = &mut items[index];
        let published = stage == Stage::Complete && saved_name.is_some();
        if item.stage.finished() && !(item.stage == Stage::Cancelled && published)
            || self.cancelled.load(Ordering::Acquire) && stage != Stage::Cancelled && !published
        {
            return;
        }
        if item.stage == Stage::Saving && stage == Stage::Downloading {
            return;
        }
        let changed = item.stage != stage;
        item.metrics = metrics;
        item.stage = stage;
        let mut last = self.last.lock().unwrap_or_else(|p| p.into_inner());
        if !changed && !stage.finished() && last[index].elapsed() < Duration::from_millis(100) {
            return;
        }
        last[index] = Instant::now();
        let _ = self.events.send(Event::BatchTransfer(Update::Item {
            batch: self.id,
            index,
            metrics,
            stage,
            saved_name,
        }));
        self.waker.wake();
    }

    fn save(&self, index: usize, source: &Path) {
        let name = self.items.lock().unwrap_or_else(|p| p.into_inner())[index]
            .name
            .clone();
        let started = Instant::now();
        let mut metrics = Metrics::default();
        let result = copy_to_folder(
            source,
            &self.folder,
            &name,
            &self.cancelled,
            |received, total| {
                metrics = Metrics {
                    received,
                    total,
                    bytes_per_second: (received as f64 / started.elapsed().as_secs_f64().max(0.001))
                        as u64,
                };
                self.publish(index, metrics, Stage::Saving, None);
            },
        );
        match result {
            Ok(path) => self.publish(
                index,
                metrics,
                Stage::Complete,
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned()),
            ),
            Err(_) if self.cancelled.load(Ordering::Acquire) => {
                self.publish(index, metrics, Stage::Cancelled, None)
            }
            Err(_) => self.publish(index, metrics, Stage::Failed, None),
        }
    }
}

fn copy_to_folder(
    source: &Path,
    folder: &Path,
    name: &str,
    cancelled: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> io::Result<PathBuf> {
    use std::io::{Read, Write};
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::other("Transfer cancelled"));
    }
    let mut source = std::fs::File::open(source)?;
    let total = source.metadata()?.len();
    let mut staged = tempfile::NamedTempFile::new_in(folder)?;
    let mut buffer = vec![0_u8; 256 * 1024];
    let mut received = 0;
    progress(0, total);
    loop {
        if cancelled.load(Ordering::Acquire) {
            return Err(io::Error::other("Transfer cancelled"));
        }
        let size = source.read(&mut buffer)?;
        if size == 0 {
            break;
        }
        staged.write_all(&buffer[..size])?;
        received += size as u64;
        progress(received, total);
    }
    staged.as_file().sync_all()?;
    if cancelled.load(Ordering::Acquire) {
        return Err(io::Error::other("Transfer cancelled"));
    }
    let name = crate::safety::plain_file_name(name).replace(['/', '\\'], "_");
    let name = if name.trim().is_empty() {
        "attachment"
    } else {
        name.as_str()
    };
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let extension = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    for number in 0..10000 {
        let candidate = if number == 0 {
            name.to_owned()
        } else {
            format!("{stem} ({number}){extension}")
        };
        let destination = folder.join(candidate);
        match staged.persist_noclobber(&destination) {
            Ok(_) => return Ok(destination),
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => staged = error.file,
            Err(error) => return Err(error.error),
        }
    }
    Err(io::Error::other("Too many existing files with this name"))
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn cancelling_a_batch_preserves_other_queued_transfers() {
        use super::*;
        let root = tempfile::tempdir().unwrap();
        let (events, _received) = std::sync::mpsc::channel();
        let mut state = State::default();
        let mut ids = Vec::new();
        for name in ["first", "second"] {
            let id = state.request().unwrap();
            ids.push(id);
            let item = Item {
                reference: Reference {
                    chat: "fixture".into(),
                    message: name.into(),
                },
                name: format!("{name}.bin"),
                metrics: Default::default(),
                stage: Stage::Queued,
            };
            let references = state.start(
                id,
                Some(root.path().to_owned()),
                vec![(item, None)],
                events.clone(),
                Default::default(),
            );
            state.waiting.extend(references);
        }
        state.cancel(ids[0]);
        assert_eq!(state.waiting.len(), 1);
        assert_eq!(state.waiting.front().unwrap().message, "second");
        assert!(!state.jobs[&ids[1]].cancelled.load(Ordering::Acquire));
    }
    use super::*;

    #[test]
    fn duplicate_names_are_preserved_and_cancelled_copies_publish_nothing() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.dat");
        std::fs::write(&source, b"synthetic content").unwrap();
        let folder = root.path().join("downloads");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("report.txt"), b"keep original").unwrap();
        let cancelled = AtomicBool::new(false);
        let saved = copy_to_folder(&source, &folder, "report.txt", &cancelled, |_, _| {}).unwrap();
        assert_eq!(saved.file_name().unwrap(), "report (1).txt");
        assert_eq!(
            std::fs::read(folder.join("report.txt")).unwrap(),
            b"keep original"
        );
        cancelled.store(true, Ordering::Release);
        assert!(copy_to_folder(&source, &folder, "cancelled.txt", &cancelled, |_, _| {}).is_err());
        assert!(!folder.join("cancelled.txt").exists());
    }

    #[test]
    fn interruption_removes_partial_output_and_filename_paths_cannot_escape_the_folder() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.bin");
        std::fs::write(&source, vec![7_u8; 1024 * 1024]).unwrap();
        let folder = root.path().join("downloads");
        std::fs::create_dir(&folder).unwrap();
        let cancelled = AtomicBool::new(false);
        assert!(
            copy_to_folder(
                &source,
                &folder,
                "partial.bin",
                &cancelled,
                |received, _| {
                    if received > 0 {
                        cancelled.store(true, Ordering::Release);
                    }
                }
            )
            .is_err()
        );
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
        cancelled.store(false, Ordering::Release);
        let saved =
            copy_to_folder(&source, &folder, "../../escaped.bin", &cancelled, |_, _| {}).unwrap();
        assert_eq!(saved.parent(), Some(folder.as_path()));
        assert!(!root.path().join("escaped.bin").exists());
    }
}

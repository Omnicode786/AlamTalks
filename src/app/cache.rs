use super::*;

fn staged_paths(pending: &[Staged], protected: &mut HashSet<PathBuf>) {
    for staged in pending {
        if let Pending::File(path) | Pending::Document(path) = &staged.item {
            protected.insert(path.clone());
        }
    }
}

impl App {
    pub(super) fn maintain_media_cache(&mut self, ctx: &egui::Context) {
        if self.settings.media_cache_limit_mb == 0 {
            return;
        }
        let interval = Duration::from_secs(60);
        if let Some(at) = self.cache_policy_at {
            let remaining = interval.saturating_sub(at.elapsed());
            if !remaining.is_zero() {
                ctx.request_repaint_after(remaining);
                return;
            }
        }
        self.cache_policy_at = Some(Instant::now());
        for account in &self.accounts {
            let mut protected = HashSet::new();
            for conversation in account.conversations.values() {
                for message in &conversation.messages {
                    if let Some(path) = message
                        .content
                        .media()
                        .and_then(|media| media.path.as_ref())
                    {
                        protected.insert(path.clone());
                    }
                }
            }
            for attachment in account.attachment_drafts.values() {
                staged_paths(&attachment.pending, &mut protected);
            }
            for (key, window) in &self.conversation_windows.windows {
                if key.account != account.id.as_str() {
                    continue;
                }
                staged_paths(&window.state.pending, &mut protected);
                protected.extend(
                    window
                        .state
                        .viewer_media
                        .iter()
                        .filter_map(|item| item.path.clone()),
                );
            }
            if account.id == self.account().id {
                staged_paths(&self.pending, &mut protected);
                protected.extend(
                    self.viewer_media
                        .iter()
                        .filter_map(|item| item.path.clone()),
                );
            }
            account.backend.send(Command::MaintainMediaCache {
                limit: self
                    .settings
                    .media_cache_limit_mb
                    .saturating_mul(1024 * 1024),
                protected: protected.into_iter().collect(),
                bookmarks: account.settings.local_bookmarks.clone(),
            });
        }
        ctx.request_repaint_after(interval);
    }
}

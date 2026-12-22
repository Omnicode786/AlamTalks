//! Bounded draft checkpoint scheduling. Draft contents stay in the encrypted archive.

use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(2);

#[derive(Default)]
pub struct DraftCheckpoint {
    snapshot: Option<(String, String, String)>,
    dirty_since: Option<Instant>,
}

impl DraftCheckpoint {
    /// Returns the next wake-up delay. Zero means checkpoint the current draft.
    /// Continuous typing is saved at most once per interval, without starvation.
    pub fn observe(
        &mut self,
        account: &str,
        chat: Option<&str>,
        text: &str,
        editing: bool,
        now: Instant,
    ) -> Option<Duration> {
        let Some(chat) = chat.filter(|_| !editing) else {
            self.snapshot = None;
            self.dirty_since = None;
            return None;
        };
        let changed = self
            .snapshot
            .as_ref()
            .is_none_or(|(a, c, t)| a != account || c != chat || t != text);
        if changed {
            self.snapshot = Some((account.to_owned(), chat.to_owned(), text.to_owned()));
            self.dirty_since.get_or_insert(now);
        }
        let since = self.dirty_since?;
        let remaining = INTERVAL.saturating_sub(now.saturating_duration_since(since));
        if remaining.is_zero() {
            self.dirty_since = None;
        }
        Some(remaining)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_typing_is_checkpointed_and_idle_work_stops() {
        let mut checkpoint = DraftCheckpoint::default();
        let start = Instant::now();
        assert_eq!(
            checkpoint.observe("1", Some("chat"), "a", false, start),
            Some(INTERVAL)
        );
        assert_eq!(
            checkpoint.observe("1", Some("chat"), "ab", false, start + INTERVAL),
            Some(Duration::ZERO)
        );
        assert_eq!(
            checkpoint.observe("1", Some("chat"), "ab", false, start + INTERVAL),
            None
        );
    }

    #[test]
    fn edits_are_not_saved_as_drafts_and_account_switches_are_detected() {
        let mut checkpoint = DraftCheckpoint::default();
        let start = Instant::now();
        assert_eq!(
            checkpoint.observe("1", Some("chat"), "a", true, start),
            None
        );
        checkpoint.observe("1", Some("chat"), "a", false, start);
        checkpoint.observe("1", Some("chat"), "a", false, start + INTERVAL);
        assert_eq!(
            checkpoint.observe("2", Some("chat"), "a", false, start + INTERVAL),
            Some(INTERVAL)
        );
        assert_eq!(checkpoint.observe("2", None, "a", false, start), None);
    }
}

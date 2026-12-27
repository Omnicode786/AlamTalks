//! Small per-item transfer updates; large selections are sent only once.

use crate::internal_drag::Reference;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    pub received: u64,
    pub total: u64,
    pub bytes_per_second: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    #[default]
    Queued,
    Downloading,
    Saving,
    Complete,
    Failed,
    Cancelled,
}

impl Stage {
    pub fn finished(self) -> bool {
        matches!(self, Self::Complete | Self::Failed | Self::Cancelled)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::Downloading => "Downloading",
            Self::Saving => "Saving",
            Self::Complete => "Saved",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub reference: Reference,
    pub name: String,
    pub metrics: Metrics,
    pub stage: Stage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub folder: PathBuf,
    pub items: Vec<Item>,
}

/// Worker-only preparation is resumed in small turns, allowing sends between
/// archive lookups even for a selection containing thousands of attachments.
#[derive(Debug)]
pub struct Preparation {
    pub request: u64,
    pub folder: Option<PathBuf>,
    pub remaining: std::collections::VecDeque<Reference>,
    pub entries: Vec<(Item, Option<PathBuf>)>,
}

impl Batch {
    pub fn finished(&self) -> bool {
        self.items.iter().all(|item| item.stage.finished())
    }
    pub fn saved(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.stage == Stage::Complete)
            .count()
    }
    pub fn fraction(&self) -> f32 {
        let total: f64 = self
            .items
            .iter()
            .map(|item| item.metrics.total as f64 * 2.0)
            .sum();
        let received: f64 = self
            .items
            .iter()
            .map(|item| {
                let total = item.metrics.total as f64;
                match item.stage {
                    Stage::Complete => total * 2.0,
                    Stage::Saving => total + item.metrics.received.min(item.metrics.total) as f64,
                    _ => item.metrics.received.min(item.metrics.total) as f64,
                }
            })
            .sum();
        if total == 0.0 {
            0.0
        } else {
            (received / total).clamp(0.0, 1.0) as f32
        }
    }
}

#[derive(Clone, Debug)]
pub enum Update {
    Started(Batch),
    Item {
        batch: u64,
        index: usize,
        metrics: Metrics,
        stage: Stage,
        saved_name: Option<String>,
    },
}

pub fn apply(batches: &mut Vec<Batch>, update: Update) {
    match update {
        Update::Started(batch) => {
            while batches.len() >= 8 {
                let Some(index) = batches.iter().position(Batch::finished) else {
                    break;
                };
                batches.remove(index);
            }
            batches.push(batch);
        }
        Update::Item {
            batch,
            index,
            metrics,
            stage,
            saved_name,
        } => {
            if let Some(item) = batches
                .iter_mut()
                .find(|candidate| candidate.id == batch)
                .and_then(|batch| batch.items.get_mut(index))
            {
                // A late chunk must never resurrect a cancelled/completed item.
                if item.stage.finished()
                    && !(item.stage == Stage::Cancelled
                        && stage == Stage::Complete
                        && saved_name.is_some())
                {
                    return;
                }
                if item.stage == Stage::Saving && stage == Stage::Downloading {
                    return;
                }
                item.metrics = metrics;
                item.stage = stage;
                if let Some(name) = saved_name {
                    item.name = name;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_progress_cannot_resurrect_a_cancelled_item() {
        let item = Item {
            reference: Reference {
                chat: "fixture".into(),
                message: "m1".into(),
            },
            name: "file.txt".into(),
            metrics: Default::default(),
            stage: Stage::Cancelled,
        };
        let mut batches = vec![Batch {
            id: 1,
            folder: PathBuf::new(),
            items: vec![item],
        }];
        apply(
            &mut batches,
            Update::Item {
                batch: 1,
                index: 0,
                metrics: Metrics {
                    received: 8,
                    total: 10,
                    bytes_per_second: 2,
                },
                stage: Stage::Downloading,
                saved_name: None,
            },
        );
        assert!(batches[0].finished());
        assert_eq!(batches[0].items[0].stage, Stage::Cancelled);
    }
}

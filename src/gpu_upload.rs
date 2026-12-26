//! Pace fresh image uploads while retaining egui's existing GPU texture cache.
//! Decoding stays on the bounded image workers; cached textures never wait.

use egui::load::{ImagePoll, SizeHint, TextureLoadResult, TextureLoader, TexturePoll};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const BYTES_PER_TURN: usize = 4 * 1024 * 1024;

#[derive(Default)]
struct Budget {
    turn: u64,
    bytes: usize,
}

impl Budget {
    fn reserve(&mut self, turn: u64, bytes: usize) -> bool {
        if self.turn != turn {
            self.turn = turn;
            self.bytes = 0;
        }
        // A single large viewer image must always be able to make progress.
        if self.bytes != 0 && self.bytes.saturating_add(bytes) > BYTES_PER_TURN {
            return false;
        }
        self.bytes = self.bytes.saturating_add(bytes);
        true
    }
}

struct Paced {
    below: Vec<Arc<dyn TextureLoader + Send + Sync>>,
    ready: Mutex<HashMap<String, Vec<egui::TextureOptions>>>,
    budget: Mutex<Budget>,
}

pub fn install(ctx: &egui::Context) {
    if ctx.is_loader_installed(Paced::ID) {
        return;
    }
    let below = ctx.loaders().texture.lock().clone();
    ctx.add_texture_loader(Arc::new(Paced {
        below,
        ready: Default::default(),
        budget: Default::default(),
    }));
}

impl Paced {
    const ID: &'static str = concat!(module_path!(), "::Paced");
    fn delegate(
        &self,
        ctx: &egui::Context,
        uri: &str,
        options: egui::TextureOptions,
        size: SizeHint,
    ) -> TextureLoadResult {
        for loader in self.below.iter().rev() {
            match loader.load(ctx, uri, options, size) {
                Err(egui::load::LoadError::NotSupported) => continue,
                result => return result,
            }
        }
        Err(egui::load::LoadError::NotSupported)
    }
}

impl TextureLoader for Paced {
    fn id(&self) -> &str {
        Self::ID
    }
    fn load(
        &self,
        ctx: &egui::Context,
        uri: &str,
        options: egui::TextureOptions,
        size: SizeHint,
    ) -> TextureLoadResult {
        let cached = self
            .ready
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(uri)
            .is_some_and(|known| known.contains(&options));
        if !cached {
            match ctx.try_load_image(uri, size)? {
                ImagePoll::Pending { size } => return Ok(TexturePoll::Pending { size }),
                ImagePoll::Ready { image } => {
                    let time = ctx.input(|input| input.time);
                    // Share a short upload turn across native viewports, while
                    // allowing 120/144+ Hz presentations without a 60 Hz cap.
                    let turn = if time.is_finite() {
                        (time.max(0.0) * 240.0) as u64
                    } else {
                        ctx.cumulative_frame_nr()
                    };
                    let bytes = std::mem::size_of_val(image.pixels());
                    if !self
                        .budget
                        .lock()
                        .unwrap_or_else(|p| p.into_inner())
                        .reserve(turn, bytes)
                    {
                        ctx.request_repaint_after(std::time::Duration::from_millis(5));
                        return Ok(TexturePoll::Pending {
                            size: Some(image.source_size()),
                        });
                    }
                }
            }
        }
        let result = self.delegate(ctx, uri, options, size);
        if matches!(result, Ok(TexturePoll::Ready { .. })) && !cached {
            self.ready
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .entry(uri.to_owned())
                .or_default()
                .push(options);
        }
        result
    }

    fn forget(&self, uri: &str) {
        self.ready
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(uri);
    }
    fn forget_all(&self) {
        self.ready.lock().unwrap_or_else(|p| p.into_inner()).clear();
    }
    fn byte_size(&self) -> usize {
        self.ready
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .map(|(uri, options)| {
                uri.capacity() + options.capacity() * std::mem::size_of::<egui::TextureOptions>()
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_turns_are_bounded_and_large_images_cannot_starve() {
        let mut budget = Budget::default();
        assert!(budget.reserve(0, BYTES_PER_TURN));
        assert!(!budget.reserve(0, 16));
        assert!(budget.reserve(1, BYTES_PER_TURN * 4));
        assert!(!budget.reserve(1, 16));
        assert!(budget.reserve(2, 16));
    }

    struct Ready(Arc<egui::ColorImage>);
    impl egui::load::ImageLoader for Ready {
        fn id(&self) -> &str {
            "alamtalk-upload-fixture"
        }
        fn load(&self, _: &egui::Context, _: &str, _: SizeHint) -> egui::load::ImageLoadResult {
            Ok(ImagePoll::Ready {
                image: Arc::clone(&self.0),
            })
        }
        fn forget(&self, _: &str) {}
        fn forget_all(&self) {}
        fn byte_size(&self) -> usize {
            0
        }
    }

    #[test]
    fn cached_textures_remain_immediate_while_new_uploads_spread_across_frames() {
        let ctx = egui::Context::default();
        ctx.add_image_loader(Arc::new(Ready(Arc::new(egui::ColorImage::filled(
            [1024, 1024],
            egui::Color32::WHITE,
        )))));
        install(&ctx);
        let mut previous = None;
        for frame in 0..3 {
            let mut ready = 0;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    time: Some(frame as f64 / 60.0),
                    ..Default::default()
                },
                |ui| {
                    for index in 0..3 {
                        let poll = ui
                            .ctx()
                            .try_load_texture(
                                &format!("bytes://gpu-fixture-{index}"),
                                egui::TextureOptions::LINEAR,
                                SizeHint::default(),
                            )
                            .unwrap();
                        if let TexturePoll::Ready { texture } = poll {
                            ready += 1;
                            if index == 0 {
                                if let Some(previous) = previous {
                                    assert_eq!(texture.id, previous);
                                }
                                previous = Some(texture.id);
                            }
                        }
                    }
                },
            );
            assert_eq!(ready, frame + 1);
            output.textures_delta.clear();
        }
    }
}

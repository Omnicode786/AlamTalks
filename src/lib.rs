//! Alam Talk internals exposed for diagnostics and tests.

pub mod a11y;
pub mod account;
pub mod animation;
pub mod announcer;
pub mod app;
pub mod app_lock;
#[cfg(target_os = "linux")]
pub mod appearance;
pub mod archive;
pub mod audio;
pub mod autostart;
pub mod backdrop;
pub mod backend;
pub mod bidi;
pub mod blocking;
pub mod bounded_image;
pub mod call_audio;
pub mod call_diag;
pub mod call_tones;
pub mod calls;
pub mod camera;
#[cfg(target_os = "linux")]
pub mod clipboard;
#[cfg(any(test, feature = "demo"))]
pub mod demo;
pub mod diagnostics;
pub mod emoji;
pub mod geo;
pub mod gpu_upload;
pub mod group_admin;
pub mod i18n;
pub mod image_cache;
pub mod image_preview;
pub mod ime;
pub mod internal_drag;
pub mod local_pins;
pub mod lottie;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod markup;
pub mod media_pause;
pub mod mentions;
pub mod model;
pub mod motion;
pub mod nav;
pub mod new_group;
pub mod notify;
pub mod opener;
pub mod paths;
pub mod privacy;
pub mod proxy;
pub mod qr;
pub mod recovery;
pub mod render_clock;
pub mod safety;
pub mod settings;
pub mod single_instance;
pub mod sticker_meta;
pub mod sticker_search;
pub mod target;
pub mod theme;
pub mod timestretch;
pub mod transcript;
pub mod transfers;
pub mod transport;
pub mod ui;
pub mod updates;
pub mod util;
pub mod version;
pub mod video;
pub mod video_rate;
pub mod voice;
pub mod wallpaper;

pub mod workspace;

#[cfg(windows)]
pub mod windows_drag;

pub mod cache_policy;

pub mod windows_appearance;

pub mod global_hotkey;
pub mod shortcuts;

pub const BUILD_REVISION: &str = match option_env!("ALAMTALK_GIT_SHA") {
    Some(revision) => revision,
    None => "development",
};

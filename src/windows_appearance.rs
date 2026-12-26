//! Read-only Windows accessibility and accent integration, cached between frames.
use crate::theme::Palette;

#[cfg(all(windows, not(test)))]
mod platform {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::Graphics::Dwm::DwmGetColorizationColor;
    use windows::Win32::Graphics::Gdi::{
        COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
    };
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };

    #[derive(Clone, Copy)]
    pub struct Appearance {
        at: Instant,
        contrast: bool,
        background: egui::Color32,
        foreground: egui::Color32,
        highlight: egui::Color32,
        highlighted_text: egui::Color32,
        accent: Option<egui::Color32>,
    }

    fn color(value: u32) -> egui::Color32 {
        egui::Color32::from_rgb(value as u8, (value >> 8) as u8, (value >> 16) as u8)
    }

    pub fn read(ctx: &egui::Context) -> Appearance {
        let id = egui::Id::unique("alamtalk-windows-appearance");
        if let Some(cached) = ctx.data(|data| data.get_temp::<Appearance>(id))
            && cached.at.elapsed() < Duration::from_secs(5)
        {
            return cached;
        }
        let mut contrast = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        let mut accent = 0u32;
        let mut opaque = windows::core::BOOL::default();
        // SAFETY: Windows receives initialized structures and writable out values.
        // These APIs query preferences; they do not change system settings.
        let appearance = unsafe {
            let high = SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contrast.cbSize,
                Some((&mut contrast as *mut HIGHCONTRASTW).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .is_ok()
                && contrast.dwFlags.contains(HCF_HIGHCONTRASTON);
            let accent = DwmGetColorizationColor(&mut accent, &mut opaque)
                .ok()
                .map(|_| {
                    egui::Color32::from_rgb((accent >> 16) as u8, (accent >> 8) as u8, accent as u8)
                });
            Appearance {
                at: Instant::now(),
                contrast: high,
                background: color(GetSysColor(COLOR_WINDOW)),
                foreground: color(GetSysColor(COLOR_WINDOWTEXT)),
                highlight: color(GetSysColor(COLOR_HIGHLIGHT)),
                highlighted_text: color(GetSysColor(COLOR_HIGHLIGHTTEXT)),
                accent,
            }
        };
        ctx.data_mut(|data| data.insert_temp(id, appearance));
        appearance
    }

    pub fn high_contrast(ctx: &egui::Context) -> bool {
        read(ctx).contrast
    }

    pub fn palette(ctx: &egui::Context, mut palette: Palette, follow_accent: bool) -> Palette {
        let system = read(ctx);
        if system.contrast {
            palette.window = system.background;
            palette.panel = system.background;
            palette.surface = system.background;
            palette.surface_hover = system.background;
            palette.surface_active = system.background;
            palette.chat = system.background;
            palette.overlay = system.background;
            palette.bubble_in = system.background;
            palette.bubble_out = system.background;
            palette.outline = system.foreground;
            palette.text = system.foreground;
            palette.secondary = system.foreground;
            palette.dim = system.foreground;
            palette.link = system.foreground;
            palette.read = system.foreground;
            palette.accent = system.highlight;
            palette.accent_hover = system.highlight;
            palette.on_accent = system.highlighted_text;
            palette.shadow = egui::Color32::TRANSPARENT;
            palette.bubbles = crate::theme::BubbleStyle::WhatsApp;
        } else if follow_accent && let Some(accent) = system.accent {
            palette.accent = accent;
            palette.accent_hover = accent;
            let [r, g, b, _] = accent.to_array();
            palette.on_accent =
                if u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 > 140_000 {
                    egui::Color32::BLACK
                } else {
                    egui::Color32::WHITE
                };
        }
        palette
    }
}

#[cfg(all(windows, not(test)))]
pub use platform::{high_contrast, palette};

#[cfg(any(not(windows), test))]
pub fn high_contrast(_ctx: &egui::Context) -> bool {
    false
}
#[cfg(any(not(windows), test))]
pub fn palette(_ctx: &egui::Context, palette: Palette, _follow_accent: bool) -> Palette {
    palette
}

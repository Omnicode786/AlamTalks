//! Account-scoped forwarding gestures. Payloads contain archived references,
//! not re-encoded media; the worker rechecks permissions before sending.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::App;
use crate::model::{AccountId, Action};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Reference {
    pub chat: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payload {
    pub id: u64,
    pub account: AccountId,
    pub items: Vec<Reference>,
    pub files: Vec<PathBuf>,
    pub all_materialized: bool,
    pub label: String,
    pub thumbnail: Option<Vec<u8>>,
}

pub fn next_id() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

pub fn claim(ctx: &egui::Context, payload: &Payload) -> bool {
    ctx.data_mut(|data| {
        let handled = data.get_temp_mut_or_default::<std::collections::VecDeque<(AccountId, u64)>>(
            key().with("handled"),
        );
        let ticket = (payload.account.clone(), payload.id);
        if handled.contains(&ticket) {
            return false;
        }
        handled.push_back(ticket);
        if handled.len() > 512 {
            handled.pop_front();
        }
        true
    })
}

#[derive(Clone)]
struct Gesture {
    payload: Arc<Payload>,
    hover: Option<(egui::ViewportId, String, f64, bool)>,
    native: bool,
    finished: Option<Instant>,
    source: egui::ViewportId,
    origin: egui::Pos2,
    began: f64,
}

fn key() -> egui::Id {
    egui::Id::unique("alamtalk-internal-message-drag")
}

fn gesture(ctx: &egui::Context) -> Option<Gesture> {
    ctx.data(|data| data.get_temp(key()))
}

#[derive(Clone, Copy)]
struct Pointer {
    point: Option<egui::Pos2>,
    down: bool,
    outside: bool,
}

#[cfg(any(test, windows))]
fn local_pointer(physical: egui::Pos2, inner: egui::Rect, pixels_per_point: f32) -> egui::Pos2 {
    (physical.to_vec2() / pixels_per_point - inner.min.to_vec2()).to_pos2()
}

fn pointer(ctx: &egui::Context) -> Pointer {
    #[cfg(all(windows, not(test)))]
    {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetCursorPos, GetWindowThreadProcessId, WindowFromPoint,
        };
        let stamp = ctx.cumulative_pass_nr();
        let id = key().with(("native-pointer", ctx.viewport_id()));
        if let Some((previous, pointer)) = ctx.data(|data| data.get_temp::<(u64, Pointer)>(id))
            && previous == stamp
        {
            return pointer;
        }
        let inner = ctx.input(|input| input.viewport().inner_rect);
        let mut screen = POINT::default();
        if let Some(inner) = inner
            && unsafe { GetCursorPos(&mut screen) }.is_ok()
        {
            let window = unsafe { WindowFromPoint(screen) };
            let mut process = 0;
            unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
            let owned = process == std::process::id();
            let pointer = Pointer {
                point: owned.then(|| {
                    local_pointer(
                        egui::pos2(screen.x as f32, screen.y as f32),
                        inner,
                        ctx.pixels_per_point(),
                    )
                }),
                down: unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON.0)) } < 0,
                outside: !owned,
            };
            ctx.data_mut(|data| data.insert_temp(id, (stamp, pointer)));
            return pointer;
        }
    }
    ctx.input(|input| Pointer {
        point: input.pointer.latest_pos(),
        down: input.pointer.primary_down(),
        outside: false,
    })
}

fn file_identity(path: &std::path::Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    {
        value
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_lowercase()
    }
    #[cfg(not(windows))]
    {
        value.into_owned()
    }
}

pub fn begin(ctx: &egui::Context, payload: Payload) {
    if payload.items.is_empty() {
        return;
    }
    let source = ctx.viewport_id();
    let (origin, began) = ctx.input(|input| {
        (
            input
                .pointer
                .press_origin()
                .or(input.pointer.latest_pos())
                .unwrap_or_default(),
            input.time,
        )
    });
    ctx.data_mut(|data| {
        data.insert_temp(
            key(),
            Gesture {
                payload: Arc::new(payload),
                hover: None,
                native: false,
                finished: None,
                source,
                origin,
                began,
            },
        );
    });
    ctx.request_repaint();
}

pub fn cancel(ctx: &egui::Context) {
    let previous = gesture(ctx).map(|drag| drag.payload.id);
    ctx.data_mut(|data| {
        data.remove::<Gesture>(key());
    });
    if let Some(id) = previous {
        ctx.forget_image(&format!("bytes://alamtalk-drag-{id}.jpg"));
    }
}

pub fn active(ctx: &egui::Context) -> bool {
    gesture(ctx).is_some()
}

/// Consume an in-process OLE drop before the external-file staging path.
/// The matching native event is handled by the target drawn in this frame.
pub fn owns_files(ctx: &egui::Context, files: &[PathBuf]) -> bool {
    gesture(ctx).is_some_and(|drag| {
        drag.native && !files.is_empty() && drag.payload.files.len() == files.len() && {
            let expected: std::collections::HashSet<_> = drag
                .payload
                .files
                .iter()
                .map(|path| file_identity(path))
                .collect();
            files
                .iter()
                .all(|path| expected.contains(&file_identity(path)))
        }
    })
}

fn valid(app: &App, payload: &Payload, chat: &str) -> bool {
    !app.app_lock.is_locked()
        && app.account().id == payload.account
        && app.chat(chat).is_some_and(|chat| {
            crate::ui::dialogs::forwardable(chat) && !app.blocklist.contains(&chat.id)
        })
        && !payload.items.iter().any(|item| item.chat == chat)
        && payload
            .items
            .iter()
            .all(|item| app.chat(&item.chat).is_some_and(|source| !source.locked))
}

/// Paint a destination without changing its normal layout or taking clicks.
pub fn target(app: &mut App, ui: &egui::Ui, rect: egui::Rect, chat: &str, hover_open: bool) {
    let Some(mut drag) = gesture(ui.ctx()) else {
        return;
    };
    if !ui.is_enabled() || egui::Popup::is_any_open(ui.ctx()) {
        return;
    }
    let location = pointer(ui.ctx());
    if !drag.native
        && drag
            .finished
            .is_some_and(|at| at.elapsed() > Duration::from_millis(100) || location.down)
    {
        cancel(ui.ctx());
        return;
    }
    let (now, native_drop) = ui.input(|input| (input.time, !input.raw.dropped_files.is_empty()));
    let hovered = location
        .point
        .is_some_and(|pointer| rect.intersect(ui.clip_rect()).contains(pointer));
    let fade = ui.ctx().animate_bool_with_time(
        key().with(("target", ui.ctx().viewport_id(), chat, hover_open)),
        hovered,
        if crate::motion::reduced(ui.ctx()) {
            0.0
        } else {
            0.09
        },
    );
    if !hovered && fade <= 0.0 {
        return;
    }
    let allowed = valid(app, &drag.payload, chat);
    let color = if allowed {
        app.palette.accent
    } else {
        egui::Color32::from_rgb(210, 82, 82)
    };
    let painter = ui
        .ctx()
        .layer_painter(egui::LayerId::new(egui::Order::Foreground, key()))
        .with_clip_rect(ui.clip_rect());
    painter.rect_filled(rect.shrink(2.0), 8.0, color.gamma_multiply(0.08 * fade));
    painter.rect_stroke(
        rect.shrink(2.0),
        8.0,
        egui::Stroke::new(1.5, color.gamma_multiply(fade)),
        egui::StrokeKind::Inside,
    );
    if !hovered {
        return;
    }
    ui.ctx().set_cursor_icon(if allowed {
        egui::CursorIcon::Copy
    } else {
        egui::CursorIcon::NotAllowed
    });
    let viewport = ui.ctx().viewport_id();
    if hover_open && allowed {
        match &mut drag.hover {
            Some((view, target, since, opened)) if *view == viewport && target == chat => {
                if !*opened && now - *since >= 0.65 {
                    *opened = true;
                    app.actions.push(Action::OpenChat(chat.to_owned()));
                }
            }
            _ => drag.hover = Some((viewport, chat.to_owned(), now, false)),
        }
        ui.ctx().data_mut(|data| {
            if let Some(mut current) = data.get_temp::<Gesture>(key()) {
                current.hover = drag.hover.clone();
                data.insert_temp(key(), current);
            }
        });
        ui.ctx().request_repaint_after(Duration::from_millis(30));
    }
    let dropped = if drag.native {
        native_drop
    } else {
        !location.down
    };
    if dropped {
        // One atomic take across rows, panels and native viewports prevents
        // an overlapping destination from submitting the same gesture twice.
        let claimed = ui.ctx().data_mut(|data| {
            let drag = data.get_temp::<Gesture>(key());
            data.remove::<Gesture>(key());
            drag
        });
        if let Some(claimed) = claimed {
            ui.ctx()
                .forget_image(&format!("bytes://alamtalk-drag-{}.jpg", claimed.payload.id));
            if !allowed {
                return;
            }
            app.actions.push(Action::DropMessages {
                payload: claimed.payload,
                chat: chat.to_owned(),
            });
        }
    }
}

pub fn edge_scroll(ui: &egui::Ui) {
    if !active(ui.ctx()) {
        return;
    }
    let pointer = pointer(ui.ctx()).point;
    let dt = ui.input(|input| input.stable_dt.min(0.05));
    let rect = ui.clip_rect();
    if let Some(pointer) = pointer
        && rect.contains(pointer)
    {
        let edge = 44.0;
        let speed = if pointer.y < rect.top() + edge {
            (rect.top() + edge - pointer.y) / edge
        } else if pointer.y > rect.bottom() - edge {
            -(pointer.y - rect.bottom() + edge) / edge
        } else {
            0.0
        };
        if speed != 0.0 {
            ui.scroll_with_delta_animation(
                egui::vec2(0.0, speed * 600.0 * dt),
                egui::style::ScrollAnimation::none(),
            );
            ui.ctx().request_repaint();
        }
    }
}

/// Finish after all targets have seen this frame; paint only in the viewport
/// containing the pointer. Crossing a native boundary retains the same payload.
pub fn paint(app: &mut App, ui: &mut egui::Ui) {
    if ui
        .ctx()
        .data_mut(|data| data.remove_temp::<bool>(key().with("native-error")))
        .unwrap_or(false)
    {
        app.toast_error("Could not drag the attachment");
    }
    let Some(mut drag) = gesture(ui.ctx()) else {
        return;
    };
    if app.app_lock.is_locked()
        || drag
            .finished
            .is_some_and(|at| at.elapsed() > Duration::from_secs(2))
    {
        cancel(ui.ctx());
        return;
    }
    let location = pointer(ui.ctx());
    let (escape, gone) = ui.input(|input| {
        (
            input.key_pressed(egui::Key::Escape),
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::PointerGone)),
        )
    });
    if escape {
        cancel(ui.ctx());
        return;
    }
    let viewports: Vec<_> = ui.input(|input| input.raw.viewports.keys().copied().collect());
    let wait =
        if crate::motion::reduced(ui.ctx()) || crate::motion::screen_reader_attached(ui.ctx()) {
            crate::motion::STEP
        } else {
            Duration::from_millis(8)
        };
    for viewport in viewports {
        ui.ctx().request_repaint_after_for(wait, viewport);
    }
    if !location.down && !drag.native {
        // Give the destination native viewport a turn to claim this release.
        // It may not receive mouse events while Windows captures the source.
        if drag
            .finished
            .is_some_and(|finished| finished.elapsed() > Duration::from_millis(100))
        {
            cancel(ui.ctx());
            return;
        }
        if drag.finished.is_none() {
            drag.finished = Some(Instant::now());
            ui.ctx()
                .data_mut(|data| data.insert_temp(key(), drag.clone()));
        }
    }
    #[cfg(windows)]
    if (gone || location.outside)
        && location.down
        && !drag.native
        && drag.payload.all_materialized
        && !drag.payload.files.is_empty()
    {
        drag.native = true;
        ui.ctx()
            .data_mut(|data| data.insert_temp(key(), drag.clone()));
        app.actions
            .push(Action::DragFiles(drag.payload.files.clone()));
    }
    #[cfg(not(windows))]
    let _ = (gone, location.outside);
    if drag.native {
        return;
    }
    let Some(pointer) = location.point else {
        return;
    };
    let elapsed = ui.input(|input| input.time) - drag.began;
    let motion = if crate::motion::reduced(ui.ctx()) || ui.ctx().viewport_id() != drag.source {
        1.0
    } else {
        (elapsed / 0.16).clamp(0.0, 1.0) as f32
    };
    let ease = 1.0 - (1.0 - motion).powi(3);
    let target = pointer + egui::vec2(18.0, 18.0);
    let at = drag.origin + (target - drag.origin) * ease;
    let rect = egui::Rect::from_min_size(at, egui::vec2(230.0, 58.0) * (0.86 + 0.14 * ease));
    if motion < 1.0 {
        ui.ctx().request_repaint();
    }
    let layer = egui::LayerId::new(egui::Order::Tooltip, key());
    let painter = ui.ctx().layer_painter(layer);
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, 3.0)),
        10.0,
        egui::Color32::from_black_alpha(70),
    );
    painter.rect_filled(rect, 10.0, app.palette.panel);
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(1.0, app.palette.accent),
        egui::StrokeKind::Inside,
    );
    let painter = painter.with_clip_rect(rect);
    painter.text(
        rect.left_top() + egui::vec2(54.0, 10.0),
        egui::Align2::LEFT_TOP,
        &drag.payload.label,
        egui::FontId::proportional(12.0),
        app.palette.text,
    );
    painter.text(
        rect.left_top() + egui::vec2(54.0, 31.0),
        egui::Align2::LEFT_TOP,
        format!("Forward {} item(s)", drag.payload.items.len()),
        egui::FontId::proportional(11.0),
        app.palette.secondary,
    );
    let icon = egui::Rect::from_min_size(rect.min + egui::vec2(8.0, 10.0), egui::vec2(36.0, 36.0));
    let overlay = ui.new_child(egui::UiBuilder::new().layer_id(layer).max_rect(icon));
    if let Some(bytes) = &drag.payload.thumbnail {
        let uri = format!("bytes://alamtalk-drag-{}.jpg", drag.payload.id);
        crate::image_cache::include(ui.ctx(), &uri, bytes);
        egui::Image::new(uri)
            .fit_to_exact_size(icon.size())
            .paint_at(&overlay, icon);
    } else {
        crate::theme::paint_icon(
            &overlay,
            crate::theme::Icon::Forward,
            icon,
            24.0,
            app.palette.accent,
        );
    }
}

#[cfg(windows)]
pub fn native_ticket(ctx: &egui::Context, paths: &[PathBuf]) -> Option<u64> {
    gesture(ctx)
        .filter(|drag| drag.native && drag.payload.files == paths)
        .map(|drag| drag.payload.id)
}

#[cfg(windows)]
pub fn native_finished(
    ctx: &egui::Context,
    source: egui::ViewportId,
    ticket: Option<u64>,
    failed: bool,
) {
    // OLE consumes the release inside its loop. Reset only its source view.
    ctx.input_mut_for(source, |input| input.pointer = Default::default());
    if failed {
        ctx.data_mut(|data| data.insert_temp(key().with("native-error"), true));
        ctx.request_repaint();
    }
    if let Some(mut drag) = gesture(ctx)
        && drag.native
        && ticket == Some(drag.payload.id)
    {
        drag.finished = Some(Instant::now());
        ctx.data_mut(|data| data.insert_temp(key(), drag));
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(account: AccountId) -> Payload {
        Payload {
            id: next_id(),
            account,
            items: vec![Reference {
                chat: "1@s.whatsapp.net".into(),
                message: "fixture".into(),
            }],
            files: Vec::new(),
            all_materialized: false,
            label: "Synthetic drag".into(),
            thumbnail: None,
        }
    }

    #[test]
    fn pointer_coordinates_follow_each_native_viewports_scale_and_origin() {
        let inner = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::vec2(300.0, 200.0));
        for scale in [1.0, 1.25, 2.0] {
            let physical = egui::pos2(140.0 * scale, 250.0 * scale);
            assert_eq!(
                local_pointer(physical, inner, scale),
                egui::pos2(40.0, 50.0)
            );
        }
    }

    #[test]
    fn destinations_recheck_account_permissions_and_source() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(
            crate::paths::AppDirs::under(root.path()),
            Default::default(),
        );
        app.chats.push(crate::model::Chat::new(
            "1@s.whatsapp.net".into(),
            "Source".into(),
        ));
        app.chats.push(crate::model::Chat::new(
            "2@s.whatsapp.net".into(),
            "Destination".into(),
        ));
        let mut drag = payload(app.account().id.clone());
        assert!(valid(&app, &drag, "2@s.whatsapp.net"));
        assert!(!valid(&app, &drag, "1@s.whatsapp.net"));
        app.chats.last_mut().unwrap().read_only = true;
        assert!(!valid(&app, &drag, "2@s.whatsapp.net"));
        app.chats.last_mut().unwrap().read_only = false;
        app.chats.last_mut().unwrap().locked = true;
        assert!(!valid(&app, &drag, "2@s.whatsapp.net"));
        app.chats.last_mut().unwrap().locked = false;
        drag.account = AccountId("another-account".into());
        assert!(!valid(&app, &drag, "2@s.whatsapp.net"));
    }

    #[test]
    fn a_release_can_be_claimed_by_only_one_overlapping_target() {
        let root = tempfile::tempdir().unwrap();
        let (mut app, _) = App::headless(
            crate::paths::AppDirs::under(root.path()),
            Default::default(),
        );
        app.chats.push(crate::model::Chat::new(
            "1@s.whatsapp.net".into(),
            "Source".into(),
        ));
        app.chats.push(crate::model::Chat::new(
            "2@s.whatsapp.net".into(),
            "Destination".into(),
        ));
        let ctx = egui::Context::default();
        begin(&ctx, payload(app.account().id.clone()));
        for pressed in [true, false] {
            let input = egui::RawInput {
                events: vec![
                    egui::Event::PointerMoved(egui::pos2(40.0, 40.0)),
                    egui::Event::PointerButton {
                        pos: egui::pos2(40.0, 40.0),
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0));
                target(&mut app, ui, rect, "2@s.whatsapp.net", false);
                target(&mut app, ui, rect, "2@s.whatsapp.net", false);
            });
            output.textures_delta.clear();
        }
        assert_eq!(
            app.actions
                .iter()
                .filter(|action| matches!(action, Action::DropMessages { .. }))
                .count(),
            1
        );
        assert!(!active(&ctx));
    }

    #[test]
    fn duplicate_delivery_of_one_gesture_is_ignored_but_another_gesture_is_allowed() {
        let ctx = egui::Context::default();
        let first = payload(AccountId::first());
        assert!(claim(&ctx, &first));
        assert!(!claim(&ctx, &first.clone()));
        assert!(claim(&ctx, &payload(AccountId::first())));
    }

    #[test]
    fn cancellation_does_not_claim_an_external_file_drop() {
        let ctx = egui::Context::default();
        begin(&ctx, payload(AccountId::first()));
        assert!(!owns_files(&ctx, &[PathBuf::from("unrelated.txt")]));
        cancel(&ctx);
        assert!(!active(&ctx));
    }
}

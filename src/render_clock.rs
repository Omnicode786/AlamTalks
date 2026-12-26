//! One render clock for the shared texture caches across native viewports.

#[derive(Clone, Copy)]
struct RenderClock {
    frame: u64,
    pass: u64,
}

pub fn begin(ctx: &egui::Context) {
    if ctx.viewport_id() != egui::ViewportId::ROOT {
        return;
    }
    let clock = RenderClock {
        frame: ctx.cumulative_frame_nr(),
        pass: ctx.cumulative_pass_nr(),
    };
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("alamtalk-render-clock"), clock));
}

fn current(ctx: &egui::Context) -> Option<RenderClock> {
    ctx.data(|data| data.get_temp(egui::Id::unique("alamtalk-render-clock")))
}

pub fn frame(ctx: &egui::Context) -> u64 {
    current(ctx).map_or_else(|| ctx.cumulative_frame_nr(), |clock| clock.frame)
}

pub fn pass(ctx: &egui::Context) -> u64 {
    current(ctx).map_or_else(|| ctx.cumulative_pass_nr(), |clock| clock.pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_views_share_the_main_pass_for_texture_visibility() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |ui| begin(ui.ctx()));
        output.textures_delta.clear();
        let root_clock = (frame(&ctx), pass(&ctx));
        let child = egui::ViewportId::from_hash_of("synthetic-child");
        let mut input = egui::RawInput {
            viewport_id: child,
            ..Default::default()
        };
        input.viewports.insert(child, Default::default());
        let mut output = ctx.run_ui(input, |ui| {
            begin(ui.ctx());
            assert_eq!((frame(ui.ctx()), pass(ui.ctx())), root_clock);
        });
        output.textures_delta.clear();
    }
}

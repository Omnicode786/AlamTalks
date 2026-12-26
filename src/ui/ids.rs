//! Scope interactive widget state to one native viewport.
//! Shared media, font and texture caches keep their existing global keys.

use std::cell::Cell;
use std::fmt::Debug;
use std::hash::Hash;

thread_local! {
    static VIEWPORT: Cell<egui::ViewportId> = const { Cell::new(egui::ViewportId::ROOT) };
}

pub struct ViewportScope {
    previous: egui::ViewportId,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Drop for ViewportScope {
    fn drop(&mut self) {
        VIEWPORT.with(|viewport| viewport.set(self.previous));
    }
}

pub fn enter(viewport: egui::ViewportId) -> ViewportScope {
    ViewportScope {
        previous: VIEWPORT.with(|current| current.replace(viewport)),
        _thread: std::marker::PhantomData,
    }
}

pub fn view(ctx: &egui::Context) -> egui::ViewportId {
    VIEWPORT.with(|current| {
        if current.get() == egui::ViewportId::ROOT {
            ctx.viewport_id()
        } else {
            current.get()
        }
    })
}

pub fn active(ctx: &egui::Context) -> egui::ViewportId {
    let viewport = ctx.viewport_id();
    ctx.data(|data| {
        data.get_temp(egui::Id::unique((
            "alamtalk-active-view",
            viewport,
        )))
    })
    .unwrap_or(viewport)
}

pub fn set_active(ctx: &egui::Context, view: egui::ViewportId) {
    let viewport = ctx.viewport_id();
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::unique(("alamtalk-active-view", viewport)),
            view,
        )
    });
}

pub fn unique(source: impl Hash + Debug) -> egui::Id {
    let root = egui::Id::unique(source);
    VIEWPORT.with(|viewport| {
        let viewport = viewport.get();
        if viewport == egui::ViewportId::ROOT {
            root
        } else {
            root.with(viewport)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_input_ownership_can_be_read_and_updated_inside_a_frame() {
        let ctx = egui::Context::default();
        let child = egui::ViewportId::from_hash_of("split-input-fixture");
        let mut output = ctx.run_ui(Default::default(), |ui| {
            assert_eq!(active(ui.ctx()), egui::ViewportId::ROOT);
            set_active(ui.ctx(), child);
            assert_eq!(active(ui.ctx()), child);
            set_active(ui.ctx(), egui::ViewportId::ROOT);
            assert_eq!(active(ui.ctx()), egui::ViewportId::ROOT);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn widget_state_is_independent_and_nested_scopes_restore_the_parent() {
        let root = unique("composer-text");
        let a = egui::ViewportId::from_hash_of("a");
        let b = egui::ViewportId::from_hash_of("b");
        {
            let _a = enter(a);
            let first = unique("composer-text");
            assert_ne!(first, root);
            {
                let _b = enter(b);
                assert_ne!(unique("composer-text"), first);
            }
            assert_eq!(unique("composer-text"), first);
        }
        assert_eq!(unique("composer-text"), root);
    }
}

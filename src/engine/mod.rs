pub mod cloth;
pub mod hero_bg;
pub mod renderer;

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::WritableExt;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlAnchorElement, HtmlCanvasElement};

use crate::engine::cloth::ClothSim;
use crate::engine::renderer::{render_scene, AmbientParticle};
use crate::state::DesignState;

/// Shared pointer state pushed from DOM events into the live Verlet loop.
#[derive(Default, Clone, Copy)]
pub struct PointerState {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub down: bool,
}

/// Handle returned to Dioxus components so they can push live state updates without restarting RAF.
#[derive(Clone)]
pub struct EngineHandle {
    pub state: Rc<RefCell<DesignState>>,
    pub pointer: Rc<RefCell<PointerState>>,
    pub stop_flag: Rc<RefCell<bool>>,
    pub trigger_gust: Rc<RefCell<bool>>,
}

impl EngineHandle {
    pub fn new(initial: DesignState) -> Self {
        Self {
            state: Rc::new(RefCell::new(initial)),
            pointer: Rc::new(RefCell::new(PointerState::default())),
            stop_flag: Rc::new(RefCell::new(false)),
            trigger_gust: Rc::new(RefCell::new(false)),
        }
    }

    pub fn update_state(&self, s: DesignState) {
        *self.state.borrow_mut() = s;
    }

    pub fn pulse_gust(&self) {
        *self.trigger_gust.borrow_mut() = true;
    }

    pub fn stop(&self) {
        *self.stop_flag.borrow_mut() = true;
    }
}

/// Mounts the 60fps Rust/WASM Verlet cloth + procedural couture shader engine on a `<canvas>`.
pub fn start_cloth_engine(
    canvas_id: String,
    handle: EngineHandle,
    runway_mode: bool,
    mut fps_out: dioxus::prelude::Signal<u32>,
) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(el) = document.get_element_by_id(&canvas_id) else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    let rect = canvas.get_bounding_client_rect();
    let init_w = rect.width().max(320.0);
    let init_h = rect.height().max(320.0);
    let init_state = handle.state.borrow().clone();

    let mut sim = ClothSim::new(init_w, init_h, &init_state);
    let mut particles = AmbientParticle::seed_all(58, init_w, init_h);

    let mut last_ms = window.performance().map(|p| p.now()).unwrap_or(0.0);
    let mut fps_accum = 0.0;
    let mut fps_frames = 0u32;

    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();

    *g.borrow_mut() = Some(Closure::new(move || {
        if *handle.stop_flag.borrow() {
            let _ = f.borrow_mut().take();
            return;
        }
        let Some(win) = web_sys::window() else { return };
        let now_ms = win.performance().map(|p| p.now()).unwrap_or(last_ms + 16.6);
        let dt = ((now_ms - last_ms) * 0.001).clamp(0.004, 0.05);
        last_ms = now_ms;

        // Track FPS smoothly every 0.5s
        fps_accum += dt;
        fps_frames += 1;
        if fps_accum >= 0.5 {
            let fps = (fps_frames as f64 / fps_accum).round() as u32;
            fps_out.set(fps.min(144));
            fps_accum = 0.0;
            fps_frames = 0;
        }

        let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
        let rect = canvas.get_bounding_client_rect();
        let w = rect.width().max(260.0);
        let h = rect.height().max(260.0);
        let tw = (w * dpr) as u32;
        let th = (h * dpr) as u32;

        let state = handle.state.borrow().clone();

        // Rebuild mesh topology if canvas resized or silhouette/length/pleats changed
        let size_changed = canvas.width() != tw || canvas.height() != th;
        let topo_changed = sim.silhouette != state.silhouette
            || (sim.skirt_length - state.skirt_length).abs() > 0.02
            || (sim.pleat_depth - state.pleat_depth).abs() > 0.04;

        if size_changed {
            canvas.set_width(tw);
            canvas.set_height(th);
        }
        if size_changed || topo_changed {
            sim.rebuild(w, h, &state);
            if size_changed {
                particles = AmbientParticle::seed_all(58, w, h);
            }
        }

        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

        let mut ptr = *handle.pointer.borrow();
        // Inject dramatic atelier wind gust burst if requested
        if *handle.trigger_gust.borrow() {
            *handle.trigger_gust.borrow_mut() = false;
            for p in sim.particles.iter_mut() {
                if !p.pinned {
                    p.ox -= 14.0;
                    p.oz += 6.0;
                }
            }
        }

        sim.step(
            dt,
            &state,
            runway_mode,
            ptr.down,
            ptr.x,
            ptr.y,
            ptr.vx,
            ptr.vy,
        );
        // Decay pointer velocity
        ptr.vx *= 0.80;
        ptr.vy *= 0.80;
        *handle.pointer.borrow_mut() = ptr;

        let light_x = if ptr.x > 1.0 && !runway_mode {
            ptr.x
        } else {
            w * 0.5 + (sim.time * 0.6).sin() * w * 0.25
        };
        let light_y = if ptr.y > 1.0 && !runway_mode {
            ptr.y
        } else {
            h * 0.25
        };

        render_scene(
            &ctx,
            &sim,
            &mut particles,
            &state,
            runway_mode,
            light_x,
            light_y,
            dt,
        );

        if let Some(cb) = f.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    if let Some(cb) = g.borrow().as_ref() {
        let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
    };
}

/// Export the live couture canvas as a high-resolution PNG snapshot download.
pub fn export_canvas_png(canvas_id: &str, filename: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Some(el) = document.get_element_by_id(canvas_id) else {
        return false;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return false;
    };
    let Ok(data_url) = canvas.to_data_url_with_type("image/png") else {
        return false;
    };
    let Ok(a_el) = document.create_element("a") else {
        return false;
    };
    let Ok(anchor) = a_el.dyn_into::<HtmlAnchorElement>() else {
        return false;
    };
    anchor.set_href(&data_url);
    anchor.set_download(filename);
    anchor.click();
    true
}

/// Export an SVG or JSON tech-pack file for download.
pub fn download_text_file(content: &str, filename: &str, mime: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(content));
    let props = web_sys::BlobPropertyBag::new();
    props.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props) else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Ok(a_el) = document.create_element("a") else {
        return false;
    };
    let Ok(anchor) = a_el.dyn_into::<HtmlAnchorElement>() else {
        return false;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    true
}

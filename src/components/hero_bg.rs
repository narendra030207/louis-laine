use std::cell::RefCell;
use std::rc::Rc;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[cfg(target_arch = "wasm32")]
type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;

#[cfg(target_arch = "wasm32")]
struct RibbonNode {
    phase: f64,
    amp: f64,
    freq: f64,
    y_ratio: f64,
    speed: f64,
    width: f64,
}

/// Runs a lush, low-overhead ambient silk ribbon & golden ember animation on the Home hero canvas (Web only).
#[cfg(target_arch = "wasm32")]
pub fn start_hero_bg(canvas_id: String, stop_flag: Rc<RefCell<bool>>) {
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

    let ribbons = vec![
        RibbonNode {
            phase: 0.0,
            amp: 46.0,
            freq: 2.2,
            y_ratio: 0.32,
            speed: 0.32,
            width: 1.4,
        },
        RibbonNode {
            phase: 1.7,
            amp: 68.0,
            freq: 1.7,
            y_ratio: 0.54,
            speed: 0.24,
            width: 1.0,
        },
        RibbonNode {
            phase: 3.1,
            amp: 52.0,
            freq: 2.6,
            y_ratio: 0.72,
            speed: 0.40,
            width: 0.9,
        },
        RibbonNode {
            phase: 4.5,
            amp: 38.0,
            freq: 3.1,
            y_ratio: 0.22,
            speed: 0.28,
            width: 0.75,
        },
    ];

    let start_ms = window.performance().map(|p| p.now()).unwrap_or(0.0);

    let f: RafCallback = Rc::new(RefCell::new(None));
    let g = f.clone();

    *g.borrow_mut() = Some(Closure::new(move || {
        if *stop_flag.borrow() {
            let _ = f.borrow_mut().take();
            return;
        }
        let Some(win) = web_sys::window() else { return };
        let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
        let rect = canvas.get_bounding_client_rect();
        let w = rect.width().max(1.0);
        let h = rect.height().max(1.0);
        let target_w = (w * dpr) as u32;
        let target_h = (h * dpr) as u32;
        if canvas.width() != target_w || canvas.height() != target_h {
            canvas.set_width(target_w);
            canvas.set_height(target_h);
        }
        let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, w, h);

        let now = win.performance().map(|p| p.now()).unwrap_or(start_ms);
        let t = (now - start_ms) * 0.001;

        for rib in &ribbons {
            ctx.begin_path();
            let steps = 48;
            for i in 0..=steps {
                let u = i as f64 / steps as f64;
                let x = u * w;
                let y = h * rib.y_ratio
                    + (u * rib.freq * std::f64::consts::PI + t * rib.speed + rib.phase).sin()
                        * rib.amp
                    + (u * 5.2 - t * rib.speed * 0.8).cos() * (rib.amp * 0.25);
                if i == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            ctx.set_stroke_style_str("rgba(212, 175, 106, 0.14)");
            ctx.set_line_width(rib.width);
            ctx.stroke();
        }

        for i in 0..18 {
            let fi = i as f64;
            let px = ((fi * 0.193 + t * 0.012 * (1.0 + (fi % 3.0) * 0.3)).fract()) * w;
            let py = ((fi * 0.317 - t * 0.016).rem_euclid(1.0)) * h;
            let r = 1.2 + (fi % 4.0) * 0.9;
            let alpha = 0.08 + 0.16 * (t * 1.4 + fi).sin().abs();
            ctx.set_fill_style_str(&format!("rgba(240, 211, 153, {:.3})", alpha));
            ctx.begin_path();
            let _ = ctx.arc(px, py, r, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }

        if let Some(cb) = f.borrow().as_ref() {
            let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    if let Some(cb) = g.borrow().as_ref() {
        let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
    };
}

/// No-op on non-WASM targets (Android / iOS / Desktop) so `web_sys` never panics on launch.
#[cfg(not(target_arch = "wasm32"))]
pub fn start_hero_bg(_canvas_id: String, _stop_flag: Rc<RefCell<bool>>) {}

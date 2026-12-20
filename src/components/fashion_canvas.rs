use dioxus::prelude::*;

use crate::engine::{start_cloth_engine, EngineHandle};
use crate::state::DesignState;

/// Reusable live interactive Verlet cloth & shader `<canvas>` component.
/// Supports mouse/touch swirl dragging, real-time state updates, and automatic RAF cleanup on unmount.
#[component]
pub fn FashionCanvas(
    canvas_id: String,
    design: Signal<DesignState>,
    #[props(default = false)] runway_mode: bool,
    #[props(default = true)] show_hud: bool,
    #[props(default)] gust_counter: Option<Signal<u32>>,
) -> Element {
    let fps = use_signal(|| 60u32);
    let handle_sig = use_signal(|| EngineHandle::new(design()));

    // Start the RAF simulation loop once after mount, and stop cleanly on drop.
    let cid = canvas_id.clone();
    use_effect(move || {
        let handle = handle_sig();
        *handle.stop_flag.borrow_mut() = false;
        start_cloth_engine(cid.clone(), handle, runway_mode, fps);
    });

    // Sync Dioxus reactive DesignState changes into the engine without restarting RAF.
    use_effect(move || {
        let current = design();
        handle_sig().update_state(current);
    });

    // Trigger wind gust when parent increments gust_counter.
    use_effect(move || {
        if let Some(gc) = gust_counter {
            if gc() > 0 {
                handle_sig().pulse_gust();
            }
        }
    });

    // Ensure RAF loop halts when navigating away.
    use_drop(move || {
        handle_sig().stop();
    });

    let cid_ev = canvas_id.clone();
    let cid_mv = canvas_id.clone();
    let cid_tm = canvas_id.clone();
    let cid_ts = canvas_id.clone();

    let update_ptr = move |id: &str, client_x: f64, client_y: f64, is_down: Option<bool>| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(el) = doc.get_element_by_id(id) {
                let rect = el.get_bounding_client_rect();
                let x = client_x - rect.left();
                let y = client_y - rect.top();
                let h = handle_sig();
                let mut p = h.pointer.borrow_mut();
                p.vx = (x - p.x).clamp(-35.0, 35.0);
                p.vy = (y - p.y).clamp(-35.0, 35.0);
                p.x = x;
                p.y = y;
                if let Some(d) = is_down {
                    p.down = d;
                }
            }
        }
    };

    let current = design();
    let vertices = crate::engine::cloth::COLS * crate::engine::cloth::ROWS;

    rsx! {
        div { class: "fashion-canvas-host",
            canvas {
                id: "{canvas_id}",
                class: "fashion-canvas",
                onmousedown: move |e| {
                    let coords = e.client_coordinates();
                    update_ptr(&cid_ev, coords.x, coords.y, Some(true));
                },
                onmousemove: move |e| {
                    let coords = e.client_coordinates();
                    update_ptr(&cid_mv, coords.x, coords.y, None);
                },
                onmouseup: move |_| {
                    handle_sig().pointer.borrow_mut().down = false;
                },
                onmouseleave: move |_| {
                    let h = handle_sig();
                    let mut p = h.pointer.borrow_mut();
                    p.down = false;
                    p.x = 0.0;
                    p.y = 0.0;
                },
                ontouchstart: move |e| {
                    if let Some(t) = e.data().touches().into_iter().next() {
                        let coords = t.client_coordinates();
                        update_ptr(&cid_ts, coords.x, coords.y, Some(true));
                    }
                },
                ontouchmove: move |e| {
                    if let Some(t) = e.data().touches().into_iter().next() {
                        let coords = t.client_coordinates();
                        update_ptr(&cid_tm, coords.x, coords.y, Some(true));
                    }
                },
                ontouchend: move |_| {
                    handle_sig().pointer.borrow_mut().down = false;
                },
            }

            if show_hud {
                div { class: "stage-hud-top",
                    div { class: "hud-badge",
                        span { class: "ll-dot-live" }
                        span { "{current.silhouette.code()}" }
                        strong { "{current.fabric.label()}" }
                    }
                    div { class: "hud-badge",
                        strong { "{fps} FPS" }
                        span { "•" }
                        span { "{vertices} verts" }
                    }
                }
            }
        }
    }
}

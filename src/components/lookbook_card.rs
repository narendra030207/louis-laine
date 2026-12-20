use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::state::{LookbookPreset, Silhouette};

/// Lazy-loading couture lookbook card powered by real `IntersectionObserver`,
/// animated shimmer skeleton, blur-to-sharp reveal, and inline SVG garment silhouette art.
#[component]
pub fn LookbookCard(
    preset: LookbookPreset,
    index: usize,
    on_open: EventHandler<LookbookPreset>,
) -> Element {
    let mut revealed = use_signal(|| false);
    let mut loaded = use_signal(|| false);
    let card_id = format!("look-card-{}", preset.id);

    // Real IntersectionObserver lazy reveal
    let cid = card_id.clone();
    use_effect(move || {
        let Some(window) = web_sys::window() else {
            revealed.set(true);
            loaded.set(true);
            return;
        };
        let Some(doc) = window.document() else {
            revealed.set(true);
            loaded.set(true);
            return;
        };
        let Some(target) = doc.get_element_by_id(&cid) else {
            revealed.set(true);
            loaded.set(true);
            return;
        };

        let delay_ms = 120 + (index % 4) * 110;
        let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
            move |entries: js_sys::Array, observer: web_sys::IntersectionObserver| {
                if let Some(entry_val) = entries.iter().next() {
                    if let Ok(entry) = entry_val.dyn_into::<web_sys::IntersectionObserverEntry>() {
                        if entry.is_intersecting() {
                            revealed.set(true);
                            let load_cb = Closure::once(move || {
                                loaded.set(true);
                            });
                            if let Some(win) = web_sys::window() {
                                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                                    load_cb.as_ref().unchecked_ref(),
                                    delay_ms as i32,
                                );
                            }
                            load_cb.forget();
                            observer.disconnect();
                        }
                    }
                }
            },
        );

        let init = web_sys::IntersectionObserverInit::new();
        init.set_threshold(&JsValue::from_f64(0.12));
        if let Ok(observer) =
            web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
        {
            observer.observe(&target);
            // Keep closure alive for the lazy reveal callback.
            cb.forget();
            let _ = Rc::new(observer);
        } else {
            revealed.set(true);
            loaded.set(true);
        }
    });

    let dress_path = silhouette_svg_path(preset.silhouette);
    let card_class = if revealed() {
        "look-card revealed"
    } else {
        "look-card"
    };
    let skel_class = if loaded() {
        "look-card-skeleton hidden"
    } else {
        "look-card-skeleton"
    };
    let grad_id = format!("look-grad-{}", preset.id);
    let preset_click = preset.clone();

    rsx! {
        div { class: "look-card-wrapper",
            article {
                id: "{card_id}",
                class: "{card_class}",
                style: "transition-delay: {(index % 4) * 70}ms;",
                onclick: move |_| on_open.call(preset_click.clone()),

                div { class: "look-card-media",
                    span { class: "look-card-badge", "{preset.code}" }
                    span {
                        class: "look-card-swatch-dot",
                        style: "background: {preset.primary_hex};",
                    }
                    div { class: "{skel_class}" }

                    // Lazy-rendered procedural haute-couture silhouette vector artwork
                    if loaded() {
                        svg {
                            view_box: "0 0 240 310",
                            width: "215",
                            height: "285",
                            style: "filter: drop-shadow(0 18px 30px rgba(0,0,0,0.65)); animation: heroFadeUp 0.6s cubic-bezier(0.22,1,0.36,1) both;",
                            defs {
                                linearGradient {
                                    id: "{grad_id}",
                                    x1: "0%",
                                    y1: "0%",
                                    x2: "100%",
                                    y2: "100%",
                                    stop { offset: "0%", stop_color: "{preset.primary_hex}", stop_opacity: "0.96" }
                                    stop { offset: "48%", stop_color: "{preset.accent_hex}", stop_opacity: "0.78" }
                                    stop { offset: "100%", stop_color: "{preset.primary_hex}", stop_opacity: "0.98" }
                                }
                            }
                            // Subtle editorial halo ring
                            circle {
                                cx: "120",
                                cy: "140",
                                r: "86",
                                fill: "none",
                                stroke: "{preset.accent_hex}",
                                stroke_opacity: "0.2",
                                stroke_width: "0.9",
                                stroke_dasharray: "4 6",
                            }
                            // Mannequin head & pedestal line
                            line {
                                x1: "120",
                                y1: "36",
                                x2: "120",
                                y2: "286",
                                stroke: "{preset.accent_hex}",
                                stroke_opacity: "0.35",
                                stroke_width: "1.2",
                            }
                            ellipse {
                                cx: "120",
                                cy: "34",
                                rx: "9",
                                ry: "13",
                                fill: "rgba(246,240,230,0.22)",
                                stroke: "{preset.accent_hex}",
                                stroke_opacity: "0.55",
                                stroke_width: "1",
                            }
                            // Couture silhouette body
                            path {
                                d: "{dress_path}",
                                fill: "url(#{grad_id})",
                                stroke: "{preset.accent_hex}",
                                stroke_opacity: "0.65",
                                stroke_width: "1.2",
                            }
                            // Sculpted pleat fold lines
                            path {
                                d: "M120 112 L120 264 M104 114 L92 262 M136 114 L148 262",
                                fill: "none",
                                stroke: "rgba(255,250,240,0.22)",
                                stroke_width: "0.9",
                            }
                            // Pedestal base ellipse
                            ellipse {
                                cx: "120",
                                cy: "286",
                                rx: "34",
                                ry: "5",
                                fill: "none",
                                stroke: "{preset.accent_hex}",
                                stroke_opacity: "0.45",
                                stroke_width: "1",
                            }
                        }
                    }
                }

                div { class: "look-card-body",
                    span { class: "look-card-meta", "{preset.collection} • {preset.fabric.label()}" }
                    h3 { class: "look-card-title", "{preset.title}" }
                    p { class: "look-card-desc", "{preset.description}" }
                    div { class: "look-card-footer",
                        span { "{preset.silhouette.label()}" }
                        span { style: "color: var(--gold-bright);", "Open in Atelier →" }
                    }
                }
            }
        }
    }
}

fn silhouette_svg_path(s: Silhouette) -> &'static str {
    match s {
        Silhouette::Ballgown => {
            "M96 64 Q120 74 144 64 L138 112 Q168 175 196 266 Q120 280 44 266 Q72 175 102 112 Z"
        }
        Silhouette::BiasSlip => {
            "M100 66 Q120 76 140 66 L136 118 Q144 184 156 268 Q120 276 84 268 Q96 184 104 118 Z"
        }
        Silhouette::PleatedCape => {
            "M88 60 Q120 70 152 60 Q186 150 202 262 Q120 276 38 262 Q54 150 88 60 Z"
        }
        Silhouette::Mermaid => {
            "M98 64 Q120 74 142 64 L136 118 Q144 156 136 190 Q168 232 192 270 Q120 280 48 270 Q72 232 104 190 Q96 156 104 118 Z"
        }
        Silhouette::ALineCoat => {
            "M86 64 L120 78 L154 64 L152 116 L176 254 Q120 264 64 254 L88 116 Z"
        }
        Silhouette::StructuredBlazer => {
            "M82 62 L120 82 L158 62 L148 122 L158 196 L120 204 L82 196 L92 122 Z"
        }
    }
}

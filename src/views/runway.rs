use dioxus::prelude::*;

use crate::components::fashion_canvas::FashionCanvas;
use crate::state::{apply_preset, DesignState, LOOKBOOK_PRESETS};

#[component]
pub fn Runway() -> Element {
    let mut design = use_context::<Signal<DesignState>>();
    let mut gust_counter = use_signal(|| 0u32);
    let d = design();

    rsx! {
        div { class: "runway-page",
            div { class: "runway-overlay-top",
                div { class: "runway-title-block",
                    h1 { "{d.title}" }
                    p { "{d.silhouette.label()} • {d.fabric.label()} • {d.lighting.label()}" }
                }
                button {
                    class: "btn-ghost",
                    style: "pointer-events: auto;",
                    onclick: move |_| *gust_counter.write() += 1,
                    "Trigger Wind Gust"
                }
            }

            FashionCanvas {
                canvas_id: "runway-stage-canvas".to_string(),
                design,
                runway_mode: true,
                show_hud: false,
                gust_counter: Some(gust_counter),
            }

            // Quick look switcher along the bottom of the catwalk
            div { class: "runway-bar-bottom",
                for preset in LOOKBOOK_PRESETS.iter() {
                    {
                        let p = preset.clone();
                        let p_click = p.clone();
                        let active = d.title == p.title;
                        rsx! {
                            button {
                                class: if active { "btn-chip active" } else { "btn-chip" },
                                style: "white-space: nowrap;",
                                onclick: move |_| {
                                    apply_preset(&mut design, &p_click);
                                    *gust_counter.write() += 1;
                                },
                                span {
                                    style: "width: 9px; height: 9px; border-radius: 50%; background: {p.primary_hex}; display: inline-block;",
                                }
                                "{p.title}"
                            }
                        }
                    }
                }
            }
        }
    }
}

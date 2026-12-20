use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::fashion_canvas::FashionCanvas;
use crate::components::lookbook_card::LookbookCard;
use crate::engine::hero_bg::start_hero_bg;
use crate::state::{apply_preset, DesignState, LookbookPreset, LOOKBOOK_PRESETS};
use crate::Route;

#[component]
pub fn Home() -> Element {
    let mut design = use_context::<Signal<DesignState>>();
    let nav = use_navigator();
    let stop_flag = use_signal(|| Rc::new(RefCell::new(false)));

    use_effect(move || {
        let flag = stop_flag();
        *flag.borrow_mut() = false;
        start_hero_bg("hero-ambient-canvas".to_string(), flag);
    });

    use_drop(move || {
        *stop_flag().borrow_mut() = true;
    });

    let on_open_preset = move |preset: LookbookPreset| {
        apply_preset(&mut design, &preset);
        nav.push(Route::Atelier {});
    };

    rsx! {
        // ─── Cinematic Hero with Live Cloth Physics & Silk Ribbon Backdrop ───
        section { class: "hero-section",
            canvas {
                id: "hero-ambient-canvas",
                class: "hero-bg-canvas",
            }

            div { class: "hero-content",
                div { class: "hero-eyebrow",
                    span { class: "ll-dot-live" }
                    "Autumn / Winter 2026 • Rust/WASM Couture Engine"
                }

                h1 { class: "hero-title",
                    "Sculpt "
                    em { "Living Silk" }
                    br {}
                    "in Real Time."
                }

                p { class: "hero-subtitle",
                    "LUISE LANNE fuses haute-couture simplicity with a 60fps Verlet cloth physics solver, procedural fabric shaders, volumetric runway spotlights, and lazy-loading collection previews—compiled entirely to WebAssembly in Rust."
                }

                div { class: "hero-cta-row",
                    Link { to: Route::Atelier {}, class: "btn-gold",
                        "Enter Atelier Studio →"
                    }
                    Link { to: Route::Runway {}, class: "btn-ghost",
                        "Watch Runway Mode"
                    }
                }

                div { class: "hero-metrics",
                    div {
                        div { class: "hero-metric-val", "576+" }
                        div { class: "hero-metric-lbl", "Cloth Vertices" }
                    }
                    div {
                        div { class: "hero-metric-val", "6 PBR" }
                        div { class: "hero-metric-lbl", "Fabric Shaders" }
                    }
                    div {
                        div { class: "hero-metric-val", "60 FPS" }
                        div { class: "hero-metric-lbl", "WASM Physics" }
                    }
                }
            }

            // Live interactive garment preview right inside the hero!
            div { class: "hero-stage",
                FashionCanvas {
                    canvas_id: "hero-cloth-canvas".to_string(),
                    design,
                    runway_mode: false,
                    show_hud: true,
                }
                div { class: "hero-stage-hint",
                    "Drag fabric to swirl • Move cursor to aim spotlight"
                }
            }
        }

        // ─── Lazy-Loading Couture Lookbook Archive ───
        section { class: "section-wrap",
            div { class: "section-header",
                div {
                    div { class: "section-eyebrow", "Lazy-Loading Collection Archive" }
                    h2 { class: "section-title", "Signature Silhouettes" }
                }
                p { class: "section-desc",
                    "Each couture look lazily hydrates with shimmer skeletons via IntersectionObserver. Click any piece to load its exact silhouette, fabric shader, and lighting rig into the Atelier."
                }
            }

            div { class: "lookbook-grid",
                for (idx, preset) in LOOKBOOK_PRESETS.iter().enumerate() {
                    LookbookCard {
                        key: "{preset.id}",
                        preset: preset.clone(),
                        index: idx,
                        on_open: on_open_preset,
                    }
                }
            }
        }
    }
}

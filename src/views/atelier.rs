use dioxus::prelude::*;

use crate::components::fashion_canvas::FashionCanvas;
use crate::engine::export_canvas_png;
use crate::state::{DesignState, FabricType, LightingPreset, Silhouette, COUTURE_SWATCHES};
use crate::Route;

#[component]
pub fn Atelier() -> Element {
    let mut design = use_context::<Signal<DesignState>>();
    let mut gust_counter = use_signal(|| 0u32);
    let mut toast = use_signal(|| None::<String>);

    let mut show_toast = move |msg: &str| {
        toast.set(Some(msg.to_string()));
        if let Some(win) = web_sys::window() {
            let cb = wasm_bindgen::closure::Closure::once(move || {
                toast.set(None);
            });
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()),
                2400,
            );
            cb.forget();
        }
    };

    let d = design();

    rsx! {
        div { class: "atelier-layout",
            // ─── LEFT DOCK: Effortless Silhouettes, Fabrics, Palettes ───
            aside { class: "atelier-panel",
                div { class: "panel-header",
                    span { class: "panel-title", "Design Palette" }
                    span { style: "font-size: 10px; color: var(--ink-muted); letter-spacing: 0.14em;", "{d.silhouette.code()}" }
                }

                div { class: "panel-scroll",
                    // Garment Silhouettes
                    div {
                        div { class: "control-group-label",
                            span { "Silhouette" }
                            span { style: "color: var(--gold);", "6 Cuts" }
                        }
                        div { class: "option-grid-2",
                            for sil in Silhouette::ALL {
                                button {
                                    class: if d.silhouette == sil { "option-tile active" } else { "option-tile" },
                                    onclick: move |_| design.with_mut(|s| s.silhouette = sil),
                                    span { class: "option-tile-name", "{sil.label()}" }
                                    span { class: "option-tile-sub", "{sil.subtitle()}" }
                                }
                            }
                        }
                    }

                    // Fabric Shaders
                    div {
                        div { class: "control-group-label",
                            span { "Fabric Shader" }
                            span { style: "color: var(--gold);", "PBR Live" }
                        }
                        div { class: "option-grid-2",
                            for fab in FabricType::ALL {
                                button {
                                    class: if d.fabric == fab { "option-tile active" } else { "option-tile" },
                                    onclick: move |_| {
                                        let (stiff, _, sheen) = fab.physics_defaults();
                                        design.with_mut(|s| {
                                            s.fabric = fab;
                                            s.drape_stiffness = stiff;
                                            s.sheen_intensity = sheen;
                                        });
                                    },
                                    span { class: "option-tile-name", "{fab.label()}" }
                                    span { class: "option-tile-sub", "{fab.weight_label()}" }
                                }
                            }
                        }
                    }

                    // Couture Color Swatches
                    div {
                        div { class: "control-group-label",
                            span { "Primary Dye" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{d.primary_hex}" }
                        }
                        div { class: "swatch-grid",
                            for sw in COUTURE_SWATCHES {
                                button {
                                    class: if d.primary_hex.eq_ignore_ascii_case(sw.hex) { "swatch-btn active" } else { "swatch-btn" },
                                    title: "{sw.name}",
                                    style: "background: {sw.hex};",
                                    onclick: move |_| design.with_mut(|s| s.primary_hex = sw.hex.to_string()),
                                }
                            }
                        }
                    }

                    // Metallic Trim / Accent Swatches
                    div {
                        div { class: "control-group-label",
                            span { "Embroidery Trim" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{d.accent_hex}" }
                        }
                        div { class: "swatch-grid",
                            for sw in COUTURE_SWATCHES {
                                button {
                                    class: if d.accent_hex.eq_ignore_ascii_case(sw.hex) { "swatch-btn active" } else { "swatch-btn" },
                                    title: "{sw.name}",
                                    style: "background: {sw.hex};",
                                    onclick: move |_| design.with_mut(|s| s.accent_hex = sw.hex.to_string()),
                                }
                            }
                        }
                    }
                }
            }

            // ─── CENTER: Full-Bleed Live Verlet Cloth & Shader Canvas ───
            main { class: "atelier-stage",
                FashionCanvas {
                    canvas_id: "atelier-main-canvas".to_string(),
                    design,
                    runway_mode: false,
                    show_hud: true,
                    gust_counter: Some(gust_counter),
                }

                // Floating quick-action dock
                div { class: "stage-hud-bottom",
                    button {
                        class: "btn-chip",
                        onclick: move |_| *gust_counter.write() += 1,
                        "Wind Gust"
                    }
                    button {
                        class: if d.paused { "btn-chip active" } else { "btn-chip" },
                        onclick: move |_| design.with_mut(|s| s.paused = !s.paused),
                        if d.paused { "Resume" } else { "Pause" }
                    }
                    button {
                        class: if d.show_wireframe { "btn-chip active" } else { "btn-chip" },
                        onclick: move |_| design.with_mut(|s| s.show_wireframe = !s.show_wireframe),
                        "Mesh"
                    }
                    button {
                        class: "btn-chip",
                        onclick: move |_| {
                            let ok = export_canvas_png("atelier-main-canvas", "louis-laine-couture.png");
                            show_toast(if ok { "Saved PNG snapshot" } else { "Export unavailable" });
                        },
                        "Export PNG"
                    }
                    Link { to: Route::Runway {}, class: "btn-chip active",
                        "Runway →"
                    }
                }
            }

            // ─── RIGHT INSPECTOR: Physics, Lighting & Precision Sliders ───
            aside { class: "atelier-panel",
                div { class: "panel-header",
                    span { class: "panel-title", "Physics & Light" }
                    span { style: "font-size: 10px; color: var(--ink-muted); letter-spacing: 0.14em;", "VERLET" }
                }

                div { class: "panel-scroll",
                    // Studio Lighting Rig
                    div {
                        div { class: "control-group-label",
                            span { "Studio Lighting" }
                        }
                        div { class: "option-grid-2",
                            for lt in LightingPreset::ALL {
                                button {
                                    class: if d.lighting == lt { "option-tile active" } else { "option-tile" },
                                    onclick: move |_| design.with_mut(|s| s.lighting = lt),
                                    span { class: "option-tile-name", "{lt.label()}" }
                                }
                            }
                        }
                    }

                    // Drape Sliders
                    div { style: "display: flex; flex-direction: column; gap: 15px;",
                        div { class: "control-group-label", style: "margin-bottom: 0;",
                            span { "Fabric Dynamics" }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Atelier Wind" }
                                span { class: "slider-val", "{(d.wind_strength * 100.0).round() as i32}%" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0",
                                max: "1",
                                step: "0.01",
                                value: "{d.wind_strength}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.wind_strength = v);
                                    }
                                },
                            }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Drape Stiffness" }
                                span { class: "slider-val", "{(d.drape_stiffness * 100.0).round() as i32}%" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0.25",
                                max: "0.98",
                                step: "0.01",
                                value: "{d.drape_stiffness}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.drape_stiffness = v);
                                    }
                                },
                            }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Pleat Depth" }
                                span { class: "slider-val", "{(d.pleat_depth * 100.0).round() as i32}%" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0",
                                max: "1",
                                step: "0.02",
                                value: "{d.pleat_depth}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.pleat_depth = v);
                                    }
                                },
                            }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Skirt Length" }
                                span { class: "slider-val", "{(d.skirt_length * 108.0).round() as i32} cm" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0.55",
                                max: "1.18",
                                step: "0.02",
                                value: "{d.skirt_length}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.skirt_length = v);
                                    }
                                },
                            }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Specular Sheen" }
                                span { class: "slider-val", "{(d.sheen_intensity * 100.0).round() as i32}%" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0",
                                max: "1",
                                step: "0.01",
                                value: "{d.sheen_intensity}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.sheen_intensity = v);
                                    }
                                },
                            }
                        }

                        div { class: "slider-row",
                            div { class: "slider-head",
                                span { "Silk Particles" }
                                span { class: "slider-val", "{(d.particle_density * 100.0).round() as i32}%" }
                            }
                            input {
                                class: "ll-slider",
                                r#type: "range",
                                min: "0",
                                max: "1",
                                step: "0.02",
                                value: "{d.particle_density}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        design.with_mut(|s| s.particle_density = v);
                                    }
                                },
                            }
                        }
                    }

                    // Toggles
                    div { style: "display: flex; flex-direction: column; gap: 8px;",
                        div {
                            class: "toggle-row",
                            onclick: move |_| design.with_mut(|s| s.show_mannequin = !s.show_mannequin),
                            span { "Dressmaker Form" }
                            div { class: if d.show_mannequin { "toggle-pill on" } else { "toggle-pill" } }
                        }
                        div {
                            class: "toggle-row",
                            onclick: move |_| design.with_mut(|s| s.show_wireframe = !s.show_wireframe),
                            span { "Verlet Wireframe" }
                            div { class: if d.show_wireframe { "toggle-pill on" } else { "toggle-pill" } }
                        }
                    }

                    Link { to: Route::Patterns {}, class: "btn-ghost", style: "width: 100%;",
                        "Draft Pattern Blueprint →"
                    }
                }
            }
        }

        if let Some(msg) = toast() {
            div { class: "ll-toast", "{msg}" }
        }
    }
}

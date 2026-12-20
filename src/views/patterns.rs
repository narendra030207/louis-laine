use dioxus::prelude::*;

use crate::components::pattern_svg::build_pattern_svg_string;
use crate::engine::download_text_file;
use crate::state::{DesignState, GarmentSize};

#[component]
pub fn Patterns() -> Element {
    let mut design = use_context::<Signal<DesignState>>();
    let mut status = use_signal(|| None::<String>);
    let d = design();
    let (bust, waist, hip, _) = d.size.measurements();
    let svg_markup = build_pattern_svg_string(&d);

    let on_export_svg = move |_| {
        let content = build_pattern_svg_string(&design());
        let ok = download_text_file(&content, "luise-lanne-pattern.svg", "image/svg+xml");
        status.set(Some(if ok {
            "Downloaded CAD SVG pattern".to_string()
        } else {
            "Export failed".to_string()
        }));
    };

    let on_export_json = move |_| {
        let s = design();
        let (b, w, h, _) = s.size.measurements();
        let json = format!(
            "{{\n  \"house\": \"LUISE LANNE\",\n  \"title\": \"{}\",\n  \"code\": \"{}\",\n  \"silhouette\": \"{}\",\n  \"fabric\": \"{}\",\n  \"primaryHex\": \"{}\",\n  \"accentHex\": \"{}\",\n  \"size\": \"{}\",\n  \"measurementsCm\": {{ \"bust\": {}, \"waist\": {}, \"hip\": {} }},\n  \"pleatDepth\": {:.2},\n  \"skirtLengthRatio\": {:.2},\n  \"seamAllowance\": {}\n}}",
            s.title,
            s.silhouette.code(),
            s.silhouette.label(),
            s.fabric.label(),
            s.primary_hex,
            s.accent_hex,
            s.size.label(),
            b,
            w,
            h,
            s.pleat_depth,
            s.skirt_length,
            s.show_seam_allowance
        );
        let ok = download_text_file(&json, "luise-lanne-techpack.json", "application/json");
        status.set(Some(if ok {
            "Downloaded JSON tech pack".to_string()
        } else {
            "Export failed".to_string()
        }));
    };

    rsx! {
        div { class: "patterns-layout",
            aside { class: "atelier-panel",
                div { class: "panel-header",
                    span { class: "panel-title", "Pattern Grading" }
                    span { style: "font-size: 10px; color: var(--ink-muted);", "CAD 1:1" }
                }

                div { class: "panel-scroll",
                    div {
                        div { class: "control-group-label",
                            span { "Size Grade" }
                            span { style: "color: var(--gold-bright);", "{d.size.label()}" }
                        }
                        div { class: "option-grid-2", style: "grid-template-columns: repeat(3, minmax(0, 1fr));",
                            for sz in GarmentSize::ALL {
                                button {
                                    class: if d.size == sz { "btn-chip active" } else { "btn-chip" },
                                    style: "justify-content: center;",
                                    onclick: move |_| design.with_mut(|s| s.size = sz),
                                    "{sz.label()}"
                                }
                            }
                        }
                    }

                    // Live Measurement Table
                    div {
                        style: "padding: 14px; border-radius: 12px; border: 1px solid var(--border-subtle); background: rgba(255,255,255,0.025); display: flex; flex-direction: column; gap: 10px;",
                        div { class: "control-group-label", style: "margin: 0;", "Body Spec (cm)" }
                        div { style: "display: flex; justify-content: space-between; font-size: 12.5px;",
                            span { style: "color: var(--ink-secondary);", "Bust" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{bust:.0} cm" }
                        }
                        div { style: "display: flex; justify-content: space-between; font-size: 12.5px;",
                            span { style: "color: var(--ink-secondary);", "Waist" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{waist:.0} cm" }
                        }
                        div { style: "display: flex; justify-content: space-between; font-size: 12.5px;",
                            span { style: "color: var(--ink-secondary);", "Hip" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{hip:.0} cm" }
                        }
                        div { style: "display: flex; justify-content: space-between; font-size: 12.5px;",
                            span { style: "color: var(--ink-secondary);", "Hem Length" }
                            span { style: "font-family: var(--font-mono); color: var(--gold-bright);", "{(d.skirt_length * 108.0).round() as i32} cm" }
                        }
                    }

                    div { class: "slider-row",
                        div { class: "slider-head",
                            span { "Pleat Allowance" }
                            span { class: "slider-val", "{(d.pleat_depth * 18.0).round() as i32} pleats" }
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

                    div {
                        class: "toggle-row",
                        onclick: move |_| design.with_mut(|s| s.show_seam_allowance = !s.show_seam_allowance),
                        span { "Seam Allowance (+1.5cm)" }
                        div { class: if d.show_seam_allowance { "toggle-pill on" } else { "toggle-pill" } }
                    }

                    button { class: "btn-gold", style: "width: 100%;", onclick: on_export_svg,
                        "Download SVG Pattern"
                    }
                    button { class: "btn-ghost", style: "width: 100%;", onclick: on_export_json,
                        "Export JSON Tech Pack"
                    }

                    if let Some(msg) = status() {
                        div { style: "font-size: 11.5px; color: var(--gold-bright); text-align: center;", "{msg}" }
                    }
                }
            }

            section { class: "blueprint-board",
                div { class: "blueprint-meta",
                    div {
                        div { class: "section-eyebrow", "Parametric Drafting Board" }
                        h2 { class: "section-title", style: "font-size: 28px;", "{d.title} — {d.silhouette.label()}" }
                    }
                    div { class: "hud-badge",
                        span { "{d.fabric.label()}" }
                        span { "•" }
                        strong { "SIZE {d.size.label()}" }
                    }
                }

                div {
                    style: "flex: 1; display: flex; align-items: center; justify-content: center; overflow: auto;",
                    dangerous_inner_html: "{svg_markup}",
                }
            }
        }
    }
}

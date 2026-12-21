use dioxus::prelude::*;

use crate::state::GarmentKind;

/// Studio-lit, color-reactive vector garment illustration for every readymade category.
#[component]
pub fn GarmentArt(
    kind: GarmentKind,
    primary_hex: String,
    accent_hex: String,
    #[props(default = "100%".to_string())] size: String,
    #[props(default = "g".to_string())] uid: String,
) -> Element {
    let grad_id = format!("garment-grad-{uid}");
    let sheen_id = format!("garment-sheen-{uid}");

    rsx! {
        svg {
            view_box: "0 0 260 300",
            width: "{size}",
            height: "{size}",
            style: "max-width: 100%; max-height: 100%; filter: drop-shadow(0 18px 28px rgba(0,0,0,0.58)); overflow: visible;",
            defs {
                linearGradient {
                    id: "{grad_id}",
                    x1: "10%",
                    y1: "0%",
                    x2: "90%",
                    y2: "100%",
                    stop { offset: "0%", stop_color: "{primary_hex}", stop_opacity: "1" }
                    stop { offset: "52%", stop_color: "{primary_hex}", stop_opacity: "0.92" }
                    stop { offset: "100%", stop_color: "#09080c", stop_opacity: "0.88" }
                }
                linearGradient {
                    id: "{sheen_id}",
                    x1: "0%",
                    y1: "0%",
                    x2: "100%",
                    y2: "0%",
                    stop { offset: "0%", stop_color: "#ffffff", stop_opacity: "0.02" }
                    stop { offset: "32%", stop_color: "#ffffff", stop_opacity: "0.14" }
                    stop { offset: "50%", stop_color: "#ffffff", stop_opacity: "0.03" }
                    stop { offset: "78%", stop_color: "#000000", stop_opacity: "0.18" }
                    stop { offset: "100%", stop_color: "#000000", stop_opacity: "0.28" }
                }
            }

            // Soft studio spotlight halo behind garment
            ellipse {
                cx: "130",
                cy: "272",
                rx: "76",
                ry: "11",
                fill: "rgba(0,0,0,0.45)",
            }

            match kind {
                GarmentKind::TShirt => rsx! {
                    // T-Shirt silhouette
                    path {
                        d: "M88 54 Q130 74 172 54 L224 88 L206 132 L182 118 L182 248 Q130 256 78 248 L78 118 L54 132 L36 88 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.35",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M88 54 Q130 74 172 54 L224 88 L206 132 L182 118 L182 248 Q130 256 78 248 L78 118 L54 132 L36 88 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Crew rib collar
                    path {
                        d: "M88 54 Q130 88 172 54 Q130 68 88 54 Z",
                        fill: "rgba(0,0,0,0.34)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.45",
                        stroke_width: "1.2",
                    }
                    path {
                        d: "M84 58 Q130 94 176 58",
                        fill: "none",
                        stroke: "rgba(255,255,255,0.16)",
                        stroke_width: "1.2",
                    }
                    // Subtle seam stitching
                    path {
                        d: "M78 238 Q130 245 182 238 M52 124 L42 94 M208 124 L218 94",
                        fill: "none",
                        stroke: "rgba(255,255,255,0.18)",
                        stroke_dasharray: "3 3",
                        stroke_width: "1",
                    }
                },
                GarmentKind::HalfShirt => rsx! {
                    // Cuban collar short-sleeve shirt
                    path {
                        d: "M88 52 L130 68 L172 52 L226 92 L205 138 L180 124 L180 248 Q130 254 80 248 L80 124 L55 138 L34 92 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.38",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M88 52 L130 68 L172 52 L226 92 L205 138 L180 124 L180 248 Q130 254 80 248 L80 124 L55 138 L34 92 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Open camp collar lapels
                    path {
                        d: "M90 52 L130 98 L112 106 L82 62 Z M170 52 L130 98 L148 106 L178 62 Z",
                        fill: "rgba(255,255,255,0.08)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.5",
                        stroke_width: "1.1",
                    }
                    // Center placket & buttons
                    line { x1: "130", y1: "98", x2: "130", y2: "250", stroke: "rgba(0,0,0,0.28)", stroke_width: "1.8" }
                    for y in [120, 148, 176, 204, 232] {
                        circle { cx: "130", cy: "{y}", r: "2.4", fill: "{accent_hex}", opacity: "0.9" }
                    }
                    // Chest pocket
                    path {
                        d: "M145 128 h24 v26 l-12 6 l-12 -6 z",
                        fill: "rgba(0,0,0,0.12)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.32",
                        stroke_width: "1",
                    }
                },
                GarmentKind::FullShirt => rsx! {
                    // Full-sleeve tailored dress shirt
                    path {
                        d: "M90 48 L130 60 L170 48 L216 74 L236 218 L210 222 L192 114 L180 112 L180 250 Q130 264 80 250 L80 112 L68 114 L50 222 L24 218 L44 74 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.38",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M90 48 L130 60 L170 48 L216 74 L236 218 L210 222 L192 114 L180 112 L180 250 Q130 264 80 250 L80 112 L68 114 L50 222 L24 218 L44 74 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Structured shirt collar
                    path {
                        d: "M94 46 L130 74 L166 46 L172 60 L142 84 L130 74 L118 84 L88 60 Z",
                        fill: "rgba(255,255,255,0.12)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.52",
                        stroke_width: "1.1",
                    }
                    // Button placket & cuffs
                    line { x1: "130", y1: "76", x2: "130", y2: "256", stroke: "rgba(0,0,0,0.24)", stroke_width: "2" }
                    for y in [102, 130, 158, 186, 214, 240] {
                        circle { cx: "130", cy: "{y}", r: "2.2", fill: "{accent_hex}", opacity: "0.92" }
                    }
                    rect { x: "26", y: "204", width: "26", height: "16", rx: "2", fill: "rgba(0,0,0,0.18)", stroke: "{accent_hex}", stroke_opacity: "0.35", stroke_width: "0.9", transform: "rotate(7 38 212)" }
                    rect { x: "208", y: "204", width: "26", height: "16", rx: "2", fill: "rgba(0,0,0,0.18)", stroke: "{accent_hex}", stroke_opacity: "0.35", stroke_width: "0.9", transform: "rotate(-7 221 212)" }
                },
                GarmentKind::Jeans => rsx! {
                    // Five-pocket selvedge jeans
                    path {
                        d: "M76 42 H184 L196 254 H150 L130 120 L110 254 H64 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.42",
                        stroke_width: "1.5",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M76 42 H184 L196 254 H150 L130 120 L110 254 H64 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Waistband & belt loops
                    rect { x: "76", y: "42", width: "108", height: "20", fill: "rgba(0,0,0,0.22)", stroke: "{accent_hex}", stroke_opacity: "0.45", stroke_width: "1.1" }
                    for lx in [92, 114, 146, 168] {
                        rect { x: "{lx}", y: "40", width: "5", height: "22", rx: "1", fill: "{primary_hex}", stroke: "{accent_hex}", stroke_opacity: "0.5", stroke_width: "0.8" }
                    }
                    // Top button & fly seam
                    circle { cx: "130", cy: "52", r: "3.5", fill: "{accent_hex}" }
                    path { d: "M130 62 V110 Q130 116 122 118", fill: "none", stroke: "{accent_hex}", stroke_opacity: "0.65", stroke_width: "1.2" }
                    // Curved front pockets + coin pocket
                    path { d: "M78 78 Q102 82 108 62 M182 78 Q158 82 152 62", fill: "none", stroke: "{accent_hex}", stroke_opacity: "0.7", stroke_width: "1.2" }
                    path { d: "M154 66 H172 V80 H154 Z", fill: "none", stroke: "{accent_hex}", stroke_opacity: "0.55", stroke_width: "0.9" }
                    // Side selvedge stitching
                    path { d: "M72 246 H106 M154 246 H188", stroke: "{accent_hex}", stroke_dasharray: "3 3", stroke_width: "1.1", opacity: "0.75" }
                },
                GarmentKind::Trousers => rsx! {
                    // Pleated wide-leg tailored trousers
                    path {
                        d: "M74 42 H186 L202 254 H146 L130 124 L114 254 H58 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.35",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M74 42 H186 L202 254 H146 L130 124 L114 254 H58 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Waistband
                    rect { x: "74", y: "42", width: "112", height: "19", fill: "rgba(0,0,0,0.2)", stroke: "{accent_hex}", stroke_opacity: "0.38", stroke_width: "1" }
                    circle { cx: "130", cy: "51.5", r: "3", fill: "{accent_hex}" }
                    // Double front pleats & pressed center crease
                    path {
                        d: "M102 61 L92 248 M112 61 L106 116 M158 61 L168 248 M148 61 L154 116 M130 61 V120",
                        fill: "none",
                        stroke: "rgba(255,255,255,0.2)",
                        stroke_width: "1.1",
                    }
                    // Slant side pockets
                    path { d: "M76 62 L92 104 M184 62 L168 104", fill: "none", stroke: "rgba(0,0,0,0.34)", stroke_width: "1.5" }
                },
                GarmentKind::Jacket => rsx! {
                    // Cropped atelier wool zip jacket
                    path {
                        d: "M84 52 L130 62 L176 52 L222 76 L238 206 L208 212 L192 114 L182 112 L182 228 Q130 234 78 228 L78 112 L68 114 L52 212 L22 206 L38 76 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.45",
                        stroke_width: "1.5",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M84 52 L130 62 L176 52 L222 76 L238 206 L208 212 L192 114 L182 112 L182 228 Q130 234 78 228 L78 112 L68 114 L52 212 L22 206 L38 76 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Collar
                    path {
                        d: "M86 50 L130 78 L174 50 L182 68 L138 88 L130 78 L122 88 L78 68 Z",
                        fill: "rgba(0,0,0,0.28)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.52",
                        stroke_width: "1.1",
                    }
                    // Champagne metallic two-way zipper
                    line { x1: "130", y1: "78", x2: "130", y2: "230", stroke: "{accent_hex}", stroke_width: "2.4" }
                    rect { x: "126", y: "96", width: "8", height: "12", rx: "2", fill: "{accent_hex}" }
                    // Welt pockets
                    path { d: "M90 176 L112 184 M170 176 L148 184", stroke: "{accent_hex}", stroke_width: "2.2", stroke_linecap: "round", opacity: "0.7" }
                },
                GarmentKind::Polo => rsx! {
                    // Knit Johnny-collar polo
                    path {
                        d: "M88 54 L130 68 L172 54 L224 88 L206 134 L182 120 L182 246 Q130 254 78 246 L78 120 L54 134 L36 88 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.35",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M88 54 L130 68 L172 54 L224 88 L206 134 L182 120 L182 246 Q130 254 78 246 L78 120 L54 134 L36 88 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Johnny collar V-placket
                    path {
                        d: "M90 54 L130 112 L170 54",
                        fill: "rgba(0,0,0,0.32)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.55",
                        stroke_width: "1.4",
                    }
                    path { d: "M86 58 L120 116 M174 58 L140 116", fill: "none", stroke: "rgba(255,255,255,0.22)", stroke_width: "1.4" }
                    // Ribbed waist & cuffs
                    path { d: "M78 232 Q130 240 182 232", fill: "none", stroke: "rgba(0,0,0,0.32)", stroke_width: "8" }
                },
                GarmentKind::Hoodie => rsx! {
                    // Heavyweight loopback hoodie
                    path {
                        d: "M86 52 Q130 24 174 52 L218 78 L236 214 L208 218 L190 120 L182 118 L182 244 Q130 252 78 244 L78 118 L70 120 L52 218 L24 214 L42 78 Z",
                        fill: "url(#{grad_id})",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.35",
                        stroke_width: "1.4",
                        stroke_linejoin: "round",
                    }
                    path {
                        d: "M86 52 Q130 24 174 52 L218 78 L236 214 L208 218 L190 120 L182 118 L182 244 Q130 252 78 244 L78 118 L70 120 L52 218 L24 214 L42 78 Z",
                        fill: "url(#{sheen_id})",
                    }
                    // Double-lined hood opening
                    path {
                        d: "M88 52 Q130 98 172 52 Q130 16 88 52 Z",
                        fill: "rgba(0,0,0,0.36)",
                        stroke: "{accent_hex}",
                        stroke_opacity: "0.4",
                        stroke_width: "1.2",
                    }
                    // Kangaroo pocket
                    path {
                        d: "M96 178 H164 L172 222 H88 Z",
                        fill: "rgba(0,0,0,0.16)",
                        stroke: "rgba(255,255,255,0.16)",
                        stroke_width: "1.1",
                    }
                    // Ribbed hem & cuffs
                    path { d: "M78 232 Q130 240 182 232", fill: "none", stroke: "rgba(0,0,0,0.34)", stroke_width: "10" }
                },
            }
        }
    }
}

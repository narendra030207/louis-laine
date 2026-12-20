use web_sys::CanvasRenderingContext2d;

use crate::engine::cloth::{ClothSim, COLS, ROWS};
use crate::state::{hex_to_rgb, DesignState, FabricType, Silhouette};

pub struct AmbientParticle {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    pub alpha: f64,
    pub phase: f64,
}

impl AmbientParticle {
    pub fn seed_all(count: usize, width: f64, height: f64) -> Vec<Self> {
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let fi = i as f64;
            let sx = ((fi * 12.9898).sin() * 43758.5453).fract().abs();
            let sy = ((fi * 78.233).sin() * 29834.112).fract().abs();
            let sr = ((fi * 37.719).sin() * 19234.55).fract().abs();
            out.push(Self {
                x: sx * width,
                y: sy * height,
                vx: (sr - 0.5) * 14.0,
                vy: -8.0 - sr * 18.0,
                radius: 0.7 + sr * 2.1,
                alpha: 0.2 + sr * 0.65,
                phase: fi * 0.73,
            });
        }
        out
    }

    pub fn step(&mut self, dt: f64, width: f64, height: f64, time: f64) {
        self.x += self.vx * dt + (time * 0.7 + self.phase).sin() * 6.0 * dt;
        self.y += self.vy * dt;
        if self.y < -10.0 {
            self.y = height + 10.0;
        }
        if self.x < -10.0 {
            self.x = width + 10.0;
        } else if self.x > width + 10.0 {
            self.x = -10.0;
        }
    }
}

pub struct RenderParams {
    pub runway_mode: bool,
    pub light_x: f64,
    pub light_y: f64,
    pub dt: f64,
}

struct SpotlightBeam {
    ox: f64,
    oy: f64,
    tx: f64,
    ty: f64,
    spread: f64,
    rgb: (u8, u8, u8),
    alpha: f64,
}

pub fn render_scene(
    ctx: &CanvasRenderingContext2d,
    sim: &ClothSim,
    particles: &mut [AmbientParticle],
    state: &DesignState,
    params: RenderParams,
) {
    let RenderParams {
        runway_mode,
        light_x,
        light_y,
        dt,
    } = params;
    let w = sim.width;
    let h = sim.height;
    if w < 10.0 || h < 10.0 {
        return;
    }

    // 1. Deep couture backdrop gradient
    if let Ok(bg) =
        ctx.create_radial_gradient(w * 0.5, h * 0.22, 10.0, w * 0.5, h * 0.45, w.max(h) * 0.78)
    {
        let _ = bg.add_color_stop(0.0, state.lighting.bg_top());
        let _ = bg.add_color_stop(0.6, "#0b090e");
        let _ = bg.add_color_stop(1.0, "#050406");
        ctx.set_fill_style_canvas_gradient(&bg);
    } else {
        ctx.set_fill_style_str("#09080b");
    }
    ctx.fill_rect(0.0, 0.0, w, h);

    let (kr, kg, kb) = state.lighting.key_color();
    let (rr, rg, rb) = state.lighting.rim_color();
    let (pr, pg, pb) = hex_to_rgb(&state.primary_hex);
    let (ar, ag, ab) = hex_to_rgb(&state.accent_hex);

    // 2. Volumetric sweeping spotlight beams
    let sweep = if runway_mode {
        (sim.time * 0.95).sin() * w * 0.22
    } else {
        (sim.time * 0.35).sin() * w * 0.06
    };
    draw_spotlight_beam(
        ctx,
        SpotlightBeam {
            ox: w * 0.24,
            oy: -40.0,
            tx: w * 0.50 + sweep,
            ty: h * 0.88,
            spread: 190.0,
            rgb: (kr, kg, kb),
            alpha: if runway_mode { 0.14 } else { 0.08 },
        },
    );
    draw_spotlight_beam(
        ctx,
        SpotlightBeam {
            ox: w * 0.76,
            oy: -40.0,
            tx: w * 0.50 - sweep * 0.7,
            ty: h * 0.88,
            spread: 180.0,
            rgb: (rr, rg, rb),
            alpha: if runway_mode { 0.12 } else { 0.07 },
        },
    );

    // Runway camera flash pops
    if runway_mode {
        let flash = ((sim.time * 5.2).sin() * (sim.time * 13.7).cos())
            .max(0.0)
            .powf(18.0);
        if flash > 0.1 {
            let fx = w * (0.15 + 0.7 * ((sim.time * 3.1).sin() * 0.5 + 0.5));
            let fy = h * (0.3 + 0.4 * ((sim.time * 2.3).cos() * 0.5 + 0.5));
            if let Ok(fg) = ctx.create_radial_gradient(fx, fy, 1.0, fx, fy, 110.0) {
                let _ = fg.add_color_stop(0.0, &format!("rgba(255,250,240,{:.3})", flash * 0.65));
                let _ = fg.add_color_stop(1.0, "rgba(255,250,240,0)");
                ctx.set_fill_style_canvas_gradient(&fg);
                ctx.begin_path();
                let _ = ctx.arc(fx, fy, 110.0, 0.0, std::f64::consts::TAU);
                ctx.fill();
            }
        }
    }

    // 3. Stage floor pedestal reflection pool
    let floor_y = h * 0.87;
    if let Ok(fg) = ctx.create_radial_gradient(w * 0.5, floor_y, 8.0, w * 0.5, floor_y, w * 0.34) {
        let _ = fg.add_color_stop(0.0, &format!("rgba({},{},{},0.22)", rr, rg, rb));
        let _ = fg.add_color_stop(0.45, &format!("rgba({},{},{},0.08)", pr, pg, pb));
        let _ = fg.add_color_stop(1.0, "rgba(0,0,0,0)");
        ctx.set_fill_style_canvas_gradient(&fg);
    }
    ctx.save();
    let _ = ctx.translate(w * 0.5, floor_y);
    let _ = ctx.scale(1.0, 0.16);
    ctx.begin_path();
    let _ = ctx.arc(0.0, 0.0, w * 0.36, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.restore();

    // Subtle concentric couture runway rings
    ctx.set_stroke_style_str(&format!("rgba({},{},{},0.16)", ar, ag, ab));
    ctx.set_line_width(1.0);
    for ring in 1..=3 {
        ctx.save();
        let _ = ctx.translate(w * 0.5, floor_y);
        let _ = ctx.scale(1.0, 0.14);
        ctx.begin_path();
        let _ = ctx.arc(
            0.0,
            0.0,
            w * (0.10 + ring as f64 * 0.065),
            0.0,
            std::f64::consts::TAU,
        );
        ctx.stroke();
        ctx.restore();
    }

    // 4. Sculpted Atelier Dressmaker Mannequin (underneath cloth)
    if state.show_mannequin {
        draw_mannequin(ctx, w * 0.5, h, state, ar, ag, ab);
    }

    // 5. Render garment Verlet cloth mesh with PBR-inspired procedural shaders
    let ldx = (light_x - w * 0.5) / w.max(1.0);
    let ldy = (light_y - h * 0.35) / h.max(1.0);
    let norm_l = (ldx * ldx + ldy * ldy + 0.72 * 0.72).sqrt();
    let lx = ldx / norm_l;
    let ly = ldy / norm_l;
    let lz = 0.72 / norm_l;

    // Perspective-soft back-to-front quad drawing
    for r in 0..(ROWS - 1) {
        let v = r as f64 / (ROWS - 1) as f64;
        for c in 0..(COLS - 1) {
            let u = c as f64 / (COLS - 1) as f64;
            let p00 = sim.particles[ClothSim::idx(r, c)];
            let p10 = sim.particles[ClothSim::idx(r, c + 1)];
            let p11 = sim.particles[ClothSim::idx(r + 1, c + 1)];
            let p01 = sim.particles[ClothSim::idx(r + 1, c)];

            // Compute pseudo-3D surface normal from cross product
            let ax = p10.x - p00.x;
            let ay = p10.y - p00.y;
            let az = p10.z - p00.z;
            let bx = p01.x - p00.x;
            let by = p01.y - p00.y;
            let bz = p01.z - p00.z;

            let mut nx = ay * bz - az * by;
            let mut ny = az * bx - ax * bz;
            let mut nz = ax * by - ay * bx;
            let nlen = (nx * nx + ny * ny + nz * nz).sqrt().max(0.0001);
            nx /= nlen;
            ny /= nlen;
            nz = (nz / nlen).abs(); // double-sided couture fabric normal

            // Diffuse + Blinn-Phong specular + Fresnel rim
            let ndotl = (nx * lx + ny * ly + nz * lz).clamp(0.0, 1.0);
            let hx = lx * 0.5;
            let hy = ly * 0.5;
            let hz = (lz + 1.0) * 0.5;
            let hlen = (hx * hx + hy * hy + hz * hz).sqrt().max(0.001);
            let ndoth = ((nx * hx + ny * hy + nz * hz) / hlen).clamp(0.0, 1.0);
            let fresnel = (1.0 - nz).powf(2.6);

            let (mut cr, mut cg, mut cb, alpha): (f64, f64, f64, f64) = match state.fabric {
                FabricType::SilkCharmeuse => {
                    let aniso = ((u * 20.0 + v * 6.0 + ny * 3.0).sin() * 0.5 + 0.5).powf(3.0);
                    let spec = ndoth.powf(22.0) * state.sheen_intensity * 1.15
                        + aniso * 0.16 * state.sheen_intensity;
                    let diff = 0.24 + ndotl * 0.72;
                    (
                        pr as f64 * diff + kr as f64 * spec + rr as f64 * fresnel * 0.42,
                        pg as f64 * diff + kg as f64 * spec + rg as f64 * fresnel * 0.42,
                        pb as f64 * diff + kb as f64 * spec + rb as f64 * fresnel * 0.42,
                        0.96,
                    )
                }
                FabricType::CrushedVelvet => {
                    let sheen_rim = fresnel.powf(1.35) * state.sheen_intensity * 0.95;
                    let diff = 0.14 + ndotl * 0.54;
                    (
                        pr as f64 * diff + (pr as f64 * 0.55 + rr as f64 * 0.45) * sheen_rim,
                        pg as f64 * diff + (pg as f64 * 0.55 + rg as f64 * 0.45) * sheen_rim,
                        pb as f64 * diff + (pb as f64 * 0.55 + rb as f64 * 0.45) * sheen_rim,
                        0.98,
                    )
                }
                FabricType::MetallicBrocade => {
                    let weave = (((r + c) % 2) as f64) * 0.18
                        + (((r * 3 + c * 5) % 4 == 0) as u8 as f64) * 0.22;
                    let spec = ndoth.powf(12.0) * (0.75 + state.sheen_intensity * 0.75);
                    let diff = 0.28 + ndotl * 0.68;
                    (
                        pr as f64 * diff + ar as f64 * (weave + spec * 0.85),
                        pg as f64 * diff + ag as f64 * (weave + spec * 0.85),
                        pb as f64 * diff + ab as f64 * (weave + spec * 0.85),
                        0.99,
                    )
                }
                FabricType::ChantillyLace => {
                    let lace_hole = ((r + c) % 2 == 0) && r > 2;
                    let diff = 0.34 + ndotl * 0.62;
                    let a = if lace_hole { 0.42 } else { 0.82 };
                    (
                        pr as f64 * diff + kr as f64 * fresnel * 0.28,
                        pg as f64 * diff + kg as f64 * fresnel * 0.28,
                        pb as f64 * diff + kb as f64 * fresnel * 0.28,
                        a,
                    )
                }
                FabricType::BoucleTweed => {
                    let grain = ((((r * 17 + c * 31) % 7) as f64) / 7.0 - 0.5) * 0.26;
                    let diff = (0.30 + ndotl * 0.66 + grain).clamp(0.12, 1.15);
                    (
                        pr as f64 * diff
                            + ar as f64
                                * if (r % 4 == 0) || (c % 4 == 0) {
                                    0.14
                                } else {
                                    0.0
                                },
                        pg as f64 * diff
                            + ag as f64
                                * if (r % 4 == 0) || (c % 4 == 0) {
                                    0.14
                                } else {
                                    0.0
                                },
                        pb as f64 * diff
                            + ab as f64
                                * if (r % 4 == 0) || (c % 4 == 0) {
                                    0.14
                                } else {
                                    0.0
                                },
                        0.99,
                    )
                }
                FabricType::CoutureSequin => {
                    let hash =
                        ((r * 37 + c * 91) as f64 + (sim.time * 4.2 + nx * 9.0 + ny * 7.0)).sin();
                    let sparkle = (hash * 0.5 + 0.5).powf(12.0) * state.sheen_intensity * 1.35;
                    let spec = ndoth.powf(16.0) * 0.65 * state.sheen_intensity;
                    let diff = 0.22 + ndotl * 0.62;
                    (
                        pr as f64 * diff
                            + kr as f64 * (spec + sparkle)
                            + ar as f64 * sparkle * 0.35,
                        pg as f64 * diff
                            + kg as f64 * (spec + sparkle)
                            + ag as f64 * sparkle * 0.35,
                        pb as f64 * diff
                            + kb as f64 * (spec + sparkle)
                            + ab as f64 * sparkle * 0.35,
                        0.98,
                    )
                }
            };

            // Gold couture bodice belt / hem embroidery trim
            let is_waist_trim = (r == 6 || r == 7)
                && matches!(
                    state.silhouette,
                    Silhouette::Ballgown | Silhouette::Mermaid | Silhouette::ALineCoat
                );
            let is_hem_trim = r >= ROWS - 2;
            if is_waist_trim || is_hem_trim {
                let trim_mix = if is_waist_trim { 0.58 } else { 0.44 };
                cr = cr * (1.0 - trim_mix) + ar as f64 * (trim_mix * (0.65 + ndoth * 0.7));
                cg = cg * (1.0 - trim_mix) + ag as f64 * (trim_mix * (0.65 + ndoth * 0.7));
                cb = cb * (1.0 - trim_mix) + ab as f64 * (trim_mix * (0.65 + ndoth * 0.7));
            }

            let ir = cr.clamp(0.0, 255.0) as u8;
            let ig = cg.clamp(0.0, 255.0) as u8;
            let ib = cb.clamp(0.0, 255.0) as u8;

            ctx.begin_path();
            ctx.move_to(p00.x, p00.y);
            ctx.line_to(p10.x, p10.y);
            ctx.line_to(p11.x, p11.y);
            ctx.line_to(p01.x, p01.y);
            ctx.close_path();

            let color_str = format!("rgba({},{},{},{:.3})", ir, ig, ib, alpha);
            ctx.set_fill_style_str(&color_str);
            ctx.fill();

            // Subtle hairline fill seam elimination
            if state.show_wireframe {
                ctx.set_stroke_style_str(&format!("rgba({},{},{},0.48)", ar, ag, ab));
                ctx.set_line_width(0.8);
                ctx.stroke();
            } else {
                ctx.set_stroke_style_str(&format!(
                    "rgba({},{},{},{:.3})",
                    ir,
                    ig,
                    ib,
                    (alpha * 0.45).min(0.6)
                ));
                ctx.set_line_width(0.65);
                ctx.stroke();
            }

            // Extra bright sequin glints on Couture Sequin fabric
            if state.fabric == FabricType::CoutureSequin {
                let gl = ((r as f64 * 11.3 + c as f64 * 19.7 + sim.time * 5.2 + nx * 8.0).sin()
                    * 0.5
                    + 0.5)
                    .powf(20.0);
                if gl > 0.35 * (1.05 - state.sheen_intensity * 0.6) {
                    let mx = (p00.x + p11.x) * 0.5;
                    let my = (p00.y + p11.y) * 0.5;
                    ctx.set_fill_style_str(&format!("rgba(255,248,230,{:.2})", gl));
                    ctx.begin_path();
                    let _ = ctx.arc(mx, my, 1.3 + gl * 1.9, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            }
        }
    }

    // 6. Floating luxury silk dust motes & golden embers
    let active_count = ((particles.len() as f64) * state.particle_density).round() as usize;
    for (i, pt) in particles.iter_mut().enumerate() {
        pt.step(dt, w, h, sim.time);
        if i >= active_count {
            continue;
        }
        let twinkle = 0.5 + 0.5 * (sim.time * 2.1 + pt.phase).sin();
        let a = pt.alpha * twinkle * 0.72;
        ctx.set_fill_style_str(&format!("rgba({},{},{},{:.3})", ar, ag, ab, a));
        ctx.begin_path();
        let _ = ctx.arc(pt.x, pt.y, pt.radius, 0.0, std::f64::consts::TAU);
        ctx.fill();
    }
}

fn draw_spotlight_beam(ctx: &CanvasRenderingContext2d, beam: SpotlightBeam) {
    let (r, g, b) = beam.rgb;
    let grad = ctx.create_linear_gradient(beam.ox, beam.oy, beam.tx, beam.ty);
    let _ = grad.add_color_stop(
        0.0,
        &format!("rgba({},{},{},{:.3})", r, g, b, beam.alpha * 1.6),
    );
    let _ = grad.add_color_stop(
        0.65,
        &format!("rgba({},{},{},{:.3})", r, g, b, beam.alpha * 0.4),
    );
    let _ = grad.add_color_stop(1.0, &format!("rgba({},{},{},0)", r, g, b));
    ctx.set_fill_style_canvas_gradient(&grad);
    ctx.begin_path();
    ctx.move_to(beam.ox - 16.0, beam.oy);
    ctx.line_to(beam.ox + 16.0, beam.oy);
    ctx.line_to(beam.tx + beam.spread, beam.ty);
    ctx.line_to(beam.tx - beam.spread, beam.ty);
    ctx.close_path();
    ctx.fill();
}

fn draw_mannequin(
    ctx: &CanvasRenderingContext2d,
    cx: f64,
    h: f64,
    state: &DesignState,
    ar: u8,
    ag: u8,
    ab: u8,
) {
    let head_y = h * 0.115;
    let neck_y = h * 0.15;
    let floor_y = h * 0.87;

    // Brass atelier pedestal pole
    ctx.set_stroke_style_str(&format!("rgba({},{},{},0.48)", ar, ag, ab));
    ctx.set_line_width(2.2);
    ctx.begin_path();
    ctx.move_to(cx, neck_y);
    ctx.line_to(cx, floor_y);
    ctx.stroke();

    // Sculpted minimal couture head oval
    if let Ok(hg) = ctx.create_radial_gradient(cx - 4.0, head_y - 5.0, 2.0, cx, head_y, 20.0) {
        let _ = hg.add_color_stop(0.0, "rgba(246,240,230,0.42)");
        let _ = hg.add_color_stop(1.0, "rgba(40,34,46,0.18)");
        ctx.set_fill_style_canvas_gradient(&hg);
    }
    ctx.begin_path();
    let _ = ctx.ellipse(cx, head_y, 13.0, 18.0, 0.0, 0.0, std::f64::consts::TAU);
    ctx.fill();
    ctx.set_stroke_style_str(&format!("rgba({},{},{},0.35)", ar, ag, ab));
    ctx.set_line_width(1.0);
    ctx.stroke();

    // Minimalist gold hanger/shoulder collarbone bar
    let sw = match state.silhouette {
        Silhouette::StructuredBlazer | Silhouette::PleatedCape => 78.0,
        Silhouette::ALineCoat => 68.0,
        _ => 56.0,
    };
    ctx.set_stroke_style_str(&format!("rgba({},{},{},0.55)", ar, ag, ab));
    ctx.set_line_width(1.4);
    ctx.begin_path();
    ctx.move_to(cx - sw, h * 0.19);
    ctx.quadratic_curve_to(cx, neck_y + 10.0, cx + sw, h * 0.19);
    ctx.stroke();

    // Base stand disc
    ctx.set_stroke_style_str(&format!("rgba({},{},{},0.48)", ar, ag, ab));
    ctx.begin_path();
    let _ = ctx.ellipse(cx, floor_y, 38.0, 8.0, 0.0, 0.0, std::f64::consts::TAU);
    ctx.stroke();
}

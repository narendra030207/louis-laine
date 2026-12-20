use crate::state::{DesignState, Silhouette};

pub const COLS: usize = 24;
pub const ROWS: usize = 24;

#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ox: f64,
    pub oy: f64,
    pub oz: f64,
    pub rest_x: f64,
    pub rest_y: f64,
    pub rest_z: f64,
    pub pinned: bool,
    pub mass: f64,
}

#[derive(Clone, Copy)]
pub struct Constraint {
    pub a: usize,
    pub b: usize,
    pub rest: f64,
    pub is_shear: bool,
}

pub struct ClothSim {
    pub particles: Vec<Particle>,
    pub constraints: Vec<Constraint>,
    pub silhouette: Silhouette,
    pub skirt_length: f64,
    pub pleat_depth: f64,
    pub time: f64,
    pub width: f64,
    pub height: f64,
}

impl ClothSim {
    pub fn new(width: f64, height: f64, state: &DesignState) -> Self {
        let mut sim = Self {
            particles: Vec::with_capacity(COLS * ROWS),
            constraints: Vec::with_capacity(COLS * ROWS * 4),
            silhouette: state.silhouette,
            skirt_length: state.skirt_length,
            pleat_depth: state.pleat_depth,
            time: 0.0,
            width,
            height,
        };
        sim.rebuild(width, height, state);
        sim
    }

    pub fn idx(r: usize, c: usize) -> usize {
        r * COLS + c
    }

    /// Compute silhouette width profile as a function of normalized height v in [0, 1].
    fn half_width(silhouette: Silhouette, v: f64, base_scale: f64) -> f64 {
        let w = match silhouette {
            Silhouette::Ballgown => {
                if v < 0.28 {
                    let t = v / 0.28;
                    0.15 - 0.055 * t
                } else {
                    let t = (v - 0.28) / 0.72;
                    0.095 + 0.36 * t.powf(0.76)
                }
            }
            Silhouette::BiasSlip => {
                if v < 0.30 {
                    0.115 - 0.025 * (v / 0.30)
                } else {
                    let t = (v - 0.30) / 0.70;
                    0.09 + 0.145 * t.powf(1.2)
                }
            }
            Silhouette::PleatedCape => {
                if v < 0.18 {
                    0.14 + 0.10 * (v / 0.18)
                } else {
                    let t = (v - 0.18) / 0.82;
                    0.24 + 0.24 * t.powf(0.95)
                }
            }
            Silhouette::Mermaid => {
                if v < 0.28 {
                    0.13 - 0.045 * (v / 0.28)
                } else if v < 0.64 {
                    let t = (v - 0.28) / 0.36;
                    0.085 + 0.065 * (t * std::f64::consts::PI).sin()
                } else {
                    let t = (v - 0.64) / 0.36;
                    0.095 + 0.31 * t.powf(1.35)
                }
            }
            Silhouette::ALineCoat => {
                if v < 0.26 {
                    0.18 - 0.03 * (v / 0.26)
                } else {
                    let t = (v - 0.26) / 0.74;
                    0.15 + 0.19 * t
                }
            }
            Silhouette::StructuredBlazer => {
                if v < 0.34 {
                    0.21 - 0.075 * (v / 0.34)
                } else {
                    let t = (v - 0.34) / 0.66;
                    0.135 + 0.095 * t
                }
            }
        };
        w * base_scale
    }

    pub fn rebuild(&mut self, width: f64, height: f64, state: &DesignState) {
        self.width = width;
        self.height = height;
        self.silhouette = state.silhouette;
        self.skirt_length = state.skirt_length;
        self.pleat_depth = state.pleat_depth;
        self.particles.clear();
        self.constraints.clear();

        let cx = width * 0.5;
        let top_y = height * 0.19;
        let base_scale = width.min(height) * 0.92;
        let garment_h = (height * 0.62 * state.skirt_length).min(height * 0.72);

        let pleats_freq = match state.silhouette {
            Silhouette::PleatedCape => 11.0,
            Silhouette::Ballgown => 9.0,
            Silhouette::Mermaid => 7.0,
            Silhouette::BiasSlip => 5.0,
            Silhouette::ALineCoat => 4.0,
            Silhouette::StructuredBlazer => 3.0,
        };

        for r in 0..ROWS {
            let v = r as f64 / (ROWS - 1) as f64;
            let hw = Self::half_width(state.silhouette, v, base_scale);
            let y = top_y + v * garment_h;

            for c in 0..COLS {
                let u = c as f64 / (COLS - 1) as f64; // 0..1
                let nx = (u - 0.5) * 2.0; // -1..1
                let theta = nx * 1.15;

                // Cylindrical couture drape with sculpted pleats in Z
                let pleat_wave = (u * pleats_freq * std::f64::consts::PI * 2.0).sin();
                let pleat_amp = state.pleat_depth * (0.12 + 0.88 * v) * 22.0;
                let z = (theta.cos() * hw * 0.35) + pleat_wave * pleat_amp;
                let x = cx + nx * hw;

                // Pin the top shoulder/neckline rows (plus slight waist tack on fitted gowns)
                let pinned = r == 0
                    || (r == 1 && (c == 0 || c == COLS - 1 || c % 3 == 0))
                    || (matches!(state.silhouette, Silhouette::Ballgown | Silhouette::Mermaid)
                        && r == 6
                        && (c == 0 || c == COLS - 1));

                self.particles.push(Particle {
                    x,
                    y,
                    z,
                    ox: x,
                    oy: y,
                    oz: z,
                    rest_x: x,
                    rest_y: y,
                    rest_z: z,
                    pinned,
                    mass: 1.0 + v * 0.45,
                });
            }
        }

        // Structural + shear + bending constraints
        for r in 0..ROWS {
            for c in 0..COLS {
                let i = Self::idx(r, c);
                if c + 1 < COLS {
                    let j = Self::idx(r, c + 1);
                    let rest = dist(&self.particles[i], &self.particles[j]);
                    self.constraints.push(Constraint {
                        a: i,
                        b: j,
                        rest,
                        is_shear: false,
                    });
                }
                if r + 1 < ROWS {
                    let j = Self::idx(r + 1, c);
                    let rest = dist(&self.particles[i], &self.particles[j]);
                    self.constraints.push(Constraint {
                        a: i,
                        b: j,
                        rest,
                        is_shear: false,
                    });
                }
                if c + 1 < COLS && r + 1 < ROWS {
                    let j1 = Self::idx(r + 1, c + 1);
                    let rest1 = dist(&self.particles[i], &self.particles[j1]);
                    self.constraints.push(Constraint {
                        a: i,
                        b: j1,
                        rest: rest1,
                        is_shear: true,
                    });

                    let i2 = Self::idx(r, c + 1);
                    let j2 = Self::idx(r + 1, c);
                    let rest2 = dist(&self.particles[i2], &self.particles[j2]);
                    self.constraints.push(Constraint {
                        a: i2,
                        b: j2,
                        rest: rest2,
                        is_shear: true,
                    });
                }
            }
        }
    }

    pub fn step(
        &mut self,
        dt: f64,
        state: &DesignState,
        runway_mode: bool,
        pointer_down: bool,
        pointer_x: f64,
        pointer_y: f64,
        pointer_vx: f64,
        pointer_vy: f64,
    ) {
        if state.paused {
            return;
        }
        let dt_clamped = dt.min(0.032).max(0.008);
        self.time += dt_clamped;

        let (_, grav_scale, _) = state.fabric.physics_defaults();
        let wind_base = if runway_mode && state.runway_auto_wind {
            (state.wind_strength + 0.25 + 0.22 * (self.time * 1.15).sin()).clamp(0.1, 1.0)
        } else {
            state.wind_strength
        };

        let damping = 0.962 - (1.0 - state.drape_stiffness) * 0.015;
        let grav = 240.0 * grav_scale;
        let dt2 = dt_clamped * dt_clamped;

        let cx = self.width * 0.5;
        let sway_offset = if runway_mode {
            (self.time * 2.2).sin() * 14.0
        } else {
            (self.time * 0.85).sin() * 3.5
        };

        for r in 0..ROWS {
            let v = r as f64 / (ROWS - 1) as f64;
            for c in 0..COLS {
                let u = c as f64 / (COLS - 1) as f64;
                let idx = Self::idx(r, c);
                let p = &mut self.particles[idx];

                if p.pinned {
                    // Subtle alive breathing/walk motion on pinned shoulders
                    p.x = p.rest_x + sway_offset * (1.0 - v * 0.5);
                    p.y = p.rest_y
                        + if runway_mode {
                            (self.time * 4.4).cos().abs() * 3.2
                        } else {
                            0.0
                        };
                    p.ox = p.x;
                    p.oy = p.y;
                    continue;
                }

                let vx = (p.x - p.ox) * damping;
                let vy = (p.y - p.oy) * damping;
                let vz = (p.z - p.oz) * damping;

                p.ox = p.x;
                p.oy = p.y;
                p.oz = p.z;

                // Multi-frequency organic silk wind field
                let gust = ((self.time * 1.9 + v * 3.8 + u * 2.6).sin()
                    + 0.5 * (self.time * 3.7 - v * 5.2 + u * 4.4).cos())
                    * wind_base
                    * (45.0 + 185.0 * v * v);

                let z_flutter = (self.time * 2.8 + u * 9.0 + v * 4.2).sin()
                    * wind_base
                    * state.pleat_depth
                    * (12.0 + 48.0 * v);

                // Gentle shape memory pull so the couture silhouette stays recognizable
                let memory_k = (0.35 + state.drape_stiffness * 0.85) * (1.0 - v * 0.55) * 9.5;
                let fx = gust + (p.rest_x + sway_offset - p.x) * memory_k * 0.35;
                let fy = grav * (0.28 + 0.35 * v) + (p.rest_y - p.y) * memory_k * 0.25;
                let fz = z_flutter + (p.rest_z - p.z) * memory_k * 0.45;

                // Interactive drag & swirl impulse
                let mut ix = 0.0;
                let mut iy = 0.0;
                if pointer_down {
                    let dx = p.x - pointer_x;
                    let dy = p.y - pointer_y;
                    let d2 = dx * dx + dy * dy;
                    let radius = 115.0;
                    if d2 < radius * radius {
                        let falloff = 1.0 - (d2.sqrt() / radius);
                        ix = pointer_vx * falloff * 0.72;
                        iy = pointer_vy * falloff * 0.72;
                    }
                } else {
                    // Subtle hover breeze near cursor
                    let dx = p.x - pointer_x;
                    let dy = p.y - pointer_y;
                    let d2 = dx * dx + dy * dy;
                    if d2 < 90.0 * 90.0 && pointer_x > 1.0 {
                        let falloff = 1.0 - (d2.sqrt() / 90.0);
                        ix = dx.signum() * falloff * 0.35;
                    }
                }

                p.x += vx + (fx / p.mass) * dt2 + ix;
                p.y += vy + (fy / p.mass) * dt2 + iy;
                p.z += vz + (fz / p.mass) * dt2;

                // Keep hem above canvas floor
                let floor_y = self.height * 0.90;
                if p.y > floor_y {
                    p.y = floor_y;
                }
                // Keep from blowing completely off-stage
                let max_spread = (self.width * 0.48).max(200.0);
                if p.x < cx - max_spread {
                    p.x = cx - max_spread;
                } else if p.x > cx + max_spread {
                    p.x = cx + max_spread;
                }
            }
        }

        // Relax constraints (more iterations = crisper brocade/tweed)
        let iters = (4.0 + state.drape_stiffness * 6.0) as usize;
        let stiffness_factor = 0.55 + state.drape_stiffness * 0.42;

        for _ in 0..iters {
            for con in &self.constraints {
                let pa = self.particles[con.a];
                let pb = self.particles[con.b];
                let dx = pb.x - pa.x;
                let dy = pb.y - pa.y;
                let dz = pb.z - pa.z;
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                if d < 0.0001 {
                    continue;
                }
                let diff = (d - con.rest) / d;
                let k = if con.is_shear {
                    stiffness_factor * 0.62
                } else {
                    stiffness_factor
                };
                let ox = dx * 0.5 * diff * k;
                let oy = dy * 0.5 * diff * k;
                let oz = dz * 0.5 * diff * k;

                if !pa.pinned && !pb.pinned {
                    self.particles[con.a].x += ox;
                    self.particles[con.a].y += oy;
                    self.particles[con.a].z += oz;
                    self.particles[con.b].x -= ox;
                    self.particles[con.b].y -= oy;
                    self.particles[con.b].z -= oz;
                } else if !pa.pinned {
                    self.particles[con.a].x += ox * 1.6;
                    self.particles[con.a].y += oy * 1.6;
                    self.particles[con.a].z += oz * 1.6;
                } else if !pb.pinned {
                    self.particles[con.b].x -= ox * 1.6;
                    self.particles[con.b].y -= oy * 1.6;
                    self.particles[con.b].z -= oz * 1.6;
                }
            }
        }
    }
}

fn dist(a: &Particle, b: &Particle) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dz = b.z - a.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

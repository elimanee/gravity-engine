//! What flies about for a moment in the 3D worlds: dust, smoke, sparks,
//! drops, streaks of wind; and the soft discs and glows drawn with them.
//! All of it soft little pictures turned to the camera, in one or two
//! meshes a frame.

use super::gfx::rgba;
use macroquad::models::Vertex;
use macroquad::prelude::*;

/// The most bits at once.
const MOST: usize = 700;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    /// A soft disc: dust, smoke, a glow.
    Soft,
    /// A star of four points: a glint.
    Star,
}

#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub at: Vec3,
    /// Metres a second, how much of it is left after a second, and what
    /// pulls it down (m/s²).
    pub vel: Vec3,
    pub keeps: f32,
    pub falls: f32,
    /// Seconds in, and how long it lasts.
    pub age: f32,
    pub lasts: f32,
    /// Across at first and at the end (m).
    pub size: (f32, f32),
    pub colour: (Color, Color),
    pub look: Look,
    /// Drawn out along the way it goes, this many seconds of it.
    pub streak: f32,
}

impl Default for Bit {
    fn default() -> Self {
        Bit {
            at: Vec3::ZERO,
            vel: Vec3::ZERO,
            keeps: 0.2,
            falls: 0.0,
            age: 0.0,
            lasts: 0.5,
            size: (0.3, 0.6),
            colour: (WHITE, WHITE),
            look: Look::Soft,
            streak: 0.0,
        }
    }
}

pub struct Fx {
    pub bits: Vec<Bit>,
    rng: u32,
}

impl Default for Fx {
    fn default() -> Self {
        Fx { bits: vec![], rng: 0x9e37_79b9 }
    }
}

const fn white(v: f32, a: f32) -> Color {
    Color::new(v, v, v, a)
}

impl Fx {
    /// −1 to 1.
    fn any(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng % 20_001) as f32 / 10_000.0 - 1.0
    }

    fn any3(&mut self) -> Vec3 {
        vec3(self.any(), self.any(), self.any())
    }

    pub fn add(&mut self, b: Bit) {
        if self.bits.len() < MOST {
            self.bits.push(b);
        }
    }

    /// Dust kicked up at `at`, drifting along `way` (m/s): `n` puffs, `size`
    /// across at their largest.
    pub fn dust(&mut self, at: Vec3, way: Vec3, n: usize, size: f32) {
        for _ in 0..n {
            let (a, k) = (self.any3(), self.any() * 0.5 + 0.5);
            self.add(Bit {
                at: at + vec3(a.x, 0.1, a.z) * 0.2,
                vel: way * (0.4 + k * 0.6) + vec3(a.x, 0.6 + k, a.z) * 0.9,
                keeps: 0.04,
                falls: -0.4,
                lasts: 0.3 + k * 0.35,
                size: (size * 0.3, size * (0.7 + k * 0.5)),
                colour: (Color::new(0.93, 0.89, 0.78, 0.55), Color::new(0.93, 0.9, 0.82, 0.0)),
                ..Default::default()
            });
        }
    }

    /// Glints flying out of `at`: a ring caught, sparks.
    pub fn glints(&mut self, at: Vec3, n: usize, speed: f32, colour: Color) {
        for _ in 0..n {
            let out = self.any3();
            let k = self.any() * 0.5 + 0.5;
            self.add(Bit {
                at: at + out * 0.25,
                vel: out * speed + Vec3::Y * speed * 0.4,
                keeps: 0.05,
                falls: 2.0,
                lasts: 0.25 + k * 0.3,
                size: (0.35 + k * 0.3, 0.05),
                colour: (colour, Color { a: colour.a * 0.6, ..colour }),
                look: Look::Star,
                ..Default::default()
            });
        }
    }

    /// Something bursting at `at`, `size` metres across: a flash, bits of
    /// fire, smoke after.
    pub fn burst(&mut self, at: Vec3, size: f32) {
        self.add(Bit {
            at,
            lasts: 0.18,
            size: (size * 1.2, size * 2.6),
            colour: (Color::new(1.0, 0.97, 0.8, 0.95), Color::new(1.0, 0.7, 0.2, 0.0)),
            ..Default::default()
        });
        for k in 0..18 {
            let out = self.any3().normalize_or(Vec3::Y);
            let q = self.any() * 0.5 + 0.5;
            let fire = k < 8;
            self.add(Bit {
                at: at + out * size * 0.2,
                vel: out * size * (3.0 + q * 3.0),
                keeps: 0.03,
                falls: if fire { 0.0 } else { -1.2 },
                lasts: if fire { 0.25 + q * 0.2 } else { 0.5 + q * 0.6 },
                size: (size * 0.35, size * if fire { 0.5 } else { 1.1 }),
                colour: if fire {
                    (Color::new(1.0, 0.75, 0.2, 0.95), Color::new(1.0, 0.3, 0.05, 0.0))
                } else {
                    (Color::new(0.55, 0.52, 0.5, 0.6), white(0.75, 0.0))
                },
                ..Default::default()
            });
        }
        self.glints(at, (size * 5.0).min(14.0) as usize, size * 5.0, Color::new(1.0, 0.9, 0.5, 1.0));
    }

    /// Water thrown up at `at`.
    pub fn splash(&mut self, at: Vec3) {
        for k in 0..60 {
            let a = self.any3();
            let q = self.any() * 0.5 + 0.5;
            let drop = k % 3 != 0;
            self.add(Bit {
                at: at + vec3(a.x, 0.0, a.z) * 0.7,
                vel: vec3(a.x * 4.0, 6.0 + q * 9.0, a.z * 4.0) * if drop { 1.0 } else { 0.45 },
                keeps: 0.6,
                falls: 18.0,
                lasts: 0.7 + q * 0.6,
                size: if drop { (0.35, 0.12) } else { (0.8, 2.6) },
                colour: (Color::new(0.93, 0.97, 1.0, if drop { 0.95 } else { 0.55 }), Color::new(0.8, 0.9, 1.0, 0.0)),
                ..Default::default()
            });
        }
    }

    /// Wind rushing past someone at `at` going `vel` (m/s).
    pub fn wind(&mut self, at: Vec3, vel: Vec3) {
        let way = vel.normalize_or(Vec3::X);
        let (a, b) = (way.cross(Vec3::Y).normalize_or(Vec3::Z), self.any() * std::f32::consts::PI);
        let up = a.cross(way);
        let out = (a * b.cos() + up * b.sin().abs()) * (2.2 + self.any().abs() * 2.2);
        self.add(Bit {
            at: at + way * 9.0 + out,
            vel: vel * -0.25,
            keeps: 1.0,
            lasts: 0.35,
            size: (0.035, 0.035),
            colour: (white(1.0, 0.0), white(1.0, 0.55)),
            streak: 0.35,
            ..Default::default()
        });
    }

    pub fn step(&mut self, dt: f32) {
        self.bits.retain_mut(|b| {
            b.age += dt;
            b.vel *= b.keeps.powf(dt);
            b.vel.y -= b.falls * dt;
            b.at += b.vel * dt;
            b.age < b.lasts
        });
    }

    /// Everything flying about, as quads for the camera `q` is for.
    pub fn draw(&self, q: &mut Quads) {
        for b in &self.bits {
            let k = b.age / b.lasts;
            let mix = |a: f32, z: f32| a + (z - a) * k;
            let (c, z) = b.colour;
            let colour = Color::new(mix(c.r, z.r), mix(c.g, z.g), mix(c.b, z.b), mix(c.a, z.a));
            // Most of the growing comes first.
            let size = b.size.0 + (b.size.1 - b.size.0) * (1.0 - (1.0 - k) * (1.0 - k));
            if b.streak > 0.0 {
                q.line(b.at, b.at + b.vel * b.streak, size, colour);
            } else {
                q.facing(b.at, size, b.look, colour);
            }
        }
    }
}

/// The two pictures side by side: a soft disc, and a star.
pub fn pictures() -> Texture2D {
    let n = 64usize;
    let mut data = vec![255u8; n * 2 * n * 4];
    for y in 0..n {
        for x in 0..n * 2 {
            let (u, v) = (((x % n) as f32 + 0.5) / n as f32 * 2.0 - 1.0, (y as f32 + 0.5) / n as f32 * 2.0 - 1.0);
            let r = (u * u + v * v).sqrt();
            let a = if x < n {
                (1.0 - r).clamp(0.0, 1.0).powf(1.2)
            } else {
                let arms = (0.05 / (u.abs() * v.abs() + 0.012)).min(4.0) * 0.25;
                (arms * (1.0 - r).max(0.0) * 1.4 + (1.0 - r * 3.0).max(0.0)).clamp(0.0, 1.0)
            };
            data[(y * n * 2 + x) * 4 + 3] = (a * 255.0) as u8;
        }
    }
    Texture2D::from_rgba8((n * 2) as u16, n as u16, &data)
}

/// Quads turned to the camera, gathered to be drawn at once.
pub struct Quads {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    vertices: Vec<Vertex>,
}

impl Quads {
    /// For a camera at `eye` looking along `ahead`.
    pub fn new(eye: Vec3, ahead: Vec3) -> Quads {
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        Quads { eye, right, up: right.cross(ahead).normalize_or(Vec3::Y), vertices: vec![] }
    }

    fn quad(&mut self, at: Vec3, across: Vec3, along: Vec3, look: Look, c: Color) {
        // Just inside each picture, so that the other does not show.
        let (u0, u1) = if look == Look::Soft { (0.01, 0.49) } else { (0.51, 0.99) };
        let c = rgba(Color::new(c.r.min(1.0), c.g.min(1.0), c.b.min(1.0), c.a.clamp(0.0, 1.0)));
        for (p, u, v) in [
            (at - across - along, u0, 1.0),
            (at + across - along, u1, 1.0),
            (at + across + along, u1, 0.0),
            (at - across + along, u0, 0.0),
        ] {
            self.vertices.push(Vertex { position: p, uv: vec2(u, v), color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) });
        }
    }

    /// Facing the camera, `size` across.
    pub fn facing(&mut self, at: Vec3, size: f32, look: Look, c: Color) {
        self.quad(at, self.right * size / 2.0, self.up * size / 2.0, look, c);
    }

    /// Lying on a surface.
    pub fn lying(&mut self, at: Vec3, normal: Vec3, size: f32, c: Color) {
        let a = normal.cross(if normal.x.abs() < 0.7 { Vec3::X } else { Vec3::Z }).normalize_or(Vec3::Z);
        self.quad(at, a * size / 2.0, a.cross(normal) * size / 2.0, Look::Soft, c);
    }

    /// A line from `a` to `b`, `wide` metres.
    pub fn line(&mut self, a: Vec3, b: Vec3, wide: f32, c: Color) {
        let mid = (a + b) / 2.0;
        let across = (b - a).cross(self.eye - mid).normalize_or_zero();
        self.quad(mid, across * wide, (b - a) / 2.0, Look::Soft, c);
    }

    pub fn draw(self, pictures: &Texture2D) {
        // Each of 1000 quads: well inside a draw call.
        for part in self.vertices.chunks(4000) {
            let n = part.len() as u16 / 4;
            draw_mesh(&Mesh {
                vertices: part.to_vec(),
                indices: (0..n).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|i| k * 4 + i)).collect(),
                texture: Some(pictures.clone()),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_fly_fade_and_go_and_there_are_never_too_many() {
        let mut fx = Fx::default();
        fx.burst(Vec3::ZERO, 1.0);
        fx.dust(Vec3::ZERO, Vec3::X, 5, 0.5);
        fx.splash(Vec3::ZERO);
        assert!(fx.bits.len() > 60);
        let mut q = Quads::new(vec3(0.0, 2.0, 5.0), -Vec3::Z);
        fx.draw(&mut q);
        assert_eq!(q.vertices.len(), fx.bits.len() * 4);
        assert!(q.vertices.iter().all(|v| v.position.is_finite()));
        for _ in 0..180 {
            fx.step(1.0 / 60.0);
        }
        assert!(fx.bits.is_empty(), "all gone after three seconds");
        for _ in 0..200 {
            fx.burst(Vec3::ZERO, 1.0);
        }
        assert_eq!(fx.bits.len(), MOST);
    }
}

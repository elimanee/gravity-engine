//! The characters, badniks and things built from simple shapes: what is
//! drawn when no model files are there (and in the docs' pictures). A
//! character is a few parts (body and head, arms, legs) swung about their
//! joints for running; curled up, a spiky ball.
//!
//! Model space: x forward, y up, z to the right, feet at y = 0, a character
//! about 1.5 m tall.

use super::gfx::{cuboid, cylinder, sphere, torus, Shape};
use super::phys::Solid;
use super::sandbox::Stuff;
use super::scenery::island;
use crate::sonic::Character;
use macroquad::prelude::*;

/// What a character is doing, for the drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    /// Through the run cycle (radians, goes on growing).
    pub phase: f32,
    /// Speed (guide px a frame).
    pub speed: f32,
    pub ball: bool,
    /// The ball's spin (radians).
    pub spin: f32,
    pub air: bool,
    pub flying: bool,
    pub gliding: bool,
    pub hammer: Option<u32>,
    pub skidding: bool,
    /// The model pack's animation (SRB2's names) and how far into it.
    pub anim: &'static str,
    pub time: f32,
}

/// A character's parts, ready to draw.
pub struct Figure {
    body: Vec<Mesh>,
    arm: [Vec<Mesh>; 2],
    leg: [Vec<Mesh>; 2],
    ball: Vec<Mesh>,
    extra: Vec<Mesh>,
    /// Amy's hammer, held in her right hand (drawn while she swings it).
    hammer: Vec<Mesh>,
    shoulder: [Vec3; 2],
    hip: [Vec3; 2],
}

struct Look {
    main: Color,
    skin: Color,
    shoe: Color,
    eye: Color,
    glove: Color,
}

fn look(c: Character) -> Look {
    let base = look_of(c.base());
    let rgb = |c: [u8; 3]| Color::new(c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0);
    match c.colours() {
        Some([main, second, shoe]) => Look { main: rgb(main), skin: rgb(second), shoe: rgb(shoe), ..base },
        None => base,
    }
}

fn look_of(c: Character) -> Look {
    let skin = Color::new(0.98, 0.78, 0.6, 1.0);
    match c {
        Character::Sonic => Look {
            main: Color::new(0.1, 0.32, 0.92, 1.0),
            skin,
            shoe: Color::new(0.9, 0.12, 0.12, 1.0),
            eye: Color::new(0.1, 0.55, 0.2, 1.0),
            glove: WHITE,
        },
        Character::Tails => Look {
            main: Color::new(0.98, 0.62, 0.15, 1.0),
            skin: Color::new(1.0, 0.96, 0.9, 1.0),
            shoe: Color::new(0.9, 0.15, 0.15, 1.0),
            eye: Color::new(0.15, 0.35, 0.8, 1.0),
            glove: WHITE,
        },
        Character::Knuckles => Look {
            main: Color::new(0.86, 0.14, 0.16, 1.0),
            skin,
            shoe: Color::new(0.2, 0.7, 0.3, 1.0),
            eye: Color::new(0.6, 0.2, 0.6, 1.0),
            glove: WHITE,
        },
        Character::Amy => Look {
            main: Color::new(1.0, 0.5, 0.7, 1.0),
            skin,
            shoe: Color::new(0.9, 0.15, 0.2, 1.0),
            eye: Color::new(0.2, 0.6, 0.3, 1.0),
            glove: WHITE,
        },
        Character::Exe => Look {
            main: Color::new(0.08, 0.2, 0.62, 1.0),
            skin: Color::new(0.9, 0.72, 0.58, 1.0),
            shoe: Color::new(0.55, 0.05, 0.05, 1.0),
            eye: Color::new(0.9, 0.05, 0.05, 1.0),
            glove: Color::new(0.85, 0.85, 0.85, 1.0),
        },
        Character::Custom(_) => look_of(Character::Sonic),
    }
}

/// `s` turned so its y axis points along `dir`, then put at `at`.
fn along(s: &Shape, dir: Vec3, at: Vec3) -> Shape {
    let mut out = Shape::default();
    let q = Quat::from_rotation_arc(Vec3::Y, dir.normalize());
    out.append(s, Mat4::from_rotation_translation(q, at));
    out
}

/// A cone from `at` out along `dir`, `len` long, `r` wide at the base.
fn spike(at: Vec3, dir: Vec3, len: f32, r: f32, c: Color) -> Shape {
    along(&cylinder(Vec3::ZERO, 0.0, len, r, 0.0, 7, c), dir, at)
}

fn eyes(s: &mut Shape, l: &Look, centre: Vec3, black: bool) {
    for side in [-1.0f32, 1.0] {
        let white = if black { Color::new(0.03, 0.03, 0.05, 1.0) } else { WHITE };
        s.append(&sphere(centre + vec3(0.0, 0.0, side * 0.09), vec3(0.06, 0.12, 0.085), 6, 8, white), Mat4::IDENTITY);
        s.append(
            &sphere(centre + vec3(0.05, 0.0, side * 0.075), vec3(0.025, 0.05, 0.035), 4, 6, l.eye),
            Mat4::IDENTITY,
        );
    }
}

impl Figure {
    pub fn new(c: Character) -> Figure {
        let l = look(c);
        // Shaped as their base, Amy's hammer for whoever swings one.
        let hammer_too = c.kit().has(crate::sonic::kit::Ability::Hammer);
        let c = c.base();
        let mut body = Shape::default();
        let head = vec3(0.02, 1.12, 0.0);
        // Body and belly.
        if matches!(c, Character::Amy) {
            body.append(
                &cylinder(vec3(0.0, 0.0, 0.0), 0.4, 0.8, 0.36, 0.18, 12, Color::new(0.85, 0.12, 0.2, 1.0)),
                Mat4::IDENTITY,
            );
        } else {
            body.append(&sphere(vec3(0.0, 0.62, 0.0), vec3(0.25, 0.3, 0.25), 12, 16, l.main), Mat4::IDENTITY);
            body.append(&sphere(vec3(0.1, 0.58, 0.0), vec3(0.18, 0.22, 0.19), 10, 14, l.skin), Mat4::IDENTITY);
        }
        // Head, muzzle, nose, eyes.
        body.append(&sphere(head, Vec3::splat(0.34), 14, 20, l.main), Mat4::IDENTITY);
        body.append(&sphere(head + vec3(0.24, -0.08, 0.0), vec3(0.14, 0.11, 0.19), 6, 8, l.skin), Mat4::IDENTITY);
        body.append(&sphere(head + vec3(0.38, -0.04, 0.0), Vec3::splat(0.045), 4, 6, BLACK), Mat4::IDENTITY);
        eyes(&mut body, &l, head + vec3(0.26, 0.08, 0.0), matches!(c, Character::Exe));
        // Ears.
        for side in [-1.0f32, 1.0] {
            body.append(
                &spike(head + vec3(-0.04, 0.24, side * 0.16), vec3(-0.2, 1.0, side * 0.3), 0.2, 0.08, l.main),
                Mat4::IDENTITY,
            );
        }
        // Spikes, quills, dreadlocks or hair.
        let back = head + vec3(-0.18, 0.0, 0.0);
        match c {
            Character::Sonic | Character::Exe | Character::Custom(_) => {
                for (dy, dz) in [(0.18, 0.0), (0.0, 0.0), (-0.18, 0.0), (0.06, 0.16), (0.06, -0.16)] {
                    let dir = vec3(-1.0, dy * 2.0 - 0.3, dz * 2.0);
                    body.append(&spike(back + vec3(0.0, dy, dz), dir, 0.55, 0.15, l.main), Mat4::IDENTITY);
                }
                body.append(&spike(vec3(-0.18, 0.72, 0.0), vec3(-1.0, -0.2, 0.0), 0.25, 0.1, l.main), Mat4::IDENTITY);
            }
            Character::Tails => {
                for dz in [-0.1f32, 0.0, 0.1] {
                    body.append(
                        &spike(head + vec3(0.15, 0.3, dz), vec3(0.6, 0.6, dz * 2.0), 0.18, 0.07, l.main),
                        Mat4::IDENTITY,
                    );
                }
            }
            Character::Knuckles => {
                for (dy, dz) in [(0.1, -0.12), (0.1, 0.12), (-0.05, 0.0), (0.2, 0.0)] {
                    let dir = vec3(-0.5, -1.0, dz * 2.0);
                    body.append(&spike(back + vec3(0.0, dy, dz), dir, 0.6, 0.12, l.main), Mat4::IDENTITY);
                }
                body.append(&sphere(vec3(0.16, 0.74, 0.0), vec3(0.06, 0.1, 0.18), 5, 8, WHITE), Mat4::IDENTITY);
            }
            Character::Amy => {
                for dz in [-0.2f32, 0.0, 0.2] {
                    body.append(
                        &spike(back + vec3(0.0, -0.1, dz), vec3(-0.4, -1.0, dz), 0.3, 0.11, l.main),
                        Mat4::IDENTITY,
                    );
                }
                body.append(
                    &torus(0.25, 0.04, 16, 6, Color::new(0.9, 0.1, 0.2, 1.0)),
                    Mat4::from_translation(head + vec3(0.0, 0.22, 0.0)),
                );
                body.append(&sphere(vec3(0.0, 0.62, 0.0), vec3(0.17, 0.2, 0.17), 6, 8, l.main), Mat4::IDENTITY);
            }
        }
        let mut extra = Shape::default();
        if matches!(c, Character::Tails) {
            for side in [-1.0f32, 1.0] {
                extra.append(
                    &spike(vec3(-0.2, 0.45, side * 0.1), vec3(-1.0, 0.5, side * 0.6), 0.6, 0.14, l.main),
                    Mat4::IDENTITY,
                );
            }
        }
        // Arms (pivot at the shoulder, hanging down) and legs (at the hip).
        let shoulder = [vec3(0.0, 0.8, -0.24), vec3(0.0, 0.8, 0.24)];
        let hip = [vec3(0.0, 0.4, -0.12), vec3(0.0, 0.4, 0.12)];
        let fist = if matches!(c, Character::Knuckles) { 0.13 } else { 0.09 };
        let arm = shoulder.map(|s| {
            let mut a = cylinder(s, -0.38, 0.0, 0.045, 0.05, 6, l.skin);
            if matches!(c, Character::Sonic | Character::Exe | Character::Knuckles) {
                a = cylinder(
                    s,
                    -0.38,
                    0.0,
                    0.045,
                    0.05,
                    6,
                    if matches!(c, Character::Knuckles) { l.main } else { l.skin },
                );
            }
            a.append(&sphere(s + vec3(0.02, -0.42, 0.0), Vec3::splat(fist), 6, 8, l.glove), Mat4::IDENTITY);
            a.meshes(None)
        });
        let leg = hip.map(|h| {
            let mut g = cylinder(h, -0.32, 0.0, 0.05, 0.055, 6, l.main);
            g.append(&sphere(h + vec3(0.09, -0.34, 0.0), vec3(0.2, 0.08, 0.1), 6, 8, l.shoe), Mat4::IDENTITY);
            g.append(&cylinder(h + vec3(0.0, -0.33, 0.0), 0.0, 0.06, 0.07, 0.07, 8, WHITE), Mat4::IDENTITY);
            g.meshes(None)
        });
        // Curled up: a ball with the spikes swept round.
        let mut ball = sphere(Vec3::ZERO, Vec3::splat(0.45), 14, 20, l.main);
        // Rows of spikes swept back round it, and his belly showing.
        for (row, z) in [-0.24f32, 0.0, 0.24].into_iter().enumerate() {
            for k in 0..5 {
                let a = (k as f32 + row as f32 * 0.5) / 5.0 * std::f32::consts::TAU;
                let out = vec3(a.cos(), a.sin(), 0.0);
                let tangent = vec3(-a.sin(), a.cos(), 0.0);
                let r = (0.45f32 * 0.45 - z * z).sqrt() * 0.82;
                let at = out * r + Vec3::Z * z;
                ball.append(&spike(at, out * 0.55 - tangent + Vec3::Z * z, 0.32, 0.13, l.main), Mat4::IDENTITY);
            }
        }
        ball.append(&sphere(vec3(0.27, 0.12, 0.0), vec3(0.2, 0.2, 0.26), 7, 10, l.skin), Mat4::IDENTITY);
        ball.append(&sphere(vec3(-0.12, -0.3, 0.13), vec3(0.2, 0.17, 0.1), 6, 8, l.shoe), Mat4::IDENTITY);
        ball.append(&sphere(vec3(-0.12, -0.3, -0.13), vec3(0.2, 0.17, 0.1), 6, 8, l.shoe), Mat4::IDENTITY);
        let ball = ball.shiny(0.35);
        // The hammer: a handle down from the hand along the arm, the head
        // at its end.
        let hammer = if hammer_too || matches!(c, Character::Amy) {
            let hand = shoulder[1] + vec3(0.02, -0.42, 0.0);
            let mut h = cylinder(hand, -0.05, 0.65, 0.035, 0.035, 6, Color::new(0.55, 0.35, 0.2, 1.0));
            let head = hand + vec3(0.0, 0.72, 0.0);
            h.append(
                &cuboid(head - vec3(0.2, 0.17, 0.32), head + vec3(0.2, 0.17, 0.32), Color::new(0.9, 0.15, 0.2, 1.0)),
                Mat4::IDENTITY,
            );
            for z in [-0.34f32, 0.34] {
                h.append(
                    &cuboid(
                        head + vec3(-0.21, -0.18, z - 0.03),
                        head + vec3(0.21, 0.18, z + 0.03),
                        Color::new(1.0, 0.8, 0.15, 1.0),
                    ),
                    Mat4::IDENTITY,
                );
            }
            h.meshes(None)
        } else {
            vec![]
        };
        Figure {
            body: body.shiny(0.12).meshes(None),
            arm,
            leg,
            ball: ball.meshes(None),
            extra: extra.meshes(None),
            hammer,
            shoulder,
            hip,
        }
    }

    /// Draw at `place` (model space to world: feet at its origin).
    pub fn draw(&self, place: Mat4, pose: &Pose) {
        use super::gfx::draw_at;
        if pose.ball {
            let centre = place * Mat4::from_translation(vec3(0.0, 0.5, 0.0)) * Mat4::from_rotation_z(-pose.spin);
            draw_at(&self.ball, centre);
            return;
        }
        let run = (pose.speed / 6.0).clamp(0.0, 1.0);
        // Breathing when he stands; up and down with his steps when he runs.
        let bob = if pose.air { 0.0 } else { (pose.phase * 2.0).sin() * (0.012 + run * 0.035) };
        let place = place * Mat4::from_translation(vec3(0.0, bob, 0.0));
        let lean = if pose.skidding { -0.35 } else { run * 0.3 };
        let base = place * Mat4::from_rotation_z(-lean);
        draw_at(&self.body, base);
        let wag = (pose.phase * 1.5).sin() * 0.25;
        let tails = if pose.flying { (pose.phase * 4.0).sin() * 0.6 } else { wag };
        draw_at(&self.extra, base * pivot(vec3(-0.2, 0.45, 0.0), Mat4::from_rotation_x(tails)));
        let swing = pose.phase.sin() * (0.25 + run * 0.85);
        for k in 0..2 {
            let side = if k == 0 { 1.0 } else { -1.0 };
            let (arm, leg) = if pose.gliding {
                (Mat4::from_rotation_z(2.9), Mat4::from_rotation_z(-0.3))
            } else if pose.air {
                (Mat4::from_rotation_z(0.6 + side * 0.3), Mat4::from_rotation_z(side * 0.4))
            } else if let Some(t) = pose.hammer {
                let a = 2.6 - (t as f32 / 16.0).min(1.0) * 3.4;
                (Mat4::from_rotation_z(a), Mat4::from_rotation_z(side * 0.2))
            } else {
                (Mat4::from_rotation_z(-swing * side), Mat4::from_rotation_z(swing * side))
            };
            draw_at(&self.arm[k], base * pivot(self.shoulder[k], arm));
            draw_at(&self.leg[k], base * pivot(self.hip[k], leg));
            if k == 1 && pose.hammer.is_some() {
                draw_at(&self.hammer, base * pivot(self.shoulder[k], arm));
            }
        }
    }
}

/// `turn` applied about `at`.
fn pivot(at: Vec3, turn: Mat4) -> Mat4 {
    Mat4::from_translation(at) * turn * Mat4::from_translation(-at)
}

/// Things in the worlds, built once.
pub struct Props {
    pub ring: Vec<Mesh>,
    pub spring: Vec<Mesh>,
    pub spring_red: Vec<Mesh>,
    pub panel: Vec<Mesh>,
    pub crawler: Vec<Mesh>,
    pub flyer: Vec<Mesh>,
    pub cloud: Vec<Mesh>,
    pub islands: Vec<Vec<Mesh>>,
    /// The things to play with, each in its colours (by [`Stuff::ALL`]'s order).
    stuff: Vec<Vec<Vec<Mesh>>>,
}

impl Default for Props {
    fn default() -> Self {
        Self::new()
    }
}

impl Props {
    pub fn new() -> Props {
        let gold = Color::new(1.0, 0.82, 0.15, 1.0);
        let ring = {
            let mut t = torus(0.36, 0.07, 18, 6, gold);
            let mut s = Shape::default();
            s.append(&t, Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2));
            t = s.shiny(1.0);
            t.meshes(None)
        };
        let spring_of = |top: Color| {
            let mut s = cylinder(Vec3::ZERO, 0.0, 0.2, 0.55, 0.55, 14, Color::new(0.35, 0.36, 0.4, 1.0));
            for k in 0..3 {
                s.append(
                    &torus(0.38, 0.05, 14, 5, Color::new(0.75, 0.75, 0.8, 1.0)),
                    Mat4::from_translation(vec3(0.0, 0.3 + k as f32 * 0.13, 0.0)),
                );
            }
            s.append(&cylinder(Vec3::ZERO, 0.62, 0.8, 0.6, 0.55, 14, top), Mat4::IDENTITY);
            s.shiny(0.6).meshes(None)
        };
        let panel = {
            let mut s = cuboid(vec3(-1.0, 0.0, -0.8), vec3(1.0, 0.06, 0.8), Color::new(0.3, 0.3, 0.35, 1.0));
            for k in 0..3 {
                let x = -0.6 + k as f32 * 0.5;
                let y = 0.07;
                let c = Color::new(1.0, 0.85, 0.1, 1.0);
                let a = vec3(x + 0.35, y, 0.0);
                let b = vec3(x, y, -0.55);
                let d = vec3(x, y, 0.55);
                let i0 = s.vertex(a, Vec3::Y, Vec2::ZERO, c);
                let i1 = s.vertex(d, Vec3::Y, Vec2::ZERO, c);
                let i2 = s.vertex(b, Vec3::Y, Vec2::ZERO, c);
                let i3 = s.vertex(vec3(x + 0.15, y, 0.0), Vec3::Y, Vec2::ZERO, Color::new(0.3, 0.3, 0.35, 1.0));
                s.tri(i0, i2, i1);
                let _ = i3;
            }
            s.meshes(None)
        };
        let crawler = {
            let red = Color::new(0.85, 0.12, 0.1, 1.0);
            let mut s = sphere(vec3(0.0, 0.55, 0.0), vec3(0.7, 0.42, 0.55), 8, 12, red);
            s.append(
                &sphere(vec3(0.55, 0.5, 0.0), vec3(0.3, 0.28, 0.32), 6, 8, Color::new(0.15, 0.2, 0.55, 1.0)),
                Mat4::IDENTITY,
            );
            for side in [-1.0f32, 1.0] {
                s.append(&sphere(vec3(0.75, 0.6, side * 0.12), Vec3::splat(0.08), 4, 6, WHITE), Mat4::IDENTITY);
                for k in 0..2 {
                    let x = -0.3 + k as f32 * 0.5;
                    s.append(
                        &cylinder(vec3(x, 0.0, side * 0.45), 0.0, 0.25, 0.14, 0.14, 8, Color::new(0.2, 0.2, 0.22, 1.0)),
                        Mat4::IDENTITY,
                    );
                }
            }
            s.meshes(None)
        };
        let flyer = {
            let mut s = sphere(vec3(0.0, 0.0, 0.0), vec3(0.6, 0.3, 0.3), 8, 10, Color::new(0.15, 0.2, 0.6, 1.0));
            s.append(
                &sphere(vec3(-0.3, 0.0, 0.0), vec3(0.3, 0.25, 0.25), 6, 8, Color::new(1.0, 0.75, 0.1, 1.0)),
                Mat4::IDENTITY,
            );
            for side in [-1.0f32, 1.0] {
                s.append(
                    &sphere(vec3(0.0, 0.3, side * 0.35), vec3(0.3, 0.04, 0.35), 4, 8, Color::new(0.85, 0.9, 1.0, 0.8)),
                    Mat4::IDENTITY,
                );
            }
            s.append(
                &spike(vec3(-0.5, 0.0, 0.0), vec3(-0.3, -1.0, 0.0), 0.4, 0.08, Color::new(0.8, 0.8, 0.85, 1.0)),
                Mat4::IDENTITY,
            );
            s.meshes(None)
        };
        let cloud = {
            let white = Color::new(1.0, 1.0, 1.0, 1.0);
            let mut s = sphere(Vec3::ZERO, vec3(22.0, 5.0, 12.0), 6, 10, white);
            for (at, size) in [
                (vec3(-16.0, -1.0, 4.0), vec3(14.0, 4.0, 9.0)),
                (vec3(15.0, -1.5, -3.0), vec3(16.0, 3.5, 10.0)),
                (vec3(2.0, 3.0, 0.0), vec3(11.0, 4.5, 8.0)),
            ] {
                s.append(&sphere(at, size, 5, 9, white), Mat4::IDENTITY);
            }
            s.meshes(None)
        };
        Props {
            ring,
            spring: spring_of(Color::new(1.0, 0.85, 0.1, 1.0)),
            spring_red: spring_of(Color::new(0.95, 0.15, 0.12, 1.0)),
            panel,
            crawler,
            flyer,
            cloud,
            islands: (1..=3).map(|k| island(k).meshes(None)).collect(),
            stuff: Stuff::ALL.into_iter().map(stuff_meshes).collect(),
        }
    }

    /// A thing's meshes, in the colour `hue` gives it.
    pub fn stuff(&self, stuff: Stuff, hue: u32) -> &[Mesh] {
        let kinds = Stuff::ALL.iter().position(|s| *s == stuff).map_or(&self.stuff[0], |i| &self.stuff[i]);
        &kinds[hue as usize % kinds.len()]
    }
}

/// The colours of what comes in several.
const HUES: [Color; 6] = [
    Color::new(0.95, 0.3, 0.32, 1.0),
    Color::new(1.0, 0.62, 0.18, 1.0),
    Color::new(0.98, 0.85, 0.25, 1.0),
    Color::new(0.32, 0.78, 0.42, 1.0),
    Color::new(0.3, 0.6, 1.0, 1.0),
    Color::new(0.68, 0.45, 0.98, 1.0),
];

/// Meshes of a thing the size it usually is, one set a colour.
fn stuff_meshes(stuff: Stuff) -> Vec<Vec<Mesh>> {
    let one = |s: Shape| vec![s.meshes(None)];
    let all = |make: &dyn Fn(Color, usize) -> Shape| {
        HUES.iter().enumerate().map(|(k, c)| make(*c, k).meshes(None)).collect::<Vec<_>>()
    };
    let (wood, dark) = (Color::new(0.8, 0.56, 0.31, 1.0), Color::new(0.56, 0.37, 0.19, 1.0));
    match (stuff, stuff.solid(1.0)) {
        (Stuff::Crate, Solid::Box(h)) => {
            // Boards, framed on every edge.
            let mut s = cuboid(-h * 0.94, h * 0.94, wood);
            let t = 0.075;
            for (a, b) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let (p, q) = (a * (h.x - t), b * (h.x - t));
                for (mid, half) in [
                    (vec3(p, 0.0, q), vec3(t, h.y, t)),
                    (vec3(p, q, 0.0), vec3(t * 0.98, t * 0.98, h.z * 0.99)),
                    (vec3(0.0, p, q), vec3(h.x * 0.99, t * 0.98, t * 0.98)),
                ] {
                    s.append(&cuboid(mid - half, mid + half, dark), Mat4::IDENTITY);
                }
            }
            one(s)
        }
        (Stuff::Barrel, Solid::Cylinder(h, r)) => {
            let mut s = cylinder(Vec3::ZERO, -h, 0.0, r * 0.86, r, 16, Color::new(0.24, 0.6, 0.35, 1.0));
            s.append(&cylinder(Vec3::ZERO, 0.0, h, r, r * 0.86, 16, Color::new(0.24, 0.6, 0.35, 1.0)), Mat4::IDENTITY);
            for y in [-0.3f32, 0.3] {
                let hoop = torus(r * 0.95, 0.03, 16, 5, Color::new(0.4, 0.42, 0.46, 1.0)).shiny(0.8);
                s.append(&hoop, Mat4::from_translation(vec3(0.0, y, 0.0)));
            }
            one(s)
        }
        (Stuff::Ball, Solid::Ball(r)) => all(&|c, _| {
            // A light band round it, to see it roll.
            let mut s = sphere(Vec3::ZERO, Vec3::splat(r), 14, 20, c);
            for (p, k) in s.pos.iter().zip(s.colour.iter_mut()) {
                if p.y.abs() < r * 0.2 {
                    *k = [250, 246, 236, 255];
                }
            }
            s.shiny(0.6)
        }),
        (Stuff::Beach, Solid::Ball(r)) => all(&|c, _| {
            let mut s = Shape::default();
            // Six sectors, coloured and white in turn.
            let whole = sphere(Vec3::ZERO, Vec3::splat(r), 12, 24, c);
            for t in &whole.tris {
                let mid = t.iter().map(|&i| whole.pos[i as usize]).sum::<Vec3>() / 3.0;
                let sector = ((mid.z.atan2(mid.x) / std::f32::consts::TAU + 1.0) * 6.0) as usize % 6;
                let i = t.map(|i| {
                    let i = i as usize;
                    s.vertex(
                        whole.pos[i],
                        whole.normal[i],
                        Vec2::ZERO,
                        if sector.is_multiple_of(2) { c } else { WHITE },
                    )
                });
                s.tri(i[0], i[1], i[2]);
            }
            s.shiny(0.5)
        }),
        (Stuff::Steel, Solid::Ball(r)) => {
            one(sphere(Vec3::ZERO, Vec3::splat(r), 16, 22, Color::new(0.5, 0.53, 0.6, 1.0)).shiny(1.0))
        }
        (Stuff::Domino, Solid::Box(h)) => all(&|c, k| {
            let mut s = cuboid(-h, h, c);
            // A line across each face and its dots.
            for side in [-1.0f32, 1.0] {
                let x = side * (h.x + 0.004);
                let mark = |s: &mut Shape, y: f32, z: f32, a: f32, b: f32| {
                    let p =
                        [vec3(x, y - a, z - b), vec3(x, y - a, z + b), vec3(x, y + a, z + b), vec3(x, y + a, z - b)];
                    let i = p.map(|p| s.vertex(p, Vec3::X * side, Vec2::ZERO, WHITE));
                    s.tri(i[0], i[1], i[2]);
                    s.tri(i[0], i[2], i[3]);
                };
                mark(&mut s, 0.0, 0.0, 0.02, h.z * 0.8);
                for (half, n) in [(1.0f32, k % 3 + 1), (-1.0, (k * 2 + 1) % 3 + 1)] {
                    for d in 0..n {
                        let off = d as f32 - (n - 1) as f32 / 2.0;
                        mark(&mut s, half * h.y * 0.5 + off * 0.17, off * 0.17, 0.05, 0.05);
                    }
                }
            }
            s.shiny(0.35)
        }),
        (Stuff::Plank, Solid::Box(h)) => {
            let mut s = cuboid(-h, h, wood);
            for x in [-0.9f32, 0.9] {
                let (a, b) = (vec3(x * h.x - 0.03, -h.y - 0.004, -h.z), vec3(x * h.x + 0.03, h.y + 0.004, h.z));
                s.append(&cuboid(a, b, dark), Mat4::IDENTITY);
            }
            one(s)
        }
        (Stuff::Pin, Solid::Cylinder(h, r)) => {
            // Its outline turned round: foot, belly, neck, head.
            let line = [
                (-1.0, 0.6),
                (-0.75, 0.88),
                (-0.4, 1.0),
                (0.05, 0.74),
                (0.32, 0.42),
                (0.48, 0.38),
                (0.68, 0.55),
                (0.86, 0.5),
                (1.0, 0.0),
            ];
            let mut s = Shape::default();
            for (k, w) in line.windows(2).enumerate() {
                let c = if k == 4 { Color::new(0.9, 0.16, 0.18, 1.0) } else { WHITE };
                let ((y0, a), (y1, b)) = (w[0], w[1]);
                s.append(&cylinder(Vec3::ZERO, y0 * h, y1 * h, a * r, b * r, 14, c), Mat4::IDENTITY);
            }
            one(s.shiny(0.6))
        }
        (Stuff::Cat, Solid::Box(h)) => {
            let mut s = cuboid(-h, h, WHITE);
            for uv in &mut s.uv {
                uv.y = 1.0 - uv.y;
            }
            vec![s.shiny(0.2).meshes(Some(&crate::ui::cat::texture()))]
        }
        _ => one(cuboid(Vec3::splat(-0.5), Vec3::splat(0.5), wood)),
    }
}

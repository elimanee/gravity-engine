//! What stands about in the 3D worlds: grass, flowers, palms, islands out
//! at sea. Shapes only, gathered into as few meshes as they can be.

use super::gfx::{cylinder, sphere, Shape};
use macroquad::prelude::*;

/// Numbers from a seed, 0 to 1.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % 100_000) as f32 / 100_000.0
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
}

/// A tuft of grass: a few blades leaning out.
pub fn tuft(s: &mut Shape, at: Vec3, up: Vec3, tall: f32, dice: &mut Dice) {
    let turn = dice.between(0.0, std::f32::consts::TAU);
    let side = up.cross(vec3(turn.cos(), 0.0, turn.sin())).normalize_or(Vec3::X);
    let front = side.cross(up);
    for k in 0..4 {
        let a = k as f32 * 1.7 + dice.roll();
        let out = side * a.cos() + front * a.sin();
        let across = up.cross(out) * tall * 0.09;
        let foot = at + out * tall * 0.12 - up * 0.04;
        let tip = at + up * tall * dice.between(0.75, 1.1) + out * tall * dice.between(0.3, 0.55);
        let (dark, light) = (Color::new(0.2, 0.5, 0.13, 1.0), Color::new(0.5, 0.85, 0.3, 1.0));
        // Lit as the ground it grows from, so it belongs to it.
        let i = [
            s.vertex(foot - across, up, Vec2::ZERO, dark),
            s.vertex(foot + across, up, Vec2::ZERO, dark),
            s.vertex(tip, up, Vec2::ZERO, light),
        ];
        s.tri(i[0], i[1], i[2]);
    }
}

/// A small flower: a stalk and petals round a yellow heart.
pub fn flower(s: &mut Shape, at: Vec3, up: Vec3, dice: &mut Dice) {
    let petal = [
        Color::new(1.0, 0.45, 0.6, 1.0),
        Color::new(1.0, 0.98, 0.95, 1.0),
        Color::new(0.72, 0.5, 1.0, 1.0),
        Color::new(1.0, 0.6, 0.25, 1.0),
    ][(dice.roll() * 4.0) as usize % 4];
    let tall = dice.between(0.35, 0.55);
    let head = at + up * tall;
    let side = up.cross(Vec3::X).normalize_or(Vec3::Z);
    let front = side.cross(up);
    let green = Color::new(0.25, 0.58, 0.2, 1.0);
    let i = [
        s.vertex(at - side * 0.025, up, Vec2::ZERO, green),
        s.vertex(at + side * 0.025, up, Vec2::ZERO, green),
        s.vertex(head, up, Vec2::ZERO, green),
    ];
    s.tri(i[0], i[1], i[2]);
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU;
        let out = side * a.cos() + front * a.sin();
        let across = up.cross(out) * 0.085;
        let i = [
            s.vertex(head, up, Vec2::ZERO, Color::new(1.0, 0.85, 0.2, 1.0)),
            s.vertex(head + out * 0.19 - across + up * 0.05, up, Vec2::ZERO, petal),
            s.vertex(head + out * 0.19 + across + up * 0.05, up, Vec2::ZERO, petal),
        ];
        s.tri(i[0], i[1], i[2]);
    }
}

/// A sunflower as tall as he is, facing `facing`.
pub fn sunflower(s: &mut Shape, at: Vec3, facing: Vec3) {
    s.append(&cylinder(at, 0.0, 1.6, 0.05, 0.05, 6, Color::new(0.2, 0.55, 0.2, 1.0)), Mat4::IDENTITY);
    let side = facing.cross(Vec3::Y).normalize_or(Vec3::Z);
    let head = at + Vec3::Y * 1.7;
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let out = side * a.cos() + Vec3::Y * a.sin();
        let across = facing.cross(out) * 0.13;
        let c = if k % 2 == 0 { Color::new(1.0, 0.83, 0.12, 1.0) } else { Color::new(1.0, 0.7, 0.08, 1.0) };
        let i = [
            s.vertex(head + out * 0.12 - across, facing, Vec2::ZERO, c),
            s.vertex(head + out * 0.12 + across, facing, Vec2::ZERO, c),
            s.vertex(head + out * 0.52, facing, Vec2::ZERO, c),
        ];
        s.tri(i[0], i[1], i[2]);
    }
    let heart = sphere(Vec3::ZERO, vec3(0.22, 0.22, 0.09), 5, 10, Color::new(0.45, 0.24, 0.08, 1.0));
    s.append(&heart, Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, facing), head));
    for (up, way) in [(0.6, 1.0f32), (0.95, -1.0)] {
        let leaf = sphere(Vec3::ZERO, vec3(0.26, 0.03, 0.1), 3, 6, Color::new(0.3, 0.68, 0.22, 1.0));
        let q = Quat::from_rotation_arc(Vec3::X, (side * way + Vec3::Y * 0.5).normalize());
        s.append(&leaf, Mat4::from_rotation_translation(q, at + Vec3::Y * up + side * way * 0.22));
    }
}

/// A palm: its trunk (leaning a little, ringed), and its crown.
pub fn palm(at: Vec3, tall: f32, dice: &mut Dice) -> (Shape, Shape) {
    let a = dice.between(0.0, std::f32::consts::TAU);
    let lean = vec3(a.cos(), 0.0, a.sin()) * tall * dice.between(0.05, 0.16);
    let point = |k: f32| at + Vec3::Y * (tall * k - 0.5 * (1.0 - k)) + lean * k * k;
    let mut trunk = Shape::default();
    let (n, sides) = (7, 9u32);
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let r = 0.42 - 0.16 * t;
        for j in 0..=sides {
            let b = j as f32 / sides as f32 * std::f32::consts::TAU;
            let out = vec3(b.cos(), 0.0, b.sin());
            let c = if k % 2 == 0 { Color::new(0.62, 0.42, 0.24, 1.0) } else { Color::new(0.5, 0.32, 0.17, 1.0) };
            trunk.vertex(point(t) + out * r, out, vec2(b, t), c);
        }
    }
    for k in 0..n as u32 {
        for j in 0..sides {
            let (a, b) = (k * (sides + 1) + j, (k + 1) * (sides + 1) + j);
            trunk.tri(a, b, b + 1);
            trunk.tri(a, b + 1, a + 1);
        }
    }
    // Each leaf: a rib that arches over and down, a blade to either side.
    let mut crown = Shape::default();
    let top = point(1.0);
    for k in 0..9 {
        let a = k as f32 / 9.0 * std::f32::consts::TAU + dice.roll() * 0.3;
        let out = vec3(a.cos(), 0.0, a.sin());
        let across = out.cross(Vec3::Y);
        let len = dice.between(2.4, 3.2);
        let rib = |t: f32| top + out * len * t + Vec3::Y * (0.9 * t - 2.4 * t * t);
        let steps = 5;
        let mut rows = vec![];
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let wide = (t * std::f32::consts::PI).sin().max(0.12) * 0.55 * (1.0 - t * 0.35);
            let light = Color::new(0.24 + 0.16 * t, 0.62 + 0.14 * t, 0.2, 1.0);
            let dark = Color::new(0.14, 0.45, 0.14, 1.0);
            let up = (Vec3::Y + out * t).normalize();
            rows.push([
                crown.vertex(rib(t) - across * wide - Vec3::Y * wide * 0.45, up, Vec2::ZERO, dark),
                crown.vertex(rib(t), up, Vec2::ZERO, light),
                crown.vertex(rib(t) + across * wide - Vec3::Y * wide * 0.45, up, Vec2::ZERO, dark),
            ]);
        }
        for w in rows.windows(2) {
            for i in 0..2 {
                crown.tri(w[0][i], w[1][i], w[1][i + 1]);
                crown.tri(w[0][i], w[1][i + 1], w[0][i + 1]);
            }
        }
    }
    for k in 0..3 {
        let a = k as f32 * 2.1;
        let nut = sphere(top + vec3(a.cos() * 0.28, -0.22, a.sin() * 0.28), Vec3::splat(0.17), 5, 7, BROWN);
        crown.append(&nut, Mat4::IDENTITY);
    }
    (trunk, crown)
}

/// An island out at sea: sand round a green hill or two, palms on it.
/// `kind` makes them differ.
pub fn island(kind: u32) -> Shape {
    let mut dice = Dice(kind.wrapping_mul(7919).max(1));
    let mut s = sphere(Vec3::ZERO, vec3(34.0, 2.2, 26.0), 6, 16, Color::new(0.93, 0.83, 0.58, 1.0));
    let hills =
        [(vec3(0.0, 0.0, 0.0), 24.0, 15.0), (vec3(12.0, 0.0, 6.0), 15.0, 9.0), (vec3(-14.0, 0.0, -5.0), 13.0, 7.0)];
    for (k, (at, wide, tall)) in hills.into_iter().enumerate() {
        if k as u32 > kind % 3 {
            break;
        }
        let tall = tall * dice.between(0.7, 1.5);
        let green = Color::new(0.3, 0.62 - k as f32 * 0.05, 0.26, 1.0);
        s.append(&sphere(at, vec3(wide, tall, wide * 0.8), 7, 14, green), Mat4::IDENTITY);
    }
    for k in 0..4 {
        let a = k as f32 * 1.6 + dice.roll();
        let (trunk, crown) = palm(vec3(a.cos() * 27.0, 1.0, a.sin() * 20.0), dice.between(7.0, 11.0), &mut dice);
        s.append(&trunk, Mat4::IDENTITY);
        s.append(&crown, Mat4::from_translation(Vec3::ZERO));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenery_is_whole_and_where_it_is_put() {
        let mut dice = Dice(5);
        let at = vec3(10.0, 2.0, -4.0);
        let mut s = Shape::default();
        tuft(&mut s, at, Vec3::Y, 0.5, &mut dice);
        flower(&mut s, at, Vec3::Y, &mut dice);
        sunflower(&mut s, at, Vec3::X);
        assert!(s.pos.iter().all(|p| p.is_finite() && (*p - at).length() < 2.6));
        let (trunk, crown) = palm(at, 6.0, &mut dice);
        for s in [&s, &trunk, &crown, &island(2)] {
            assert_eq!(s.pos.len(), s.normal.len());
            assert!(s.tris.iter().flatten().all(|&i| (i as usize) < s.pos.len()));
            assert!(s.normal.iter().all(|n| (n.length() - 1.0).abs() < 0.01));
        }
        let top = trunk.pos.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!((top - 8.0).abs() < 0.1, "as tall as asked: {top}");
    }
}

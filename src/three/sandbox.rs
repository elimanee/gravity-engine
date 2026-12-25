//! The 3D sandbox: a tiled floor over a quiet sea at dusk, with things to
//! drop, stack, throw, tip over and blow up; nobody in it unless a
//! character is called in. Its scenes are set out here, and the things
//! that can be put in any of the 3D worlds.

use super::gfx::{cuboid, Sky};
use super::phys::{Matter, Solid};
use super::world::{Maker, Put, Skin, Stretch};
use super::zone::ramp;
use macroquad::prelude::*;

/// The things there are to put in a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Crate,
    Ball,
    Barrel,
    Domino,
    Plank,
    Beach,
    Steel,
    Pin,
    /// A block with the owner's cat on every side.
    Cat,
}

impl Stuff {
    pub const ALL: [Stuff; 9] = [
        Stuff::Crate,
        Stuff::Ball,
        Stuff::Barrel,
        Stuff::Domino,
        Stuff::Plank,
        Stuff::Beach,
        Stuff::Steel,
        Stuff::Pin,
        Stuff::Cat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Stuff::Crate => "Crate",
            Stuff::Ball => "Ball",
            Stuff::Barrel => "Barrel",
            Stuff::Domino => "Domino",
            Stuff::Plank => "Plank",
            Stuff::Beach => "Beach ball",
            Stuff::Steel => "Steel ball",
            Stuff::Pin => "Skittle",
            Stuff::Cat => "Cat block",
        }
    }

    /// Its shape, `size` times as big as usual.
    pub fn solid(self, size: f32) -> Solid {
        match self {
            Stuff::Crate => Solid::Box(Vec3::splat(0.5) * size),
            Stuff::Ball => Solid::Ball(0.5 * size),
            Stuff::Barrel => Solid::Cylinder(0.5 * size, 0.4 * size),
            Stuff::Domino => Solid::Box(vec3(0.13, 0.75, 0.38) * size),
            Stuff::Plank => Solid::Box(vec3(1.6, 0.08, 0.3) * size),
            Stuff::Beach => Solid::Ball(0.8 * size),
            Stuff::Steel => Solid::Ball(0.55 * size),
            Stuff::Pin => Solid::Cylinder(0.6 * size, 0.2 * size),
            Stuff::Cat => Solid::Box(Vec3::splat(0.6) * size),
        }
    }

    pub fn matter(self) -> Matter {
        let (density, friction, bounce) = match self {
            Stuff::Crate | Stuff::Barrel => (0.6, 0.7, 0.2),
            Stuff::Ball => (0.6, 0.7, 0.75),
            Stuff::Domino => (0.8, 0.5, 0.05),
            Stuff::Plank => (0.7, 0.8, 0.1),
            Stuff::Beach => (0.06, 0.6, 0.85),
            Stuff::Steel => (7.0, 0.4, 0.1),
            Stuff::Pin => (0.5, 0.5, 0.3),
            Stuff::Cat => (0.6, 0.7, 0.45),
        };
        Matter { density, friction, bounce }
    }

    /// Half its height as it stands.
    pub fn half(self, size: f32) -> f32 {
        match self.solid(size) {
            Solid::Box(h) => h.y,
            Solid::Ball(r) => r,
            Solid::Cylinder(h, _) => h,
        }
    }
}

/// What the sandbox starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Scene {
    #[default]
    Playground,
    Dominoes,
    Bowling,
    Tower,
    Empty,
}

impl Scene {
    pub const ALL: [Scene; 5] = [Scene::Playground, Scene::Dominoes, Scene::Bowling, Scene::Tower, Scene::Empty];

    pub fn name(self) -> &'static str {
        match self {
            Scene::Playground => "Playground",
            Scene::Dominoes => "Dominoes",
            Scene::Bowling => "Bowling",
            Scene::Tower => "Tower",
            Scene::Empty => "Empty floor",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Scene::Playground => "Crates, dominoes, a ramp, a seesaw: grab, stack, throw",
            Scene::Dominoes => "A long spiral of them: tip the first one over",
            Scene::Bowling => "Steel balls, ten skittles, and a wall of barrels",
            Scene::Tower => "Ten storeys, asking for it",
            Scene::Empty => "Nothing yet: put what you like on it",
        }
    }

    pub fn next(self) -> Scene {
        let i = Scene::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Scene::ALL[(i + 1) % Scene::ALL.len()]
    }
}

/// Half the floor (m).
const WIDE: f32 = 44.0;
const DEEP: f32 = 34.0;

const DUSK: Sky = Sky {
    sun: Vec3::new(-0.62, 0.5, 0.6),
    ambient: Color::new(0.5, 0.48, 0.7, 1.0),
    bounce: Color::new(0.34, 0.28, 0.42, 1.0),
    sunlight: 0.72,
    fog: Color::new(0.74, 0.6, 0.78, 1.0),
    haze: 0.0032,
    top: Color::new(0.17, 0.16, 0.42, 1.0),
    horizon: Color::new(0.95, 0.72, 0.74, 1.0),
    sea: Color::new(0.24, 0.24, 0.5, 1.0),
};

pub struct Sandbox {
    scene: Scene,
    made: bool,
}

impl Sandbox {
    pub fn new(scene: Scene) -> Sandbox {
        Sandbox { scene, made: false }
    }
}

/// Something standing on the floor at (x, z), turned by `turn`.
fn stand(stuff: Stuff, x: f32, z: f32, turn: f32) -> Put {
    Put { stuff, at: vec3(x, stuff.half(1.0) + 0.005, z), turn, size: 1.0 }
}

/// Dominoes along a line of points, `every` metres.
fn dominoes(things: &mut Vec<Put>, points: &[Vec3], every: f32) {
    let mut left = 0.0;
    for w in points.windows(2) {
        let (d, len) = ((w[1] - w[0]).normalize_or_zero(), (w[1] - w[0]).length());
        while left < len {
            let p = w[0] + d * left;
            // Its thin way along the line.
            things.push(stand(Stuff::Domino, p.x, p.z, -d.z.atan2(d.x)));
            left += every;
        }
        left -= len;
    }
}

/// A wall of `n` at the bottom, one fewer in each row up.
fn wall(things: &mut Vec<Put>, stuff: Stuff, x: f32, z: f32, n: usize, wide: f32) {
    let tall = stuff.half(1.0) * 2.0;
    for row in 0..n {
        for k in 0..n - row {
            let x = x + (k as f32 - (n - row - 1) as f32 / 2.0) * wide;
            things.push(Put { at: vec3(x, tall * (row as f32 + 0.5) + 0.005, z), ..stand(stuff, x, z, 0.0) });
        }
    }
}

impl Maker for Sandbox {
    fn endless(&self) -> bool {
        false
    }

    fn sandbox(&self) -> bool {
        true
    }

    fn sky(&self) -> Sky {
        DUSK
    }

    fn start(&self) -> (Vec3, Vec3) {
        (vec3(0.0, 0.0, 14.0), -Vec3::Z)
    }

    fn view(&self) -> (Vec3, Vec3) {
        match self.scene {
            Scene::Dominoes => (vec3(0.0, 15.0, 25.0), vec3(0.0, 0.0, 1.0)),
            Scene::Bowling => (vec3(-4.0, 3.4, 23.0), vec3(-4.0, 0.6, 0.0)),
            Scene::Tower => (vec3(6.0, 5.0, 22.0), vec3(0.0, 5.0, 0.0)),
            Scene::Playground | Scene::Empty => (vec3(0.0, 7.0, 21.0), vec3(0.0, 0.6, 0.0)),
        }
    }

    fn next(&mut self) -> Option<Stretch> {
        if self.made {
            return None;
        }
        self.made = true;
        let mut st = Stretch::default();
        let tiles = |min: Vec3, max: Vec3| {
            let mut s = cuboid(min, max, WHITE);
            // Tiles two metres a side, whichever way a face looks.
            for (uv, (p, n)) in s.uv.iter_mut().zip(s.pos.iter().zip(&s.normal)) {
                let flat = if n.y.abs() > 0.5 {
                    vec2(p.x, p.z)
                } else if n.x.abs() > 0.5 {
                    vec2(p.z, p.y)
                } else {
                    vec2(p.x, p.y)
                };
                *uv = flat / 4.0;
            }
            s
        };
        st.ground.push((tiles(vec3(-WIDE, -2.5, -DEEP), vec3(WIDE, 0.0, DEEP)), Skin::Tile));
        // A low wall all round it.
        let edge = Color::new(0.5, 0.42, 0.9, 1.0);
        for (min, max) in [
            (vec3(-WIDE, 0.0, -DEEP), vec3(WIDE, 0.7, -DEEP + 0.6)),
            (vec3(-WIDE, 0.0, DEEP - 0.6), vec3(WIDE, 0.7, DEEP)),
            (vec3(-WIDE, 0.0, -DEEP + 0.6), vec3(-WIDE + 0.6, 0.7, DEEP - 0.6)),
            (vec3(WIDE - 0.6, 0.0, -DEEP + 0.6), vec3(WIDE, 0.7, DEEP - 0.6)),
        ] {
            st.ground.push((cuboid(min, max, edge).shiny(0.2), Skin::Plain));
        }
        let t = &mut st.things;
        match self.scene {
            Scene::Empty => {}
            Scene::Playground => {
                wall(t, Stuff::Crate, -9.0, -3.0, 5, 1.04);
                let curve: Vec<Vec3> = (0..=40)
                    .map(|k| {
                        let a = k as f32 / 40.0;
                        vec3(-7.0 + a * 17.0, 0.0, 5.5 + (a * 7.0).sin() * 2.2)
                    })
                    .collect();
                dominoes(t, &curve, 0.72);
                // The ramp, a big ball at the top of it.
                let foot = vec3(9.0, 0.0, -5.0);
                st.ground.push((ramp(foot, vec3(0.6, 0.0, -0.8), 9.0, 3.6, 4.0), Skin::Tile));
                let top = foot + vec3(0.6, 0.0, -0.8) * 8.3 + Vec3::Y * 3.35;
                st.ground.push((
                    cuboid(top + vec3(-2.4, -3.4, -2.6), top + vec3(2.6, 0.15, 0.1), edge).shiny(0.2),
                    Skin::Plain,
                ));
                t.push(Put { stuff: Stuff::Ball, at: top + vec3(0.4, 1.4, -1.0), turn: 0.0, size: 2.2 });
                // The seesaw: a ridge, a long plank over it, a crate at one end.
                let ridge = vec3(1.0, 0.0, -3.0);
                let mut wedge = super::gfx::Shape::default();
                let (a, b, z) = (ridge - Vec3::X * 0.5, ridge + Vec3::X * 0.5, Vec3::Z * 0.6);
                let peak = ridge + Vec3::Y * 0.6;
                let uv = [Vec2::ZERO; 4];
                wedge.quad([a - z, a + z, peak + z, peak - z], uv, edge);
                wedge.quad([b + z, b - z, peak - z, peak + z], uv, edge);
                wedge.quad([a + z, b + z, peak + z, peak + z], uv, edge);
                wedge.quad([b - z, a - z, peak - z, peak - z], uv, edge);
                st.ground.push((wedge, Skin::Plain));
                t.push(Put { stuff: Stuff::Plank, at: ridge + Vec3::Y * 0.8, turn: 0.0, size: 1.7 });
                t.push(Put { stuff: Stuff::Crate, at: ridge + vec3(-2.1, 1.5, 0.0), turn: 0.0, size: 0.8 });
                wall(t, Stuff::Barrel, -1.0, -10.0, 3, 0.86);
                t.push(stand(Stuff::Cat, -2.0, 0.5, 0.4));
                for (x, z) in [(4.5, 1.0), (-14.0, 3.0), (13.0, 2.0)] {
                    t.push(stand(Stuff::Beach, x, z, 0.3));
                }
                t.push(stand(Stuff::Steel, -5.0, 10.0, 0.0));
            }
            Scene::Dominoes => {
                let spiral: Vec<Vec3> = (0..=400)
                    .map(|k| {
                        let a = k as f32 / 400.0;
                        let turn = std::f32::consts::FRAC_PI_2 + a * 5.2 * std::f32::consts::PI;
                        let r = 15.5 - a * 9.7;
                        vec3(turn.cos() * r, 0.0, turn.sin() * r)
                    })
                    .collect();
                dominoes(t, &spiral, 0.78);
                t.push(stand(Stuff::Cat, 0.0, 0.0, 0.5));
                t.push(stand(Stuff::Steel, 1.8, 17.5, 0.0));
            }
            Scene::Bowling => {
                let wood = Color::new(0.86, 0.63, 0.4, 1.0);
                st.ground.push((cuboid(vec3(-6.2, 0.0, -13.0), vec3(-1.8, 0.06, 18.0), wood).shiny(0.35), Skin::Plain));
                for x in [-6.6, -1.8] {
                    st.ground
                        .push((cuboid(vec3(x, 0.0, -13.0), vec3(x + 0.4, 0.45, 18.0), edge).shiny(0.2), Skin::Plain));
                }
                for row in 0..4 {
                    for k in 0..=row {
                        let x = -4.0 + (k as f32 - row as f32 / 2.0) * 1.0;
                        let mut p = stand(Stuff::Pin, x, -7.0 - row as f32 * 0.9, 0.0);
                        p.at.y += 0.06;
                        t.push(p);
                    }
                }
                for k in 0..3 {
                    let mut p = stand(Stuff::Steel, -5.2 + k as f32 * 1.2, 16.5, 0.0);
                    p.at.y += 0.06;
                    t.push(p);
                }
                wall(t, Stuff::Barrel, 6.0, -5.0, 6, 0.86);
                for k in 0..4 {
                    t.push(stand(Stuff::Beach, 3.0 + k as f32 * 2.0, 9.0, 0.0));
                }
            }
            Scene::Tower => {
                // Each storey: a crate at each corner, a floor of planks
                // laid the other way than the last.
                let (crate_, plank) = (Stuff::Crate.half(1.0), Stuff::Plank.half(1.0));
                for storey in 0..10 {
                    let y = storey as f32 * (crate_ + plank) * 2.0;
                    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let at = vec3(x, y + crate_, z);
                        t.push(Put { stuff: Stuff::Crate, at, turn: 0.0, size: 1.0 });
                    }
                    // (Over the crates: none across the middle.)
                    for off in [-1.34f32, -0.72, 0.72, 1.34] {
                        let along = storey % 2 == 0;
                        let at = vec3(
                            if along { 0.0 } else { off },
                            y + crate_ * 2.0 + plank,
                            if along { off } else { 0.0 },
                        );
                        let turn = if along { 0.0 } else { std::f32::consts::FRAC_PI_2 };
                        t.push(Put { stuff: Stuff::Plank, at, turn, size: 1.0 });
                    }
                }
                t.push(Put { at: vec3(0.0, 11.6 + 0.62, 0.0), ..stand(Stuff::Cat, 0.0, 0.0, 0.3) });
                for x in [-6.0, 6.0] {
                    t.push(stand(Stuff::Steel, x, 9.0, 0.0));
                }
            }
        }
        Some(st)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sonic::Character;
    use crate::three::world::{Input, Noise, World3};

    fn open(scene: Scene) -> World3 {
        World3::new(Box::new(Sandbox::new(scene)), Character::Sonic, 0.0)
    }

    fn wait(w: &mut World3, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            w.step(Input::default());
        }
    }

    fn places(w: &World3) -> Vec<(Stuff, Vec3, f32)> {
        let up = |t: &crate::three::world::Thing| {
            let (at, q) = w.phys.pose(t.body).unwrap();
            // How far from upright.
            (t.stuff, at, (Quat::from_xyzw(q.i, q.j, q.k, q.w) * Vec3::Y).y)
        };
        w.things.iter().map(up).collect()
    }

    #[test]
    fn every_scene_stands_until_it_is_touched() {
        for scene in Scene::ALL {
            let mut w = open(scene);
            assert!(!w.him, "nobody is there");
            let before = places(&w);
            wait(&mut w, 5.0);
            let after = places(&w);
            assert_eq!(before.len(), after.len(), "{scene:?}: nothing fell off");
            for ((stuff, a, _), (_, b, up)) in before.iter().zip(&after) {
                if matches!(stuff, Stuff::Domino | Stuff::Pin) {
                    assert!(*up > 0.97 && (*a - *b).length() < 0.2, "{scene:?}: a {stuff:?} fell by itself at {b:?}");
                }
                if scene == Scene::Tower || *stuff == Stuff::Crate && a.y > 2.0 {
                    assert!((*a - *b).length() < 0.4, "{scene:?}: {stuff:?} went from {a:?} to {b:?}");
                }
            }
        }
    }

    #[test]
    fn tipping_the_first_domino_brings_them_all_down() {
        let mut w = open(Scene::Dominoes);
        wait(&mut w, 0.5);
        let first = w.things[0].body;
        let (at, _) = w.phys.pose(first).unwrap();
        let (next, _) = w.phys.pose(w.things[1].body).unwrap();
        w.phys.push(first, (next - at).normalize() * 1.2, at + Vec3::Y * 0.6);
        // Seven or so a second.
        wait(&mut w, 40.0);
        let all = places(&w);
        let dominoes: Vec<_> = all.iter().filter(|p| p.0 == Stuff::Domino).collect();
        let standing = dominoes.iter().filter(|p| p.2 > 0.9).count();
        let which = dominoes.iter().position(|p| p.2 > 0.9);
        assert!(
            dominoes.len() > 150 && standing == 0,
            "{standing} of {} still stand, from number {which:?}",
            dominoes.len()
        );
    }

    #[test]
    fn a_blast_at_its_foot_brings_the_tower_down() {
        let mut w = open(Scene::Tower);
        // Long enough for it to fall asleep.
        wait(&mut w, 8.0);
        let eye = vec3(6.0, 5.0, 22.0);
        let foot = vec3(0.5, 0.0, 4.0);
        w.view = Mat4::perspective_rh_gl(1.0, 1.0, 0.1, 200.0) * Mat4::look_at_rh(eye, foot, Vec3::Y);
        w.step(Input { pointer: Some(Vec2::ZERO), blast: true, ..Input::default() });
        wait(&mut w, 5.0);
        let high = places(&w).iter().filter(|p| p.1.y > 6.0).count();
        assert!(high < 5, "{high} things are still up there");
    }

    #[test]
    fn a_steel_ball_sent_down_the_lane_knocks_the_skittles_over() {
        // Sent off with F, or let go of with a flick up.
        for flick in [false, true] {
            let mut w = open(Scene::Bowling);
            wait(&mut w, 0.5);
            // From behind the balls, over the middle one.
            let middle = vec3(-4.0, 0.6, 16.5);
            let eye = vec3(-4.0, 3.4, 23.0);
            w.free = crate::three::hands::Free::new(eye, middle);
            w.view = Mat4::perspective_rh_gl(1.0, 1.0, 0.1, 200.0) * Mat4::look_at_rh(eye, middle, Vec3::Y);
            let hold = |y: f32| Input { pointer: Some(vec2(0.0, y)), grab: true, ..Input::default() };
            w.step(Input { grab_pressed: true, ..hold(0.0) });
            assert!(w.held.is_some());
            if flick {
                for k in 0..8 {
                    w.step(hold(k as f32 * 0.05));
                }
                w.step(Input { grab: false, ..hold(0.4) });
            } else {
                for _ in 0..20 {
                    w.step(hold(0.28));
                }
                w.step(Input { fire: true, ..hold(0.28) });
            }
            assert!(w.held.is_none());
            wait(&mut w, 5.0);
            let down = places(&w).iter().filter(|p| p.0 == Stuff::Pin && p.2 < 0.7).count();
            assert!(down >= 4, "flick {flick}: only {down} skittles fell");
        }
    }

    #[test]
    fn things_are_put_down_grabbed_thrown_and_taken_away() {
        let mut w = open(Scene::Empty);
        // Looking straight down at the floor from ten metres up.
        let eye = vec3(0.0, 10.0, 0.0);
        w.view = Mat4::perspective_rh_gl(1.0, 1.0, 0.1, 200.0) * Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::X);
        let here = Some(Vec2::ZERO);
        w.step(Input { pointer: here, grab: true, grab_pressed: true, choose: Some(8), ..Input::default() });
        assert_eq!((w.things.len(), w.chosen), (1, Stuff::Cat));
        assert!(w.noises.contains(&Noise::Meow));
        for _ in 0..60 {
            w.step(Input { pointer: here, ..Input::default() });
        }
        let at = |w: &World3| w.phys.pose(w.things[0].body).unwrap().0;
        assert!((at(&w) - vec3(0.0, 0.6, 0.0)).length() < 0.1, "resting on the floor: {:?}", at(&w));
        // Held, it follows the pointer; let go of on the move, it flies on.
        let hold = |x: f32, press: bool| Input {
            pointer: Some(vec2(x, 0.0)),
            grab: true,
            grab_pressed: press,
            ..Input::default()
        };
        w.step(hold(0.0, true));
        assert!(w.held.is_some());
        for k in 0..40 {
            w.step(hold(k as f32 * 0.02, false));
        }
        let held = at(&w);
        assert!(held.length() > 2.0 && w.held.is_some(), "carried to {held:?}");
        w.step(Input { pointer: here, ..Input::default() });
        assert!(w.held.is_none());
        wait(&mut w, 0.3);
        assert!(at(&w).length() > held.length() + 0.8, "thrown on to {:?}", at(&w));
        // Time stands still: nothing falls; then it goes on.
        w.step(Input { freeze: true, ..Input::default() });
        let b = w.put(Stuff::Ball, vec3(5.0, 6.0, 5.0), 0.0, 1.0, Vec3::ZERO);
        wait(&mut w, 1.0);
        assert!((w.phys.pose(b).unwrap().0.y - 6.0).abs() < 1e-3);
        w.step(Input { freeze: true, ..Input::default() });
        wait(&mut w, 0.4);
        assert!(w.phys.pose(b).unwrap().0.y < 5.5);
        // Without gravity, what is let go of stays about.
        w.step(Input { gravity: true, ..Input::default() });
        w.step(Input { gravity: true, ..Input::default() });
        let c = w.put(Stuff::Ball, vec3(-5.0, 6.0, 5.0), 0.0, 1.0, Vec3::ZERO);
        wait(&mut w, 1.0);
        assert!((w.phys.pose(c).unwrap().0.y - 6.0).abs() < 0.05);
        // Fired, and taken away again.
        let n = w.things.len();
        w.step(Input { pointer: here, fire: true, ..Input::default() });
        assert_eq!(w.things.len(), n + 1);
        w.step(Input { pointer: here, remove: true, ..Input::default() });
        assert_eq!(w.things.len(), n, "the ball in the pointer's way is gone");
    }

    #[test]
    fn what_falls_in_the_sea_goes_and_the_scenes_follow_each_other() {
        let mut w = open(Scene::Empty);
        w.put(Stuff::Crate, vec3(WIDE + 6.0, 3.0, 0.0), 0.0, 1.0, Vec3::ZERO);
        wait(&mut w, 4.0);
        assert!(w.things.is_empty());
        w.chosen = Stuff::Plank;
        w.set_out(Box::new(Sandbox::new(Scene::Empty.next())), Scene::Playground.name(), false);
        assert_eq!((w.title, w.chosen, w.him), ("Playground", Stuff::Plank, false));
        assert!(w.things.len() > 40);
        let mut all = vec![Scene::Empty];
        while all.len() < 6 {
            all.push(all[all.len() - 1].next());
        }
        assert!(all[0] == all[5] && Scene::ALL.iter().all(|s| all.contains(s)), "round all of them");
    }
}

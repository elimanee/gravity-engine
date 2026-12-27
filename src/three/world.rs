//! A 3D world being played: the ground a generator made (an endless course
//! or an open zone), the character on it, rings, springs, dash panels,
//! badniks and things that fall and roll (rapier3d); a camera that chases
//! him; and the picture.

use super::figure::{Figure, Pose, Props};
use super::fx::{self, Fx, Look, Quads};
use super::gfx::{checker, draw_at, draw_sky, Gfx, Shape, Sky};
use super::hands::{Free, Held, Pointed};
use super::models::Pack;
use super::phys::Phys;
use super::player::{Controls, Event as Move, Runner, K, TOP};
use super::sandbox::Stuff;
use crate::sonic::Character;
use macroquad::prelude::*;
use rapier3d::prelude::{ColliderHandle, RigidBodyHandle};

/// How a stretch of ground looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Grass,
    Soil,
    /// The sandbox's floor.
    Tile,
    Plain,
    /// Small things that grow on it: only drawn close by, casting no shadow.
    Tuft,
}

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub at: Vec3,
    pub up: Vec3,
    /// Launch speed (guide px a frame).
    pub power: f32,
    pub red: bool,
    pub squash: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub at: Vec3,
    pub dir: Vec3,
    pub up: Vec3,
    /// How far it reaches to either side (a row of them across a road).
    pub half: f32,
}

impl Panel {
    /// Whether someone at `p` is on it.
    pub fn under(&self, p: Vec3) -> bool {
        let d = p - self.at;
        let right = self.dir.cross(self.up);
        d.dot(self.dir).abs() < 1.3 && d.dot(right).abs() < self.half && d.dot(self.up).abs() < 1.6
    }

    /// Where each of its plates lies, side by side.
    fn plates(&self) -> impl Iterator<Item = Vec3> + '_ {
        let n = (self.half / 0.9).round().max(1.0) as i32;
        let right = self.dir.cross(self.up).normalize_or_zero();
        let step = self.half * 2.0 / n as f32;
        (0..n).map(move |k| self.at + right * ((k as f32 + 0.5) * step - self.half))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadnikKind {
    /// Crawls back and forth on the ground.
    Crawler,
    /// Hovers, and comes at him when he is near.
    Flyer,
}

#[derive(Clone, Copy, Debug)]
pub struct Badnik {
    pub kind: BadnikKind,
    pub at: Vec3,
    pub home: Vec3,
    pub dir: Vec3,
    pub t: f32,
}

/// A loop: he is guided sideways as he goes round so he comes out beside
/// where he went in.
#[derive(Clone, Copy, Debug)]
pub struct Loop {
    /// The bottom, where he goes in.
    pub start: Vec3,
    pub forward: Vec3,
    pub side: Vec3,
    pub radius: f32,
    pub width: f32,
    /// How far sideways the way out is.
    pub shift: f32,
}

impl Loop {
    fn centre(&self) -> Vec3 {
        self.start + Vec3::Y * self.radius
    }

    /// How far round (0 at the bottom, going up the far side) a point is.
    fn angle(&self, p: Vec3) -> f32 {
        let d = p - self.centre();
        d.dot(self.forward).atan2(-d.y)
    }

    fn lateral(&self, p: Vec3) -> f32 {
        (p - self.start).dot(self.side)
    }

    /// Whether someone at `p` going `vel` is starting round it.
    pub fn entering(&self, p: Vec3, vel: Vec3) -> Option<f32> {
        let a = self.angle(p);
        let ok = self.lateral(p).abs() < self.width / 2.0 + 0.5
            && (p - self.start).dot(self.forward).abs() < self.radius
            && (0.02..1.2).contains(&a)
            && vel.dot(self.forward) > 0.0
            && (p - self.centre()).length() < self.radius + 1.5;
        ok.then_some(a)
    }

    /// Guided on round: how far round he is now (unwound, from how far he
    /// was) and where he goes sideways; none when he is out of it.
    pub fn guide(&self, progress: f32, p: Vec3) -> Option<(f32, Vec3)> {
        use std::f32::consts::{PI, TAU};
        let a = self.angle(p);
        let mut d = a - progress.rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        if d < -PI {
            d += TAU;
        }
        let now = progress + d;
        if !(-0.2..TAU - 0.05).contains(&now) {
            return None;
        }
        let want = self.shift * (now / TAU).clamp(0.0, 1.0);
        Some((now, p + self.side * (want - self.lateral(p))))
    }
}

/// Something to put in a world: what, where its middle is, how it is
/// turned (about y, radians) and how much bigger than usual.
#[derive(Clone, Copy, Debug)]
pub struct Put {
    pub stuff: Stuff,
    pub at: Vec3,
    pub turn: f32,
    pub size: f32,
}

/// What a generator makes for a stretch of world.
#[derive(Default)]
pub struct Stretch {
    /// Solid ground and what it looks like.
    pub ground: Vec<(Shape, Skin)>,
    /// Only drawn.
    pub decor: Vec<(Shape, Skin)>,
    pub rings: Vec<Vec3>,
    pub springs: Vec<Spring>,
    pub panels: Vec<Panel>,
    pub badniks: Vec<Badnik>,
    pub loops: Vec<Loop>,
    pub things: Vec<Put>,
    /// Points along the way (the run) with how far along they are.
    pub path: Vec<(Vec3, f32)>,
}

/// One stretch in the world: its meshes and colliders, and an id the
/// rings and the rest made with it carry (to clear them with it).
struct Piece {
    id: u32,
    meshes: Vec<(Vec<Mesh>, Skin)>,
    /// A ball round each of its meshes (centre, radius), to skip those out
    /// of view.
    bounds: Vec<Vec<(Vec3, f32)>>,
    /// Its textures put on (at the first drawing).
    dressed: bool,
    colliders: Vec<ColliderHandle>,
    path: Vec<(Vec3, f32)>,
}

pub(super) struct Thing {
    pub body: RigidBodyHandle,
    pub stuff: Stuff,
    pub size: f32,
    /// Which of its colours it has.
    pub hue: u32,
    /// How it went a step ago (a sudden change is a knock).
    pub last: Vec3,
}

/// Rings knocked out of him: they bounce about, then fade.
struct Spilled {
    at: Vec3,
    vel: Vec3,
    life: u32,
}

/// What happened, for the sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Noise {
    Jump,
    Rev,
    Dash,
    Skid,
    Spring,
    Ring,
    Hurt,
    Scatter,
    Pop,
    Boom,
    Thud,
    Shot,
    /// A milestone of the run passed.
    Mark,
    /// The cat block.
    Meow,
    /// Things hitting each other: how loud, how big, how hard they ring.
    Knock {
        volume: f32,
        size: f32,
        hard: f32,
    },
}

/// The camera that chases him.
pub(super) struct Chase {
    yaw: f32,
    /// How far up it looks down from (radians), and from how far; and as
    /// the player set them.
    pitch: f32,
    dist: f32,
    set: (f32, f32),
    at: Vec3,
    pub eye: Vec3,
    /// Frames since the player turned it.
    manual: u32,
    /// Round a loop it stands off to the side, to see him all the way
    /// round: how far it has swung out (0‥1) and where to.
    aside: f32,
    aside_eye: Vec3,
    /// The view widens with speed (degrees).
    fov: f32,
    /// Where it looks (where it follows from, but for a fall: him).
    pub look: Vec3,
}

impl Chase {
    fn new(at: Vec3, facing: Vec3) -> Chase {
        Chase {
            yaw: facing.z.atan2(facing.x),
            pitch: 0.32,
            dist: 7.0,
            set: (0.32, 7.0),
            at,
            eye: at - facing * 7.0 + Vec3::Y * 2.5,
            manual: 0,
            aside: 0.0,
            aside_eye: at,
            fov: 58.0,
            look: at,
        }
    }

    fn forward(&self) -> Vec3 {
        vec3(self.yaw.cos(), 0.0, self.yaw.sin())
    }

    /// Behind someone at `at`, coming from `eye`.
    pub fn reset(&mut self, at: Vec3, yaw: f32, eye: Vec3) {
        *self = Chase { eye, set: self.set, manual: 60, ..Chase::new(at, vec3(yaw.cos(), 0.0, yaw.sin())) };
    }
}

/// The player's hands on the controls this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Stick: x to the right, y forward (−1‥1).
    pub stick: Vec2,
    pub jump: bool,
    pub jump_pressed: bool,
    pub action: bool,
    pub action_pressed: bool,
    /// Turn the camera (−1‥1, to the right).
    pub turn: f32,
    /// Look about: right and up (radians this frame).
    pub look: Vec2,
    /// Closer (the wheel's notches).
    pub zoom: f32,
    pub spawn: bool,
    pub blast: bool,
    pub again: bool,
    pub pause: bool,
    /// The free camera: up (or down), and faster.
    pub rise: f32,
    pub fast: bool,
    /// The pointer (−1‥1 both ways, y up), holding, and taking hold.
    pub pointer: Option<Vec2>,
    pub grab: bool,
    pub grab_pressed: bool,
    /// Choose what to put down (its place in the row), and bigger or smaller.
    pub choose: Option<usize>,
    pub grow: f32,
    pub remove: bool,
    pub fire: bool,
    /// The character comes or goes; time stops or goes on; other gravity.
    pub join: bool,
    pub freeze: bool,
    pub gravity: bool,
}

impl Input {
    /// What was only pressed or moved this frame, let go of: what a second
    /// step in the same frame gets.
    fn held_on(self) -> Input {
        Input {
            jump_pressed: false,
            action_pressed: false,
            look: Vec2::ZERO,
            zoom: 0.0,
            spawn: false,
            blast: false,
            again: false,
            pause: false,
            grab_pressed: false,
            choose: None,
            grow: 0.0,
            remove: false,
            fire: false,
            join: false,
            freeze: false,
            gravity: false,
            ..self
        }
    }

    /// Presses and moves from a frame too short for a step, kept for the
    /// next one.
    fn and_before(self, b: Input) -> Input {
        Input {
            jump_pressed: self.jump_pressed || b.jump_pressed,
            action_pressed: self.action_pressed || b.action_pressed,
            look: self.look + b.look,
            zoom: self.zoom + b.zoom,
            spawn: self.spawn || b.spawn,
            blast: self.blast || b.blast,
            grab_pressed: self.grab_pressed || b.grab_pressed,
            choose: self.choose.or(b.choose),
            grow: self.grow + b.grow,
            remove: self.remove || b.remove,
            fire: self.fire || b.fire,
            join: self.join != b.join,
            freeze: self.freeze != b.freeze,
            gravity: self.gravity || b.gravity,
            ..self
        }
    }
}

pub trait Maker {
    /// The next stretch (the run), or everything at once (the zone).
    fn next(&mut self) -> Option<Stretch>;
    /// Where he starts, facing which way.
    fn start(&self) -> (Vec3, Vec3);
    /// Endless: more is made as he goes.
    fn endless(&self) -> bool;
    /// The sandbox: things to play with, and nobody there at first.
    fn sandbox(&self) -> bool {
        false
    }
    fn sky(&self) -> Sky {
        Sky::DAY
    }
    /// Where the free camera starts, and what it looks at.
    fn view(&self) -> (Vec3, Vec3) {
        let (at, facing) = self.start();
        (at - facing * 9.0 + Vec3::Y * 5.0, at + facing * 6.0)
    }
}

pub struct World3 {
    pub phys: Phys,
    pub runner: Runner,
    maker: Box<dyn Maker>,
    pieces: Vec<Piece>,
    next_id: u32,
    rings: Vec<(Vec3, u32)>,
    springs: Vec<(Spring, u32)>,
    panels: Vec<(Panel, u32)>,
    badniks: Vec<(Badnik, u32)>,
    loops: Vec<(Loop, u32)>,
    pub(super) things: Vec<Thing>,
    spilled: Vec<Spilled>,
    pub(super) fx: Fx,
    /// What he threw: where, its velocity (m/s), its age (frames).
    thrown: Vec<(Vec3, Vec3, u32)>,
    /// Where he went into the sea, and how long ago (frames).
    pub(super) splash: Option<(Vec3, u32)>,
    pub(super) guide: Option<(usize, f32)>,
    pub(super) cam: Chase,
    pub sky: Sky,
    pub ring_count: u32,
    pub score: u32,
    /// The run: how far along (m), the best before this run.
    pub distance: f32,
    pub best: f32,
    pub over: bool,
    pub(super) invincible: u32,
    pub(super) frames: u64,
    pose: Pose,
    draw_up: Vec3,
    pub start: (Vec3, Vec3),
    pub noises: Vec<Noise>,
    acc: f32,
    /// What was pressed since the last step.
    waiting: Input,
    /// The sea far below the run (its height follows the road's).
    sea: f32,
    pub paused: bool,
    /// The run's last milestone passed (m) and for how many frames it has
    /// been shown.
    pub(super) milestone: (u32, u32),
    /// Whether the character is there; without him, the free camera.
    pub him: bool,
    pub sandbox: bool,
    pub(super) free: Free,
    /// How the world was last seen (projection × view).
    pub(super) view: Mat4,
    /// What the pointer holds and is on; what it puts down, how big.
    pub(super) held: Option<Held>,
    pub(super) pointed: Option<Pointed>,
    /// How fast the pointer goes (screens a second), and where it was.
    pub(super) swipe: Vec2,
    pub(super) swiped: Vec2,
    pub chosen: Stuff,
    pub(super) size: f32,
    pub(super) hues: u32,
    /// Time standing still (the camera and the hands do not).
    pub frozen: bool,
    /// Its name, to show (the sandbox's scene).
    pub title: &'static str,
    /// Which gravity (its place in [`super::hands::GRAVITY`]).
    pub(super) gravity: usize,
    /// How fast he fell (guide px a frame), for the dust when he lands.
    fell: f32,
}

/// Looks: the figures and props, and the ground's textures.
pub struct Looks {
    pub gfx: Gfx,
    pub figure: Figure,
    pub props: Props,
    /// The player's own models, where there are some.
    pub pack: Pack,
    grass: Texture2D,
    soil: Texture2D,
    tile: Texture2D,
    /// The soft disc and the star the effects are drawn with.
    soft: Texture2D,
}

impl Looks {
    pub fn new(character: Character) -> Option<Looks> {
        Some(Looks {
            gfx: Gfx::new()?,
            figure: Figure::new(character),
            props: Props::new(),
            pack: super::models::load(character),
            grass: checker(Color::new(0.4, 0.74, 0.24, 1.0), Color::new(0.33, 0.65, 0.2, 1.0), 256, true, 0.06),
            soil: checker(Color::new(0.8, 0.5, 0.25, 1.0), Color::new(0.6, 0.35, 0.16, 1.0), 256, false, 0.16),
            tile: checker(Color::new(0.8, 0.78, 0.9, 1.0), Color::new(0.68, 0.65, 0.82, 1.0), 256, false, 0.22),
            soft: fx::pictures(),
        })
    }

    fn texture(&self, s: Skin) -> Texture2D {
        match s {
            Skin::Grass => self.grass.clone(),
            Skin::Soil => self.soil.clone(),
            Skin::Tile => self.tile.clone(),
            Skin::Plain | Skin::Tuft => self.gfx.white.clone(),
        }
    }
}

const RING_REACH: f32 = 1.1;
const BADNIK_REACH: f32 = 1.2;
/// A ring magnet: how close rings fly to him (metres), and how fast (metres
/// a frame, at least).
const MAGNET: f32 = 4.5;
const MAGNET_PULL: f32 = 0.32;
/// How far ahead the run is made (m along).
const AHEAD: f32 = 260.0;
/// How far behind it is kept.
const BEHIND: f32 = 60.0;
/// The run's milestones (m).
const MILESTONE: u32 = 500;
/// The square the clouds are scattered over (m), and the islands.
const CLOUDS: f32 = 900.0;
const ISLANDS: f32 = 1500.0;
/// How far off tufts of grass are drawn (m).
const TUFTS: f32 = 70.0;
/// What there is in a second of the guide's speeds, in metres.
const METRES: f32 = K * 60.0;

impl World3 {
    pub fn new(maker: Box<dyn Maker>, character: Character, best: f32) -> World3 {
        let start = maker.start();
        let runner = Runner::new(character, start.0, start.1);
        let (eye, towards) = maker.view();
        let (sandbox, sky) = (maker.sandbox(), maker.sky());
        let mut w = World3 {
            phys: Phys::new(),
            runner,
            maker,
            pieces: vec![],
            next_id: 0,
            rings: vec![],
            springs: vec![],
            panels: vec![],
            badniks: vec![],
            loops: vec![],
            things: vec![],
            spilled: vec![],
            fx: Fx::default(),
            thrown: vec![],
            splash: None,
            guide: None,
            cam: Chase::new(start.0, start.1),
            sky,
            ring_count: 0,
            score: 0,
            distance: 0.0,
            best,
            over: false,
            invincible: 0,
            frames: 0,
            pose: Pose::default(),
            draw_up: Vec3::Y,
            start,
            noises: vec![],
            acc: 0.0,
            waiting: Input::default(),
            sea: start.0.y - if sandbox { 9.0 } else { 35.0 },
            paused: false,
            milestone: (0, u32::MAX),
            him: !sandbox,
            sandbox,
            free: Free::new(eye, towards),
            view: Mat4::IDENTITY,
            held: None,
            pointed: None,
            swipe: Vec2::ZERO,
            swiped: Vec2::ZERO,
            chosen: Stuff::Crate,
            size: 1.0,
            hues: 0,
            frozen: false,
            gravity: 0,
            title: "",
            fell: 0.0,
        };
        w.fill();
        w.phys.refresh();
        w.noises.clear();
        w
    }

    pub(super) fn endless(&self) -> bool {
        self.maker.endless()
    }

    /// Make stretches until there is enough ahead.
    fn fill(&mut self) {
        loop {
            let ahead = self.pieces.last().and_then(|p| p.path.last()).map_or(0.0, |p| p.1);
            if self.maker.endless() && ahead > self.distance + AHEAD {
                break;
            }
            let Some(s) = self.maker.next() else { break };
            self.add(s);
        }
    }

    fn add(&mut self, s: Stretch) {
        let id = self.next_id;
        self.next_id += 1;
        let mut colliders = vec![];
        let mut meshes = vec![];
        for (shape, skin) in &s.ground {
            if let Some(c) = self.phys.add_mesh(&shape.pos, &shape.tris) {
                colliders.push(c);
            }
            meshes.push((shape.meshes(None), *skin));
        }
        for (shape, skin) in &s.decor {
            meshes.push((shape.meshes(None), *skin));
        }
        let bounds = meshes.iter().map(|(ms, _)| ms.iter().map(ball).collect()).collect();
        self.rings.extend(s.rings.iter().map(|r| (*r, id)));
        self.springs.extend(s.springs.iter().map(|r| (*r, id)));
        self.panels.extend(s.panels.iter().map(|r| (*r, id)));
        self.badniks.extend(s.badniks.iter().map(|r| (*r, id)));
        self.loops.extend(s.loops.iter().map(|r| (*r, id)));
        for p in s.things {
            self.put(p.stuff, p.at, p.turn, p.size, Vec3::ZERO);
        }
        self.pieces.push(Piece { id, meshes, bounds, dressed: false, colliders, path: s.path });
    }

    /// Clear stretches far behind.
    fn clear_behind(&mut self) {
        while self.pieces.len() > 2 && self.pieces[0].path.last().is_some_and(|p| p.1 < self.distance - BEHIND) {
            let p = self.pieces.remove(0);
            for c in p.colliders {
                self.phys.remove_collider(c);
            }
            let id = p.id;
            self.rings.retain(|r| r.1 != id);
            self.springs.retain(|r| r.1 != id);
            self.panels.retain(|r| r.1 != id);
            self.badniks.retain(|r| r.1 != id);
            if self.guide.is_some_and(|(i, _)| self.loops[i].1 == id) {
                self.guide = None;
            }
            self.loops.retain(|r| r.1 != id);
        }
    }

    /// Things that fell out of the world, or drifted out of it, go.
    fn clear_fallen(&mut self) {
        let centre = if self.endless() { self.runner.pos } else { self.start.0 };
        let low = if self.sandbox { self.sea - 2.0 } else { centre.y - 120.0 };
        let gone = |t: &Thing| self.phys.pose(t.body).is_none_or(|(p, _)| p.y < low || p.y > centre.y + 400.0);
        let gone: Vec<RigidBodyHandle> = self.things.iter().filter(|t| gone(t)).map(|t| t.body).collect();
        for b in gone {
            if let Some((p, _)) = self.phys.pose(b).filter(|(p, _)| self.sandbox && p.y < low) {
                self.fx.splash(vec3(p.x, self.sea, p.z));
            }
            self.phys.remove_body(b);
            self.things.retain(|t| t.body != b);
        }
    }

    /// The nearest point of the way and how far along it is.
    fn along(&self, p: Vec3) -> Option<(Vec3, f32)> {
        self.pieces
            .iter()
            .flat_map(|piece| piece.path.iter())
            .min_by(|a, b| (a.0 - p).length_squared().total_cmp(&(b.0 - p).length_squared()))
            .copied()
    }

    /// The way the course goes near `p` (for the camera).
    fn way(&self, p: Vec3) -> Option<Vec3> {
        let (_, d) = self.along(p)?;
        let pts: Vec<&(Vec3, f32)> = self.pieces.iter().flat_map(|piece| piece.path.iter()).collect();
        let a = pts.iter().min_by(|a, b| (a.1 - d).abs().total_cmp(&(b.1 - d).abs()))?;
        let b = pts.iter().min_by(|x, y| (x.1 - d - 12.0).abs().total_cmp(&(y.1 - d - 12.0).abs()))?;
        let w = b.0 - a.0;
        (w.length() > 1.0).then(|| vec3(w.x, 0.0, w.z).normalize_or_zero())
    }

    /// (For tests.) How far to the side of the way he is.
    #[cfg(test)]
    pub fn off_road(&self) -> f32 {
        let Some((p, _)) = self.along(self.runner.pos) else { return 0.0 };
        let d = self.runner.pos - p;
        vec3(d.x, 0.0, d.z).length()
    }

    /// (For tests.) A badnik is right ahead on the ground: time to jump on it.
    #[cfg(test)]
    pub fn badnik_ahead(&self) -> bool {
        let r = &self.runner;
        let v = vec3(r.vel.x, 0.0, r.vel.z).normalize_or_zero();
        r.grounded
            && self.badniks.iter().any(|(b, _)| {
                let to = b.at - r.pos;
                let along = to.dot(v);
                (0.0..7.0).contains(&along) && (to - v * along).length() < 2.5
            })
    }

    /// (For tests.) The stick that follows the way: towards its point
    /// `ahead` metres on (straight on round a loop).
    #[cfg(test)]
    pub fn autopilot(&self, ahead: f32) -> Vec2 {
        let f = self.cam.forward();
        if self.guide.is_some() {
            return vec2(0.0, 1.0);
        }
        let Some((_, d)) = self.along(self.runner.pos) else { return vec2(0.0, 1.0) };
        let target = self
            .pieces
            .iter()
            .flat_map(|p| p.path.iter())
            .min_by(|a, b| (a.1 - d - ahead).abs().total_cmp(&(b.1 - d - ahead).abs()))
            .map(|p| p.0);
        let Some(t) = target else { return vec2(0.0, 1.0) };
        let to = t - self.runner.pos;
        let to = vec3(to.x, 0.0, to.z).normalize_or(f);
        let right = vec3(-f.z, 0.0, f.x);
        vec2(to.dot(right), to.dot(f))
    }

    /// On the run, going on without steering: eased back towards the
    /// middle of the road (the further out, the more), so that holding
    /// forward follows its bends. Steering yourself turns it off.
    fn keep_to_the_road(&self, dir: Vec3, stick: Vec2) -> Vec3 {
        if !self.maker.endless() || self.guide.is_some() || stick.y < 0.3 || stick.x.abs() > 0.2 {
            return dir;
        }
        let (Some((p, _)), Some(way)) = (self.along(self.runner.pos), self.way(self.runner.pos)) else { return dir };
        let off = self.runner.pos - p;
        let off = vec3(off.x, 0.0, off.z);
        let side = off - way * off.dot(way);
        let pull = (side.length() / 4.0).min(1.0) * 0.45;
        (dir - side.normalize_or_zero() * pull).normalize_or(dir) * dir.length()
    }

    /// Time passes: steps at 60 Hz.
    pub fn update(&mut self, dt: f32, input: Input) {
        if input.pause && !self.over {
            self.paused = !self.paused;
        }
        if self.paused {
            return;
        }
        // A frame shorter than a step (a fast screen) may get none: what
        // was pressed then waits for the next one.
        let mut input = Input { pause: false, ..input.and_before(self.waiting) };
        self.acc = (self.acc + dt).min(4.0 / 60.0);
        while self.acc >= 1.0 / 60.0 - 1e-4 {
            self.acc -= 1.0 / 60.0;
            self.step(input);
            input = input.held_on();
        }
        self.waiting = input;
    }

    pub fn step(&mut self, input: Input) {
        self.frames += 1;
        self.fx.step(1.0 / 60.0);
        if self.over {
            if let Some((_, t)) = &mut self.splash {
                *t += 1;
            }
            self.look_back(input);
            return;
        }
        if input.join {
            self.join_or_leave();
        }
        if input.gravity {
            self.gravity = (self.gravity + 1) % super::hands::GRAVITY.len();
            self.phys.set_gravity(super::hands::GRAVITY[self.gravity].1);
        }
        if input.freeze && !self.him {
            self.frozen = !self.frozen;
        }
        self.frozen &= !self.him;
        self.handle(input);
        if self.him {
            self.play(input);
        } else {
            self.fly(input);
        }
        if input.blast {
            // Under him; without him, where the pointer is.
            let at = match self.pointed {
                Some(p) if !self.him => p.at + p.normal * 0.3,
                _ if self.him => self.runner.pos,
                _ => {
                    let (from, ahead) = (self.free.at, self.free.ahead());
                    self.phys.ray(from, ahead, 60.0).map_or(from + ahead * 12.0, |h| h.point)
                }
            };
            // (Bigger with nobody near it: enough to bring a tower down.)
            let (reach, strength, size) = if self.him { (8.0, 16.0, 2.6) } else { (11.0, 34.0, 3.6) };
            self.phys.blast(at, reach, strength);
            self.fx.burst(at, size);
            self.noises.push(Noise::Boom);
        }
        if self.frozen {
            self.phys.settle();
        } else {
            self.phys.step();
            self.knocks();
        }
        if self.him {
            self.meet(input);
        }
        self.clear_fallen();
        self.phys.refresh();
    }

    /// His part of a step, before things move: he runs, jumps, does his
    /// moves.
    fn play(&mut self, input: Input) {
        // The stick, turned by the camera.
        let f = self.cam.forward();
        let right = vec3(-f.z, 0.0, f.x);
        let mut dir = f * input.stick.y + right * input.stick.x;
        if dir.length() > 1.0 {
            dir = dir.normalize();
        }
        let dir = self.keep_to_the_road(dir, input.stick);
        let c = Controls {
            dir,
            jump: input.jump,
            jump_pressed: input.jump_pressed,
            action: input.action,
            action_pressed: input.action_pressed,
        };
        self.runner.targets = self.badniks.iter().map(|(b, _)| b.at + Vec3::Y * 0.5).collect();
        let moves = self.runner.frame(&self.phys, c);
        for m in moves {
            match m {
                Move::Jump => self.noises.push(Noise::Jump),
                Move::Rev => self.noises.push(Noise::Rev),
                Move::Dash => self.noises.push(Noise::Dash),
                Move::Skid => self.noises.push(Noise::Skid),
                Move::Hammer | Move::Flap | Move::Glide | Move::Roll => self.noises.push(Noise::Rev),
                Move::Teleport | Move::AirDash | Move::Stomp => self.noises.push(Noise::Dash),
                Move::DoubleJump => self.noises.push(Noise::Jump),
                Move::Stomped => {
                    self.noises.push(Noise::Thud);
                    let at = self.runner.pos;
                    self.phys.blast(at, 3.0, 5.0);
                    self.fx.dust(at - Vec3::Y * 0.6, Vec3::ZERO, 16, 1.6);
                }
                Move::Shoot { from, dir, speed } => {
                    self.thrown.push((from, dir * speed * K * 60.0, 0));
                    self.noises.push(Noise::Shot);
                }
                Move::Land => {
                    // The harder he lands, the more dust.
                    let n = ((self.fell - 3.0) * 1.2).clamp(0.0, 14.0) as usize;
                    self.fx.dust(self.runner.feet(), self.runner.vel * METRES * 0.25, n, 0.9);
                }
                Move::Bounce => {
                    self.noises.push(Noise::Spring);
                    self.fx.glints(self.runner.pos - Vec3::Y * 0.4, 8, 4.0, Color::new(0.6, 0.9, 1.0, 1.0));
                }
                Move::InstaShield => {
                    self.noises.push(Noise::Dash);
                    self.fx.glints(self.runner.pos, 10, 6.0, Color::new(0.8, 0.95, 1.0, 1.0));
                }
                Move::Boost => self.noises.push(Noise::Dash),
                Move::WallJump => self.noises.push(Noise::Jump),
                Move::Push { body, impulse, at } => self.phys.push(body, impulse, at),
            }
        }
        self.fell = -self.runner.vel.y.min(0.0);
        self.guide_loops();
        self.kick_up();
        if input.spawn {
            self.spawn_thing();
        }
    }

    /// The rest of it, once things have moved: what he touches, what comes
    /// at him, whether he fell, and the camera after him.
    fn meet(&mut self, input: Input) {
        self.touch();
        self.thrown_move();
        self.badniks_move();
        self.spill_move();
        self.invincible = self.invincible.saturating_sub(1);
        if let Some((_, d)) = self.along(self.runner.pos) {
            if self.maker.endless() {
                self.distance = self.distance.max(d);
            }
        }
        if self.maker.endless() {
            self.fill();
            self.clear_behind();
            let mark = self.distance as u32 / MILESTONE * MILESTONE;
            if mark > self.milestone.0 {
                self.milestone = (mark, 0);
                self.noises.push(Noise::Mark);
            }
        }
        self.milestone.1 = self.milestone.1.saturating_add(1);
        // Fell: below everything near, or into the sea under the run.
        let floor = self.along(self.runner.pos).map_or(-60.0, |p| p.0.y - 40.0);
        let sea = self.maker.endless() && self.runner.pos.y < self.sea + 0.5;
        if sea {
            let at = vec3(self.runner.pos.x, self.sea, self.runner.pos.z);
            self.splash = Some((at, 0));
            self.fx.splash(at);
        }
        if sea || self.runner.pos.y < floor.min(-60.0).max(floor) {
            self.die();
        }
        if let Some((p, _)) = self.along(self.runner.pos) {
            self.sea += (p.y - 35.0 - self.sea) * 0.01;
        }
        self.animate();
        self.camera(input);
    }

    /// The dust, sparks and wind his running raises.
    fn kick_up(&mut self) {
        let r = &self.runner;
        let (feet, speed, t) = (r.feet(), r.speed(), self.frames);
        let (vel, facing) = (r.vel * METRES, r.facing);
        if r.grounded {
            if let Some(rev) = r.spindash {
                if t.is_multiple_of(2) {
                    self.fx.dust(feet - facing * 0.4, -facing * (4.0 + rev), 1, 0.9);
                }
            } else if r.peeling.is_some() || r.skidding {
                let way = if r.skidding { vel * 0.4 } else { -facing * 5.0 };
                if t.is_multiple_of(2) {
                    self.fx.dust(feet, way, 1, 0.8);
                }
            } else if speed > 4.5 && t.is_multiple_of(if speed > 9.0 { 3 } else { 6 }) {
                self.fx.dust(feet - facing * 0.3, vel * 0.12, 1, 0.45);
            }
        }
        if self.runner.boosting {
            let c = Color::new(0.45, 0.8, 1.0, 0.8);
            let at = self.runner.pos - vel.normalize_or(facing) * 0.6;
            self.fx.add(fx::Bit {
                at,
                lasts: 0.3,
                size: (1.3, 0.2),
                colour: (c, Color { a: 0.0, ..c }),
                ..Default::default()
            });
        }
        // Wind, from the top speed on.
        if speed > 9.0 && t.is_multiple_of(if speed > 12.5 { 1 } else { 2 }) && self.guide.is_none() {
            self.fx.wind(self.runner.pos, vel);
        }
    }

    fn die(&mut self) {
        self.noises.push(Noise::Hurt);
        if self.maker.endless() {
            self.over = true;
        } else {
            let (at, facing) = self.start;
            let c = self.runner.character;
            self.runner = Runner::new(c, at, facing);
            self.ring_count = 0;
            self.guide = None;
        }
    }

    /// Round a loop: kept to it as it goes sideways.
    fn guide_loops(&mut self) {
        let r = &self.runner;
        if !r.grounded {
            self.guide = None;
            return;
        }
        if let Some((i, progress)) = self.guide {
            self.guide = self.loops[i].0.guide(progress, r.pos).map(|(now, at)| {
                self.runner.pos = at;
                (i, now)
            });
            return;
        }
        self.guide = self.loops.iter().enumerate().find_map(|(i, (l, _))| l.entering(r.pos, r.vel).map(|a| (i, a)));
    }

    /// Rings, springs, panels and badniks he touches.
    fn touch(&mut self) {
        let p = self.runner.pos;
        // A ring magnet pulls the rings close by in (faster than he goes).
        if self.runner.kit.magnet {
            let pull = MAGNET_PULL.max(self.runner.speed() * K * 1.3);
            for (r, _) in &mut self.rings {
                let to = p - *r;
                if to.length() < MAGNET {
                    *r += to.clamp_length_max(pull);
                }
            }
            for s in &mut self.spilled {
                let to = p - s.at;
                if s.life > 40 && to.length() < MAGNET {
                    s.at += to.clamp_length_max(pull);
                }
            }
        }
        let mut got = 0;
        let fx = &mut self.fx;
        self.rings.retain(|(r, _)| {
            let far = (*r - p).length() > RING_REACH;
            if !far {
                got += 1;
                fx.glints(*r, 6, 3.0, Color::new(1.0, 0.92, 0.45, 1.0));
            }
            far
        });
        if got > 0 {
            self.ring_count += got;
            self.score += got * 10;
            self.noises.push(Noise::Ring);
        }
        let mut sprung = None;
        for (s, _) in &mut self.springs {
            s.squash = (s.squash - 0.08).max(0.0);
            let top = s.at + s.up * 0.7;
            let d = p - top;
            if d.dot(s.up).abs() < 1.1 && (d - s.up * d.dot(s.up)).length() < 0.9 {
                s.squash = 1.0;
                sprung = Some(*s);
            }
        }
        if let Some(s) = sprung {
            let keep = self.runner.vel - s.up * self.runner.vel.dot(s.up);
            let along = if s.up.y > 0.9 { keep } else { Vec3::ZERO };
            self.runner.launch(s.up * s.power + along);
            self.runner.pos = s.at + s.up * (0.8 + self.runner.half());
            self.fx.dust(s.at + s.up * 0.8, s.up * 3.0, 8, 0.8);
            self.noises.push(Noise::Spring);
        }
        if self.runner.grounded {
            for (pn, _) in &self.panels {
                if pn.under(p) {
                    let v = self.runner.vel;
                    let speed = v.length().max(12.0);
                    self.runner.vel = pn.dir * speed;
                    self.runner.facing = pn.dir;
                    if v.length() < 11.0 {
                        self.noises.push(Noise::Dash);
                    }
                    self.fx.glints(p - pn.up * 0.6, 2, 5.0, Color::new(1.0, 0.85, 0.3, 1.0));
                }
            }
        }
        let mut hit_by = None;
        let attacking = self.runner.attacking();
        // An insta-shield reaches further, and nothing hurts through it.
        let (reach, shielded) = (BADNIK_REACH + self.runner.reach(), self.runner.shielded());
        let mut popped = vec![];
        for (k, (b, _)) in self.badniks.iter().enumerate() {
            let centre = b.at + Vec3::Y * 0.5;
            if (centre - p).length() < reach {
                if attacking || shielded {
                    popped.push(k);
                } else if self.invincible == 0 {
                    hit_by = Some(centre);
                }
            }
        }
        for k in popped.into_iter().rev() {
            let (b, _) = self.badniks.remove(k);
            self.fx.burst(b.at + Vec3::Y * 0.5, 0.9);
            self.score += 100;
            self.noises.push(Noise::Pop);
            if !self.runner.grounded {
                self.runner.rebound();
            }
        }
        if let Some(from) = hit_by {
            self.hurt(from);
        }
    }

    /// What he threw flies on until it meets something: a badnik breaks,
    /// a thing is knocked.
    fn thrown_move(&mut self) {
        let dt = 1.0 / 60.0;
        let mut popped = vec![];
        let mut knocks = vec![];
        let (phys, badniks) = (&self.phys, &self.badniks);
        self.thrown.retain_mut(|(at, vel, age)| {
            *age += 1;
            let step = *vel * dt;
            if let Some(h) = phys.ray(*at, step.normalize_or_zero(), step.length() + 0.2) {
                if let Some(body) = h.moving {
                    knocks.push((body, *vel * 0.4, h.point));
                }
                return false;
            }
            *at += step;
            if let Some(k) = badniks.iter().position(|(b, _)| (b.at + Vec3::Y * 0.5 - *at).length() < BADNIK_REACH) {
                popped.push(k);
                return false;
            }
            *age < 90
        });
        for (body, impulse, at) in knocks {
            self.phys.push(body, impulse, at);
        }
        popped.sort_unstable();
        popped.dedup();
        for k in popped.into_iter().rev() {
            let (b, _) = self.badniks.remove(k);
            self.fx.burst(b.at + Vec3::Y * 0.5, 0.9);
            self.score += 100;
            self.noises.push(Noise::Pop);
        }
    }

    fn hurt(&mut self, from: Vec3) {
        if self.ring_count == 0 {
            self.die();
            return;
        }
        let n = self.ring_count.min(24);
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let speed = if k % 2 == 0 { 6.0 } else { 4.0 };
            self.spilled.push(Spilled {
                at: self.runner.pos + Vec3::Y * 0.5,
                vel: vec3(a.cos() * speed, 7.0 + (k % 3) as f32, a.sin() * speed),
                life: 0,
            });
        }
        self.ring_count = 0;
        self.runner.knock_back(from);
        self.invincible = 120;
        self.noises.push(Noise::Scatter);
    }

    fn badniks_move(&mut self) {
        let target = self.runner.pos;
        for (b, _) in &mut self.badniks {
            b.t += 1.0;
            match b.kind {
                BadnikKind::Crawler => {
                    let along = (b.t / 120.0).sin() * 4.0;
                    let want = b.home + b.dir * along;
                    let from = vec3(want.x, want.y + 3.0, want.z);
                    let y = self.phys.ray(from, -Vec3::Y, 8.0).map_or(b.home.y, |h| h.point.y);
                    b.at = vec3(want.x, y, want.z);
                }
                BadnikKind::Flyer => {
                    let bob = (b.t / 30.0).sin() * 0.3;
                    let to = target - b.at;
                    if to.length() < 16.0 && (target - b.home).length() < 22.0 {
                        b.at += to.normalize_or_zero() * 0.05;
                    } else {
                        b.at += (b.home - b.at) * 0.02;
                    }
                    b.at.y += bob * 0.02;
                }
            }
        }
    }

    fn spill_move(&mut self) {
        let p = self.runner.pos;
        let dt = 1.0 / 60.0;
        let mut got = 0;
        for s in &mut self.spilled {
            s.life += 1;
            s.vel.y -= 9.81 * 2.2 * dt;
            let step = s.vel * dt;
            if let Some(h) = self.phys.ray(s.at, step.normalize_or_zero(), step.length() + 0.3) {
                s.at = h.point + h.normal * 0.3;
                s.vel = (s.vel - h.normal * 2.0 * s.vel.dot(h.normal)) * 0.7;
            } else {
                s.at += step;
            }
            if s.life > 40 && (s.at - p).length() < RING_REACH {
                s.life = u32::MAX;
                got += 1;
            }
        }
        self.spilled.retain(|s| s.life < 260);
        if got > 0 {
            self.ring_count += got;
            self.noises.push(Noise::Ring);
        }
    }

    fn spawn_thing(&mut self) {
        let f = self.cam.forward();
        let at = self.runner.pos + f * 3.0 + Vec3::Y * 3.0;
        let stuff = if self.sandbox { self.chosen } else { Stuff::ALL[(self.hues * 5 % 9) as usize] };
        let size = if self.sandbox { self.size } else { 1.0 };
        self.put(stuff, at, self.cam.yaw, size, f * 2.0);
    }

    fn animate(&mut self) {
        let r = &self.runner;
        let speed = r.speed();
        // Revving a peel out, his legs go round as if flat out.
        let legs = r.peeling.map_or(speed, |t| (t as f32 * 0.4).min(12.0));
        self.pose.phase += 0.1 + legs * 0.045;
        self.pose.spin += 0.35 + speed * 0.12;
        self.pose.speed = legs;
        self.pose.ball = r.is_ball();
        self.pose.air = !r.grounded;
        self.pose.flying = r.flying.is_some();
        self.pose.gliding = r.gliding.is_some();
        self.pose.hammer = r.hammer;
        self.pose.skidding = r.skidding;
        let up = if r.grounded { r.up } else { Vec3::Y };
        self.draw_up = (self.draw_up + (up - self.draw_up) * 0.35).normalize_or(Vec3::Y);
        let (anim, rate) = anim_for(r);
        if anim != self.pose.anim {
            self.pose.anim = anim;
            self.pose.time = 0.0;
        }
        self.pose.time += rate;
    }

    fn camera(&mut self, input: Input) {
        let turn = input.turn;
        let road = if self.maker.endless() { self.way(self.runner.pos) } else { None };
        let falling = self
            .along(self.runner.pos)
            .map(|(p, _)| p.y - 4.0)
            .filter(|edge| self.maker.endless() && !self.runner.grounded && self.runner.pos.y < *edge);
        let r = &self.runner;
        let cam = &mut self.cam;
        cam.set.0 = (cam.set.0 - input.look.y).clamp(-0.12, 1.25);
        if self.held.is_none() {
            cam.set.1 = (cam.set.1 * (1.0 - input.zoom * 0.1)).clamp(3.5, 18.0);
        }
        cam.pitch += (cam.set.0 - cam.pitch) * 0.3;
        cam.dist += (cam.set.1 - cam.dist) * 0.2;
        if (turn.abs() > 0.05 || input.look.x != 0.0) && self.guide.is_none() {
            cam.yaw += turn * 0.045 + input.look.x;
            cam.manual = 90;
        } else if cam.manual > 0 && self.guide.is_none() {
            cam.manual -= 1;
        } else {
            let guided = self.guide.map(|(i, _)| self.loops[i].0.forward);
            let want = guided.or(road).or_else(|| {
                let v = vec3(r.vel.x, 0.0, r.vel.z);
                let upright = !r.grounded || r.up.y > 0.7;
                (upright && v.length() > 1.5).then_some(v.normalize())
            });
            if let Some(w) = want {
                let target = w.z.atan2(w.x);
                let mut d = target - cam.yaw;
                d = (d + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let rate = if guided.is_some() { 0.12 } else { 0.035 * (r.speed() / TOP).clamp(0.3, 1.6) };
                cam.yaw += d * rate;
            }
        }
        let mut target = r.pos + Vec3::Y * 0.7;
        // Falling off: the view stays up by the road and watches him go.
        if let Some(edge) = falling {
            target.y = target.y.max(edge);
        }
        cam.at += (target - cam.at) * 0.35;
        let f = vec3(cam.yaw.cos(), 0.0, cam.yaw.sin());
        let back = -f * cam.dist * cam.pitch.cos() + Vec3::Y * (cam.dist * cam.pitch.sin() + 0.8);
        let mut eye = cam.at + back;
        // Not through the ground (but out of a loop he is going round).
        if self.guide.is_none() && cam.aside <= 0.0 {
            if let Some(h) = self.phys.ray(cam.at, back.normalize(), back.length() + 0.3) {
                if h.moving.is_none() && h.dist > 1.0 {
                    eye = cam.at + back.normalize() * (h.dist - 0.35).max(0.8) + h.normal * 0.15;
                }
            }
        }
        // Round a loop: out to the side it does not go to, level with its middle.
        if let Some((i, _)) = self.guide {
            let l = self.loops[i].0;
            cam.aside_eye = l.centre() - l.side * (l.width / 2.0 + l.radius * 2.4) - l.forward * (l.radius * 0.4);
            cam.aside = (cam.aside + 0.06).min(1.0);
        } else {
            cam.aside = (cam.aside - 0.04).max(0.0);
        }
        let k = cam.aside * cam.aside * (3.0 - 2.0 * cam.aside);
        let eye = eye.lerp(cam.aside_eye, k);
        cam.eye += (eye - cam.eye) * 0.3;
        let fast = ((r.speed() - TOP) / 8.0).clamp(0.0, 1.0);
        cam.fov += (58.0 + fast * 12.0 - cam.fov) * 0.05;
        let look = if falling.is_some() { r.pos } else { cam.at };
        cam.look += (look - cam.look) * if falling.is_some() { 0.15 } else { 1.0 };
    }

    /// The run is over: once he has gone under, the view comes back up and
    /// round the place he fell from.
    fn look_back(&mut self, input: Input) {
        let t = self.splash.map_or(u32::MAX, |(_, t)| t);
        if t < 50 {
            self.camera(input);
            return;
        }
        let Some((road, _)) = self.along(self.runner.pos) else { return };
        let a = self.cam.yaw + std::f32::consts::PI + (t - 50) as f32 * 0.0035;
        let eye = road + vec3(a.cos() * 17.0, 8.0, a.sin() * 17.0);
        self.cam.eye += (eye - self.cam.eye) * 0.04;
        self.cam.look += (road + Vec3::Y * 1.5 - self.cam.look) * 0.06;
        self.cam.fov += (62.0 - self.cam.fov) * 0.05;
    }

    /// Restart the run (a new course) or the zone.
    pub fn restart(&mut self, maker: Box<dyn Maker>) {
        let best = self.best.max(self.distance);
        *self = World3::new(maker, self.runner.character, best);
    }

    /// The camera as macroquad wants it: after him, or the free one.
    fn lens(&self) -> Camera3D {
        let (position, target, fov) = if self.him {
            (self.cam.eye, self.cam.look, self.cam.fov)
        } else {
            (self.free.at, self.free.at + self.free.ahead(), 62.0)
        };
        Camera3D {
            position,
            target,
            up: Vec3::Y,
            fovy: fov.to_radians(),
            z_near: 0.12,
            z_far: 1700.0,
            ..Default::default()
        }
    }

    /// Another set of things to play with (the sandbox's scenes), with what
    /// was being done kept: him if he is there, what is chosen, the gravity,
    /// and with `same` where the view was.
    pub fn set_out(&mut self, maker: Box<dyn Maker>, title: &'static str, same: bool) {
        let old = std::mem::replace(self, World3::new(maker, self.runner.character, self.best));
        self.title = title;
        self.chosen = old.chosen;
        self.size = old.size;
        self.gravity = old.gravity;
        self.phys.set_gravity(super::hands::GRAVITY[old.gravity].1);
        self.him = old.him;
        // The hints have been read.
        self.frames = old.frames;
        if same {
            self.free = old.free;
        }
    }

    /// The picture: sky, ground, things, him, then the heads-up display.
    pub fn draw(&mut self, looks: &Looks) {
        for p in self.pieces.iter_mut().filter(|p| !p.dressed) {
            p.dressed = true;
            for (meshes, skin) in &mut p.meshes {
                let t = (!matches!(skin, Skin::Plain | Skin::Tuft)).then(|| looks.texture(*skin));
                for m in meshes {
                    m.texture = t.clone();
                }
            }
        }
        let cam = self.lens();
        let (eye, m) = (cam.position, cam.matrix());
        let ahead = (cam.target - eye).normalize_or(Vec3::X);
        self.view = m;
        let view = Frustum::of(m);
        let time = self.frames as f32 / 60.0;

        // What the sun sees, for the shadows: most of it ahead of him.
        let span = crate::profile::span("3d/draw/shadows");
        let flat = vec3(ahead.x, 0.0, ahead.z).normalize_or_zero();
        let around = if self.him { self.runner.pos + flat * 24.0 } else { eye + ahead * 26.0 };
        if let Some(sun) = looks.gfx.begin_shadows(&self.sky, around) {
            let sees = Frustum::of(sun);
            self.draw_ground(&sees, eye, true);
            self.draw_solid(looks, &sees, eye, time);
            looks.gfx.end();
        }
        drop(span);

        // Where the horizon is on the screen, and the sun.
        let on_screen = |p: Vec3| {
            let c = m * p.extend(1.0);
            let ndc = c.truncate() / c.w;
            (c.w > 1e-3).then(|| vec2((ndc.x + 1.0) / 2.0 * screen_width(), (1.0 - ndc.y) / 2.0 * screen_height()))
        };
        let horizon = on_screen(eye + flat * 5000.0).map_or(screen_height() / 2.0, |p| p.y);
        let sun = on_screen(eye + self.sky.sun.normalize() * 1000.0);
        set_default_camera();
        draw_sky(&self.sky, horizon, sun);
        set_camera(&cam);
        looks.gfx.begin(&self.sky, eye, time);
        let span = crate::profile::span("3d/draw/ground");
        self.draw_ground(&view, eye, false);
        drop(span);
        let span = crate::profile::span("3d/draw/sky and sea");
        self.draw_far(looks, &view, eye);
        drop(span);
        let span = crate::profile::span("3d/draw/things, badniks, him");
        self.draw_solid(looks, &view, eye, time);
        for (pn, _) in &self.panels {
            let right = pn.dir.cross(pn.up).normalize_or_zero();
            for at in pn.plates().filter(|at| view.sees(*at, 1.5)) {
                let m = Mat4::from_cols(
                    pn.dir.extend(0.0),
                    pn.up.extend(0.0),
                    right.extend(0.0),
                    (at + pn.up * 0.02).extend(1.0),
                );
                draw_at(&looks.props.panel, m);
            }
        }
        drop(span);
        let span = crate::profile::span("3d/draw/effects");
        looks.gfx.begin_soft();
        self.draw_soft(looks, Quads::new(eye, ahead));
        drop(span);
        let span = crate::profile::span("3d/draw/to GPU");
        looks.gfx.end();
        set_default_camera();
        drop(span);
        self.hud();
    }

    /// The ground and what stands on it for good (for the shadows: only
    /// what casts one).
    fn draw_ground(&self, view: &Frustum, eye: Vec3, shadows: bool) {
        for p in &self.pieces {
            for ((meshes, skin), balls) in p.meshes.iter().zip(&p.bounds) {
                let small = *skin == Skin::Tuft;
                // The grass is what shadows fall on: it casts none.
                if shadows && (small || *skin == Skin::Grass) {
                    continue;
                }
                for (m, (c, r)) in meshes.iter().zip(balls) {
                    if view.sees(*c, *r) && (!small || (*c - eye).length() - r < TUFTS) {
                        draw_mesh(m);
                    }
                }
            }
        }
    }

    /// Clouds, islands and the sea, going round with the view.
    fn draw_far(&self, looks: &Looks, view: &Frustum, e: Vec3) {
        let hash = |k: u32, n: u32| (k.wrapping_mul(7919).wrapping_add(n * 104_729) % 1000) as f32 / 1000.0;
        let wrap = |at: f32, eye: f32, side: f32| (at - eye).rem_euclid(side) - side / 2.0 + eye;
        let drift = self.frames as f32 / 60.0 * 1.5;
        for k in 0..22 {
            let at = vec3(
                wrap(hash(k, 1) * CLOUDS + drift, e.x, CLOUDS),
                self.sea.max(e.y - 60.0) + 130.0 + hash(k, 3) * 70.0,
                wrap(hash(k, 2) * CLOUDS, e.z, CLOUDS),
            );
            let size = 0.8 + hash(k, 4) * 1.2;
            if view.sees(at, 40.0 * size) {
                let turn = Mat4::from_rotation_y(hash(k, 5) * 6.0);
                draw_at(&looks.props.cloud, Mat4::from_translation(at) * turn * Mat4::from_scale(Vec3::splat(size)));
            }
        }
        if !self.endless() && !self.sandbox {
            return;
        }
        for k in 0..7 {
            let at = vec3(wrap(hash(k, 6) * ISLANDS, e.x, ISLANDS), self.sea, wrap(hash(k, 7) * ISLANDS, e.z, ISLANDS));
            // Not under the road, nor popping up close by.
            let far = vec2(at.x - e.x, at.z - e.z).length();
            let rise = ((far - 150.0) / 90.0).clamp(0.0, 1.0);
            if rise > 0.0 && view.sees(at, 60.0) {
                let sunk = Mat4::from_translation(at - Vec3::Y * (1.0 - rise) * 30.0);
                draw_at(&looks.props.islands[k as usize % looks.props.islands.len()], sunk);
            }
        }
        // In squares, so that the light on it is worked out finely enough.
        let c = super::gfx::rgba(self.sky.sea);
        let v = |x: f32, z: f32| macroquad::models::Vertex {
            position: vec3(e.x + x, self.sea, e.z + z),
            uv: Vec2::ZERO,
            color: c,
            normal: vec4(0.0, 1.0, 0.0, super::gfx::WATER),
        };
        let s = 1650.0;
        draw_mesh(&Mesh {
            vertices: vec![v(-s, -s), v(s, -s), v(s, s), v(-s, s)],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }

    /// Everything solid that is not the ground: rings, springs, badniks,
    /// things, him.
    fn draw_solid(&self, looks: &Looks, view: &Frustum, eye: Vec3, time: f32) {
        let props = &looks.props;
        let pack = &looks.pack;
        for (r, _) in &self.rings {
            if (*r - eye).length() < 160.0 && view.sees(*r, 0.6) {
                let m = Mat4::from_translation(*r) * Mat4::from_rotation_y(time * 3.0);
                match &pack.ring {
                    Some(ring) => ring.draw_still(m * Mat4::from_translation(vec3(0.0, -ring.height / 2.0, 0.0))),
                    None => draw_at(&props.ring, m),
                }
            }
        }
        for s in &self.spilled {
            if s.life < 180 || (s.life / 4) % 2 == 0 {
                draw_at(
                    &props.ring,
                    Mat4::from_translation(s.at)
                        * Mat4::from_rotation_y(time * 6.0)
                        * Mat4::from_scale(Vec3::splat(0.8)),
                );
            }
        }
        for (s, _) in self.springs.iter().filter(|(s, _)| view.sees(s.at, 1.5)) {
            let q = Quat::from_rotation_arc(Vec3::Y, s.up);
            let squash = 1.0 - s.squash * 0.4;
            let m = Mat4::from_rotation_translation(q, s.at) * Mat4::from_scale(vec3(1.0, squash, 1.0));
            match if s.red { &pack.spring_red } else { &pack.spring } {
                Some(model) => model.draw_still(m * Mat4::from_scale(Vec3::splat(1.5))),
                None => draw_at(if s.red { &props.spring_red } else { &props.spring }, m),
            }
        }
        for (b, _) in self.badniks.iter().filter(|(b, _)| view.sees(b.at, 2.0)) {
            let d = b.dir.normalize_or(Vec3::X);
            let face = match b.kind {
                BadnikKind::Crawler => {
                    let going = (b.t / 120.0).cos();
                    if going >= 0.0 {
                        d
                    } else {
                        -d
                    }
                }
                BadnikKind::Flyer => {
                    let to = self.runner.pos - b.at;
                    vec3(to.x, 0.0, to.z).normalize_or(d)
                }
            };
            let right = face.cross(Vec3::Y).normalize_or_zero();
            let m = Mat4::from_cols(face.extend(0.0), Vec3::Y.extend(0.0), right.extend(0.0), b.at.extend(1.0));
            let model = if b.kind == BadnikKind::Crawler { &pack.crawler } else { &pack.flyer };
            match model {
                Some(model) => {
                    let anim = model.anims.keys().next().cloned().unwrap_or_default();
                    model.draw_anim(m, &anim, b.t * 0.15);
                }
                None => draw_at(if b.kind == BadnikKind::Crawler { &props.crawler } else { &props.flyer }, m),
            }
        }
        for t in &self.things {
            let Some((at, rot)) = self.phys.pose(t.body) else { continue };
            if !view.sees(at, 3.0 * t.size) {
                continue;
            }
            let q = Quat::from_xyzw(rot.i, rot.j, rot.k, rot.w);
            let place = Mat4::from_scale_rotation_translation(Vec3::splat(t.size), q, at);
            draw_at(props.stuff(t.stuff, t.hue), place);
        }
        // What he threw: a ring of light, spinning.
        for (at, _, age) in &self.thrown {
            let m = Mat4::from_translation(*at)
                * Mat4::from_rotation_y(*age as f32 * 0.5)
                * Mat4::from_scale(Vec3::splat(0.6));
            draw_at(&props.ring, m);
        }
        // Him (blinking while he cannot be hurt).
        if self.him && (self.invincible == 0 || (self.invincible / 3).is_multiple_of(2)) {
            self.draw_him(looks);
        }
    }

    fn draw_him(&self, looks: &Looks) {
        let r = &self.runner;
        let up = self.draw_up;
        let fwd = {
            let f = r.facing - up * r.facing.dot(up);
            if f.length() > 1e-3 {
                f.normalize()
            } else {
                vec3(r.vel.x, 0.0, r.vel.z).normalize_or(Vec3::X)
            }
        };
        let right = fwd.cross(up).normalize_or_zero();
        let feet = r.pos - up * r.half();
        let place = Mat4::from_cols(fwd.extend(0.0), up.extend(0.0), right.extend(0.0), feet.extend(1.0));
        let Some(model) = &looks.pack.character else {
            looks.figure.draw(place, &self.pose);
            return;
        };
        // A ball of one still pose is spun round.
        let ball = matches!(self.pose.anim, "ROLL" | "SPIN") && model.still_ball();
        let place = if ball {
            let mid = Mat4::from_translation(vec3(0.0, r.half(), 0.0));
            place * mid * Mat4::from_rotation_z(-self.pose.spin) * mid.inverse()
        } else {
            place
        };
        model.draw_anim(place, self.pose.anim, self.pose.time);
        // Tails' tails are frames of their own.
        if model.has("TAL0") {
            let tails = if r.flying.is_some() {
                "TAL7"
            } else if !r.grounded || r.speed() > 0.5 {
                "TAL1"
            } else {
                "TAL0"
            };
            let tails = if model.has(tails) { tails } else { "TAL0" };
            model.draw_anim(place, tails, self.frames as f32 * 0.3);
        }
    }

    /// Soft shadows, dust, glows: what some moves add round him, what the
    /// pointer is on.
    fn draw_soft(&self, looks: &Looks, mut q: Quads) {
        let black = |a: f32| Color::new(0.03, 0.04, 0.1, a);
        // A spot right under him, on whatever he is over: where he will
        // land, wherever the sun puts his shadow. The same under things
        // and badniks where the sun casts none.
        if self.him {
            let r = &self.runner;
            if let Some(h) = self.phys.ray(r.pos, -Vec3::Y, 40.0) {
                let far = (h.dist / 14.0).clamp(0.0, 1.0);
                q.lying(h.point + h.normal * 0.05, h.normal, 2.1 - far * 0.9, black(0.75 - far * 0.35));
            }
        }
        if !looks.gfx.shadows() {
            let things = self.things.iter().filter_map(|t| Some((self.phys.pose(t.body)?.0, 1.6 * t.size)));
            let badniks = self.badniks.iter().map(|(b, _)| (b.at + Vec3::Y * 0.3, 1.8));
            for (at, size) in things.chain(badniks) {
                if let Some(h) = self.phys.ray(at + Vec3::Y * 0.05, -Vec3::Y, 12.0).filter(|h| h.moving.is_none()) {
                    let far = (h.dist / 12.0).clamp(0.0, 1.0);
                    q.lying(h.point + h.normal * 0.05, h.normal, size, black(0.6 * (1.0 - far)));
                }
            }
        }
        self.fx.draw(&mut q);
        if self.him {
            self.draw_moves(&mut q);
        }
        // What the pointer holds: a line to it; what it could take: a glow.
        if let Some(h) = self.held {
            if let Some(at) = self.phys.gripped(h.body, h.grip) {
                let c = Color::new(0.72, 0.62, 1.0, 0.85);
                let from = if self.him {
                    self.runner.pos + Vec3::Y * 0.3
                } else {
                    let right = self.free.ahead().cross(Vec3::Y).normalize_or(Vec3::X);
                    self.free.at + self.free.ahead() * 0.9 + right * 0.45 - Vec3::Y * 0.42
                };
                q.line(from, at, 0.09, c);
                q.facing(at, 0.7, Look::Soft, c);
                q.facing(at, 0.6, Look::Star, WHITE);
            }
        } else if let Some(b) = self.pointed.and_then(|p| p.body) {
            if let (Some((at, _)), Some(t)) = (self.phys.pose(b), self.things.iter().find(|t| t.body == b)) {
                q.facing(at, 2.6 * t.size, Look::Soft, Color::new(0.8, 0.72, 1.0, 0.4));
            }
        }
        q.draw(&looks.soft);
    }

    /// What some moves add round him: a bounce's ring, a drop dash's
    /// sparks, an insta-shield's flash.
    fn draw_moves(&self, q: &mut Quads) {
        use std::f32::consts::TAU;
        let r = &self.runner;
        let t = self.frames as f32;
        if r.boosting {
            q.facing(r.pos, 2.6, Look::Soft, Color::new(0.5, 0.85, 1.0, 0.7));
        }
        if r.bouncing.is_some() {
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU + t * 0.2;
                q.facing(r.pos + vec3(a.cos(), 0.0, a.sin()) * 0.75, 0.6, Look::Soft, Color::new(0.6, 0.9, 1.0, 0.8));
            }
        }
        if r.drop_ready() {
            for k in 0..4 {
                let a = t * 0.5 + k as f32 / 4.0 * TAU;
                let at = r.pos + vec3(a.cos(), (a * 2.0).sin() * 0.3, a.sin()) * 0.7;
                q.facing(at, 0.55, Look::Star, Color::new(1.0, 0.9, 0.5, 1.0));
            }
        }
        if let Some(f) = r.shielding {
            let out = 0.6 + f as f32 / 16.0 * 0.6;
            q.facing(r.pos, out * 3.4, Look::Soft, Color::new(0.8, 0.95, 1.0, 0.6));
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                let b = (k % 3) as f32 - 1.0;
                q.facing(r.pos + vec3(a.cos(), b * 0.5, a.sin()) * out, 0.5, Look::Star, WHITE);
            }
        }
    }
}

/// A ball round a mesh's vertices: their middle, and the farthest from it.
fn ball(m: &Mesh) -> (Vec3, f32) {
    if m.vertices.is_empty() {
        return (Vec3::ZERO, 0.0);
    }
    let (lo, hi) = m
        .vertices
        .iter()
        .fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), v| (lo.min(v.position), hi.max(v.position)));
    let c = (lo + hi) / 2.0;
    let r = m.vertices.iter().map(|v| (v.position - c).length()).fold(0.0, f32::max);
    (c, r)
}

/// What a camera sees: the six sides of its view, as planes facing in.
pub struct Frustum([Vec4; 6]);

impl Frustum {
    /// From the camera's projection × view matrix.
    pub fn of(m: Mat4) -> Frustum {
        let row = |i: usize| vec4(m.x_axis[i], m.y_axis[i], m.z_axis[i], m.w_axis[i]);
        let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
        let planes =
            [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r3 + r2, r3 - r2].map(|p| p / p.truncate().length().max(1e-6));
        Frustum(planes)
    }

    /// Whether any of a ball (centre, radius) is in view.
    pub fn sees(&self, c: Vec3, r: f32) -> bool {
        self.0.iter().all(|p| p.truncate().dot(c) + p.w > -r)
    }
}

/// The model pack's animation for what he is doing (SRB2's names), and
/// how many frames of it go by in a frame of the game.
fn anim_for(r: &Runner) -> (&'static str, f32) {
    let speed = r.speed();
    if r.hurt {
        ("PAIN", 0.1)
    } else if r.spindash.is_some() {
        ("SPIN", 0.6)
    } else if let Some(t) = r.peeling {
        ("DASH", 0.1 + (t as f32 * 0.01).min(0.4))
    } else if r.is_ball() {
        ("ROLL", 0.35 + speed * 0.04)
    } else if r.gliding.is_some() {
        ("GLID", 0.1)
    } else if r.flying.is_some() {
        ("FLY_", 0.4)
    } else if r.hammer.is_some() {
        ("MLEE", 0.25)
    } else if !r.grounded {
        if r.vel.y > 0.0 {
            ("SPNG", 0.1)
        } else {
            ("FALL", 0.15)
        }
    } else if r.skidding {
        ("SKID", 0.2)
    } else if speed < 0.05 {
        if r.idle > 360 {
            ("WAIT", 0.04)
        } else {
            ("STND", 0.0)
        }
    } else if speed < 4.0 {
        ("WALK", 0.06 + speed * 0.05)
    } else if speed < 9.5 {
        ("RUN_", 0.12 + speed * 0.025)
    } else {
        ("DASH", 0.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::three::gfx::cuboid;

    /// A flat floor with things on it, he at the origin facing +x.
    struct Flat {
        stretch: Option<Stretch>,
    }

    impl Maker for Flat {
        fn next(&mut self) -> Option<Stretch> {
            self.stretch.take()
        }
        fn start(&self) -> (Vec3, Vec3) {
            (Vec3::ZERO, Vec3::X)
        }
        fn endless(&self) -> bool {
            false
        }
    }

    fn world(fill: impl FnOnce(&mut Stretch)) -> World3 {
        let mut st = Stretch::default();
        st.ground.push((cuboid(vec3(-50.0, -1.0, -50.0), vec3(200.0, 0.0, 50.0), WHITE), Skin::Grass));
        fill(&mut st);
        World3::new(Box::new(Flat { stretch: Some(st) }), Character::Sonic, 0.0)
    }

    fn forward() -> Input {
        Input { stick: vec2(0.0, 1.0), ..Input::default() }
    }

    fn run(w: &mut World3, input: Input, frames: usize) {
        for _ in 0..frames {
            w.step(input);
        }
    }

    #[test]
    fn rings_are_picked_up_and_panels_and_springs_send_him_off() {
        let mut w = world(|st| {
            st.rings.extend((0..5).map(|k| vec3(4.0 + k as f32 * 2.0, 1.0, 0.0)));
            st.rings.push(vec3(8.0, 1.0, 20.0));
            st.panels.push(Panel { at: vec3(16.0, 0.0, 0.0), dir: Vec3::X, up: Vec3::Y, half: 3.0 });
            st.springs.push(Spring { at: vec3(40.0, 0.0, 0.0), up: Vec3::Y, power: 10.0, red: false, squash: 0.0 });
        });
        run(&mut w, forward(), 150);
        assert_eq!(w.ring_count, 5, "the rings on his way, not the one aside");
        assert!(w.noises.contains(&Noise::Ring) && w.score == 50);
        // The panel: off at speed.
        while w.runner.pos.x < 18.0 {
            w.step(forward());
        }
        assert!(w.runner.speed() >= 12.0 - 0.1 && w.noises.contains(&Noise::Dash), "dashed: {}", w.runner.speed());
        // The spring: up he goes, keeping his speed along.
        let mut top: f32 = 0.0;
        for _ in 0..200 {
            w.step(forward());
            top = top.max(w.runner.pos.y);
        }
        assert!(w.noises.contains(&Noise::Spring) && top > 6.0, "sprung to {top} m");
        assert!(w.runner.pos.x > 60.0);
    }

    #[test]
    fn only_what_is_in_view_is_drawn() {
        // As a Camera3D at the origin looking along +x makes it.
        let m = Mat4::perspective_rh_gl(1.0, 1.5, 0.1, 500.0) * Mat4::look_at_rh(Vec3::ZERO, Vec3::X, Vec3::Y);
        let v = Frustum::of(m);
        assert!(v.sees(vec3(20.0, 0.0, 0.0), 1.0), "ahead");
        assert!(!v.sees(vec3(-20.0, 0.0, 0.0), 1.0), "behind");
        assert!(!v.sees(vec3(5.0, 0.0, 60.0), 1.0), "far to the side");
        assert!(v.sees(vec3(5.0, 0.0, 60.0), 60.0), "big enough to reach into view");
        assert!(!v.sees(vec3(800.0, 0.0, 0.0), 1.0), "beyond the far end");
        let mut s = Shape::default();
        for p in [vec3(-1.0, 0.0, 0.0), vec3(3.0, 0.0, 0.0), vec3(1.0, 2.0, 0.0)] {
            s.vertex(p, Vec3::Y, Vec2::ZERO, WHITE);
        }
        s.tri(0, 1, 2);
        let (c, r) = ball(&s.meshes(None)[0]);
        assert!((c - vec3(1.0, 1.0, 0.0)).length() < 1e-5 && (r - 5f32.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn a_panel_reaches_right_across_and_no_further() {
        let p = Panel { at: Vec3::ZERO, dir: Vec3::X, up: Vec3::Y, half: 5.0 };
        for z in [-4.9f32, -2.0, 0.0, 1.1, 3.3, 4.9] {
            assert!(p.under(vec3(0.2, 0.76, z)), "on it at {z}");
        }
        assert!(!p.under(vec3(0.0, 0.76, 5.3)) && !p.under(vec3(2.0, 0.76, 0.0)) && !p.under(vec3(0.0, 3.0, 0.0)));
        assert_eq!(p.plates().count(), 6);
    }

    #[test]
    fn a_badnik_hurts_scatters_his_rings_and_bursts_when_he_is_a_ball() {
        let crawler = |x: f32| Badnik {
            kind: BadnikKind::Crawler,
            at: vec3(x, 0.0, 0.0),
            home: vec3(x, 0.0, 0.0),
            dir: Vec3::ZERO,
            t: 0.0,
        };
        // Running into one with rings: they scatter, he is thrown back, unhurt for a while.
        let mut w = world(|st| {
            st.rings.extend((0..3).map(|k| vec3(3.0 + k as f32 * 1.5, 1.0, 0.0)));
            st.badniks.push(crawler(14.0));
        });
        while !w.noises.contains(&Noise::Scatter) && w.frames < 400 {
            w.step(forward());
        }
        assert!(w.noises.contains(&Noise::Scatter), "hit");
        assert!(w.ring_count == 0 && w.spilled.len() == 3 && w.invincible > 0 && w.runner.hurt);
        assert_eq!(w.badniks.len(), 1, "it is still there");
        // The rings bounce about and can be caught again.
        run(&mut w, Input::default(), 80);
        assert!(
            w.spilled.iter().all(|s| s.at.y > -0.1),
            "they stay on the ground: {:?}",
            w.spilled.iter().map(|s| s.at.y).collect::<Vec<_>>()
        );
        // Rolling into one bursts it.
        let mut w = world(|st| st.badniks.push(crawler(30.0)));
        while w.runner.pos.x < 12.0 {
            w.step(forward());
        }
        w.step(Input { action: true, action_pressed: true, ..forward() });
        assert!(w.runner.rolling);
        run(&mut w, forward(), 150);
        assert!(w.badniks.is_empty() && w.score == 100 && w.noises.contains(&Noise::Pop));
        // With no rings, a hit in the zone sends him back to the start.
        let mut w = world(|st| st.badniks.push(crawler(14.0)));
        run(&mut w, forward(), 200);
        assert!(w.noises.contains(&Noise::Hurt) && !w.over && w.runner.pos.x < 14.0);
    }

    #[test]
    fn a_press_between_two_steps_is_not_lost() {
        // At 144 frames a second more than half the frames have no step.
        let mut w = world(|_| {});
        let dt = 1.0 / 144.0;
        for press in 0..12 {
            for _ in 0..200 {
                w.update(dt, Input::default());
            }
            assert!(w.runner.grounded);
            for _ in 0..press % 5 {
                w.update(dt, Input::default());
            }
            w.noises.clear();
            w.update(dt, Input { jump: true, jump_pressed: true, ..Input::default() });
            for _ in 0..3 {
                w.update(dt, Input { jump: true, ..Input::default() });
            }
            assert!(w.noises.contains(&Noise::Jump), "press {press} was lost");
            // And it counts once.
            let jumps = w.noises.iter().filter(|n| **n == Noise::Jump).count();
            assert_eq!(jumps, 1);
        }
    }

    #[test]
    fn he_leaves_and_comes_back_and_the_camera_flies_meanwhile() {
        let mut w = world(|_| {});
        run(&mut w, forward(), 60);
        w.step(Input { join: true, ..Input::default() });
        assert!(!w.him);
        // Flying ahead for a second, down as far as the floor lets it.
        let (at, him) = (w.free.at, w.runner.pos);
        run(&mut w, forward(), 60);
        assert!((w.free.at - at).length() > 5.0 && w.runner.pos == him, "it flies, he does not run");
        run(&mut w, Input { rise: -1.0, ..Input::default() }, 240);
        assert!((0.2..1.5).contains(&w.free.at.y), "over the floor: {}", w.free.at.y);
        w.step(Input { join: true, ..Input::default() });
        assert!(w.him && (w.runner.pos - w.free.at).length() < 16.0);
        run(&mut w, Input::default(), 60);
        assert!(w.runner.grounded && (w.runner.pos.y - 0.76).abs() < 0.1, "on the ground: {}", w.runner.pos.y);
    }

    #[test]
    fn things_dropped_fall_and_a_blast_throws_them() {
        let put = Put { stuff: Stuff::Crate, at: vec3(3.0, 0.5, 0.0), turn: 0.0, size: 1.0 };
        let mut w = world(|st| st.things.push(put));
        w.step(Input { spawn: true, ..Input::default() });
        assert_eq!(w.things.len(), 2);
        run(&mut w, Input::default(), 120);
        let resting: Vec<f32> = w.things.iter().map(|t| w.phys.pose(t.body).unwrap().0.y).collect();
        assert!(resting.iter().all(|y| (0.0..2.0).contains(y)), "at rest on the floor: {resting:?}");
        w.step(Input { blast: true, ..Input::default() });
        run(&mut w, Input::default(), 10);
        let (at, _) = w.phys.pose(w.things[0].body).unwrap();
        assert!(at.x > 3.2 || at.y > 0.8, "thrown: {at:?}");
        assert!(w.noises.contains(&Noise::Boom));
    }
}

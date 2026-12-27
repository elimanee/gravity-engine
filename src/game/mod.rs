//! Sonic's game mode: badniks (a crawler, a flying shooter, a crab, a
//! leaping fish, a diving gull, a spiny puffer), spikes, item monitors,
//! star posts, the goal signpost and two bosses; rings scattered when
//! hurt, lives, score and time, air underwater (bubbles from vents), the
//! giant ring to a special stage, Super Sonic, the end-of-act tally, and
//! on Halloween Sonic.exe hunting the player through the act.
//!
//! A level's contents are a [`LevelSpec`] saved in scene files. At play
//! time they become a [`Game`], updated after Sonic each frame; what it
//! wants heard or seen comes back as [`Effect`]s.

pub mod art;
pub mod sprites;
pub mod things;

use crate::config::PPM;
use crate::physics::{to_phys, to_screen, PhysWorld};
use crate::sonic::{Ground, Sonic, FPS, SCALE};
use macroquad::prelude::{vec2, Vec2};
use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};

/// Guide pixels per frame → world pixels per second.
const SPEED: f32 = SCALE * FPS;
/// Seconds of safety after a hit.
const HURT_TIME: f32 = 2.0;
/// How long invincibility and speed shoes last (s).
const POWER_TIME: f32 = 20.0;
/// Scattered rings: when they can be caught again and when they vanish (s).
const RING_CATCHABLE: f32 = 64.0 / 60.0;
const RING_LIFE: f32 = 256.0 / 60.0;
/// Pauses before respawning, before the tally, and on Game Over (s).
const DEATH_TIME: f32 = 2.5;
const CLEAR_DELAY: f32 = 1.5;
const GAME_OVER_TIME: f32 = 4.0;
/// Lives at the start.
pub const LIVES: u32 = 3;
/// Boss hits.
const BOSS_HP: u32 = 8;
/// Seconds of air underwater; the chimes before it runs out, and when the
/// countdown (and its music) starts.
pub const AIR: f32 = 30.0;
const AIR_WARNINGS: [f32; 3] = [25.0, 20.0, 15.0];
pub const DROWNING: f32 = 12.0;
/// A vent lets out a bubble big enough to breathe this often (s).
const VENT_EVERY: f32 = 4.5;
/// Rings needed at the goal for the giant ring (and to turn super).
pub const SPECIAL_RINGS: u32 = 50;
/// The anchor's radius (world px).
pub const ANCHOR_R: f32 = 22.0;
/// The hunter (Sonic.exe): seconds before he first shows, his speed (world
/// px/s, a little more each minute), how far behind he comes back, how far
/// ahead the player may get before he closes in again, how long he keeps
/// away after catching the player, and his size.
const HUNT_DELAY: f32 = 4.0;
const HUNT_SPEED: f32 = 330.0;
const HUNT_SPEED_UP: f32 = 40.0;
const HUNT_BEHIND: f32 = 520.0;
const HUNT_LEAD: f32 = 1100.0;
const HUNT_REST: f32 = 3.0;
/// He stays this long laughing where he caught the player (s).
pub const HUNT_LAUGH: f32 = 1.2;
pub const HUNTER_R: f32 = 24.0;
/// A gull rests this long between swoops and hovers this long before one (s).
const GULL_REST: f32 = 3.0;
const GULL_WARN: f32 = 0.5;
/// Sizes (world px): monitor and spikes boxes, ring and boss radii.
pub const MONITOR: Vec2 = Vec2::new(45.0, 48.0);
pub const SPIKES: Vec2 = Vec2::new(48.0, 24.0);
const RING_R: f32 = 10.0;
pub const BOSS_R: f32 = 36.0;
/// Half the width of the boss's arena, where the view stays put (px).
pub const ARENA_HALF: f32 = 480.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EnemyKind {
    /// Rolls along the ground, turning at edges and walls.
    #[default]
    Crawler,
    /// Flies to and fro and shoots at Sonic.
    Flyer,
    /// Walks slowly and lobs two shots.
    Crab,
    /// Leaps out of the water (or a pit) and falls back, over and over.
    Fish,
    /// Glides high up and swoops down at Sonic when he passes under it.
    Gull,
    /// Floats in place and bristles with spikes now and then: only safe
    /// to hit while they are in.
    Puffer,
}

impl EnemyKind {
    pub const ALL: &'static [EnemyKind] =
        &[EnemyKind::Crawler, EnemyKind::Flyer, EnemyKind::Crab, EnemyKind::Fish, EnemyKind::Gull, EnemyKind::Puffer];

    pub fn label(self) -> &'static str {
        match self {
            EnemyKind::Crawler => "Crawler",
            EnemyKind::Flyer => "Flyer",
            EnemyKind::Crab => "Crab",
            EnemyKind::Fish => "Fish",
            EnemyKind::Gull => "Gull",
            EnemyKind::Puffer => "Puffer",
        }
    }

    /// Half size of its hit box (world px).
    fn half(self) -> Vec2 {
        match self {
            EnemyKind::Crawler => vec2(20.0, 16.0),
            EnemyKind::Flyer => vec2(22.0, 13.0),
            EnemyKind::Crab => vec2(24.0, 16.0),
            EnemyKind::Fish => vec2(14.0, 18.0),
            EnemyKind::Gull => vec2(22.0, 12.0),
            EnemyKind::Puffer => vec2(17.0, 17.0),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BossKind {
    /// Flies to and fro over its arena, dropping bombs.
    #[default]
    Bomber,
    /// A flying crane with an anchor swinging under it; now and then it
    /// slams the anchor down and shock waves run along the ground.
    Anchor,
}

impl BossKind {
    pub const ALL: &'static [BossKind] = &[BossKind::Bomber, BossKind::Anchor];
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MonitorKind {
    #[default]
    Rings,
    Shield,
    Invincible,
    Shoes,
    Life,
}

#[allow(dead_code)]
impl MonitorKind {
    pub const ALL: &'static [MonitorKind] =
        &[MonitorKind::Rings, MonitorKind::Shield, MonitorKind::Invincible, MonitorKind::Shoes, MonitorKind::Life];

    pub fn label(self) -> &'static str {
        match self {
            MonitorKind::Rings => "10 rings",
            MonitorKind::Shield => "Shield",
            MonitorKind::Invincible => "Invincible",
            MonitorKind::Shoes => "Speed shoes",
            MonitorKind::Life => "1-up",
        }
    }
}

/// Something placed in a level, at a point in metres.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub at: [f32; 2],
}

/// What makes a scene a level (saved in scene files). Points in metres.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct LevelSpec {
    pub name: String,
    pub enemies: Vec<Placed<EnemyKind>>,
    pub monitors: Vec<Placed<MonitorKind>>,
    pub spikes: Vec<[f32; 2]>,
    pub posts: Vec<[f32; 2]>,
    pub goal: Option<[f32; 2]>,
    pub boss: Option<[f32; 2]>,
    pub boss_kind: BossKind,
    /// Air bubble vents on the floor of the water.
    pub vents: Vec<[f32; 2]>,
    /// Sonic.exe hunts the player (the Halloween act).
    pub hunter: bool,
    /// Jack-o'-lanterns (lit at night).
    pub pumpkins: Vec<[f32; 2]>,
    /// The zone's gimmicks: bridges, swinging platforms (where they hang
    /// from), crumbling ledges, breakable walls and rocks (where they
    /// stand), and logs with spikes going round them.
    pub bridges: Vec<things::Span>,
    pub swings: Vec<[f32; 2]>,
    pub ledges: Vec<things::Span>,
    pub walls: Vec<[f32; 2]>,
    pub spike_logs: Vec<things::Span>,
    pub rocks: Vec<[f32; 2]>,
}

impl LevelSpec {
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.enemies.is_empty()
            && self.monitors.is_empty()
            && self.spikes.is_empty()
            && self.posts.is_empty()
            && self.goal.is_none()
            && self.boss.is_none()
            && self.vents.is_empty()
            && !self.hunter
            && self.pumpkins.is_empty()
            && self.bridges.is_empty()
            && self.swings.is_empty()
            && self.ledges.is_empty()
            && self.walls.is_empty()
            && self.spike_logs.is_empty()
            && self.rocks.is_empty()
    }
}

fn px(at: [f32; 2]) -> Vec2 {
    to_screen(at[0], at[1])
}

pub struct Enemy {
    pub kind: EnemyKind,
    pub pos: Vec2,
    vel: Vec2,
    /// Facing / walking direction (±1).
    pub dir: f32,
    /// Its own clock, and where it started (flyers patrol around it).
    pub timer: f32,
    home: Vec2,
    /// Stopped to shoot (a gull: swooping; a puffer: spikes out).
    pub firing: bool,
}

impl Enemy {
    /// Half size of its hit box now (world px).
    pub fn half(&self) -> Vec2 {
        match self.kind {
            EnemyKind::Puffer if self.firing => vec2(25.0, 25.0),
            k => k.half(),
        }
    }

    /// Hurts whoever touches it, even curled up.
    pub fn spiky(&self) -> bool {
        self.kind == EnemyKind::Puffer && self.firing
    }
}

pub struct Shot {
    pub pos: Vec2,
    vel: Vec2,
    life: f32,
    falls: bool,
    /// A shock wave running along the ground.
    pub wave: bool,
}

/// Something the character threw (a move of theirs): it breaks the first
/// badnik it meets.
pub struct Thrown {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
}

/// Air bubbles: small ones rise all the time, big ones can be breathed.
pub struct Vent {
    pub pos: Vec2,
    next: f32,
}

pub struct Bubble {
    pub pos: Vec2,
    pub age: f32,
    pub big: bool,
    seed: f32,
}

impl Bubble {
    /// Radius (world px): big ones grow as they rise.
    pub fn radius(&self) -> f32 {
        if self.big {
            (6.0 + self.age * 20.0).min(18.0)
        } else {
            3.0
        }
    }
}

pub struct Monitor {
    pub kind: MonitorKind,
    pub pos: Vec2,
    body: Option<RigidBodyHandle>,
    pub collider: Option<ColliderHandle>,
    /// Seconds since it was broken (the icon floats up).
    pub broken: Option<f32>,
}

pub struct Spike {
    pub pos: Vec2,
    body: RigidBodyHandle,
    pub collider: ColliderHandle,
}

pub struct Post {
    pub pos: Vec2,
    pub lit: Option<f32>,
}

pub struct LostRing {
    pub pos: Vec2,
    vel: Vec2,
    pub age: f32,
}

pub struct Boss {
    pub kind: BossKind,
    pub pos: Vec2,
    home: Vec2,
    pub hp: u32,
    /// Seconds of flashing after a hit (it cannot be hit meanwhile).
    pub flash: f32,
    pub t: f32,
    dir: f32,
    bomb: f32,
    /// Seconds since it was beaten.
    pub beaten: Option<f32>,
    /// Sonic has entered its arena: he cannot leave until it falls.
    pub locked: bool,
    /// The crane's anchor (world px), the clock of its swing, the time
    /// into a slam, and the arena's floor under it.
    pub anchor: Vec2,
    swing: f32,
    pub slam: Option<f32>,
    floor: Option<f32>,
}

/// Sonic.exe, hunting the player: he appears behind, flies after him
/// through everything, a little slower than a run; touching the player
/// hurts, then he laughs, vanishes, and comes back from behind.
pub struct Hunter {
    pub pos: Vec2,
    pub facing: f32,
    /// Seconds until he (re)appears (he is not there meanwhile).
    pub away: f32,
    /// Seconds since he appeared, and since he caught the player.
    pub shown: f32,
    pub laughed: Option<f32>,
    /// Seconds of hunting (he speeds up).
    hunting: f32,
}

impl Hunter {
    /// He is there to see (and to touch).
    pub fn present(&self) -> bool {
        self.away <= 0.0
    }
}

/// The end-of-act tally: bonuses counted into the score.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tally {
    pub t: f32,
    pub time_bonus: u32,
    pub ring_bonus: u32,
}

impl Tally {
    pub fn done(&self) -> bool {
        self.time_bonus == 0 && self.ring_bonus == 0 && self.t > 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Playing,
    Dying(f32),
    Cleared(Tally),
    Over(f32),
}

/// Things for the app to show or play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    EnemyDown {
        at: Vec2,
        score: u32,
    },
    Hurt(Vec2),
    RingsLost(Vec2),
    RingCaught(Vec2),
    ShieldLost(Vec2),
    Died(Vec2),
    Monitor(MonitorKind, Vec2),
    ExtraLife,
    Post(Vec2),
    Goal(Vec2),
    /// The tally has counted the bonuses into the score.
    Tallied,
    Cleared,
    Shot(Vec2),
    BombBlast(Vec2),
    BossHit(Vec2),
    BossBeaten(Vec2),
    Explosion(Vec2),
    Respawned(Vec2),
    /// A gull about to swoop.
    Swoop(Vec2),
    /// Air running out: a chime, then the countdown's music.
    AirWarning(Vec2),
    Drowning,
    /// A breath of air (a bubble, or the surface) after the countdown began
    /// or from a bubble.
    Breathe(Vec2),
    /// Out of rings: no longer super.
    SuperEnd(Vec2),
    /// A ledge began to crumble, a breakable wall was broken.
    Crumble(Vec2),
    WallBroken(Vec2),
    /// Sonic.exe appeared (static), and caught the player (his laugh).
    HunterAppears(Vec2),
    HunterCaught(Vec2),
    /// The giant ring opened at the goal.
    GiantRing(Vec2),
    /// Something thrown hit this monitor (to be broken, by whoever has the
    /// physics world).
    MonitorShot(ColliderHandle),
    GameOver,
    /// Start the level again (after Game Over).
    Restart,
}

/// Does this collider count as ground for badniks and scattered rings?
pub type Solid<'a> = &'a dyn Fn(ColliderHandle) -> bool;

/// Distance (world px) to what a ray from `from` along `dir` meets.
fn ray(world: &PhysWorld, solid: Solid, from: Vec2, dir: Vec2, len: f32) -> Option<f32> {
    let pred = |h: ColliderHandle, _: &Collider| solid(h);
    let filter = QueryFilter::default().exclude_sensors().predicate(&pred);
    let (x, y) = to_phys(from.x, from.y);
    world.cast_ray(Point::new(x, y), vector![dir.x, -dir.y], len / PPM, filter).map(|(_, toi, _)| toi * PPM)
}

fn overlap(a: Vec2, ha: Vec2, b: Vec2, hb: Vec2) -> bool {
    (a.x - b.x).abs() < ha.x + hb.x && (a.y - b.y).abs() < ha.y + hb.y
}

/// Time bonus of the Mega Drive games.
pub fn time_bonus(secs: f32) -> u32 {
    match secs {
        s if s < 30.0 => 50_000,
        s if s < 45.0 => 10_000,
        s if s < 60.0 => 5_000,
        s if s < 90.0 => 4_000,
        s if s < 120.0 => 3_000,
        s if s < 180.0 => 2_000,
        s if s < 240.0 => 1_000,
        s if s < 300.0 => 500,
        _ => 0,
    }
}

/// Score for the n-th badnik destroyed in one go (without landing).
fn chain_score(n: u32) -> u32 {
    match n {
        0 => 100,
        1 => 200,
        2 => 500,
        3..=14 => 1_000,
        _ => 10_000,
    }
}

fn fixed_box(world: &mut PhysWorld, centre: Vec2, size: Vec2) -> (RigidBodyHandle, ColliderHandle) {
    let (x, y) = to_phys(centre.x, centre.y);
    let body = world.bodies.insert(RigidBodyBuilder::fixed().translation(vector![x, y]));
    let col = ColliderBuilder::cuboid(size.x / 2.0 / PPM, size.y / 2.0 / PPM).friction(0.6);
    let collider = world.colliders.insert_with_parent(col, body, &mut world.bodies);
    (body, collider)
}

pub struct Game {
    pub spec: LevelSpec,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub thrown: Vec<Thrown>,
    pub monitors: Vec<Monitor>,
    pub spikes: Vec<Spike>,
    pub posts: Vec<Post>,
    pub lost: Vec<LostRing>,
    pub goal: Option<Vec2>,
    /// Seconds since Sonic ran past the goal.
    pub goal_passed: Option<f32>,
    pub boss: Option<Boss>,
    pub score: u32,
    pub lives: u32,
    pub time: f32,
    pub rings: u32,
    /// Rings already turned into extra lives (every 100).
    ring_lives: u32,
    pub invulnerable: f32,
    pub shield: bool,
    pub invincible: f32,
    pub shoes: f32,
    /// Where (and when) he comes back after losing a life.
    checkpoint: Option<(Vec2, f32)>,
    start: Vec2,
    pub phase: Phase,
    chain: u32,
    /// An endless run: no lives, the run ends at the first death.
    pub endless: bool,
    pub vents: Vec<Vent>,
    pub bubbles: Vec<Bubble>,
    /// The water's surface (world px), set by the app before each update.
    pub water: Option<f32>,
    /// Seconds of air left (full out of the water).
    pub air: f32,
    /// Chaos emeralds still to find: passing the goal with 50 rings opens
    /// a giant ring to a special stage. All seven: 50 rings and jumping
    /// again in the air turn him super.
    pub emeralds_missing: bool,
    pub emeralds_all: bool,
    pub giant_ring: bool,
    /// Seconds until a super form uses up its next ring.
    super_drain: f32,
    pub hunter: Option<Hunter>,
    pub pumpkins: Vec<Vec2>,
    pub things: things::Things,
}

impl Game {
    /// Set a level up in `world`; Sonic starts at `start` (world px).
    pub fn new(spec: &LevelSpec, world: &mut PhysWorld, start: Vec2) -> Self {
        let mut g = Game {
            spec: spec.clone(),
            enemies: vec![],
            shots: vec![],
            thrown: vec![],
            monitors: vec![],
            spikes: vec![],
            posts: spec.posts.iter().map(|&p| Post { pos: px(p), lit: None }).collect(),
            lost: vec![],
            goal: spec.goal.map(px),
            goal_passed: None,
            boss: spec.boss.map(px).map(|p| Boss {
                kind: spec.boss_kind,
                pos: p,
                home: p,
                hp: BOSS_HP,
                flash: 0.0,
                t: 0.0,
                dir: 1.0,
                bomb: if spec.boss_kind == BossKind::Anchor { 4.0 } else { 2.0 },
                beaten: None,
                locked: false,
                anchor: p,
                swing: 0.0,
                slam: None,
                floor: None,
            }),
            score: 0,
            lives: LIVES,
            time: 0.0,
            rings: 0,
            ring_lives: 0,
            invulnerable: 0.0,
            shield: false,
            invincible: 0.0,
            shoes: 0.0,
            checkpoint: None,
            start,
            phase: Phase::Playing,
            chain: 0,
            endless: false,
            vents: spec.vents.iter().map(|&v| Vent { pos: px(v), next: 1.0 }).collect(),
            bubbles: vec![],
            water: None,
            air: AIR,
            emeralds_missing: false,
            emeralds_all: false,
            giant_ring: false,
            super_drain: 1.0,
            hunter: spec.hunter.then_some(Hunter {
                pos: start,
                facing: 1.0,
                away: HUNT_DELAY,
                shown: 0.0,
                laughed: None,
                hunting: 0.0,
            }),
            pumpkins: spec.pumpkins.iter().map(|&p| px(p)).collect(),
            things: things::Things::new(spec, world),
        };
        // With a boss, the goal only shows once it is beaten.
        if g.boss.is_some() {
            g.goal = None;
        }
        for e in &spec.enemies {
            g.add_enemy(e.kind, px(e.at));
        }
        for m in &spec.monitors {
            g.add_monitor(world, m.kind, px(m.at));
        }
        for &s in &spec.spikes {
            g.add_spikes(world, px(s));
        }
        g
    }

    pub fn add_enemy(&mut self, kind: EnemyKind, at: Vec2) {
        let dir = -1.0;
        // Fish side by side leap one after the other.
        let timer = if kind == EnemyKind::Fish { (at.x / 173.0).fract().abs() * 1.2 } else { 0.0 };
        self.enemies.push(Enemy { kind, pos: at, vel: Vec2::ZERO, dir, timer, home: at, firing: false });
    }

    pub fn add_monitor(&mut self, world: &mut PhysWorld, kind: MonitorKind, at: Vec2) {
        let (body, collider) = fixed_box(world, at, MONITOR);
        self.monitors.push(Monitor { kind, pos: at, body: Some(body), collider: Some(collider), broken: None });
    }

    pub fn add_spikes(&mut self, world: &mut PhysWorld, at: Vec2) {
        let (body, collider) = fixed_box(world, at, SPIKES);
        self.spikes.push(Spike { pos: at, body, collider });
    }

    /// Take the level's bodies out of the world.
    pub fn remove(&self, world: &mut PhysWorld) {
        self.things.remove(world);
        for m in &self.monitors {
            if let Some(b) = m.body {
                world.remove_body(b);
            }
        }
        for s in &self.spikes {
            world.remove_body(s.body);
        }
    }

    /// The gimmicks of `spec` too (an endless run's stretch, as it is made).
    pub fn add_things(&mut self, world: &mut PhysWorld, spec: &LevelSpec) {
        self.things.add(spec, world);
    }

    /// Forget what lies far behind `x` (endless runs).
    #[allow(dead_code)]
    pub fn forget_before(&mut self, world: &mut PhysWorld, x: f32) {
        self.things.forget_before(world, x);
        self.enemies.retain(|e| e.pos.x > x);
        self.shots.retain(|s| s.pos.x > x);
        self.vents.retain(|v| v.pos.x > x);
        self.bubbles.retain(|b| b.pos.x > x);
        self.lost.retain(|r| r.pos.x > x);
        self.posts.retain(|p| p.pos.x > x);
        let (old, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.monitors).into_iter().partition(|m| m.pos.x < x);
        for m in old {
            if let Some(b) = m.body {
                world.remove_body(b);
            }
        }
        self.monitors = keep;
        let (old, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.spikes).into_iter().partition(|s| s.pos.x < x);
        for s in old {
            world.remove_body(s.body);
        }
        self.spikes = keep;
    }

    /// Everything moved by `-d` px (the world's origin moved by `d`).
    pub fn shift(&mut self, d: Vec2) {
        for e in &mut self.enemies {
            e.pos -= d;
            e.home -= d;
        }
        for s in &mut self.shots {
            s.pos -= d;
        }
        for s in &mut self.thrown {
            s.pos -= d;
        }
        for m in &mut self.monitors {
            m.pos -= d;
        }
        for s in &mut self.spikes {
            s.pos -= d;
        }
        for p in &mut self.posts {
            p.pos -= d;
        }
        for r in &mut self.lost {
            r.pos -= d;
        }
        for v in &mut self.vents {
            v.pos -= d;
        }
        for b in &mut self.bubbles {
            b.pos -= d;
        }
        for p in &mut self.pumpkins {
            *p -= d;
        }
        if let Some(h) = &mut self.hunter {
            h.pos -= d;
        }
        self.things.shift(d);
        if let Some(g) = &mut self.goal {
            *g -= d;
        }
        if let Some(b) = &mut self.boss {
            b.pos -= d;
            b.home -= d;
            b.anchor -= d;
            if let Some(y) = &mut b.floor {
                *y -= d.y;
            }
        }
        if let Some((p, _)) = &mut self.checkpoint {
            *p -= d;
        }
        self.start -= d;
    }

    /// The level's own colliders, as ground for Sonic.
    pub fn grounds(&self) -> Vec<(ColliderHandle, Ground)> {
        let monitors = self
            .monitors
            .iter()
            .filter_map(|m| m.collider)
            .map(|c| (c, Ground { breakable: true, friction: 0.6, ..Ground::default() }));
        let spikes = self.spikes.iter().map(|s| (s.collider, Ground { friction: 0.6, ..Ground::default() }));
        monitors.chain(spikes).chain(self.things.grounds()).collect()
    }

    /// The gimmicks move (before the physics step): bridges dip, platforms
    /// swing, ledges crumble.
    pub fn step_things(&mut self, world: &mut PhysWorld, sonic: &Sonic, dt: f32) -> Vec<Effect> {
        self.things.step(world, sonic, dt).into_iter().map(Effect::Crumble).collect()
    }

    /// The breakable wall `collider` broken (Sonic rolled into it).
    pub fn break_wall(&mut self, world: &mut PhysWorld, collider: ColliderHandle) -> Vec<Effect> {
        self.things.break_wall(world, collider).map(Effect::WallBroken).into_iter().collect()
    }

    /// The boss's arena (left, right world x) while Sonic is shut in it.
    pub fn arena(&self) -> Option<(f32, f32)> {
        let b = self.boss.as_ref().filter(|b| b.locked && b.beaten.is_none())?;
        Some((b.home.x - ARENA_HALF, b.home.x + ARENA_HALF))
    }

    /// Sonic is out of control (dying, past the goal, tallying).
    pub fn locks_input(&self) -> bool {
        self.phase != Phase::Playing || self.goal_passed.is_some()
    }

    /// Invulnerable after a hit: he blinks.
    pub fn blinking(&self, t: f32) -> bool {
        self.invulnerable > 0.0 && (t * 20.0) as i32 % 2 == 0
    }

    fn attacking(&self, sonic: &Sonic) -> bool {
        sonic.attacking() || self.sturdy(sonic)
    }

    /// Nothing hurts him (invincible, super, or in an insta-shield's flash).
    fn sturdy(&self, sonic: &Sonic) -> bool {
        self.invincible > 0.0 || sonic.super_form || sonic.shielded()
    }

    /// Seconds of air left while the countdown shows (5 … 0 over his head).
    pub fn countdown(&self) -> Option<u32> {
        (self.air < DROWNING && self.phase == Phase::Playing).then(|| (self.air / 2.0).floor().max(0.0) as u32)
    }

    /// Rings caught (outside the game's own scattered ones).
    pub fn add_rings(&mut self, n: u32) -> Vec<Effect> {
        self.rings += n;
        let mut out = vec![];
        while self.rings / 100 > self.ring_lives {
            self.ring_lives += 1;
            self.lives += 1;
            out.push(Effect::ExtraLife);
        }
        out
    }

    /// A broken monitor (Sonic's `Break` event on `collider`); its item.
    pub fn break_monitor(&mut self, world: &mut PhysWorld, collider: ColliderHandle, sonic: &mut Sonic) -> Vec<Effect> {
        let out = self.open_monitor(world, collider);
        if !out.is_empty() {
            sonic.rebound();
        }
        out
    }

    /// A monitor broken (by Sonic, or by something he threw); its item.
    pub fn open_monitor(&mut self, world: &mut PhysWorld, collider: ColliderHandle) -> Vec<Effect> {
        let Some(i) = self.monitors.iter().position(|m| m.collider == Some(collider)) else { return vec![] };
        let m = &mut self.monitors[i];
        if let Some(b) = m.body.take() {
            world.remove_body(b);
        }
        m.collider = None;
        m.broken = Some(0.0);
        let (kind, at) = (m.kind, m.pos);
        self.score += 10;
        let mut out = vec![Effect::Monitor(kind, at)];
        match kind {
            MonitorKind::Rings => out.extend(self.add_rings(10)),
            MonitorKind::Shield => self.shield = true,
            MonitorKind::Invincible => self.invincible = POWER_TIME,
            MonitorKind::Shoes => self.shoes = POWER_TIME,
            MonitorKind::Life => {
                self.lives += 1;
                out.push(Effect::ExtraLife);
            }
        }
        out
    }

    /// A stomp landing at `at` (the feet, world px): the badniks on the
    /// ground close by (not a puffer with its spikes out) are broken.
    pub fn shock(&mut self, at: Vec2, reach: f32) -> Vec<Effect> {
        let mut out = vec![];
        let mut i = 0;
        while i < self.enemies.len() {
            let e = &self.enemies[i];
            let near = (e.pos.x - at.x).abs() < reach && (e.pos.y + e.half().y - at.y).abs() < 24.0;
            if near && !e.spiky() {
                let e = self.enemies.remove(i);
                let score = chain_score(self.chain);
                self.chain += 1;
                self.score += score;
                out.push(Effect::EnemyDown { at: e.pos, score });
            } else {
                i += 1;
            }
        }
        out
    }

    /// Throw something from `from` (world px) at `vel` (px a second).
    pub fn throw(&mut self, from: Vec2, vel: Vec2) {
        self.thrown.push(Thrown { pos: from, vel, life: 1.4 });
        if self.thrown.len() > 12 {
            self.thrown.remove(0);
        }
    }

    /// What a homing attack can go for: badniks, and monitors not opened.
    pub fn targets(&self) -> Vec<Vec2> {
        let enemies = self.enemies.iter().map(|e| e.pos);
        enemies.chain(self.monitors.iter().filter(|m| m.broken.is_none()).map(|m| m.pos)).collect()
    }

    /// Is `collider` one of this level's monitors?
    pub fn is_monitor(&self, collider: ColliderHandle) -> bool {
        self.monitors.iter().any(|m| m.collider == Some(collider))
    }

    /// A monitor not opened yet stands right in front of someone at `pos`.
    pub fn at_monitor(&self, pos: Vec2) -> bool {
        self.monitors
            .iter()
            .any(|m| m.collider.is_some() && (m.pos.x - pos.x).abs() < 60.0 && (m.pos.y - pos.y).abs() < 60.0)
    }

    /// Sonic got hit by something at `from` (world px).
    pub fn hurt(&mut self, sonic: &mut Sonic, from: Vec2, out: &mut Vec<Effect>) {
        if self.invulnerable > 0.0 || self.sturdy(sonic) || sonic.dead || self.phase != Phase::Playing {
            return;
        }
        if self.shield {
            self.shield = false;
            out.push(Effect::ShieldLost(sonic.pos));
        } else if self.rings > 0 {
            self.scatter(sonic.pos);
            out.push(Effect::RingsLost(sonic.pos));
        } else {
            self.die(sonic, out);
            return;
        }
        sonic.knock(from.x);
        self.invulnerable = HURT_TIME;
        out.push(Effect::Hurt(sonic.pos));
    }

    /// The rings fly out in two circles, as in the games.
    fn scatter(&mut self, at: Vec2) {
        let n = self.rings.min(32);
        self.rings = 0;
        let mut angle = 101.25f32.to_radians();
        let mut speed = 4.0;
        let mut flip = false;
        for i in 0..n {
            if i == 16 {
                speed = 2.0;
                angle = 101.25f32.to_radians();
            }
            let mut v = vec2(angle.cos() * speed, -angle.sin() * speed);
            if flip {
                v.x = -v.x;
                angle += 22.5f32.to_radians();
            }
            flip = !flip;
            self.lost.push(LostRing { pos: at, vel: v * SPEED, age: 0.0 });
        }
    }

    fn die(&mut self, sonic: &mut Sonic, out: &mut Vec<Effect>) {
        if sonic.dead {
            return;
        }
        sonic.die();
        self.shield = false;
        self.invincible = 0.0;
        self.shoes = 0.0;
        sonic.shoes = false;
        sonic.super_form = false;
        self.phase = Phase::Dying(0.0);
        out.push(Effect::Died(sonic.pos));
    }

    /// Advance by `dt` s, after Sonic has moved. `fall_y`: below this
    /// (world px) he has fallen out of the level.
    pub fn update(&mut self, dt: f32, world: &PhysWorld, solid: Solid, sonic: &mut Sonic, fall_y: f32) -> Vec<Effect> {
        let mut out = vec![];
        match self.phase {
            Phase::Dying(t) => {
                let t = t + dt;
                self.phase = Phase::Dying(t);
                if t > DEATH_TIME {
                    if self.endless {
                        self.phase = Phase::Over(0.0);
                        out.push(Effect::GameOver);
                    } else {
                        self.lives = self.lives.saturating_sub(1);
                        if self.lives == 0 {
                            self.phase = Phase::Over(0.0);
                            out.push(Effect::GameOver);
                        } else {
                            let (at, time) = self.checkpoint.unwrap_or((self.start, 0.0));
                            sonic.reborn(at);
                            self.rings = 0;
                            self.ring_lives = 0;
                            self.time = time;
                            // A moment's grace, so nothing waiting there takes the new life at once.
                            self.invulnerable = HURT_TIME;
                            self.air = AIR;
                            self.lost.clear();
                            self.shots.clear();
                            if let Some(h) = &mut self.hunter {
                                h.away = HUNT_DELAY;
                                h.laughed = None;
                            }
                            if let Some(b) = &mut self.boss {
                                b.locked = false;
                            }
                            self.phase = Phase::Playing;
                            out.push(Effect::Respawned(at));
                        }
                    }
                }
                self.update_world(dt, world, solid, sonic, &mut out, false);
                return out;
            }
            Phase::Over(t) => {
                let t = t + dt;
                self.phase = Phase::Over(t);
                if t > GAME_OVER_TIME && !self.endless {
                    out.push(Effect::Restart);
                }
                return out;
            }
            Phase::Cleared(mut tally) => {
                tally.t += dt;
                if tally.t > 1.0 {
                    // Count the bonuses into the score.
                    let left = tally.time_bonus + tally.ring_bonus;
                    let step = ((dt * 30_000.0) as u32).max(100);
                    let a = tally.time_bonus.min(step);
                    let b = tally.ring_bonus.min(step);
                    tally.time_bonus -= a;
                    tally.ring_bonus -= b;
                    self.score += a + b;
                    if left > 0 && tally.time_bonus + tally.ring_bonus == 0 {
                        out.push(Effect::Tallied);
                    }
                }
                self.phase = Phase::Cleared(tally);
                self.update_world(dt, world, solid, sonic, &mut out, false);
                return out;
            }
            Phase::Playing => {}
        }
        self.time += dt;
        self.invulnerable = (self.invulnerable - dt).max(0.0);
        self.invincible = (self.invincible - dt).max(0.0);
        self.shoes = (self.shoes - dt).max(0.0);
        sonic.shoes = self.shoes > 0.0;
        if sonic.grounded {
            self.chain = 0;
        }
        if sonic.pos.y > fall_y && !sonic.dead {
            self.die(sonic, &mut out);
        }
        self.breathe(dt, sonic, &mut out);
        // Super: a ring a second, back to normal without any.
        sonic.can_super = self.emeralds_all && self.rings >= SPECIAL_RINGS && self.goal_passed.is_none();
        if sonic.super_form {
            self.super_drain -= dt;
            if self.super_drain <= 0.0 {
                self.super_drain += 1.0;
                self.rings = self.rings.saturating_sub(1);
            }
            if self.rings == 0 {
                sonic.super_form = false;
                out.push(Effect::SuperEnd(sonic.pos));
            }
        } else {
            self.super_drain = 1.0;
        }
        // Spikes hurt when stood on (those going round a log when up).
        if let Some(s) = self.spikes.iter().find(|s| sonic.grounded && sonic.on == Some(s.collider)) {
            let from = vec2(s.pos.x - sonic.facing, s.pos.y);
            self.hurt(sonic, from, &mut out);
        } else if let Some(from) = self.things.spiked(sonic) {
            self.hurt(sonic, from, &mut out);
        }
        // The boss's arena closes behind him.
        if let Some(b) = self.boss.as_mut().filter(|b| b.beaten.is_none()) {
            let (left, right) = (b.home.x - ARENA_HALF, b.home.x + ARENA_HALF);
            if !b.locked && sonic.pos.x > left + 80.0 && sonic.pos.x < right {
                b.locked = true;
            }
            if b.locked {
                let half = sonic.radii().0 * SCALE;
                if sonic.pos.x < left + half {
                    sonic.pos.x = left + half;
                    sonic.xsp = sonic.xsp.max(0.0);
                    sonic.gsp = sonic.gsp.max(0.0);
                } else if sonic.pos.x > right - half {
                    sonic.pos.x = right - half;
                    sonic.xsp = sonic.xsp.min(0.0);
                    sonic.gsp = sonic.gsp.min(0.0);
                }
            }
        }
        // Star posts and the goal.
        for p in &mut self.posts {
            if p.lit.is_none() && (p.pos.x - sonic.pos.x).abs() < 24.0 && (p.pos.y - sonic.pos.y).abs() < 90.0 {
                p.lit = Some(0.0);
                self.checkpoint = Some((vec2(p.pos.x, p.pos.y), self.time));
                out.push(Effect::Post(p.pos));
            }
        }
        if let (Some(g), None) = (self.goal, self.goal_passed) {
            if sonic.pos.x > g.x - 12.0 && (g.y - sonic.pos.y).abs() < 160.0 {
                self.goal_passed = Some(0.0);
                sonic.cheering = true;
                out.push(Effect::Goal(g));
                if self.emeralds_missing && self.rings >= SPECIAL_RINGS {
                    self.giant_ring = true;
                    out.push(Effect::GiantRing(g));
                }
            }
        }
        if let Some(t) = &mut self.goal_passed {
            *t += dt;
            if *t > CLEAR_DELAY {
                sonic.super_form = false;
                self.phase =
                    Phase::Cleared(Tally { t: 0.0, time_bonus: time_bonus(self.time), ring_bonus: self.rings * 100 });
                out.push(Effect::Cleared);
            }
        }
        self.hunt(dt, sonic, &mut out);
        self.update_world(dt, world, solid, sonic, &mut out, true);
        out
    }

    /// Sonic.exe after the player (while playing, until the goal).
    fn hunt(&mut self, dt: f32, sonic: &mut Sonic, out: &mut Vec<Effect>) {
        let done = self.goal_passed.is_some();
        let sturdy = self.sturdy(sonic);
        let Some(h) = &mut self.hunter else { return };
        if done {
            h.away = f32::INFINITY;
            return;
        }
        // Caught: he laughs where he is, then vanishes for a while.
        if let Some(t) = &mut h.laughed {
            *t += dt;
            if *t > HUNT_LAUGH {
                h.laughed = None;
                h.away = HUNT_REST;
            }
            return;
        }
        let me = sonic.pos;
        // Far behind (or not there yet): he comes back from behind.
        let behind = |facing: f32| me - vec2(facing.signum() * HUNT_BEHIND, 60.0);
        if h.away > 0.0 {
            h.away -= dt;
            if h.away <= 0.0 && !sonic.dead {
                let ahead = if sonic.xsp.abs() > 0.5 { sonic.xsp.signum() } else { sonic.facing };
                h.pos = behind(ahead);
                h.shown = 0.0;
                h.laughed = None;
                out.push(Effect::HunterAppears(h.pos));
            } else {
                h.away = h.away.max(0.0001);
                return;
            }
        }
        h.shown += dt;
        h.hunting += dt;
        if (me - h.pos).length() > HUNT_LEAD {
            let ahead = (me.x - h.pos.x).signum();
            h.pos = behind(ahead);
            h.shown = 0.0;
            out.push(Effect::HunterAppears(h.pos));
        }
        let speed = HUNT_SPEED + HUNT_SPEED_UP * h.hunting / 60.0;
        let to = me - h.pos;
        if to.length() > 1.0 {
            h.pos += to.normalize() * (speed * dt).min(to.length());
            if to.x.abs() > 4.0 {
                h.facing = to.x.signum();
            }
        }
        let (wr, hr) = sonic.radii();
        let reach = HUNTER_R + wr.max(hr) * SCALE * 0.8;
        if sonic.dead || (me - h.pos).length() > reach {
            return;
        }
        if sturdy {
            // Invincible or super: he cannot bear it and vanishes.
            h.away = HUNT_REST;
            out.push(Effect::HunterAppears(h.pos));
        } else if self.invulnerable <= 0.0 {
            let at = h.pos;
            h.laughed = Some(0.0);
            out.push(Effect::HunterCaught(at));
            self.hurt(sonic, at, out);
        }
    }

    /// Air underwater: chimes as it runs low, the countdown, drowning.
    fn breathe(&mut self, dt: f32, sonic: &mut Sonic, out: &mut Vec<Effect>) {
        if sonic.dead {
            return;
        }
        // Some never run out of air.
        if !sonic.underwater || sonic.kit.breathe {
            if self.air < DROWNING {
                out.push(Effect::Breathe(sonic.pos));
            }
            self.air = AIR;
            return;
        }
        let before = self.air;
        self.air = (self.air - dt).max(0.0);
        if AIR_WARNINGS.iter().any(|&w| before > w && self.air <= w) {
            out.push(Effect::AirWarning(sonic.pos));
        }
        if before > DROWNING && self.air <= DROWNING {
            out.push(Effect::Drowning);
        }
        if self.air <= 0.0 {
            sonic.drowned = true;
            self.die(sonic, out);
        }
    }

    /// Badniks, shots, scattered rings, bubbles and the boss.
    fn update_world(
        &mut self,
        dt: f32,
        world: &PhysWorld,
        solid: Solid,
        sonic: &mut Sonic,
        out: &mut Vec<Effect>,
        live: bool,
    ) {
        let me = sonic.pos;
        let (wr, hr) = sonic.radii();
        let my_half = vec2(wr * SCALE, hr * SCALE) * 0.9;
        let live = live && !sonic.dead;

        // Badniks.
        let attacking = self.attacking(sonic);
        let sturdy = self.sturdy(sonic);
        let reach = sonic.reach();
        let mut killed = vec![];
        let mut hurt_from = None;
        for (i, e) in self.enemies.iter_mut().enumerate() {
            e.timer += dt;
            match e.kind {
                EnemyKind::Crawler | EnemyKind::Crab => {
                    let crab = e.kind == EnemyKind::Crab;
                    // Crabs stop now and then to lob two shots.
                    let cycle = e.timer % 4.0;
                    let was = e.firing;
                    e.firing = crab && cycle > 2.8;
                    if crab && e.firing && !was && (e.pos - me).length() < 700.0 {
                        for d in [-1.0, 1.0] {
                            self.shots.push(Shot {
                                pos: e.pos + vec2(d * 20.0, -12.0),
                                vel: vec2(d * 130.0, -380.0),
                                life: 3.0,
                                falls: true,
                                wave: false,
                            });
                        }
                        out.push(Effect::Shot(e.pos));
                    }
                    let speed = if crab { 45.0 } else { 90.0 };
                    let half = e.kind.half();
                    // On the ground?
                    match ray(world, solid, e.pos, vec2(0.0, 1.0), half.y + 12.0) {
                        Some(d) => {
                            e.pos.y += d - half.y;
                            e.vel.y = 0.0;
                            if !e.firing {
                                let ahead = e.pos + vec2(e.dir * (half.x + 4.0), 0.0);
                                let edge = ray(world, solid, ahead, vec2(0.0, 1.0), half.y + 20.0).is_none();
                                let wall =
                                    ray(world, solid, e.pos, vec2(e.dir, 0.0), half.x + speed * dt + 2.0).is_some();
                                if edge || wall {
                                    e.dir = -e.dir;
                                } else {
                                    e.pos.x += e.dir * speed * dt;
                                }
                            }
                        }
                        None => {
                            e.vel.y = (e.vel.y + 900.0 * dt).min(900.0);
                            e.pos.y += e.vel.y * dt;
                        }
                    }
                    if e.pos.y > fall_limit(world) {
                        killed.push((i, false));
                        continue;
                    }
                }
                EnemyKind::Flyer => {
                    let cycle = e.timer % 3.0;
                    let was = e.firing;
                    e.firing = cycle > 2.2;
                    if e.firing {
                        // Turn to face Sonic and fire once.
                        e.dir = if me.x < e.pos.x { -1.0 } else { 1.0 };
                        if !was && (me - e.pos).length() < 520.0 && me.y > e.pos.y - 40.0 {
                            let v = (me - e.pos).normalize_or(vec2(e.dir, 1.0)) * 280.0;
                            self.shots.push(Shot {
                                pos: e.pos + vec2(e.dir * 18.0, 12.0),
                                vel: v,
                                life: 3.0,
                                falls: false,
                                wave: false,
                            });
                            out.push(Effect::Shot(e.pos));
                        }
                    } else {
                        e.pos.x += e.dir * 110.0 * dt;
                        if (e.pos.x - e.home.x).abs() > 240.0 {
                            e.dir = (e.home.x - e.pos.x).signum();
                        }
                        e.pos.y = e.home.y + (e.timer * 3.0).sin() * 6.0;
                    }
                }
                EnemyKind::Fish => {
                    // Up out of the water and back down, then a rest.
                    let leap = 1.5;
                    let s = ((e.timer % 2.8) / leap).min(1.0);
                    e.firing = s < 1.0;
                    e.pos.y = e.home.y - 300.0 * 4.0 * s * (1.0 - s);
                }
                EnemyKind::Gull => {
                    let half = e.kind.half();
                    if !e.firing {
                        e.pos.x += e.dir * 120.0 * dt;
                        if (e.pos.x - e.home.x).abs() > 260.0 {
                            e.dir = (e.home.x - e.pos.x).signum();
                        }
                        e.pos.y = e.home.y + (e.timer * 2.5).sin() * 8.0;
                        // Sonic below: it stops, cries out, then swoops where he was.
                        let d = me - e.pos;
                        if live && e.timer > GULL_REST && d.x.abs() < 200.0 && d.y > 60.0 && d.y < 480.0 {
                            e.firing = true;
                            e.timer = 0.0;
                            e.vel = d.normalize() * 460.0;
                            if d.x != 0.0 {
                                e.dir = d.x.signum();
                            }
                            out.push(Effect::Swoop(e.pos));
                        }
                    } else if e.vel.y > 0.0 && e.timer < GULL_WARN {
                        // Hovering a moment first: time to get away.
                        e.pos.y = e.home.y + (e.timer * 40.0).sin() * 3.0;
                    } else if e.vel.y > 0.0 {
                        let step = e.vel * dt;
                        let floor = ray(world, solid, e.pos, vec2(0.0, 1.0), half.y + step.y + 2.0).is_some();
                        if floor || e.pos.y > e.home.y + 520.0 {
                            e.vel = vec2(e.dir * 150.0, -200.0);
                        } else {
                            e.pos += step;
                        }
                    } else {
                        // Back up to where it glides.
                        e.pos += e.vel * dt;
                        if e.pos.y <= e.home.y {
                            e.pos.y = e.home.y;
                            e.firing = false;
                            e.timer = 0.0;
                        }
                    }
                }
                EnemyKind::Puffer => {
                    e.firing = e.timer % 3.2 > 2.0;
                    e.pos.y = e.home.y + (e.timer * 1.8).sin() * 10.0;
                }
            }
            // Amy's hammer reaches further than she does.
            let half = e.half();
            let hammered = reach.is_some_and(|(c, h)| overlap(c, h, e.pos, half));
            if live && hammered {
                killed.push((i, true));
            } else if live && overlap(me, my_half, e.pos, half) {
                // A puffer's spikes hurt even curled up.
                if attacking && (!e.spiky() || sturdy) {
                    killed.push((i, true));
                } else {
                    hurt_from.get_or_insert(e.pos);
                }
            }
        }
        // What he threw: on, until a wall, or the first badnik or monitor
        // it meets (he does not bounce off those, as when he hits them).
        let mut thrown_hits = vec![];
        let monitors: Vec<(ColliderHandle, Vec2)> =
            self.monitors.iter().filter_map(|m| m.collider.map(|c| (c, m.pos))).collect();
        self.thrown.retain_mut(|s| {
            s.life -= dt;
            let step = s.vel * dt;
            let ahead = s.pos + step;
            if let Some(&(c, _)) = monitors.iter().find(|(_, at)| overlap(ahead, vec2(10.0, 10.0), *at, MONITOR / 2.0))
            {
                out.push(Effect::MonitorShot(c));
                return false;
            }
            if ray(world, solid, s.pos, step.normalize_or_zero(), step.length() + 6.0).is_some() {
                return false;
            }
            s.pos += step;
            let hit = self.enemies.iter().position(|e| overlap(s.pos, vec2(8.0, 8.0), e.pos, e.half()));
            if let Some(i) = hit.filter(|i| !killed.iter().any(|(k, _)| k == i)) {
                thrown_hits.push(i);
                return false;
            }
            s.life > 0.0
        });
        for &i in &thrown_hits {
            if !killed.iter().any(|(k, _)| *k == i) {
                killed.push((i, true));
            }
        }
        killed.sort_by_key(|(i, _)| *i);
        // Highest index first, so the others stay valid.
        for &(i, by_player) in killed.iter().rev() {
            let e = self.enemies.remove(i);
            if by_player {
                let score = chain_score(self.chain);
                self.chain += 1;
                self.score += score;
                if !thrown_hits.contains(&i) {
                    sonic.rebound();
                }
                out.push(Effect::EnemyDown { at: e.pos, score });
            }
        }
        if let Some(from) = hurt_from {
            self.hurt(sonic, from, out);
        }

        // Shots.
        let mut hit_by = None;
        let mut blasts = vec![];
        self.shots.retain_mut(|s| {
            s.life -= dt;
            if s.falls {
                s.vel.y += 700.0 * dt;
            }
            let step = s.vel * dt;
            // Bombs go off where they land.
            if s.falls && s.vel.y > 0.0 && ray(world, solid, s.pos, vec2(0.0, 1.0), step.y + 4.0).is_some() {
                blasts.push(s.pos);
                return false;
            }
            s.pos += step;
            if live && overlap(me, my_half, s.pos, vec2(6.0, 6.0)) {
                hit_by = Some(s.pos);
                return false;
            }
            s.life > 0.0
        });
        for at in blasts {
            out.push(Effect::BombBlast(at));
            if live && (me - at).length() < 52.0 {
                hit_by = Some(at);
            }
        }
        if let Some(from) = hit_by {
            self.hurt(sonic, from, out);
        }

        // Scattered rings bounce about, blink, and can be caught again.
        let mut caught = 0;
        let gravity = 0.09375 * SCALE * FPS * FPS;
        let magnet = sonic.kit.magnet && live;
        self.lost.retain_mut(|r| {
            r.age += dt;
            r.vel.y += gravity * dt;
            // A ring magnet pulls them in once they can be caught.
            if magnet && r.age > RING_CATCHABLE && (me - r.pos).length() < crate::sonic::MAGNET * SCALE {
                r.vel = (me - r.pos).normalize_or_zero() * crate::sonic::MAGNET_PULL * SCALE * FPS;
            }
            let step = r.vel * dt;
            if r.vel.y > 0.0 && ray(world, solid, r.pos, vec2(0.0, 1.0), step.y + RING_R).is_some() {
                r.vel.y = -r.vel.y * 0.75;
            }
            if r.vel.x != 0.0 && ray(world, solid, r.pos, vec2(r.vel.x.signum(), 0.0), step.x.abs() + RING_R).is_some()
            {
                r.vel.x = -r.vel.x * 0.75;
            }
            r.pos += r.vel * dt;
            if live && r.age > RING_CATCHABLE && overlap(me, my_half, r.pos, vec2(RING_R, RING_R)) {
                caught += 1;
                return false;
            }
            r.age < RING_LIFE
        });
        if caught > 0 {
            out.extend(self.add_rings(caught));
            out.push(Effect::RingCaught(me));
        }

        // Vents let out bubbles; a big one is a breath of air.
        for v in &mut self.vents {
            let before = v.next;
            v.next -= dt;
            if v.next <= 0.0 {
                v.next += VENT_EVERY;
                self.bubbles.push(Bubble { pos: v.pos, age: 0.0, big: true, seed: v.pos.x });
            } else if (before * 2.5).floor() != (v.next * 2.5).floor() {
                let seed = v.pos.x + before * 37.0;
                let side = (seed * 0.731).sin() * 8.0;
                self.bubbles.push(Bubble { pos: v.pos + vec2(side, 0.0), age: 0.0, big: false, seed });
            }
        }
        let water = self.water;
        let mut breathed = false;
        self.bubbles.retain_mut(|b| {
            b.age += dt;
            b.pos.y -= if b.big { 55.0 } else { 80.0 } * dt;
            b.pos.x += (b.age * 4.0 + b.seed).sin() * 12.0 * dt;
            if live && b.big && b.age > 0.4 && sonic.underwater && (b.pos - me).length() < b.radius() + my_half.x {
                breathed = true;
                return false;
            }
            !water.is_some_and(|w| b.pos.y < w + b.radius()) && b.age < 10.0
        });
        if breathed {
            self.air = AIR;
            sonic.xsp = 0.0;
            sonic.gsp = 0.0;
            sonic.ysp = 0.0;
            sonic.breath = Some(0);
            out.push(Effect::Breathe(me));
        }

        // Monitors' icons float up after breaking.
        for m in &mut self.monitors {
            if let Some(t) = &mut m.broken {
                *t += dt;
            }
        }
        for p in &mut self.posts {
            if let Some(t) = &mut p.lit {
                *t += dt;
            }
        }

        // The boss: to and fro above its arena, dropping bombs or swinging
        // its anchor.
        let mut boss_hurts = None;
        if let Some(b) = &mut self.boss {
            b.t += dt;
            b.flash = (b.flash - dt).max(0.0);
            match &mut b.beaten {
                Some(t) => {
                    *t += dt;
                    b.pos.y += 60.0 * dt * (*t).min(2.0);
                    b.anchor = b.pos + vec2(0.0, 100.0);
                    if (*t * 6.0) as i32 != ((*t - dt) * 6.0) as i32 {
                        let jitter =
                            vec2(macroquad::rand::gen_range(-30.0, 30.0), macroquad::rand::gen_range(-30.0, 30.0));
                        out.push(Effect::Explosion(b.pos + jitter));
                    }
                }
                None => {
                    let anger = (BOSS_HP - b.hp) as f32;
                    match b.kind {
                        BossKind::Bomber => {
                            b.pos.x += b.dir * (110.0 + anger * 12.0) * dt;
                            if (b.pos.x - b.home.x).abs() > 280.0 {
                                b.dir = (b.home.x - b.pos.x).signum();
                            }
                            b.pos.y = b.home.y + (b.t * 2.0).sin() * 14.0;
                            b.bomb -= dt;
                            if b.bomb <= 0.0 {
                                b.bomb = (2.4 - anger * 0.15).max(1.0);
                                self.shots.push(Shot {
                                    pos: b.pos + vec2(0.0, BOSS_R),
                                    vel: vec2(b.dir * 40.0, 60.0),
                                    life: 6.0,
                                    falls: true,
                                    wave: false,
                                });
                                out.push(Effect::Shot(b.pos));
                            }
                        }
                        BossKind::Anchor => {
                            let floor = *b.floor.get_or_insert_with(|| {
                                ray(world, solid, b.home, vec2(0.0, 1.0), 2000.0)
                                    .map_or(b.home.y + 300.0, |d| b.home.y + d)
                            });
                            let rope = 115.0 + anger * 4.0;
                            match b.slam {
                                // Down to the ground, a rest, and back up.
                                Some(s) => {
                                    let s2 = s + dt;
                                    let low = (floor - b.pos.y - ANCHOR_R).max(rope);
                                    let len = if s2 < 0.4 {
                                        rope + (low - rope) * (s2 / 0.4).powi(2)
                                    } else if s2 < 1.1 {
                                        low
                                    } else {
                                        low + (rope - low) * ((s2 - 1.1) / 0.8).min(1.0)
                                    };
                                    b.anchor = b.pos + vec2(0.0, len);
                                    if s < 0.4 && s2 >= 0.4 {
                                        let at = vec2(b.pos.x, floor - 14.0);
                                        for d in [-1.0, 1.0] {
                                            self.shots.push(Shot {
                                                pos: at + vec2(d * ANCHOR_R, 0.0),
                                                vel: vec2(d * (240.0 + anger * 15.0), 0.0),
                                                life: 2.2,
                                                falls: false,
                                                wave: true,
                                            });
                                        }
                                        out.push(Effect::BombBlast(vec2(b.pos.x, floor - 6.0)));
                                    }
                                    b.slam = (s2 < 1.9).then_some(s2);
                                    if b.slam.is_none() {
                                        b.swing = 0.0;
                                    }
                                }
                                None => {
                                    b.pos.x += b.dir * (80.0 + anger * 10.0) * dt;
                                    if (b.pos.x - b.home.x).abs() > 300.0 {
                                        b.dir = (b.home.x - b.pos.x).signum();
                                    }
                                    b.pos.y = b.home.y + (b.t * 1.6).sin() * 10.0;
                                    b.swing += dt;
                                    let a = 0.95 * (b.swing * (2.2 + anger * 0.08)).sin();
                                    b.anchor = b.pos + vec2(a.sin(), a.cos()) * rope;
                                    b.bomb -= dt;
                                    // It slams when the anchor hangs straight down.
                                    if b.bomb <= 0.0 && a.abs() < 0.12 {
                                        b.bomb = (5.0 - anger * 0.3).max(2.6);
                                        b.slam = Some(0.0);
                                    }
                                }
                            }
                            // The anchor cannot be broken: it only hurts.
                            if live && (b.anchor - me).length() < ANCHOR_R + my_half.x {
                                boss_hurts = Some(b.anchor);
                            }
                        }
                    }
                    let hammered = reach.is_some_and(|(c, h)| overlap(c, h, b.pos, Vec2::splat(BOSS_R)));
                    if live && (hammered || (b.pos - me).length() < BOSS_R + my_half.x.max(my_half.y)) {
                        if attacking || hammered {
                            if b.flash <= 0.0 {
                                b.hp -= 1;
                                b.flash = 1.2;
                                self.score += 100;
                                out.push(Effect::BossHit(b.pos));
                                // Knocked back off it.
                                let away = (me - b.pos).normalize_or(vec2(0.0, -1.0));
                                sonic.xsp = away.x * 4.0;
                                sonic.ysp = -4.0f32.min(away.y * 4.0);
                                if b.hp == 0 {
                                    b.beaten = Some(0.0);
                                    self.score += 1_000;
                                    out.push(Effect::BossBeaten(b.pos));
                                }
                            }
                        } else if b.flash <= 0.0 {
                            boss_hurts = Some(b.pos);
                        }
                    }
                }
            }
        }
        if let Some(from) = boss_hurts {
            self.hurt(sonic, from, out);
        }
        // Once the boss has fallen, the goal appears where it fought.
        if let Some(b) = &self.boss {
            if b.beaten.is_some_and(|t| t > 2.5) && self.goal.is_none() {
                let floor_y = ray(world, solid, b.home, vec2(0.0, 1.0), 2000.0).map_or(b.home.y, |d| b.home.y + d);
                self.goal = Some(vec2(b.home.x + 320.0, floor_y - 40.0));
            }
        }
        if self.boss.as_ref().is_some_and(|b| b.beaten.is_some_and(|t| t > 3.0)) {
            self.boss = None;
        }
    }
}

/// Things falling below this (world px) are gone.
fn fall_limit(world: &PhysWorld) -> f32 {
    world.arena.1 * PPM + 400.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WALL_T;
    use crate::physics::borders::BorderMode;

    const H: f32 = 900.0;

    fn floor_y() -> f32 {
        H - WALL_T * PPM
    }

    fn world() -> PhysWorld {
        let mut w = PhysWorld::new(-9.8, BorderMode::Walls, (3000.0, H));
        w.refresh_queries();
        w
    }

    fn all(_: ColliderHandle) -> bool {
        true
    }

    fn standing(x: f32) -> Sonic {
        let mut s = Sonic::new(vec2(x, floor_y() - 19.0 * SCALE));
        s.grounded = true;
        s
    }

    #[test]
    fn hits_scatter_rings_then_kill() {
        let mut w = world();
        let mut g = Game::new(&LevelSpec::default(), &mut w, vec2(100.0, 100.0));
        let mut s = standing(500.0);
        g.rings = 5;
        let mut out = vec![];
        let from = vec2(600.0, s.pos.y);
        g.hurt(&mut s, from, &mut out);
        assert_eq!((g.rings, g.lost.len()), (0, 5), "rings fly out");
        assert!(s.hurt && !s.grounded && s.xsp < 0.0, "knocked back away from the hit");
        assert_eq!(g.phase, Phase::Playing);
        // Safe for a moment, then a hit with no rings is a lost life.
        let from = vec2(600.0, s.pos.y);
        g.hurt(&mut s, from, &mut out);
        assert!(!s.dead, "still invulnerable");
        g.invulnerable = 0.0;
        let from = vec2(600.0, s.pos.y);
        g.hurt(&mut s, from, &mut out);
        assert!(s.dead);
        assert!(matches!(g.phase, Phase::Dying(_)));
        // After a while he is back where he started, one life down.
        for _ in 0..200 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert_eq!(g.lives, LIVES - 1);
        assert!(!s.dead && g.phase == Phase::Playing);
        assert!(g.invulnerable > 0.0, "safe for a moment after coming back");
        assert_eq!(s.pos, vec2(100.0, 100.0));
    }

    #[test]
    fn curled_up_he_destroys_badniks_and_scores_in_a_chain() {
        let mut w2 = world();
        let spec = LevelSpec {
            enemies: vec![
                Placed { kind: EnemyKind::Crawler, at: [8.0, 2.0] },
                Placed { kind: EnemyKind::Crawler, at: [9.0, 2.0] },
            ],
            ..LevelSpec::default()
        };
        let mut g = Game::new(&spec, &mut w2, vec2(0.0, 0.0));
        let mut s = Sonic::new(g.enemies[0].pos);
        s.jumping = true;
        s.ysp = 3.0;
        let out = g.update(1.0 / 60.0, &w2, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::EnemyDown { score: 100, .. })));
        assert_eq!(g.enemies.len(), 1);
        assert!(s.ysp < 0.0, "bounced off it");
        // Another one before landing is worth more.
        s.pos = g.enemies[0].pos;
        s.ysp = 2.0;
        g.update(1.0 / 60.0, &w2, &all, &mut s, 1e9);
        assert_eq!(g.score, 100 + 200);
        // Walking into one hurts.
        let mut g = Game::new(&spec, &mut w2, vec2(0.0, 0.0));
        g.rings = 3;
        let mut s = standing(0.0);
        s.pos = g.enemies[0].pos;
        let out = g.update(1.0 / 60.0, &w2, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::RingsLost(_))));
        assert_eq!(g.enemies.len(), 2);
    }

    #[test]
    fn monitors_give_their_item() {
        let mut w = world();
        let spec = LevelSpec {
            monitors: vec![
                Placed { kind: MonitorKind::Rings, at: [5.0, 1.0] },
                Placed { kind: MonitorKind::Life, at: [7.0, 1.0] },
            ],
            ..LevelSpec::default()
        };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        assert_eq!(g.grounds().len(), 2, "monitors are solid");
        let mut s = standing(300.0);
        let c = g.monitors[0].collider.unwrap();
        assert!(g.is_monitor(c));
        g.break_monitor(&mut w, c, &mut s);
        assert_eq!(g.rings, 10);
        assert!(!g.is_monitor(c), "broken");
        let c = g.monitors[1].collider.unwrap();
        g.break_monitor(&mut w, c, &mut s);
        assert_eq!(g.lives, LIVES + 1);
        // Rings past 100 are a life too.
        let out = g.add_rings(95);
        assert!(out.contains(&Effect::ExtraLife));
        assert_eq!(g.lives, LIVES + 2);
    }

    #[test]
    fn things_thrown_break_badniks_and_monitors_without_bouncing_the_thrower() {
        let mut w = world();
        let spec = LevelSpec {
            enemies: vec![Placed { kind: EnemyKind::Crawler, at: [8.0, 2.0] }],
            monitors: vec![Placed { kind: MonitorKind::Rings, at: [14.0, 1.0] }],
            ..LevelSpec::default()
        };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        // Far off while the badnik settles on the ground.
        let mut s = Sonic::new(vec2(2600.0, 100.0));
        for _ in 0..90 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        // In the air, falling, he throws at the badnik.
        s.pos = g.enemies[0].pos - vec2(200.0, 0.0);
        (s.grounded, s.ysp) = (false, 2.0);
        g.throw(s.pos, vec2(600.0, 0.0));
        let mut down = false;
        for _ in 0..60 {
            let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
            down |= out.iter().any(|e| matches!(e, Effect::EnemyDown { .. }));
        }
        assert!(down && g.enemies.is_empty(), "the badnik is broken");
        assert_eq!(s.ysp, 2.0, "and he does not bounce, far from it");
        assert!(g.thrown.is_empty());
        // At a monitor: it breaks (whoever has the world opens it).
        let m = g.monitors[0].pos;
        g.throw(m - vec2(150.0, 0.0), vec2(600.0, 0.0));
        let mut shot = None;
        for _ in 0..60 {
            let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
            shot = shot.or(out.iter().find_map(|e| if let Effect::MonitorShot(c) = e { Some(*c) } else { None }));
        }
        let c = shot.expect("it reaches the monitor");
        assert!(g.open_monitor(&mut w, c).contains(&Effect::Monitor(MonitorKind::Rings, m)));
        assert_eq!((g.rings, s.ysp), (10, 2.0));
    }

    #[test]
    fn a_stomp_breaks_the_badniks_on_the_ground_close_by() {
        let mut w = world();
        let at = |x: f32| Placed { kind: EnemyKind::Crawler, at: [x, 2.0] };
        let spec = LevelSpec { enemies: vec![at(8.0), at(9.0), at(16.0)], ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = Sonic::new(vec2(2600.0, 100.0));
        for _ in 0..90 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        // Landing between the first two: they go, the far one stays.
        let feet = vec2((g.enemies[0].pos.x + g.enemies[1].pos.x) / 2.0, floor_y());
        let out = g.shock(feet, 90.0);
        assert_eq!((out.len(), g.enemies.len()), (2, 1));
        assert_eq!(g.score, 100 + 200);
        // Nothing up in the air is touched.
        assert!(g.shock(feet - vec2(0.0, 200.0), 90.0).is_empty());
    }

    #[test]
    fn the_goal_leads_to_the_tally() {
        let mut w = world();
        let spec = LevelSpec { goal: Some([10.0, 1.0]), ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        g.rings = 12;
        let mut s = standing(0.0);
        s.pos = g.goal.unwrap() + vec2(20.0, 0.0);
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::Goal(_))));
        assert!(g.locks_input());
        for _ in 0..120 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        let Phase::Cleared(_) = g.phase else { panic!("cleared: {:?}", g.phase) };
        for _ in 0..600 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        let Phase::Cleared(t) = g.phase else { panic!() };
        assert!(t.done());
        assert_eq!(g.score, 50_000 + 1_200, "fast time bonus and 100 per ring");
        assert_eq!(time_bonus(100.0), 3_000);
    }

    #[test]
    fn a_puffer_with_its_spikes_out_hurts_even_curled_up() {
        let mut w = world();
        let spec =
            LevelSpec { enemies: vec![Placed { kind: EnemyKind::Puffer, at: [8.0, 4.0] }], ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        g.rings = 5;
        g.enemies[0].timer = 2.5;
        let mut s = Sonic::new(g.enemies[0].pos);
        s.jumping = true;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(g.enemies[0].spiky());
        assert!(out.iter().any(|e| matches!(e, Effect::RingsLost(_))), "spikes hurt");
        assert_eq!(g.enemies.len(), 1);
        // Spikes in: it pops like any badnik.
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = Sonic::new(g.enemies[0].pos);
        s.jumping = true;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::EnemyDown { .. })));
    }

    #[test]
    fn fish_leap_and_gulls_swoop() {
        let mut w = world();
        let spec = LevelSpec {
            enemies: vec![
                Placed { kind: EnemyKind::Fish, at: [3.0, 2.0] },
                Placed { kind: EnemyKind::Gull, at: [30.0, 10.0] },
            ],
            ..LevelSpec::default()
        };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let home = g.enemies[0].pos.y;
        let mut s = standing(0.0);
        s.pos = g.enemies[1].pos + vec2(40.0, 300.0);
        let mut highest = home;
        let mut swooped = false;
        for _ in 0..360 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
            highest = highest.min(g.enemies[0].pos.y);
            swooped |= g.enemies[1].firing && g.enemies[1].vel.y > 0.0;
        }
        assert!(home - highest > 250.0, "the fish leapt {}", home - highest);
        assert!(swooped, "the gull dived at him");
    }

    #[test]
    fn air_runs_out_underwater_and_bubbles_give_it_back() {
        let mut w = world();
        let spec = LevelSpec { vents: vec![[10.0, 1.0]], ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = standing(0.0);
        s.underwater = true;
        let mut fx = vec![];
        for _ in 0..(19.0 * 60.0) as usize {
            fx.extend(g.update(1.0 / 60.0, &w, &all, &mut s, 1e9));
        }
        assert_eq!(fx.iter().filter(|e| matches!(e, Effect::AirWarning(_))).count(), 3, "chimes at 25, 20, 15");
        assert!(fx.contains(&Effect::Drowning));
        assert_eq!(g.countdown(), Some(5));
        // A big bubble from the vent: a breath.
        let vent = g.vents[0].pos;
        assert!(!g.bubbles.is_empty(), "the vent bubbles");
        let big = g.bubbles.iter().position(|b| b.big).unwrap();
        g.bubbles[big].age = 1.0;
        s.pos = g.bubbles[big].pos;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::Breathe(_))));
        assert_eq!(g.air, AIR);
        assert!(vent.x > 0.0);
        // Out of air: drowned.
        s.pos = vec2(0.0, 0.0);
        let mut died = false;
        for _ in 0..(31.0 * 60.0) as usize {
            died |= g.update(1.0 / 60.0, &w, &all, &mut s, 1e9).iter().any(|e| matches!(e, Effect::Died(_)));
        }
        assert!(died && s.dead);
    }

    #[test]
    fn some_breathe_underwater_and_some_pull_rings_in() {
        let mut w = world();
        let mut g = Game::new(&LevelSpec::default(), &mut w, vec2(0.0, 0.0));
        let mut s = standing(0.0);
        s.underwater = true;
        s.kit.breathe = true;
        for _ in 0..(40.0 * 60.0) as usize {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert!(!s.dead && g.air == AIR, "never out of air");
        // Scattered rings close by fly to a ring magnet.
        s.underwater = false;
        s.kit.magnet = true;
        g.rings = 3;
        g.scatter(s.pos);
        let caught = (0..200).any(|_| g.update(1.0 / 60.0, &w, &all, &mut s, 1e9).contains(&Effect::RingCaught(s.pos)));
        assert!(caught && g.rings > 0, "pulled in and caught: {}", g.rings);
    }

    #[test]
    fn an_insta_shield_breaks_badniks_further_off_and_nothing_hurts() {
        let mut w = world();
        let spec =
            LevelSpec { enemies: vec![Placed { kind: EnemyKind::Puffer, at: [0.0, 3.0] }], ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = standing(0.0);
        s.pos = g.enemies[0].pos + vec2(0.0, 40.0);
        s.shielding = Some(0);
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(g.enemies.is_empty(), "spiky, and still broken");
        assert!(!s.hurt && out.iter().any(|e| matches!(e, Effect::EnemyDown { .. })));
    }

    #[test]
    fn super_uses_up_rings_and_the_goal_opens_a_giant_ring() {
        let mut w = world();
        let spec = LevelSpec { goal: Some([40.0, 1.0]), ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        g.emeralds_all = true;
        g.rings = 52;
        let mut s = standing(0.0);
        g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(s.can_super, "every emerald and 50 rings");
        s.super_form = true;
        // Nothing hurts him.
        let mut out = vec![];
        let from = vec2(10.0, s.pos.y);
        g.hurt(&mut s, from, &mut out);
        assert!(out.is_empty() && g.rings == 52);
        for _ in 0..(2.5 * 60.0) as usize {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert_eq!(g.rings, 50, "a ring a second");
        g.rings = 1;
        let mut ended = false;
        for _ in 0..90 {
            ended |= g.update(1.0 / 60.0, &w, &all, &mut s, 1e9).iter().any(|e| matches!(e, Effect::SuperEnd(_)));
        }
        assert!(ended && !s.super_form);
        // 50 rings at the goal with emeralds to find: the giant ring.
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        g.emeralds_missing = true;
        g.rings = 50;
        let mut s = standing(0.0);
        s.pos = g.goal.unwrap() + vec2(20.0, 0.0);
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(g.giant_ring && out.iter().any(|e| matches!(e, Effect::GiantRing(_))));
    }

    #[test]
    fn the_anchor_crane_slams_and_sends_shock_waves() {
        let mut w = world();
        let spec = LevelSpec { boss: Some([20.0, 6.0]), boss_kind: BossKind::Anchor, ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = standing(0.0);
        let mut waves = 0;
        let mut lowest = 0.0f32;
        for _ in 0..(8.0 * 60.0) as usize {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
            waves = waves.max(g.shots.iter().filter(|s| s.wave).count());
            let b = g.boss.as_ref().unwrap();
            lowest = lowest.max(b.anchor.y - b.pos.y);
        }
        assert_eq!(waves, 2, "one each way");
        assert!(lowest > 200.0, "the anchor reached the ground ({lowest})");
        // The anchor hurts; the cab can be hit.
        let b = g.boss.as_ref().unwrap();
        s.pos = b.anchor;
        g.rings = 3;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::RingsLost(_))));
    }

    #[test]
    fn sonic_exe_hunts_catches_laughs_and_comes_back() {
        let mut w = world();
        let spec = LevelSpec { hunter: true, goal: Some([200.0, 1.0]), ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        let mut s = standing(800.0);
        let mut fx = vec![];
        for _ in 0..(HUNT_DELAY * 60.0) as usize + 2 {
            fx.extend(g.update(1.0 / 60.0, &w, &all, &mut s, 1e9));
        }
        let h = g.hunter.as_ref().unwrap();
        assert!(h.present() && fx.iter().any(|e| matches!(e, Effect::HunterAppears(_))));
        assert!(h.pos.x < s.pos.x - 400.0, "he comes from behind");
        // Standing still, he catches up: rings lost, then he laughs and goes.
        g.rings = 5;
        let mut caught = false;
        for _ in 0..240 {
            caught |= g.update(1.0 / 60.0, &w, &all, &mut s, 1e9).iter().any(|e| matches!(e, Effect::HunterCaught(_)));
        }
        assert!(caught && g.rings == 0 && !s.dead);
        assert!(g.hunter.as_ref().unwrap().laughed.is_some() || !g.hunter.as_ref().unwrap().present());
        for _ in 0..(HUNT_LAUGH * 60.0) as usize + 5 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert!(!g.hunter.as_ref().unwrap().present(), "gone for a while");
        // He comes back from behind; run far ahead and he closes in again.
        g.hunter.as_mut().unwrap().away = 0.01;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::HunterAppears(_))));
        s.pos.x += 3000.0;
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(out.iter().any(|e| matches!(e, Effect::HunterAppears(_))));
        assert!((g.hunter.as_ref().unwrap().pos.x - s.pos.x).abs() < HUNT_LEAD);
        // Invincible, he cannot touch you.
        g.invincible = 10.0;
        g.invulnerable = 0.0;
        g.rings = 3;
        for _ in 0..240 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert_eq!(g.rings, 3);
        // Past the goal he is gone for good.
        g.invincible = 0.0;
        s.pos = g.goal.unwrap() + vec2(20.0, 0.0);
        g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        assert!(!g.hunter.as_ref().unwrap().present());
    }

    #[test]
    fn falling_out_costs_a_life_and_the_boss_takes_eight_hits() {
        let mut w = world();
        let spec = LevelSpec { boss: Some([20.0, 6.0]), ..LevelSpec::default() };
        let mut g = Game::new(&spec, &mut w, vec2(0.0, 0.0));
        assert!(g.goal.is_none(), "no goal until the boss is beaten");
        let mut s = standing(0.0);
        for _ in 0..BOSS_HP {
            let b = g.boss.as_mut().unwrap();
            b.flash = 0.0;
            s.pos = b.pos;
            s.jumping = true;
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert!(g.boss.as_ref().unwrap().beaten.is_some());
        s.jumping = false;
        s.pos = vec2(-500.0, 0.0);
        for _ in 0..300 {
            g.update(1.0 / 60.0, &w, &all, &mut s, 1e9);
        }
        assert!(g.boss.is_none() && g.goal.is_some(), "the goal appears");
        let out = g.update(1.0 / 60.0, &w, &all, &mut s, -1.0);
        assert!(out.iter().any(|e| matches!(e, Effect::Died(_))), "fell out");
    }
}

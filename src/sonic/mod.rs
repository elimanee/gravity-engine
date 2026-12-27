//! A playable Sonic, moved the way the Mega Drive games move him (after
//! the Sonic Physics Guide): a ground speed along the surface he stands
//! on, floor sensors that follow slopes, walls and ceilings (so he runs
//! round loops), rolling, the spin dash, variable jumps and the slower
//! physics underwater.
//!
//! Tails, Knuckles and Amy move the same way, with their own moves on
//! top (see [`moves`]): Tails flies, Knuckles glides and climbs, Amy swings
//! her hammer.
//!
//! He is not a rapier body: his sensors are ray casts into the physics
//! world, and what he does to the objects he pushes, lands on or stands
//! on comes back as [`Event`]s for the app to apply. Lengths and speeds
//! are in the guide's pixels (per 60 Hz frame), drawn [`SCALE`] times
//! larger in the world.

pub mod art;
pub mod custom;
pub mod kit;
pub mod maker;
mod moves;
pub mod regions;
pub mod sheet;
pub mod zone;

pub use moves::Character;

use crate::config::PPM;
use crate::physics::{to_phys, to_screen, PhysWorld};
use macroquad::prelude::{vec2, Vec2};
use rapier2d::prelude::*;

/// World pixels per guide pixel.
pub const SCALE: f32 = 1.5;
/// Sonic's mass for pushing things (rapier units: a 60 px box weighs 1).
pub const MASS: f32 = 1.2;
/// Simulation rate of the guide (frames per second).
pub const FPS: f32 = 60.0;

/// Movement constants (guide pixels and frames).
#[derive(Clone, Copy)]
struct Consts {
    acc: f32,
    dec: f32,
    frc: f32,
    top: f32,
    air: f32,
    grv: f32,
    jmp: f32,
    /// Upward speed kept when the jump button is let go early.
    release: f32,
}

const DRY: Consts =
    Consts { acc: 0.046875, dec: 0.5, frc: 0.046875, top: 6.0, air: 0.09375, grv: 0.21875, jmp: 6.5, release: 4.0 };
const WET: Consts =
    Consts { acc: 0.0234375, dec: 0.25, frc: 0.0234375, top: 3.0, air: 0.046875, grv: 0.0625, jmp: 3.5, release: 2.0 };
/// Super Sonic's, on land and underwater (Sonic 2's values).
const SUPER: Consts = Consts { acc: 0.1875, dec: 1.0, top: 10.0, air: 0.375, jmp: 8.0, ..DRY };
const SUPER_WET: Consts = Consts { acc: 0.09375, dec: 0.5, top: 5.0, air: 0.1875, ..WET };

const SLOPE: f32 = 0.125;
const SLOPE_ROLL_UP: f32 = 0.078125;
const SLOPE_ROLL_DOWN: f32 = 0.3125;
const ROLL_DEC: f32 = 0.125;
const MAX_SPEED: f32 = 16.0;
const MAX_FALL: f32 = 16.0;
/// Fastest a platform carries him (guide px per frame): bits of a smashed
/// crate flying off do not take him with them through the floor.
const MAX_CARRY: f32 = 6.0;
/// Below this ground speed he slips off walls and ceilings.
const SLIP_SPEED: f32 = 2.5;
/// Frames of no steering after slipping.
const SLIP_LOCK: u32 = 30;
/// Speed needed to start a roll, and below which a roll ends.
const ROLL_START: f32 = 1.03125;
const ROLL_END: f32 = 0.5;
/// Push sensors reach this far from his centre.
const PUSH: f32 = 10.0;
/// Size: half widths and half heights standing (Sonic) and curled up.
const STAND: (f32, f32) = (9.0, 19.0);
const BALL: (f32, f32) = (7.0, 14.0);

/// How long (frames) landing on his feet, catching a breath and turning
/// super show on a sprite sheet; the speed from which he runs flat out.
const LANDING: u32 = 10;
const BREATH: u32 = 24;
const TRANSFORMING: u32 = 30;
const FULL_SPEED: f32 = 10.0;

/// A character's half width and half height (guide px), standing or
/// curled up.
pub fn body_radii(c: Character, ball: bool) -> (f32, f32) {
    if ball {
        BALL
    } else {
        c.stand()
    }
}

/// Launch speed of a spring (a surface with bounce 1).
const SPRING: f32 = 10.0;
/// Sensors start this far behind his centre (guide px).
const LIFT: f32 = 8.0;
/// Grounded frames on ordinary ground before loop layers reset.
const LAYER_RESET: u32 = 40;

/// What one of the world's colliders is to Sonic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// 0: it does not move when pushed (walls, pinned objects).
    pub mass: f32,
    pub bounce: f32,
    pub friction: f32,
    /// Loops: 0 always solid, 1 only on the way in, 2 only on the way out,
    /// 3 always solid and switches to the way out (the top of a loop).
    pub layer: u8,
    /// Breaks when he hits it curled up.
    pub breakable: bool,
    /// Conveyor speed (guide px per frame, positive to the right): it
    /// launches him like a dash panel.
    pub conveyor: f32,
}

impl Default for Ground {
    fn default() -> Self {
        Ground { mass: 0.0, bounce: 0.0, friction: 0.5, layer: 0, breakable: false, conveyor: 0.0 }
    }
}

/// Buttons held this frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    /// Jump held, and pressed since the last frame.
    pub jump: bool,
    pub jump_pressed: bool,
    /// The action button (Amy's hammer) held, and pressed since the last frame.
    pub action: bool,
    pub action_pressed: bool,
}

/// Things that happened during a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Jump,
    Roll,
    /// A spin-dash rev.
    Rev,
    /// The spin dash let go.
    Dash,
    Skid,
    Land,
    Spring,
    Splash,
    /// Push a body at `at` (world px) by `impulse` (mass × guide px per frame, y down).
    Push {
        collider: ColliderHandle,
        at: Vec2,
        impulse: Vec2,
    },
    /// Standing on a body at `at`.
    Stand {
        collider: ColliderHandle,
        at: Vec2,
    },
    /// Curled up, he smashed something breakable at `at`.
    Break {
        collider: ColliderHandle,
        at: Vec2,
    },
    /// Tails flaps (flying), Knuckles starts gliding or grabs a wall, Amy
    /// swings her hammer.
    Flap,
    Glide,
    Grab,
    Hammer,
    /// Turned super.
    Transform,
    /// Sonic.exe vanished from `from` (world px) and reappeared where he is.
    Teleport {
        from: Vec2,
    },
    /// A second jump, a dash through the air (at something, or not), a
    /// stomp begun and its landing.
    DoubleJump,
    AirDash,
    Stomp,
    Stomped,
    /// Bounced up off the ground (the bounce move), an insta-shield's
    /// flash, a boost begun, a kick off a wall on this side (±1).
    Bounce,
    InstaShield,
    Boost,
    WallJump {
        side: f32,
    },
    /// Something thrown from `from` (world px), this way (±1), this fast
    /// (guide px a frame).
    Shoot {
        from: Vec2,
        dir: f32,
        speed: f32,
    },
}

/// A sensor's find.
#[derive(Clone, Copy, Debug)]
struct Hit {
    collider: ColliderHandle,
    /// Distance from the sensor's origin (guide px).
    dist: f32,
    /// Where (world px) and the surface normal (y down).
    point: Vec2,
    normal: Vec2,
    ground: Ground,
}

#[derive(Clone, Debug)]
pub struct Sonic {
    /// Centre, in world pixels.
    pub pos: Vec2,
    pub xsp: f32,
    pub ysp: f32,
    /// Speed along the ground.
    pub gsp: f32,
    /// Ground angle (rad, anticlockwise, 0 on flat ground).
    pub angle: f32,
    pub grounded: bool,
    pub rolling: bool,
    /// In the air curled up after a jump.
    pub jumping: bool,
    pub crouching: bool,
    pub looking_up: bool,
    pub skidding: bool,
    pub pushing: bool,
    /// Revs of a spin dash being charged.
    pub spindash: Option<f32>,
    /// 1 facing right, -1 left.
    pub facing: f32,
    pub underwater: bool,
    control_lock: u32,
    /// On the way out of a loop.
    layer_out: bool,
    layer_timer: u32,
    /// What he stands on, and how fast that point moves (guide px per frame).
    pub on: Option<ColliderHandle>,
    carry: Vec2,
    /// Where he comes back after falling out of the world.
    pub spawn: Vec2,
    /// Animation clocks: running legs, and the ball's spin.
    pub stride: f32,
    pub spin: f32,
    /// Sprite animation clock (frames of the current animation) and
    /// frames spent standing idle.
    pub anim: f32,
    /// What he is doing for the sprite sheets (the first of [`Sonic::poses`]),
    /// for how many frames, and `anim` when it began.
    pub pose: &'static str,
    pub pose_frames: u32,
    pub pose_anim: f32,
    pub idle: u32,
    /// Knocked back by a hit: no control until he lands.
    pub hurt: bool,
    /// Lost a life: he flies up and falls through everything.
    pub dead: bool,
    /// Speed shoes (a monitor): twice as fast.
    pub shoes: bool,
    /// Super: faster, jumps higher, nothing hurts him (the game drains his
    /// rings). He turns super jumping again in the air when he can.
    pub super_form: bool,
    pub can_super: bool,
    /// Who this is, and their own moves (see [`moves`]).
    pub character: Character,
    /// Tails: frames flown since taking off (tired after 8 s).
    pub flying: Option<u32>,
    flap: bool,
    /// Knuckles: gliding at this speed, falling after letting go, sliding
    /// along the ground after landing from a glide.
    pub gliding: Option<f32>,
    pub dropping: bool,
    pub sliding: bool,
    /// Knuckles: holding on to a wall on this side (1 right, -1 left), and
    /// pulling himself up over its top (frames, from, to).
    pub climbing: Option<f32>,
    pub climb_up: Option<(u32, Vec2, Vec2)>,
    /// Amy: frames into a hammer swing, and whether it is the spin in the air.
    pub hammer: Option<u32>,
    pub hammer_air: bool,
    /// Sonic.exe: frames since he teleported (while it shows), and whether
    /// this jump's teleport is used.
    pub warp: Option<u32>,
    pub warped: bool,
    /// Standing still at the edge of what he stands on: the side the drop
    /// is on (sheets have him balance, facing it).
    pub balancing: Option<f32>,
    /// Frames since he landed on his feet from a fall (not curled up).
    pub landing: Option<u32>,
    /// Frames since he caught a breath from a big bubble.
    pub breath: Option<u32>,
    /// Frames into turning super.
    pub transforming: Option<u32>,
    /// He lost his life to the water.
    pub drowned: bool,
    /// The act is cleared: standing still, he cheers.
    pub cheering: bool,
    /// How he moves and his moves (see [`kit`]).
    pub kit: kit::Kit,
    /// The moves used this jump (one bit each, by their place in the kit).
    used: u8,
    /// How long a flight lasts (frames), and whether a glide grabs walls.
    fly_time: u32,
    glide_climb: bool,
    /// Frames into a second jump (for the drawing), a dash through the
    /// air, and a throw.
    pub doubled: Option<u32>,
    pub dashing: Option<u32>,
    pub throwing: Option<u32>,
    /// Homing in on this (world px).
    pub homing: Option<Vec2>,
    /// Stomping down at this speed.
    pub stomping: Option<f32>,
    /// What a homing attack can go for (world px): badniks and monitors,
    /// told him by the game.
    pub targets: Vec<Vec2>,
    /// A drop dash: frames charged (jump held since pressing it again),
    /// and its speed.
    pub drop_charge: Option<u32>,
    drop_speed: f32,
    /// A peel out: frames revved (standing, the action button held), and
    /// its speed.
    pub peeling: Option<u32>,
    peel_speed: f32,
    /// Frames into an insta-shield.
    pub shielding: Option<u32>,
    /// Bouncing down, to go up this fast off the ground; and up off a
    /// bounce (letting go of jump does not cut it short).
    pub bouncing: Option<f32>,
    bounced: bool,
    /// Frames since kicking off a wall (for the drawing).
    pub kicked: Option<u32>,
    /// Boosting, and the boost left (frames).
    pub boosting: bool,
    pub boost_left: f32,
}

/// A ring magnet: how close rings must be to fly to him (guide px, as
/// Sonic 3's lightning shield), and how fast they come (guide px a frame).
pub const MAGNET: f32 = 64.0;
pub const MAGNET_PULL: f32 = 8.0;

/// Unit vector "down" for his feet in each ground mode.
fn mode_down(angle: f32) -> Vec2 {
    let deg = angle.to_degrees().rem_euclid(360.0);
    if deg <= 45.0 || deg >= 315.0 {
        vec2(0.0, 1.0)
    } else if deg < 135.0 {
        vec2(1.0, 0.0)
    } else if deg <= 225.0 {
        vec2(0.0, -1.0)
    } else {
        vec2(-1.0, 0.0)
    }
}

/// Ground angle of a surface with this normal (world px, y down).
fn angle_of(n: Vec2) -> f32 {
    (-n.x).atan2(-n.y).rem_euclid(std::f32::consts::TAU)
}

fn degrees(angle: f32) -> f32 {
    angle.to_degrees().rem_euclid(360.0)
}

/// Is this collider solid for Sonic right now?
type Env<'a> = &'a dyn Fn(ColliderHandle) -> Option<Ground>;

impl Sonic {
    pub fn new(at: Vec2) -> Self {
        Sonic {
            pos: at,
            xsp: 0.0,
            ysp: 0.0,
            gsp: 0.0,
            angle: 0.0,
            grounded: false,
            rolling: false,
            jumping: false,
            crouching: false,
            looking_up: false,
            skidding: false,
            pushing: false,
            spindash: None,
            facing: 1.0,
            underwater: false,
            control_lock: 0,
            layer_out: false,
            layer_timer: 0,
            on: None,
            carry: Vec2::ZERO,
            spawn: at,
            stride: 0.0,
            spin: 0.0,
            anim: 0.0,
            pose: "idle",
            pose_frames: 0,
            pose_anim: 0.0,
            idle: 0,
            hurt: false,
            dead: false,
            shoes: false,
            super_form: false,
            can_super: false,
            character: Character::Sonic,
            flying: None,
            flap: false,
            gliding: None,
            dropping: false,
            sliding: false,
            climbing: None,
            climb_up: None,
            hammer: None,
            hammer_air: false,
            balancing: None,
            landing: None,
            breath: None,
            transforming: None,
            drowned: false,
            cheering: false,
            warp: None,
            warped: false,
            kit: kit::Kit::default(),
            used: 0,
            fly_time: 480,
            glide_climb: true,
            doubled: None,
            dashing: None,
            throwing: None,
            homing: None,
            stomping: None,
            targets: vec![],
            drop_charge: None,
            drop_speed: 8.0,
            peeling: None,
            peel_speed: 12.0,
            shielding: None,
            bouncing: None,
            bounced: false,
            kicked: None,
            boosting: false,
            boost_left: f32::INFINITY,
        }
    }

    /// `character` standing at `at`.
    pub fn as_character(at: Vec2, character: Character) -> Self {
        Sonic { character, kit: character.kit(), ..Sonic::new(at) }
    }

    /// Moved by `-d` px (the world's origin moved by `d`).
    pub fn shift(&mut self, d: Vec2) {
        self.pos -= d;
        self.spawn -= d;
        if let Some((_, a, b)) = &mut self.climb_up {
            *a -= d;
            *b -= d;
        }
        if let Some(h) = &mut self.homing {
            *h -= d;
        }
        for t in &mut self.targets {
            *t -= d;
        }
    }

    /// Back at `at` after losing a life: the same character, fresh.
    pub fn reborn(&mut self, at: Vec2) {
        *self = Sonic::as_character(at, self.character);
    }

    /// Hit: knocked up and away from `from_x` (world px).
    pub fn knock(&mut self, from_x: f32) {
        let away = if self.pos.x < from_x { -1.0 } else { 1.0 };
        self.leave_ground();
        self.hurt = true;
        self.rolling = false;
        self.jumping = false;
        self.spindash = None;
        self.end_moves();
        self.xsp = 2.0 * away;
        self.ysp = -4.0;
    }

    /// Out of rings and hit (or fallen): up he goes, and down through everything.
    pub fn die(&mut self) {
        self.leave_ground();
        self.dead = true;
        self.hurt = false;
        self.rolling = false;
        self.jumping = false;
        self.spindash = None;
        self.end_moves();
        self.xsp = 0.0;
        self.ysp = -7.0;
    }

    /// Bounced off something he destroyed in the air.
    pub fn rebound(&mut self) {
        if self.grounded {
            return;
        }
        // Out of a homing attack: up off it, every move ready again (to
        // go for the next one).
        if self.homing.take().is_some() || self.dashing.take().is_some() {
            self.xsp *= 0.25;
            self.ysp = -5.5;
            self.jumping = true;
            self.used = 0;
            return;
        }
        if self.ysp > 0.0 {
            self.ysp = -self.ysp;
        } else {
            self.ysp += 1.0;
        }
    }

    /// Attacking: curled up (rolling, jumping, spin dash), gliding, or
    /// swinging the hammer.
    pub fn attacking(&self) -> bool {
        self.is_ball() || self.gliding.is_some() || self.hammer_hits() || self.boosting
    }

    /// Goes through breakable things and bowls over what moves: curled up,
    /// or boosting.
    fn smashes(&self) -> bool {
        self.is_ball() || self.boosting
    }

    /// Back to where he started, standing still.
    pub fn respawn(&mut self) {
        *self = Sonic { facing: self.facing, ..Sonic::as_character(self.spawn, self.character) };
    }

    /// Curled up (smaller sensors).
    pub fn is_ball(&self) -> bool {
        self.rolling || self.jumping || self.spindash.is_some()
    }

    /// Half width and half height (guide px).
    pub fn radii(&self) -> (f32, f32) {
        if self.is_ball() {
            BALL
        } else {
            self.character.stand()
        }
    }

    /// Speed in world pixels per second.
    pub fn velocity_px(&self) -> Vec2 {
        vec2(self.xsp, self.ysp) * SCALE * FPS
    }

    /// Thrown by the pointer (or anything else): airborne at this velocity
    /// (world px per second).
    pub fn throw(&mut self, at: Vec2, velocity: Vec2) {
        self.pos = at;
        let v = velocity / (SCALE * FPS);
        (self.xsp, self.ysp) = (v.x.clamp(-MAX_SPEED, MAX_SPEED), v.y.clamp(-MAX_SPEED, MAX_SPEED));
        self.grounded = false;
        self.jumping = false;
        self.rolling = false;
        self.spindash = None;
        self.on = None;
        self.end_moves();
    }

    /// Curl up (or stand up) on the ground, keeping his feet where they are.
    fn curl(&mut self, ball: bool) {
        let before = self.radii().1;
        let after = if ball { BALL.1 } else { self.character.stand().1 };
        if self.grounded {
            self.pos += mode_down(self.angle) * (before - after) * SCALE;
        }
    }

    fn solid(&self, g: &Ground) -> bool {
        match g.layer {
            1 => !self.layer_out,
            2 => self.layer_out,
            _ => true,
        }
    }

    /// Cast a sensor from `from` (world px) along `dir` for `len` guide px.
    fn cast(&self, world: &PhysWorld, env: Env, from: Vec2, dir: Vec2, len: f32) -> Option<Hit> {
        self.cast_skipping(world, env, from, dir, len, None)
    }

    /// Like [`Sonic::cast`], but a sensor that starts inside something
    /// that moves (a crate fallen on him) looks past it for the ground.
    fn cast_past(&self, world: &PhysWorld, env: Env, from: Vec2, dir: Vec2, len: f32) -> Option<Hit> {
        let hit = self.cast(world, env, from, dir, len)?;
        if hit.dist > 0.0 || hit.ground.mass <= 0.0 {
            return Some(hit);
        }
        self.cast_skipping(world, env, from, dir, len, Some(hit.collider))
    }

    fn cast_skipping(
        &self,
        world: &PhysWorld,
        env: Env,
        from: Vec2,
        dir: Vec2,
        len: f32,
        skip: Option<ColliderHandle>,
    ) -> Option<Hit> {
        let solid = |c: ColliderHandle| env(c).filter(|g| self.solid(g));
        let pred = |h: ColliderHandle, _: &Collider| solid(h).is_some();
        let mut filter = QueryFilter::default().exclude_sensors().predicate(&pred);
        filter.exclude_collider = skip;
        let (x, y) = to_phys(from.x, from.y);
        let (c, toi, n) = world.cast_ray(Point::new(x, y), vector![dir.x, -dir.y], len * SCALE / PPM, filter)?;
        let p = Point::new(x, y) + vector![dir.x, -dir.y] * toi;
        Some(Hit {
            collider: c,
            dist: toi * PPM / SCALE,
            point: to_screen(p.x, p.y),
            normal: vec2(n.x, -n.y).normalize_or(-dir),
            ground: solid(c).unwrap_or_default(),
        })
    }

    /// Standing at the edge of what he stands on: nothing under his middle,
    /// but under one foot. Returns the side the drop is on.
    fn edge(&self, world: &PhysWorld, env: Env) -> Option<f32> {
        let (wr, hr) = self.radii();
        let down = vec2(0.0, 1.0);
        let back = self.pos - down * LIFT * SCALE;
        let reach = hr + LIFT + 6.0;
        let floor_at =
            |dx: f32| self.cast_past(world, env, back + vec2(dx, 0.0), down, reach).is_some_and(|h| h.dist > 0.0);
        if floor_at(0.0) {
            return None;
        }
        match (floor_at(-wr * SCALE), floor_at(wr * SCALE)) {
            (true, false) => Some(1.0),
            (false, true) => Some(-1.0),
            _ => None,
        }
    }

    /// The nearer of the two floor sensors (A and B) along `down`, reaching
    /// `extra` guide px past his feet; its distance is measured from his feet.
    /// Sensors start this far behind his centre, so that sunk a little
    /// into the ground he still finds it (and comes back out).
    fn floor(&self, world: &PhysWorld, env: Env, down: Vec2, extra: f32, deepest: f32) -> Option<Hit> {
        let (wr, hr) = self.radii();
        let side = vec2(-down.y, down.x);
        let back = self.pos - down * LIFT * SCALE;
        [-1.0, 1.0]
            .into_iter()
            .filter_map(|k| self.cast_past(world, env, back + side * k * wr * SCALE, down, hr + LIFT + extra))
            .filter(|h| h.dist > 0.0)
            .map(|h| Hit { dist: h.dist - hr - LIFT, ..h })
            .filter(|h| h.dist >= -deepest)
            .min_by(|a, b| a.dist.total_cmp(&b.dist))
    }

    /// One 60 Hz frame. `water` is the water surface (world px), `gravity`
    /// the world's gravity relative to Earth's.
    pub fn frame(&mut self, world: &PhysWorld, env: Env, input: Input, water: Option<f32>, gravity: f32) -> Vec<Event> {
        let mut events = vec![];
        if self.dead {
            self.ysp = (self.ysp + DRY.grv).min(MAX_FALL);
            self.pos += vec2(self.xsp, self.ysp) * SCALE;
            return events;
        }
        let under = water.is_some_and(|w| self.pos.y > w);
        if under != self.underwater {
            self.underwater = under;
            if under {
                self.xsp *= 0.5;
                self.gsp *= 0.5;
                self.ysp *= 0.25;
            } else if !self.grounded && self.ysp < 0.0 {
                self.ysp = (self.ysp * 2.0).max(-MAX_SPEED);
            }
            events.push(Event::Splash);
        }
        let c = if self.underwater && self.super_form {
            SUPER_WET
        } else if self.underwater {
            WET
        } else if self.super_form {
            SUPER
        } else if self.shoes {
            Consts { acc: 0.09375, frc: 0.09375, top: 12.0, air: 0.1875, ..DRY }
        } else {
            DRY
        };
        let k = self.kit.physics;
        let c = Consts {
            acc: c.acc * k.accel,
            top: c.top * k.speed,
            air: c.air * k.air,
            grv: c.grv * k.gravity,
            jmp: c.jmp * k.jump,
            release: c.release * k.jump,
            ..c
        };
        let grv = if self.hurt { 0.1875 } else { c.grv } * gravity.max(0.0);
        let input = if self.hurt { Input::default() } else { input };
        let (was_grounded, was_ball) = (self.grounded, self.is_ball());
        if self.climbing.is_some() || self.climb_up.is_some() {
            self.climb_frame(world, env, input, &mut events);
        } else if self.grounded {
            self.ground_frame(world, env, input, c, &mut events);
        } else {
            self.air_frame(world, env, input, c, (grv, gravity.max(0.0)), &mut events);
        }
        self.boost_frame(input, c.top, &mut events);
        // Revving a peel out, his legs go faster and faster.
        let pace = self.peeling.map_or(self.gsp.abs(), |t| (t as f32 * 0.4).min(12.0));
        self.stride += pace.max(0.6) * 0.07;
        // The games hold each frame for (8 − speed) frames, (4 − speed) curled up.
        let speed = if self.grounded { self.gsp.abs() } else { self.xsp.abs() };
        let hold = if let Some(hold) = self.move_hold() {
            hold
        } else if self.spindash.is_some() {
            0.0
        } else if self.is_ball() {
            (4.0 - speed).max(0.0)
        } else {
            (8.0 - speed).max(0.0)
        };
        self.anim += 1.0 / (hold + 1.0);
        let still = self.grounded && self.gsp == 0.0 && !self.crouching && !self.looking_up && !self.is_ball();
        // What sprite sheets may show: landing, a breath, turning super, a ledge.
        let landed = !was_grounded && self.grounded && !was_ball && self.climbing.is_none();
        self.landing =
            if landed { Some(0) } else { self.landing.map(|t| t + 1).filter(|&t| t < LANDING && self.grounded) };
        self.breath = self.breath.map(|t| t + 1).filter(|&t| t < BREATH);
        self.transforming = self.transforming.map(|t| t + 1).filter(|&t| t < TRANSFORMING);
        self.balancing = if still && self.angle.sin().abs() < 0.2 { self.edge(world, env) } else { None };
        self.idle = if still { self.idle + 1 } else { 0 };
        self.spin += if self.grounded { self.gsp } else { self.xsp.abs().max(4.0) * self.facing } * 0.12;
        let pose = self.poses()[0];
        if pose == self.pose {
            self.pose_frames += 1;
        } else {
            (self.pose, self.pose_frames, self.pose_anim) = (pose, 0, self.anim);
        }
        events
    }

    /// The sprite sheet animations his state calls for, the likeliest
    /// first: a sheet draws the first it has (else walking, else standing).
    pub fn poses(&self) -> Vec<&'static str> {
        let mut out = Vec::with_capacity(4);
        for (when, name) in [
            (self.dead && self.drowned, "drown"),
            (self.dead, "dead"),
            (self.hurt || self.dead, "hurt"),
            (self.transforming.is_some(), "transform"),
            (self.breath.is_some(), "breathe"),
            (self.climb_up.is_some(), "climb_up"),
            (self.climbing.is_some(), "climb"),
            (self.gliding.is_some(), "glide"),
            (self.sliding, "slide"),
            (self.dropping, "drop"),
            (self.flying.is_some() && self.tired(), "fly_tired"),
            (self.flying.is_some(), "fly"),
            (self.hammer.is_some() && self.hammer_air, "hammer_air"),
            (self.hammer.is_some() && !self.hammer_air, "hammer"),
            (self.warp.is_some(), "warp"),
            (self.stomping.is_some(), "stomp"),
            (self.dashing.is_some() || self.homing.is_some(), "air_dash"),
            (self.throwing.is_some(), "throw"),
            (self.doubled.is_some(), "double_jump"),
            (self.spindash.is_some(), "spindash"),
            (self.shielding.is_some(), "insta_shield"),
            (self.drop_charge.is_some_and(|f| f >= moves::DROP_READY), "drop_dash"),
            (self.bouncing.is_some(), "bounce"),
            (self.kicked.is_some(), "wall_jump"),
            (self.boosting, "boost"),
            (self.peeling.is_some(), "peel_out"),
        ] {
            if when {
                out.push(name);
            }
        }
        // Revving a peel out looks like running flat out.
        if self.peeling.is_some() {
            out.extend(["full_speed", "run", "walk"]);
            return out;
        }
        let speed = if self.grounded { self.gsp.abs() } else { self.xsp.abs() };
        if self.is_ball() {
            out.push("roll");
            return out;
        }
        if !self.grounded && self.ysp < 0.0 {
            out.push("spring");
            return out;
        }
        if !self.grounded {
            out.push("fall");
        } else if self.landing.is_some() {
            out.push("land");
        }
        if self.skidding {
            out.push("skid");
        } else if self.pushing {
            out.push("push");
        } else if self.crouching {
            out.push("crouch");
        } else if self.looking_up {
            out.push("look_up");
        } else if self.grounded && speed == 0.0 {
            for (when, name) in
                [(self.cheering, "victory"), (self.balancing.is_some(), "balance"), (self.idle > 180, "bored")]
            {
                if when {
                    out.push(name);
                }
            }
            out.push("idle");
        } else {
            if self.grounded && speed >= FULL_SPEED {
                out.push("full_speed");
            }
            if speed >= 6.0 {
                out.push("run");
            }
            out.push("walk");
        }
        out
    }

    fn ground_frame(&mut self, world: &PhysWorld, env: Env, input: Input, c: Consts, events: &mut Vec<Event>) {
        // Carried by what he stands on.
        self.pos += self.carry * SCALE;
        let ground = self.on.and_then(env).unwrap_or_default();
        let grip = (ground.friction / 0.5).clamp(0.12, 1.0);
        let (sin, cos) = self.angle.sin_cos();
        let input = self.ground_moves(world, env, input, events);

        // Spin dash: rev with jump while crouching, let go of ↓ to dash.
        if let Some(rev) = self.spindash {
            if !input.down {
                self.spindash = None;
                self.rolling = true;
                self.gsp = (8.0 + rev.floor() / 2.0) * self.facing;
                events.push(Event::Dash);
            } else {
                let mut rev = rev;
                if input.jump_pressed {
                    rev = (rev + 2.0).min(8.0);
                    events.push(Event::Rev);
                }
                rev -= (rev / 0.125).floor() / 256.0;
                self.spindash = Some(rev);
                self.gsp = 0.0;
                self.stick(world, env, events);
                return;
            }
        }
        if input.jump_pressed {
            if self.crouching && self.gsp.abs() < 0.5 && self.kit.spin_dash {
                self.curl(true);
                self.spindash = Some(2.0);
                events.push(Event::Rev);
                return;
            }
            // Jump straight out from the surface.
            let jmp = c.jmp;
            self.used = 0;
            self.xsp -= jmp * sin;
            self.ysp -= jmp * cos;
            self.grounded = false;
            self.jumping = true;
            self.rolling = false;
            self.crouching = false;
            self.on = None;
            self.carry = Vec2::ZERO;
            events.push(Event::Jump);
            return;
        }

        // Slope factor.
        let slope = if !self.rolling {
            SLOPE
        } else if self.gsp.signum() == sin.signum() {
            SLOPE_ROLL_UP
        } else {
            SLOPE_ROLL_DOWN
        };
        if self.gsp != 0.0 || sin.abs() > 0.35 {
            self.gsp -= slope * sin;
        }

        let locked = self.control_lock > 0;
        self.control_lock = self.control_lock.saturating_sub(1);
        let (left, right) = if locked { (false, false) } else { (input.left, input.right) };
        let was_skidding = self.skidding;
        self.skidding = false;
        if self.rolling {
            if left && self.gsp > 0.0 {
                self.gsp -= ROLL_DEC * grip;
            }
            if right && self.gsp < 0.0 {
                self.gsp += ROLL_DEC * grip;
            }
            // Holding the way he rolls keeps his speed (the momentum); let
            // go and he slows down as in the games.
            let onward = (right && self.gsp > 0.0) || (left && self.gsp < 0.0);
            if !onward {
                self.gsp -= self.gsp.abs().min(c.frc * 0.5 * grip) * self.gsp.signum();
            }
            if self.gsp.abs() < ROLL_END {
                self.curl(false);
                self.rolling = false;
            }
        } else {
            let flat = mode_down(self.angle).y > 0.5;
            self.crouching = input.down && self.gsp.abs() < ROLL_START && flat;
            self.looking_up = input.up && self.gsp == 0.0 && !self.crouching && flat;
            if self.crouching {
                self.gsp -= self.gsp.abs().min(c.frc * grip) * self.gsp.signum();
            } else if left || right {
                let d = if right { 1.0 } else { -1.0 };
                if self.gsp * d < 0.0 {
                    // Braking (skidding at speed).
                    self.skidding = self.gsp.abs() >= 4.0 && flat;
                    self.gsp += c.dec * grip * d;
                    if self.gsp * d > 0.0 {
                        self.gsp = 0.5 * d;
                    }
                } else if self.gsp.abs() < c.top {
                    self.gsp = (self.gsp + c.acc * grip.sqrt() * d).clamp(-c.top, c.top);
                }
                if self.gsp * d >= 0.0 {
                    self.facing = d;
                }
            } else {
                self.gsp -= self.gsp.abs().min(c.frc * grip) * self.gsp.signum();
            }
            if input.down && self.gsp.abs() >= ROLL_START && !locked && self.kit.roll {
                self.curl(true);
                self.rolling = true;
                events.push(Event::Roll);
            }
        }
        if self.skidding && !was_skidding {
            events.push(Event::Skid);
        }
        // Dash panels (conveyors) send him off at their speed.
        if ground.conveyor > 0.0 && self.gsp < ground.conveyor {
            self.gsp = ground.conveyor;
            self.facing = 1.0;
        } else if ground.conveyor < 0.0 && self.gsp > ground.conveyor {
            self.gsp = ground.conveyor;
            self.facing = -1.0;
        }
        self.gsp = self.gsp.clamp(-MAX_SPEED, MAX_SPEED);
        self.xsp = self.gsp * cos;
        self.ysp = -self.gsp * sin;

        // Move in steps short enough not to pass through thin things.
        let step = vec2(self.xsp, self.ysp);
        let n = (step.abs().max_element() / 6.0).ceil().max(1.0) as usize;
        self.pushing = false;
        for _ in 0..n {
            self.pos += step * SCALE / n as f32;
            self.push_walls(world, env, input, events);
            if !self.stick(world, env, events) || !self.grounded {
                return;
            }
        }

        // Too slow on a wall or a ceiling: slip off.
        let deg = degrees(self.angle);
        if self.control_lock == 0 && self.gsp.abs() < SLIP_SPEED && (46.0..=315.0).contains(&deg) {
            self.control_lock = SLIP_LOCK;
            // Too slow for a loop: let him out the other side instead of
            // trapping him in it.
            if self.on.and_then(env).is_some_and(|g| g.layer == 1) {
                self.layer_out = true;
                self.layer_timer = 0;
            }
            if (91.0..=269.0).contains(&deg) {
                self.leave_ground();
            }
        }
    }

    /// Follow the floor; false (and airborne) when there is none.
    fn stick(&mut self, world: &PhysWorld, env: Env, events: &mut Vec<Event>) -> bool {
        let down = mode_down(self.angle);
        let Some(hit) = self.floor(world, env, down, 16.0, 14.0) else {
            self.leave_ground();
            return false;
        };
        let tolerance = (self.xsp.abs().max(self.ysp.abs()) + 4.0).min(14.0);
        if hit.dist > tolerance {
            self.leave_ground();
            return false;
        }
        self.pos += down * hit.dist * SCALE;
        self.angle = angle_of(hit.normal);
        // Springs launch him off whatever way they face.
        if hit.ground.bounce >= 0.6 {
            self.spring(hit, events);
            return false;
        }
        self.land_on(world, hit, events);
        true
    }

    fn leave_ground(&mut self) {
        self.grounded = false;
        self.on = None;
        self.crouching = false;
        self.looking_up = false;
        self.skidding = false;
        // Momentum carried from the platform.
        self.xsp += self.carry.x;
        self.ysp += self.carry.y;
        self.carry = Vec2::ZERO;
    }

    /// Note what he stands on (layers, riding, weight).
    fn land_on(&mut self, world: &PhysWorld, hit: Hit, events: &mut Vec<Event>) {
        self.on = Some(hit.collider);
        match hit.ground.layer {
            3 => {
                self.layer_out = true;
                self.layer_timer = 0;
            }
            0 => {
                self.layer_timer += 1;
                if self.layer_timer > LAYER_RESET {
                    self.layer_out = false;
                }
            }
            _ => self.layer_timer = 0,
        }
        self.carry = Vec2::ZERO;
        if hit.ground.mass > 0.0 {
            events.push(Event::Stand { collider: hit.collider, at: hit.point });
        }
        if let Some(b) = world.colliders.get(hit.collider).and_then(|c| c.parent()).and_then(|b| world.bodies.get(b)) {
            if !b.is_fixed() {
                let (x, y) = to_phys(hit.point.x, hit.point.y);
                let v = b.velocity_at_point(&Point::new(x, y));
                self.carry = (vec2(v.x, -v.y) * PPM / (SCALE * FPS)).clamp_length_max(MAX_CARRY);
            }
        }
    }

    fn spring(&mut self, hit: Hit, events: &mut Vec<Event>) {
        // A spring lying flat (or its rounded end) launches straight up.
        let hit = if hit.normal.y < -0.5 { Hit { normal: vec2(0.0, -1.0), ..hit } } else { hit };
        let v = vec2(self.xsp, self.ysp);
        let into = (-v.dot(hit.normal)).max(0.0);
        let out = (into * hit.ground.bounce).max(SPRING * hit.ground.bounce.min(1.6));
        let v = v + hit.normal * (into + out);
        (self.xsp, self.ysp) = (v.x, v.y);
        self.grounded = false;
        self.jumping = false;
        self.rolling = false;
        self.on = None;
        self.carry = Vec2::ZERO;
        events.push(Event::Spring);
    }

    /// Momentum shared with a body he runs into: returns his speed along
    /// `dir` afterwards.
    fn shove(&self, world: &PhysWorld, hit: &Hit, dir: Vec2, speed: f32, events: &mut Vec<Event>) -> f32 {
        // Curled up, he goes straight through breakable things.
        if hit.ground.breakable && self.smashes() {
            events.push(Event::Break { collider: hit.collider, at: hit.point });
            return speed;
        }
        let m = hit.ground.mass;
        if m <= 0.0 || speed <= 0.0 {
            return 0.0;
        }
        let (x, y) = to_phys(hit.point.x, hit.point.y);
        let vb = world
            .colliders
            .get(hit.collider)
            .and_then(|c| c.parent())
            .and_then(|b| world.bodies.get(b))
            .map(|b| b.velocity_at_point(&Point::new(x, y)))
            .map_or(0.0, |v| vec2(v.x, -v.y).dot(dir) * PPM / (SCALE * FPS));
        if vb >= speed {
            return speed;
        }
        let shared = (MASS * speed + m * vb) / (MASS + m);
        // Curled up he bowls things over.
        let target = if self.smashes() { 2.0 * shared - vb } else { shared };
        events.push(Event::Push { collider: hit.collider, at: hit.point, impulse: dir * m * (target - vb) });
        shared
    }

    /// Push sensors on the ground: stop at walls, shove what moves.
    fn push_walls(&mut self, world: &PhysWorld, env: Env, input: Input, events: &mut Vec<Event>) {
        if self.gsp == 0.0 {
            return;
        }
        let (sin, cos) = self.angle.sin_cos();
        let dir = vec2(cos, -sin) * self.gsp.signum();
        let down = vec2(sin, cos);
        // Low on flat ground, so small steps count as walls.
        let low = if mode_down(self.angle).y > 0.5 && !self.is_ball() { 8.0 } else { 0.0 };
        let from = self.pos + down * low * SCALE;
        let Some(hit) = self.cast(world, env, from, dir, PUSH) else { return };
        // Only things in the way, not slopes he can run up.
        if hit.normal.dot(dir) > -0.6 {
            return;
        }
        // Side springs send him back the other way along the ground.
        if hit.ground.bounce >= 0.6 {
            let out = SPRING * hit.ground.bounce.min(1.6);
            self.gsp = -self.gsp.signum() * out;
            self.facing = self.gsp.signum();
            self.control_lock = 16;
            events.push(Event::Spring);
            return;
        }
        self.pos -= dir * (PUSH - hit.dist) * SCALE;
        let speed = self.shove(world, &hit, dir, self.gsp.abs(), events);
        self.gsp = speed * self.gsp.signum();
        self.pushing = (input.right && dir.x > 0.0) || (input.left && dir.x < 0.0);
    }

    /// `(grv, k)`: this frame's gravity, and the world's relative to Earth's.
    fn air_frame(
        &mut self,
        world: &PhysWorld,
        env: Env,
        input: Input,
        c: Consts,
        (grv, k): (f32, f32),
        events: &mut Vec<Event>,
    ) {
        self.crouching = false;
        self.looking_up = false;
        self.skidding = false;
        self.pushing = false;
        let steer = self.air_moves(world, env, input, c.jmp, events);
        if self.jumping && !input.jump && self.ysp < -c.release && !self.bounced {
            self.ysp = -c.release;
        }
        if steer && input.right {
            if self.xsp < c.top {
                self.xsp = (self.xsp + c.air).min(c.top);
            }
            self.facing = 1.0;
        } else if steer && input.left {
            if self.xsp > -c.top {
                self.xsp = (self.xsp - c.air).max(-c.top);
            }
            self.facing = -1.0;
        }
        // Air drag near the top of a jump, unless he pushes on the way he
        // goes: then he keeps his speed (the momentum) over a jump.
        let onward = (input.right && self.xsp > 0.0) || (input.left && self.xsp < 0.0);
        if steer && !onward && self.ysp < 0.0 && self.ysp > -4.0 {
            self.xsp -= (self.xsp / 0.125).trunc() / 256.0;
        }
        let step = vec2(self.xsp, self.ysp);
        let n = (step.abs().max_element() / 6.0).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.pos += step * SCALE / n as f32;
            if self.collide_air(world, env, events) {
                return;
            }
        }
        self.ysp = self.fall(grv, k);
        // Turn back upright.
        let a = (self.angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        self.angle = (a * 0.85).rem_euclid(std::f32::consts::TAU);
    }

    /// Walls, ceiling and landing. True when he landed.
    fn collide_air(&mut self, world: &PhysWorld, env: Env, events: &mut Vec<Event>) -> bool {
        for d in [-1.0f32, 1.0] {
            let dir = vec2(d, 0.0);
            if let Some(hit) = self.cast(world, env, self.pos, dir, PUSH) {
                self.pos.x -= d * (PUSH - hit.dist) * SCALE;
                if self.grab(&hit, d, events) {
                    return true;
                }
                if hit.ground.bounce >= 0.6 && self.xsp * d > 0.0 {
                    self.spring(hit, events);
                    continue;
                }
                if self.xsp * d > 0.0 {
                    let speed = self.shove(world, &hit, dir, self.xsp.abs(), events);
                    self.xsp = speed * d;
                }
            }
        }
        if self.ysp < 0.0 {
            let up = vec2(0.0, -1.0);
            // Only solid ground bumps his head (things that move do not).
            let ceiling = self.floor(world, env, up, 0.0, 14.0).filter(|h| h.dist < 0.0 && h.ground.mass <= 0.0);
            if let Some(hit) = ceiling {
                self.pos.y -= hit.dist * SCALE;
                let deg = degrees(angle_of(hit.normal));
                // Steep ceilings catch him running.
                if (91.0..=135.0).contains(&deg) || (225.0..=269.0).contains(&deg) {
                    self.angle = angle_of(hit.normal);
                    self.gsp = self.ysp * -self.angle.sin().signum();
                    self.grounded = true;
                    self.jumping = false;
                    self.land_on(world, hit, events);
                    return true;
                }
                self.ysp = 0.0;
            }
            return false;
        }
        let down = vec2(0.0, 1.0);
        // Coming down on a corner with his middle above its top as the
        // frame began (the wall sensors pass over it), he lands on it,
        // however far his feet are below the top: else he would slip into it.
        let deepest = (self.ysp + 8.0).max(self.radii().1 + self.ysp);
        let Some(hit) = self.floor(world, env, down, self.ysp + 2.0, deepest + LIFT) else { return false };
        if hit.dist > 0.0 || hit.dist < -deepest {
            return false;
        }
        self.pos.y += hit.dist * SCALE;
        self.angle = angle_of(hit.normal);
        // Landing curled up on something breakable smashes it and bounces him.
        if hit.ground.breakable && self.is_ball() {
            events.push(Event::Break { collider: hit.collider, at: hit.point });
            self.ysp = -self.ysp.max(4.0);
            return false;
        }
        if hit.ground.bounce >= 0.6 {
            self.spring(hit, events);
            return true;
        }
        // Bouncing: back up off it, every move ready again.
        if let Some(up) = self.bouncing.filter(|_| !self.hurt) {
            if hit.ground.mass > 0.0 {
                events.push(Event::Push { collider: hit.collider, at: hit.point, impulse: down * MASS * self.ysp });
            }
            let n = hit.normal;
            (self.xsp, self.ysp) = (self.xsp + n.x * up, n.y * up);
            self.bouncing = None;
            self.bounced = true;
            self.jumping = true;
            self.used = 0;
            events.push(Event::Bounce);
            return true;
        }
        // A drop dash charged: off rolling as he lands.
        let drop = self.drop_charge.filter(|&f| f >= moves::DROP_READY && !self.hurt).map(|_| self.drop_speed);
        // Ground speed from the landing, as in the guide.
        let deg = degrees(self.angle);
        let s = -self.angle.sin().signum();
        self.gsp = if deg <= 23.0 || deg >= 339.0 || self.xsp.abs() > self.ysp {
            self.xsp
        } else if deg <= 45.0 || deg >= 316.0 {
            self.ysp * 0.5 * s
        } else {
            self.ysp * s
        };
        if hit.ground.mass > 0.0 {
            events.push(Event::Push { collider: hit.collider, at: hit.point, impulse: down * MASS * self.ysp });
        }
        if self.hurt {
            // Landing after a hit: he stops dead.
            self.hurt = false;
            self.gsp = 0.0;
        }
        self.land_moves(events);
        self.grounded = true;
        self.jumping = false;
        self.rolling = false;
        self.control_lock = 0;
        self.land_on(world, hit, events);
        events.push(Event::Land);
        if let Some(speed) = drop {
            // As in Sonic Mania: going his way, a quarter of his speed on
            // top (up to half as much again); else the dash's own speed.
            let f = self.facing;
            self.gsp = if self.gsp * f > 0.0 { f * (self.gsp.abs() / 4.0 + speed).min(speed * 1.5) } else { f * speed };
            self.rolling = true;
            events.push(Event::Dash);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WALL_T;
    use crate::physics::borders::BorderMode;

    const W: f32 = 3000.0;
    const H: f32 = 900.0;

    fn floor_y() -> f32 {
        H - WALL_T * PPM
    }

    fn world() -> PhysWorld {
        let mut w = PhysWorld::new(-9.8, BorderMode::Walls, (W, H));
        w.refresh_queries();
        w
    }

    fn walls(_: ColliderHandle) -> Option<Ground> {
        Some(Ground::default())
    }

    fn standing(x: f32) -> Sonic {
        let mut s = Sonic::new(vec2(x, floor_y() - 19.0 * SCALE));
        s.grounded = true;
        s
    }

    fn run(s: &mut Sonic, w: &PhysWorld, env: Env, input: Input, frames: usize) -> Vec<Event> {
        (0..frames).flat_map(|_| s.frame(w, env, input, None, 1.0)).collect()
    }

    #[test]
    fn poses_follow_what_he_does_and_are_timed_from_their_start() {
        let w = world();
        let mut s = standing(300.0);
        run(&mut s, &w, &walls, Input::default(), 10);
        assert_eq!(s.poses(), ["idle"]);
        assert_eq!((s.pose, s.pose_frames), ("idle", 10));
        // Bored after a while, still standing below that.
        s.idle = 200;
        assert_eq!(s.poses(), ["bored", "idle"]);
        // Down + jump: the spin dash, curled up underneath.
        run(&mut s, &w, &walls, Input { down: true, ..Input::default() }, 2);
        assert_eq!(s.poses(), ["crouch"]);
        run(&mut s, &w, &walls, Input { down: true, jump: true, jump_pressed: true, ..Input::default() }, 1);
        assert_eq!(s.poses(), ["spindash", "roll"]);
        assert_eq!((s.pose, s.pose_frames), ("spindash", 0), "a new pose starts its clock again");
        assert_eq!(s.pose_anim, s.anim);
    }

    #[test]
    fn speed_carries_over_jumps_and_rolls_while_he_pushes_on() {
        let w = world();
        let right = Input { right: true, ..Input::default() };
        // A jump at speed (from a slope, say) lands as fast as it left.
        for start in [6.0f32, 9.0, 12.0] {
            let mut s = standing(300.0);
            (s.gsp, s.xsp) = (start, start);
            s.frame(&w, &walls, Input { jump: true, jump_pressed: true, ..right }, None, 1.0);
            while !s.grounded {
                s.frame(&w, &walls, Input { jump: true, ..right }, None, 1.0);
                assert!(s.xsp >= start - 0.01, "kept {start} in the air: {}", s.xsp);
            }
            assert!((s.gsp - start).abs() < 0.01, "lands at {start}: {}", s.gsp);
        }
        // Let go of the way he goes and the air slows him near the top.
        let mut s = standing(300.0);
        (s.gsp, s.xsp) = (9.0, 9.0);
        s.frame(&w, &walls, Input { jump: true, jump_pressed: true, ..Input::default() }, None, 1.0);
        run(&mut s, &w, &walls, Input { jump: true, ..Input::default() }, 30);
        assert!(s.xsp < 8.0, "slowed: {}", s.xsp);
        // Rolling while pushing on keeps the speed; let go and it slows.
        let mut s = standing(300.0);
        s.gsp = 8.0;
        run(&mut s, &w, &walls, Input { down: true, ..right }, 1);
        run(&mut s, &w, &walls, right, 120);
        assert!(s.rolling && s.gsp > 7.9, "rolled on at {}", s.gsp);
        run(&mut s, &w, &walls, Input::default(), 120);
        assert!(s.gsp < 5.5, "slowed down rolling: {}", s.gsp);
    }

    #[test]
    fn coming_down_on_a_corner_lands_on_it_and_never_slips_inside() {
        let mut w = world();
        // A block from x = 700 to 1100, its top at y = 680, deep below.
        let ground = w.bodies.insert(RigidBodyBuilder::fixed());
        let (cx, cy) = to_phys(900.0, 880.0);
        let block = ColliderBuilder::cuboid(200.0 / PPM, 200.0 / PPM).translation(vector![cx, cy]);
        w.colliders.insert_with_parent(block, ground, &mut w.bodies);
        w.refresh_queries();
        let inside = |s: &Sonic| s.pos.x > 702.0 && s.pos.y > 682.0;
        // His middle just over the top, his feet below it, one foot over
        // the block: he lands on its edge.
        for (dx, above, xsp) in
            [(-10.0, 8.0, 2.0), (-4.0, 8.0, 2.0), (2.0, 2.0, 2.0), (-12.0, 12.0, 2.0), (-4.0, 3.0, 6.0)]
        {
            let mut s = Sonic::new(vec2(700.0 + dx, 680.0 - above));
            (s.grounded, s.xsp, s.ysp) = (false, xsp, 3.0);
            for _ in 0..40 {
                s.frame(&w, &walls, Input { right: true, ..Input::default() }, None, 1.0);
                assert!(!inside(&s), "slipped into the block from {dx}, {above}: {:?}", s.pos);
            }
            assert!(s.grounded && (s.pos.y - (680.0 - 19.0 * SCALE)).abs() < 1.5, "on top: {:?}", s.pos);
        }
        // His middle below the top: the side of the block stops him, and
        // he falls past it.
        let mut s = Sonic::new(vec2(686.0, 690.0));
        (s.grounded, s.xsp, s.ysp) = (false, 3.0, 2.0);
        for _ in 0..40 {
            s.frame(&w, &walls, Input { right: true, ..Input::default() }, None, 1.0);
            assert!(!inside(&s), "went into the side: {:?}", s.pos);
        }
        assert!(s.pos.y > 760.0 && s.pos.x < 700.0, "down the side: {:?}", s.pos);
    }

    #[test]
    fn sheets_get_falls_landings_ledges_and_the_rest() {
        let mut w = world();
        // A platform whose right edge is at x = 700, its top at y = 680.
        let ground = w.bodies.insert(RigidBodyBuilder::fixed());
        let (cx, cy) = to_phys(500.0, 700.0);
        let plat = ColliderBuilder::cuboid(200.0 / PPM, 20.0 / PPM).translation(vector![cx, cy]);
        w.colliders.insert_with_parent(plat, ground, &mut w.bodies);
        w.refresh_queries();
        // Standing over its edge: he balances, facing the drop.
        let mut s = Sonic::new(vec2(706.0, 680.0 - 19.0 * SCALE));
        s.grounded = true;
        run(&mut s, &w, &walls, Input::default(), 2);
        assert!(s.grounded);
        assert_eq!(s.balancing, Some(1.0));
        assert_eq!(s.poses(), ["balance", "idle"]);
        // Away from the edge he just stands.
        let mut s = Sonic::new(vec2(500.0, 680.0 - 19.0 * SCALE));
        s.grounded = true;
        run(&mut s, &w, &walls, Input::default(), 2);
        assert_eq!((s.balancing, s.poses()), (None, vec!["idle"]));
        // Walking off a ledge: falling, then landing on his feet for a moment.
        let mut s = standing(300.0);
        (s.grounded, s.pos.y) = (false, floor_y() - 120.0);
        run(&mut s, &w, &walls, Input::default(), 1);
        assert_eq!(s.poses()[0], "fall");
        let mut frames = 0;
        while !s.grounded && frames < 120 {
            run(&mut s, &w, &walls, Input::default(), 1);
            frames += 1;
        }
        assert_eq!((s.landing, s.poses()[0]), (Some(0), "land"));
        run(&mut s, &w, &walls, Input::default(), LANDING as usize);
        assert_eq!((s.landing, s.poses()[0]), (None, "idle"));
        // Landing from a jump (curled up) is no landing on his feet.
        run(&mut s, &w, &walls, Input { jump: true, jump_pressed: true, ..Input::default() }, 1);
        let mut frames = 0;
        while !s.grounded && frames < 120 {
            run(&mut s, &w, &walls, Input::default(), 1);
            frames += 1;
        }
        assert_eq!(s.landing, None);
        // Flat out, a breath, turning super, drowned, cheering.
        let mut s = standing(300.0);
        s.gsp = 11.0;
        assert_eq!(s.poses(), ["full_speed", "run", "walk"]);
        s.gsp = 0.0;
        s.breath = Some(0);
        assert_eq!(s.poses()[0], "breathe");
        run(&mut s, &w, &walls, Input::default(), BREATH as usize);
        assert_eq!(s.breath, None, "a breath is short");
        s.transforming = Some(0);
        assert_eq!(s.poses()[0], "transform");
        s.transforming = None;
        s.cheering = true;
        assert_eq!(s.poses(), ["victory", "idle"]);
        (s.dead, s.drowned) = (true, true);
        assert_eq!(&s.poses()[..3], ["drown", "dead", "hurt"]);
    }

    #[test]
    fn runs_up_to_top_speed_and_stops() {
        let w = world();
        let mut s = standing(300.0);
        run(&mut s, &w, &walls, Input { right: true, ..Input::default() }, 140);
        assert!(s.grounded);
        assert!((s.gsp - 6.0).abs() < 1e-3, "top speed 6, got {}", s.gsp);
        assert!((s.pos.y - (floor_y() - 19.0 * SCALE)).abs() < 1.0, "feet on the floor");
        // 6 / 0.046875 = 128 frames to top speed, then it coasts to a stop.
        run(&mut s, &w, &walls, Input::default(), 140);
        assert_eq!(s.gsp, 0.0);
    }

    #[test]
    fn jumps_as_high_as_the_guide_says() {
        let w = world();
        let mut s = standing(300.0);
        let start = s.pos.y;
        let mut top = start;
        let mut input = Input { jump: true, jump_pressed: true, ..Input::default() };
        for _ in 0..120 {
            let ev = s.frame(&w, &walls, input, None, 1.0);
            input.jump_pressed = false;
            top = top.min(s.pos.y);
            if ev.contains(&Event::Land) {
                break;
            }
        }
        // 6.5² / (2 × 0.21875) ≈ 96.6 guide px.
        let rise = (start - top) / SCALE;
        assert!((rise - 96.6).abs() < 8.0, "rose {rise} px");
        assert!(s.grounded, "landed again");
        // A short hop when jump is let go at once.
        let mut s = standing(300.0);
        let mut top = s.pos.y;
        s.frame(&w, &walls, Input { jump: true, jump_pressed: true, ..Input::default() }, None, 1.0);
        for _ in 0..80 {
            s.frame(&w, &walls, Input::default(), None, 1.0);
            top = top.min(s.pos.y);
        }
        assert!((start - top) / SCALE < 45.0, "short hop");
    }

    #[test]
    fn spin_dash_launches_him_rolling() {
        let w = world();
        let mut s = standing(300.0);
        let down = Input { down: true, ..Input::default() };
        run(&mut s, &w, &walls, down, 2);
        assert!(s.crouching);
        for _ in 0..3 {
            s.frame(&w, &walls, Input { jump: true, jump_pressed: true, ..down }, None, 1.0);
            s.frame(&w, &walls, down, None, 1.0);
        }
        assert!(s.spindash.is_some());
        let ev = s.frame(&w, &walls, Input::default(), None, 1.0);
        assert!(ev.contains(&Event::Dash));
        assert!(s.rolling && s.gsp >= 10.0, "dashing at {}", s.gsp);
    }

    #[test]
    fn slower_underwater() {
        let w = world();
        let mut s = standing(300.0);
        let right = Input { right: true, ..Input::default() };
        for _ in 0..200 {
            s.frame(&w, &walls, right, Some(0.0), 1.0);
        }
        assert!(s.underwater);
        assert!((s.gsp - 3.0).abs() < 1e-3, "top speed 3 underwater, got {}", s.gsp);
    }

    /// A loop of capsules: the way in, the top and the way out on their
    /// own colliders (layers 1, 3 and 2).
    #[test]
    fn runs_round_a_loop() {
        let mut w = PhysWorld::new(-9.8, BorderMode::Walls, (W, H));
        let ground = w.bodies.insert(RigidBodyBuilder::fixed());
        let r = 150.0;
        let centre = vec2(1200.0, floor_y() - r + 8.0);
        let mut layer = std::collections::HashMap::new();
        // Screen angles: 90° is the bottom, 0° the right, -90° the top.
        for (from, to, l) in [(90.0f32, -60.0f32, 1u8), (-60.0, -120.0, 3), (-120.0, -270.0, 2)] {
            let n = 24;
            let pts: Vec<Vec2> = (0..=n)
                .map(|k| {
                    let a = (from + (to - from) * k as f32 / n as f32).to_radians();
                    centre + vec2(a.cos(), a.sin()) * (r + 8.0)
                })
                .collect();
            for p in pts.windows(2) {
                let (a, b) = (to_phys(p[0].x, p[0].y), to_phys(p[1].x, p[1].y));
                let col = ColliderBuilder::capsule_from_endpoints(point![a.0, a.1], point![b.0, b.1], 8.0 / PPM);
                let h = w.colliders.insert_with_parent(col, ground, &mut w.bodies);
                layer.insert(h, l);
            }
        }
        w.refresh_queries();
        let env = |c: ColliderHandle| Some(Ground { layer: layer.get(&c).copied().unwrap_or(0), ..Ground::default() });
        let mut s = standing(600.0);
        s.gsp = 12.0;
        let right = Input { right: true, ..Input::default() };
        let mut top = s.pos.y;
        let mut upside_down = false;
        for _ in 0..400 {
            s.frame(&w, &env, right, None, 1.0);
            top = top.min(s.pos.y);
            upside_down |= s.grounded && (135.0..=225.0).contains(&degrees(s.angle));
            if s.pos.x > centre.x + r * 2.0 {
                break;
            }
        }
        assert!(upside_down, "ran along the ceiling of the loop");
        assert!(top < centre.y - r * 0.5, "went over the top: {top}");
        assert!(s.pos.x > centre.x + r * 2.0 && s.gsp > 0.0, "came out the other side: {:?}", s.pos);
        assert!(s.grounded);
    }

    #[test]
    fn rolling_smashes_breakable_things() {
        let mut w = world();
        let (x, y) = to_phys(500.0, floor_y() - 30.0);
        let b = w.bodies.insert(RigidBodyBuilder::dynamic().translation(vector![x, y]));
        let crate_ = w.colliders.insert_with_parent(ColliderBuilder::cuboid(0.5, 0.5), b, &mut w.bodies);
        w.refresh_queries();
        let env = |c: ColliderHandle| {
            Some(if c == crate_ {
                Ground { mass: 1.0, breakable: true, ..Ground::default() }
            } else {
                Ground::default()
            })
        };
        let mut s = standing(300.0);
        s.gsp = 8.0;
        s.rolling = true;
        s.curl(true);
        let events = run(&mut s, &w, &env, Input::default(), 30);
        assert!(events.iter().any(|e| matches!(e, Event::Break { collider, .. } if *collider == crate_)));
        assert!(s.gsp > 6.0, "rolled straight through, still at {}", s.gsp);
        // Walking, he only pushes it.
        let mut s = standing(300.0);
        let right = Input { right: true, ..Input::default() };
        let events = run(&mut s, &w, &env, right, 120);
        assert!(!events.iter().any(|e| matches!(e, Event::Break { .. })));
        assert!(events.iter().any(|e| matches!(e, Event::Push { .. })));
    }

    #[test]
    fn debris_on_him_or_under_him_does_not_sink_him() {
        let mut w = world();
        // A bit of a smashed crate right where his floor sensors start.
        let (x, y) = to_phys(300.0, floor_y() - 19.0 * SCALE);
        let b = w.bodies.insert(RigidBodyBuilder::dynamic().translation(vector![x, y]).linvel(vector![30.0, -40.0]));
        let bit = w.colliders.insert_with_parent(ColliderBuilder::cuboid(0.4, 0.4), b, &mut w.bodies);
        w.refresh_queries();
        let env = |c: ColliderHandle| Some(Ground { mass: if c == bit { 0.2 } else { 0.0 }, ..Ground::default() });
        let mut s = standing(300.0);
        run(&mut s, &w, &env, Input::default(), 5);
        assert!(s.grounded, "still finds the floor under it");
        assert!(s.pos.y < floor_y(), "not pushed into the floor: {}", s.pos.y);
        // Standing on a bit flying off fast, he is not flung with it.
        let mut s = Sonic::new(vec2(300.0, floor_y() - 60.0));
        s.ysp = 1.0;
        let hit = Hit {
            collider: bit,
            dist: 0.0,
            point: vec2(300.0, floor_y() - 40.0),
            normal: vec2(0.0, -1.0),
            ground: Ground { mass: 0.2, ..Ground::default() },
        };
        s.land_on(&w, hit, &mut vec![]);
        assert!(s.carry.length() <= MAX_CARRY + 1e-3, "carried at {:?}", s.carry);
    }

    #[test]
    fn sunk_into_the_floor_he_climbs_back_out() {
        let w = world();
        let mut s = Sonic::new(vec2(300.0, floor_y() - 19.0 * SCALE + 8.0));
        s.ysp = 2.0;
        run(&mut s, &w, &walls, Input::default(), 10);
        assert!(s.grounded, "landed");
        assert!((s.pos.y - (floor_y() - 19.0 * SCALE)).abs() < 1.0, "back on top: {}", s.pos.y);
    }

    #[test]
    fn modes_and_angles() {
        assert_eq!(mode_down(0.0), vec2(0.0, 1.0));
        assert_eq!(mode_down(90f32.to_radians()), vec2(1.0, 0.0));
        assert_eq!(mode_down(180f32.to_radians()), vec2(0.0, -1.0));
        assert_eq!(mode_down(270f32.to_radians()), vec2(-1.0, 0.0));
        assert!(angle_of(vec2(0.0, -1.0)).abs() < 1e-6, "flat");
        let up_right = angle_of(vec2(-1.0, -1.0).normalize());
        assert!((up_right.to_degrees() - 45.0).abs() < 1e-3, "a slope rising to the right is 45°");
    }
}

//! The player's own hands in a 3D world: a camera free to fly about when
//! nobody is being played, and the pointer that grabs, throws, puts down,
//! fires and takes away things (with somebody there too).

use super::sandbox::Stuff;
use super::world::{Input, Noise, World3};
use crate::three::player::Runner;
use macroquad::prelude::*;
use rapier3d::prelude::RigidBodyHandle;

/// Flying about: metres a second, and with Shift.
const SPEED: f32 = 11.0;
const FAST: f32 = 32.0;
/// How far things can be reached (m).
const REACH: f32 = 90.0;
/// How far from the middle the free camera goes (m).
const FAR: f32 = 230.0;
/// The most things in a world: the oldest go first.
const MOST: usize = 400;

/// Gravity: its name and how much of the usual there is.
pub const GRAVITY: [(&str, f32); 4] = [("Earth", 1.0), ("Moon", 1.0 / 6.0), ("None", 0.0), ("Upwards", -0.35)];

/// The free camera.
#[derive(Clone, Copy, Debug)]
pub struct Free {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    vel: Vec3,
}

impl Free {
    pub fn new(at: Vec3, towards: Vec3) -> Free {
        let d = (towards - at).normalize_or(Vec3::X);
        Free { at, yaw: d.z.atan2(d.x), pitch: d.y.clamp(-1.0, 1.0).asin(), vel: Vec3::ZERO }
    }

    pub fn ahead(&self) -> Vec3 {
        vec3(self.yaw.cos() * self.pitch.cos(), self.pitch.sin(), self.yaw.sin() * self.pitch.cos())
    }
}

/// Something held: by which of its points, how far from the eye.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub body: RigidBodyHandle,
    pub grip: Vec3,
    pub dist: f32,
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug)]
pub struct Pointed {
    pub at: Vec3,
    pub normal: Vec3,
    pub body: Option<RigidBodyHandle>,
}

impl World3 {
    /// The line of sight through a point of the screen (−1 to 1 both ways,
    /// y up), as last drawn.
    fn sight(&self, p: Vec2) -> (Vec3, Vec3) {
        let back = self.view.inverse();
        let near = back.project_point3(p.extend(-1.0));
        let far = back.project_point3(p.extend(1.0));
        (near, (far - near).normalize_or(Vec3::X))
    }

    /// The free camera goes where the stick says, not through anything.
    pub(super) fn fly(&mut self, input: Input) {
        let dt = 1.0 / 60.0;
        let c = &mut self.free;
        c.yaw += input.look.x + input.turn * 0.03;
        c.pitch = (c.pitch + input.look.y).clamp(-1.5, 1.5);
        let ahead = c.ahead();
        let right = vec3(-c.yaw.sin(), 0.0, c.yaw.cos());
        let mut want = ahead * input.stick.y + right * input.stick.x + Vec3::Y * input.rise;
        want = want.clamp_length_max(1.0) * if input.fast { FAST } else { SPEED };
        c.vel += (want - c.vel) * 0.18;
        // The wheel goes ahead (when it is not moving something held).
        if self.held.is_none() {
            c.vel += ahead * input.zoom * 9.0;
        }
        let step = c.vel * dt;
        let (from, len) = (c.at, step.length());
        if len > 1e-4 {
            let hit = self.phys.ray(from, step / len, len + 0.5).filter(|h| h.moving.is_none());
            let c = &mut self.free;
            c.at += match hit {
                // Along it instead.
                Some(h) => {
                    c.vel -= h.normal * c.vel.dot(h.normal).min(0.0);
                    (step - h.normal * step.dot(h.normal)) * 0.9 + h.normal * (0.5 - h.dist).max(0.0) * 0.2
                }
                None => step,
            };
        }
        let c = &mut self.free;
        let off = c.at - self.start.0;
        c.at = self.start.0 + off.clamp_length_max(FAR);
        // Never down through the floor.
        if let Some(h) = self.phys.ray(self.free.at + Vec3::Y * 2.0, -Vec3::Y, 2.4) {
            if h.moving.is_none() {
                self.free.at.y = self.free.at.y.max(h.point.y + 0.4);
            }
        }
    }

    /// What the pointer does.
    pub(super) fn handle(&mut self, input: Input) {
        let Some(p) = input.pointer else {
            self.pointed = None;
            self.held = None;
            self.swipe = Vec2::ZERO;
            return;
        };
        let (from, dir) = self.sight(p);
        let hit = self.phys.ray(from, dir, REACH);
        self.pointed = hit.map(|h| Pointed { at: h.point, normal: h.normal, body: h.moving });
        if let Some(k) = input.choose {
            self.chosen = Stuff::ALL[k % Stuff::ALL.len()];
        }
        self.size = (self.size * (1.0 + input.grow * 0.25)).clamp(0.4, 4.0);
        if input.grab_pressed {
            match hit {
                Some(h) if h.moving.is_some() => {
                    self.held = h
                        .moving
                        .and_then(|body| Some(Held { body, grip: self.phys.grip(body, h.point)?, dist: h.dist }));
                }
                // On the ground: one of what is chosen (not where he is run).
                Some(h) if !self.him || self.sandbox => {
                    let half = self.chosen.half(self.size);
                    let level = h.normal.y.abs();
                    let out = h.normal * (half * level + self.size * 0.9 * (1.0 - level) + 0.02);
                    self.put(self.chosen, h.point + out, self.free.yaw, self.size, Vec3::ZERO);
                }
                _ => {}
            }
        }
        // Dropped from a little above where the pointer is.
        if input.spawn && !self.him {
            let on = hit.map_or(from + dir * 12.0, |h| h.point);
            self.put(self.chosen, on + Vec3::Y * (3.0 + self.size), self.free.yaw, self.size, Vec3::ZERO);
        }
        // How fast the pointer goes (screens a second), smoothed.
        self.swipe += ((p - self.swiped) * 60.0 - self.swipe) * 0.35;
        self.swiped = p;
        if !input.grab {
            // Let go of on the way up: thrown ahead, not only up.
            if let Some(h) = self.held.take().filter(|_| !self.frozen) {
                let away = vec3(dir.x, 0.0, dir.z).normalize_or_zero();
                let k = ((self.swipe.y - 0.8) * 7.0).clamp(0.0, 24.0);
                self.phys.launch(h.body, away * k, false);
            }
        }
        if let (Some(h), true) = (self.held, input.fire) {
            // Sent off where the pointer is.
            self.held = None;
            self.phys.launch(h.body, dir * 30.0, true);
            self.noises.push(Noise::Shot);
            return;
        }
        if let Some(mut h) = self.held {
            h.dist = (h.dist * (1.0 + input.zoom * 0.12)).clamp(1.5, 60.0);
            let to = from + dir * h.dist;
            if self.frozen {
                self.phys.carry(h.body, h.grip, to);
            } else {
                self.phys.pull(h.body, h.grip, to);
            }
            self.held = self.phys.pose(h.body).map(|_| h);
        }
        if input.remove {
            if let Some(b) = self.held.map(|h| h.body).or(self.pointed.and_then(|p| p.body)) {
                if let Some((at, _)) = self.phys.pose(b) {
                    self.fx.dust(at, Vec3::ZERO, 8, 1.0);
                }
                self.phys.remove_body(b);
                self.things.retain(|t| t.body != b);
                self.held = None;
                self.pointed = None;
                self.noises.push(Noise::Thud);
            }
        }
        if input.fire {
            let at = from + dir * 1.4;
            let b = self.put(Stuff::Ball, at, 0.0, self.size, dir * 38.0);
            self.phys.heavier(b, 4.0);
            self.noises.push(Noise::Shot);
        }
    }

    /// Put something in the world, going at `vel` (m/s).
    pub fn put(&mut self, stuff: Stuff, at: Vec3, turn: f32, size: f32, vel: Vec3) -> RigidBodyHandle {
        let body = self.phys.add_thing(stuff.solid(size), at, turn, vel, stuff.matter());
        self.hues += 1;
        self.things.push(super::world::Thing { body, stuff, size, hue: self.hues, last: vel });
        self.noises.push(if stuff == Stuff::Cat { Noise::Meow } else { Noise::Thud });
        if self.things.len() > MOST {
            let t = self.things.remove(0);
            self.phys.remove_body(t.body);
        }
        body
    }

    /// He comes in where the view is, or goes (the camera stays free).
    pub(super) fn join_or_leave(&mut self) {
        if self.endless() {
            return;
        }
        self.him = !self.him;
        self.held = None;
        if !self.him {
            // From where the camera was.
            self.free = Free::new(self.cam.eye, self.cam.look);
            self.fx.dust(self.runner.pos, Vec3::ZERO, 12, 1.2);
            return;
        }
        let (from, ahead) = (self.free.at, self.free.ahead());
        let down = |p: Vec3| self.phys.ray(p, -Vec3::Y, 300.0).map(|h| h.point);
        // On the ground some way ahead, or under the camera, or the start.
        let near = self.phys.ray(from, ahead, 14.0).map_or(from + ahead * 9.0, |h| h.point + h.normal * 0.6);
        let at = down(near + Vec3::Y * 0.5).or_else(|| down(from)).unwrap_or(self.start.0);
        let facing = vec3(ahead.x, 0.0, ahead.z).normalize_or(Vec3::X);
        self.runner = Runner::new(self.runner.character, at, facing);
        self.cam.reset(self.runner.pos, self.free.yaw, from);
        self.guide = None;
        self.invincible = 60;
        self.fx.glints(self.runner.pos, 14, 5.0, Color::new(1.0, 0.95, 0.6, 1.0));
        self.noises.push(Noise::Mark);
    }

    /// Things that hit something hard enough to be heard.
    pub(super) fn knocks(&mut self) {
        let ear = if self.him { self.runner.pos } else { self.free.at };
        let mut loudest: Vec<(f32, f32, f32)> = vec![];
        for t in &mut self.things {
            let Some(v) = self.phys.velocity(t.body) else { continue };
            let jolt = (v - t.last).length();
            t.last = v;
            if jolt < 2.2 || self.held.is_some_and(|h| h.body == t.body) {
                continue;
            }
            let Some((at, _)) = self.phys.pose(t.body) else { continue };
            let near = 1.0 / (1.0 + (at - ear).length() * 0.06);
            let hard = match t.stuff {
                Stuff::Steel => 1.0,
                Stuff::Pin | Stuff::Domino => 0.7,
                Stuff::Beach => 0.05,
                _ => 0.35,
            };
            loudest.push(((jolt / 16.0).min(1.0) * near * 0.7, 60.0 * t.size, hard));
        }
        loudest.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (volume, size, hard) in loudest.into_iter().take(3) {
            self.noises.push(Noise::Knock { volume, size, hard });
        }
    }
}

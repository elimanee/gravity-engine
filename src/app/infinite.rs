//! The infinite world (World size ∞): a floor that never ends, no side
//! walls or ceiling, and everything moved back towards the middle of the
//! arena whenever the view wanders off, so positions stay precise.

use super::*;

/// Width of the stretch kept around the view (px).
pub(super) const INFINITE_W: f32 = 60_000.0;
/// The world shifts once the view is this far from the middle (px).
const SHIFT_AT: f32 = 12_000.0;

impl App {
    pub(super) fn infinite(&self) -> bool {
        self.s.world_size >= 4
    }

    /// Change the world size, keeping what is in view where it is when
    /// going to or from the infinite world.
    pub(super) fn set_world_size(&mut self, size: u8) {
        let was = self.infinite();
        self.s.world_size = size;
        let now = self.infinite();
        let (aw, ah) = self.arena();
        if was != now {
            let cx = self.camera.center.x;
            self.shift_world((cx - aw / 2.0).round());
            self.world.set_infinite(now);
            self.camera.infinite = now;
            use crate::physics::borders::BorderMode;
            if now && !matches!(self.s.border, BorderMode::Walls | BorderMode::Open) {
                self.s.border = BorderMode::Walls;
                self.world.set_border(self.s.border);
            }
        }
        self.world.resize((aw, ah));
        // Heights are counted up from the floor (see `follow_window`).
        self.shift_px(vec2(0.0, self.last_size.1 - ah));
        self.last_size = (aw, ah);
        let screen = vec2(screen_width(), screen_height());
        self.camera.fit(vec2(aw, ah), screen);
        if !now {
            self.endless = None;
        }
        if now {
            if let Some(run) = &self.sonic {
                self.camera.center.x = run.sonic.pos.x;
            }
        }
    }

    /// Once a frame: bring the world back under the view if it wandered off.
    pub(super) fn recentre(&mut self) {
        if !self.infinite() {
            return;
        }
        let dx = self.camera.center.x - INFINITE_W / 2.0;
        if dx.abs() > SHIFT_AT {
            self.shift_world(dx.round());
        }
    }

    /// Move the whole world `dx` px to the left: bodies, joints to the
    /// background, zones, gadgets, Sonic, rings, particles and the view.
    pub(super) fn shift_world(&mut self, dx: f32) {
        if dx == 0.0 {
            return;
        }
        let dm = dx / PPM;
        self.world.shift(dm);
        for l in self.links.iter_mut().filter(|l| l.b.is_none()) {
            l.lb.x -= dm;
        }
        for g in &mut self.gadgets {
            if g.host.is_none() {
                g.spec.at[0] -= dm;
            }
            if let Some(l) = g.hook.as_mut().filter(|l| l.b.is_none()) {
                l.lb.x -= dm;
            }
        }
        for z in &mut self.zones {
            z.min[0] -= dm;
            z.max[0] -= dm;
        }
        self.shift_px(vec2(dx, 0.0));
        self.blasts.clear();
        self.rewind.clear();
        // Undo steps hold the old positions.
        self.history.clear();
        self.stroke = None;
        self.link_drag = None;
        self.zone_drag = None;
        self.select_drag = None;
        self.gadget_drag = None;
    }
    /// What is kept in pixels moved by `-d`: Sonic, the level's things,
    /// rings, particles and the view (bodies are in metres up from the
    /// floor).
    fn shift_px(&mut self, d: Vec2) {
        for g in &mut self.gadgets {
            if let Some((end, _)) = &mut g.miss {
                *end -= d;
            }
        }
        for r in &mut self.rings {
            *r -= d;
        }
        if let Some(run) = &mut self.sonic {
            run.sonic.shift(d);
        }
        if let Some(e) = &mut self.endless {
            e.shift(d);
        }
        if let Some(g) = &mut self.game {
            g.shift(d);
        }
        if let Some(e) = &mut self.level_editor {
            e.shift(d);
        }
        for p in &mut self.popups {
            p.at -= d;
        }
        for b in &mut self.booms {
            b.at -= d;
        }
        for (at, _) in self.spring_fired.iter_mut().chain(self.warp_echo.iter_mut()) {
            *at -= d;
        }
        for o in &mut self.objects {
            o.clear_trail();
        }
        self.camera.shift(d);
        self.effects.shift(d);
        self.sky.shift(d);
    }

    /// The window changed size: so does the world. Heights are counted up
    /// from the floor, so what is kept in pixels from the top moves with it.
    pub(super) fn follow_window(&mut self) {
        let arena = self.arena();
        if (arena.0 - self.last_size.0).abs() <= 1.0 && (arena.1 - self.last_size.1).abs() <= 1.0 {
            return;
        }
        let taller = arena.1 - self.last_size.1;
        self.world.resize(arena);
        self.shift_px(vec2(0.0, -taller));
        self.camera.set_arena(vec2(arena.0, arena.1), vec2(screen_width(), screen_height()));
        self.last_size = arena;
        self.blasts.clear();
        self.stroke = None;
        self.link_drag = None;
        self.zone_drag = None;
        self.select_drag = None;
        self.gadget_drag = None;
    }
}

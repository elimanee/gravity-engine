//! The 3D mode in the app: the endless run, the open zone or the sandbox
//! over the whole screen, with the keyboard and mouse or a controller; Esc
//! goes back.

use super::*;
use crate::audio::pack::Cue;
use crate::audio::sfx::Sound;
use crate::three::sandbox::Sandbox;
use crate::three::world::{Input as Hands, Looks, Maker, Noise, World3};
use crate::three::zone::Zone;
use crate::three::Place;

pub(super) struct Three {
    pub world: World3,
    looks: Looks,
    pub place: Place,
    /// How long frames take lately (s), and how many have been counted;
    /// whether the player chose to have shadows or not.
    pace: (f32, u32),
    chose: bool,
}

/// A new world: a new course for the run (from `seed`, or a new one every
/// time), the zone, or the sandbox set out as asked.
fn maker(place: Place, seed: Option<u32>) -> Box<dyn Maker> {
    let fresh = (get_time() * 1000.0) as u32 ^ (miniquad::date::now() * 1000.0) as u32;
    match place {
        Place::Run => Box::new(crate::three::course::Course::new(seed.unwrap_or(fresh).max(1))),
        Place::Zone => Box::new(Zone::new(7)),
        Place::Sandbox(scene) => Box::new(Sandbox::new(scene)),
    }
}

impl App {
    /// Into one of the 3D worlds.
    pub fn play_3d(&mut self, place: Place) {
        self.play_3d_seeded(place, None);
    }

    /// The same, the run's course from `seed` (the benchmark's is always the same).
    pub(super) fn play_3d_seeded(&mut self, place: Place, seed: impl Into<Option<u32>>) {
        let seed = seed.into();
        let Some(mut looks) = Looks::new(self.s.character) else {
            self.toasts.error("3D drawing is not available here");
            return;
        };
        self.stop_game();
        self.library.fader.open = false;
        let n = looks.pack.count();
        if n > 0 {
            self.toasts.status("models", format!("3D models: {n} from your pack"));
        }
        let mut world = World3::new(maker(place, seed), self.s.character, self.s.run_3d_best);
        if let Place::Sandbox(scene) = place {
            world.title = scene.name();
        }
        // Dropped once here, they stay so until the player asks for them.
        looks.gfx.cast = self.shadows_3d;
        self.three = Some(Three { world, looks, place, pace: (0.0, 0), chose: false });
    }

    /// What the player asks of the 3D world this frame.
    fn hands_3d(&self) -> Hands {
        use crate::gamepad::Button;
        let gp = self.pad.state();
        let key = |k: &[KeyCode]| k.iter().any(|k| is_key_down(*k)) as i32 as f32;
        let pressed = |k: &[KeyCode]| k.iter().any(|k| is_key_pressed(*k));
        let Some(t) = &self.three else { return Hands::default() };
        let him = t.world.him;
        let mut stick = vec2(
            key(&[KeyCode::Right, KeyCode::D]) - key(&[KeyCode::Left, KeyCode::A]),
            key(&[KeyCode::Up, KeyCode::W]) - key(&[KeyCode::Down, KeyCode::S]),
        );
        let pad = vec2(gp.lx + gp.dx, -(gp.ly + gp.dy));
        if pad.length() > 0.2 {
            stick = pad;
        }
        // Looking about: right-drag, or the right stick.
        let mut look = Vec2::ZERO;
        if is_mouse_button_down(MouseButton::Right) {
            let d = mouse_delta_position();
            look = vec2(-d.x * 1.8, d.y * 1.2);
        }
        let right = vec2(gp.rx, -gp.ry);
        if right.length() > 0.2 {
            look += right * vec2(0.05, 0.03) * get_frame_time().min(0.05) * 60.0;
        }
        let sides = key(&[KeyCode::E]) - key(&[KeyCode::Q]);
        let shoulders = gp.held(Button::RightShoulder) as i32 as f32 - gp.held(Button::LeftShoulder) as i32 as f32;
        let action_keys = [KeyCode::LeftShift, KeyCode::RightShift, KeyCode::X, KeyCode::C];
        // The pointer: nothing to grab on the run.
        let mouse = Vec2::from(mouse_position());
        let on_row = t.world.in_row(mouse);
        let click = is_mouse_button_pressed(MouseButton::Left);
        let at = mouse_position_local();
        let free_hands = t.place != Place::Run && !t.world.paused;
        let digits = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        Hands {
            stick,
            jump: key(&[KeyCode::Space]) > 0.0 || gp.jump(),
            jump_pressed: pressed(&[KeyCode::Space]) || self.pad.jump_pressed(),
            action: key(&action_keys) > 0.0 || gp.held(Button::West),
            action_pressed: pressed(&action_keys) || self.pad.pressed(Button::West),
            turn: if him { sides + shoulders } else { 0.0 },
            look,
            zoom: mouse_wheel().1.clamp(-1.0, 1.0),
            spawn: pressed(&[KeyCode::N]),
            blast: pressed(&[KeyCode::B]),
            again: pressed(&[KeyCode::Space, KeyCode::Enter]) || self.pad.pressed(Button::South),
            pause: pressed(&[KeyCode::P, KeyCode::F1]) || self.pad.pressed(Button::Start),
            rise: sides + shoulders,
            fast: key(&[KeyCode::LeftShift, KeyCode::RightShift]) > 0.0,
            pointer: free_hands.then_some(vec2(at.x, -at.y)),
            grab: is_mouse_button_down(MouseButton::Left),
            grab_pressed: click && on_row.is_none(),
            choose: digits.iter().position(|k| is_key_pressed(*k)).or(on_row.filter(|_| click)),
            grow: pressed(&[KeyCode::Equal, KeyCode::KpAdd]) as i32 as f32
                - pressed(&[KeyCode::Minus, KeyCode::KpSubtract]) as i32 as f32,
            remove: pressed(&[KeyCode::Delete, KeyCode::Backspace]) || (!him && pressed(&[KeyCode::X])),
            fire: pressed(&[KeyCode::F]),
            join: pressed(&[KeyCode::O]),
            freeze: pressed(&[KeyCode::Space]),
            gravity: pressed(&[KeyCode::G]),
        }
    }

    pub(super) fn three_frame(&mut self, dt: f32) {
        let hands = self.hands_3d();
        let bench = self.bench_frame();
        let Some(t) = &mut self.three else { return };
        let hands = match bench {
            Some(frame) => super::bench::hands_3d(frame, t.place == Place::Zone),
            None => hands,
        };
        if t.world.over && hands.again && bench.is_none() {
            let place = t.place;
            self.s.run_3d_best = self.s.run_3d_best.max(t.world.distance);
            if !self.studio {
                let _ = self.s.save();
            }
            t.world.restart(maker(place, None));
        } else {
            let _t = crate::profile::span("3d/update");
            t.world.update(dt, hands);
        }
        // Shadows: as the player likes, and dropped by themselves when the
        // picture cannot follow (under some 38 a second for two seconds).
        if is_key_pressed(KeyCode::H) {
            t.looks.gfx.cast = !t.looks.gfx.cast;
            t.chose = true;
        } else if t.looks.gfx.shadows() && !t.chose && bench.is_none() {
            let (mean, n) = &mut t.pace;
            *n += 1;
            // (Not the first frames: everything is being loaded.)
            if *n > 40 {
                *mean += (dt - *mean) * if *n == 41 { 1.0 } else { 0.03 };
                if *n > 160 && *mean > 1.0 / 38.0 {
                    t.looks.gfx.cast = false;
                }
            }
        }
        self.shadows_3d = t.looks.gfx.cast;
        // The sandbox's scene over again, or the next one.
        if let Place::Sandbox(scene) = t.place {
            let (again, on) = (is_key_pressed(KeyCode::R), is_key_pressed(KeyCode::T));
            if again || on {
                let scene = if on { scene.next() } else { scene };
                t.place = Place::Sandbox(scene);
                t.world.set_out(maker(t.place, None), scene.name(), !on);
            }
        }
        {
            let _t = crate::profile::span("3d/draw");
            t.world.draw(&t.looks);
        }
        let noises = std::mem::take(&mut t.world.noises);
        let distance = t.world.distance;
        let over = t.world.over;
        let centre = vec2(screen_width() / 2.0, screen_height() / 2.0);
        for n in noises {
            let (cue, volume) = match n {
                Noise::Jump => (Cue::Jump, 0.4),
                Noise::Rev => (Cue::Rev, 0.4),
                Noise::Dash => (Cue::Dash, 0.5),
                Noise::Skid => (Cue::Skid, 0.4),
                Noise::Spring => (Cue::Spring, 0.6),
                Noise::Ring => (Cue::Ring, 0.4),
                Noise::Hurt => (Cue::Hurt, 0.6),
                Noise::Scatter => (Cue::RingLoss, 0.6),
                Noise::Pop => (Cue::Badnik, 0.7),
                Noise::Boom => (Cue::Explosion, 0.6),
                Noise::Mark => (Cue::Checkpoint, 0.6),
                Noise::Meow => {
                    self.sound(Sound::Meow, centre, 0.8);
                    continue;
                }
                Noise::Knock { volume, size, hard } => {
                    self.sound(Sound::Hit { size, hard }, centre, volume);
                    continue;
                }
                Noise::Thud => {
                    self.sound(Sound::Pop, centre, 0.3);
                    continue;
                }
                Noise::Shot => {
                    self.sound(Sound::Shot, centre, 0.5);
                    continue;
                }
            };
            self.cue(cue, centre, volume);
        }
        if over && distance > self.s.run_3d_best && bench.is_none() {
            self.s.run_3d_best = distance;
            self.keep_settings();
        }
        if is_key_pressed(KeyCode::Escape) || self.pad.pressed(crate::gamepad::Button::Select) {
            self.three = None;
            if self.char_test.is_some() {
                // Trying a character: back to the editor.
                self.end_char_test();
            } else {
                self.library.fader.open = true;
            }
        }
    }
}

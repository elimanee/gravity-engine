//! What is written over the 3D worlds: the score and the speed, the
//! sandbox's row of things to put down, and how to play.

use super::hands::GRAVITY;
use super::player::K;
use super::sandbox::Stuff;
use super::world::World3;
use crate::ui::cat::{tile, Cat};
use crate::ui::theme::{self, measure_bold, text_bold, text_bold_centered};
use macroquad::prelude::*;

const YELLOW: Color = Color::new(1.0, 0.86, 0.2, 1.0);

/// Bold, with a shadow to be read over anything.
fn shadowed(s: &str, x: f32, y: f32, size: f32, c: Color) {
    text_bold(s, x + 2.0, y + 2.0, size, Color::new(0.0, 0.0, 0.0, 0.55 * c.a));
    text_bold(s, x, y, size, c);
}

fn shadowed_centred(s: &str, x: f32, y: f32, size: f32, c: Color) {
    text_bold_centered(s, x + 1.0, y + 1.0, size, Color::new(0.0, 0.0, 0.0, 0.55 * c.a));
    text_bold_centered(s, x, y, size, c);
}

fn shadowed_right(s: &str, x: f32, y: f32, size: f32, c: Color) {
    shadowed(s, x - measure_bold(s, size), y, size, c);
}

/// `size`, or the one that lets `line` fit a window `width` wide.
fn fitting(line: &str, size: f32, width: f32) -> f32 {
    (size * (width - 32.0) / measure_bold(line, size).max(1.0)).floor().clamp(9.0, size)
}

/// Where the row of things is, on a window this big.
fn row(w: f32, h: f32) -> [Rect; Stuff::ALL.len()] {
    let n = Stuff::ALL.len() as f32;
    let side = ((w - 40.0) / n - 6.0).clamp(30.0, 54.0);
    let x0 = (w - n * (side + 6.0) + 6.0) / 2.0;
    std::array::from_fn(|k| Rect::new(x0 + k as f32 * (side + 6.0), h - side - 14.0, side, side))
}

/// A small picture of a thing, in the square `r`.
fn picture(stuff: Stuff, r: Rect, now: f64) {
    let (c, s) = (r.center(), r.w / 54.0);
    let rect = |x: f32, y: f32, w: f32, h: f32, k: Color| draw_rectangle(c.x + x * s, c.y + y * s, w * s, h * s, k);
    let disc = |x: f32, y: f32, radius: f32, k: Color| draw_circle(c.x + x * s, c.y + y * s, radius * s, k);
    let (wood, dark) = (Color::new(0.8, 0.56, 0.32, 1.0), Color::new(0.55, 0.36, 0.18, 1.0));
    let shine = Color::new(1.0, 1.0, 1.0, 0.65);
    match stuff {
        Stuff::Crate => {
            rect(-13.0, -13.0, 26.0, 26.0, wood);
            for (x, y, w, h) in
                [(-13.0, -13.0, 26.0, 4.0), (-13.0, 9.0, 26.0, 4.0), (-13.0, -13.0, 4.0, 26.0), (9.0, -13.0, 4.0, 26.0)]
            {
                rect(x, y, w, h, dark);
            }
        }
        Stuff::Ball => {
            disc(0.0, 0.0, 13.0, Color::new(0.95, 0.35, 0.35, 1.0));
            disc(-4.0, -5.0, 3.0, shine);
        }
        Stuff::Barrel => {
            rect(-10.0, -14.0, 20.0, 28.0, Color::new(0.25, 0.62, 0.36, 1.0));
            for y in [-8.0, 5.0] {
                rect(-11.0, y, 22.0, 3.0, Color::new(0.3, 0.32, 0.35, 1.0));
            }
        }
        Stuff::Domino => {
            rect(-7.0, -15.0, 14.0, 30.0, Color::new(0.5, 0.65, 1.0, 1.0));
            rect(-7.0, -1.0, 14.0, 2.0, WHITE);
            for (x, y) in [(-3.0, -10.0), (3.0, -5.0), (0.0, 7.5)] {
                disc(x, y, 1.8, WHITE);
            }
        }
        Stuff::Plank => {
            rect(-18.0, -4.0, 36.0, 8.0, wood);
            rect(-18.0, 2.0, 36.0, 2.0, dark);
        }
        Stuff::Beach => {
            let stripes = [Color::new(1.0, 0.8, 0.2, 1.0), WHITE, Color::new(0.25, 0.6, 1.0, 1.0)];
            for k in 0..6 {
                let a = |i: i32| (i as f32) / 6.0 * std::f32::consts::TAU + 0.3;
                let p = |a: f32| c + vec2(a.cos(), a.sin()) * 15.0 * s;
                let mid = (a(k) + a(k + 1)) / 2.0;
                draw_triangle(c, p(a(k)), p(mid), stripes[k as usize % 3]);
                draw_triangle(c, p(mid), p(a(k + 1)), stripes[k as usize % 3]);
            }
        }
        Stuff::Steel => {
            disc(0.0, 0.0, 13.0, Color::new(0.55, 0.58, 0.66, 1.0));
            disc(-4.0, -5.0, 4.0, shine);
        }
        Stuff::Pin => {
            disc(0.0, -10.0, 4.5, WHITE);
            rect(-3.0, -9.0, 6.0, 9.0, WHITE);
            rect(-3.0, -5.0, 6.0, 3.0, Color::new(0.9, 0.2, 0.2, 1.0));
            disc(0.0, 6.0, 7.5, WHITE);
            rect(-5.0, 8.0, 10.0, 6.0, WHITE);
        }
        Stuff::Cat => {
            let r = tile(c - Vec2::splat(15.0 * s), 30.0 * s);
            Cat::default().draw(r, now, 1.0);
        }
    }
}

impl World3 {
    /// The thing of the row the mouse is on (in the window), if it shows.
    pub fn in_row(&self, mouse: Vec2) -> Option<usize> {
        let shown = self.sandbox || !self.him;
        shown.then(|| row(screen_width(), screen_height()).iter().position(|r| r.contains(mouse))).flatten()
    }

    pub(super) fn hud(&self) {
        let (w, h) = (screen_width(), screen_height());
        if self.him && !self.sandbox {
            self.score_and_speed(w, h);
        } else {
            self.things_row(w, h);
        }
        // A milestone just passed.
        let (mark, shown) = self.milestone;
        if mark > 0 && shown < 120 && !self.over {
            let a = (1.0 - shown as f32 / 120.0).min(1.0);
            let size = 44.0 + (1.0 - a) * 10.0;
            shadowed_centred(&format!("{mark} m"), w / 2.0, h * 0.24, size, Color { a, ..YELLOW });
        }
        if self.frozen {
            let line = "Time stands still  ·  Space: let it go on";
            shadowed_centred(line, w / 2.0, 40.0, fitting(line, 18.0, w), Color::new(0.8, 0.9, 1.0, 1.0));
        }
        self.hint(w, h);
        if self.paused {
            self.pause(w, h);
        }
        // The end of the run, once the splash has been seen.
        if self.over && self.splash.is_none_or(|(_, t)| t > 40) {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.35));
            shadowed_centred(&format!("{} m", self.distance as u32), w / 2.0, h / 2.0 - 30.0, 48.0, WHITE);
            let line = if self.distance > self.best && self.best >= 20.0 {
                "New record!".to_string()
            } else if self.best >= 20.0 {
                format!("Record: {} m", self.best as u32)
            } else {
                String::new()
            };
            shadowed_centred(&line, w / 2.0, h / 2.0 + 14.0, 22.0, YELLOW);
            shadowed_centred("Space: run again  ·  Esc: back", w / 2.0, h / 2.0 + 52.0, 18.0, WHITE);
        }
    }

    fn score_and_speed(&self, w: f32, h: f32) {
        shadowed("SCORE", 24.0, 40.0, 22.0, YELLOW);
        shadowed(&self.score.to_string(), 120.0, 40.0, 22.0, WHITE);
        let secs = self.frames / 60;
        shadowed("TIME", 24.0, 68.0, 22.0, YELLOW);
        shadowed(&format!("{}:{:02}", secs / 60, secs % 60), 120.0, 68.0, 22.0, WHITE);
        let flash = self.ring_count == 0 && (self.frames / 20).is_multiple_of(2);
        shadowed("RINGS", 24.0, 96.0, 22.0, if flash { RED } else { YELLOW });
        shadowed(&self.ring_count.to_string(), 120.0, 96.0, 22.0, WHITE);
        // The boost left.
        if let Some(g) = self.runner.boost_gauge() {
            shadowed("BOOST", 24.0, 124.0, 22.0, YELLOW);
            let (x, y, bw, bh) = (120.0, 108.0, 120.0, 14.0);
            draw_rectangle(x - 2.0, y - 2.0, bw + 4.0, bh + 4.0, Color::new(0.0, 0.0, 0.0, 0.55));
            let c = if g < 0.25 { Color::new(1.0, 0.45, 0.3, 1.0) } else { Color::new(0.45, 0.85, 1.0, 1.0) };
            draw_rectangle(x, y, bw * g, bh, c);
        }
        if self.endless() {
            shadowed_right(&format!("{} m", self.distance as u32), w - 24.0, 42.0, 28.0, WHITE);
            if self.best >= 20.0 {
                let c = if self.distance > self.best { YELLOW } else { Color::new(1.0, 1.0, 1.0, 0.75) };
                shadowed_right(&format!("record {} m", self.best as u32), w - 24.0, 68.0, 16.0, c);
            }
        }
        let speed = self.runner.speed() * K * 60.0 * 3.6;
        shadowed(&format!("{speed:.0} km/h"), 24.0, h - 24.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.8));
    }

    /// The things to put down, the chosen one lit; how many there are, and
    /// the gravity.
    fn things_row(&self, w: f32, h: f32) {
        let mouse = Vec2::from(mouse_position());
        let now = get_time();
        for (k, r) in row(w, h).into_iter().enumerate() {
            let stuff = Stuff::ALL[k];
            let (on, over) = (stuff == self.chosen, r.contains(mouse));
            let ground = if on {
                Color::new(0.32, 0.26, 0.56, 0.92)
            } else {
                Color::new(0.07, 0.06, 0.13, if over { 0.85 } else { 0.62 })
            };
            theme::rrect(r, 9.0, ground);
            theme::rrect_lines(r, 9.0, if on { 2.0 } else { 1.0 }, if on { theme::ACCENT_HI } else { theme::BORDER });
            picture(stuff, r, now);
            theme::text(&(k + 1).to_string(), r.x + 5.0, r.y + 13.0, 10.0, theme::TEXT_DIM);
            if over || (on && !mouse_is_low(mouse, h)) {
                let name = if (self.size - 1.0).abs() > 0.02 {
                    format!("{}  ×{:.1}", stuff.name(), self.size)
                } else {
                    stuff.name().to_string()
                };
                let x = r.center().x.clamp(60.0, w - 60.0);
                shadowed_centred(&name, x, r.y - 9.0, 13.0, WHITE);
            }
        }
        let n = self.things.len();
        let line = format!("{n} thing{}", if n == 1 { "" } else { "s" });
        shadowed(&line, 24.0, 38.0, 18.0, WHITE);
        let line = format!("Gravity: {}", GRAVITY[self.gravity].0);
        let c = if self.gravity == 0 { Color::new(1.0, 1.0, 1.0, 0.75) } else { YELLOW };
        shadowed(&line, 24.0, 60.0, 14.0, c);
        if !self.title.is_empty() {
            shadowed_right(self.title, w - 24.0, 38.0, 18.0, WHITE);
            shadowed_right("R: start over  ·  T: next scene", w - 24.0, 60.0, 13.0, Color::new(1.0, 1.0, 1.0, 0.75));
        }
    }

    /// How to play, for the first seconds.
    fn hint(&self, w: f32, h: f32) {
        let long = if self.him { 540 } else { 900 };
        if self.frames >= long || self.over || self.paused {
            return;
        }
        let a = ((long - self.frames) as f32 / 60.0).min(1.0);
        if !self.him {
            // Above the row of things.
            let y = row(w, h)[0].y - 58.0;
            let lines = [
                "Drag a thing: throw it  ·  click the ground: put one down  ·  right-drag: look  ·  WASD, E / Q: fly",
                "F: fire a ball  ·  B: blast  ·  Space: stop time  ·  G: gravity  ·  O: the character joins in  ·  P: all the keys",
            ];
            for (k, line) in lines.iter().enumerate() {
                let c = Color::new(1.0, 1.0, 1.0, 0.92 * a);
                shadowed_centred(line, w / 2.0, y + k as f32 * 22.0, fitting(line, 14.0, w), c);
            }
            return;
        }
        let mut hint =
            "Arrows: run  ·  Space: jump  ·  Shift: roll, spin dash  ·  Q / E: camera  ·  P: pause".to_string();
        // Moves on the action button come first on it.
        let on_action: Vec<String> = (self.runner.kit.blocks.iter())
            .filter(|b| b.on == crate::sonic::kit::Button::Action)
            .map(|b| b.ability.name().to_lowercase())
            .collect();
        if !on_action.is_empty() {
            hint = hint.replace("Shift: roll, spin dash", &format!("X: {}", on_action.join(", ")));
        }
        if !self.endless() {
            hint.push_str("  ·  N: drop a thing  ·  B: blast  ·  O: fly");
        }
        let size = fitting(&hint, 15.0, w);
        // Above the speed (or the row) when there is no room beside it.
        let y = if self.sandbox {
            row(w, h)[0].y - 34.0
        } else if measure_bold(&hint, size) / 2.0 > w / 2.0 - 130.0 {
            h - 56.0
        } else {
            h - 24.0
        };
        shadowed_centred(&hint, w / 2.0, y, size, Color::new(1.0, 1.0, 1.0, 0.9 * a));
    }

    /// Paused: every control, in two columns (key, what it does).
    fn pause(&self, w: f32, h: f32) {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.01, 0.06, 0.62));
        let his: &[(&str, &str)] = &[
            ("Arrows / WASD", "run, the way the camera looks"),
            ("Space", "jump; again in the air: their move"),
            ("Shift / X / C", "roll; standing: hold it, tap Space, let go: spin dash"),
            ("Q / E", "turn the camera"),
            ("Right-drag, wheel", "look about, closer or further"),
        ];
        let things: &[(&str, &str)] = &[
            ("Left-drag", "grab a thing, throw it"),
            ("N", "drop a thing"),
            ("B", "blast"),
            ("O", "they go: the camera flies free"),
        ];
        let hands: &[(&str, &str)] = &[
            ("WASD / arrows", "fly about (Shift: faster)"),
            ("E / Q", "up, down"),
            ("Right-drag, wheel", "look about, ahead or back"),
            ("Left-drag", "grab, throw: flick up for ahead (wheel: further)"),
            ("Click", "put the chosen thing down"),
            ("1 – 9, + / −", "which thing, how big"),
            ("X / Delete", "take the thing away"),
            ("F", "fire a ball, or send off what is held"),
            ("B", "blast"),
            ("Space", "stop time, let it go on"),
            ("G", "gravity: Earth, Moon, none, upwards"),
            ("O", "the character joins in"),
        ];
        let scenes: &[(&str, &str)] = &[("R", "start the scene over"), ("T", "the next scene")];
        let mut lines: Vec<(&str, &str)> = vec![];
        if self.him {
            lines.extend(his);
            if !self.endless() {
                lines.extend(things);
            }
        } else {
            lines.extend(hands);
        }
        if self.sandbox {
            lines.extend(scenes);
        }
        lines.extend([("H", "shadows on, off"), ("P", "go on"), ("Esc", "back to the library")]);
        // Smaller in a small window.
        let tall = (lines.len() as f32 * 26.0 + 90.0).max(1.0);
        let k = ((h - 40.0) / tall).min((w - 24.0) / 560.0).min(1.0);
        let y0 = (h - tall * k) / 2.0;
        text_bold_centered("Paused", w / 2.0, y0 + 38.0 * k, 38.0 * k, WHITE);
        for (i, (key, what)) in lines.iter().enumerate() {
            let y = y0 + (84.0 + i as f32 * 26.0) * k;
            let last = i + 2 >= lines.len();
            let c = if last { YELLOW } else { theme::ACCENT_HI };
            text_bold(key, w / 2.0 - 100.0 * k - measure_bold(key, 15.0 * k), y, 15.0 * k, c);
            theme::text(what, w / 2.0 - 80.0 * k, y, 15.0 * k, WHITE);
        }
    }
}

/// The mouse is down by the row (its names show under it then).
fn mouse_is_low(m: Vec2, h: f32) -> bool {
    m.y > h - 74.0
}

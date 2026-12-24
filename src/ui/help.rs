//! F1 keybind reference.

use super::theme::*;
use super::widgets::{cut, section};
use super::{scale, Fader, Input};
use macroquad::prelude::*;

const COLUMNS: &[&[(&str, &str)]] = &[
    &[
        ("#", "OBJECTS"),
        ("A", "Add images"),
        ("Drop", "Drop files onto the window"),
        ("N", "Shape spawner"),
        ("F", "Fetch 20 web buttons (88×31)"),
        ("Shift+F", "Fetch 20 game logos"),
        ("Right-click", "Object menu"),
        ("Del", "Delete object under cursor"),
        ("R", "Clear all objects"),
        ("O", "Ragdoll (over an image: its head)"),
        ("U", "Jelly (over an object: turns it)"),
        ("Shift+U", "Cloth (over an image: a flag)"),
        ("#", "EDIT"),
        ("Ctrl+Z", "Undo"),
        ("Ctrl+Y", "Redo"),
        ("Ctrl+C  V", "Copy / paste selection"),
        ("Ctrl+D", "Duplicate selection"),
        ("Ctrl+A", "Select everything"),
        ("Ctrl+G", "Glue selection together"),
        ("I", "Object properties"),
    ],
    &[
        ("#", "TOOLS"),
        ("Left-drag", "Use the current tool"),
        ("Tab", "Tool picker"),
        ("1 – 9", "Select a tool"),
        ("0", "Draw  (Shift pins)"),
        ("J", "Link: rope, spring, motor, glue"),
        ("Z", "Zone: wind, float, portal"),
        ("S", "Select: move, copy, glue"),
        ("K", "Pour sand, liquid, beads"),
        ("C", "Knife: cut ropes and objects"),
        ("Y", "Fire: burn things, melt ice"),
        ("L", "Gadgets: laser, lamp, button…"),
        ("← ↑ → ↓", "Drive motors, fire gadgets"),
        ("Wheel", "Tool radius / thickness"),
        ("Shift+Wheel", "Tool strength"),
        ("#", "SCENE"),
        ("Ctrl+S", "Save scene"),
        ("Ctrl+O", "Open scene or challenge"),
        ("F12", "Screenshot"),
        ("F11", "Record a GIF"),
    ],
    &[
        ("#", "WORLD"),
        ("Space", "Pause · open settings"),
        (".", "Step one frame (paused)"),
        ("← (hold)", "Rewind (Shift+← if ← drives)"),
        ("[  ]", "Slower / faster time"),
        ("+  -  Home", "Zoom in / out / fit"),
        ("Ctrl+Wheel", "Zoom at the pointer"),
        ("Middle-drag", "Pan the view"),
        ("B", "Next border mode"),
        ("G", "Next background"),
        ("Shift+G", "Background from image"),
        ("W", "Toggle window shake"),
        ("T", "Toggle trails"),
        ("H", "Toggle water"),
        ("Shift+H", "Weather: rain, snow, storm"),
        ("Shift+T", "Night (lamps, fire light it)"),
        ("#", "AUDIO"),
        ("M", "Load music / playlist"),
        ("P", "Play / pause music"),
        ("X", "Classic player (Winamp skins)"),
        ("Shift+X", "Player as an object"),
        ("V", "Visualizer behind objects"),
        ("Shift+V", "Spawn a visualizer screen"),
    ],
    &[
        ("#", "SONIC"),
        ("Shift+O", "Sonic joins: ← → run, ↓ roll"),
        ("Space", "Jump, again in the air: fly…"),
        ("↓ + Space", "Spin dash"),
        ("Shift+N", "Next character (yours too)"),
        ("X", "Action (hammer, your moves)"),
        ("E → Sonic", "Acts, 3D, your characters"),
        ("Settings", "Sprite regions, Sonic sounds"),
        ("Pad", "Stick, A jump, X action, Select"),
        ("#", "PLAY"),
        ("E", "Library: examples, acts, 3D…"),
        ("Shift+E", "Challenge editor"),
        ("Space", "Go! (in a challenge)"),
        ("R", "Retry (in a challenge)"),
        ("50 rings", "Giant ring at the goal"),
        ("Special", "← → turn, Space, ↑ forward"),
        ("7 emeralds", "50 rings, Space twice: Super"),
        ("#", "OTHER"),
        ("D", "Debug overlay"),
        ("F1", "This help"),
        ("Esc", "Close / twice: quit"),
        ("Q", "Quit"),
    ],
];

#[derive(Default)]
pub struct Help {
    pub fader: Fader,
}

impl Help {
    pub fn update(&mut self, dt: f32, input: &mut Input) {
        self.fader.update(dt, 7.0);
        if self.fader.open {
            if input.left_pressed || input.right_pressed {
                self.fader.open = false;
            }
            input.over_ui = true;
            input.consumed |= input.left_pressed || input.right_pressed;
            input.wheel = 0.0;
        }
    }

    pub fn draw(&self) {
        if !self.fader.visible() {
            return;
        }
        let f = self.fader.value();
        let (col_w, gap, pad, row_h) = (264.0, 18.0, 26.0, 25.0);
        let rows = COLUMNS.iter().map(|c| c.len()).max().unwrap_or(0);
        let w = COLUMNS.len() as f32 * (col_w + gap) - gap + pad * 2.0;
        let h = rows as f32 * row_h + pad * 2.0 + 44.0;
        // Whole in a small window, bigger in a large one.
        let _page = scale::Page::at(scale::to_fit(w + 20.0, h + 20.0, 1.4));
        let (sw, sh) = (scale::width(), scale::height());
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.02, 0.6 * f));
        let p = Rect::new((sw - w) / 2.0, (sh - h) / 2.0 + (1.0 - f) * 12.0, w, h);
        panel(p, f);

        text_bold("Controls", p.x + pad, p.y + pad + 14.0, 20.0, fade(TEXT, f));
        let hint = format!("{} v{}  ·  click anywhere to close", crate::config::APP_NAME, crate::config::APP_VERSION);
        let x = p.right() - pad - measure(&hint, 12.0);
        text(&hint, x, p.y + pad + 12.0, 12.0, fade(TEXT_MUTED, f));
        // The owner's cat, signing.
        let by = "by TuturuFR";
        let x = x - 24.0 - measure(by, 12.0);
        text(by, x, p.y + pad + 12.0, 12.0, fade(TEXT_DIM, f));
        let cat = super::cat::tile(vec2(x - 46.0, p.y + pad - 10.0), 36.0);
        super::cat::Cat::default().draw(cat, get_time(), f);

        for (ci, col) in COLUMNS.iter().enumerate() {
            let x = p.x + pad + ci as f32 * (col_w + gap);
            let mut y = p.y + pad + 44.0;
            for &(key, desc) in *col {
                if key == "#" {
                    section(x, y, col_w, desc, f);
                } else {
                    let kw = keycap(x, y + 12.0, key, 11.0, f);
                    let desc = cut(desc, col_w - kw - 10.0, 13.0);
                    text(&desc, x + kw + 10.0, baseline(y + 12.0, 13.0), 13.0, fade(TEXT_DIM, f));
                }
                y += row_h;
            }
        }
    }
}

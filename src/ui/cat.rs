//! The cat of the owner's site (tuturufr.com), their trademark: on the title
//! screen and the studio's page, where it blinks, and meows when clicked, in
//! the help, and as the windows' icon. (Theirs, drawn by them: it ships with
//! the programs, unlike other people's sprites.)

use super::scale;
use super::theme::{measure, measure_bold, text, text_bold, TEXT, TEXT_MUTED};
use macroquad::prelude::*;

/// The cat, 16 × 16: `#` its lines, `W` its white, `e` its eyes.
const PIXELS: [&[u8; 16]; 16] = [
    b"................",
    b"................",
    b".....#.....#....",
    b"....#W#...#W#...",
    b"....#WW#.#WW#...",
    b"....#########...",
    b"....##WWWW###...",
    b"...##WWWWWWW#...",
    b"..##WWWWWWWW##..",
    b"..#WWWeWWeWWW#..",
    b"..#WWWWWWWWWW#..",
    b"..##WW#W#W#WW#..",
    b"...#WWW#W#WWW#..",
    b"....##WWWWWW#...",
    b".....#######....",
    b"................",
];
const RED: Color = Color::new(0.910, 0.125, 0.165, 1.0);
const INK: Color = Color::new(0.078, 0.078, 0.078, 1.0);
/// The tile's border and shadow (the site's, on its dark page).
const EDGE: Color = Color::new(0.945, 0.945, 0.945, 1.0);

/// The tile is this many of the cat's pixels wide.
const TILE: f32 = 18.0;
/// How often it blinks, and for how long (seconds).
const BLINK_EVERY: f64 = 3.2;
const BLINK: f64 = 0.14;
/// How long it hops and speaks when it meows.
const MEOW: f64 = 0.9;
const WORDS: [&str; 5] = ["miaou !", "mrrp ?", "nya~", "MIAOU", "prrr…"];

/// The cat, on its tile.
pub struct Cat {
    /// When it last meowed, and what it said.
    meowed: f64,
    word: usize,
}

impl Default for Cat {
    fn default() -> Self {
        Cat { meowed: f64::MIN, word: 0 }
    }
}

/// The tile's square with its top left at `at`, about `size` wide: its
/// pixels are whole ones on the screen.
pub fn tile(at: Vec2, size: f32) -> Rect {
    let whole = screen_dpi_scale() * scale::current();
    let snap = |v: f32| (v * whole).round() / whole;
    let side = snap(size / TILE).max(1.0 / whole) * TILE;
    Rect::new(snap(at.x), snap(at.y), side, side)
}

impl Cat {
    /// It meows: another word than the last one.
    pub fn meow(&mut self, now: f64) {
        self.meowed = now;
        let other = 1 + (now * 1000.0) as usize % (WORDS.len() - 1);
        self.word = (self.word + other) % WORDS.len();
    }

    /// The cat on its red tile `r` (see [`tile`]).
    pub fn draw(&self, r: Rect, now: f64, f: f32) {
        let fade = |c: Color| Color { a: c.a * f, ..c };
        let px = r.w / TILE;
        let edge = px * 0.5;
        let shadow = px * 1.0;
        draw_rectangle(r.x + shadow, r.y + shadow, r.w + edge, r.h + edge, fade(Color { a: 0.35, ..EDGE }));
        draw_rectangle(r.x - edge, r.y - edge, r.w + edge * 2.0, r.h + edge * 2.0, fade(EDGE));
        draw_rectangle(r.x, r.y, r.w, r.h, fade(RED));

        // A hop when it meows: up and back down.
        let since = now - self.meowed;
        let up = if since < MEOW { (since / 0.15).min((MEOW - since) / 0.15).min(1.0) as f32 } else { 0.0 };
        let (x0, y0) = (r.x + px, r.y + px - up * px);
        let shut = now % BLINK_EVERY < BLINK;
        for (y, row) in PIXELS.iter().enumerate() {
            let y = y0 + y as f32 * px;
            for (x, w, kind) in runs(row) {
                let (x, w) = (x0 + x as f32 * px, w as f32 * px);
                let c = if kind == b'#' { INK } else { WHITE };
                draw_rectangle(x, y, w, px, fade(c));
                if kind == b'e' {
                    let h = if shut { px * 0.15 } else { px };
                    draw_rectangle(x, y + (px - h) / 2.0, w, h, fade(INK));
                }
            }
        }
    }

    /// The tile `r`, signed beside it, and what the cat says.
    pub fn sign(&self, r: Rect, now: f64) {
        self.draw(r, now, 1.0);
        let k = r.w / 72.0;
        let x = r.right() + 16.0 * k;
        let (name, size) = ("TuturuFR", 22.0 * k);
        text_bold(name, x, r.y + 36.0 * k, size, TEXT);
        text_bold(".", x + measure_bold(name, size), r.y + 36.0 * k, size, RED);
        text("tuturufr.com", x, r.y + 56.0 * k, 13.0 * k, TEXT_MUTED);

        if now - self.meowed < MEOW {
            let (word, size) = (WORDS[self.word], 15.0 * k);
            let b = Rect::new(r.right() - 16.0 * k, r.y - 14.0 * k, measure(word, size) + 20.0 * k, 26.0 * k);
            let line = 2.0 * k;
            draw_rectangle(b.x, b.y, b.w, b.h, INK);
            draw_rectangle(b.x + line, b.y + line, b.w - 2.0 * line, b.h - 2.0 * line, WHITE);
            text(word, b.x + 10.0 * k, b.y + 18.5 * k, size, INK);
        }
    }
}

/// A row's runs of the same pixel: where, how many, which.
fn runs(row: &[u8; 16]) -> impl Iterator<Item = (usize, usize, u8)> + '_ {
    let mut x = 0;
    std::iter::from_fn(move || {
        while x < 16 {
            let (from, kind) = (x, row[x]);
            while x < 16 && row[x] == kind {
                x += 1;
            }
            if kind != b'.' {
                return Some((from, x - from, kind));
            }
        }
        None
    })
}

/// The cat on red as a square picture (RGBA) of `16 * k` pixels a side.
fn picture<const N: usize>(k: usize) -> [u8; N] {
    let side = 16 * k;
    let mut out = [0; N];
    for (i, p) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let c = match PIXELS[i / side / k][i % side / k] {
            b'.' => RED,
            b'W' => WHITE,
            _ => INK,
        };
        *p = c.into();
    }
    out
}

/// The cat on red, to put on things.
pub fn texture() -> Texture2D {
    let t = Texture2D::from_rgba8(64, 64, &picture::<{ 64 * 64 * 4 }>(4));
    t.set_filter(FilterMode::Nearest);
    t
}

/// The programs' window icon.
pub fn icon() -> miniquad::conf::Icon {
    miniquad::conf::Icon { small: picture(1), medium: picture(2), big: picture(4) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web page's icon, drawn from the same pixels.
    fn svg() -> String {
        let mut paths = [String::new(), String::new()];
        for (y, row) in PIXELS.iter().enumerate() {
            for (x, w, kind) in runs(row) {
                paths[usize::from(kind != b'W')] += &format!("M{x} {y}h{w}v1h-{w}z");
            }
        }
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16' shape-rendering='crispEdges'>\
             <path fill='#e8202a' d='M0 0h16v16H0z'/><path fill='#fff' d='{}'/><path fill='#141414' d='{}'/></svg>",
            paths[0], paths[1]
        )
    }

    #[test]
    fn the_web_page_has_the_cat_as_its_icon() {
        let href = format!("data:image/svg+xml,{}", svg().replace('#', "%23"));
        assert!(include_str!("../../web/index.html").contains(&href), "web/index.html's icon should be:\n{href}");
    }

    #[test]
    fn the_icon_is_the_cat_on_red() {
        let icon = icon();
        let at = |x: usize, y: usize| &icon.big[(y * 64 + x) * 4..][..4];
        assert_eq!(at(0, 0), [232, 31, 42, 255], "red around");
        assert_eq!(at(4 * 5, 4 * 2), [19, 19, 19, 255], "the ear's tip");
        assert_eq!(at(4 * 7, 4 * 8), [255, 255, 255, 255], "its face");
        assert_eq!(icon.small.len(), 16 * 16 * 4);
    }
}

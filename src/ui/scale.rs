//! Pages and panels are laid out for a window of a certain size, and shown
//! smaller in a window that has less room, a little bigger in one that has
//! plenty: while a [`Page`] is held, [`width`], [`height`], text, clipping
//! and the pointer are all in the page's own units.

use macroquad::prelude::*;
use std::cell::Cell;

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
}

/// Screen units per unit of the page being laid out (1 outside of one).
pub fn current() -> f32 {
    SCALE.with(Cell::get)
}

/// The window's width, in the page's units.
pub fn width() -> f32 {
    screen_width() / current()
}

/// The window's height, in the page's units.
pub fn height() -> f32 {
    screen_height() / current()
}

/// Draw in the page's units (after a camera of one's own).
pub fn camera() {
    let k = current();
    if k == 1.0 {
        set_default_camera();
        return;
    }
    let (w, h) = (width(), height());
    set_camera(&Camera2D { target: vec2(w / 2.0, h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), ..Default::default() });
}

/// The scale that makes something `w` × `h` fit a window of `window`: never
/// more than `most`, and exactly 1 when it is about right as it is (so text
/// and lines stay as they were drawn).
fn fitting(w: f32, h: f32, most: f32, window: Vec2) -> f32 {
    let k = (window.x / w).min(window.y / h).clamp(0.4, most.max(0.4));
    if (1.0..1.15).contains(&k) {
        1.0
    } else {
        k
    }
}

/// Scale for a page or panel that needs `w` × `h`, at most `most`.
pub fn to_fit(w: f32, h: f32, most: f32) -> f32 {
    fitting(w, h, most, vec2(screen_width(), screen_height()))
}

/// Lays out and draws at a scale until it is dropped.
#[must_use]
pub struct Page {
    before: f32,
}

impl Page {
    /// At `k` screen units per unit.
    pub fn at(k: f32) -> Page {
        let before = current();
        SCALE.with(|s| s.set(k));
        camera();
        Page { before }
    }

    /// A full-screen page that needs at least `w` × `h`, at most `most`
    /// times bigger.
    pub fn new(w: f32, h: f32, most: f32) -> Page {
        Page::at(to_fit(w, h, most))
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        SCALE.with(|s| s.set(self.before));
        camera();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_shrink_to_fit_and_grow_only_so_far() {
        let page = |w, h| fitting(1000.0, 700.0, 1.5, vec2(w, h));
        // Too narrow or too low: smaller, by whichever is worse.
        assert_eq!(page(800.0, 700.0), 0.8);
        assert_eq!(page(1000.0, 350.0), 0.5);
        // About right: exactly as laid out.
        assert_eq!(page(1100.0, 720.0), 1.0);
        // Plenty of room: bigger, up to the most asked for.
        assert_eq!(page(1300.0, 910.0), 1.3);
        assert_eq!(page(4000.0, 3000.0), 1.5);
        // A tiny window still shows something.
        assert_eq!(page(100.0, 100.0), 0.4);
    }
}

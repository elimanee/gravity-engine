//! The studio's *Sounds* page: each of the Sonic game's sounds, which of the
//! player's files plays it (found by name or by its Sonic 1 number, chosen
//! here, or the game's own), to listen to and change; and *Sonic sounds…*
//! in the game, which puts sound files in place.

use super::*;
use crate::audio::pack::{self, Choices, Clip, Cue, Found};
use crate::ui::theme::*;
use crate::ui::widgets::{button, draw_button, draw_stepper, stepper};

/// The page's top bar buttons.
#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Add,
    Save,
    Close,
}

pub(super) struct SoundsPage {
    /// The sound files in the folder, and what is chosen for each cue.
    files: Vec<String>,
    choices: Choices,
    /// As it was opened or last saved.
    saved: Choices,
    /// Files read so far (to listen to).
    clips: HashMap<String, Option<Clip>>,
    /// A close with unsaved changes, to be asked again (seconds left).
    drop_asked: f32,
    pub notes: Vec<String>,
}

/// What a cue plays: the file found for it automatically (`None` in the
/// choices), the game's own (`""`), or a file.
fn choice_of(choices: &Choices, cue: Cue) -> Option<&str> {
    choices.0.get(cue.key()).map(|s| s.as_str())
}

impl SoundsPage {
    pub fn new() -> SoundsPage {
        let dir = pack::folder();
        let files = dir.as_deref().map(pack::files_in).unwrap_or_default();
        let choices = dir.as_deref().map(Choices::read).unwrap_or_default();
        SoundsPage { files, saved: choices.clone(), choices, clips: HashMap::new(), drop_asked: 0.0, notes: vec![] }
    }

    fn dirty(&self) -> bool {
        self.choices != self.saved
    }

    /// The options a cue steps through: automatic, the game's own, each file.
    fn options(&self) -> usize {
        2 + self.files.len()
    }

    fn option_of(&self, cue: Cue) -> usize {
        match choice_of(&self.choices, cue) {
            None => 0,
            Some("") => 1,
            Some(f) => self.files.iter().position(|x| x == f).map_or(0, |i| i + 2),
        }
    }

    fn set_option(&mut self, cue: Cue, k: usize) {
        let key = cue.key().to_string();
        match k {
            0 => {
                self.choices.0.remove(&key);
            }
            1 => {
                self.choices.0.insert(key, String::new());
            }
            k => {
                if let Some(f) = self.files.get(k - 2) {
                    self.choices.0.insert(key, f.clone());
                }
            }
        }
    }

    /// What `cue` plays now, in words, and whether it is a file.
    fn shown(&self, cue: Cue) -> (String, bool) {
        let found = pack::file_for(cue, &self.files, &self.choices);
        let own = if cue.fallback().is_some() { "The game's own" } else { "None (silent)" };
        match (choice_of(&self.choices, cue), found) {
            (_, Some((f, Found::Chosen))) => (f, true),
            (Some(_), _) => (own.to_string(), false),
            (None, Some((f, Found::Sonic1))) => (format!("Auto: {f} (Sonic 1)"), true),
            (None, Some((f, _))) => (format!("Auto: {f}"), true),
            (None, None) => (format!("Auto: {}", own.to_lowercase()), false),
        }
    }

    /// The file `cue` plays, read (kept for listening again).
    fn clip(&mut self, cue: Cue) -> Option<Clip> {
        let (name, _) = pack::file_for(cue, &self.files, &self.choices)?;
        let dir = pack::folder()?;
        self.clips
            .entry(name.clone())
            .or_insert_with(|| std::fs::read(dir.join(&name)).ok().and_then(|b| pack::decode_wav(&b).ok()))
            .clone()
    }

    /// Read the folder again (after sounds were added).
    fn refresh(&mut self) {
        self.files = pack::folder().as_deref().map(pack::files_in).unwrap_or_default();
        self.clips.clear();
    }
}

/// Where things are on the page.
struct Layout {
    top: Vec<(Rect, Ask)>,
    rows: Vec<(Cue, Rect, Rect)>,
}

const ROW_H: f32 = 34.0;

fn layout() -> Layout {
    let (sw, sh) = (screen_width(), screen_height());
    let mut top = vec![];
    let mut x = sw - 16.0;
    for (w, a) in [(76.0, Ask::Close), (76.0, Ask::Save), (120.0, Ask::Add)] {
        x -= w;
        top.push((Rect::new(x, 14.0, w, 32.0), a));
        x -= 6.0;
    }
    let per_column = Cue::ALL.len().div_ceil(2);
    let col_w = ((sw - 48.0) / 2.0).min(520.0);
    let x0 = (sw - 2.0 * col_w - 16.0) / 2.0;
    let y0 = 96.0;
    let row_h = ((sh - y0 - 40.0) / per_column as f32).min(ROW_H);
    let rows = Cue::ALL
        .into_iter()
        .enumerate()
        .map(|(i, cue)| {
            let (col, row) = (i / per_column, i % per_column);
            let x = x0 + col as f32 * (col_w + 16.0);
            let y = y0 + row as f32 * row_h;
            let play = Rect::new(x, y + 2.0, 30.0, row_h - 6.0);
            let pick = Rect::new(x + 190.0, y + 2.0, col_w - 190.0, row_h - 6.0);
            (cue, play, pick)
        })
        .collect();
    Layout { top, rows }
}

impl App {
    /// The studio's *Sounds* page.
    pub(super) fn open_sounds(&mut self) {
        self.audio.reload_pack();
        self.sounds_page = Some(SoundsPage::new());
    }

    /// A frame of the *Sounds* page, over the whole screen.
    pub(super) fn sounds_frame(&mut self, dt: f32) {
        set_default_camera();
        let mut input = Input::gather();
        let l = layout();
        let Some(page) = self.sounds_page.as_mut() else { return };
        page.drop_asked = (page.drop_asked - dt).max(0.0);
        let mut ask = None;
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if is_key_pressed(KeyCode::Escape) {
            ask = Some(Ask::Close);
        } else if ctrl && is_key_pressed(KeyCode::S) {
            ask = Some(Ask::Save);
        }
        for &(r, a) in &l.top {
            if button(r, &mut input) {
                ask = Some(a);
            }
        }
        let mut listen = None;
        for &(cue, play, pick) in &l.rows {
            if button(play, &mut input) {
                listen = Some(cue);
            }
            // Each step plays what is chosen.
            let d = stepper(pick, &mut input);
            if d != 0 {
                let n = page.options() as i32;
                let k = (page.option_of(cue) as i32 + d).rem_euclid(n) as usize;
                page.set_option(cue, k);
                listen = Some(cue);
            }
        }
        if let Some(cue) = listen {
            match page.clip(cue) {
                Some(clip) => self.audio.play_clip(&clip, 0.6 * self.s.sfx_volume.max(0.3)),
                None => {
                    if let Some(sound) = cue.fallback() {
                        self.audio.play_sfx(get_time(), sound, 0.6, 0.0, 1.0);
                    }
                }
            }
        }
        match ask {
            Some(Ask::Close) => {
                let page = self.sounds_page.as_mut().expect("open");
                if page.dirty() && page.drop_asked <= 0.0 {
                    page.drop_asked = 4.0;
                    page.notes.push("Unsaved changes: again to drop them (or Save first)".into());
                } else {
                    self.sounds_page = None;
                    self.audio.reload_pack();
                    return;
                }
            }
            Some(Ask::Save) => self.save_sounds(),
            Some(Ask::Add) => self.add_sounds(),
            None => {}
        }
        let Some(page) = self.sounds_page.as_mut() else { return };
        for n in page.notes.drain(..) {
            self.toasts.info(n);
        }
        if let Some(page) = self.sounds_page.as_ref() {
            draw_sounds(page, &l, input.mouse);
        }
        self.toasts.update(dt);
        self.toasts.draw(56.0, &self.jobs, dt);
    }

    fn save_sounds(&mut self) {
        let Some(page) = self.sounds_page.as_mut() else { return };
        let Some(dir) = pack::folder() else { return };
        match page.choices.write(&dir) {
            Ok(()) => {
                page.saved = page.choices.clone();
                self.audio.reload_pack();
                self.toasts.success("Sounds saved  ·  the game plays them");
            }
            Err(e) => self.toasts.error(format!("Could not save the sounds: {e}")),
        }
    }

    /// Put sound files (WAVs, or a zip of them) in the Sonic folder's
    /// `sounds/`: in the game (*Sonic sounds…*) and on the *Sounds* page.
    pub(super) fn add_sounds(&mut self) {
        let Some(dir) = pack::folder() else {
            self.toasts.info("Sound files play in the desktop version (the web one keeps its own sounds)");
            return;
        };
        let picked = crate::dialog::FileDialog::new()
            .add_filter("Sounds (WAV, or a zip of them)", &["wav", "WAV", "zip", "ZIP"])
            .pick_files();
        let Some(paths) = picked else { return };
        match pack::install(&paths, &dir) {
            Ok(0) => self.toasts.warn("No WAV sounds in that"),
            Ok(n) => {
                self.audio.reload_pack();
                let (used, sonic1) = (self.audio.pack().clips.len(), self.audio.pack().by_sonic1_number());
                let by = if sonic1 > 0 { format!(" ({sonic1} by their Sonic 1 numbers)") } else { String::new() };
                self.toasts.success(format!("{n} sounds added  ·  {used} of the game's sounds play from them{by}"));
            }
            Err(e) => self.toasts.error(format!("Could not add the sounds: {e}")),
        }
        if let Some(page) = self.sounds_page.as_mut() {
            page.refresh();
        }
    }
}

fn draw_sounds(page: &SoundsPage, l: &Layout, m: Vec2) {
    let (sw, sh) = (screen_width(), screen_height());
    clear_background(Color::new(0.05, 0.05, 0.09, 1.0));
    text_bold("Sounds", 16.0, 38.0, 22.0, TEXT);
    let line = "The Sonic game's sounds: the game's own, or your sound files (WAV) in its Sonic folder's sounds/";
    text(line, 110.0, 36.0, 12.0, TEXT_DIM);
    for &(r, a) in &l.top {
        let (label, lit) = match a {
            Ask::Add => ("Add sounds…", false),
            Ask::Save => ("Save", page.dirty()),
            Ask::Close => ("Close", false),
        };
        draw_button(r, label, r.contains(m), lit, 1.0);
    }
    let played = Cue::ALL.iter().filter(|&&c| pack::file_for(c, &page.files, &page.choices).is_some()).count();
    let state = match page.files.len() {
        0 => "No sound files yet: Add sounds… (a zip of WAVs, such as a Sonic 1 rip named S1_A0.wav…, or WAVs named jump.wav, ring.wav…)".to_string(),
        n => format!("{n} sound files  ·  {played} of the game's {} sounds play from them  ·  ◀ ▶ choose (and play)  ·  ▶ listen", Cue::ALL.len()),
    };
    text(&state, 16.0, 74.0, 13.0, if page.files.is_empty() { WARNING } else { TEXT_MUTED });
    for &(cue, play, pick) in &l.rows {
        draw_button(play, "▶", play.contains(m), false, 1.0);
        let label_y = play.y + play.h / 2.0;
        text(cue.label(), play.right() + 10.0, label_y + 5.0, 13.0, TEXT);
        let (shown, file) = page.shown(cue);
        let colour = if file { ACCENT_HI } else { TEXT_MUTED };
        draw_stepper(pick, "", &crate::ui::library::fit(&shown, pick.w - 70.0, 12.0), colour, m, 1.0);
    }
    if let Some(dir) = pack::folder() {
        let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
        let shown = dir.display().to_string();
        let shown = match shown.strip_prefix(&home) {
            Some(rest) if !home.is_empty() => format!("~{rest}"),
            _ => shown,
        };
        text_centered(
            &format!("Kept in {shown}  ·  sounds.json keeps what is chosen  ·  Esc: back"),
            sw / 2.0,
            sh - 20.0,
            11.0,
            TEXT_MUTED,
        );
    }
}

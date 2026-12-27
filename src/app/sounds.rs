//! The studio's *Sounds* page: each of the Sonic game's sounds, which of the
//! player's files plays it (found by name or by its Sonic 1 number, chosen
//! here, or the game's own), to listen to and change; and *Sonic sounds…*
//! in the game, which puts sound files in place.

use super::*;
use crate::audio::pack::{self, Choices, Clip, Cue, Found};
use crate::ui::scale;
use crate::ui::theme::*;
use crate::ui::widgets::{button, cut, draw_button, draw_stepper, stepper};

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
    /// The list of what a sound can play, open on it.
    list: Option<List>,
    /// A close with unsaved changes, to be asked again (seconds left).
    drop_asked: f32,
    pub notes: Vec<String>,
}

/// The list opened by a click on what a sound plays: one line for each
/// choice, tried as they are clicked.
struct List {
    cue: Cue,
    /// Lines scrolled past.
    scroll: usize,
}

/// Lines the list shows at once, at most.
const LINES: usize = 15;
const LINE_H: f32 = 28.0;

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
        SoundsPage {
            files,
            saved: choices.clone(),
            choices,
            clips: HashMap::new(),
            list: None,
            drop_asked: 0.0,
            notes: vec![],
        }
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

    /// The line of the list for option `k` of `cue`, and what else plays it.
    fn line(&self, cue: Cue, k: usize) -> (String, String) {
        match k {
            0 => {
                let alone = Choices::default();
                let by = match pack::file_for(cue, &self.files, &alone) {
                    Some((f, Found::Sonic1)) => format!("{f} (Sonic 1)"),
                    Some((f, _)) => f,
                    None => "no file named for it".to_string(),
                };
                ("Automatic".to_string(), by)
            }
            1 if cue.fallback().is_some() => ("The game's own".to_string(), String::new()),
            1 => ("None (silent)".to_string(), String::new()),
            k => {
                let f = self.files.get(k - 2).cloned().unwrap_or_default();
                let others: Vec<&str> = Cue::ALL
                    .into_iter()
                    .filter(|&c| c != cue)
                    .filter(|&c| pack::file_for(c, &self.files, &self.choices).is_some_and(|(x, _)| x == f))
                    .map(|c| c.label())
                    .collect();
                (f, others.join(", "))
            }
        }
    }

    /// Scroll the list so that what its sound plays is in view.
    fn show_chosen(&mut self) {
        let Some(cue) = self.list.as_ref().map(|l| l.cue) else { return };
        let (k, n) = (self.option_of(cue), self.options());
        if let Some(l) = &mut self.list {
            let most = n.saturating_sub(LINES);
            l.scroll = l.scroll.clamp((k + 1).saturating_sub(LINES), k).min(most);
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

    /// `cue` goes `d` options on.
    fn step(&mut self, cue: Cue, d: i32) {
        let n = self.options() as i32;
        self.set_option(cue, (self.option_of(cue) as i32 + d).rem_euclid(n) as usize);
    }

    /// The open list's keys and clicks (nothing under it takes them); the
    /// sound to play, when another choice was made.
    fn list_input(&mut self, input: &mut Input) -> Option<Cue> {
        let n = self.options();
        let list = self.list.as_mut()?;
        let cue = list.cue;
        let most = n.saturating_sub(LINES);
        if input.wheel != 0.0 {
            list.scroll = if input.wheel > 0.0 { list.scroll.saturating_sub(3) } else { (list.scroll + 3).min(most) };
        }
        let (panel, lines, done) = list_layout(n);
        let scroll = list.scroll;
        let mut listen = None;
        let line = lines.iter().position(|&r| button(r, input));
        if let Some(k) = line {
            self.set_option(cue, scroll + k);
            listen = Some(cue);
        }
        for (key, d) in [(KeyCode::Up, -1), (KeyCode::Down, 1)] {
            if is_key_pressed(key) {
                self.step(cue, d);
                self.show_chosen();
                listen = Some(cue);
            }
        }
        let away = input.left_pressed && !panel.contains(input.mouse);
        let key = [KeyCode::Escape, KeyCode::Enter, KeyCode::KpEnter].into_iter().any(is_key_pressed);
        if button(done, input) || away || key {
            self.list = None;
        }
        input.consumed = true;
        listen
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

/// The list's panel, its lines and its *Done* button.
fn list_layout(options: usize) -> (Rect, Vec<Rect>, Rect) {
    let n = options.min(LINES);
    let (w, h) = (520.0, 56.0 + n as f32 * LINE_H + 54.0);
    let p = Rect::new((scale::width() - w) / 2.0, (scale::height() - h) / 2.0, w, h);
    let lines =
        (0..n).map(|k| Rect::new(p.x + 14.0, p.y + 50.0 + k as f32 * LINE_H, p.w - 28.0, LINE_H - 2.0)).collect();
    (p, lines, Rect::new(p.right() - 14.0 - 90.0, p.bottom() - 42.0, 90.0, 30.0))
}

const ROW_H: f32 = 40.0;

fn layout() -> Layout {
    let (sw, sh) = (scale::width(), scale::height());
    let mut top = vec![];
    let mut x = sw - 16.0;
    for (w, a) in [(76.0, Ask::Close), (76.0, Ask::Save), (120.0, Ask::Add)] {
        x -= w;
        top.push((Rect::new(x, 14.0, w, 32.0), a));
        x -= 6.0;
    }
    let per_column = Cue::ALL.len().div_ceil(2);
    let col_w = ((sw - 48.0) / 2.0).min(560.0);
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
            let play = Rect::new(x, y + 2.0, 30.0, row_h - 8.0);
            let pick = Rect::new(x + 190.0, y + 2.0, col_w - 190.0, row_h - 8.0);
            (cue, play, pick)
        })
        .collect();
    Layout { top, rows }
}

/// The middle of a stepper, between its arrows.
fn name_of(pick: Rect) -> Rect {
    Rect::new(pick.x + 30.0, pick.y, pick.w - 60.0, pick.h)
}

impl App {
    /// The studio's *Sounds* page.
    pub(super) fn open_sounds(&mut self) {
        self.audio.reload_pack();
        self.sounds_page = Some(SoundsPage::new());
    }

    /// A frame of the *Sounds* page, over the whole screen.
    pub(super) fn sounds_frame(&mut self, dt: f32) {
        let _page = scale::Page::new(1000.0, 620.0, 1.6);
        let mut input = Input::gather();
        let l = layout();
        let Some(page) = self.sounds_page.as_mut() else { return };
        page.drop_asked = (page.drop_asked - dt).max(0.0);
        let mut listen = None;
        if page.list.is_some() {
            listen = page.list_input(&mut input);
        }
        let mut ask = None;
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if input.consumed {
            // The list's.
        } else if is_key_pressed(KeyCode::Escape) {
            ask = Some(Ask::Close);
        } else if ctrl && is_key_pressed(KeyCode::S) {
            ask = Some(Ask::Save);
        }
        for &(r, a) in &l.top {
            if button(r, &mut input) {
                ask = Some(a);
            }
        }
        for &(cue, play, pick) in &l.rows {
            if button(play, &mut input) {
                listen = Some(cue);
            }
            // The name opens the list; each step plays what is chosen.
            if button(name_of(pick), &mut input) {
                page.list = Some(List { cue, scroll: 0 });
                page.show_chosen();
            }
            let d = stepper(pick, &mut input);
            if d != 0 {
                page.step(cue, d);
                listen = Some(cue);
            }
        }
        if let Some(cue) = listen {
            match (page.clip(cue), cue.fallback()) {
                (Some(clip), _) => self.audio.play_clip(&clip, 0.6 * self.s.sfx_volume.max(0.3)),
                (None, Some(sound)) => self.audio.play_sfx(get_time(), sound, 0.6, 0.0, 1.0),
                (None, None) => self.toasts.status("silent", format!("{}: silent, no file plays it", cue.label())),
            }
        }
        let dropped: Vec<_> = get_dropped_files().into_iter().filter_map(|f| f.path).collect();
        if !dropped.is_empty() {
            self.install_sounds(&dropped);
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
        self.page_toasts(dt);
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
    /// `sounds/`.
    pub(super) fn add_sounds(&mut self) {
        if pack::folder().is_none() {
            self.toasts.info("Sound files play in the desktop version (the web one keeps its own sounds)");
            return;
        }
        let picked = crate::dialog::FileDialog::new()
            .add_filter("Sounds (WAV, or a zip of them)", &["wav", "WAV", "zip", "ZIP"])
            .pick_files();
        if let Some(paths) = picked {
            self.install_sounds(&paths);
        }
    }

    /// The sounds in `paths` go in the Sonic folder, and play from now on.
    pub(super) fn install_sounds(&mut self, paths: &[std::path::PathBuf]) {
        let Some(dir) = pack::folder() else { return };
        match pack::install(paths, &dir) {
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

fn draw_sounds(page: &SoundsPage, l: &Layout, pointer: Vec2) {
    // Under the open list, nothing lights up.
    let m = if page.list.is_some() { vec2(-1.0, -1.0) } else { pointer };
    let (sw, sh) = (scale::width(), scale::height());
    clear_background(Color::new(0.05, 0.05, 0.09, 1.0));
    text_bold("Sounds", 16.0, 38.0, 22.0, TEXT);
    text("The Sonic game's sounds: the game's own, or your sound files (WAV)", 110.0, 36.0, 13.0, TEXT_DIM);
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
        0 => "No sound files yet: Add sounds…, or drop them here (WAVs named jump.wav, ring.wav…, or a zip of them, such as a Sonic 1 rip)"
            .to_string(),
        n => format!("{n} sound files  ·  {played} of the game's {} sounds play from them  ·  click a name to choose from the list  ·  ▶ listen", Cue::ALL.len()),
    };
    text(&cut(&state, sw - 32.0, 13.0), 16.0, 74.0, 13.0, if page.files.is_empty() { WARNING } else { TEXT_MUTED });
    for &(cue, play, pick) in &l.rows {
        draw_button(play, "▶", play.contains(m), false, 1.0);
        let label_y = play.y + play.h / 2.0;
        text(cue.label(), play.right() + 10.0, label_y + 5.0, 13.0, TEXT);
        let (shown, file) = page.shown(cue);
        let colour = if file { ACCENT_HI } else { TEXT_MUTED };
        draw_stepper(pick, "", &cut(&shown, pick.w - 80.0, 14.0), colour, m, 1.0);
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
    if let Some(list) = &page.list {
        draw_list(page, list, pointer);
    }
}

fn draw_list(page: &SoundsPage, list: &List, m: Vec2) {
    draw_rectangle(0.0, 0.0, scale::width(), scale::height(), Color::new(0.0, 0.0, 0.02, 0.6));
    let n = page.options();
    let (p, lines, done) = list_layout(n);
    panel(p, 1.0);
    text_bold(list.cue.label(), p.x + 18.0, p.y + 32.0, 17.0, TEXT);
    let hint = "each choice plays as you click it  ·  ↑ ↓";
    text(hint, p.right() - 18.0 - measure(hint, 12.0), p.y + 31.0, 12.0, TEXT_MUTED);
    let chosen = page.option_of(list.cue);
    for (k, r) in lines.iter().enumerate().map(|(k, r)| (list.scroll + k, *r)) {
        let (on, over) = (k == chosen, r.contains(m));
        if on || over {
            rrect(r, 6.0, if on { mix(SURFACE_2, ACCENT, 0.45) } else { SURFACE_HI });
        }
        let (name, note) = page.line(list.cue, k);
        let name = cut(&name, r.w * 0.55, 13.0);
        text_left(r, 12.0, &name, 13.0, if on || over || k < 2 { TEXT } else { TEXT_DIM });
        let x = r.x + 24.0 + measure(&name, 13.0);
        let note = cut(&note, r.right() - 12.0 - x, 11.0);
        text(&note, r.right() - 12.0 - measure(&note, 11.0), baseline(r.y + r.h / 2.0, 11.0), 11.0, TEXT_MUTED);
    }
    let foot = match (page.files.len(), n > LINES) {
        (0, _) => "No sound files yet: Add sounds… puts them here".to_string(),
        (k, true) => format!("{k} files  ·  scroll for more"),
        (k, false) => format!("{k} files"),
    };
    text(&foot, p.x + 18.0, baseline(done.y + done.h / 2.0, 12.0), 12.0, TEXT_MUTED);
    draw_button(done, "Done", done.contains(m), true, 1.0);
}

//! Library panel (E): example scenes, challenges, the player's own
//! challenges and Sonic's acts.

use super::theme::*;
use super::widgets::*;
use super::{icons, scale, Action, Fader, Input};
use crate::library::{acts, challenges, examples};
use crate::physics::zones::ZoneKind;
use crate::sonic::Character;
use crate::three::sandbox::Scene;
use crate::three::Place;
use macroquad::prelude::*;
use std::collections::BTreeMap;

const COLS: usize = 4;
const CELL_W: f32 = 200.0;
const CELL_H: f32 = 96.0;
const GAP: f32 = 10.0;
const PAD: f32 = 18.0;
const HEAD: f32 = 76.0;
const ROWS: usize = 4;

/// Progress and the player's challenges, for drawing.
pub struct LibraryData<'a> {
    pub done: &'a [String],
    pub stars: &'a BTreeMap<String, u8>,
    /// (name, id, ink) of each of "My challenges".
    pub mine: &'a [(String, String, f32)],
    /// Best score per act cleared.
    pub act_scores: &'a BTreeMap<String, u32>,
    /// Who plays the acts.
    pub character: Character,
    /// Names of "My levels".
    pub levels: &'a [String],
    /// The chaos emeralds found (one bit each).
    pub emeralds: u8,
    /// The seed of the last random act played.
    pub random: Option<u64>,
    /// The longest 3D run (m).
    pub best_3d: f32,
}

/// Cells before the acts in the Sonic tab.
const EXTRA: usize = 5;

#[derive(Clone, Copy, PartialEq, Default)]
enum Tab {
    #[default]
    Examples,
    Challenges,
    Mine,
    Three,
    Sonic,
}

#[derive(Default)]
pub struct Library {
    pub fader: Fader,
    tab: Tab,
    /// Rows scrolled past (mouse wheel).
    scroll: usize,
}

impl Library {
    /// Cells in the current tab.
    /// `(mine, levels)`: how many of "My challenges" and "My levels" there are.
    fn total(&self, (mine, levels): (usize, usize)) -> usize {
        match self.tab {
            Tab::Examples => examples::ALL.len(),
            Tab::Challenges => challenges::ALL.len(),
            Tab::Mine => mine + 1,
            // The sandbox's scenes, the zone, the run.
            Tab::Three => Scene::ALL.len() + 2,
            // "New level", "Random act", "3D run", "3D zone", "Characters",
            // the built-in acts, then the player's levels.
            Tab::Sonic => EXTRA + acts::ALL.len() + levels,
        }
    }

    /// Cells shown (the rest is scrolled away).
    fn count(&self, mine: (usize, usize)) -> usize {
        self.total(mine).saturating_sub(self.scroll * COLS).min(ROWS * COLS)
    }

    /// Rows that can be scrolled.
    fn max_scroll(&self, mine: (usize, usize)) -> usize {
        self.total(mine).div_ceil(COLS).saturating_sub(ROWS)
    }

    fn panel(&self) -> Rect {
        let rows = ROWS;
        let w = COLS as f32 * CELL_W + (COLS - 1) as f32 * GAP + PAD * 2.0;
        let h = rows as f32 * CELL_H + (rows - 1) as f32 * GAP + PAD * 2.0 + HEAD;
        Rect::new((scale::width() - w) / 2.0, (scale::height() - h) / 2.0, w, h)
    }

    /// The scale the panel shows at: whole in a small window, bigger in a
    /// large one.
    fn scale() -> f32 {
        scale::to_fit(900.0, 560.0, 1.4)
    }

    fn tabs(p: Rect) -> [Rect; 5] {
        let mut x = p.x + PAD;
        [76.0, 84.0, 102.0, 40.0, 58.0].map(|w| {
            let r = Rect::new(x, p.y + 44.0, w, 26.0);
            x += w + 5.0;
            r
        })
    }

    /// The character buttons (Sonic tab), right of the tabs: the built-in
    /// ones, then "Yours" (the player's own, in turn).
    fn characters(p: Rect) -> [Rect; Character::ALL.len() + 1] {
        let (w, own) = (61.0, 50.0);
        let n = Character::ALL.len() as f32;
        let x0 = p.x + p.w - PAD - n * (w + 4.0) - own;
        std::array::from_fn(|k| {
            let w = if k < Character::ALL.len() { w } else { own };
            Rect::new(x0 + k as f32 * (61.0 + 4.0), p.y + 44.0, w, 26.0)
        })
    }

    /// The "Edit" button of a "My challenges" cell.
    fn edit_button(cell: Rect) -> Rect {
        Rect::new(cell.x + cell.w - 52.0, cell.y + cell.h - 28.0, 42.0, 20.0)
    }

    fn cell(p: Rect, i: usize) -> Rect {
        Rect::new(
            p.x + PAD + (i % COLS) as f32 * (CELL_W + GAP),
            p.y + PAD + HEAD + (i / COLS) as f32 * (CELL_H + GAP),
            CELL_W,
            CELL_H,
        )
    }

    pub fn open(&mut self, challenges: bool) {
        self.fader.open = true;
        self.tab = if challenges { Tab::Challenges } else { Tab::Examples };
        self.scroll = 0;
    }

    /// Open on the Sonic tab.
    pub fn open_sonic(&mut self) {
        self.fader.open = true;
        self.tab = Tab::Sonic;
        self.scroll = 0;
    }

    /// `mine`: how many of "My challenges" and "My levels" there are;
    /// `played`: who plays the acts.
    pub fn update(
        &mut self,
        dt: f32,
        mine: (usize, usize),
        played: Character,
        input: &mut Input,
        actions: &mut Vec<Action>,
    ) {
        self.fader.update(dt, 7.0);
        if !self.fader.open {
            return;
        }
        let k = Self::scale();
        let _page = scale::Page::at(k);
        input.at_scale(k, |input| self.pointed(mine, played, input, actions));
    }

    /// The pointer over the open panel (in its units).
    fn pointed(&mut self, mine: (usize, usize), played: Character, input: &mut Input, actions: &mut Vec<Action>) {
        let p = self.panel();
        if input.wheel != 0.0 {
            let up = input.wheel > 0.0;
            self.scroll = if up { self.scroll.saturating_sub(1) } else { (self.scroll + 1).min(self.max_scroll(mine)) };
        }
        if input.left_pressed {
            let tabs = Self::tabs(p);
            let before = self.tab;
            if tabs[0].contains(input.mouse) {
                self.tab = Tab::Examples;
            } else if tabs[1].contains(input.mouse) {
                self.tab = Tab::Challenges;
            } else if tabs[2].contains(input.mouse) {
                self.tab = Tab::Mine;
            } else if tabs[3].contains(input.mouse) {
                self.tab = Tab::Three;
            } else if tabs[4].contains(input.mouse) {
                self.tab = Tab::Sonic;
            } else if let Some(k) = (0..Character::ALL.len() + 1)
                .find(|&k| self.tab == Tab::Sonic && Self::characters(p)[k].contains(input.mouse))
            {
                let yours = crate::sonic::custom::all();
                actions.push(match Character::ALL.get(k) {
                    Some(&c) => Action::SetCharacter(c),
                    // The player's own in turn (none yet: make one).
                    None => match yours.iter().position(|&c| c == played) {
                        _ if yours.is_empty() => Action::EditCharacters,
                        Some(i) => Action::SetCharacter(yours[(i + 1) % yours.len()]),
                        None => Action::SetCharacter(yours[0]),
                    },
                });
                if Character::ALL.len() == k && yours.is_empty() {
                    self.fader.open = false;
                }
            } else if let Some(slot) = (0..self.count(mine)).find(|&i| Self::cell(p, i).contains(input.mouse)) {
                let i = self.scroll * COLS + slot;
                let edit = Self::edit_button(Self::cell(p, slot)).contains(input.mouse);
                actions.push(match self.tab {
                    Tab::Examples => Action::LoadExample(i),
                    Tab::Challenges => Action::StartChallenge(i),
                    Tab::Mine if i == 0 => Action::OpenEditor(None),
                    Tab::Mine if edit => Action::OpenEditor(Some(i - 1)),
                    Tab::Mine => Action::StartCustom(i - 1),
                    Tab::Three => Action::Play3d(three_place(i)),
                    Tab::Sonic if i == 0 => Action::EditLevel(None),
                    Tab::Sonic if i == 1 => Action::RandomAct { edit },
                    Tab::Sonic if i == 2 => Action::Play3d(Place::Run),
                    Tab::Sonic if i == 3 => Action::Play3d(Place::Zone),
                    Tab::Sonic if i == 4 => Action::EditCharacters,
                    Tab::Sonic if i < acts::ALL.len() + EXTRA => Action::OpenAct(i - EXTRA),
                    Tab::Sonic if edit => Action::EditLevel(Some(i - EXTRA - acts::ALL.len())),
                    Tab::Sonic => Action::OpenLevel(i - EXTRA - acts::ALL.len()),
                });
                self.fader.open = false;
            } else if !p.contains(input.mouse) {
                self.fader.open = false;
            }
            if self.tab != before {
                self.scroll = 0;
            }
        }
        // Modal: swallow all pointer input.
        input.over_ui = true;
        input.consumed |= input.left_pressed || input.right_pressed;
        input.wheel = 0.0;
    }

    pub fn draw(&self, data: &LibraryData, mouse: Vec2) {
        let done = data.done;
        if !self.fader.visible() {
            return;
        }
        let k = Self::scale();
        let _page = scale::Page::at(k);
        let mouse = mouse / k;
        let f = self.fader.value();
        draw_rectangle(0.0, 0.0, scale::width(), scale::height(), Color::new(0.0, 0.0, 0.02, 0.5 * f));
        let lift = (1.0 - f) * 16.0;
        let base = self.panel();
        let p = Rect::new(base.x, base.y + lift, base.w, base.h);
        panel(p, f);
        text_bold("Library", p.x + PAD, p.y + PAD + 12.0, 17.0, fade(TEXT, f));
        let solved = challenges::ALL.iter().filter(|c| done.iter().any(|d| d == c.id)).count();
        let stars: u32 = challenges::ALL.iter().map(|c| *data.stars.get(c.id).unwrap_or(&0) as u32).sum();
        let n = challenges::ALL.len();
        if self.tab == Tab::Sonic {
            // The emeralds found in special stages (50 rings at a goal).
            let row = vec2(p.x + p.w - PAD - 120.0, p.y + PAD + 6.0);
            let label = "Chaos emeralds";
            text(label, row.x - 74.0 - measure(label, 12.0), p.y + PAD + 12.0, 12.0, fade(TEXT_MUTED, f));
            if f > 0.5 {
                crate::special::art::emerald_row(row, 8.0, data.emeralds);
            }
        } else {
            let hint = format!("{solved} / {n} solved  ·  {stars} / {} stars  ·  E or Esc to close", n * 3);
            text(&hint, p.x + p.w - PAD - measure(&hint, 12.0), p.y + PAD + 12.0, 12.0, fade(TEXT_MUTED, f));
        }

        let tabs = Self::tabs(p);
        let tab_list = [
            ("Examples", Tab::Examples),
            ("Challenges", Tab::Challenges),
            ("My challenges", Tab::Mine),
            ("3D", Tab::Three),
            ("Sonic", Tab::Sonic),
        ];
        for (i, (label, tab)) in tab_list.into_iter().enumerate() {
            draw_button(tabs[i], label, tabs[i].contains(mouse), self.tab == tab, f);
        }
        if self.tab == Tab::Sonic {
            let r = Self::characters(p);
            let label = "Play as";
            text(label, r[0].x - 8.0 - measure(label, 12.0), r[0].y + 17.0, 12.0, fade(TEXT_MUTED, f));
            for (k, c) in Character::ALL.into_iter().enumerate() {
                draw_button(r[k], c.short(), r[k].contains(mouse), data.character == c, f);
            }
            let own = r[Character::ALL.len()];
            draw_button(own, "Yours", own.contains(mouse), data.character.is_custom(), f);
        }

        let t = get_time() as f32;
        let mine = (data.mine.len(), data.levels.len());
        let more = self.max_scroll(mine);
        if more > 0 {
            let above = if self.scroll > 0 { "↑ " } else { "" };
            let below = if self.scroll < more { " ↓" } else { "" };
            let label = format!("{above}Scroll for more{below}");
            text_centered(&label, p.x + p.w / 2.0, p.y + p.h - 8.0, 11.0, fade(TEXT_MUTED, f));
        }
        for slot in 0..self.count(mine) {
            let i = self.scroll * COLS + slot;
            let r = Self::cell(p, slot);
            let hov = r.contains(mouse);
            rrect(r, 10.0, fade(if hov { SURFACE_HI } else { SURFACE_2 }, f));
            rrect_lines(r, 10.0, 1.0, fade(if hov { BORDER_HI } else { BORDER }, f));
            match self.tab {
                Tab::Examples => {
                    let e = &examples::ALL[i];
                    text_bold(e.name, r.x + 12.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    for (k, line) in wrap(e.about, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    text("Open", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Challenges => {
                    let c = &challenges::ALL[i];
                    let solved = done.iter().any(|d| d == c.id);
                    keycap(r.x + 12.0, r.y + 21.0, &(i + 1).to_string(), 10.0, f);
                    text_bold(&fit(c.name, r.w - 36.0 - 58.0, 14.0), r.x + 36.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    for (k, line) in wrap(c.goal, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    let stars = data.stars.get(c.id).copied().unwrap_or(u8::from(solved));
                    draw_stars(r, stars, f);
                    let (label, col) = if solved { ("Solved", SUCCESS) } else { ("Play", TEXT_DIM) };
                    text(label, r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { col }, f));
                }
                Tab::Mine if i == 0 => {
                    icons::zone_kind(ZoneKind::Goal, vec2(r.x + 22.0, r.y + 22.0), 18.0, fade(ACCENT_HI, f), t);
                    text_bold("New challenge", r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    let about = "Turn the current scene into a level: ball, goal, ink, test, save";
                    for (k, line) in wrap(about, r.w - 24.0, 11.0).iter().take(3).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                }
                Tab::Three => {
                    let place = three_place(i);
                    let (title, about) = match place {
                        Place::Sandbox(scene) => (scene.name(), scene.about().to_string()),
                        Place::Zone => ("3D zone", "Hills to roam as a character, or to fly over".to_string()),
                        Place::Run => ("3D run", run_about(data.best_3d)),
                    };
                    let c = if matches!(place, Place::Sandbox(_)) { ACCENT_HI } else { SUCCESS };
                    cube(vec2(r.x + 22.0, r.y + 22.0), 9.0, fade(c, f));
                    text_bold(title, r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    for (k, line) in wrap(&about, r.w - 24.0, 11.0).iter().take(3).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    let label = if matches!(place, Place::Sandbox(_)) { "Open" } else { "Play" };
                    text(label, r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Sonic if i == 0 => {
                    icons::zone_kind(ZoneKind::Goal, vec2(r.x + 22.0, r.y + 22.0), 18.0, fade(ACCENT_HI, f), t);
                    text_bold("New level", r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    let about = "Build a Sonic level: ground, loops, badniks, monitors, a goal or a boss";
                    for (k, line) in wrap(about, r.w - 24.0, 11.0).iter().take(3).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                }
                Tab::Sonic if i == 1 => {
                    icons::zone_kind(ZoneKind::Goal, vec2(r.x + 22.0, r.y + 22.0), 18.0, fade(ACCENT_HI, f), t);
                    text_bold("Random act", r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    let about = match data.random {
                        Some(seed) => format!("A new one each time · Edit keeps #{} in My levels", seed % 100_000),
                        None => "A new act each time: hills, pits, two paths, zone gimmicks".to_string(),
                    };
                    for (k, line) in wrap(&about, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    let e = Self::edit_button(r);
                    draw_button(e, "Edit", e.contains(mouse), false, f);
                    text("Play", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Sonic if i == 2 || i == 3 => {
                    icons::zone_kind(ZoneKind::Goal, vec2(r.x + 22.0, r.y + 22.0), 18.0, fade(ACCENT_HI, f), t);
                    let (title, about) = if i == 2 {
                        ("3D run", run_about(data.best_3d))
                    } else {
                        ("3D zone", "Hills to roam freely · N drops things, B blows them up · O: fly".to_string())
                    };
                    text_bold(title, r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    for (k, line) in wrap(&about, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    text("Play", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Sonic if i == 4 => {
                    icons::zone_kind(ZoneKind::Goal, vec2(r.x + 22.0, r.y + 22.0), 18.0, fade(ACCENT_HI, f), t);
                    text_bold("Characters", r.x + 38.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    let n = crate::sonic::custom::count();
                    let about = match (n, data.character.is_custom()) {
                        (0, _) => "Make your own: looks, physics, moves to mix (homing, throw…)".to_string(),
                        (n, true) => format!("{n} of yours · playing as {}", data.character.label()),
                        (n, false) => format!("{n} of yours · \"Yours\" in Play as picks one"),
                    };
                    for (k, line) in wrap(&about, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    text("Edit", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Sonic if i >= acts::ALL.len() + EXTRA => {
                    let name = &data.levels[i - EXTRA - acts::ALL.len()];
                    text_bold(&fit(name, r.w - 24.0 - 58.0, 14.0), r.x + 12.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    text("My level", r.x + 12.0, r.y + 46.0, 11.0, fade(TEXT_MUTED, f));
                    if let Some(score) = data.act_scores.get(name) {
                        let label = format!("Best {score}");
                        text(&label, r.x + 12.0, r.y + 62.0, 11.0, fade(SUCCESS, f));
                    }
                    let e = Self::edit_button(r);
                    draw_button(e, "Edit", e.contains(mouse), false, f);
                    text("Play", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
                Tab::Sonic => {
                    let i = i - EXTRA;
                    let a = &acts::ALL[i];
                    keycap(r.x + 12.0, r.y + 21.0, &(i + 1).to_string(), 10.0, f);
                    text_bold(&fit(a.name, r.w - 36.0 - 58.0, 14.0), r.x + 36.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    for (k, line) in wrap(a.about, r.w - 24.0, 11.0).iter().take(2).enumerate() {
                        text(line, r.x + 12.0, r.y + 46.0 + k as f32 * 14.0, 11.0, fade(TEXT_MUTED, f));
                    }
                    let (label, col) = match data.act_scores.get(a.name) {
                        Some(score) => (format!("Best {score}"), SUCCESS),
                        None => ("Play".to_string(), TEXT_DIM),
                    };
                    let w = measure(&label, 11.0);
                    text(&label, r.x + r.w - 12.0 - w, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { col }, f));
                }
                Tab::Mine => {
                    let (name, id, ink) = &data.mine[i - 1];
                    let title = fit(name, r.w - 12.0 - 58.0, 14.0);
                    text_bold(&title, r.x + 12.0, r.y + 26.0, 14.0, fade(TEXT, f));
                    text(&format!("{ink:.0} px of ink"), r.x + 12.0, r.y + 46.0, 11.0, fade(TEXT_MUTED, f));
                    draw_stars(r, data.stars.get(id).copied().unwrap_or(0), f);
                    let e = Self::edit_button(r);
                    draw_button(e, "Edit", e.contains(mouse), false, f);
                    text("Play", r.x + r.w - 44.0, r.y + 26.0, 11.0, fade(if hov { ACCENT_HI } else { TEXT_DIM }, f));
                }
            }
        }
    }
}

/// What the 3D tab's cards open, in order.
fn three_place(i: usize) -> Place {
    match Scene::ALL.get(i) {
        Some(&scene) => Place::Sandbox(scene),
        None if i == Scene::ALL.len() => Place::Zone,
        None => Place::Run,
    }
}

fn run_about(best: f32) -> String {
    if best >= 20.0 {
        format!("Endless, a new road every run · record {} m", best as u32)
    } else {
        "Endless, a new road every run: loops, ramps, springs, badniks".to_string()
    }
}

/// A small cube seen from a corner.
fn cube(c: Vec2, r: f32, k: Color) {
    let p = |a: f32| c + vec2(a.to_radians().cos(), a.to_radians().sin()) * r;
    for (a, shade) in [(-90.0f32, 1.0f32), (30.0, 0.55), (150.0, 0.75)] {
        let c4 = Color::new(k.r * shade, k.g * shade, k.b * shade, k.a);
        draw_triangle(c, p(a - 60.0), p(a), c4);
        draw_triangle(c, p(a), p(a + 60.0), c4);
    }
}

/// Up to three stars in the bottom-left corner of a cell (none: unsolved).
fn draw_stars(cell: Rect, stars: u8, f: f32) {
    if stars == 0 || f < 0.5 {
        return;
    }
    for k in 0..3 {
        icons::star(vec2(cell.x + 20.0 + k as f32 * 18.0, cell.y + cell.h - 16.0), 15.0, k < stars as usize);
    }
}

/// `s` shortened with an ellipsis to fit `width` px in bold.
pub fn fit(s: &str, width: f32, size: f32) -> String {
    if measure_bold(s, size) <= width {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while !out.is_empty() && measure_bold(&format!("{out}…"), size) > width {
        out.pop();
    }
    format!("{}…", out.trim_end())
}

/// Greedy word wrap to `width` px.
pub fn wrap(s: &str, width: f32, size: f32) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if measure(&candidate, size) > width && !cur.is_empty() {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

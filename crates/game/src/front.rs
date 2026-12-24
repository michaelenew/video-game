//! **The front door** (`docs/world/front-door/README.md`): the landing
//! screen, the few screens under it, and the menu Escape brings up in a game.
//!
//! The owner, 2026-12-23: "an actual landing screen, a menu where you can go
//! back, and the ability to easily enter whichever hunt you want (no more h
//! key or the other things), easily enter the vs screens if desired, an
//! option to enter 'dev mode' on demand ... the underfall to be the default
//! load-in."
//!
//! Three rules:
//!
//! 1. **One screen, one question**, and Escape or *Back* goes up one
//!    ([`Front::back`]). A stack, and nothing else remembers where you were.
//! 2. **Nothing here builds a world.** A choice is written as the settings a
//!    link is made of ([`settings_for`]) and opened by `crate::open`, so what
//!    a menu starts can also be typed, sent and tested.
//! 3. **Alone, a game stops while a screen is up**; with other people it
//!    cannot, and the screen says so.
//!
//! It is drawn with egui, as the Esc window always was -- the mouse, text
//! boxes and scrolling already work there, on the page too -- in the face
//! that spoken lines are in.
//!
//! **A run that says what it wants goes straight to it.** The landing screen
//! is what a run with no settings at all opens on ([`lands`]); every flag,
//! link and capture hook works as it did.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use sim::Class;
use sim::species::SpeciesId;
use sim::versus::Kind;

use crate::platform::{self, Options};

/// What the landing calls the game. A working title: the owner's to name.
const TITLE: &str = "Arena";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Landing,
    Hunts,
    Versus,
    More,
    Settings,
    /// The old Esc window: rooms, replays, halls, stages, the dummy.
    Everything,
    /// In a game: Escape.
    Paused,
    /// "This ends the game you are in."
    Sure(Ends),
}

/// What is about to end the game in hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ends {
    Again,
    Leave,
}

/// Something to open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pick {
    /// The recruit, in the Underfall.
    Play,
    Hunt(SpeciesId, u8, Class),
    Stage(sim::arena::ArenaId, Class, hunt::Level),
    Valley,
    Hall(Class),
}

/// **A choice, as the settings a link is made of.**
pub fn settings_for(pick: Pick) -> Options {
    let class = |c: Class| c.name().to_lowercase().replace(' ', "");
    let mut o = Options::default();
    match pick {
        Pick::Play => o.set("novice", "1"),
        Pick::Hunt(species, temper, c) => {
            o.set("hunt", &species.get().slug());
            o.set("p1", &class(c));
            if temper > 0 {
                o.set("temper", &temper.to_string());
            }
        }
        Pick::Stage(arena, c, level) => {
            o.set("arena", &arena.get().slug());
            o.set("p1", &class(c));
            o.set("bot", level.name());
            // Chosen here: the match does not open by asking again.
            o.set("picked", "1");
        }
        // Nothing said is the valley's town, as it always was.
        Pick::Valley => {}
        Pick::Hall(c) => o.set("tutorial", &class(c)),
    }
    o
}

/// Does a run with these settings open on the landing screen? Only one that
/// says nothing, and only for a person: a capture hook in the environment is
/// a script's.
pub fn lands(opts: &Options) -> bool {
    if opts.flag("--front") {
        return true;
    }
    opts.is_empty()
        && ["DEMO", "SHOT_FRAME", "SHOT_AT", "SHOT_BARE"]
            .iter()
            .all(|k| platform::env(k).is_none())
}

/// What stands behind the landing screen: the first place PLAY goes to.
pub fn behind() -> Options {
    settings_for(Pick::Play)
}

#[derive(Resource)]
pub struct Front {
    /// The screens up, the one shown last. Empty: the game.
    stack: Vec<Screen>,
    /// A game was opened, and can be gone back to.
    playing: bool,
    /// What the game in hand was opened with, for *Start again*. `None` once
    /// it has gone somewhere of its own accord (a trip from the old window):
    /// then again is the world's own restart.
    opened: Option<Options>,
    /// The class hunts and versus are opened as.
    class: Class,
    creature: SpeciesId,
    temper: u8,
    kind: Kind,
    stage: sim::arena::ArenaId,
    level: hunt::Level,
    /// Take the mouse this frame: a game was just opened, or gone back to.
    take_mouse: bool,
    dressed: bool,
    /// The turn of the look behind the landing, in seconds.
    drift: f32,
}

impl Default for Front {
    fn default() -> Front {
        let opts = platform::options();
        let stage = sim::versus::STAGES[0];
        Front {
            stack: if lands(opts) {
                match opts.value("--front") {
                    Some("hunts") => vec![Screen::Landing, Screen::Hunts],
                    Some("versus") => vec![Screen::Landing, Screen::Versus],
                    Some("more") => vec![Screen::Landing, Screen::More],
                    Some("settings") => vec![Screen::Landing, Screen::Settings],
                    Some("paused") => vec![Screen::Paused],
                    _ => vec![Screen::Landing],
                }
            } else {
                Vec::new()
            },
            playing: !lands(opts) || opts.value("--front") == Some("paused"),
            opened: Some(if lands(opts) { behind() } else { opts.clone() }),
            class: sim::class::ROTATION[0],
            creature: SpeciesId::RIDGEBACK,
            temper: 0,
            kind: stage.kind,
            stage: stage.arena,
            level: hunt::Level::Easy,
            take_mouse: false,
            dressed: false,
            drift: 0.0,
        }
    }
}

impl Front {
    pub fn screen(&self) -> Option<Screen> {
        self.stack.last().copied()
    }

    /// Is any screen up?
    pub fn up(&self) -> bool {
        !self.stack.is_empty()
    }

    /// No game to see behind it: the HUD and the bars are put away.
    pub fn bare(&self) -> bool {
        self.up() && !self.playing
    }

    /// The game in hand stands still. **Not behind the landing**: the place
    /// is alive there, with nobody's hands on the recruit.
    pub fn stops(&self) -> bool {
        self.up() && self.playing
    }

    pub fn go(&mut self, to: Screen) {
        self.stack.push(to);
    }

    /// **Up one.** From the first screen of a game, into the game; the
    /// landing has nowhere further to go.
    pub fn back(&mut self) {
        match self.stack.as_slice() {
            [] | [Screen::Landing] => {}
            [_] => {
                self.stack.clear();
                self.take_mouse = self.playing;
            }
            _ => {
                self.stack.pop();
            }
        }
    }

    /// Escape, or the page letting go of the mouse.
    pub fn escape(&mut self) {
        if self.up() {
            self.back();
        } else {
            self.stack.push(Screen::Paused);
        }
    }

    /// The mouse is wanted back in the game, once.
    pub fn takes_mouse(&mut self) -> bool {
        std::mem::take(&mut self.take_mouse)
    }

    /// Out of the game, to the landing screen.
    fn leave(&mut self) {
        self.playing = false;
        self.stack = vec![Screen::Landing];
    }

    /// Into the game just opened.
    fn enter(&mut self, opened: Options) {
        self.opened = Some(opened);
        self.playing = true;
        self.stack.clear();
        self.take_mouse = true;
    }

    /// The old window sent the game somewhere, or a match began: the screens
    /// come down and it is played.
    fn carried_off(&mut self) {
        self.opened = None;
        self.playing = true;
        self.stack.clear();
    }
}

// --- How it looks ----------------------------------------------------------

/// How far in from a choice's left edge its words begin: room for its mark.
const INSET: f32 = 16.0;
const CREAM: egui::Color32 = egui::Color32::from_rgb(243, 234, 216);
const DIM: egui::Color32 = egui::Color32::from_rgb(168, 160, 146);
const GOLD: egui::Color32 = egui::Color32::from_rgb(222, 184, 116);

fn words(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("words".into()))
}

fn caps(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("caps".into()))
}

/// **A press is a click however slow the pictures come.** egui takes a button
/// held longer than 0.8 s for the start of a drag, and it tells the time by
/// frames: a page under about one frame a second, as one is while its graphics
/// are being prepared, has every quick press end a whole frame later, and no
/// button on it could be pressed (2026-12-24). Nothing here is done by holding
/// a press still, so there is nothing to tell it from; a slider is dragged by
/// moving.
fn clicks_at_any_pace(ctx: &egui::Context) {
    ctx.options_mut(|o| o.input_options.max_click_duration = f64::INFINITY);
}

/// The two faces, given to egui once.
fn dress(ctx: &egui::Context) {
    clicks_at_any_pace(ctx);
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        ("words", crate::typeface::WORDS_TTF),
        ("caps", crate::typeface::NAMES_TTF),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        // What the face lacks falls back to egui's own.
        let mut family = vec![name.to_string()];
        family.extend(fonts.families[&egui::FontFamily::Proportional].clone());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    ctx.set_fonts(fonts);
}

/// A dark ground from the left edge, clear by `to`: the words stand on it
/// and the place shows past it.
fn shade(painter: &egui::Painter, all: egui::Rect, to: f32, whole: u8) {
    painter.rect_filled(all, 0.0, egui::Color32::from_black_alpha(whole));
    let mut mesh = egui::Mesh::default();
    const STEPS: usize = 24;
    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let k = 1.0 - t * t * (3.0 - 2.0 * t);
        let c = egui::Color32::from_rgba_unmultiplied(5, 7, 11, (225.0 * k) as u8);
        let x = all.left() + to * t;
        mesh.colored_vertex(egui::pos2(x, all.top()), c);
        mesh.colored_vertex(egui::pos2(x, all.bottom()), c);
        if i > 0 {
            let n = (i * 2) as u32;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n + 1, n);
        }
    }
    painter.add(mesh);
}

/// A choice in words: gold under the pointer or while it is the one chosen.
fn choice(ui: &mut egui::Ui, text: &str, size: f32, chosen: bool) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.into(), words(size), CREAM);
    let pad = egui::vec2(INSET, size * 0.16);
    let (rect, r) = ui.allocate_exact_size(galley.size() + pad * 2.0, egui::Sense::click());
    let lit = r.hovered() || r.has_focus() || chosen;
    if lit {
        let x = rect.left() + 4.0;
        ui.painter().line_segment(
            [
                egui::pos2(x, rect.top() + pad.y * 1.5),
                egui::pos2(x, rect.bottom() - pad.y * 1.5),
            ],
            egui::Stroke::new(2.0_f32, GOLD),
        );
    }
    ui.painter().galley_with_override_text_color(
        rect.min + pad,
        galley,
        if lit { GOLD } else { CREAM },
    );
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}

/// Words that are not a choice begin where a choice's words do.
fn plain(ui: &mut egui::Ui, text: egui::RichText) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(INSET);
        ui.label(text);
    });
}

fn heading(ui: &mut egui::Ui, text: &str, size: f32) {
    plain(ui, egui::RichText::new(text).font(caps(size)).color(GOLD));
}

fn note(ui: &mut egui::Ui, text: &str, size: f32) {
    plain(ui, egui::RichText::new(text).font(words(size)).color(DIM));
}

fn classes(ui: &mut egui::Ui, class: &mut Class, k: f32) {
    note(ui, "As", 17.0 * k);
    ui.horizontal_wrapped(|ui| {
        for c in sim::class::ROTATION {
            if choice(ui, c.name(), 20.0 * k, *class == c).clicked() {
                *class = c;
            }
        }
    });
}

/// What a screen asked for.
#[derive(Default)]
struct Asked {
    open: Option<Pick>,
    go: Option<Screen>,
    back: bool,
    again: bool,
    leave: bool,
    quit: bool,
    dev: bool,
}

#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are its resources
pub fn draw(
    mut contexts: EguiContexts,
    mut front: ResMut<Front>,
    mut menu: ResMut<crate::menu::Menu>,
    mut sim: ResMut<crate::Sim>,
    mut look: ResMut<crate::Look>,
    mut settings: ResMut<crate::settings::Settings>,
    trophies: Res<crate::trophies::Trophies>,
    mut show: ResMut<crate::debug::ShowDebug>,
    time: Res<Time<Real>>,
    opening: Res<crate::opening::Hold>,
    mut quit: EventWriter<AppExit>,
) {
    let online = sim.driver.online();
    if front.up() && (online && !front.playing || !online && sim.travel != sim::input::Travel::NONE)
    {
        front.carried_off();
    }
    sim.held = front.stops() && !company(&sim);
    menu.open = front.screen() == Some(Screen::Everything);
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    if !front.dressed {
        // Seen from the next frame: egui takes new fonts as a frame begins.
        dress(ctx);
        front.dressed = true;
        return;
    }
    let Some(screen) = front.screen() else {
        return;
    };
    if opening.held() {
        return;
    }
    // Behind the landing the look goes slowly from side to side.
    if front.bare() {
        front.drift += time.delta_secs().min(0.1);
        let base = crate::Look::opening(&behind());
        look.yaw = base.yaw + (front.drift * 0.09).sin() * 0.10;
        look.pitch = base.pitch;
    }
    let all = ctx.screen_rect();
    // One layout for a desk and for a small canvas: everything by the height.
    let k = (all.height() / 760.0).clamp(0.45, 1.8);
    let mut asked = Asked::default();
    let narrow = all.width() < 700.0 * k;
    let column = if narrow {
        all.width()
    } else {
        (all.width() * 0.62).max(560.0 * k).min(all.width())
    };
    // The old window is egui's own, over this: only a way back beside it.
    if screen == Screen::Everything {
        egui::Area::new(egui::Id::new("front back"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(18.0, 108.0))
            .show(ctx, |ui| {
                asked.back = choice(ui, "Back", 24.0, false).clicked();
            });
        if asked.back {
            front.back();
        }
        sim.held = front.stops() && !company(&sim);
        menu.open = front.screen() == Some(Screen::Everything);
        return;
    }
    egui::Area::new(egui::Id::new("front"))
        .order(egui::Order::Background)
        .fixed_pos(all.min)
        .show(ctx, |ui| {
            // The whole window is the menu's: a click past the words is not
            // a blow in the game behind.
            ui.allocate_rect(all, egui::Sense::click());
            shade(
                ui.painter(),
                all,
                column * 1.15,
                if screen == Screen::Landing { 40 } else { 130 },
            );
            let inner = egui::Rect::from_min_max(
                all.min + egui::vec2(34.0 * k, 40.0 * k),
                egui::pos2(all.left() + column, all.bottom() - 20.0 * k),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0 * k, 4.0 * k);
                screen_of(
                    ui,
                    screen,
                    k,
                    &mut front,
                    &mut settings,
                    &trophies,
                    online,
                    &mut asked,
                );
            });
        });

    if asked.dev {
        crate::toggle_dev_mode(&mut show);
    }
    if asked.back {
        front.back();
    }
    if let Some(to) = asked.go {
        front.go(to);
    }
    if asked.quit {
        quit.write(AppExit::Success);
    }
    if asked.again && front.opened.is_none() {
        sim.travel = sim::input::Travel::RESTART;
        front.stack.clear();
        front.take_mouse = true;
    }
    let opened = if asked.again {
        front.opened.clone()
    } else {
        asked.open.map(settings_for)
    };
    if let Some(opts) = opened {
        crate::open(&mut sim, &mut look, &opts);
        front.enter(opts);
    }
    if asked.leave {
        let opts = behind();
        crate::open(&mut sim, &mut look, &opts);
        front.opened = Some(opts);
        front.leave();
    }
    sim.held = front.stops() && !company(&sim);
    menu.open = front.screen() == Some(Screen::Everything);
}

#[allow(clippy::too_many_arguments)]
fn screen_of(
    ui: &mut egui::Ui,
    screen: Screen,
    k: f32,
    front: &mut Front,
    settings: &mut crate::settings::Settings,
    trophies: &crate::trophies::Trophies,
    online: bool,
    asked: &mut Asked,
) {
    let big = 32.0 * k;
    let small = 17.0 * k;
    match screen {
        Screen::Landing => {
            ui.add_space(70.0 * k);
            plain(
                ui,
                egui::RichText::new(TITLE).font(caps(92.0 * k)).color(CREAM),
            );
            ui.add_space(26.0 * k);
            if choice(ui, "Play", 44.0 * k, false).clicked() {
                asked.open = Some(Pick::Play);
            }
            ui.add_space(6.0 * k);
            for (name, to) in [
                ("Hunts", Screen::Hunts),
                ("Versus", Screen::Versus),
                ("With a friend", Screen::Everything),
                ("More", Screen::More),
                ("Settings", Screen::Settings),
            ] {
                if choice(ui, name, big, false).clicked() {
                    asked.go = Some(to);
                }
            }
            if platform::QUITS && choice(ui, "Quit", big, false).clicked() {
                asked.quit = true;
            }
            return;
        }
        Screen::Hunts => {
            heading(ui, "Hunts", 46.0 * k);
            let room = (ui.available_height() - 215.0 * k).max(80.0);
            egui::ScrollArea::vertical()
                .max_height(room)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for s in sim::species::shown() {
                            if choice(ui, s.name, 24.0 * k, front.creature == s.id).clicked() {
                                front.creature = s.id;
                                front.temper = 0;
                            }
                        }
                    });
                });
            let id = front.creature;
            let beaten = (0..sim::temper::TEMPERS)
                .filter(|&t| trophies.beaten(id, t))
                .count();
            note(
                ui,
                &match beaten {
                    0 => "You have not beaten it.".to_string(),
                    1 => "Beaten once. It can be fought angrier.".to_string(),
                    n => format!("Beaten at {n} tempers."),
                },
                small,
            );
            let offered: Vec<u8> = (0..sim::temper::TEMPERS)
                .filter(|&t| trophies.offered(id, t))
                .collect();
            if offered.len() > 1 {
                ui.horizontal(|ui| {
                    note(ui, "Temper", small);
                    for t in offered {
                        if choice(ui, &t.to_string(), 20.0 * k, front.temper == t).clicked() {
                            front.temper = t;
                        }
                    }
                });
            }
            classes(ui, &mut front.class, k);
            if choice(ui, &format!("Hunt the {}", id.get().name), big, false).clicked() {
                asked.open = Some(Pick::Hunt(id, front.temper, front.class));
            }
        }
        Screen::Versus => {
            heading(ui, "Versus", 46.0 * k);
            ui.horizontal_wrapped(|ui| {
                for (kind, name) in [
                    (Kind::Duel, "Duel"),
                    (Kind::Hill, "King of the hill"),
                    (Kind::Front, "Five points"),
                ] {
                    if choice(ui, name, 26.0 * k, front.kind == kind).clicked()
                        && front.kind != kind
                    {
                        front.kind = kind;
                        if let Some(s) = sim::versus::STAGES.iter().find(|s| s.kind == kind) {
                            front.stage = s.arena;
                        }
                    }
                }
            });
            note(
                ui,
                match front.kind {
                    Kind::Duel => "Knock them out, or off the edge. Best of the rounds.",
                    Kind::Hill => "Stand on the point until your clock runs out.",
                    Kind::Front => "Take the points in order. All five wins.",
                },
                small,
            );
            let looks = sim::arena::hills::sizes::looks_like;
            ui.horizontal_wrapped(|ui| {
                for s in sim::versus::STAGES.iter().filter(|s| {
                    s.kind == front.kind && (s.kind != Kind::Hill || looks(s.arena) == s.arena)
                }) {
                    let name = s.arena.get().name;
                    if choice(ui, name, 22.0 * k, front.stage == s.arena).clicked() {
                        front.stage = s.arena;
                    }
                }
            });
            if let Some(s) = sim::versus::of(front.stage) {
                note(ui, s.theme, small);
            }
            ui.horizontal_wrapped(|ui| {
                note(ui, "Against a bot:", small);
                for l in hunt::Level::ALL {
                    if choice(ui, l.name(), 20.0 * k, front.level == l).clicked() {
                        front.level = l;
                    }
                }
            });
            classes(ui, &mut front.class, k);
            if choice(ui, "Fight", big, false).clicked() {
                asked.open = Some(Pick::Stage(front.stage, front.class, front.level));
            }
        }
        Screen::More => {
            heading(ui, "More", 46.0 * k);
            if choice(ui, "The valley", big, false).clicked() {
                asked.open = Some(Pick::Valley);
            }
            note(ui, "The town, the roads and the creatures' ranges.", small);
            ui.add_space(10.0 * k);
            heading(ui, "Learn a class", 28.0 * k);
            ui.horizontal_wrapped(|ui| {
                for c in sim::class::ROTATION {
                    if choice(ui, c.name(), 24.0 * k, false).clicked() {
                        asked.open = Some(Pick::Hall(c));
                    }
                }
            });
            ui.add_space(10.0 * k);
            if choice(ui, "Everything else", big, false).clicked() {
                asked.go = Some(Screen::Everything);
            }
            note(
                ui,
                "Rooms, replays, the dummy, every stage and size.",
                small,
            );
        }
        Screen::Settings => {
            heading(ui, "Settings", 46.0 * k);
            sliders(ui, settings, k);
            ui.add_space(12.0 * k);
            let on = crate::dev_mode();
            let name = if on { "Dev mode: on" } else { "Dev mode: off" };
            if choice(ui, name, 26.0 * k, on).clicked() {
                asked.dev = true;
            }
            note(
                ui,
                "Hit boxes, frame counts, and the letter keys that jump between places. F7 is the tuning panel.",
                small,
            );
        }
        Screen::Everything => return,
        Screen::Paused => {
            ui.add_space(70.0 * k);
            heading(
                ui,
                if online {
                    "The game goes on"
                } else {
                    "Stopped"
                },
                46.0 * k,
            );
            if online {
                note(ui, "You are not alone: nobody can stop it.", small);
            }
            ui.add_space(8.0 * k);
            if choice(ui, "Back to the game", 36.0 * k, false).clicked() {
                asked.back = true;
            }
            if !online && choice(ui, "Start again", big, false).clicked() {
                asked.go = Some(Screen::Sure(Ends::Again));
            }
            for (name, to) in [
                ("Settings", Screen::Settings),
                ("Everything else", Screen::Everything),
            ] {
                if choice(ui, name, big, false).clicked() {
                    asked.go = Some(to);
                }
            }
            if choice(ui, "Leave", big, false).clicked() {
                asked.go = Some(Screen::Sure(Ends::Leave));
            }
            return;
        }
        Screen::Sure(ends) => {
            ui.add_space(70.0 * k);
            let (title, yes) = match ends {
                Ends::Again => ("Start again?", "Yes, from the beginning"),
                Ends::Leave => ("Leave this game?", "Yes, leave"),
            };
            heading(ui, title, 46.0 * k);
            note(
                ui,
                "This game ends. The creatures you have beaten stay on your list.",
                20.0 * k,
            );
            ui.add_space(8.0 * k);
            if choice(ui, yes, big, false).clicked() {
                match ends {
                    Ends::Again => asked.again = true,
                    Ends::Leave => asked.leave = true,
                }
            }
        }
    }
    ui.add_space(10.0 * k);
    if choice(ui, "Back", 24.0 * k, false).clicked() {
        asked.back = true;
    }
}

fn sliders(ui: &mut egui::Ui, settings: &mut crate::settings::Settings, k: f32) {
    use crate::settings::{MAX_FOV, MAX_SENSITIVITY, MIN_FOV, MIN_SENSITIVITY};
    let was = settings.clone();
    ui.spacing_mut().slider_width = 260.0 * k;
    let mut row = |name: &str, slider: egui::Slider| {
        ui.horizontal(|ui| {
            // In line with the words above and below it.
            ui.add_space(INSET);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(190.0 * k, 30.0 * k), egui::Sense::hover());
            ui.painter().text(
                rect.left_center(),
                egui::Align2::LEFT_CENTER,
                name,
                words(22.0 * k),
                CREAM,
            );
            ui.add(slider);
        });
    };
    row(
        "Mouse speed",
        egui::Slider::new(&mut settings.sensitivity, MIN_SENSITIVITY..=MAX_SENSITIVITY)
            .logarithmic(true)
            .max_decimals(2),
    );
    row(
        "Field of view",
        egui::Slider::new(&mut settings.fov, MIN_FOV..=MAX_FOV)
            .step_by(1.0)
            .suffix("\u{b0}"),
    );
    row(
        "Sound",
        egui::Slider::new(&mut settings.volume, 0.0..=1.0)
            .step_by(0.1)
            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
    );
    if *settings != was {
        settings.save();
    }
}

/// **Somebody is in the game, or on the way to it.** A room waiting for its
/// friends meets them by the world's own frames, so a world stood still
/// behind the menu the room was made in would never meet anybody.
fn company(sim: &crate::Sim) -> bool {
    sim.driver.online() || sim.driver.room().is_some()
}

/// **No HUD behind the landing**: every root of the interface is put away
/// while there is no game to read it for, or the one there is stands still
/// behind a screen whose words it would run into, and put back as it was.
#[allow(clippy::type_complexity)] // a Bevy query
pub fn hide_hud(
    front: Res<Front>,
    sim: Res<crate::Sim>,
    mut hidden: Local<Vec<(Entity, Display)>>,
    mut roots: Query<(Entity, &mut Node), (Without<ChildOf>, Without<crate::opening::Cover>)>,
) {
    if front.bare() || sim.held {
        for (e, mut node) in roots.iter_mut() {
            if node.display != Display::None {
                hidden.push((e, node.display));
                node.display = Display::None;
            }
        }
    } else if !hidden.is_empty() {
        for (e, was) in hidden.drain(..) {
            if let Ok((_, mut node)) = roots.get_mut(e) {
                node.display = was;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(stack: &[Screen], playing: bool) -> Front {
        Front {
            stack: stack.to_vec(),
            playing,
            ..Front::default()
        }
    }

    /// A choice pressed and let go two seconds later is chosen: a picture on
    /// a slow machine can take longer than egui lets a click last.
    #[test]
    fn a_slow_press_is_a_click() {
        let ctx = egui::Context::default();
        dress(&ctx);
        let press = |pressed| egui::Event::PointerButton {
            pos: egui::pos2(30.0, 20.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let mut chosen = Vec::new();
        for (time, events) in [
            (0.0, vec![egui::Event::PointerMoved(egui::pos2(30.0, 20.0))]),
            (2.0, vec![]),
            (4.0, vec![press(true)]),
            (6.0, vec![press(false)]),
            (8.0, vec![]),
        ] {
            let input = egui::RawInput {
                time: Some(time),
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 500.0),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::Area::new(egui::Id::new("t"))
                    .fixed_pos(egui::Pos2::ZERO)
                    .show(ctx, |ui| {
                        chosen.push(choice(ui, "Everything else", 24.0, false).clicked());
                    });
            });
        }
        assert_eq!(chosen.iter().filter(|c| **c).count(), 1, "{chosen:?}");
    }

    /// Back is always up one, and the landing is the top.
    #[test]
    fn back_goes_up_one_and_stops_at_the_landing() {
        let mut f = front(&[Screen::Landing], false);
        f.go(Screen::More);
        f.go(Screen::Everything);
        for want in [Screen::More, Screen::Landing, Screen::Landing] {
            f.escape();
            assert_eq!(f.screen(), Some(want));
        }
        assert!(f.bare(), "no game behind the landing");
    }

    /// Escape in a game stops it; Escape again goes back and takes the mouse,
    /// once.
    #[test]
    fn escape_stops_a_game_and_goes_back_to_it() {
        let mut f = front(&[], true);
        f.escape();
        assert_eq!(f.screen(), Some(Screen::Paused));
        assert!(!f.bare(), "the game is still there to see");
        f.go(Screen::Sure(Ends::Leave));
        f.escape();
        assert_eq!(f.screen(), Some(Screen::Paused), "asked, and not left");
        f.escape();
        assert!(!f.up() && f.takes_mouse() && !f.takes_mouse());
    }

    /// Every choice on every screen is the game it says it is, by the same
    /// road a link takes.
    #[test]
    fn every_choice_opens_what_it_names() {
        use crate::{Dummy, start_world};
        let open = |p| start_world(&settings_for(p), Dummy::Idle);
        let w = open(Pick::Play);
        assert_eq!(w.arena, sim::arena::ArenaId::UNDERFALL);
        assert!(crate::novice::wanted(&settings_for(Pick::Play)));
        for s in sim::species::shown() {
            let w = open(Pick::Hunt(s.id, 1, Class::BloodMage));
            assert_eq!(w.players[0].class, Class::BloodMage, "{}", s.name);
            assert!(
                w.hunted().contains(&Some(s.id)),
                "{} is what is hunted",
                s.name
            );
            assert_eq!(w.temper(), 1, "{}", s.name);
        }
        for s in sim::versus::STAGES {
            let w = open(Pick::Stage(s.arena, Class::DualMage, hunt::Level::Hard));
            assert_eq!(w.arena, s.arena);
            assert_eq!(w.players[0].class, Class::DualMage);
            // Chosen on the way here, so not asked again...
            assert!(!matches!(w.phase, sim::state::Phase::Picking { .. }));
            // ...and a link that does not say so, as a room's, is.
            let mut link = crate::platform::Options::default();
            link.set("arena", &s.arena.get().slug());
            let w = start_world(&link, Dummy::Human);
            assert!(matches!(w.phase, sim::state::Phase::Picking { .. }));
        }
        assert_eq!(open(Pick::Valley).arena, sim::valley::START);
        for c in sim::class::ROTATION {
            let hall = sim::tutorial::for_class(c).expect("a hall").arena;
            let w = open(Pick::Hall(c));
            assert_eq!((w.arena, w.players[0].class), (hall, c));
        }
    }

    /// A run that asks for anything goes straight to it.
    #[test]
    fn only_a_run_that_says_nothing_lands() {
        assert!(lands(&Options::default()));
        for q in ["dev", "hunt=mantis", "novice", "board=tabs", "room=abc"] {
            assert!(!lands(&Options::from_query(q)), "{q}");
        }
        assert!(lands(&Options::from_query("front=hunts")));
    }

    /// Down on one frame and up on the next, `apart` seconds later.
    fn pressed(ctx: &egui::Context, apart: f64) -> bool {
        let at = egui::pos2(20.0, 20.0);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut clicked = false;
        for (k, events) in [
            vec![egui::Event::PointerMoved(at)],
            vec![],
            vec![button(true)],
            vec![button(false)],
        ]
        .into_iter()
        .enumerate()
        {
            let input = egui::RawInput {
                time: Some(k as f64 * apart),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::Area::new("a".into())
                    .fixed_pos(egui::Pos2::ZERO)
                    .show(ctx, |ui| {
                        clicked |= ui
                            .add_sized([80.0, 40.0], egui::Button::new("go"))
                            .clicked();
                    });
            });
        }
        clicked
    }

    #[test]
    fn a_press_is_a_click_at_under_a_frame_a_second() {
        let slow = egui::Context::default();
        assert!(!pressed(&slow, 1.5), "egui's own limit has gone: drop ours");
        let ours = egui::Context::default();
        clicks_at_any_pace(&ours);
        assert!(pressed(&ours, 1.5));
        // A fresh one: a context's clock may not go back, and a test build says so.
        let quick = egui::Context::default();
        clicks_at_any_pace(&quick);
        assert!(pressed(&quick, 1.0 / 60.0));
    }
}

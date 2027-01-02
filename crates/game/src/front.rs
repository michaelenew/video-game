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

mod roster;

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
    Characters,
    /// Every class's challenge courses (`sim::targets`), and in one the way
    /// round them.
    Courses,
    Hunts,
    Versus,
    /// The valley, and the halls that teach a class.
    More,
    Settings,
    /// A room of friends: make one, join one, or the one you are in.
    Friends,
    /// In the valley: to any cairn touched.
    Travel,
    /// The old Esc window, which is dev mode's: replays, the dummy, every
    /// stage and size.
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
    /// Challenge course by number (`sim::targetcourses`).
    Course(usize),
}

/// The classes that have courses on this build, in the rotation's order, each
/// with its courses' numbers in the order they are run.
pub fn courses_by_class() -> impl Iterator<Item = (Class, Vec<usize>)> {
    // The Recruit's first (2027-01-02: `first_cuts`), as the story meets it.
    std::iter::once(Class::Recruit)
        .chain(sim::class::ROTATION)
        .filter_map(|class| {
            let own: Vec<usize> = sim::targetcourses::COURSES
                .iter()
                .enumerate()
                .filter(|(_, c)| c.class == class)
                .map(|(n, _)| n)
                .collect();
            (!own.is_empty()).then_some((class, own))
        })
}

/// **A choice, as the settings a link is made of.**
pub fn settings_for(pick: Pick) -> Options {
    let class = |c: Class| c.name().to_lowercase().replace(' ', "");
    let mut o = Options::default();
    match pick {
        // Story puts an optional companion among the wreckage.
        Pick::Play => {
            o.set("novice", "1");
            o.set("morph", "1");
        }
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
        Pick::Course(n) => {
            let course = sim::targets::course(n);
            o.set("course", course.slug);
            o.set("p1", &class(course.class));
        }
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
    roster: roster::Roster,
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
    /// How many the next room is for.
    seats: u8,
    /// The box a friend's link is pasted in, and why the last was refused.
    link: String,
    refused: Option<String>,
    copied: f32,
    /// Where each choice was last said to be ([`say`]).
    said: Vec<Spot>,
    /// A challenge course is what is being played: Escape leads to the
    /// courses.
    on_course: bool,
}

/// A choice on the screen: its words and its middle.
type Spot = (String, [i32; 2]);

impl Default for Front {
    fn default() -> Front {
        let opts = platform::options();
        let stage = sim::versus::STAGES[0];
        Front {
            roster: if lands(opts) {
                roster::Roster::load(platform::load_characters())
            } else {
                roster::Roster::default()
            },
            stack: if lands(opts) {
                match opts.value("--front") {
                    Some("characters") => vec![Screen::Landing, Screen::Characters],
                    Some("courses") => vec![Screen::Landing, Screen::Courses],
                    Some("hunts") => vec![Screen::Landing, Screen::Hunts],
                    Some("versus") => vec![Screen::Landing, Screen::Versus],
                    Some("more") => vec![Screen::Landing, Screen::More],
                    Some("settings") => vec![Screen::Landing, Screen::Settings],
                    Some("friends") => vec![Screen::Landing, Screen::Friends],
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
            seats: 2,
            link: String::new(),
            refused: None,
            copied: 0.0,
            said: Vec::new(),
            on_course: false,
        }
    }
}

impl Front {
    pub fn screen(&self) -> Option<Screen> {
        self.stack.last().copied()
    }

    /// The two faces are egui's to draw with.
    pub fn dressed(&self) -> bool {
        self.dressed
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
            self.stack.push(if self.on_course {
                Screen::Courses
            } else {
                Screen::Paused
            });
        }
    }

    /// The mouse is wanted back in the game, once.
    pub fn takes_mouse(&mut self) -> bool {
        std::mem::take(&mut self.take_mouse)
    }

    /// Out of the game, to the landing screen.
    fn leave(&mut self) {
        self.roster.active = None;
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

    /// Into a room just made or joined: over the game it is for, with the
    /// room's own screen up and its link to send.
    fn host(&mut self) {
        self.roster.active = None;
        self.opened = None;
        self.playing = true;
        self.stack = vec![Screen::Paused, Screen::Friends];
        // The game was just opened, and wants it; the screen up needs it more.
        self.take_mouse = false;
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

pub fn words(size: f32) -> egui::FontId {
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
pub fn dress(ctx: &egui::Context) {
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
    spot(ui, text, rect);
    r
}

fn spots() -> egui::Id {
    egui::Id::new("front spots")
}

/// A choice is here this frame.
fn spot(ui: &egui::Ui, text: &str, rect: egui::Rect) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let at = rect.center().round();
    let one: Spot = (text.into(), [at.x as i32, at.y as i32]);
    ui.ctx()
        .data_mut(|d| d.get_temp_mut_or_default::<Vec<Spot>>(spots()).push(one));
}

/// **What can be pressed, and where**, said on the console each time it
/// changes: the menu is drawn in a canvas, so whatever walks it from outside
/// (`crates/web/front-smoke.mjs`) has nothing else to find a button by.
fn say(ctx: &egui::Context, said: &mut Vec<Spot>) {
    let now: Vec<Spot> =
        ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Vec<Spot>>(spots())));
    if now != *said {
        let line: Vec<String> = now
            .iter()
            .map(|(text, [x, y])| format!("{text}@{x},{y}"))
            .collect();
        platform::log(&format!("menu: {}", line.join(" | ")));
        *said = now;
    }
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

fn story(h: &roster::Hunter) -> Options {
    let mut opts = settings_for(Pick::Play);
    if let Some(start) = h.camp {
        opts.set("camp-save", &start.to_line());
    }
    opts
}

/// A little painted shield, both in the preview and beside its wearer.
fn crest(ui: &mut egui::Ui, h: &roster::Hunter, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let at = |x: f32, y: f32| rect.center() + egui::vec2(x * size, y * size);
    let paint = ui.painter();
    let tint = [
        GOLD,
        egui::Color32::from_rgb(92, 204, 168),
        egui::Color32::from_rgb(235, 137, 141),
    ][h.color];
    let ink = egui::Color32::from_rgb(33, 32, 41);
    paint.add(egui::Shape::convex_polygon(
        vec![
            at(-0.39, -0.43),
            at(0.39, -0.43),
            at(0.35, 0.16),
            at(0.0, 0.47),
            at(-0.35, 0.16),
        ],
        tint,
        egui::Stroke::new(1.0_f32, CREAM),
    ));
    match h.sign {
        0 => {
            paint.circle_stroke(
                at(0.0, -0.05),
                size * 0.18,
                egui::Stroke::new(size * 0.07, ink),
            );
        }
        1 => {
            paint.add(egui::Shape::line(
                vec![at(-0.23, 0.09), at(0.0, -0.24), at(0.23, 0.09)],
                egui::Stroke::new(size * 0.08, ink),
            ));
        }
        _ => {
            for (x, y) in [(0.0, 0.22), (0.22, 0.0), (0.15, 0.15), (-0.15, 0.15)] {
                paint.line_segment(
                    [at(x, y - 0.05), at(-x, -y - 0.05)],
                    egui::Stroke::new(size * 0.05, ink),
                );
            }
        }
    }
}

fn characters(ui: &mut egui::Ui, r: &mut roster::Roster, k: f32, asked: &mut Asked) {
    let small = 18.0 * k;
    heading(ui, "Characters", 42.0 * k);
    note(
        ui,
        "Saved here. Reach the summit to choose a class and keep your place at camp.",
        small,
    );
    if !r.hunters.is_empty() {
        egui::ScrollArea::vertical()
            .max_height(160.0 * k)
            .show(ui, |ui| {
                for (i, h) in r.hunters.iter().enumerate() {
                    ui.horizontal(|ui| {
                        crest(ui, h, 36.0 * k);
                        if choice(ui, &h.name, 24.0 * k, false).clicked() {
                            asked.character = Some(i);
                        }
                        if let Some(c) = h.camp {
                            note(ui, &format!("{} · Harrowgate", c.classes[0].name()), small);
                        } else {
                            note(ui, "Recruit · Underfall", small);
                        }
                    });
                }
            });
    }
    ui.add_space(12.0 * k);
    heading(ui, "New recruit", 29.0 * k);
    let h = &mut r.draft;
    ui.horizontal(|ui| {
        crest(ui, h, 80.0 * k);
        ui.vertical(|ui| {
            let name = ui.add(
                egui::TextEdit::singleline(&mut h.name)
                    .char_limit(roster::NAME)
                    .hint_text("Name")
                    .font(words(23.0 * k))
                    .desired_width(260.0 * k),
            );
            spot(ui, "Name", name.rect);
            note(
                ui,
                &format!(
                    "{} {} · Recruit · Empty hands",
                    roster::COLORS[h.color],
                    roster::SIGNS[h.sign]
                ),
                small,
            );
        });
    });
    for (values, slot) in [(roster::COLORS, &mut h.color), (roster::SIGNS, &mut h.sign)] {
        ui.horizontal(|ui| {
            for (i, label) in values.iter().enumerate() {
                if choice(ui, label, 22.0 * k, *slot == i).clicked() {
                    *slot = i;
                }
            }
        });
    }
    if choice(ui, "Keep and play", 29.0 * k, false).clicked() {
        match r.keep() {
            Ok(i) => {
                r.warning = None;
                asked.character = Some(i);
            }
            Err(e) => r.warning = Some(e),
        }
    }
    if let Some(warning) = r.warning {
        note(ui, warning, small);
    }
}

fn classes(ui: &mut egui::Ui, class: &mut Class, k: f32) {
    note(ui, "Fight as", 17.0 * k);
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
    character: Option<usize>,
    open: Option<Pick>,
    go: Option<Screen>,
    back: bool,
    again: bool,
    leave: bool,
    /// Make a room, for the game asked for or the one in hand; join one; go
    /// out of it; say ready; go to a cairn.
    room: bool,
    join: bool,
    part: bool,
    ready: bool,
    travel: Option<u8>,
    /// A course's key, sent into a game with friends in it.
    word: Option<sim::input::Travel>,
    quit: bool,
    dev: bool,
}

impl Asked {
    fn starts_story(&self, opts: &Options) -> bool {
        !self.again
            && (self.open == Some(Pick::Play) || self.character.is_some())
            && opts.value("--camp-save").is_none()
    }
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
    records: Res<crate::records::Records>,
    mut show: ResMut<crate::debug::ShowDebug>,
    time: Res<Time<Real>>,
    opening: Res<crate::opening::Hold>,
    cairns: Res<crate::cairns::Cairns>,
    mut quit: EventWriter<AppExit>,
) {
    let online = sim.driver.online();
    if !online
        && let Some(i) = front.roster.active
        && sim.cur.standing_course().is_none()
        && sim.cur.harrow_hunt_laid()
    {
        let changed = if let Some(start) = front.roster.hunters[i].camp.as_mut() {
            sim::replay::Camp::record(start, &sim.cur, &sim.meals)
        } else if let Some(start) = sim::replay::Camp::arrival(&sim.cur, &sim.meals) {
            front.roster.hunters[i].camp = Some(start);
            Some(true)
        } else {
            None
        };
        if changed.is_none() {
            front.roster.warning =
                Some("Could not save this companion. Your old save is unchanged.");
        } else if changed == Some(true) {
            front.opened = Some(story(&front.roster.hunters[i]));
            front.roster.warning = front.roster.save().err();
        }
    }
    if front.up() && (online && !front.playing || !online && sim.travel != sim::input::Travel::NONE)
    {
        front.carried_off();
    }
    front.on_course = front.playing && sim.cur.standing_course().is_some();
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
        if crate::story::active(&sim) && !opening.held() {
            crate::story::dialogue(ctx, &sim);
        }
        if !front.said.is_empty() {
            front.said.clear();
            platform::log("menu: closed");
        }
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
    // The courses are a table of five classes: the whole width is theirs.
    let column = if narrow || screen == Screen::Courses {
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
        // At once: on a slow machine the words took seconds to come up.
        .fade_in(false)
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
                    &records,
                    &sim,
                    &cairns,
                    &mut asked,
                );
            });
        });
    say(ctx, &mut front.said);
    front.copied = (front.copied - time.delta_secs()).max(0.0);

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
    let opened = if let Some(i) = asked.character {
        front.roster.active = Some(i);
        Some(story(&front.roster.hunters[i]))
    } else if asked.again {
        front.opened.clone()
    } else {
        if asked.open.is_some() {
            front.roster.active = None;
        }
        asked.open.map(settings_for)
    };
    if let Some(opts) = opened {
        // Begin Story with the recorded hunt. Remember the playable pit
        // as the restart so the player never has to repeat the film.
        if asked.starts_story(&opts) {
            crate::story::begin(&mut sim, &mut look);
        } else {
            crate::open(&mut sim, &mut look, &opts);
        }
        front.enter(opts);
    }
    if asked.room {
        crate::online::create(&mut sim, front.seats);
        front.host();
    }
    if asked.join {
        let link = front.link.clone();
        match crate::online::join(&mut sim, &link) {
            Ok(()) => {
                front.link.clear();
                front.refused = None;
                front.host();
            }
            Err(why) => front.refused = Some(why),
        }
    }
    if asked.part {
        crate::online::leave(&mut sim);
    }
    if asked.ready {
        sim.travel = sim::input::Travel::START;
    }
    if let Some(word) = asked.word {
        sim.travel = word;
        front.stack.clear();
        front.take_mouse = true;
    }
    if let Some(cairn) = asked.travel {
        sim.travel = sim::input::Travel::cairn(cairn);
        front.stack.clear();
        front.take_mouse = true;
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
    records: &crate::records::Records,
    sim: &crate::Sim,
    cairns: &crate::cairns::Cairns,
    asked: &mut Asked,
) {
    let big = 32.0 * k;
    let small = 17.0 * k;
    let online = sim.driver.online();
    match screen {
        Screen::Characters => characters(ui, &mut front.roster, k, asked),
        Screen::Landing => {
            ui.add_space(8.0 * k);
            plain(
                ui,
                egui::RichText::new(TITLE).font(caps(92.0 * k)).color(CREAM),
            );
            ui.add_space(14.0 * k);
            ui.horizontal(|ui| {
                if choice(ui, "Story", 48.0 * k, false).clicked() {
                    asked.open = Some(Pick::Play);
                }
                if choice(ui, "Characters", 30.0 * k, false).clicked() {
                    asked.go = Some(Screen::Characters);
                }
            });
            note(
                ui,
                "Wake under the falls. Play as a guest or keep a character.",
                small,
            );
            ui.add_space(8.0 * k);
            for (name, what, to) in [
                (
                    "Courses",
                    "Break the targets in the training yard, against a clock.",
                    Screen::Courses,
                ),
                ("Hunt", "Pick a creature and fight it.", Screen::Hunts),
                ("Versus", "Fight a friend, or the computer.", Screen::Versus),
                (
                    "Join a friend",
                    "Paste the link they sent you.",
                    Screen::Friends,
                ),
                (
                    "Explore",
                    "The valley, and a lesson for each class.",
                    Screen::More,
                ),
            ] {
                if choice(ui, name, big, false).clicked() {
                    asked.go = Some(to);
                }
                note(ui, what, small);
                ui.add_space(6.0 * k);
            }
            ui.horizontal(|ui| {
                if choice(ui, "Settings", 26.0 * k, false).clicked() {
                    asked.go = Some(Screen::Settings);
                }
                if platform::QUITS && choice(ui, "Quit", 26.0 * k, false).clicked() {
                    asked.quit = true;
                }
            });
            return;
        }
        Screen::Courses => courses(ui, front, records, sim, k, asked),
        Screen::Hunts => {
            heading(ui, "Hunt", 46.0 * k);
            let room = (ui.available_height() - 255.0 * k).max(80.0);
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
                    n => format!("Beaten {n} times, angrier each time."),
                },
                small,
            );
            let offered: Vec<u8> = (0..sim::temper::TEMPERS)
                .filter(|&t| trophies.offered(id, t))
                .collect();
            if offered.len() > 1 {
                ui.horizontal(|ui| {
                    note(ui, "How angry", small);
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
            if with_friends(ui, front, k) {
                asked.open = Some(Pick::Hunt(id, front.temper, front.class));
                asked.room = true;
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
            classes(ui, &mut front.class, k);
            ui.horizontal_wrapped(|ui| {
                note(ui, "The computer plays", small);
                for l in hunt::Level::ALL {
                    if choice(ui, l.name(), 20.0 * k, front.level == l).clicked() {
                        front.level = l;
                    }
                }
            });
            if choice(ui, "Fight the computer", big, false).clicked() {
                asked.open = Some(Pick::Stage(front.stage, front.class, front.level));
            }
            if with_friends(ui, front, k) {
                asked.open = Some(Pick::Stage(front.stage, front.class, front.level));
                asked.room = true;
            }
        }
        Screen::More => {
            heading(ui, "Explore", 46.0 * k);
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
            if crate::dev_mode() {
                ui.add_space(10.0 * k);
                if choice(ui, "Everything else", big, false).clicked() {
                    asked.go = Some(Screen::Everything);
                }
                note(
                    ui,
                    "Dev mode: replays, the dummy, every stage and size.",
                    small,
                );
            }
        }
        Screen::Friends => friends(ui, front, sim, k, asked),
        Screen::Travel => {
            heading(ui, "Travel", 46.0 * k);
            let offered = cairns.offered(crate::dev_mode());
            let free = sim.cur.peaceful();
            if offered.is_empty() {
                note(
                    ui,
                    "Touch a cairn, a snow-topped stone, and you can come back to it from here.",
                    small,
                );
            } else if !free {
                note(ui, "Not in a fight.", small);
            }
            let room = (ui.available_height() - 60.0 * k).max(80.0);
            egui::ScrollArea::vertical()
                .max_height(room)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for place in offered.chunk_by(|a, b| a.place == b.place) {
                        ui.horizontal_wrapped(|ui| {
                            note(ui, place[0].place, 20.0 * k);
                            for o in place {
                                if choice(ui, &o.label, 20.0 * k, false).clicked() && free {
                                    asked.travel = Some(o.k);
                                }
                            }
                        });
                    }
                });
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
            if let Some(i) = front.roster.active {
                let h = &front.roster.hunters[i];
                ui.horizontal(|ui| {
                    crest(ui, h, 42.0 * k);
                    heading(ui, &h.name, 30.0 * k);
                    note(
                        ui,
                        front.roster.warning.unwrap_or(if h.camp.is_some() {
                            "Saved at Harrowgate"
                        } else {
                            "Reach the summit to save at camp."
                        }),
                        small,
                    );
                });
            } else {
                ui.add_space(70.0 * k);
            }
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
            if !company(sim) && choice(ui, "Start again", big, false).clicked() {
                asked.go = Some(Screen::Sure(Ends::Again));
            }
            // Not out of the Underfall: getting out of it is the story.
            let travels = sim.cur.valley.on && sim.cur.arena != sim::arena::ArenaId::UNDERFALL;
            for (name, to, shown) in [
                ("Travel", Screen::Travel, travels),
                ("Friends", Screen::Friends, true),
                ("Settings", Screen::Settings, true),
                ("Everything else", Screen::Everything, crate::dev_mode()),
            ] {
                if shown && choice(ui, name, big, false).clicked() {
                    asked.go = Some(to);
                }
            }
            if choice(ui, "Main menu", big, false).clicked() {
                asked.go = Some(Screen::Sure(Ends::Leave));
            }
            return;
        }
        Screen::Sure(ends) => {
            ui.add_space(70.0 * k);
            let (title, yes) = match ends {
                Ends::Again => ("Start again?", "Yes, from the beginning"),
                Ends::Leave => ("To the main menu?", "Yes, to the main menu"),
            };
            heading(ui, title, 46.0 * k);
            note(
                ui,
                if company(sim) {
                    "You leave your friends' game. They can play on."
                } else {
                    "This game ends. The creatures you have beaten stay on your list."
                },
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
    // Over a course, "Back to the course" is at the top already.
    if screen == Screen::Courses && front.on_course {
        return;
    }
    ui.add_space(10.0 * k);
    if choice(ui, "Back", 24.0 * k, false).clicked() {
        asked.back = true;
    }
}

/// **The courses**: every class's, in order, each with your best and the
/// hunter's time. Over a course being run, the ways round it come first.
fn courses(
    ui: &mut egui::Ui,
    front: &Front,
    records: &crate::records::Records,
    sim: &crate::Sim,
    k: f32,
    asked: &mut Asked,
) {
    use crate::course_hud::clock;
    use sim::input::{CourseWord, Travel};
    let small = 15.0 * k;
    heading(ui, "Courses", 40.0 * k);
    let running = front.on_course.then(|| sim.cur.standing_course()).flatten();
    match &running {
        Some(now) => {
            ui.horizontal_wrapped(|ui| {
                if choice(ui, "Back to the course", 28.0 * k, false).clicked() {
                    asked.back = true;
                }
                let all = sim::targetcourses::COURSES.len();
                for (name, word, to) in [
                    ("Again", CourseWord::Again, now.number),
                    ("Next", CourseWord::Next, (now.number + 1) % all),
                    (
                        "Previous",
                        CourseWord::Previous,
                        (now.number + all - 1) % all,
                    ),
                ] {
                    if choice(ui, name, 28.0 * k, false).clicked() {
                        // Alone the course is opened afresh; with friends the
                        // word goes on the wire, and the room stays.
                        if company(sim) {
                            asked.word = Some(Travel::course(word));
                        } else {
                            asked.open = Some(Pick::Course(to));
                        }
                    }
                }
            });
        }
        None => note(
            ui,
            "Break every target in the training yard as fast as you can. The clock starts when you first move.",
            17.0 * k,
        ),
    }
    note(
        ui,
        "This is a first version, and more courses are coming.",
        14.0 * k,
    );
    let room = (ui.available_height() - 52.0 * k).max(80.0);
    egui::ScrollArea::both()
        .max_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for (class, own) in courses_by_class() {
                ui.add_space(4.0 * k);
                heading(ui, class.name(), 21.0 * k);
                ui.horizontal_top(|ui| {
                    for n in own {
                        let course = sim::targets::course(n);
                        let here = running.is_some_and(|now| now.number == n);
                        ui.allocate_ui_with_layout(
                            egui::vec2(205.0 * k, 62.0 * k),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_min_width(205.0 * k);
                                ui.spacing_mut().item_spacing.y = 0.0;
                                let held = records.best(course).and_then(|best| course.medal(best));
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0 * k;
                                    // The place of the disc is kept, drawn
                                    // only where there is a medal held.
                                    let (room, _) = ui.allocate_exact_size(
                                        egui::vec2(18.0 * k, 30.0 * k),
                                        egui::Sense::hover(),
                                    );
                                    if let Some(medal) = held {
                                        let [rim, face, shine] = crate::course_hud::metal(medal)
                                            .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
                                        let (at, r) = (
                                            room.center() + egui::vec2(0.0, 5.0 * k),
                                            room.width() * 0.5,
                                        );
                                        let paint = ui.painter();
                                        paint.circle_filled(at, r, rim);
                                        paint.circle_filled(at, r * 0.76, face);
                                        paint.circle_filled(
                                            at - egui::vec2(r * 0.26, r * 0.26),
                                            r * 0.28,
                                            shine.gamma_multiply(0.6),
                                        );
                                    }
                                    if choice(ui, course.name, 23.0 * k, here).clicked() {
                                        asked.open = Some(Pick::Course(n));
                                    }
                                });
                                let best = records.best(course).map_or("--".to_string(), clock);
                                // Two short lines: all three times will not fit one.
                                let [gold, silver, bronze] = course.medal_times();
                                note(ui, &format!("best {best}   gold {}", clock(gold)), small);
                                note(
                                    ui,
                                    &format!("silver {}   bronze {}", clock(silver), clock(bronze)),
                                    small,
                                );
                            },
                        );
                    }
                });
            }
        });
    if running.is_some() {
        ui.horizontal_wrapped(|ui| {
            for (name, to) in [
                ("Friends", Screen::Friends),
                ("Settings", Screen::Settings),
                ("Main menu", Screen::Sure(Ends::Leave)),
            ] {
                if choice(ui, name, 24.0 * k, false).clicked() {
                    asked.go = Some(to);
                }
            }
        });
    }
}

/// *With friends*, and how many: a room for the game chosen on this screen.
fn with_friends(ui: &mut egui::Ui, front: &mut Front, k: f32) -> bool {
    let mut made = false;
    ui.horizontal_wrapped(|ui| {
        made = choice(ui, "With friends", 32.0 * k, false).clicked();
        seats(ui, front, k);
    });
    made
}

fn seats(ui: &mut egui::Ui, front: &mut Front, k: f32) {
    for n in 2..=sim::state::MAX_PLAYERS as u8 {
        if choice(ui, &n.to_string(), 20.0 * k, front.seats == n).clicked() {
            front.seats = n;
        }
    }
    note(ui, "players", 17.0 * k);
}

/// The room you are in, or the ways into one.
fn friends(ui: &mut egui::Ui, front: &mut Front, sim: &crate::Sim, k: f32, asked: &mut Asked) {
    let (big, small) = (32.0 * k, 17.0 * k);
    heading(ui, "Friends", 46.0 * k);
    let status = sim.driver.status();
    if let Some(room) = sim.driver.room() {
        if let Some(line) = status {
            note(ui, line, 22.0 * k);
        }
        note(ui, "Send them this link. It opens this game.", small);
        ui.horizontal_top(|ui| {
            ui.add_space(INSET);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(&room.link)
                        .font(words(small))
                        .color(CREAM),
                );
            });
        });
        let copy = if front.copied > 0.0 {
            "Copied"
        } else {
            "Copy the link"
        };
        if choice(ui, copy, big, false).clicked() {
            ui.ctx().copy_text(room.link.clone());
            front.copied = 1.5;
        }
        if sim.driver.online() {
            let (mine, ready, here) = crate::menu::ready(sim);
            let name = if mine { "Not ready" } else { "Ready to start" };
            if choice(ui, name, big, false).clicked() {
                asked.ready = true;
            }
            note(ui, &format!("{ready} of {here} are ready."), small);
        }
        if choice(ui, "Leave the room", big, false).clicked() {
            asked.part = true;
        }
        return;
    }
    if let Some(why) = status {
        note(ui, why, small);
    }
    note(ui, "Paste the link a friend sent you:", 22.0 * k);
    ui.horizontal_wrapped(|ui| {
        ui.add_space(INSET);
        let field = ui.add(
            egui::TextEdit::singleline(&mut front.link)
                .font(words(20.0 * k))
                .desired_width(300.0 * k),
        );
        spot(ui, "link box", field.rect);
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        asked.join = choice(ui, "Join", 26.0 * k, false).clicked() || enter;
    });
    if let Some(why) = &front.refused {
        note(ui, why, small);
    }
    ui.add_space(12.0 * k);
    if front.playing {
        note(ui, "Or ask friends into the game you are in:", 22.0 * k);
        ui.horizontal_wrapped(|ui| {
            asked.room = choice(ui, "Make a room", big, false).clicked();
            seats(ui, front, k);
        });
    } else {
        note(
            ui,
            "Or choose what to play, and then With friends:",
            22.0 * k,
        );
        for (name, to) in [("Versus", Screen::Versus), ("Hunt", Screen::Hunts)] {
            if choice(ui, name, big, false).clicked() {
                asked.go = Some(to);
            }
        }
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
    // With friends: your presses wait this long, so that they reach the
    // others in time. A match takes it as it starts.
    row(
        "Delay online",
        egui::Slider::new(
            &mut settings.input_delay,
            0..=crate::settings::MAX_INPUT_DELAY,
        )
        .custom_formatter(|v, _| format!("{v:.0} frames")),
    );
    if *settings != was {
        settings.save();
    }
}

/// **Somebody is in the game, or on the way to it.** A room waiting for its
/// friends meets them by the world's own frames, so a world stood still
/// behind the menu the room was made in would never meet anybody.
pub fn company(sim: &crate::Sim) -> bool {
    sim.driver.online() || sim.driver.room().is_some()
}

/// **No HUD behind the landing**: every root of the interface is put away
/// while there is no game to read it for, or a screen is up whose words it
/// would run into, and put back as it was.
#[allow(clippy::type_complexity)] // a Bevy query
pub fn hide_hud(
    front: Res<Front>,
    sim: Res<crate::Sim>,
    mut hidden: Local<Vec<(Entity, Display)>>,
    mut roots: Query<(Entity, &mut Node), (Without<ChildOf>, Without<crate::opening::Cover>)>,
) {
    if front.up() && front.screen() != Some(Screen::Everything) || sim.held {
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

    #[test]
    fn only_a_guest_or_recruit_starts_the_recording() {
        let mut opts = settings_for(Pick::Play);
        let guest = Asked {
            open: Some(Pick::Play),
            ..Default::default()
        };
        let recruit = Asked {
            character: Some(0),
            ..Default::default()
        };
        assert!(guest.starts_story(&opts));
        assert!(recruit.starts_story(&opts));
        assert!(
            !Asked {
                again: true,
                ..Default::default()
            }
            .starts_story(&opts)
        );
        assert!(
            !Asked {
                open: Some(Pick::Valley),
                ..Default::default()
            }
            .starts_story(&opts)
        );
        opts.set("camp-save", "saved");
        assert!(!recruit.starts_story(&opts));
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

    /// Escape over a course leads to the courses, and again back into it.
    #[test]
    fn escape_on_a_course_is_the_courses() {
        let mut f = front(&[], true);
        f.on_course = true;
        f.escape();
        assert_eq!(f.screen(), Some(Screen::Courses));
        f.go(Screen::Sure(Ends::Leave));
        f.escape();
        assert_eq!(f.screen(), Some(Screen::Courses));
        f.escape();
        assert!(!f.up() && f.takes_mouse());
    }

    /// Every course is on the page once, under its class, and has a name of
    /// its own for a link to ask for.
    #[test]
    fn every_course_is_listed_and_named_once() {
        use crate::{Dummy, start_world};
        let listed: usize = courses_by_class().map(|(_, own)| own.len()).sum();
        assert_eq!(listed, sim::targetcourses::COURSES.len());
        for (class, own) in courses_by_class() {
            for n in own {
                let course = sim::targets::course(n);
                assert_eq!(sim::targets::named(course.slug), Some(n), "{}", course.slug);
                let w = start_world(&settings_for(Pick::Course(n)), Dummy::Idle);
                let now = w.standing_course().expect("the yard");
                assert_eq!((now.number, w.players[0].class), (n, class));
            }
        }
    }

    /// A room made from a menu is waited in over its game: back is the
    /// stopped game's screen, and from there the main menu.
    #[test]
    fn a_room_is_over_its_game() {
        let mut f = front(&[Screen::Landing, Screen::Versus], false);
        f.enter(Options::default());
        f.host();
        assert!(!f.bare() && !f.takes_mouse(), "the mouse is the menu's");
        f.escape();
        assert_eq!(f.screen(), Some(Screen::Paused));
        f.leave();
        assert_eq!(f.screen(), Some(Screen::Landing));
        assert!(f.bare() && !f.stops());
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
        assert!(crate::tended::wanted(&settings_for(Pick::Play)));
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

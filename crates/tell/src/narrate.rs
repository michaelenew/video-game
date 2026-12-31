//! A run read back as a scene: space, screen, time and the world's answer.
//!
//! [`narrate`] replays a tape with `Tape::play` and, for every frame, is
//! shown the world before it, the inputs, and the world after. The
//! simulation keeps no event log, so a beat is found the way
//! `sound::cue::cues`, `view::hits` and `play::observe` find theirs: by
//! comparing the two worlds. The output is a pure function of the tape: the
//! same tape and options always give the same text.
//!
//! Four readers look at each frame pair, and each can be turned off
//! ([`Options`]):
//!
//! - **space**: metres from the fighter to what matters; how far a blow's
//!   volume ended from the middle of what it struck (`space::Volume`); the
//!   move's reach; the target's height against the fighter's.
//! - **screen**: where the target sits on the player's own screen, how many
//!   pixels across it is, whether it is off the screen or behind something,
//!   and what it lies under (`screen::Projected`).
//! - **time**: frames idle, a move's startup, active and recovery frames, the
//!   pause before a press, a press that changed nothing, a move thrown twice.
//! - **world**: the impact freeze, the damage number and where it rises, the
//!   sound cue, and what the target did in answer.
//!
//! Each beat is one sentence in the past tense with the measured cause inside
//! it. "Heavy" with no measure is a fault of the narrator.

use crate::bands;
use crate::screen::{self, Camera, Place};
use crate::space::{self, Volume};
use sim::critter::flag;
use sim::input::Input;
use sim::moves;
use sim::replay::{Tape, Unfed};
use sim::state::{Action, MAX_PLAYERS, World};
use sim::targets::{Click, Mark, Use};
use sim::{Class, TICK_HZ};
use view::hits::Hits;

/// What to narrate and how.
#[derive(Clone, Debug)]
pub struct Options {
    /// Whose camera, and whose run: the seat, from zero.
    pub seat: usize,
    /// Every blow, every target, shorter pauses, every move's frames.
    pub detail: bool,
    pub space: bool,
    pub screen: bool,
    pub time: bool,
    pub world: bool,
    /// A thing smaller than this many pixels across is a speck.
    pub speck_px: f32,
    /// The screen, in pixels.
    pub size: (usize, usize),
    /// Which beat of a verb's development a stretch is (first use, repeated,
    /// a use unlike the others, closing).
    pub development: bool,
    /// How long she could stand still at a stretch's end before failing.
    pub safety: bool,
    /// What was on the screen, and for how long, before a verb fired.
    pub plan: bool,
    /// What the game did for her: a buffered press, a caught ledge.
    pub help: bool,
    /// Whose run it is; `None` reads it off the tape.
    pub run_by: Option<RunBy>,
}

/// **Whose run it is** (feel-and-engagement section C: the same stretch is
/// engaging to one learning state and boring to another, so a narration of a
/// recorded run says whose it was).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunBy {
    /// A program that knows the course.
    Script,
    /// A bot that plays by looking at the screen.
    Bot,
    /// A person (or a player) on their first try.
    FirstAttempt,
    /// The tape does not say.
    Unknown,
}

impl RunBy {
    /// `script`, `bot` or `first-attempt`.
    pub fn parse(word: &str) -> Option<RunBy> {
        match word {
            "script" => Some(RunBy::Script),
            "bot" => Some(RunBy::Bot),
            "first-attempt" => Some(RunBy::FirstAttempt),
            "unknown" => Some(RunBy::Unknown),
            _ => None,
        }
    }

    /// The tape's own word for who made it: `hunt::course` is a script.
    pub fn of_tape(tape: &Tape) -> RunBy {
        if tape.build == "hunt::course" {
            RunBy::Script
        } else {
            RunBy::Unknown
        }
    }

    fn short(self) -> &'static str {
        match self {
            RunBy::Script => "a scripted run",
            RunBy::Bot => "a bot's run",
            RunBy::FirstAttempt => "a first attempt",
            RunBy::Unknown => "a run of unnamed hand",
        }
    }

    fn words(self) -> &'static str {
        match self {
            RunBy::Script => {
                "a scripted run: a program that knows the course, not a player learning it"
            }
            RunBy::Bot => "a bot's run, played from what is on the screen",
            RunBy::FirstAttempt => "a first attempt, by a player who has not met it before",
            RunBy::Unknown => "a run whose hand the tape does not name",
        }
    }
}

impl Default for Options {
    fn default() -> Options {
        Options {
            seat: 0,
            detail: false,
            space: true,
            screen: true,
            time: true,
            world: true,
            speck_px: screen::SPECK_PX,
            size: (1280, 760),
            development: true,
            safety: true,
            plan: true,
            help: true,
            run_by: None,
        }
    }
}

/// Frames a stretch with nothing in it must last to be told, by default,
/// and in detail: 0.4 s, and 0.1 s.
const PAUSE: u32 = 24;
const PAUSE_DETAIL: u32 = 6;
/// How often the screen is looked at for the next target coming or going.
const LOOK_EVERY: u32 = 6;
/// Looks a thing must keep its place for, to be told: 0.2 s, and one look.
const STEADY: u32 = 2;
/// Frames a press waits for its move to begin before it is a press that
/// changed nothing.
const PRESS_WAIT: u32 = 12;

/// One thing worth saying.
#[derive(Clone, Debug)]
struct Beat {
    /// The frame it began, from the start of the tape.
    at: u32,
    /// Told only with `--detail`.
    detail: bool,
    /// Said as a sentence of the line before it.
    attach: bool,
    text: String,
    /// A beat told on three layers is built when the run is over (its verbs
    /// begin with the story of the stretches before it, which only the whole
    /// run can say).
    parts: Option<Parts>,
    /// A stretch of walking or standing, kept so that a run of them in a row
    /// is told once (see `fold_stretches`).
    stretch: Option<Stretch>,
}

/// One quiet stretch's numbers: how long, how far, and the gap to the next
/// target at its two ends.
#[derive(Clone, Debug)]
struct Stretch {
    frames: u32,
    walked: f32,
    walking: bool,
    gaps: Option<(f32, f32)>,
}

/// A line is folded when it grows past this many characters.
const LINE_CAP: usize = 700;
/// A run of this many quiet stretches in a row is told as one.
const FOLD_RUN: usize = 4;

/// A beat not yet put into words.
#[derive(Clone, Debug)]
struct Parts {
    head: String,
    layers: Layers,
    /// The world frame up to which the stretches belong to this beat.
    takes: Option<u32>,
}

/// A body a blow can land on, as it stands.
#[derive(Clone, Debug)]
struct Subject {
    /// Who it is, as `view::hits` numbers its bodies (`Drawn::slot`).
    key: usize,
    /// What the narrator calls it.
    name: String,
    /// A course target, with its place in the course's table.
    role: Option<usize>,
    alive: bool,
    /// Blows left (a target) or health (anything else).
    health: i32,
    lo: [f32; 3],
    hi: [f32; 3],
    wave: u8,
    wrong: bool,
}

impl Subject {
    fn mid(&self) -> [f32; 3] {
        [
            (self.lo[0] + self.hi[0]) * 0.5,
            (self.lo[1] + self.hi[1]) * 0.5,
            (self.lo[2] + self.hi[2]) * 0.5,
        ]
    }

    fn width(&self) -> f32 {
        (self.hi[0] - self.lo[0]).max(self.hi[2] - self.lo[2])
    }

    fn height(&self) -> f32 {
        self.hi[1] - self.lo[1]
    }

    fn label(&self) -> &str {
        &self.name
    }
}

/// A box of `up` metres on a floor point, `half` each way.
fn column(foot: [f32; 3], half: f32, up: f32) -> ([f32; 3], [f32; 3]) {
    (
        [foot[0] - half, foot[1], foot[2] - half],
        [foot[0] + half, foot[1] + up, foot[2] + half],
    )
}

/// Everything in `w` a blow can land on: the course's targets as they
/// stand, the other fighters, and the creatures. A creature's box is a
/// plain column (3 m a side and tall): it is for where the number and the
/// blow sit, not for a hit test.
fn subjects(w: &World, seat: usize) -> Vec<Subject> {
    let mut out = Vec::new();
    if let Some(now) = w.standing_course() {
        let sp = w.critters.sp();
        for (slot, c) in w.critters.iter().enumerate() {
            if c.flags & flag::TARGET == 0 || !c.present() {
                continue;
            }
            let role = c.role as usize;
            let Some(t) = now.course.targets.get(role) else {
                continue;
            };
            let b = c.body(sp);
            let foot = screen::v3(b.foot);
            let (hl, hw) = (
                b.half_len.to_f32_for_render(),
                b.half_wid.to_f32_for_render(),
            );
            out.push(Subject {
                key: view::bars::CRITTERS_AT + slot,
                name: format!("target {}", role + 1),
                role: Some(role),
                alive: c.alive(),
                health: c.health as i32,
                lo: [foot[0] - hl, foot[1], foot[2] - hw],
                hi: [
                    foot[0] + hl,
                    foot[1] + b.height.to_f32_for_render(),
                    foot[2] + hw,
                ],
                wave: t.wave,
                wrong: t.wrong(),
            });
        }
    }
    for (i, m) in w.monsters.iter().enumerate() {
        let Some(m) = m else {
            continue;
        };
        let (lo, hi) = column(screen::v3(m.pos), 1.5, 3.0);
        out.push(Subject {
            key: i,
            name: format!("creature {}", i + 1),
            role: None,
            alive: m.health > 0,
            health: m.health,
            lo,
            hi,
            wave: 0,
            wrong: false,
        });
    }
    for (i, p) in w.players.iter().enumerate().take(w.present().max(1)) {
        if i == seat {
            continue;
        }
        let (lo, hi) = column(
            screen::v3(p.pos),
            screen::FIGHTER_WIDTH * 0.5,
            screen::FIGHTER_HEIGHT,
        );
        out.push(Subject {
            key: view::hits::FIGHTERS_AT + i,
            name: format!("fighter {}", i + 1),
            role: None,
            alive: p.health > 0,
            health: p.health,
            lo,
            hi,
            wave: 0,
            wrong: false,
        });
    }
    out
}

/// The target the fighter is after: the nearest of those standing in the
/// lowest wave left, not one that must not be struck.
fn next_of(subjects: &[Subject], feet: [f32; 3]) -> Option<usize> {
    let wave = subjects
        .iter()
        .filter(|s| s.alive && !s.wrong && s.role.is_some())
        .map(|s| s.wave)
        .min()?;
    subjects
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive && !s.wrong && s.role.is_some() && s.wave == wave)
        .min_by(|(_, a), (_, b)| {
            space::flat(a.mid(), feet)
                .partial_cmp(&space::flat(b.mid(), feet))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
}

/// A move's phase and kind: 0 startup, 1 active, 2 recovery.
fn phase(a: &Action) -> Option<(u8, u8)> {
    match *a {
        Action::Startup { kind, .. } => Some((kind, 0)),
        Action::Active { kind, .. } => Some((kind, 1)),
        Action::Recovery { kind, .. } => Some((kind, 2)),
        _ => None,
    }
}

/// A move under way, and what it has done so far.
#[derive(Clone, Debug)]
struct Going {
    kind: u8,
    /// The frame the button went down for it (or its first frame).
    pressed: u32,
    began: u32,
    landed: bool,
    /// The nearest its volume came to the middle of a standing target.
    nearest: Option<(f32, usize)>,
}

/// The click a mark asks for, in the class's own words.
fn click_name(class: Class, c: Click) -> &'static str {
    let i = match c {
        Click::Left => 0,
        Click::Middle => 1,
        Click::Right => 2,
    };
    moves::clicks(class).get(i).map_or("", |c| c.name)
}

/// What a mark asks of the fighter, in plain words.
pub fn asks(class: Class, mark: Mark) -> String {
    if mark.using == Use::Never {
        return "nothing: it must not be struck".to_string();
    }
    let Some(click) = mark.click else {
        return "any blow".to_string();
    };
    match mark.needs(class) {
        Some(n) => n.name.to_lowercase(),
        None => format!("the {}", click_name(class, click).to_lowercase()),
    }
}

fn secs(frames: u32) -> String {
    format!("{:.1} s", frames as f32 / TICK_HZ as f32)
}

fn sec(frames: u32) -> String {
    format!("{:.2} s", frames as f32 / TICK_HZ as f32)
}

/// **What actually reached a target**, read off the world and never changed:
/// of the effects the seat's fighter has out (the world's own table), the one
/// whose volume covers the target's box, and how far that volume reaches.
/// The move table's `Shape` is only the blow in the hand; a thrown or
/// lasting effect (a crescent, a javelin torn out, a shockwave, a field) has
/// a volume of its own, and a move with no volume of its own can still break
/// a target through it. `None` where no public field of the world accounts
/// for the blow.
///
/// The reach is the one the simulation reads: a javelin at rest with its
/// thrower beside it is torn out in `tuning::tear_radius` (state.rs
/// `tear_out`), every other effect in `Effect::field_radius`. The test is
/// the column the simulation asks (`touched_by_column`): flat distance to
/// the box within the radius, and the box not wholly above or below the
/// column of a body's height. Effects that reach with a line or a slab are
/// measured as a column about their position, so their number is a near one.
fn breaker(before: &World, after: &World, seat: usize, sb: &Subject) -> Option<(String, f32)> {
    let ground = after.terrain();
    let me = after.players.get(seat)?;
    let mut best: Option<(f32, String, f32)> = None;
    for e in before.effects.iter().chain(after.effects.iter()).flatten() {
        if e.owner as usize != seat {
            continue;
        }
        let thrown = matches!(
            e.kind,
            sim::effects::EffectKind::Javelin | sim::effects::EffectKind::Crescent
        );
        let at = if thrown { e.head(&ground) } else { e.pos };
        let (mut radius, mut name) = (e.field_radius(), e.kind.name().to_string());
        if e.kind == sim::effects::EffectKind::Javelin && e.at_rest(&ground) {
            let near = sim::math::V3::new(me.pos.x.sub(at.x), sim::Fx::ZERO, me.pos.z.sub(at.z))
                .flat_len();
            if near.raw() <= sim::tuning::tear_radius().mul(sim::Fx::ratio(1, 2)).raw() {
                radius = sim::tuning::tear_radius();
                name = "javelin's tear-out".to_string();
            }
        }
        let (c, r) = (screen::v3(at), radius.to_f32_for_render());
        let dx = (sb.lo[0] - c[0]).max(0.0).max(c[0] - sb.hi[0]);
        let dz = (sb.lo[2] - c[2]).max(0.0).max(c[2] - sb.hi[2]);
        let gap = (dx * dx + dz * dz).sqrt();
        let high = sim::tuning::body_height().to_f32_for_render();
        if gap <= r
            && c[1] + high >= sb.lo[1]
            && c[1] <= sb.hi[1]
            && best.as_ref().is_none_or(|b| gap < b.0)
        {
            best = Some((gap, name, r));
        }
    }
    best.map(|(_, n, r)| (n, r))
}

fn metres(m: f32) -> String {
    format!("{m:.1} m")
}

fn pct(share: f32) -> String {
    format!("{:.0} %", share * 100.0)
}

/// A place's words with the numbers taken out, so that "3.1 m over the
/// floor" and "6.1 m over the floor" are the same place.
fn kind_of_place(s: &str) -> String {
    let first = s.split("; ").next().unwrap_or("");
    first
        .chars()
        .filter(|c| !c.is_ascii_digit() && *c != '.')
        .collect()
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

fn digits(n: i32) -> usize {
    n.unsigned_abs().to_string().len()
}

/// Give the Champion's defence precedence over a plate that cracks
/// simultaneously, even if the shell impact appears first in the cue list.
fn impact_words(cues: &sound::Cues, detail: bool) -> Option<String> {
    let clash = cues
        .iter()
        .find(|c| matches!(c.patch,sound::Patch::Foley(f) if f.kind==sound::foley::Kind::Clash));
    clash
        .into_iter()
        .chain(cues.iter())
        .find_map(|c| cue_words(&c.patch, detail))
}

#[test]
fn a_clash_reads_through_the_falling_shell() {
    use sound::foley::{Foley, Kind};
    let mut cues = sound::Cues::default();
    for kind in [Kind::Boot, Kind::Blow, Kind::Clash] {
        cues.push(
            sound::Patch::Foley(Foley {
                kind,
                seed: 1,
                load: 1.,
            }),
            sim::V3::ZERO,
        );
    }
    assert_eq!(
        impact_words(&cues, false).as_deref(),
        Some("steel clashing against a plate")
    );
    assert!(impact_words(&cues, true).unwrap().contains("load 1.00"));
}

/// The sound cue's wording: what struck, how hard, on what.
fn cue_words(p: &sound::Patch, detail: bool) -> Option<String> {
    match p {
        sound::Patch::Foley(f) => {
            use sound::foley::Kind;
            let what = match f.kind {
                Kind::Clash => "steel clashing against a plate",
                Kind::BiteHide => "a cut biting into hide",
                Kind::Blow => "a hard knock on the shell",
                Kind::Catch => "a point biting in",
                Kind::Wrench => "a plate tearing loose",
                Kind::Lever => "the haft creaking under strain",
                Kind::Thorn => "thorns snapping through",
                Kind::Vise => "stone fingers closing with a crunch",
                Kind::Roll { .. } => "plates rolling across the ground",
                Kind::Slam => "a heavy impact through the earth",
                _ => return None,
            };
            Some(if detail {
                format!("{what} (load {:.2})", f.load)
            } else {
                what.into()
            })
        }
        sound::Patch::Strike(s) => {
            let hard = if s.weight < 0.35 {
                "light"
            } else if s.weight < 0.7 {
                "middling"
            } else {
                "heavy"
            };
            let material = format!("{:?}", s.material).to_lowercase();
            Some(if detail {
                format!(
                    "a {hard} {material} strike (weight {:.2}, sharp {:.2})",
                    s.weight, s.sharp
                )
            } else {
                format!("a {hard} {material} strike ({:.2})", s.weight)
            })
        }
        _ => None,
    }
}

/// Frames after a move ends in which a blow still counts as its own: what
/// it threw is in the air.
const GRACE: u32 = 90;

/// **The place where the verbs and the picture come from outside.** A beat
/// is told on three layers, in this order, as clauses of one sentence: the
/// verbs (what the fighter did, and what the verb sheet says of it), the
/// picture (what is under and around her, how it is framed, what is on the
/// screen and how big) and the world (what the place forces, what answered).
/// The readers in this file are the material for all three; a `Hooks` adds
/// sentences of another maker's. All are optional: [`NoHooks`] says nothing.
pub trait Hooks {
    /// One sentence on what this move is in the class's verb sheet, told
    /// with a blow or a miss in `--detail`. `None`: nothing to add.
    fn verb(&self, _class: Class, _kind: u8, _move_name: &str) -> Option<String> {
        None
    }

    /// What is under and around the fighter in `world`: a pit, a floor,
    /// open sky, a wall. `None`: nothing to add.
    fn surroundings(&self, _world: &World, _seat: usize) -> Option<String> {
        None
    }

    /// **The verbs as a story**: what she did in the stretches that ended
    /// after world frame `from` and no later than `to`, each set beside the
    /// quickest thing on the verb sheet, and which beat of its verb's
    /// development each was. `None`: nothing to add.
    fn story(&self, _from: u32, _to: u32) -> Option<String> {
        None
    }

    /// A line for the end of the run: how the stretches stood against the
    /// sheet, counted.
    fn tally(&self) -> Option<String> {
        None
    }

    /// The first stretch told as slower than the sheet's quickest: what the
    /// sheet names there, or `off the sheet`. `None`: there was none.
    fn first_slower(&self) -> Option<String> {
        None
    }
}

/// No hooks: the narrator's own readers only.
pub struct NoHooks;

impl Hooks for NoHooks {}

/// A move that ended with nothing struck, waiting out its grace.
#[derive(Clone, Debug)]
struct Missed {
    g: Going,
    ended: u32,
}

/// **Is the fighter doing nothing**: free to act, and pressing no button
/// that does anything (walking is allowed: it is nothing happening).
pub fn is_idle(bits: u16, action: &Action) -> bool {
    let acts = Input::LEFT
        | Input::MIDDLE
        | Input::RIGHT
        | Input::MECHANIC
        | Input::SHIFT
        | Input::SPACE
        | Input::CROUCH;
    bits & acts == 0 && matches!(action, Action::Free)
}

/// A target that broke, as the run read it (for the spot check).
#[derive(Clone, Debug, PartialEq)]
pub struct Break {
    /// The target's number, from 1.
    pub target: usize,
    /// The candidate move, if known and not ruled out by its measured reach.
    pub by: Option<String>,
    /// The effect the world's own table says reached it (`breaker`).
    pub effect: Option<String>,
    /// Told on the line of an earlier blow ("in the same frame").
    pub same_frame: bool,
    /// The narration names the effect that broke it ("broke by the ...").
    pub told_effect: bool,
}

/// What a run held, read off the simulation while it was narrated: the
/// answers `tell spotcheck` asks of three readers, never the narration's own
/// words (rig/spotcheck.md).
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub breaks: Vec<Break>,
    /// Moves that struck nothing: the frame each began, and its name.
    pub misses: Vec<(u32, String)>,
    /// Each target as it became the next one, with the pixels across it.
    pub next_px: Vec<(usize, f32)>,
    /// The frames (from the tape's start) a fall was counted, and what was
    /// under her the frame before.
    pub falls: Vec<(u32, String)>,
    /// The frames of each pause the narration tells.
    pub pauses: Vec<u32>,
    /// The first stretch told as slower than the sheet's quickest (from the
    /// hooks): what the sheet names, `off the sheet`, or nothing.
    pub first_slower: Option<String>,
    /// The targets (from 1) that broke though the move that was out had not
    /// reached them: struck from outside its volume or reach, in the order
    /// they were struck.
    pub outside: Vec<usize>,
    /// The targets (from 1) the account calls a speck or small, in the order
    /// it first does.
    pub small: Vec<usize>,
}

struct Narrator<'a> {
    o: &'a Options,
    hooks: &'a dyn Hooks,
    run_by: RunBy,
    class: Class,
    first: u32,
    beats: Vec<Beat>,
    hits: Hits,
    heaviest: i32,
    prev_bits: u16,
    /// A press waiting to be answered by a move beginning.
    press: Option<(u32, u16)>,
    going: Option<Going>,
    pending: Vec<Missed>,
    /// The kind and nearest approach of the last move that missed.
    last_miss: Option<(u8, f32)>,
    last_blow: Option<u32>,
    /// The frame of every blow so far, for a miss to find what came before it.
    blow_log: Vec<u32>,
    /// The target the last blow struck: how long it was in view before the
    /// press is told for the first blow on it, not for each.
    last_struck: Option<usize>,
    next: Option<usize>,
    next_key: Option<usize>,
    /// Whether the next target was on the screen, as last settled; and a
    /// change being settled (state, first look, looks, words).
    shown: Option<bool>,
    settling: Option<(bool, u32, u32, String)>,
    quiet: Option<Quiet>,
    named: bool,
    blows: u32,
    misses: u32,
    stood: u32,
    last_clock: Option<u32>,
    /// The frame (from the tape's start) the next target has been on the
    /// screen and clear since, if it is.
    seen_since: Option<u32>,
    /// The surroundings and the limit as last told: told again only when
    /// they change.
    last_around: Option<String>,
    last_limit: Option<String>,
    last_cue: Option<String>,
    /// What the game did for her, by the world frame it did it on.
    help_log: Vec<(u32, u8, u32, String)>,
    /// All of it, by kind, for the last line.
    help_counts: [u32; 3],
    /// How many times the probe for standing still was run.
    probes: u32,
    /// The gate she had reached, and the section's first blow.
    gates: u8,
    facts: Facts,
}

/// A stretch with nothing happening.
#[derive(Clone, Debug)]
struct Quiet {
    from: u32,
    frames: u32,
    walked: f32,
    from_gap: Option<f32>,
    to_gap: Option<f32>,
    last: [f32; 3],
}

/// The layers of one beat's words, in the order they are told.
#[derive(Clone, Debug, Default)]
struct Layers {
    verbs: Vec<String>,
    /// What a verb was for the run: the first use, a turn, the closing use.
    /// Told as a sentence of its own.
    news: Vec<String>,
    picture: Vec<String>,
    /// Where the blow ended, or how far off the thing was: the first
    /// sentence of the picture (told after the verbs in `--detail` too).
    landed: Vec<String>,
    /// A target that broke from outside the move's volume or reach, said
    /// plainly in the lead (default form only), straight after the head.
    lead: Vec<String>,
    /// How it looked on the screen: the second sentence of the picture.
    screen: Vec<String>,
    world: Vec<String>,
}

/// The first letter raised.
fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// A list run together with commas and a last "and".
fn and_list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

impl Layers {
    /// The beat's words. `--detail`: one sentence, the head, then up to
    /// three clauses divided by semicolons -- the verbs, the picture, the
    /// world, each its own layer's phrases run together with commas.
    /// Otherwise the same facts as short sentences: the head and the verbs;
    /// what a verb was new for; where it landed; how it looked; what came
    /// back.
    fn told(self, head: &str, detail: bool) -> String {
        if detail {
            let picture: Vec<String> = [self.picture, self.landed, self.screen].concat();
            let clauses: Vec<String> = [self.verbs, picture, self.world]
                .into_iter()
                .filter(|l| !l.is_empty())
                .map(|l| l.join(", "))
                .collect();
            return if clauses.is_empty() {
                format!("{head}.")
            } else {
                format!("{head}: {}.", clauses.join("; "))
            };
        }
        let mut out: Vec<String> = Vec::new();
        // A clause that begins "which" hangs on the one before it; first, it
        // is "it".
        let mut verbs = self.verbs;
        if let Some(first) = verbs.first_mut()
            && let Some(rest) = first.strip_prefix("which ")
        {
            *first = format!("it {rest}");
        }
        out.push(if verbs.is_empty() {
            format!("{head}.")
        } else {
            format!("{head}: {}.", verbs.join(", "))
        });
        for n in &self.lead {
            out.push(format!("{}.", upper_first(n)));
        }
        for n in &self.news {
            out.push(format!("{}.", upper_first(n)));
        }
        for (layer, joiner) in [
            (&self.picture, ", "),
            (&self.landed, ", "),
            (&self.screen, "; "),
        ] {
            if !layer.is_empty() {
                out.push(format!("{}.", upper_first(&layer.join(joiner))));
            }
        }
        if !self.world.is_empty() {
            out.push(format!("{}.", upper_first(&and_list(&self.world))));
        }
        out.join(" ")
    }
}

impl<'a> Narrator<'a> {
    fn new(o: &'a Options, hooks: &'a dyn Hooks, first: u32, run_by: RunBy) -> Narrator<'a> {
        Narrator {
            o,
            hooks,
            run_by,
            class: Class::Champion,
            first,
            beats: Vec::new(),
            hits: Hits::default(),
            heaviest: 1,
            prev_bits: 0,
            press: None,
            going: None,
            pending: Vec::new(),
            last_miss: None,
            last_blow: None,
            blow_log: Vec::new(),
            last_struck: None,
            next: None,
            next_key: None,
            shown: None,
            settling: None,
            quiet: None,
            named: false,
            blows: 0,
            misses: 0,
            stood: 0,
            last_clock: None,
            seen_since: None,
            last_around: None,
            last_limit: None,
            last_cue: None,
            help_log: Vec::new(),
            help_counts: [0; 3],
            probes: 0,
            gates: 0,
            facts: Facts::default(),
        }
    }

    fn say(&mut self, at: u32, detail: bool, text: String) {
        self.beats.push(Beat {
            at,
            detail,
            attach: false,
            text,
            parts: None,
            stretch: None,
        });
    }

    /// A beat told on three layers, built at the end of the run.
    fn say_layers(&mut self, at: u32, head: String, layers: Layers, takes: Option<u32>) {
        self.beats.push(Beat {
            at,
            detail: false,
            attach: false,
            text: String::new(),
            parts: Some(Parts {
                head,
                layers,
                takes,
            }),
            stretch: None,
        });
    }

    fn camera(&self, w: &World, input: Input) -> Camera {
        Camera::of(w, self.o.seat, input, self.o.size.0, self.o.size.1)
    }

    fn at(&self, w: &World) -> u32 {
        w.frame.saturating_sub(self.first)
    }

    fn observe(&mut self, before: &World, inputs: [Input; MAX_PLAYERS], after: &World) {
        let seat = self.o.seat.min(MAX_PLAYERS - 1);
        let input = inputs[seat];
        let (b, a) = (&before.players[seat], &after.players[seat]);
        let t = self.at(after);
        let feet = screen::v3(a.pos);
        if !self.named {
            self.named = true;
            self.class = a.class;
            self.heaviest = moves::table(a.class)
                .iter()
                .map(|m| m.damage)
                .max()
                .unwrap_or(1)
                .max(1);
            self.introduce(before, input, self.at(before));
        }
        self.hits.frame(after, seat, self.heaviest);
        if after.course[seat].falls > before.course[seat].falls {
            let under = self.hooks.surroundings(before, seat).unwrap_or_default();
            self.facts.falls.push((t, under));
        }
        if self.o.help {
            self.note_help(b, a, input, after.frame);
        }

        let subs_b = subjects(before, seat);
        let subs_a = subjects(after, seat);
        let volumes: Vec<Volume> = [space::volume(b), space::volume(a)]
            .into_iter()
            .flatten()
            .collect();

        // ---- presses --------------------------------------------------
        let watched = Input::LEFT | Input::MIDDLE | Input::RIGHT | Input::MECHANIC;
        let fresh = input.bits & !self.prev_bits & watched;
        if fresh != 0 && self.press.is_none() {
            self.press = Some((t, fresh));
        }
        self.prev_bits = input.bits;

        // ---- moves ----------------------------------------------------
        let (pb, pa) = (phase(&b.action), phase(&a.action));
        let begins = match (pb, pa) {
            (_, Some((_, 2))) | (_, None) => false,
            (None, Some(_)) => true,
            (Some((kb, fb)), Some((ka, fa))) => kb != ka || (fb == 2 && fa != 2),
        };
        if begins && let Some((kind, _)) = pa {
            let still_out = pb.is_some_and(|(_, f)| f != 2);
            self.move_begins(t, kind, still_out, &subs_b, feet);
        } else if pa.is_none() && self.going.is_some() {
            self.move_ends(t);
        }
        // How near the volume came to each body that stands.
        if let Some(g) = self.going.as_mut() {
            for s in subs_b.iter().filter(|s| s.alive && s.role.is_some()) {
                for v in &volumes {
                    let gap = v.gap(s.mid());
                    if g.nearest.is_none_or(|(n, _)| gap < n) {
                        g.nearest = Some((gap, s.role.unwrap_or(0)));
                    }
                }
            }
        }

        // ---- blows ----------------------------------------------------
        let mut cues = sound::cue::Cues::default();
        sound::cue::cues(before, after, &mut cues);
        for sb in &subs_b {
            let Some(sa) = subs_a.iter().find(|s| s.key == sb.key) else {
                continue;
            };
            if sa.health < sb.health || (sb.alive && !sa.alive) {
                self.blow(t, sb, sa, &volumes, feet, input, before, after, &cues);
            }
        }
        self.flush_misses(t, false);

        // ---- a press that changed nothing -----------------------------
        if let Some((at, bits)) = self.press {
            let answered = self.going.as_ref().is_some_and(|g| g.pressed >= at)
                || self.pending.iter().any(|m| m.g.pressed >= at)
                || self.last_blow.is_some_and(|f| f >= at);
            if answered {
                self.press = None;
            } else if t >= at + PRESS_WAIT {
                self.press = None;
                if self.o.time {
                    let what = self.button_words(bits);
                    let now = doing_words(&a.action);
                    self.say(
                        at,
                        false,
                        format!(
                            "At {} they pressed {what} and nothing began: {PRESS_WAIT} frames later they were still {now}.",
                            secs(at)
                        ),
                    );
                }
            }
        }

        // ---- quiet stretches ------------------------------------------
        let next_gap = self
            .next
            .and_then(|i| subs_a.get(i))
            .map(Subject::mid)
            .map(|m| space::flat(m, feet));
        if !is_idle(input.bits, &a.action) {
            self.end_quiet();
        } else {
            let q = self.quiet.get_or_insert(Quiet {
                from: t,
                frames: 0,
                walked: 0.0,
                from_gap: next_gap,
                to_gap: next_gap,
                last: feet,
            });
            q.frames += 1;
            q.walked += space::flat(q.last, feet);
            q.last = feet;
            q.to_gap = next_gap;
        }

        // ---- the next target ------------------------------------------
        let now = next_of(&subs_a, feet);
        let key = now.map(|i| subs_a[i].key);
        let changed = key != self.next_key;
        self.next = now;
        self.next_key = key;
        if changed && let Some(i) = now {
            self.target_comes_up(t, &subs_a[i], after, input, feet);
            self.shown = None;
            self.settling = None;
            self.seen_since = {
                let cam = self.camera(after, input);
                self.clear_view(&cam, &subs_a[i], after, input).then_some(t)
            };
        }
        if let Some(i) = now
            && t % LOOK_EVERY == 0
        {
            self.glance(t, &subs_a[i], after, input);
        }

        // ---- a gate reached -------------------------------------------
        let gate = after.course[seat].reached;
        if gate > self.gates {
            self.gates = gate;
            if after.standing_course().is_none() {
                let mut l = Layers::default();
                if let Some(around) = self.around(after, false) {
                    l.landed.push(around);
                }
                if let Some(limit) = self.limit(after) {
                    l.world.push(limit);
                }
                self.say_layers(
                    t,
                    format!("At {} they reached gate {}", secs(t), gate),
                    l,
                    Some(after.frame),
                );
            }
        }

        // ---- the clock stopping ---------------------------------------
        let clock = after.standing_course().and_then(|s| s.time);
        if let Some(time) = clock
            && self.last_clock.is_none()
        {
            self.say(
                t,
                false,
                format!("The clock stopped at {} on the last target.", secs(time)),
            );
        }
        self.last_clock = clock;
    }

    /// What the game did for her this frame, from what the simulation keeps:
    /// the jump button's buffer (`Player::space_ago`,
    /// `tuning::jump_buffer`), the wall jump's (`Player::wall_press`) and a
    /// ledge caught (`Player::ledge`). The simulation counts nothing of coyote
    /// time or a nudge round a corner, so those are not here.
    fn note_help(
        &mut self,
        b: &sim::state::Player,
        a: &sim::state::Player,
        input: Input,
        frame: u32,
    ) {
        let jumped = b.grounded && !a.grounded && a.vel.y.raw() > 0;
        // A jump that is spent resets `space_ago` to its top, so the press
        // is read off the frame before: a press still waiting there, and
        // the jump leaving now, is a press the buffer kept.
        let early = u32::from(b.space_ago) + 1;
        if jumped
            && input.has(Input::SPACE)
            && b.space_ago < u8::MAX
            && early <= sim::tuning::jump_buffer()
        {
            self.help_counts[0] += 1;
            self.help_log.push((
                frame,
                0,
                early,
                format!(
                    "the jump buffer fired a press made {early} frame{} before she could jump",
                    if early == 1 { "" } else { "s" }
                ),
            ));
        }
        if b.wall_press > 0 && a.wall_jumps > b.wall_jumps {
            self.help_counts[1] += 1;
            self.help_log.push((
                frame,
                1,
                u32::from(b.wall_press),
                format!(
                    "the wall-jump buffer kept her press for the wall ({} of {} frames left)",
                    b.wall_press,
                    sim::tuning::wall_jump_buffer()
                ),
            ));
        }
        if !b.ledge.is_some() && a.ledge.is_some() {
            self.help_counts[2] += 1;
            self.help_log
                .push((frame, 2, 0, "the game caught a ledge for her".to_string()));
        }
    }

    fn button_words(&self, bits: u16) -> String {
        let mut names = Vec::new();
        for (bit, i) in [(Input::LEFT, 0), (Input::MIDDLE, 1), (Input::RIGHT, 2)] {
            if bits & bit != 0 {
                let n = moves::clicks(self.class).get(i).map_or("", |c| c.name);
                names.push(format!(
                    "the {} button ({})",
                    ["left", "middle", "right"][i],
                    n
                ));
            }
        }
        if bits & Input::MECHANIC != 0 {
            names.push("the class key".to_string());
        }
        names.join(" and ")
    }

    fn introduce(&mut self, w: &World, input: Input, at: u32) {
        let class = self.class;
        let mut text = format!("One {}", class.name());
        if let Some(s) = w.standing_course() {
            text += &format!(
                " ran the {} course (course {} of {}, {} targets). ",
                s.course.slug,
                s.number + 1,
                sim::targetcourses::COURSES.len(),
                s.course.targets.len()
            );
        } else {
            text += &format!(" played from frame {}. ", w.frame);
        }
        text += &if self.o.detail {
            format!("It was {}. ", self.run_by.words())
        } else {
            format!("It was {}. ", self.run_by.short())
        };
        text += &format!(
            "The screen is {} by {} pixels, from seat {}'s own camera.",
            self.o.size.0,
            self.o.size.1,
            self.o.seat + 1
        );
        if let Some(s) = self.around(w, true) {
            text += &format!(" {s}");
        }
        self.say(at, false, text);
        if self.o.detail && self.o.screen {
            let hint = self.camera(w, input).hint_bar();
            self.say(
                at,
                true,
                format!(
                    "The hint bar fills {:.0} to {:.0} px across and {:.0} to {:.0} px down.",
                    hint.x0, hint.x1, hint.y0, hint.y1
                ),
            );
        }
        if self.o.detail {
            for s in subjects(w, self.o.seat).iter().filter(|s| s.role.is_some()) {
                self.say(
                    at,
                    true,
                    format!(
                        "{} stands {} up, {} wide and {} tall, in wave {}.",
                        s.label(),
                        metres(s.lo[1]),
                        metres(s.width()),
                        metres(s.height()),
                        s.wave + 1
                    ),
                );
            }
        }
    }

    /// What is under and around her, told when it is new (and always in
    /// `--detail`). Short, it is the first clause only -- on the floor, in
    /// the air, over a pit -- and only when that changes.
    fn around(&mut self, w: &World, whole: bool) -> Option<String> {
        let s = self.hooks.surroundings(w, self.o.seat)?;
        if whole {
            self.last_around = Some(kind_of_place(&s));
            return Some(s);
        }
        if self.o.detail {
            return Some(lower_first(s.trim_end_matches('.')));
        }
        let first = s.split("; ").next().unwrap_or("").trim_end_matches('.');
        // The place, with the metres left to `--detail`.
        let first = first.split([',', ':']).next().unwrap_or(first);
        let kind = kind_of_place(first);
        if self.last_around.as_deref() == Some(kind.as_str()) {
            return None;
        }
        self.last_around = Some(kind);
        Some(lower_first(first))
    }

    /// How long she could stand still here, told when it is new.
    fn limit(&mut self, w: &World) -> Option<String> {
        if !self.o.safety {
            return None;
        }
        let s = crate::safety::limit(w, self.o.seat, &mut self.probes, self.o.detail)?;
        // Nothing forcing her is the ordinary case: not told but in detail.
        if !self.o.detail && s.starts_with("no limit") {
            return None;
        }
        if !self.o.detail && self.last_limit.as_deref() == Some(s.as_str()) {
            return None;
        }
        self.last_limit = Some(s.clone());
        Some(s)
    }

    /// The sentence for a target that has just become the next one: what is
    /// to be done (the verbs), where it stands and how it is framed (the
    /// picture), and what it asks (the world's demand).
    fn target_comes_up(&mut self, t: u32, s: &Subject, w: &World, input: Input, feet: [f32; 3]) {
        let mark = w.standing_course().and_then(|n| {
            let tg = n.course.targets.get(s.role?)?;
            Some(asks(self.class, tg.asks(s.health as i16)))
        });
        let mut l = Layers::default();
        if let Some(m) = &mark
            && self.o.detail
        {
            l.verbs.push(format!("to be broken with {m}"));
        }
        if let Some(around) = self.around(w, false) {
            l.landed.push(around);
        }
        if self.o.space {
            let up = space::above(feet, s.mid()[1]) - screen::FIGHTER_HEIGHT * 0.5;
            if self.o.detail {
                l.landed.push(format!(
                    "{} away along the floor, {} wide and {} tall, its middle {} {} the fighter's chest",
                    metres(space::flat(s.mid(), feet)),
                    metres(s.width()),
                    metres(s.height()),
                    metres(up.abs()),
                    if up >= 0.0 { "above" } else { "below" }
                ));
            }
        }
        if self.o.screen {
            let cam = self.camera(w, input);
            let seen = cam.of_box(s.lo, s.hi);
            if let (Some(role), false) = (s.role, matches!(seen.place, Place::Behind)) {
                self.facts.next_px.push((role + 1, seen.across.round()));
            }
            let words = self.screen_words(&cam, s, w, input);
            if !words.is_empty() {
                l.screen.push(words);
            }
        }
        if let Some(limit) = self.limit(w) {
            l.world.push(limit);
        }
        // Told on the line of the blow that broke the one before it.
        let joined = !self.o.detail && self.last_blow.is_some_and(|b| t >= b && t - b <= TICK_HZ);
        let mut head = if joined {
            format!("Next: {}", s.label())
        } else if self.o.detail {
            format!("At {} the next target was {}", secs(t), s.label())
        } else {
            format!("At {} next: {}", secs(t), s.label())
        };
        if let Some(m) = &mark
            && !self.o.detail
        {
            head += &format!(", which needs {m}");
        }
        self.say_layers(t, head, l, None);
        if joined && let Some(b) = self.beats.last_mut() {
            b.attach = true;
        }
    }

    /// Where a target sits on the screen, as clauses.
    fn screen_words(&mut self, cam: &Camera, s: &Subject, w: &World, input: Input) -> String {
        let p = cam.of_box(s.lo, s.hi);
        if !self.o.detail {
            return self.odd_screen(cam, s, w, input);
        }
        let mut out = match (p.place, p.share) {
            (Place::Behind, _) => "it was behind the camera".to_string(),
            (Place::Off(e), _) => format!(
                "it was off the screen, {} ({} px across)",
                e.word(),
                p.across.round()
            ),
            (_, Some([x, y])) if self.o.detail => format!(
                "it sat {} across and {} down the screen, {} px across",
                pct(x),
                pct(y),
                p.across.round()
            ),
            (_, Some([x, y])) => format!(
                "it sat {} across and {} down, {} px wide",
                pct(x),
                pct(y),
                p.across.round()
            ),
            _ => "it was not on the screen".to_string(),
        };
        if let Some(size) = p.size_word(cam.h as f32, self.o.speck_px) {
            if self.o.detail {
                out += &format!(
                    " ({}: {:.1} % of the screen's height)",
                    size.word(),
                    p.across / cam.h as f32 * 100.0
                );
            } else {
                out += &format!(" ({})", size.word());
            }
        }
        if let Some(r) = p.rect
            && p.seen()
        {
            let hint = cam.hint_bar();
            if hint.overlaps(&r) {
                out += &format!("; the hint bar covers {} of it", pct(r.covered_by(&hint)));
            }
            if let Some(own) = cam.own
                && own.overlaps(&r)
            {
                out += &format!(
                    "; the fighter's own body covers {} of it",
                    pct(r.covered_by(&own))
                );
            }
            if !screen::in_view(w, self.o.seat, input, screen::fx3(s.mid())) {
                out += "; something solid stood between the fighter and it";
            }
        }
        out
    }

    /// **What was unusual about how a target looked** (`bands`): off the
    /// screen or behind the camera, off-centre, a speck or small, mostly
    /// under the hint bar or her own body, or hidden behind something solid.
    /// Nothing at all of an ordinary target. Empty when there is nothing.
    fn odd_screen(&mut self, cam: &Camera, s: &Subject, w: &World, input: Input) -> String {
        let p = cam.of_box(s.lo, s.hi);
        let mut out: Vec<String> = Vec::new();
        match (p.place, p.share) {
            (Place::Behind, _) => out.push("it was behind the camera".to_string()),
            (Place::Off(e), _) => out.push(format!(
                "it was off the screen, {} ({} px across)",
                e.word(),
                p.across.round()
            )),
            (_, Some([x, _])) if bands::off_centre(x) => {
                out.push(format!("it sat {} across, far from the middle", pct(x)))
            }
            _ => {}
        }
        if !matches!(p.place, Place::Behind)
            && let Some(size) = p.size_word(cam.h as f32, self.o.speck_px)
        {
            out.push(format!(
                "it was {} px wide ({})",
                p.across.round(),
                size.word()
            ));
            self.note_small(s);
        }
        if let Some(r) = p.rect
            && p.seen()
        {
            let hint = cam.hint_bar();
            if hint.overlaps(&r) && r.covered_by(&hint) > bands::COVERED {
                out.push(format!(
                    "the hint bar covers {} of it",
                    pct(r.covered_by(&hint))
                ));
            }
            if let Some(own) = cam.own
                && own.overlaps(&r)
                && r.covered_by(&own) > bands::COVERED
            {
                out.push(format!(
                    "the fighter's own body covers {} of it",
                    pct(r.covered_by(&own))
                ));
            }
            if !screen::in_view(w, self.o.seat, input, screen::fx3(s.mid())) {
                out.push("something solid stood between the fighter and it".to_string());
            }
        }
        out.join("; ")
    }

    /// The account calls this target a speck or small.
    fn note_small(&mut self, s: &Subject) {
        if let Some(role) = s.role
            && !self.facts.small.contains(&(role + 1))
        {
            self.facts.small.push(role + 1);
        }
    }

    /// Is the target on the screen and clear of anything solid?
    fn clear_view(&self, cam: &Camera, s: &Subject, w: &World, input: Input) -> bool {
        let p = cam.of_box(s.lo, s.hi);
        p.seen() && screen::in_view(w, self.o.seat, input, screen::fx3(s.mid()))
    }

    /// Every few frames: did the next target come onto the screen or leave it?
    fn glance(&mut self, t: u32, s: &Subject, w: &World, input: Input) {
        if !self.o.screen && !self.o.plan {
            return;
        }
        let cam = self.camera(w, input);
        let p = cam.of_box(s.lo, s.hi);
        let seen = self.clear_view(&cam, s, w, input);
        // For the plan: since when has it been in clear view?
        match (seen, self.seen_since) {
            (true, None) => self.seen_since = Some(t),
            (false, Some(_)) => self.seen_since = None,
            _ => {}
        }
        if !self.o.screen {
            return;
        }
        let words = match (p.place, seen) {
            (_, true) if !self.o.detail => {
                let mut words = format!("{} came onto the screen", s.label());
                if let Some([x, _]) = p.share
                    && bands::off_centre(x)
                {
                    words += &format!(", {} across, far from the middle", pct(x));
                }
                if let Some(size) = p.size_word(cam.h as f32, self.o.speck_px) {
                    words += &format!(", {} px wide ({})", p.across.round(), size.word());
                }
                words
            }
            (_, true) => format!(
                "{} came onto the screen, {} across and {} down, {} px across",
                s.label(),
                pct(p.share.map_or(0.0, |v| v[0])),
                pct(p.share.map_or(0.0, |v| v[1])),
                p.across.round()
            ),
            (Place::Off(e), _) => format!("{} went off the screen, {}", s.label(), e.word()),
            (Place::Behind, _) => format!("{} went behind the camera", s.label()),
            _ => format!("{} went out of sight behind something", s.label()),
        };
        let need = if self.o.detail { 1 } else { STEADY };
        match (&mut self.settling, self.shown) {
            (_, Some(now)) if now == seen => self.settling = None,
            (Some((state, _, count, _)), _) if *state == seen => *count += 1,
            _ => self.settling = Some((seen, t, 1, words)),
        }
        if let Some((state, since, count, text)) = self.settling.clone()
            && count >= need
        {
            let first = self.shown.is_none();
            self.shown = Some(state);
            self.settling = None;
            // The first look is told with the target; only a change after it.
            if !first {
                // The size word is the one told with it, from the same look.
                if state && (text.ends_with("(a speck)") || text.ends_with("(small)")) {
                    self.note_small(s);
                }
                self.say(since, false, format!("At {} {}.", secs(since), text));
            }
        }
    }

    fn move_begins(&mut self, t: u32, kind: u8, still_out: bool, subs: &[Subject], feet: [f32; 3]) {
        let class = self.class;
        let m = moves::get(class, kind);
        if let Some(prev) = self.going.take() {
            // A second move begun while the first still had its hit to land.
            if self.o.time && still_out && !prev.landed && moves::get(class, prev.kind).strikes() {
                let first = moves::get(class, prev.kind);
                self.say(
                    t,
                    false,
                    format!(
                        "At {} they began {} while {} (begun at {}) had not landed: two moves thrown where one was still out.",
                        secs(t),
                        m.name,
                        first.name,
                        secs(prev.began)
                    ),
                );
            }
            self.close(prev, t);
        }
        let pressed = self.press.map_or(t, |(at, _)| at);
        self.going = Some(Going {
            kind,
            pressed,
            began: t,
            landed: false,
            nearest: None,
        });
        if self.o.detail {
            let mut text = format!("At {} they began {}", secs(t), m.name);
            if !m.strikes() {
                text += " (a move with no volume: movement)";
            }
            if self.o.time {
                let all = (m.startup + m.active + m.recovery) as u32;
                text += &format!(
                    ": {} frames of startup, {} active, {} of recovery ({} committed in all, {} from the press)",
                    m.startup,
                    m.active,
                    m.recovery,
                    sec(all),
                    sec(t.saturating_sub(pressed))
                );
            }
            if self.o.space && m.strikes() {
                text += &format!(
                    "; its reach is {} and its volume {} thick",
                    metres(m.reach.to_f32_for_render()),
                    metres(m.radius.to_f32_for_render() * 2.0)
                );
                if let Some(i) = self.next.and_then(|i| subs.get(i)) {
                    text += &format!(
                        ", with {} {} away",
                        i.label(),
                        metres(space::flat(i.mid(), feet))
                    );
                }
            }
            text.push('.');
            self.say(t, true, text);
        }
    }

    fn move_ends(&mut self, t: u32) {
        if let Some(g) = self.going.take() {
            self.close(g, t);
        }
    }

    /// A move is over: if it struck nothing yet, its effect may still be in
    /// the air, so it waits out [`GRACE`] before it is called a miss.
    fn close(&mut self, g: Going, t: u32) {
        if !g.landed && moves::get(self.class, g.kind).strikes() {
            self.pending.push(Missed { g, ended: t });
        }
    }

    /// Tell the misses whose grace has run out (all of them, at the end).
    fn flush_misses(&mut self, t: u32, all: bool) {
        let (old, keep): (Vec<Missed>, Vec<Missed>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|m| all || t.saturating_sub(m.ended) > GRACE);
        self.pending = keep;
        for m in old {
            self.miss(&m);
        }
    }

    fn miss(&mut self, miss: &Missed) {
        let g = &miss.g;
        self.misses += 1;
        let m = moves::get(self.class, g.kind);
        self.facts.misses.push((g.began, m.name.to_string()));
        let mut l = Layers::default();
        // ---- the verbs ------------------------------------------------
        if self.o.detail
            && let Some(v) = self.hooks.verb(self.class, g.kind, m.name)
        {
            l.verbs.push(format!("the sheet says of it: {v}"));
        }
        if self.o.time {
            if self.o.detail {
                l.verbs.push(format!(
                    "it held the fighter {} from the press to the end of its recovery",
                    sec(miss.ended.saturating_sub(g.pressed))
                ));
            }
            // The same move missing twice running.
            if let Some((kind, was)) = self.last_miss
                && kind == g.kind
            {
                l.verbs.push(format!(
                    "the second {} in a row to miss (the first came within {})",
                    m.name,
                    metres(was.max(0.0))
                ));
            }
        }
        // ---- the picture ----------------------------------------------
        if self.o.space
            && let Some((gap, role)) = g.nearest
        {
            l.landed.push(if self.o.detail {
                format!(
                    "its volume came no nearer than {} to the middle of target {} (reach {}, radius {})",
                    metres(gap.max(0.0)),
                    role + 1,
                    metres(m.reach.to_f32_for_render()),
                    metres(m.radius.to_f32_for_render())
                )
            } else {
                format!(
                    "its volume came no nearer than {} to the middle of target {}",
                    metres(gap.max(0.0)),
                    role + 1
                )
            });
        }
        self.last_miss = Some((g.kind, g.nearest.map_or(0.0, |n| n.0)));
        // A miss soon after a blow is told as what came next.
        let after_blow = self
            .blow_log
            .iter()
            .rev()
            .find(|b| **b <= g.began)
            .copied()
            .filter(|b| g.began - b <= TICK_HZ && !self.o.detail);
        let head = match after_blow {
            Some(b) if g.began - b <= TICK_HZ / 2 => format!(
                "A moment later, at {}, the {} struck nothing",
                secs(g.began),
                m.name
            ),
            Some(_) => format!("Then, at {}, the {} struck nothing", secs(g.began), m.name),
            None => format!("At {} the {} struck nothing", secs(g.began), m.name),
        };
        self.say_layers(g.began, head, l, Some(self.first + miss.ended));
    }

    #[allow(clippy::too_many_arguments)]
    fn blow(
        &mut self,
        t: u32,
        sb: &Subject,
        sa: &Subject,
        volumes: &[Volume],
        feet: [f32; 3],
        input: Input,
        before: &World,
        after: &World,
        cues: &sound::cue::Cues,
    ) {
        self.blows += 1;
        let same_frame = self.last_blow == Some(t);
        let prev_blow = self.last_blow;
        self.last_blow = Some(t);
        self.blow_log.push(t);
        let struck_before = self.last_struck.replace(sb.key);
        let class = self.class;
        let seat = self.o.seat.min(MAX_PLAYERS - 1);
        let detail = self.o.detail;
        // Whose blow: the move out now, or one whose effect is in the air.
        let (by, thrown) = if let Some(g) = self.going.as_mut() {
            g.landed = true;
            (Some(g.clone()), false)
        } else if let Some(i) = self
            .pending
            .iter()
            .rposition(|m| t.saturating_sub(m.ended) <= GRACE)
        {
            (Some(self.pending.remove(i).g), true)
        } else {
            (None, false)
        };
        let m = by.as_ref().map(|g| moves::get(class, g.kind));
        let mut l = Layers::default();

        // ---- the verbs: the story is put in front of these at the end ---
        if detail
            && let (Some(g), Some(m)) = (&by, &m)
            && let Some(v) = self.hooks.verb(class, g.kind, m.name)
        {
            l.verbs.push(format!("the sheet says of it: {v}"));
        }
        if detail
            && self.o.time
            && let Some(g) = &by
            && !thrown
        {
            let mv = moves::get(class, g.kind);
            l.verbs.push(format!(
                "{} after the press, where the table has {} frames of startup",
                sec(t.saturating_sub(g.pressed)),
                mv.startup
            ));
        }

        // ---- the picture ----------------------------------------------
        if let Some(around) = self.around(after, false) {
            l.landed.push(around);
        }
        // Where the blow ended against what it struck: always told, with a
        // plain flag when it was struck from outside its own volume.
        let mid = sb.mid();
        let half = sb.width() * 0.5;
        let chest_at = [feet[0], feet[1] + screen::FIGHTER_HEIGHT * 0.5, feet[2]];
        let near = volumes.iter().min_by(|a, b| {
            a.gap(mid)
                .partial_cmp(&b.gap(mid))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let reach = m.as_ref().map(|m| m.reach.to_f32_for_render());
        // The point on the fighter the weapon's tip is measured from on the
        // screen: the tip of the volume, or her hand where there is none.
        let mut tip: (Option<[f32; 3]>, &str) = (None, "");
        let mut gap_words: String;
        let mut flag: Option<String> = None;
        // What fell short, for the plain sentence: (what ended, how far).
        let mut short: Option<(String, f32)> = None;
        // Told without `--detail` only when it is unusual: a flagged gap, or
        // no known cause for the blow.
        let mut odd_gap = false;
        match (near, thrown, &by) {
            (Some(v), false, _) => {
                let gap = v.gap(mid);
                gap_words = format!(
                    "the volume ended {} {} the middle of it",
                    metres(gap.abs()),
                    if gap < 0.0 { "inside" } else { "short of" },
                );
                if detail {
                    gap_words += &format!(
                        ", its tip {} from the fighter",
                        metres(space::distance(v.tip(feet), feet))
                    );
                    if let Some(m) = &m {
                        gap_words += &format!(
                            " (reach {}, radius {})",
                            metres(m.reach.to_f32_for_render()),
                            metres(v.radius)
                        );
                    }
                }
                if gap > half + bands::OUTSIDE_SLACK {
                    flag = Some(format!(
                        "struck from {} outside its volume",
                        metres(gap - half)
                    ));
                    short = Some(("volume ended".to_string(), gap - half));
                }
                tip = (Some(v.tip(feet)), "the weapon's tip");
            }
            (None, false, Some(_)) => {
                let d = space::distance(chest_at, mid);
                gap_words = format!(
                    "the move has no volume: the middle of the target was {} from the fighter",
                    metres(d)
                );
                if let Some(r) = reach.filter(|r| *r > 0.0)
                    && d - half > r + bands::OUTSIDE_SLACK
                {
                    flag = Some(format!(
                        "struck from {} outside its reach of {}",
                        metres(d - half - r),
                        metres(r)
                    ));
                    short = Some((format!("reach of {} ended", metres(r)), d - half - r));
                }
                tip = (Some(chest_at), "the fighter's hand");
            }
            (_, true, Some(g)) => {
                // Thrown earlier: the volume that did it is gone, so the
                // nearest it came while it was out is told, or the reason.
                gap_words = match g.nearest {
                    Some((gap, role)) if Some(role) == sb.role => format!(
                        "what it threw has no volume out now; while it was out its volume came no nearer than {} to the middle of it",
                        metres(gap.max(0.0))
                    ),
                    _ => format!(
                        "what it threw has no volume out now and none was measured near this target, so there is no gap to tell (its middle was {} from the fighter)",
                        metres(space::distance(chest_at, mid))
                    ),
                };
                if let Some((gap, role)) = g.nearest
                    && Some(role) == sb.role
                    && gap > half + bands::OUTSIDE_SLACK
                {
                    flag = Some(format!(
                        "struck from {} outside the volume it threw",
                        metres(gap - half)
                    ));
                    short = Some(("volume came".to_string(), gap - half));
                }
            }
            _ => {
                gap_words = format!(
                    "no move of hers is known to have thrown it, so there is no volume to measure against: the target's middle was {} from the fighter",
                    metres(space::distance(chest_at, mid))
                );
                odd_gap = true;
            }
        }
        if let (Some(role), false) = (sb.role, sa.alive) {
            self.facts.breaks.push(Break {
                target: role + 1,
                by: m
                    .as_ref()
                    .filter(|_| flag.is_none())
                    .map(|m| m.name.to_string()),
                effect: breaker(before, after, seat, sb).map(|(n, _)| n),
                same_frame,
                told_effect: false,
            });
        }
        // A simultaneous move is not proof of contact. Keep the observed
        // damage and the measured gap, without crediting a move that fell short.
        let uncertain = sb.role.is_some() && (flag.is_some() || m.is_none());
        // Several targets struck by one blow are one blow: the rest say so,
        // and say only what differs.
        let mut tail = String::new();
        match (&m, &by) {
            _ if same_frame && !detail => {}
            (Some(m), _) if uncertain && thrown => tail += &format!(" after the {}", m.name),
            (Some(m), _) if uncertain => tail += &format!(" during the {}", m.name),
            _ if uncertain => {}
            (Some(m), Some(g)) if thrown => {
                tail += &format!(
                    " with what the {} threw, {} after it began",
                    m.name,
                    sec(t.saturating_sub(g.began))
                )
            }
            (Some(m), _) => tail += &format!(" with the {}", m.name),
            _ => tail += " with something thrown earlier",
        }
        // A target that broke from outside the move is said so plainly in the
        // lead, with the gap and the cause (the default form only).
        let lead_cut = !detail && flag.is_some() && sb.role.is_some() && !sa.alive;
        if let Some(f) = flag.as_ref()
            && !lead_cut
        {
            gap_words += &format!(", {f}");
        }
        let mut lead_sentence: Option<String> = None;
        if lead_cut && let Some((what, gap)) = &short {
            let br = breaker(before, after, seat, sb);
            if br.is_some()
                && let Some(b) = self.facts.breaks.last_mut()
            {
                b.told_effect = true;
            }
            let mover = match (&m, thrown) {
                (Some(m), true) => format!("what the {} threw", m.name),
                (Some(m), false) => format!("the {}", m.name),
                _ => "the move".to_string(),
            };
            let cause = |joiner: &str| match &br {
                Some((name, r)) => format!(
                    "{joiner} the {name}, whose volume reached {}, broke it",
                    metres(*r)
                ),
                None => " (the simulation does not say what broke it)".to_string(),
            };
            lead_sentence = Some(if same_frame {
                format!(
                    "In the same frame, {} broke too, though {mover}'s own {what} {} short{}",
                    sb.label(),
                    metres(*gap),
                    cause(", and")
                )
            } else {
                format!(
                    "{} broke though {mover} did not reach it: its {what} {} short{}",
                    sb.label(),
                    metres(*gap),
                    cause(", and")
                )
            });
        }
        // A move with no volume, or a blow from outside it, is not the whole
        // story where something it put out reached the target: told in one
        // clause from the world's own effects, or said plainly that nothing
        // public accounts for it.
        if let (Some(role), false, Some(_)) = (sb.role, sa.alive, &flag) {
            self.facts.outside.push(role + 1);
        }
        odd_gap |= flag.is_some();
        if sb.role.is_some()
            && !sa.alive
            && !lead_cut
            && (flag.is_some() || (detail && near.is_none() && !thrown))
        {
            gap_words += &match breaker(before, after, seat, sb) {
                Some((name, r)) => {
                    if let Some(b) = self.facts.breaks.last_mut() {
                        b.told_effect = true;
                    }
                    format!(", broke by the {name}, whose volume reached {}", metres(r))
                }
                None => ", the simulation does not say what broke it".to_string(),
            };
        }
        if self.o.space {
            if detail {
                let flat = space::flat(mid, feet);
                let up = mid[1] - feet[1] - screen::FIGHTER_HEIGHT * 0.5;
                gap_words += &format!(
                    "; the target was {} away along the floor and {} tall against the fighter's {}, its middle {} {} the chest",
                    metres(flat),
                    metres(sb.height()),
                    metres(screen::FIGHTER_HEIGHT),
                    metres(up.abs()),
                    if up >= 0.0 { "above" } else { "below" }
                );
            }
            if (detail || odd_gap) && !lead_cut {
                l.landed.push(gap_words);
            }
        }
        if let Some(sentence) = lead_sentence.as_ref()
            && !same_frame
        {
            l.lead.push(sentence.clone());
        }
        let number = self.hits.numbers(0.0).filter(|n| n.slot == sb.key).last();
        let cam = (self.o.screen || number.is_some()).then(|| self.camera(after, input));
        if self.o.screen
            && let Some(cam) = &cam
        {
            let p = cam.of_box(sb.lo, sb.hi);
            let mut s = match (p.place, p.share) {
                (Place::Behind, _) => "the target was behind the camera".to_string(),
                (Place::Off(e), _) => format!("the target was off the screen, {}", e.word()),
                (_, Some([x, y])) if detail => format!(
                    "on the screen the target sat {} across and {} down, {} px across",
                    pct(x),
                    pct(y),
                    p.across.round()
                ),
                (_, Some([x, _])) if !detail => {
                    // Only what is unusual: off-centre.
                    if bands::off_centre(x) {
                        format!("it sat {} across, far from the middle", pct(x))
                    } else {
                        String::new()
                    }
                }
                _ => String::new(),
            };
            if let Some(size) = p.size_word(cam.h as f32, self.o.speck_px) {
                if detail {
                    s += &format!(" ({})", size.word());
                } else {
                    if !s.is_empty() {
                        s += ", ";
                    }
                    s += &format!("it was {} px wide ({})", p.across.round(), size.word());
                    self.note_small(sb);
                }
            }
            if !s.is_empty() {
                l.screen.push(s);
            }
            // How far the weapon's tip (or her hand) was from the target's
            // middle on the screen, flagged over a quarter of its width.
            if let (Some(at), Some(m2)) = (tip.0, cam.project(mid))
                && let Some(t2) = cam.project(at)
            {
                let px = ((t2.0 - m2.0).powi(2) + (t2.1 - m2.1).powi(2)).sqrt();
                let mut words = format!(
                    "{} was {} px from its middle on the screen",
                    tip.1,
                    px.round()
                );
                let off = px > cam.w as f32 * bands::TIP_OFF;
                if off {
                    words += " (over a quarter of the screen's width)";
                }
                if detail || off {
                    l.screen.push(words);
                }
            }
            if detail && let Some(n) = &number {
                l.screen.push(self.number_words(cam, sb, n, detail));
            }
        }
        // What was on the screen, and for how long, before the verb fired.
        if self.o.plan
            && self.o.screen
            && let Some(g) = &by
            && self.next_key == Some(sb.key)
            && (detail || struck_before != Some(sb.key))
        {
            let words = match self.seen_since {
                Some(since) if since <= g.pressed => {
                    let n = g.pressed - since;
                    if detail {
                        format!(
                            "it had been on the screen and clear for {} ({n} frames) before the first press",
                            sec(n)
                        )
                    } else if n < bands::SEEN_TOO_LITTLE {
                        format!("it was in clear view for only {} before the press", sec(n))
                    } else {
                        String::new()
                    }
                }
                Some(since) => format!(
                    "not in clear view until {} after the press",
                    sec(since - g.pressed)
                ),
                None => "not in clear view at any look before the press".to_string(),
            };
            if !words.is_empty() {
                l.screen.push(words);
            }
        }

        // ---- the world ------------------------------------------------
        if self.o.world {
            if detail && let Some(n) = &number {
                l.world.push(format!(
                    "a {}{} came up",
                    n.amount,
                    if n.special { "!" } else { "" }
                ));
            }
            let (fb, fa) = (before.players[seat].frozen, after.players[seat].frozen);
            if detail && (fa > fb || fa > 0) {
                let hs = m.as_ref().map(|m| m.hitstop);
                l.world.push(format!(
                    "both bodies froze for {} frames{}",
                    fa,
                    hs.map_or(String::new(), |h| if detail {
                        format!(" (the move's impact freeze is {h})")
                    } else {
                        String::new()
                    })
                ));
            }
            if let Some(words) = impact_words(cues, detail) {
                // The same sound as the last blow's is told once, and the
                // short form tells the sound of the blow that finishes a
                // target (or lands on a body that is not one).
                if detail {
                    l.world.push(format!("it sounded like {words}"));
                }
                self.last_cue = Some(words);
            }
            let said = if sb.role.is_some() {
                if !sa.alive && lead_cut {
                    // Said in the lead already.
                    String::new()
                } else if !sa.alive {
                    format!("{} broke", sb.label())
                } else {
                    format!(
                        "{} had {} blow{} left",
                        sb.label(),
                        sa.health,
                        if sa.health == 1 { "" } else { "s" }
                    )
                }
            } else if !sa.alive {
                format!("{} went down", sb.label())
            } else {
                format!(
                    "{} lost {} health and had {} left",
                    sb.label(),
                    sb.health - sa.health,
                    sa.health
                )
            };
            if !said.is_empty() {
                l.world.push(said);
            }
            // The time left on the section's clock is told when the target
            // broke; a countdown on every blow is not news.
            if (detail || !sa.alive || sb.role.is_none())
                && let Some(limit) = self.limit(after)
            {
                l.world.push(limit);
            }
        }
        // The sentence opens on what the player would notice: a blow that
        // landed outside its volume leads with the gap; one close behind
        // another is "a moment later" or "then"; one after a long gap says
        // how long. Each is read off the facts, none is chosen.
        let opener = if let (true, Some(sentence)) = (same_frame, lead_sentence.as_ref()) {
            sentence.clone()
        } else if same_frame && !detail {
            format!("In the same frame, {} too", sb.label())
        } else {
            let strike = if uncertain {
                format!("{} took damage", sb.label())
            } else {
                format!("they struck {}", sb.label())
            };
            let since = prev_blow.map(|p| t.saturating_sub(p));
            match (&flag, since) {
                (_, Some(d)) if !detail && d <= TICK_HZ / 2 => {
                    format!("A moment later, at {}, {strike}", secs(t))
                }
                (_, Some(d)) if !detail && d <= 2 * TICK_HZ => {
                    format!("Then, at {}, {strike}", secs(t))
                }
                (_, Some(d)) if !detail && d >= 4 * TICK_HZ => {
                    format!(
                        "After {} with no blow landed, at {} {strike}",
                        secs(d),
                        secs(t)
                    )
                }
                _ => format!("At {} {strike}", secs(t)),
            }
        };
        let head = format!("{opener}{tail}");
        self.say_layers(t, head, l, Some(after.frame));
    }

    /// Where the number started, how far it rises and what it lies under.
    fn number_words(
        &self,
        cam: &Camera,
        s: &Subject,
        n: &view::hits::Drawn,
        detail: bool,
    ) -> String {
        let k = cam.k();
        let at = n.at;
        let (Some(p), Some(q)) = (cam.project(at), cam.project([at[0], at[1] + 1.0, at[2]])) else {
            return "the number's start was behind the camera".to_string();
        };
        let metre = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt() / k;
        let rise = n.rise(metre);
        let top = view::hits::THROW / view::hits::GRAVITY;
        let up = view::hits::THROW * top - 0.5 * view::hits::GRAVITY * top * top;
        let hop = [view::hits::DRIFT * top / view::hits::LIFE as f32, up];
        let low = p.1.max((rise + 70.0) * k);
        let peak = [p.0 + hop[0] * rise * k, low - hop[1] * rise * k];
        let tall = n.size(metre) * k;
        let figures = digits(n.amount) + n.special as usize;
        let rect = screen::number_rect(peak, tall, figures);
        let mut out = if detail {
            format!(
                "the {} rose {} px, from {} across and {} down to a peak {} across and {} down, {} px tall",
                n.amount,
                (hop[1] * rise).round(),
                pct(p.0 / cam.w as f32),
                pct(p.1 / cam.h as f32),
                pct(peak[0] / cam.w as f32),
                pct(peak[1] / cam.h as f32),
                tall.round()
            )
        } else {
            format!(
                "the {} rose {} px, {} px tall",
                n.amount,
                (hop[1] * rise).round(),
                tall.round()
            )
        };
        if let Some(r) = cam.of_box(s.lo, s.hi).rect {
            let above = r.y0 - rect.y1;
            out += &format!(
                ", {} px {} the target's top",
                above.abs().round(),
                if above >= 0.0 { "above" } else { "inside" }
            );
        }
        if rect.y0 < 0.0 {
            out += ", running off the top of the screen";
        }
        if cam.hint_bar().overlaps(&rect) {
            out += ", lying over the hint bar";
        }
        if let Some(own) = cam.own
            && own.overlaps(&rect)
        {
            out += ", lying over the fighter's own body";
        }
        out
    }

    fn end_quiet(&mut self) {
        let Some(q) = self.quiet.take() else {
            return;
        };
        let walking = q.walked >= 0.3;
        if !walking {
            self.stood += q.frames;
        }
        let need = if self.o.detail { PAUSE_DETAIL } else { PAUSE };
        if q.frames < need || !self.o.time {
            return;
        }
        let mut text = if walking && self.o.detail {
            format!("They then walked {} ({})", secs(q.frames), metres(q.walked))
        } else if walking {
            format!("They then walked {}", secs(q.frames))
        } else {
            format!("They then stood {}", secs(q.frames))
        };
        if self.o.space
            && self.o.detail
            && let (Some(a), Some(b)) = (q.from_gap, q.to_gap)
            && (a - b).abs() >= 0.3
        {
            text += &format!(
                ", {} the next target from {} to {}",
                if b < a {
                    "closing on"
                } else {
                    "falling back from"
                },
                metres(a),
                metres(b)
            );
        }
        // Walking or standing is nothing happening; said so in detail only.
        text += if self.o.detail {
            ", with nothing happening."
        } else {
            "."
        };
        let gaps = match (q.from_gap, q.to_gap) {
            (Some(a), Some(b)) if (a - b).abs() >= 0.3 => Some((a, b)),
            _ => None,
        };
        self.beats.push(Beat {
            at: q.from,
            detail: q.frames < PAUSE,
            attach: true,
            text,
            parts: None,
            stretch: Some(Stretch {
                frames: q.frames,
                walked: q.walked,
                walking,
                gaps: if self.o.space { gaps } else { None },
            }),
        });
    }

    fn finish(&mut self, end: &World) -> String {
        let t = self.at(end);
        self.end_quiet();
        self.flush_misses(t, true);
        let mut beats = std::mem::take(&mut self.beats);
        beats.sort_by_key(|b| b.at);
        // The layered beats are put into words in time order, each taking
        // the stretches and the help that came before it and after the last.
        let mut cursor = self.first;
        for b in beats.iter_mut() {
            let Some(parts) = b.parts.take() else {
                continue;
            };
            let Parts {
                head,
                mut layers,
                takes,
            } = parts;
            if let Some(to) = takes {
                let from = cursor;
                let mut front: Vec<String> = Vec::new();
                if let Some(story) = self.hooks.story(from, to) {
                    // What a verb was new for is a sentence of its own.
                    let mut parts = story.split('\n');
                    front.extend(parts.next().map(str::to_string));
                    layers.news.extend(parts.map(str::to_string));
                }
                if self.o.help {
                    let helped: Vec<&(u32, u8, u32, String)> = self
                        .help_log
                        .iter()
                        .filter(|h| h.0 > from && h.0 <= to)
                        .collect();
                    if let Some(words) = help_words(&helped, self.o.detail) {
                        front.push(words);
                    }
                }
                front.append(&mut layers.verbs);
                layers.verbs = front;
                cursor = cursor.max(to);
            }
            b.text = layers.told(&head, self.o.detail);
        }
        // A wait is told when it is longer than this course's median pause.
        if !self.o.detail {
            let told: Vec<u32> = beats
                .iter()
                .filter(|b| !b.detail)
                .filter_map(|b| b.stretch.as_ref().map(|s| s.frames))
                .collect();
            let over = bands::wait_over(&told);
            beats.retain(|b| b.stretch.as_ref().is_none_or(|s| s.frames as f32 > over));
        }
        for b in beats.iter().filter(|b| b.stretch.is_some()) {
            if let Some(st) = &b.stretch
                && (self.o.detail || !b.detail)
            {
                self.facts.pauses.push(st.frames);
            }
        }
        let mut lines: Vec<String> = Vec::new();
        let shown: Vec<&Beat> = beats
            .iter()
            .filter(|b| self.o.detail || !b.detail)
            .collect();
        let mut i = 0;
        while i < shown.len() {
            let b = shown[i];
            let mut text = b.text.clone();
            i += 1;
            if !self.o.detail && b.stretch.is_some() {
                let mut j = i;
                while j < shown.len() && shown[j].stretch.is_some() && shown[j].attach {
                    j += 1;
                }
                if j - (i - 1) >= FOLD_RUN {
                    let run: Vec<&Stretch> = shown[i - 1..j]
                        .iter()
                        .filter_map(|b| b.stretch.as_ref())
                        .collect();
                    text = fold_stretches(&run);
                    i = j;
                }
            }
            match lines.last_mut() {
                Some(line) if b.attach => {
                    line.push(' ');
                    line.push_str(&text);
                }
                _ => lines.push(text),
            }
        }
        if !self.o.detail {
            for line in lines.iter_mut() {
                if line.chars().count() > LINE_CAP {
                    *line = fold_repeats(line);
                }
            }
        }
        let helped = self.help_counts.iter().sum::<u32>();
        let mut last = format!(
            "The run lasted {}: {} blow{} landed, {} move{} struck nothing, and the fighter stood still for {} in all.",
            secs(t),
            self.blows,
            if self.blows == 1 { "" } else { "s" },
            self.misses,
            if self.misses == 1 { "" } else { "s" },
            secs(self.stood)
        );
        if self.o.help && helped == 0 && !self.o.detail {
            last +=
                " Help counted 0 (the simulation does not report coyote time or corner nudges).";
        } else if self.o.help {
            last += &format!(
                " Help counted {helped} (jump buffer {}, wall-jump buffer {}, ledges caught {}); the simulation does not report coyote time or corner nudges.",
                self.help_counts[0], self.help_counts[1], self.help_counts[2]
            );
        }
        if let Some(t) = self.hooks.tally() {
            last += &format!(" {t}");
        }
        // The size of what was written, a quarter of its characters.
        let chars: usize =
            lines.iter().map(|l| l.chars().count() + 1).sum::<usize>() + last.chars().count();
        let tokens = (chars + 60) / 4;
        last += &format!(
            " [{} lines, about {tokens} tokens, by characters over four]",
            lines.len() + 1
        );
        lines.push(last);
        lines.join("\n") + "\n"
    }
}

/// What the game did for her over a stretch, counted by kind. One of a kind
/// keeps its own words; several are told once, with the frames of the presses
/// the buffer held. `--detail` lists each.
fn help_words(helped: &[&(u32, u8, u32, String)], detail: bool) -> Option<String> {
    if helped.is_empty() {
        return None;
    }
    if detail || helped.len() == 1 {
        let all: Vec<&str> = helped.iter().map(|h| h.3.as_str()).collect();
        return Some(format!("the game helped: {}", all.join(" and ")));
    }
    let mut parts: Vec<String> = Vec::new();
    for (kind, many) in [
        (0u8, "the jump buffer"),
        (1, "the wall-jump buffer"),
        (2, "a ledge caught"),
    ] {
        let of: Vec<&&(u32, u8, u32, String)> = helped.iter().filter(|h| h.1 == kind).collect();
        let n = of.len();
        if n == 0 {
            continue;
        }
        if n == 1 {
            parts.push(of[0].3.clone());
            continue;
        }
        let lo = of.iter().map(|h| h.2).min().unwrap_or(0);
        let hi = of.iter().map(|h| h.2).max().unwrap_or(0);
        let note = match kind {
            0 if lo == hi => format!(" (each press made {lo} frames before she could jump)"),
            0 => format!(" (presses made {lo} to {hi} frames before she could jump)"),
            1 if lo == hi => format!(" (each with {lo} frames of the press left)"),
            1 => format!(" (with {lo} to {hi} frames of the press left)"),
            _ => String::new(),
        };
        parts.push(format!("{many} {n} times{note}"));
    }
    Some(format!(
        "the game helped {} times: {}",
        helped.len(),
        parts.join(", ")
    ))
}

/// A run of quiet stretches in a row, told once: the time and the metres in
/// all, the longest, how often the fighter closed on the next target and fell
/// back from it, the first and the last of them, and the nearest and furthest
/// it was.
fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "es" })
}

fn fold_stretches(run: &[&Stretch]) -> String {
    let walked: Vec<&&Stretch> = run.iter().filter(|s| s.walking).collect();
    let stood: Vec<&&Stretch> = run.iter().filter(|s| !s.walking).collect();
    let frames = |v: &[&&Stretch]| v.iter().map(|s| s.frames).sum::<u32>();
    let longest = run.iter().map(|s| s.frames).max().unwrap_or(0);
    let metres_in: f32 = run.iter().map(|s| s.walked).sum();
    let mut text = format!(
        "They then spent {} walking and standing back and forth, in {} stretches",
        secs(frames(&walked) + frames(&stood)),
        run.len()
    );
    text += &format!(
        " (walked {} over {}, {} in all",
        secs(frames(&walked)),
        count(walked.len(), "stretch"),
        metres(metres_in)
    );
    if !stood.is_empty() {
        text += &format!(
            "; stood {} over {}",
            secs(frames(&stood)),
            count(stood.len(), "stretch")
        );
    }
    text += &format!("), the longest {}", secs(longest));
    let gaps: Vec<(f32, f32)> = run.iter().filter_map(|s| s.gaps).collect();
    if let (Some(first), Some(last)) = (gaps.first(), gaps.last()) {
        let closed = gaps.iter().filter(|g| g.1 < g.0).count();
        let fell = gaps.len() - closed;
        let near = gaps
            .iter()
            .flat_map(|g| [g.0, g.1])
            .fold(f32::MAX, f32::min);
        let far = gaps.iter().flat_map(|g| [g.0, g.1]).fold(0.0, f32::max);
        let way = |g: &(f32, f32)| {
            format!(
                "{} {} to {}",
                if g.1 < g.0 {
                    "closing from"
                } else {
                    "falling back from"
                },
                metres(g.0),
                metres(g.1)
            )
        };
        text += &format!(
            ": {closed} times closing on the next target and {fell} falling back from it, the gap running between {} and {}, the first {}, the last {}",
            metres(near),
            metres(far),
            way(first),
            way(last)
        );
    }
    text + ", with nothing happening."
}

/// A line over the cap: sentences that repeat one another (the same words
/// with other numbers) are cut down to the first and the last of each run,
/// and the cut part is counted.
fn fold_repeats(line: &str) -> String {
    let mut sentences: Vec<&str> = Vec::new();
    let mut from = 0;
    let bytes = line.as_bytes();
    for (i, w) in bytes.windows(2).enumerate() {
        if w[0] == b'.' && w[1] == b' ' {
            sentences.push(&line[from..=i]);
            from = i + 2;
        }
    }
    sentences.push(&line[from..]);
    let shape = |s: &str| -> String {
        let mut out = String::new();
        for c in s.chars() {
            if c.is_ascii_digit() {
                if !out.ends_with('#') {
                    out.push('#');
                }
            } else {
                out.push(c);
            }
        }
        out
    };
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < sentences.len() {
        let k = shape(sentences[i]);
        let mut j = i + 1;
        while j < sentences.len() && shape(sentences[j]) == k {
            j += 1;
        }
        if j - i >= 4 {
            out.push(sentences[i].to_string());
            out.push(format!("(and {} more like it)", j - i - 2));
            out.push(sentences[j - 1].to_string());
        } else {
            out.extend(sentences[i..j].iter().map(|s| s.to_string()));
        }
        i = j;
    }
    out.join(" ")
}

fn doing_words(a: &Action) -> &'static str {
    match a {
        Action::Free => "free to act",
        Action::Startup { .. } => "in a move's startup",
        Action::Active { .. } => "in a move's active frames",
        Action::Recovery { .. } => "in a move's recovery",
        Action::Guard { .. } => "guarding",
        Action::BlockStun { .. } | Action::HitStun { .. } | Action::Stagger { .. } => "stunned",
        Action::Dodge { .. } => "dodging",
        Action::Held { .. } => "held",
        _ => "busy",
    }
}

/// **Narrate a recorded run**: the tape replayed, and what happened told as
/// a scene. The same tape and options always give the same text.
pub fn narrate(tape: &Tape, o: &Options) -> Result<String, String> {
    narrate_with(tape, o, &NoHooks)
}

/// [`narrate`], with a verb sheet's sentences and the fighter's surroundings
/// from outside ([`Hooks`]).
pub fn narrate_with(tape: &Tape, o: &Options, hooks: &dyn Hooks) -> Result<String, String> {
    narrate_facts(tape, o, hooks).map(|(text, _)| text)
}

/// [`narrate_with`], and what the run held besides ([`Facts`]), for the spot
/// check.
pub fn narrate_facts(
    tape: &Tape,
    o: &Options,
    hooks: &dyn Hooks,
) -> Result<(String, Facts), String> {
    let run_by = o.run_by.unwrap_or_else(|| RunBy::of_tape(tape));
    let mut n = Narrator::new(o, hooks, tape.first_frame, run_by);
    let start = tape.world()?;
    let end = if start.standing_course().is_some() {
        tape.play(&mut Unfed, |b, i, a| n.observe(b, i, a))?
    } else {
        let mut books = regions::Ledger::for_tape(tape, &start, false);
        tape.play(&mut books, |b, i, a| n.observe(b, i, a))?
    };
    // Finishing tells the misses and stretches still waiting, so the facts
    // are read after it.
    let text = n.finish(&end);
    n.facts.first_slower = hooks.first_slower();
    Ok((text, n.facts))
}

#[cfg(test)]
mod folding {
    use super::*;

    fn walk(frames: u32, walked: f32, gaps: Option<(f32, f32)>) -> Stretch {
        Stretch {
            frames,
            walked,
            walking: true,
            gaps,
        }
    }

    #[test]
    fn a_walk_back_and_forth_is_told_once_with_its_extremes() {
        let mut run = Vec::new();
        for _ in 0..20 {
            run.push(walk(48, 2.6, Some((3.7, 1.1))));
            run.push(walk(102, 8.5, Some((1.8, 5.1))));
        }
        let refs: Vec<&Stretch> = run.iter().collect();
        let t = fold_stretches(&refs);
        assert!(t.contains("40 stretches"), "{t}");
        assert!(t.contains("20 times closing"), "{t}");
        assert!(t.contains("20 falling back"), "{t}");
        assert!(t.contains("the longest 1.7 s"), "{t}");
        assert!(t.contains("between 1.1 m and 5.1 m"), "{t}");
        assert!(t.contains("the first closing from 3.7 m to 1.1 m"), "{t}");
        assert!(
            t.contains("the last falling back from 1.8 m to 5.1 m"),
            "{t}"
        );
        assert!(t.contains("222.0 m"), "{t}");
        assert!(t.chars().count() < 500, "{t}");
    }

    #[test]
    fn help_is_counted_by_kind_and_one_keeps_its_words() {
        let jump = |f: u32, n: u32| {
            (
                f,
                0u8,
                n,
                format!("the jump buffer fired a press made {n} frames before she could jump"),
            )
        };
        let ledge = (9, 2u8, 0, "the game caught a ledge for her".to_string());
        let many: Vec<_> = (0..16)
            .map(|i| jump(i, 4))
            .chain([ledge.clone(), ledge.clone()])
            .collect();
        let refs: Vec<&_> = many.iter().collect();
        let t = help_words(&refs, false).unwrap();
        assert!(
            t.starts_with("the game helped 18 times: the jump buffer 16 times"),
            "{t}"
        );
        assert!(t.contains("each press made 4 frames"), "{t}");
        assert!(t.contains("a ledge caught 2 times"), "{t}");
        let one = [&ledge];
        assert_eq!(
            help_words(&one, false).unwrap(),
            "the game helped: the game caught a ledge for her"
        );
        // Detail lists each.
        let t = help_words(&refs, true).unwrap();
        assert_eq!(t.matches("the jump buffer fired").count(), 16, "{t}");
    }

    #[test]
    fn a_long_line_folds_a_repeated_clause_and_counts_the_rest() {
        let mut line = String::from("At 1.0 s something.");
        for i in 0..40 {
            line += &format!(" They did the thing {i} times, to {i} m.");
        }
        let t = fold_repeats(&line);
        assert!(t.contains("(and 38 more like it)"), "{t}");
        assert!(
            t.contains("the thing 0 times") && t.contains("the thing 39 times"),
            "{t}"
        );
        assert!(t.chars().count() < 200, "{t}");
    }
}

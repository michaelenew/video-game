//! **Every line of text the screen shows on the first-hour route**, with its time, where it is
//! composed, and what kind of line it is (the design owner's question: *show by default;
//! contextual text only for what the game cannot reasonably show*).
//!
//! The route is the one [`crate::journey`] walks (wake, the climb, the class choice, the teacher,
//! the quarry, a defeat, the hunt, the plate, the notch). It is run once, its tape is played back
//! frame by frame, and after each frame the text composers are asked what the screen would say.
//! Three honest grades of evidence, never mixed (column `how`):
//!
//! - **observed**: the composer lives in `sim`/`view`, and this module calls it
//!   (`sim::wreck::Camp::saying`, `view::hud::tiles`, `view::hud::line`, `view::hits::Hits`,
//!   `sim::breed::world::downed_by`, the course and hint tables ...). What is printed is what
//!   the function returned on that frame.
//! - **mirrored**: the composer lives in the `game` crate (Bevy; it cannot be run here), but it
//!   is a short function of the `World` and the public `sim` tables. This module re-states its
//!   conditions, citing `file:line`, and calls the same `sim` data. The risk is drift: read the
//!   cited function if in doubt.
//! - **static**: read from source and not timed by any world state (or timed only by a journey
//!   milestone). Listed with the condition under which the game shows it.
//!
//! What cannot be seen at all (the Bevy UI's layout, whether a line is *readable* at a size, the
//! cover's duration, the loading marks) is said in [`Report::cannot_see`].
//!
//! A line counts **once per appearance**: a slot (the speech block, a tile, the hint bar ...) that
//! goes empty and fills again is a new line; a number changing inside a line (`left 3` to
//! `left 2`, a clock) is not. [`skeleton`] is that rule.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use sim::breed::world::{self, FirstHunt};
use sim::class::Mechanic;
use sim::input::Travel;
use sim::replay::Tape;
use sim::targets::{Glyph, Until};
use sim::underfall::{camp, orders};
use sim::{Class, Input, World, wreck};
use view::hits::Hits;

// ---------------------------------------------------------------------------------------------
// The three kinds, and the classifier
// ---------------------------------------------------------------------------------------------

/// What a line is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    /// (a) A number or label for a bar, count, timer, health, "n left", a meter.
    Quantity,
    /// (b) A first-time instruction about *when* or *how* to act.
    Timing,
    /// (c) Everything else: story speech, what something is, a name, a direction to a place,
    /// advice on where to go, narration of a cause.
    Other,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Quantity => "QUANTITY",
            Kind::Timing => "TIMING",
            Kind::Other => "OTHER",
        }
    }
}

/// How sure the evidence is (see the module doc).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum How {
    Observed,
    Mirrored,
    Static,
}

impl How {
    pub fn word(self) -> &'static str {
        match self {
            How::Observed => "observed",
            How::Mirrored => "mirrored",
            How::Static => "STATIC",
        }
    }
}

/// Cues in a line's words that it tells somebody *when* or *how* to act. Lower case.
const TIMING_CUES: [&str; 19] = [
    "strike while",
    "while it is spent",
    "dodge",
    "step out of",
    "back off",
    "keep clear",
    "hold the",
    "hold to",
    "hold it",
    "tap the",
    "twice",
    "press ",
    "again as",
    "as the bar",
    "jump without",
    "when it rears",
    "button to hit",
    "in the air to",
    "catch the pod",
];

/// Whether a line is only numbers and the furniture around them: `3.52`, `left 3`,
/// `best -- gold 1.2 ...`, `1234!`, `hp 40`.
pub fn numeric(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    let letters: String = t.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return t.chars().any(|c| c.is_ascii_digit());
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    // "left 3", "sent back 2", "{name}   left 3": every word is a number, or one of the labels.
    const LABELS: [&str; 9] = [
        "left", "best", "was", "gold", "silver", "bronze", "sent", "back", "of",
    ];
    let digits = words
        .iter()
        .any(|w| w.chars().any(|c| c.is_ascii_digit()) && !w.chars().any(|c| c.is_alphabetic()));
    digits
        && words.iter().all(|w| {
            w.chars().any(|c| c.is_ascii_digit())
                || LABELS.contains(&w.to_lowercase().trim_matches(|c: char| !c.is_alphabetic()))
                || *w == "--"
        })
}

/// **Classify one line's words**, for a source with no fixed kind. Returns the kind and, where the
/// line is both a timing cue and something else (or the cue is a guess), a reason for doubt.
pub fn classify(text: &str) -> (Kind, Option<&'static str>) {
    let lower = text.to_lowercase();
    if numeric(text) {
        return (Kind::Quantity, None);
    }
    let cue = TIMING_CUES.iter().any(|c| lower.contains(c));
    if cue {
        // A cue inside something that is also a story line or a description.
        let story = text.contains("order") || text.contains("Recruit") || text.contains("hunter");
        return (
            Kind::Timing,
            story.then_some("has a timing cue and also story or naming words"),
        );
    }
    (Kind::Other, None)
}

/// **A line's shape, for "once per appearance"**: digit runs become `#`, so `left 3` and `left 2`
/// are one line, and `3.52` and `4.01` are one clock.
pub fn skeleton(text: &str) -> String {
    let mut out = String::new();
    let mut in_digits = false;
    for c in text.chars() {
        if c.is_ascii_digit() {
            if !in_digits {
                out.push('#');
            }
            in_digits = true;
        } else {
            in_digits = false;
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Sources
// ---------------------------------------------------------------------------------------------

/// Where a line is composed.
#[derive(Debug)]
pub struct Src {
    pub name: &'static str,
    /// The composer (and, for a mirrored one, the game function it mirrors), as `file:line`.
    pub at: &'static str,
    pub how: How,
    /// A source that is one kind whatever it says.
    pub fixed: Option<Kind>,
    /// A standing doubt about the classification.
    pub doubt: Option<&'static str>,
}

const KEY_DOUBT: &str = "press-X-now prompt: counted TIMING (tells how/when to act); it could as well be an \
     in-world highlight, which is the owner's call";

macro_rules! src {
    ($id:ident, $name:expr, $at:expr, $how:expr, $fixed:expr, $doubt:expr) => {
        pub const $id: Src = Src {
            name: $name,
            at: $at,
            how: $how,
            fixed: $fixed,
            doubt: $doubt,
        };
    };
}

src!(
    SPEECH,
    "spoken line (Maren, captain, hunter)",
    "sim/src/wreck.rs:215 (voice.rs:270)",
    How::Observed,
    Some(Kind::Other),
    None
);
src!(
    SPEECH_ROAD,
    "spoken line at the roadside hunter",
    "game/src/camp/guidance.rs:102 (voice.rs:269)",
    How::Mirrored,
    Some(Kind::Other),
    None
);
src!(
    PROMPT_VOICE,
    "prompt in the speech block",
    "sim/src/wreck.rs:255 (voice.rs:304)",
    How::Observed,
    Some(Kind::Timing),
    Some(KEY_DOUBT)
);
src!(
    PROMPT_VOICE_KEY,
    "key prompt in the speech block",
    "game/src/novice/pickup.rs:16 (voice.rs:309)",
    How::Mirrored,
    Some(Kind::Timing),
    Some(KEY_DOUBT)
);
src!(
    PROMPT_NOTCH,
    "prompt in the speech block at the notch",
    "game/src/voice.rs:271",
    How::Mirrored,
    None,
    Some("two words, naming the milestone")
);
src!(
    TILE,
    "button tile (name and what it does)",
    "view/src/hud.rs:21 (game/src/tiles.rs:262)",
    How::Observed,
    None,
    Some("a tile is HUD furniture: counted by its words, one line per tile")
);
src!(
    LINE_VIEW,
    "line over the tiles",
    "view/src/hud.rs:76 (tiles.rs:231)",
    How::Observed,
    Some(Kind::Timing),
    Some(KEY_DOUBT)
);
src!(
    LINE_NOVICE,
    "line over the tiles (Recruit)",
    "game/src/novice.rs:250",
    How::Mirrored,
    Some(Kind::Timing),
    Some(KEY_DOUBT)
);
src!(
    LINE_SEED,
    "line over the tiles (seed catch)",
    "view/src/hud.rs:181 (tiles.rs:227)",
    How::Observed,
    Some(Kind::Timing),
    None
);
src!(
    DODGE,
    "dodge lesson over the tiles",
    "view/src/hud.rs:108 (tiles.rs:239)",
    How::Observed,
    Some(Kind::Timing),
    None
);
src!(
    DEFEAT,
    "defeat advice (valley text line)",
    "sim/src/breed/world.rs:3477 (valley.rs:446)",
    How::Observed,
    None,
    None
);
src!(
    YARD_PROMPT,
    "prompt at the top (teacher, plate)",
    "game/src/camp/guidance.rs:68 (course_hud.rs:175)",
    How::Mirrored,
    Some(Kind::Timing),
    Some(KEY_DOUBT)
);
src!(
    COURSE_NAME,
    "course panel: name and targets left",
    "game/src/course_hud.rs:374",
    How::Mirrored,
    Some(Kind::Quantity),
    Some("a name plus a count: counted QUANTITY because the count is what changes")
);
src!(
    COURSE_CLOCK,
    "course panel: clock",
    "game/src/course_hud.rs:392",
    How::Mirrored,
    Some(Kind::Quantity),
    None
);
src!(
    COURSE_TEACH,
    "course panel: the part's teaching line",
    "sim/src/targets.rs:785 (course_hud.rs:440)",
    How::Mirrored,
    Some(Kind::Timing),
    Some(
        "a lesson line: how to act, often with a clause saying what the move does (explanation) and an 'If you ...' consequence"
    )
);
src!(
    COURSE_BACK,
    "course panel: what sent you back",
    "sim/src/targets.rs:663 (course_hud.rs:343)",
    How::Mirrored,
    Some(Kind::Timing),
    Some("says what to do next time; some of it is narration of a cause")
);
src!(
    COURSE_KEYS,
    "course panel: keys line",
    "game/src/course_hud.rs:462",
    How::Mirrored,
    Some(Kind::Timing),
    Some("names which key moves between courses and camp: navigation, counted TIMING")
);
src!(
    HINT_BAR,
    "hint bar: the move a part needs",
    "game/src/course_hint.rs:92",
    How::Mirrored,
    Some(Kind::Timing),
    None
);
src!(
    NUMBER,
    "damage number over a body",
    "view/src/hits.rs:723 (game/src/hits.rs:222)",
    How::Observed,
    Some(Kind::Quantity),
    None
);
src!(
    RUN,
    "damage running total",
    "view/src/hits.rs:797 (game/src/hits.rs:276)",
    How::Observed,
    Some(Kind::Quantity),
    None
);
src!(
    METER,
    "meter label",
    "game/src/vitals.rs:234 (hud.rs:660,921)",
    How::Mirrored,
    Some(Kind::Quantity),
    None
);
src!(
    PLACE,
    "place banner (where you are; where a seam leads)",
    "game/src/valley.rs:327",
    How::Mirrored,
    None,
    None
);
src!(
    BANNER,
    "banner between rounds",
    "game/src/hud.rs:1155",
    How::Mirrored,
    None,
    None
);
src!(
    COVER,
    "cover text on the road to Harrowgate",
    "game/src/opening.rs:179",
    How::Mirrored,
    Some(Kind::Other),
    Some("shown only while the cover is up: its duration is not observable here")
);
src!(
    FINISH,
    "course finish: verdict and times (templates)",
    "game/src/course_hud.rs:392-455",
    How::Static,
    Some(Kind::Quantity),
    Some(
        "a result for a timer, counted QUANTITY (arguably OTHER: praise); the journey leaves the yard one frame after the last target breaks, so these are templates timed by that moment"
    )
);
src!(
    WANTS,
    "course panel: answer to a wrong blow",
    "game/src/course_hud.rs:201",
    How::Static,
    Some(Kind::Timing),
    None
);

// ---------------------------------------------------------------------------------------------
// Entries, stretches, the report
// ---------------------------------------------------------------------------------------------

/// One line the screen showed.
#[derive(Clone, Debug)]
pub struct Entry {
    /// Seconds, as `journey` prints.
    pub t: f32,
    pub src: &'static Src,
    pub text: String,
    pub kind: Kind,
    pub doubt: Option<&'static str>,
}

/// A stretch of the route: a name and its seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch {
    pub name: &'static str,
    pub start: f32,
    pub end: f32,
}

/// The ends of the stretches, in route order: the first journey note that begins with one of the
/// prefixes closes the stretch before it.
const MARKERS: [(&[&str], &str); 8] = [
    (
        &["I hold out", "I leave the little"],
        "1 wake, the ledge and the wagon",
    ),
    (&["The last lift carries me"], "2 the climb to the roof"),
    (
        &["I confirm the offer"],
        "3 the summit: captain, hunters, class choice",
    ),
    (
        &["Shift+X returns"],
        "4 Harrowgate: arrival and the teacher's lesson",
    ),
    (
        &["The quarry winds up to charge"],
        "5 the road to the quarry",
    ),
    (
        &["I keep walking into attacks"],
        "6 a first defeat: walking into its blows",
    ),
    (&["The quarry falls"], "7 told why, the retry and the hunt"),
    (
        &["I show the plate", "I feed one part"],
        "8 the plate and the notch",
    ),
];
// A line that appears on the very frame a stretch's closing note is made belongs to the next
// stretch, except the defeat's own advice, which is said on the frame of the fall (stretch 6).

/// Read the stretches off a journey's log: every note is `{secs}s  text`.
pub fn stretches(log: &str, end: f32) -> Vec<Stretch> {
    let notes: Vec<(f32, &str)> = log
        .lines()
        .filter_map(|l| {
            let (t, text) = l.trim_start().split_once("s  ")?;
            Some((t.trim().parse::<f32>().ok()?, text))
        })
        .collect();
    let mut out = Vec::new();
    let (mut start, mut from) = (0.0f32, 0usize);
    for (prefixes, name) in MARKERS {
        let found = notes
            .iter()
            .enumerate()
            .skip(from)
            .find(|(_, (_, text))| prefixes.iter().any(|p| text.starts_with(p)));
        if let Some((i, (t, _))) = found {
            out.push(Stretch {
                name,
                start,
                end: *t,
            });
            start = *t;
            from = i;
        }
    }
    if let Some(last) = out.last_mut()
        && last.name.starts_with('8')
    {
        last.end = end;
    } else {
        out.push(Stretch {
            name: "8 the plate and the notch",
            start,
            end,
        });
    }
    out
}

/// Where the tool cannot see, and what it did about it.
#[derive(Clone, Debug)]
pub struct Gate {
    pub name: &'static str,
    pub at: &'static str,
    /// The condition under which the game shows it (its outermost gate, evaluated here).
    pub when: &'static str,
    pub frames: u32,
    pub first: Option<f32>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub class: &'static str,
    pub entries: Vec<Entry>,
    pub stretches: Vec<Stretch>,
    pub gates: Vec<Gate>,
    pub seconds: f32,
    pub opening: Vec<(String, String)>,
    /// Lines the summit would say to somebody who lingers, that this route does not hear.
    pub unheard: Vec<String>,
}

// ---------------------------------------------------------------------------------------------
// The screen
// ---------------------------------------------------------------------------------------------

fn clock(frames: u32) -> String {
    let cs = frames as u64 * 100 / sim::TICK_HZ as u64;
    format!("{}.{:02}", cs / 100, cs % 100)
}

fn titled(name: &str) -> String {
    name.split(' ')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| {
                f.to_uppercase().collect::<String>() + c.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The roadside hunter's and the captain's line, mirrored from `game/src/camp/guidance.rs:102`.
#[derive(Default)]
struct Road {
    last: Option<FirstHunt>,
    since: Option<u32>,
}

impl Road {
    fn field(w: &World) -> bool {
        w.harrow_hunt_laid()
            && w.standing_course().is_none()
            && w.is_present(0)
            && w.players[0].health > 0
    }

    /// `guidance::fighting` (camp/guidance.rs:56): the first quarry awake inside the leash.
    fn fighting(w: &World) -> bool {
        if w.bred.first_hunt != FirstHunt::HarrowLaid {
            return false;
        }
        let Some(slot) = w.bred.slot_of(sim::breed::homes::FIRST_HUNT) else {
            return false;
        };
        let live = &w.bred.live[slot];
        live.alive()
            && world::stands(live).sub(w.players[0].pos).flat_len()
                <= sim::tuning::first_hunt_leash()
    }

    fn hear(&mut self, w: &World) -> Option<(&'static str, &'static str)> {
        let phase = w.bred.first_hunt;
        let previous = self.last.replace(phase);
        if !Self::field(w)
            || Self::fighting(w)
            || w.harrow_witness().sub(w.players[0].pos).flat_len() > sim::Fx::from_int(4)
        {
            self.since = None;
            return None;
        }
        if previous != Some(phase) {
            self.since = None;
        }
        let says = match phase {
            FirstHunt::HarrowLaid => {
                if self.since.is_none() && w.players[0].vel.flat_len() > sim::Fx::from_int(1) {
                    return None;
                }
                self.since.get_or_insert(w.frame);
                "Over the rise, grazing by the stream. Bring me a plate from the big one."
            }
            FirstHunt::HarrowNotched => {
                if previous == Some(FirstHunt::HarrowPlate) {
                    self.since = Some(w.frame);
                }
                sim::harrow::proof::RELEASE
            }
            _ => return None,
        };
        (w.frame.checked_sub(self.since?)? < 5 * 60).then_some((w.players[0].class.name(), says))
    }
}

/// `guidance::prompt` (camp/guidance.rs:68).
fn yard_prompt(w: &World) -> Option<&'static str> {
    if !Road::field(w) {
        return None;
    }
    if sim::targets::near_teacher(w, 0) {
        return Some("X  Train with the captain");
    }
    if !w.near_proof(0) {
        return None;
    }
    match w.bred.first_hunt {
        FirstHunt::HarrowWon => Some("X  Take the loose plate"),
        FirstHunt::HarrowPlate => Some("X  Show the plate"),
        _ => None,
    }
}

/// `pickup::key` (game/src/novice/pickup.rs:5).
fn pickup_key(camp: &wreck::Camp, w: &World) -> Option<String> {
    if w.players[0].class != Class::Recruit || w.players[0].health <= 0 {
        return None;
    }
    if w.can_befriend(0) {
        return Some("[X] Hold out your hand".into());
    }
    let (piece, _) = camp.take_check(w).ok()?;
    Some(format!("[X] Take {}", piece.name()))
}

/// What `course_hint::shown` is showing (game/src/course_hint.rs:92), with its `done` memory.
#[derive(Default)]
struct HintBar {
    done: (u32, Vec<Until>),
}

impl HintBar {
    fn now(&mut self, w: &World) -> Option<(String, Vec<Glyph>)> {
        let s = w.standing_course()?;
        if s.time.is_some() {
            return None;
        }
        let course = s.course;
        let class = course.class;
        let stands = |i: usize| w.critters.get(i).is_some_and(|c| c.alive());
        let part = if course.sections.is_empty() {
            0
        } else {
            s.section
        };
        // (key, name, inputs, until)
        let mut out: Vec<(u8, String, &'static [Glyph], Until)> = course
            .hints(part)
            .iter()
            .filter(|h| match h.until {
                Until::Broken(i) => stands(i as usize),
                Until::Reached { .. } => true,
            })
            .map(|h| (h.before, h.name.to_string(), h.inputs, h.until))
            .collect();
        for (i, target) in course.targets.iter().enumerate() {
            if target.wave != part || target.wrong() || !stands(i) {
                continue;
            }
            let asked = target.asks(w.critters[i].health);
            let Some(needs) = asked.needs(class) else {
                continue;
            };
            let one = (
                i as u8,
                needs.name.to_string(),
                needs.inputs,
                Until::Broken(i as u8),
            );
            if !out
                .iter()
                .any(|o| o.1 == one.1 && o.3 == one.3 && o.0 == one.0)
            {
                out.push(one);
            }
        }
        out.sort_by_key(|o| o.0);
        let next = course.next_target(part, stands);
        out.retain(|o| Some(o.0 as usize) == next);
        // The memory of a move made once in this stand of the part.
        let key = s.number as u32 * 1000 + s.section as u32 * 100 + s.failures as u32;
        if self.done.0 != key {
            self.done = (key, Vec::new());
        }
        let feet = w.players[s.runner].pos;
        for o in &out {
            if let Until::Reached { at, within } = o.3 {
                let (dx, dz) = (
                    feet.x.to_f32_for_render() * 100.0 - at.0 as f32,
                    feet.z.to_f32_for_render() * 100.0 - at.1 as f32,
                );
                if dx * dx + dz * dz <= (within * within) as f32 && !self.done.1.contains(&o.3) {
                    self.done.1.push(o.3);
                }
            }
        }
        out.retain(|o| !self.done.1.contains(&o.3));
        let (_, name, inputs, _) = out.into_iter().next()?;
        Some((name, inputs.to_vec()))
    }
}

fn hint_text(name: &str, inputs: &[Glyph]) -> String {
    let button = |c: sim::targets::Click| match c {
        sim::targets::Click::Left => "L",
        sim::targets::Click::Middle => "M",
        sim::targets::Click::Right => "R",
    };
    let mut out = format!("{name}:");
    let mut after_then = false;
    for (k, g) in inputs.iter().enumerate() {
        if let Glyph::Then = g {
            out.push_str(" then");
            after_then = true;
            continue;
        }
        if k > 0 && !after_then {
            out.push_str(" +");
        }
        after_then = false;
        match g {
            Glyph::Click(c) => write!(out, " [mouse {}]", button(*c)),
            Glyph::Hold(c) => write!(out, " [mouse {}] hold", button(*c)),
            Glyph::Key(n) | Glyph::Window(n, _) => write!(out, " [{n}]"),
            Glyph::Tap(n) => write!(out, " tap [{n}]"),
            Glyph::Then => Ok(()),
        }
        .unwrap();
    }
    out
}

/// **What the valley says on screen** (`game/src/valley.rs:327`, restated): where you are, and
/// when somebody stands in a seam where it leads. Empty outside the valley, in a course and
/// during the Harrowgate hunt.
fn valley_text(w: &World, me: usize) -> String {
    use sim::arena::ArenaId;
    use sim::valley::{self, Kind};
    if !w.valley.on || w.standing_course().is_some() {
        return String::new();
    }
    let live = &w.bred.live[0];
    if sim::breed::quarry::is(live) && sim::breed::quarry::Tail::of(live).lures() {
        return String::new();
    }
    if w.harrow_hunt_laid() {
        return String::new();
    }
    let feet = w.players[me].pos.add(w.map_origin());
    let here = sim::atlas::of(w.arena)
        .place_for(feet)
        .map_or(w.arena, |p| p.arena);
    let Some(place) = valley::place(here).or(valley::place(w.arena)) else {
        return String::new();
    };
    let name = place.arena.get().name;
    let den = w.den_id();
    let mut out = match place.kind {
        _ if w.hunting() && den != place.arena => {
            let who = w
                .hunted()
                .into_iter()
                .flatten()
                .next()
                .map_or("", |s| s.get().name);
            let from = den.get().name;
            if w.valley.homing {
                format!("The {name} -- the {who} of the {from} gave up, and is going home")
            } else {
                format!("The {name} -- the {who} of the {from} is after you")
            }
        }
        Kind::Town => format!("{name} -- the valley's town. Nobody fights here."),
        Kind::Ring => format!("The {name} -- fight each other here."),
        Kind::Reach => format!("The {name}"),
        Kind::Room(s) if w.hunting() => format!("The {name} -- {}", s.get().name),
        Kind::Room(_)
            if place.arena == sim::valley::ranges::SOUTH_BANK
                && w.bred.first_hunt != FirstHunt::Off =>
        {
            format!("The {name}")
        }
        Kind::Room(_) => format!("The {name} -- quiet now. Walk out the way you came."),
        Kind::Hall => format!("The {name} -- V takes you back to Hearth."),
    };
    if place.arena != ArenaId::UNDERFALL {
        let beaten = sim::species::shown()
            .filter(|s| w.valley.has_beaten(s.id))
            .count();
        out.push_str(&format!("   ({beaten} beaten)"));
    }
    let seats = (w.seats as usize).clamp(1, sim::state::MAX_PLAYERS);
    let standing = (0..seats).find_map(|i| {
        let p = &w.players[i];
        place.seams.iter().find(|s| s.zone.holds(p.pos))
    });
    if let Some(seam) = standing {
        out.push('\n');
        match seam.gate {
            valley::Gate::Waystone { need, of, tier } if !seam.gate.lit(w.valley.beaten) => {
                let names: Vec<&str> = of.iter().map(|s| s.get().name).collect();
                out.push_str(&format!(
                    "{} -- the waystone of {tier} is dark: beat {need} of {} ({} so far)",
                    seam.says,
                    names.join(", "),
                    seam.gate.count(w.valley.beaten)
                ));
            }
            _ => out.push_str(&format!("On to {}", seam.says)),
        }
    }
    out
}

struct Screen {
    camp: Option<wreck::Camp>,
    road: Road,
    hints: HintBar,
    dodge: view::hud::DodgeLesson,
    hits: Hits,
    numbers: HashSet<[u32; 5]>,
    run_up: bool,
    slots: HashMap<String, String>,
    spoke: bool,
    note: Option<(&'static str, u32)>,
    on_road: bool,
    summit: bool,
    entries: Vec<Entry>,
    gates: Vec<Gate>,
    finished: bool,
}

const SAYS_FRAMES: u32 = 75;

impl Screen {
    fn new(start: Option<&World>) -> Screen {
        let gate = |name, at, when| Gate {
            name,
            at,
            when,
            frames: 0,
            first: None,
        };
        Screen {
            camp: start.map(wreck::Camp::wake),
            road: Road::default(),
            hints: HintBar::default(),
            dodge: view::hud::DodgeLesson::default(),
            hits: Hits::default(),
            numbers: HashSet::new(),
            run_up: false,
            slots: HashMap::new(),
            spoke: false,
            note: None,
            on_road: false,
            summit: false,
            entries: Vec::new(),
            gates: vec![
                gate(
                    "place banner's outer gate (composed above as 'place banner'; frames where it could show)",
                    "game/src/valley.rs:327",
                    "valley.on, no course standing, hunt not laid (speech hushes it)",
                ),
                gate(
                    "bag/morph lines ('Carrying: ...', 'Your morph: ...')",
                    "game/src/keep.rs:1157",
                    "valley.on, not the Underfall, hunt not laid, no course",
                ),
                gate(
                    "morph headline ('Morph: formless | hungry ...')",
                    "game/src/tended.rs:266",
                    "morph kept, no wreck camp, hunt not laid",
                ),
                gate(
                    "banner between rounds (a phase other than Fighting)",
                    "game/src/hud.rs:1155",
                    "phase is not Fighting",
                ),
                gate(
                    "dev readouts (class name, frame counter, stone ages)",
                    "game/src/hud.rs:1048 (dev_mode only)",
                    "dev mode, never on in a player's game",
                ),
            ],
            finished: false,
        }
    }

    /// Put a slot's line up (or take it down, with `None`). A line is recorded when the slot goes
    /// from empty to filled, or its skeleton changes.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, slot: &str, t: f32, src: &'static Src, text: Option<String>) {
        let Some(text) = text.filter(|t| !t.trim().is_empty()) else {
            self.slots.remove(slot);
            return;
        };
        let shape = skeleton(&text);
        if self.slots.get(slot) == Some(&shape) {
            return;
        }
        self.slots.insert(slot.to_string(), shape);
        self.record(t, src, text);
    }

    fn record(&mut self, t: f32, src: &'static Src, text: String) {
        let (kind, doubt) = match src.fixed {
            // Somebody speaking is story, even where a word in it names an act (a class's
            // blurb says "I dodge my own spells"): OTHER, and marked.
            Some(Kind::Other) if src.name.starts_with("spoken line") => (
                Kind::Other,
                (classify(&text).0 == Kind::Timing)
                    .then_some("story speech that names a timing act in passing: counted OTHER")
                    .or(src.doubt),
            ),
            Some(k) => (k, src.doubt),
            None => {
                let (k, d) = classify(&text);
                (k, d.or(src.doubt))
            }
        };
        self.entries.push(Entry {
            t,
            src,
            text,
            kind,
            doubt,
        });
    }

    fn gate(&mut self, i: usize, on: bool, t: f32) {
        if on {
            let g = &mut self.gates[i];
            g.frames += 1;
            g.first.get_or_insert(t);
        }
    }

    fn frame(&mut self, before: &World, inputs: [Input; sim::state::MAX_PLAYERS], w: &World) {
        let t = w.frame as f32 / 60.0;
        let class = w.players[0].class;

        // The two presses of the choosing key: the tape holds only the second, as a word.
        if let Some(c) = self.camp.as_mut()
            && sim::class::MOVERS
                .iter()
                .any(|&k| inputs[0].travel == Travel::step_up(k))
            && before.at_hunter(0).is_some()
        {
            c.choose(before);
            let ask = c.prompt(before);
            c.choose(before);
            self.put(
                "voice prompt",
                (w.frame.saturating_sub(1)) as f32 / 60.0,
                &PROMPT_VOICE,
                ask,
            );
        }
        if let Some(c) = self.camp.as_mut() {
            c.hear(w);
        }
        // The summit's voice and salvage belong to that map only (main.rs:9750).
        if w.arena == sim::arena::ArenaId::YARD {
            self.camp = None;
        }

        // Who is speaking: the wreck's camp, else the roadside hunter (voice.rs:268).
        let road = self.road.hear(w);
        let sim_says = self.camp.as_ref().and_then(|c| c.saying(w));
        let due = self.camp.is_some() && orders::due(w, 0).is_some();
        let speaking = sim_says.is_some() || road.is_some() || (due && self.spoke);
        match (sim_says, road) {
            (Some(s), _) => {
                self.spoke = true;
                self.put(
                    "speech",
                    t,
                    &SPEECH,
                    Some(format!("{}: {}", titled(s.who), s.says)),
                );
            }
            (None, Some((who, says))) => {
                self.spoke = true;
                self.put(
                    "speech",
                    t,
                    &SPEECH_ROAD,
                    Some(format!("{}: {says}", titled(who))),
                );
            }
            (None, None) => self.put("speech", t, &SPEECH, None),
        }
        // The prompt in the speech block, while somebody speaks.
        if sim_says.is_some() || road.is_some() {
            if road.is_some() && w.bred.first_hunt == FirstHunt::HarrowNotched {
                self.put("voice prompt", t, &PROMPT_NOTCH, Some("First notch".into()));
            } else if let Some(c) = self.camp.as_ref() {
                if let Some(p) = c.prompt(w) {
                    self.put("voice prompt", t, &PROMPT_VOICE, Some(p));
                } else {
                    let key = orders::due(w, 0).and_then(|_| pickup_key(c, w));
                    self.put("voice prompt", t, &PROMPT_VOICE_KEY, key);
                }
            } else {
                self.put("voice prompt", t, &PROMPT_VOICE, None);
            }
        } else {
            self.put("voice prompt", t, &PROMPT_VOICE, None);
        }

        // The tiles and the line over them, hushed while somebody speaks (tiles.rs:150).
        let fighting = Road::fighting(w);
        let tiles = if fighting || speaking {
            [None; 4]
        } else {
            view::hud::tiles(w, 0)
        };
        for (i, tile) in tiles.iter().enumerate() {
            let text = tile
                .filter(|t| !t.name.is_empty() || !t.does.is_empty())
                .map(|t| format!("[{}] {} -- {}", t.key, t.name, t.does));
            self.put(&format!("tile {i}"), t, &TILE, text);
        }
        let line = if speaking {
            None
        } else if view::hud::under_seed(w, 0) {
            Some((&LINE_SEED, format!("[Space] {}", view::hud::SEED_CATCH)))
        } else if let Some(c) = self.camp.as_ref().filter(|_| class == Class::Recruit) {
            // novice::prompt (novice.rs:250): the wreck's key, the salve, else nothing.
            if w.players[0].health <= 0 {
                None
            } else if let Some(k) = pickup_key(c, w) {
                Some((&LINE_NOVICE, k))
            } else if c.salve_check(w).is_ok() {
                Some((&LINE_NOVICE, "[Z] Use salve".to_string()))
            } else {
                None
            }
        } else {
            Some((&LINE_VIEW, view::hud::line(w, 0, false)))
        };
        // The dodge lesson (tutorial.rs:54, tiles.rs:239).
        let landed = world::flash_landed(before, w, 0);
        let dodging = matches!(w.players[0].action, sim::state::Action::Dodge { .. });
        self.dodge.frame(dodging, landed);
        let dodge_said = self.dodge.said(w.frame, speaking);
        match (dodge_said, line) {
            (true, _) => self.put(
                "tile line",
                t,
                &DODGE,
                Some(view::hud::DodgeLesson::WORDS.to_string()),
            ),
            (false, Some((src, text))) => self.put("tile line", t, src, Some(text)),
            (false, None) => self.put("tile line", t, &LINE_VIEW, None),
        }

        // The top prompt in the yard (course_hud.rs:175), never hushed.
        self.put(
            "yard prompt",
            t,
            &YARD_PROMPT,
            yard_prompt(w).map(str::to_string),
        );

        // The defeat advice, in the valley text line (valley.rs:446), hushed while speaking.
        if let Some(why) = world::downed_by(before, w, 0) {
            self.note = Some((why, w.frame + 60 * 12));
        }
        let shown = self.note.filter(|(_, until)| w.frame < *until && !speaking);
        self.put(
            "defeat advice",
            t,
            &DEFEAT,
            shown.map(|(why, _)| why.to_string()),
        );

        let place = valley_text(w, 0);
        self.put(
            "place banner",
            t,
            &PLACE,
            (!speaking && !place.is_empty()).then_some(place),
        );

        self.course(before, w, t);
        self.hud(w, t, class);

        // Gates: what would show if the outermost condition held.
        let course = w.standing_course().is_some();
        self.gate(0, w.valley.on && !course && !w.harrow_hunt_laid(), t);
        self.gate(
            1,
            w.valley.on
                && w.arena != sim::arena::ArenaId::UNDERFALL
                && !w.harrow_hunt_laid()
                && !course,
            t,
        );
        self.gate(2, self.camp.is_none() && !w.harrow_hunt_laid(), t);
        self.gate(3, !matches!(w.phase, sim::state::Phase::Fighting), t);

        // The cover's line on the road to Harrowgate (opening.rs:229).
        let arrived = w.harrow_hunt_laid();
        let was = self.on_road;
        self.on_road = arrived && (self.summit || self.on_road);
        self.summit = self.camp.is_some() && sim::underfall::is(w.arena);
        if self.on_road && !was {
            self.record(
                t,
                &COVER,
                "Two days later, the relief party reaches Harrowgate.".to_string(),
            );
        }
    }

    /// The course panel, the hint bar and what sent a fighter back: the training yard.
    fn course(&mut self, _before: &World, w: &World, t: f32) {
        let Some(s) = w.standing_course() else {
            for slot in [
                "course name",
                "course clock",
                "course teach",
                "course back",
                "course keys",
                "hint bar",
            ] {
                self.slots.remove(slot);
            }
            self.finished = false;
            return;
        };
        let learning = w.harrow_hunt_laid() && s.time.is_none();
        let name = if learning {
            format!("{}   left {}", s.course.name, s.left)
        } else {
            let own = |c: &&sim::targets::Course| c.class == s.course.class;
            let all = sim::targetcourses::COURSES.iter().filter(own).count();
            let at = sim::targetcourses::COURSES[..s.number]
                .iter()
                .filter(own)
                .count();
            format!("The training yard\n{}   {} of {all}", s.course.name, at + 1)
        };
        self.put("course name", t, &COURSE_NAME, Some(name));
        self.put("course clock", t, &COURSE_CLOCK, Some(clock(s.clock)));
        let hint = self.hints.now(w);
        let bar = hint.is_some();
        let hint_line = hint.map(|(n, g)| hint_text(&n, &g));
        self.put("hint bar", t, &HINT_BAR, hint_line);
        let back = s
            .failed
            .filter(|(_, since)| *since < SAYS_FRAMES && s.time.is_none())
            .map(|(why, _)| sim::targets::says_after(s.course.slug, s.section, why).to_string());
        self.put("course back", t, &COURSE_BACK, back.clone());
        let teach = if back.is_some() || s.time.is_some() {
            None
        } else {
            let line = s.course.says(s.section);
            Some(if bar {
                line.find("If you").map_or("", |at| &line[at..]).to_string()
            } else {
                line.to_string()
            })
        };
        self.put("course teach", t, &COURSE_TEACH, teach);
        let keys = match sim::targets::steps_to_camp(w) {
            Some(1) => "Z  again    X  next    Shift+X  return to camp".to_string(),
            Some(n) => format!("Z  again    X  next    Shift+X  back ({n} to camp)"),
            None if s.time.is_some() => "X  next course      Z  again".to_string(),
            None => "Z  again    X  next    Shift+X  previous".to_string(),
        };
        self.put("course keys", t, &COURSE_KEYS, Some(keys));
        // The journey leaves the yard a frame after the last target breaks; what a player would
        // read at the finish is therefore static (course_hud.rs:392-455).
        if s.time.is_some() && !self.finished {
            self.finished = true;
            for text in [
                "New best time, {gold|silver|bronze|no} medal.   [or '{Gold|Silver|Bronze} medal.' / 'No medal.' on a slower run]",
                "{best|was} {seconds}    gold {seconds}  silver {seconds}  bronze {seconds}",
            ] {
                self.record(t, &FINISH, text.to_string());
            }
        }
    }

    /// Numbers over bodies, the run total, the meters' labels, the banner.
    fn hud(&mut self, w: &World, t: f32, class: Class) {
        let heaviest = (0..sim::moves::slots(class))
            .map(|kind| sim::moves::get(class, kind as u8).damage)
            .max()
            .unwrap_or(1);
        self.hits.frame(w, 0, heaviest);
        let now: HashSet<[u32; 5]> = self
            .hits
            .numbers(0.0)
            .map(|n| {
                [
                    n.at[0].to_bits(),
                    n.at[1].to_bits(),
                    n.at[2].to_bits(),
                    n.amount as u32,
                    u32::from(n.special) | (n.slot as u32) << 1,
                ]
            })
            .collect();
        let fresh: Vec<[u32; 5]> = now.difference(&self.numbers).copied().collect();
        for k in fresh {
            let special = k[4] & 1 == 1;
            let amount = k[3] as i32;
            let text = if special {
                format!("{amount}!")
            } else {
                amount.to_string()
            };
            self.record(t, &NUMBER, text);
        }
        self.numbers = now;
        let run = self.hits.run();
        if let Some(r) = run {
            if !self.run_up {
                self.record(t, &RUN, r.amount.to_string());
            }
        }
        self.run_up = run.is_some();

        let p = &w.players[0];
        let labels = [
            ("Balance", matches!(p.mechanic, Mechanic::Meter { .. })),
            (
                "Momentum",
                matches!(p.mechanic, Mechanic::Forms { .. })
                    && p.class == Class::Champion
                    && view::hud::champion_meters(p, false),
            ),
            (
                "Tempo",
                sim::state::tempo(p).is_some() && view::hud::champion_meters(p, false),
            ),
            ("Heart", p.class == Class::BloodMage),
        ];
        for (word, on) in labels {
            self.put(
                &format!("meter {word}"),
                t,
                &METER,
                on.then(|| word.to_string()),
            );
        }
        // The banner (hud.rs:1155): only the arm a hunt can reach; the rest is a gate.
        if let sim::state::Phase::RoundOver { winner, .. } = w.phase {
            let text = (winner != sim::state::QUARRY && winner != u8::MAX && w.hunting())
                .then(|| "the hunt is over".to_string());
            self.put("banner", t, &BANNER, text);
        } else {
            self.put("banner", t, &BANNER, None);
        }
    }
}

/// The opening's captions (`game/src/story.rs:100`), which play before the wake and so before
/// the route: `(who, line)` for each cue of a subtitle file.
pub fn captions(srt: &str) -> Vec<(String, String)> {
    srt.split("\n\n")
        .filter_map(|cue| {
            let mut lines = cue.lines().filter(|l| !l.trim().is_empty()).skip(1);
            lines.next()?.split_once(" --> ")?;
            let who = lines.next()?.trim().to_string();
            let said = lines.collect::<Vec<_>>().join(" ");
            Some((who, said))
        })
        .collect()
}

/// Run the journey for `class` and read the screen's text off its tape.
pub fn report(class: Class, train: bool, companion: bool) -> Result<Report, String> {
    let (log, tape) = crate::journey::travel(class, train, false, companion)?;
    read(class, &log, &tape)
}

/// The same, off a tape already walked.
pub fn read(class: Class, log: &str, tape: &Tape) -> Result<Report, String> {
    let start = tape.world()?;
    let mut books = regions::Ledger::for_tape(tape, &start, false);
    let mut screen = Screen::new(Some(&start));
    let end = tape.play(&mut books, |before, inputs, after| {
        screen.frame(before, inputs, after);
    })?;
    let seconds = end.frame as f32 / 60.0;
    let mut opening = captions(include_str!("../../../docs/world/intro/scene/column.srt"));
    opening.extend(captions(include_str!(
        "../../../docs/world/intro/scene/bowl.srt"
    )));
    let heard: HashSet<&str> = screen
        .entries
        .iter()
        .filter(|e| e.src.name.starts_with("spoken line"))
        .map(|e| e.text.as_str())
        .collect();
    let mut unheard: Vec<String> = camp::LINES
        .iter()
        .map(|l| format!("{}: {}", titled(l.who), l.says))
        .filter(|t| !heard.contains(t.as_str()))
        .collect();
    for c in sim::class::MOVERS.iter().filter(|c| **c != class) {
        if let Some(h) = camp::hunter(*c) {
            unheard.push(format!("{}: {}", titled(c.name()), h.says));
        }
    }
    Ok(Report {
        class: class.name(),
        unheard,
        entries: screen.entries,
        stretches: stretches(log, seconds),
        gates: screen.gates,
        seconds,
        opening,
    })
}

/// What this tool cannot see, and how each is handled.
pub fn cannot_see() -> [&'static str; 8] {
    [
        "Layout, size and legibility: which line is on screen together with which, font sizes, wrapping (game/src/typeface.rs, tiles.rs). Lines are listed as composed.",
        "The speech block's fade (voice.rs FADE): tiles, the line and the defeat advice are modelled as hidden exactly while somebody speaks, not for the fade's tail.",
        "The cover (opening.rs): its 'Two days later ...' line shows only while the view is built and warmed; its duration depends on the machine. Listed once, at arrival.",
        "The loading marks ('. . .'), and dev-mode lines, which a player's game does not show.",
        "Egui menus, the bag (B), the pause menu, the landing screen and the settings: not on the route.",
        "Morph lines: the '[X] Pick up' / '[F] Offer food' prompts need the game's tended::Kept (parts lying about); they exist only on the Underfall with a morph that has dropped parts, and none drop on this route.",
        "camp_note (game/src/main.rs:9242-9736: 'Taking the Spear.', 'Your weapon is cracked ...', 'The spear splinters.'): set and cleared by the game but read by nothing (grep, 2027-01-02): dead text, not counted. morph_note IS drawn (game/src/tended.rs:297, in the morph panel) and is not shown on this route.",
        "Pictures (the purple lane, the diamond marks, the hunter's gesture, beams of light): not text, not counted, and the point of the owner's question.",
    ]
}

// ---------------------------------------------------------------------------------------------
// Printing
// ---------------------------------------------------------------------------------------------

fn stretch_of(stretches: &[Stretch], t: f32) -> usize {
    stretches
        .iter()
        .position(|s| t < s.end - 0.06 || (s.name.starts_with('6') && t <= s.end + 0.06))
        .unwrap_or(stretches.len().saturating_sub(1))
}

impl Report {
    fn count(&self, pick: impl Fn(&Entry) -> bool) -> [usize; 3] {
        let mut n = [0; 3];
        for e in self.entries.iter().filter(|e| pick(e)) {
            n[e.kind as usize] += 1;
        }
        n
    }

    /// The totals and the stretch table alone: the head of [`Report::text`].
    pub fn brief(&self) -> String {
        let all = self.text(false);
        let cut = all.find("THE OTHER LINES, verbatim").unwrap_or(all.len());
        all[..cut].to_string()
    }

    /// The whole report as text. `all` lists every line; otherwise the OTHER lines and the lines in
    /// doubt.
    pub fn text(&self, all: bool) -> String {
        let mut o = String::new();
        let _ = writeln!(
            o,
            "Screen text on the first-hour route, {} ({:.0} s = {:.1} min). Times are seconds, as `tell journey` prints them.",
            self.class,
            self.seconds,
            self.seconds / 60.0
        );
        let _ = writeln!(
            o,
            "Kinds: QUANTITY = number/label for a bar, count, timer; TIMING = first-time instruction on when/how to act; OTHER = everything else (story, naming, explanation, directions, advice)."
        );
        let _ = writeln!(
            o,
            "Evidence: observed = a sim/view function was called here; mirrored = game-only composer restated here (cited); STATIC = read from source, timed by a milestone or not at all.\n"
        );

        let total = self.count(|_| true);
        let _ = writeln!(
            o,
            "TOTALS (one per appearance): {} lines: QUANTITY {}, TIMING {}, OTHER {}.",
            self.entries.len(),
            total[0],
            total[1],
            total[2]
        );
        for how in [How::Observed, How::Mirrored, How::Static] {
            let n = self.count(|e| e.src.how == how);
            let _ = writeln!(
                o,
                "  {:8}: QUANTITY {:3}  TIMING {:3}  OTHER {:3}",
                how.word(),
                n[0],
                n[1],
                n[2]
            );
        }
        let distinct = |kind: Kind| {
            self.entries
                .iter()
                .filter(|e| e.kind == kind)
                .map(|e| skeleton(&e.text))
                .collect::<HashSet<_>>()
                .len()
        };
        let _ = writeln!(
            o,
            "  distinct texts (a tile back up after a speech counts once): QUANTITY {}, TIMING {}, OTHER {}.",
            distinct(Kind::Quantity),
            distinct(Kind::Timing),
            distinct(Kind::Other)
        );
        let unsure = self.entries.iter().filter(|e| e.doubt.is_some()).count();
        let _ = writeln!(
            o,
            "  lines with a standing doubt about their class: {unsure} (marked `?` below).\n"
        );

        let _ = writeln!(o, "PER STRETCH (lines per minute of the stretch):");
        let _ = writeln!(
            o,
            "  {:50} {:>7} {:>5} {:>5} {:>5} {:>5} {:>6} {:>6}",
            "stretch", "secs", "all", "QUAN", "TIME", "OTHR", "/min", "oth/m"
        );
        for (i, s) in self.stretches.iter().enumerate() {
            let n = self.count(|e| stretch_of(&self.stretches, e.t) == i);
            let secs = (s.end - s.start).max(0.001);
            let sum: usize = n.iter().sum();
            let _ = writeln!(
                o,
                "  {:50} {:7.1} {:5} {:5} {:5} {:5} {:6.1} {:6.1}",
                s.name,
                secs,
                sum,
                n[0],
                n[1],
                n[2],
                sum as f32 * 60.0 / secs,
                n[2] as f32 * 60.0 / secs,
            );
        }
        let _ = writeln!(
            o,
            "  {:50} {:7.1} {:5} {:5} {:5} {:5} {:6.1} {:6.1}\n",
            "whole route",
            self.seconds,
            self.entries.len(),
            total[0],
            total[1],
            total[2],
            self.entries.len() as f32 * 60.0 / self.seconds,
            total[2] as f32 * 60.0 / self.seconds
        );

        let row = |o: &mut String, e: &Entry| {
            let _ = writeln!(
                o,
                "{:7.1}s  {:8} {:8} {}  [{}]  \"{}\"",
                e.t,
                e.kind.word(),
                e.src.how.word(),
                if e.doubt.is_some() { "?" } else { " " },
                e.src.name,
                e.text.replace('\n', " / ")
            );
        };
        if all {
            let _ = writeln!(o, "EVERY LINE, in time order:");
            let mut list: Vec<&Entry> = self.entries.iter().collect();
            list.sort_by(|a, b| a.t.total_cmp(&b.t));
            for e in list {
                row(&mut o, e);
            }
            o.push('\n');
        }
        let _ = writeln!(
            o,
            "THE OTHER LINES, verbatim (the candidates for pictures), in time order:"
        );
        let mut list: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Other)
            .collect();
        list.sort_by(|a, b| a.t.total_cmp(&b.t));
        for e in &list {
            row(&mut o, e);
        }
        o.push('\n');
        let _ = writeln!(o, "THE OTHER LINES, each text once:");
        let mut seen = HashSet::new();
        for e in list.iter().filter(|e| seen.insert(e.text.clone())) {
            let _ = writeln!(o, "  [{}] \"{}\"", e.src.name, e.text.replace('\n', " / "));
        }
        o.push('\n');
        let _ = writeln!(
            o,
            "SAID AT THE SUMMIT TO A PLAYER WHO LINGERS, NOT HEARD BY THIS ROUTE (static, from the tables; all OTHER, not in the totals): {}",
            self.unheard.len()
        );
        for u in &self.unheard {
            let _ = writeln!(o, "           \"{u}\"");
        }
        o.push('\n');
        let _ = writeln!(o, "LINES WHOSE CLASS IS IN DOUBT (`?`), and why:");
        let mut why: Vec<(&'static str, &'static str, usize)> = Vec::new();
        for e in self.entries.iter().filter(|e| e.doubt.is_some()) {
            let d = e.doubt.unwrap_or("");
            match why.iter_mut().find(|w| w.0 == e.src.name && w.1 == d) {
                Some(w) => w.2 += 1,
                None => why.push((e.src.name, d, 1)),
            }
        }
        for (name, d, n) in why {
            let _ = writeln!(o, "  {n:3} x [{name}]: {d}");
        }
        o.push('\n');

        let _ = writeln!(
            o,
            "GATES: text the game composes only under a condition, evaluated on every frame of the route (frames where it held; 0 = never shown here):"
        );
        for g in &self.gates {
            let _ = writeln!(
                o,
                "  {:3} frames{}  {}  ({}; when: {})",
                g.frames,
                g.first
                    .map_or(String::new(), |t| format!(", first at {t:.1}s")),
                g.name,
                g.at,
                g.when
            );
        }
        o.push('\n');
        let _ = writeln!(
            o,
            "STATIC, NOT TIMED (game/src/course_hud.rs:201 `wants`, shown for a second while a wrong blow shakes a target; the good runner never makes one): 'Use/Tap/Hold the {{left|middle|right}} button to hit that target[ with the sword|hammer|spear].', 'Tap the {{b}} button twice, then hold it, ...', 'Press the {{b}} button in the air ...', 'Press Space with the {{b}} button ...', 'Press the {{b}} button again as the bar reaches the gold ...', 'Blow wind through a flame with the {{b}} button ...'. All TIMING."
        );
        let _ = writeln!(
            o,
            "BEFORE THE ROUTE (game/src/story.rs:100, the opening film's captions; the journey starts at the wake): {} captions, all OTHER (story speech):",
            self.opening.len()
        );
        for (who, said) in &self.opening {
            let _ = writeln!(o, "           {who}: \"{said}\"");
        }
        o.push('\n');
        let _ = writeln!(o, "WHAT THIS TOOL CANNOT SEE:");
        for c in cannot_see() {
            let _ = writeln!(o, "  - {c}");
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_labels_are_quantities() {
        for t in [
            "3.52",
            "1234!",
            "left 3",
            "best -- gold 1.20 silver 2.00 bronze 3.00",
            "sent back 2",
        ] {
            assert_eq!(classify(t).0, Kind::Quantity, "{t}");
        }
    }

    #[test]
    fn instructions_about_when_and_how_are_timing() {
        for t in [
            "Step out of the purple lane, then strike while it is spent.",
            "Keep clear of its forefeet, then strike while it is spent.",
            "Back off when it rears, then dodge the slam.",
            "[Shift] dodge",
            "Hold the left button to hit that target.",
            "Jump without attacking to catch the pod",
        ] {
            assert_eq!(classify(t).0, Kind::Timing, "{t}");
        }
    }

    #[test]
    fn story_and_naming_are_other() {
        for t in [
            "Recruit! Arm yourself. The wagon, down on your right.",
            "See the waterfall? The stones beside it go all the way up. It's the only way out.",
            "That's a kill. The country's yours. Bring back what you find.",
            "Over the rise, grazing by the stream. Bring me a plate from the big one.",
            "Two days later, the relief party reaches Harrowgate.",
        ] {
            assert_eq!(classify(t), (Kind::Other, None), "{t}");
        }
    }

    #[test]
    fn a_cue_inside_a_story_line_is_marked_in_doubt() {
        let (kind, doubt) = classify("Recruit, on the cart. Hold on!");
        // "hold on" is a plea, not an instruction about timing: no cue matches, so it is OTHER.
        assert_eq!((kind, doubt), (Kind::Other, None));
        let (kind, doubt) = classify("Recruit: dodge when it charges.");
        assert_eq!(kind, Kind::Timing);
        assert!(doubt.is_some());
    }

    #[test]
    fn a_number_changing_is_one_line() {
        assert_eq!(skeleton("Pillars   left 3"), skeleton("Pillars   left 2"));
        assert_eq!(skeleton("3.52"), skeleton("14.01"));
        assert_ne!(skeleton("left 3"), skeleton("right 3"));
    }

    #[test]
    fn a_slot_counts_once_per_appearance() {
        let mut s = Screen::new(None);
        s.put("a", 1.0, &LINE_VIEW, Some("[X] Take Spear".into()));
        s.put("a", 1.1, &LINE_VIEW, Some("[X] Take Spear".into()));
        s.put("a", 2.0, &LINE_VIEW, None);
        s.put("a", 3.0, &LINE_VIEW, Some("[X] Take Spear".into()));
        s.put("b", 3.0, &COURSE_NAME, Some("Pillars   left 3".into()));
        s.put("b", 4.0, &COURSE_NAME, Some("Pillars   left 2".into()));
        assert_eq!(s.entries.len(), 3);
        assert_eq!(s.entries[1].t, 3.0);
    }

    #[test]
    fn stretches_are_read_off_the_journey_notes() {
        let log = "Story simulation.\n   0.0s  I wake.\n  10.0s  I leave the little creature by the wagon.\n  50.0s  The last lift carries me up.\n  80.0s  I confirm the offer and become the Champion.\n 100.0s  Shift+X returns me to camp alone.\n 140.0s  The quarry winds up to charge.\n 150.0s  I keep walking into attacks. I fall.\n 151.0s  Back on my feet.\n 200.0s  The quarry falls 20 s after I fell.\n 230.0s  I show the plate.\n";
        let s = stretches(log, 240.0);
        assert_eq!(s.len(), 8);
        assert_eq!((s[0].start, s[0].end), (0.0, 10.0));
        assert_eq!((s[2].start, s[2].end), (50.0, 80.0));
        assert_eq!((s[7].start, s[7].end), (200.0, 240.0));
        assert_eq!((s[5].start, s[5].end), (140.0, 150.0));
    }

    #[test]
    fn hints_read_as_the_bar_draws_them() {
        let text = hint_text(
            "Dash",
            &[
                Glyph::Key("Shift"),
                Glyph::Then,
                Glyph::Hold(sim::targets::Click::Left),
            ],
        );
        assert_eq!(text, "Dash: [Shift] then [mouse L] hold");
    }

    #[test]
    fn captions_are_read_from_a_subtitle_file() {
        let c = captions(
            "1\n00:00:00,100 --> 00:00:01,666\nDACE\nMaren. The ground's warm.\n\n2\n00:00:01,850 --> 00:00:03,733\nMAREN\nThere she is.\n",
        );
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], ("DACE".into(), "Maren. The ground's warm.".into()));
    }
}

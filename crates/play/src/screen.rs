//! **`--sight screen`: a fight told with what the screen and the speakers
//! carry, and nothing else** (docs/context/first-hour/evidence-screen-mode.md).
//!
//! The game puts no move names, frame counts, creature health numbers or armour
//! shares in front of a player, so in this mode the tester is given none: bars
//! are a share in words, sounds are what they sound like, the first hunt's
//! quarry is told by its pose (`pose.rs`), and the numbers that stay are the ones
//! the HUD shows -- the blows you deal and their running total, which are
//! `view::hits`' own.
//!
//! **And fought by the tester's hands**: in a fight ([`Session::in_fight`]) the
//! bots are refused, because they read the world directly. A reply comes back no
//! sooner than [`hunt::REACTION`] frames after something new was there to be seen,
//! and a press that begins sooner than that is written to the run's log, never
//! dropped and never mentioned.
//!
//! Without the mode nothing here runs, and every reply is what it was.

use sim::critter::is as cs;
use sim::input::Input;
use sim::{Fx, V3, World};

use crate::observe::{Ent, View};
use crate::pose::{self, Pose, Seen};
use crate::{Ev, Kind, Session, bearing_text, err, flat_gap, m};

/// A reply waits this long after something new is seen, and a press sooner is
/// early: the scripted hunter's own delay.
const REACTION: u32 = hunt::REACTION as u32;
/// A fight is on for this long after the last sign of one (ten seconds).
const FIGHT_FOR: u32 = 600;
/// The most a reply is held back in one go, frames, however much goes on.
const HOLD: u32 = 90;
/// Event lines in one reply.
const LINES: usize = 24;

/// The help of this mode. Lines kept from the whole help are only those of a
/// session's own things (`§` tags, `Session::help`).
const HELP: &str = "\
play: one command per line (`;` joins several). Time passes ONLY when you spend it (step, raw, a walk).
In this mode you are told what a player's screen and speakers give, and a fight is fought with your own presses.
SETUP   list | start <scn> [class] | start harrowgate [class]: arrive at camp after the first job
        kit: your buttons | save <path> | score | help
SEE     obs (o) | eye [WxH]
TIME    step <n|2s> [wake]        wait, no buttons (n is sixtieths of a second)
        raw <keys> <n|2s> [wake]  hold keys, e.g. raw w+lmb 30 ; raw w+dodge 6
        `wake` stops it when something happens. When something new shows, the reply
        comes back once a person could have taken it in, which can be a little after you asked:
        a direction key you were holding stays down until then, and nothing else does.
LOOK    look <yaw> [pitch] (deg; yaw 0=+x, 90=+z, clockwise from above; pitch<0 = down)
        look +20 (turn right 20) | look -20 | look at <id|near|landmark> | look at <x> <z> | look round
        a hand turns over time, so a look arrives over the next moments (an attack in `raw` waits for it)
        keys are relative to the look: w=forward a=left s=back d=right
KEYS    w a s d jump dodge(shift) crouch lmb rmb mmb; `-` = none
WALK    out of a fight: go <target> [swim] [30s] | climb <target> [30s] | do goto <x> <z> [60s] |
        do approach <id> | hop [at <x> <z>] ... | go on
        target: a creature's id, a name from the `landmarks:` line, `down`, or <x> <z>. A bot walks
        over ground that has been on your screen, and stops and says why. `hops` lists your jumps.
        hop [at <x> <z>] [run 3m|0.5s] [hold 0.6s] [left|right|back] [air <dir> [after 0.3s]] [dodge [0.3s]]
FIGHT   while a creature in front of you is after you, or blows are landing, there is no bot: raw, step
        and look are all there is. Walking by `go` comes back when it is over.
WAKE    wake                 show; wake +dealt -new
        what stops a `wake`d step: hit, seen (something moves or marks the floor), heard, new, kill,
        dead, fell, won, loot; `dealt` (your blows landing) only if you ask
REPLY   `ev <what> ...` lines in the order they came, then ONE observation, then
        `woke: <reason> t=<clock> your bar ... [foes= nearest=] [why=] [ev=]`
OBS     `b3 a four-legged creature, about 5 m d6.1 R25 its bar about six tenths, head up`: id, name, distance (m),
        bearing from the look (R/L degrees, 180=behind), its health bar, and how it stands or moves.
        Only what is on your screen is listed. floor: a mark lying on the ground, and whether you stand in it.
        snd: what you heard, how near, and from where.
        A blow of yours that lands shows its number over the body, and a running total while they keep landing.
        A blow you take shows no number: your bar drops.
        Bars are told to the nearest tenth, and the pale slice a big blow has just taken with them.
STRIP   strip [run]: your replies, numbered. note <n> <text> | shot <n>: picture n again
STDIN   each reply ends with a line `.` .";

/// A press that began before a hand could have answered what had just shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Early {
    /// The world's frame it was pressed on.
    pub frame: u32,
    pub key: &'static str,
    /// Frames after the thing was first on the screen.
    pub after: u32,
    /// What had shown: `mark` (on the floor), `windup` (of another creature), or
    /// the first quarry `drawn`, `loosed` or `sagging`.
    pub of: &'static str,
}

/// **One thing to answer**: a blow coming, by whatever sign of it was first on the
/// screen, or an opening. Each is answered once by a button and once by the feet.
#[derive(Clone, Copy, Debug)]
struct Threat {
    at: u32,
    of: &'static str,
    /// A blow coming (dodged, jumped or stepped out of), or an opening (struck).
    coming: bool,
    /// When its mark on the floor was first seen, if it has one: what the feet
    /// answer.
    floor: Option<u32>,
    /// The command line it was first seen in.
    line: u32,
    pressed: bool,
    stepped: bool,
}

/// One creature of a fight, by the slot its bar is kept in.
#[derive(Clone, Copy, Debug)]
struct Foe {
    slot: usize,
    key: u32,
    /// The last frame it was seen after you, and the last a blow passed.
    seen: Option<u32>,
    blow: Option<u32>,
}

/// What the mode remembers.
pub(crate) struct Screen {
    /// The pose last told of each live slot, and when the move it is in shows.
    told: [Pose; sim::breed::world::LIVE],
    seen: [Option<Seen>; sim::breed::world::LIVE],
    /// Which way each walks, and whether it has been told since its last move.
    going: [Option<&'static str>; sim::breed::world::LIVE],
    gone: [bool; sim::breed::world::LIVE],
    /// The mark of each one's blow on the floor as last told: lying there, then red.
    floor: [Option<bool>; sim::breed::world::LIVE],
    /// Its body has been on the screen on every frame since that mark was told.
    kept: [bool; sim::breed::world::LIVE],
    /// The other bodies last seen winding up.
    winding: Vec<Ent>,
    /// Frames on which something new was first seen, and what: the last few.
    fresh: Vec<(u32, &'static str)>,
    /// What there is to answer, oldest first: the last few.
    threats: Vec<Threat>,
    /// This slot's move has had its warning counted.
    warned: [bool; sim::breed::world::LIVE],
    /// Command lines run.
    line: u32,
    /// The direction keys the command running holds down.
    pub(crate) ways: u16,
    /// Who there has been a fight with, and whether one is on.
    foes: Vec<Foe>,
    fight: bool,
    /// The bars' memory and what they show: every creature's, and your own.
    bars: Box<view::bars::Memory>,
    fills: [Option<view::bars::Fill>; view::bars::SLOTS],
    own: Box<view::bars::Memory>,
    own_fill: Option<view::bars::Fill>,
    /// The first hunt's animal mending (its health rising in small steps): the health
    /// it began from, its last health, and the frame its last rise was seen on. The
    /// game draws the part it has got back green on its bar (claude/first-hour-fights):
    /// it stays until the animal is hit again or made whole, and breathes while rising.
    mend: Option<(i32, i32, u32)>,
    /// The buttons the world was last sent.
    bits: u16,
    /// A bot's walk is pressing the keys, not the tester.
    pub(crate) walked: bool,
    /// Presses of a dodge, an attack or a jump, and those that were early.
    presses: u32,
    pub(crate) early: Vec<Early>,
    /// Presses begun in the very command line their threat first showed in.
    chained: u32,
    /// The HUD's numbers: what a run of blows adds up to.
    hits: Box<view::hits::Hits>,
}

impl Screen {
    pub(crate) fn new() -> Screen {
        Screen {
            told: [Pose::Level; sim::breed::world::LIVE],
            seen: [None; sim::breed::world::LIVE],
            going: [None; sim::breed::world::LIVE],
            gone: [true; sim::breed::world::LIVE],
            floor: [None; sim::breed::world::LIVE],
            kept: [false; sim::breed::world::LIVE],
            winding: Vec::new(),
            fresh: Vec::new(),
            threats: Vec::new(),
            warned: [false; sim::breed::world::LIVE],
            line: 0,
            ways: 0,
            foes: Vec::new(),
            fight: false,
            bars: Box::default(),
            fills: [None; view::bars::SLOTS],
            own: Box::default(),
            own_fill: None,
            mend: None,
            bits: 0,
            walked: false,
            presses: 0,
            early: Vec::new(),
            chained: 0,
            hits: Box::default(),
        }
    }

    fn show(&mut self, frame: u32, what: &'static str) {
        self.fresh.push((frame, what));
        if self.fresh.len() > 32 {
            self.fresh.drain(..16);
        }
    }

    /// The first sign of a blow coming, or an opening, to be answered.
    fn threat(&mut self, at: u32, of: &'static str, coming: bool) {
        self.threats.push(Threat {
            at,
            of,
            coming,
            floor: (of == "mark").then_some(at),
            line: self.line,
            pressed: false,
            stepped: false,
        });
        if self.threats.len() > 32 {
            self.threats.drain(..16);
        }
    }

    /// A sign of this slot's blow: a threat the first time, and its mark on the
    /// floor whenever that is first seen. Whether it was the first.
    fn sign(&mut self, slot: usize, at: u32, of: &'static str) -> bool {
        let first = !std::mem::replace(&mut self.warned[slot], true);
        if first {
            self.threat(at, of, true);
        } else if of == "mark"
            && let Some(t) = self.threats.iter_mut().rev().find(|t| t.coming)
        {
            t.floor.get_or_insert(at);
        }
        first
    }
}

/// **A health bar, as the eye has it: to the nearest tenth, and no finer.** Over
/// a creature the game's bar is 46 pixels wide and 4 tall on a screen 760 tall
/// (`view::bars::SLIM`): a tenth of it is 4.6 pixels, about the bar's own height,
/// which can be seen and named; a twentieth is two, which moves but cannot be
/// told from its neighbours without a scale to read it by, and there is none.
/// (docs/context/first-hour/evidence-screen-mode.md, "The bars".)
pub(crate) fn bar_word(health: i32, full: i32) -> &'static str {
    let share = health.max(0) as f32 / full.max(1) as f32;
    match (share, tenths(share)) {
        (s, _) if s <= 0.0 => "empty",
        (s, _) if s >= 1.0 => "full",
        (_, 0) => "nearly empty",
        (_, 10) => "nearly full",
        (_, n) => TENTHS[n - 1],
    }
}

const TENTHS: [&str; 9] = [
    "about a tenth",
    "about a fifth",
    "about three tenths",
    "about four tenths",
    "about half",
    "about six tenths",
    "about seven tenths",
    "about eight tenths",
    "about nine tenths",
];

fn tenths(share: f32) -> usize {
    (share.clamp(0.0, 1.0) * 10.0).round() as usize
}

/// The pale slice a blow just took, where it is long enough to be measured; the
/// three pixels the game gives any blow (`view::bars::GHOST_LEAST`) say no more
/// than that it landed, which the event does.
fn slice_word(fill: Option<view::bars::Fill>) -> String {
    let n = fill.map_or(0, |f| tenths(f.ghost - f.share));
    match n {
        0 => String::new(),
        n => format!(
            ", a pale slice of {} just lost",
            TENTHS.get(n - 1).copied().unwrap_or("the whole bar")
        ),
    }
}

/// Which way, off the look: for a blow or a sound.
fn way(deg: f32) -> &'static str {
    match deg {
        d if d.abs() < 22.5 => "in front",
        d if d.abs() > 157.5 => "behind",
        d if d < -112.5 => "behind-left",
        d if d > 112.5 => "behind-right",
        d if d < -67.5 => "the left",
        d if d > 67.5 => "the right",
        d if d < 0.0 => "front-left",
        _ => "front-right",
    }
}

fn nearness(metres: f32) -> &'static str {
    match metres {
        d if d < 8.0 => "near",
        d if d < 25.0 => "some way off",
        _ => "far off",
    }
}

/// What a sound sounds like, off its patch's name: its kind, never its length.
fn sound(name: &str) -> String {
    let mut w = name.split_whitespace();
    let first = w.next().unwrap_or("");
    match first {
        "step" => format!("footfalls on {}", w.next().unwrap_or("the ground")),
        "growl" => "a growl".into(),
        "roar" => "a roar".into(),
        "rumble" => "a rumble".into(),
        "scraping" => "a scraping snarl".into(),
        "short" => "a short snarl".into(),
        "rattling" => "plates rattling".into(),
        "creaking" => "plates creaking".into(),
        "double" => "a double clack".into(),
        "dry" => "a dry rasp".into(),
        "air" | "gust" => "air rushing".into(),
        "breath" => "a breath out".into(),
        "windup" | "swing" => "a whoosh".into(),
        "flesh" | "hide" => "a thud".into(),
        "plate" | "shield" => "a hard knock".into(),
        "ring" => "a ringing".into(),
        "scrape" => "something scraping".into(),
        "crackle" => "crackling".into(),
        "wet" => "a wet sound".into(),
        "shot" | "spent" | "dive" => "a splash".into(),
        m @ ("stone" | "rock" | "earth" | "grass" | "sand" | "snow" | "ash" | "peat" | "water"
        | "wood") => format!("a knock on {m}"),
        "foley" if name.contains("Blow") => "a dull knock".into(),
        _ => "a sound".into(),
    }
}

/// The words the Brackenmaw's wounds are shown in (`brackenmaw::wounds`).
const WOUNDS: [&str; 3] = [
    "bleeding, favouring a foreleg",
    "badly hurt, sagging",
    "nearly done, dragging itself",
];

/// What the default mode says of a body that a screen shows as it is said: whole,
/// or the start of it.
const SHOWN: [&str; 26] = [
    "prowl",
    "running",
    "walking",
    "standing",
    "scattering",
    "parting round you",
    "under the ground",
    "crowded over a dead body",
    "head-down",
    "head-up",
    "head-low-over-the-fallen",
    "frozen flat",
    "stalking low",
    "rushing",
    "dragging its kill",
    "feeding",
    "head up, facing you",
    "limping away, bleeding",
    "lying still, flank heaving",
    "left button lit",
    "middle button lit",
    "right button lit",
    "straw",
    "crossed",
    "(last seen)",
    "far (",
];
/// The starts of `Session::stalk_text`'s sentences.
const STALKS: [&str; 4] = [
    "head down on the ground",
    "creeping",
    "standing still",
    "walking at",
];

/// **A body's state in the mode's words, or nothing.** A word this does not know is
/// the simulation's, and is dropped: never passed through.
fn state_words(doing: &str) -> Option<String> {
    let base = doing.split(" -- ").next().unwrap_or(doing);
    let wound = WOUNDS.into_iter().find(|w| base.contains(w));
    let marks = base.rsplit(", ").next().filter(|p| {
        p.strip_suffix(" marks")
            .is_some_and(|n| n.parse::<u8>().is_ok())
    });
    let mut body = base;
    if let Some(marks) = marks {
        body = body.trim_end_matches(marks).trim_end_matches(", ");
    }
    if let Some(wound) = wound {
        body = body.trim_end_matches(wound).trim_end_matches(", ");
    }
    let body = match body.split_whitespace().next().unwrap_or("") {
        "WINDUP" => "winding up",
        "STRIKING" => "striking",
        "recovering" => "still, after a blow",
        "flinch" => "flinching",
        "STUMBLED" => "stumbling",
        "TOPPLED" => "down on its side",
        "climb" => "climbing",
        _ if SHOWN.contains(&body)
            || body.starts_with("far (")
            || STALKS.iter().any(|s| body.starts_with(s)) =>
        {
            body
        }
        _ => "",
    };
    let said: Vec<&str> = [Some(body).filter(|b| !b.is_empty()), wound, marks]
        .into_iter()
        .flatten()
        .collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// What the other creatures do, without the names and the counts the default
/// mode gives.
fn plain(doing: &str) -> String {
    let mut out = state_words(doing).unwrap_or_default();
    if let Some((_, floor)) = doing.split_once(" -- ") {
        if !out.is_empty() {
            out.push_str("; ");
        }
        out.push_str(match floor.split_whitespace().nth(1) {
            Some("floor") => "the floor shivers in a ring",
            Some("line") => "a line churns along the floor from it",
            Some("slab") => "a slab flies from it, a mark on the floor",
            _ => "it holds a slab at its chest, a mark on the floor",
        });
        if floor.contains("you are on") {
            out.push_str(", you are on it");
        }
    }
    out
}

/// What a fighter's own body is seen doing.
fn action_word(a: sim::state::Action) -> &'static str {
    use sim::state::Action;
    match a {
        Action::Free => "free",
        Action::Startup { .. } => "drawing back a blow",
        Action::Active { .. } => "striking",
        Action::Recovery { .. } => "following through",
        Action::Guard { .. } => "guarding",
        Action::BlockStun { .. } => "rocked behind your guard",
        Action::HitStun { .. } => "reeling",
        Action::Stagger { .. } => "staggering",
        Action::Dodge { .. } => "rolling",
        Action::Held { .. } => "held fast",
        Action::Channel { .. } => "holding a blow back",
    }
}

fn key_name(bit: u16) -> &'static str {
    match bit {
        Input::SHIFT => "dodge",
        Input::SPACE => "jump",
        Input::LEFT => "lmb",
        Input::RIGHT => "rmb",
        Input::MIDDLE => "mmb",
        Input::W => "w",
        Input::A => "a",
        Input::S => "s",
        _ => "d",
    }
}

/// The direction keys: what a reply held back keeps down.
const WAYS: [u16; 4] = [Input::W, Input::A, Input::S, Input::D];
const ALL_WAYS: u16 = Input::W | Input::A | Input::S | Input::D;
const EVADES: u16 = Input::SHIFT | Input::SPACE;

const PRESSES: [u16; 5] = [
    Input::SHIFT,
    Input::SPACE,
    Input::LEFT,
    Input::RIGHT,
    Input::MIDDLE,
];

/// **What a blow of the first quarry paints on the floor**, as the game draws it
/// (`game::spoor`).
struct Mark {
    /// `lane`, `disc` or `fan`.
    shape: &'static str,
    /// Where it lies, by the body.
    place: &'static str,
    /// Red: the blow is out.
    live: bool,
    /// Whether you stand in it, and whether any of it is on the screen.
    on: bool,
    shown: bool,
}

impl Mark {
    fn said(&self) -> String {
        format!(
            "{} {} on the floor {}{}",
            colour(self.live),
            self.shape,
            self.place,
            stood(self.on)
        )
    }
}

impl Session {
    /// `--sight screen`: a fight told and fought as from the screen.
    pub fn set_screen(&mut self, on: bool) {
        self.screen = on.then(Screen::new);
    }

    pub(crate) fn screen_on(&self) -> bool {
        self.screen.is_some()
    }

    /// The early presses so far (the run's log has them as `REACTION early press`).
    pub fn early_presses(&self) -> &[Early] {
        self.screen.as_ref().map_or(&[], |s| &s.early)
    }

    pub(crate) fn screen_help(&self, whole: &str, kept: &str) -> String {
        // What a session's own things say is theirs (the wreck's, the morph's):
        // the lines of the whole help its tags bring in, and no others.
        let plain: Vec<&str> = kept.lines().collect();
        let mut out = HELP.to_string();
        for l in whole.lines().filter(|l| !plain.contains(l)) {
            out.push('\n');
            out.push_str(l);
        }
        out
    }

    // ------------------------------------------------------------------
    // The hands
    // ------------------------------------------------------------------

    /// **In a fight**: a creature is alive within the forty metres of
    /// `view::bars::RANGE`, and in the last ten seconds either a blow passed between
    /// you and it, or it was on your screen wearing the game's fighting bar
    /// (`view::bars::Creature::{hunting, fighting}`) and it wears it still. Over the
    /// moment the last of them falls, is left forty metres behind or gives you up,
    /// and when you fall. What you killed, and what you built, hold nothing.
    pub fn in_fight(&self) -> bool {
        self.screen.as_ref().is_some_and(|s| s.fight)
    }

    /// What a bot is told in a fight; `None` when it may run.
    pub(crate) fn hands_only(&self) -> Option<String> {
        self.in_fight().then(only_hands)
    }

    /// The refusal of a command this mode does not run now.
    pub(crate) fn screen_refuses(&self, cmd: &str, args: &[&str]) -> Option<String> {
        self.screen.as_ref()?;
        let fights = match cmd {
            "fork" => {
                return Some(err(
                    "screen_only",
                    "in this mode there is no going back to an earlier picture",
                    "`strip` lists them; `start` begins again",
                ));
            }
            "knob" => {
                return Some(err("screen_only", "not in this mode", "`help`"));
            }
            "fight" | "flee" | "get" => true,
            "do" | "d" if args.is_empty() => {
                return Some(err(
                    "usage",
                    "do what?",
                    "do goto <x> <z> [60s] | do approach <id> [8s]",
                ));
            }
            "do" | "d" => !matches!(
                args.first(),
                None | Some(&("goto" | "approach" | "wait" | "next" | "prev"))
            ),
            "go" | "climb" | "hop" | "watch" => false,
            _ => return None,
        };
        if fights {
            Some(only_hands())
        } else {
            self.hands_only()
        }
    }

    /// A bot takes the keys, or gives them back.
    pub(crate) fn screen_walked(&mut self, by_bot: bool) {
        if let Some(s) = self.screen.as_mut() {
            s.walked = by_bot;
            s.ways = 0;
        }
    }

    /// **Note what this frame's presses answer**, before the world has them. A
    /// dodge or a jump answers the last blow coming that no button has answered;
    /// an attack the last opening; a direction key the last mark on the floor no
    /// step has.
    /// Early: begun sooner than [`REACTION`] after that first showed. Chained:
    /// begun in the command line it first showed in, so it was never read.
    pub(crate) fn screen_press(&mut self, bits: u16) {
        let now = self.w.frame;
        let Some(s) = self.screen.as_mut() else {
            return;
        };
        let begun = bits & !s.bits;
        s.bits = bits;
        if s.walked {
            return;
        }
        let mut answered: Vec<(u16, u32, &'static str, u32)> = Vec::new();
        for bit in PRESSES.into_iter().filter(|b| begun & b != 0) {
            s.presses += 1;
            let coming = bit & EVADES != 0;
            let t = s
                .threats
                .iter_mut()
                .rev()
                .find(|t| t.coming == coming && !t.pressed);
            if let Some(t) = t {
                t.pressed = true;
                answered.push((bit, t.at, t.of, t.line));
            }
        }
        // With a dodge the keys are its direction, not a step.
        if begun & EVADES == 0
            && let Some(bit) = WAYS.into_iter().find(|b| begun & b != 0)
            && let Some(t) = s.threats.iter_mut().rev().find(|t| t.coming)
            && let Some(floor) = t.floor
            && !t.stepped
        {
            t.stepped = true;
            if hunt::hand::too_soon(now, &[floor]).is_some() || t.line == s.line {
                s.presses += 1;
                answered.push((bit, floor, "mark", t.line));
            }
        }
        for (bit, at, of, line) in answered {
            let (key, after) = (key_name(bit), now - at);
            if line == s.line {
                s.chained += 1;
                self.side.push(format!(
                    "REACTION chained answer frame={now} key={key} after={after} of={of}"
                ));
            }
            if hunt::hand::too_soon(now, &[at]).is_some() {
                s.early.push(Early {
                    frame: now,
                    key,
                    after,
                    of,
                });
                self.side.push(format!(
                    "REACTION early press frame={now} key={key} after={after} of={of} limit={REACTION}"
                ));
            }
        }
    }

    /// A command line begins.
    pub(crate) fn screen_line(&mut self) {
        if let Some(s) = self.screen.as_mut() {
            s.line += 1;
            s.ways = 0;
        }
    }

    /// The direction keys `bits` holds, for the reply that follows.
    pub(crate) fn screen_ways(&mut self, bits: u16) {
        if let Some(s) = self.screen.as_mut() {
            s.ways = bits & ALL_WAYS;
        }
    }

    /// The first frame a reply may come back on.
    pub(crate) fn taken_in(&self) -> u32 {
        self.screen
            .as_ref()
            .and_then(|s| s.fresh.last())
            .map_or(0, |f| f.0 + REACTION)
    }

    /// **Hold the reply back** until what has just shown could have been taken
    /// in. **It is the reply that waits, not the body**: the direction keys the last
    /// command held stay down. What happened in it, and whether any time did.
    pub(crate) fn screen_hold(&mut self) -> (Vec<Ev>, bool) {
        let from = self.stepped;
        let out = self.held_back();
        (out, self.stepped > from)
    }

    fn held_back(&mut self) -> Vec<Ev> {
        let mut out = Vec::new();
        if self.screen.is_none() || !self.started || self.over.is_some() {
            return out;
        }
        for _ in 0..HOLD {
            if self.w.frame >= self.taken_in() {
                break;
            }
            let ways = self.screen.as_ref().map_or(0, |s| s.ways);
            let evs = self.frame(Input::looking_at(ways, self.want.0, self.want.1));
            let end = evs.iter().any(|e| matches!(e.kind, Kind::Dead | Kind::Won));
            out.extend(evs);
            if end || self.over.is_some() {
                break;
            }
        }
        out
    }

    // ------------------------------------------------------------------
    // A frame
    // ------------------------------------------------------------------

    /// This frame's events in the mode's words, with the poses and marks newly
    /// seen, and the fight noted.
    /// Whether the first hunt's animal is mending, for the game's green part on its bar.
    fn screen_mend(&self, s: &mut Screen, before: &World) {
        use sim::breed::homes::FIRST_HUNT;
        let health = |w: &World| {
            let live = &w.bred.live[w.bred.slot_of(FIRST_HUNT)?];
            live.alive().then(|| i32::from(live.health))
        };
        let (Some(was), Some(now)) = (health(before), health(&self.w)) else {
            s.mend = None;
            return;
        };
        let full = sim::breed::world::health_of(FIRST_HUNT);
        if now < was || now >= full || now - was > full / 20 || s.mend.is_some_and(|m| now < m.1) {
            // Hit again, made whole, or a rise of over a twentieth of its whole (a reset): the green goes.
            s.mend = None;
        } else if now > was {
            let from = s.mend.map_or(was, |m| m.0);
            s.mend = Some((from, now, self.w.frame));
        }
    }

    /// The green part of the animal's bar, as the game draws it, in words.
    pub(crate) fn screen_mend_word(&self) -> String {
        let Some((from, now, at)) = self.screen.as_ref().and_then(|s| s.mend) else {
            return String::new();
        };
        let full = sim::breed::world::health_of(sim::breed::homes::FIRST_HUNT);
        let breathing = self.w.frame.saturating_sub(at) <= 150;
        format!(
            "a green part on its bar from {} to {}: what it has got back while it mended; {}, ",
            bar_word(from, full),
            bar_word(now, full),
            if breathing {
                "it breathes while it is still mending and stays until it is hit again"
            } else {
                "it is still, and stays until it is hit again"
            }
        )
    }

    pub(crate) fn screen_frame(&mut self, before: &World, evs: Vec<Ev>) -> Vec<Ev> {
        let Some(mut s) = self.screen.take() else {
            return evs;
        };
        s.hits.frame(&self.w, 0, 1);
        let mut out = self.screen_poses(&mut s, before);
        self.screen_windups(&mut s);
        let run = s.hits.run().map(|r| r.amount);
        let last = evs.iter().rposition(|e| e.kind == Kind::Dealt);
        let bars = view::bars::collect(before, &self.w, 1.0);
        s.fills = s.bars.update(self.w.frame, &bars);
        s.own_fill = self.own_fill(&mut s);
        self.screen_mend(&mut s, before);
        let (mut dealt, mut taken, mut down) = (Vec::new(), false, false);
        for (i, mut e) in evs.into_iter().enumerate() {
            match e.kind {
                // The quarry's pose tells its blow; the rest wind up, unnamed.
                Kind::Windup => match self.screen_windup(&e.text) {
                    Some(text) => e.text = text,
                    None => continue,
                },
                Kind::Heard => e.text = heard(&e.text),
                Kind::Dealt => {
                    let slot = e
                        .text
                        .split_whitespace()
                        .nth(2)
                        .and_then(Ent::parse)
                        .and_then(|ent| self.bar_slot(ent));
                    dealt.extend(slot);
                    let total = run.filter(|_| Some(i) == last);
                    let lost = slice_word(slot.and_then(|i| s.fills[i]));
                    e.text = self.screen_dealt(&e.text, total, &lost);
                }
                Kind::Kill => e.text = killed(&e.text),
                Kind::Cost => e.text = "your own magic takes a slice of your bar".into(),
                Kind::Hit => {
                    taken |= !e.text.starts_with("you land");
                    e.text.push_str(&slice_word(s.own_fill));
                }
                Kind::Dead => down = true,
                _ => {}
            }
            out.push(e);
        }
        // A blow on a practice-course target (`sim::targets`) is no fight, and none
        // is while a course stands; the rest of the Harrowgate map, camp and the
        // first quarry's ground, is one arena with it and counts.
        if self.w.standing_course().is_some() {
            (taken, dealt) = (false, Vec::new());
        }
        self.screen_fight(&mut s, &bars, &dealt, taken);
        if down {
            s.foes.clear();
            s.fight = false;
        }
        self.screen = Some(s);
        out
    }

    /// The first quarry's pose and its blow's mark on the floor, where they are new.
    fn screen_poses(&self, s: &mut Screen, before: &World) -> Vec<Ev> {
        let mut out = Vec::new();
        let w = &self.w;
        if !w.bred.on {
            return out;
        }
        // A flinch and a return to standing are seen, and are nothing to answer.
        let mut say = |s: &mut Screen, what: Option<&'static str>, text: String| {
            if let Some(what) = what {
                s.show(w.frame, what);
            }
            out.push(Ev {
                kind: Kind::Seen,
                at: self.ran,
                text,
            });
        };
        for (i, l) in w.bred.live.iter().enumerate() {
            let kind = l.kind as usize;
            let first = kind == sim::breed::homes::FIRST_HUNT;
            if !pose::posed(kind) || !l.alive() {
                (s.told[i], s.seen[i], s.floor[i]) = (Pose::Level, None, None);
                s.warned[i] = false;
                continue;
            }
            let was = &before.bred.live[i];
            let same = was.kind == l.kind
                && was.act == 3
                && was.index == l.index
                && was.act_b == l.act_b
                && was.act_a <= l.act_a;
            if l.act != 3 {
                s.seen[i] = None;
            } else if !same || s.seen[i].is_none() {
                s.seen[i] = Seen::of(l);
            }
            s.warned[i] &= l.act == 3 && same;
            let (_, top) = sim::breed::world::size_of(l.kind as usize);
            let middle = sim::breed::world::stands(l).add(V3::new(
                Fx::ZERO,
                Fx::from_raw(top.raw() / 2),
                Fx::ZERO,
            ));
            let in_view = self.visible(middle);
            let marked = s.floor[i].is_some();
            // The floor first: it lies there from the move's first frame.
            match self.mark(l) {
                None if first => s.floor[i] = None,
                Some(mark) if mark.shown && s.floor[i] != Some(mark.live) => {
                    let text = if mark.live && s.floor[i].is_some() {
                        format!(
                            "the {} on the floor turns red{}",
                            mark.shape,
                            stood(mark.on)
                        )
                    } else {
                        mark.said()
                    };
                    s.floor[i] = Some(mark.live);
                    s.sign(i, w.frame, "mark");
                    say(s, Some("mark"), text);
                }
                _ => {}
            }
            // A crossing kind's own mark, in the words the other creatures' have.
            if !first {
                match self.stone_floor(l) {
                    None => s.floor[i] = None,
                    Some(text) if s.floor[i].is_none() && in_view => {
                        s.floor[i] = Some(false);
                        s.sign(i, w.frame, "mark");
                        say(s, Some("mark"), text);
                    }
                    _ => {}
                }
            }
            s.kept[i] = (s.kept[i] || !marked) && in_view;
            s.going[i] = pose::going(was, l, w.players[0].pos);
            if l.act == 3 {
                s.gone[i] = first && !pose::draws_breath(l);
            }
            let pose = pose::now(l, s.seen[i].as_ref());
            // Walking off after a move is a thing to see, once.
            if pose == Pose::Level
                && s.told[i] == Pose::Level
                && !s.gone[i]
                && s.going[i] == Some("away from you")
                && (!first || pose::steps_back(l, w.players[0].pos, w.map_origin()))
                && in_view
            {
                s.gone[i] = true;
                let text = if first {
                    "it walks away from you, head up"
                } else {
                    "it walks away from you"
                };
                say(s, None, text.to_string());
            }
            if pose == s.told[i] || !in_view {
                continue;
            }
            let from = std::mem::replace(&mut s.told[i], pose);
            let mut new = pose.answered(kind);
            match new {
                Some("sagging") => s.threat(w.frame, "sagging", false),
                // The body gathering over a mark already told is the same warning:
                // the time to take it in runs from the mark. Not where the body
                // came into view after it: then its pose is a new thing to see.
                Some(of) if !s.sign(i, w.frame, of) && of == "drawn" && s.kept[i] => new = None,
                _ => {}
            }
            if let Some(text) = pose.said(kind, from) {
                say(s, new, text.to_string());
            }
        }
        out
    }

    /// What a crossing kind's magic does to the floor, while it does.
    fn stone_floor(&self, l: &sim::breed::world::Live) -> Option<String> {
        if l.act != 3 {
            return None;
        }
        let (text, _) = self.bred_move(l.kind as usize, l);
        let (_, floor) = text.split_once(" -- ")?;
        Some(plain(&format!(" -- {floor}")))
    }

    /// The mark of the first quarry's blow: the lane of its run, the fan its tail
    /// sweeps, or the disc another heavy move lands in.
    fn mark(&self, l: &sim::breed::world::Live) -> Option<Mark> {
        let w = &self.w;
        pose::move_of(l)?;
        let ground = w.terrain();
        let (now, origin) = (w.frame as i32, w.map_origin());
        let cue = sim::breed::world::stone_cue(l, now, origin, &ground)?;
        let me = w.players[0].pos;
        let seen = |p: V3| {
            let y = ground.floor_below(p.add(V3::Y)).add(Fx::ratio(1, 8));
            self.visible(V3::new(p.x, y, p.z))
        };
        let round = |at: V3, turns: Fx, r: Fx| at.add(V3::from_turns(turns).scale(r));
        if let Some(line) = cue.line {
            let to = me.sub(line.from);
            let ahead = m(to.x) * m(line.dir.x) + m(to.z) * m(line.dir.z);
            let aside = (m(to.x) * m(line.dir.z) - m(to.z) * m(line.dir.x)).abs();
            return Some(Mark {
                shape: "lane",
                place: "ahead of it",
                live: cue.live,
                on: ahead >= 0.0 && ahead <= m(line.length) && aside <= m(line.half),
                shown: (0..=4).any(|k| seen(pose::along(&line, Fx::ratio(k, 4)))),
            });
        }
        // Off the way it faces, in its own frame: ahead, and to one side.
        let own = |v: V3| {
            let f = V3::from_turns(l.facing());
            let (x, z, fx, fz) = (m(v.x), m(v.z), m(f.x), m(f.z));
            (x * fx + z * fz, (z * fx - x * fz).abs())
        };
        if let Some((pivot, reach, start, span, inner)) =
            sim::breed::world::blow_wedge(l, now, origin, &ground)
        {
            let to = me.sub(pivot);
            let gap = flat_gap(me, pivot);
            let turned = m(to.z).atan2(m(to.x)) / std::f32::consts::TAU - m(start);
            let mid = V3::from_turns(start.add(Fx::from_raw(span.raw() / 2)));
            return Some(Mark {
                shape: "fan",
                place: if own(mid).0 < 0.0 {
                    "behind it"
                } else {
                    "ahead of it"
                },
                live: cue.live,
                on: gap <= m(inner) || gap <= m(reach) && turned.rem_euclid(1.0) <= m(span),
                shown: seen(pivot)
                    || (0..=8).any(|k| {
                        let turns = start.add(span.mul(Fx::ratio(k, 8)));
                        [Fx::ratio(3, 5), Fx::ONE]
                            .iter()
                            .any(|r| seen(round(pivot, turns, reach.mul(*r))))
                    }),
            });
        }
        let (at, r) = cue.field?;
        let (ahead, aside) = own(at.sub(l.pos()));
        Some(Mark {
            shape: "disc",
            place: match m(r) / 2.0 {
                half if ahead > half => "ahead of it",
                half if aside > half => "beside it",
                _ if ahead < 0.0 => "under its hind legs",
                _ => "under it",
            },
            live: cue.live,
            on: flat_gap(me, at) <= m(r),
            shown: seen(at) || (0..8).any(|k| seen(round(at, Fx::ratio(k, 8), r))),
        })
    }

    /// The other bodies newly seen winding up: each a thing to react to.
    fn screen_windups(&self, s: &mut Screen) {
        let w = &self.w;
        let mut now: Vec<Ent> = Vec::new();
        let mut look = |e: Ent, at: V3| {
            if flat_gap(at, w.players[0].pos) <= view::bars::RANGE && self.visible(at) {
                now.push(e);
            }
        };
        let chest = sim::aim::origin(w.players[0].pos);
        for (i, mon) in w.monsters.iter().enumerate() {
            if let Some(mon) = mon.as_ref().filter(|x| x.alive())
                && let sim::monster::Doing::Startup { kind, .. } = mon.doing
                && mon.sp().attack(kind).damage > 0
            {
                look(Ent::Monster(i), mon.nearest_to(chest));
            }
        }
        let sp = w.critters.sp();
        for (i, c) in w.critters.iter().enumerate() {
            if c.alive() && c.state == cs::STARTUP && sp.attack(c.act).damage > 0 {
                look(Ent::Critter(i), c.body(sp).middle());
            }
        }
        for l in w.bred.live.iter().filter(|l| w.bred.on && l.alive()) {
            let kind = l.kind as usize;
            if pose::posed(kind) || l.act != 3 {
                continue;
            }
            let (moves, n) = sim::breed::world::moves_of(kind);
            if moves[..n]
                .get(l.index as usize)
                .copied()
                .flatten()
                .is_some_and(|m| m.damage > 0 && i32::from(l.act_a) < m.startup)
            {
                look(Ent::Bred(kind), l.pos().add(V3::Y));
            }
        }
        for e in &now {
            if !s.winding.contains(e) {
                s.show(w.frame, "windup");
                s.threat(w.frame, "windup", true);
            }
        }
        s.winding = now;
    }

    /// Is there a fight ([`Session::in_fight`]): `view::bars` says which creature is
    /// after you, as the game's own bars do. `dealt` are those struck this frame,
    /// `taken` whether you were.
    fn screen_fight(
        &self,
        s: &mut Screen,
        bars: &view::bars::Creatures,
        dealt: &[usize],
        taken: bool,
    ) {
        let w = &self.w;
        let me = w.players[0].pos;
        let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        let recent = |at: Option<u32>| at.is_some_and(|f| w.frame.saturating_sub(f) < FIGHT_FOR);
        s.fight = false;
        let was = std::mem::take(&mut s.foes);
        for (slot, c) in bars.iter().enumerate() {
            let Some(c) = c else { continue };
            // A course's target has no bar (`view::bars::collect`), and is no fight.
            let mid = |k: usize| fx((c.lo[k] + c.hi[k]) / 2.0);
            let at = V3::new(mid(0), mid(1), mid(2));
            if flat_gap(at, me) > view::bars::RANGE {
                continue;
            }
            let after = c.hunting || c.fighting;
            let old = was.iter().find(|f| f.slot == slot && f.key == c.key);
            let mut foe = old.copied().unwrap_or(Foe {
                slot,
                key: c.key,
                seen: None,
                blow: None,
            });
            if dealt.contains(&slot) || taken && after {
                foe.blow = Some(w.frame);
            }
            if after && self.visible(at) {
                foe.seen = Some(w.frame);
            }
            if recent(foe.blow) || after && recent(foe.seen) {
                s.fight = true;
            }
            if recent(foe.blow) || recent(foe.seen) {
                s.foes.push(foe);
            }
        }
    }

    /// The slot of `view::bars` a body's bar is kept in.
    fn bar_slot(&self, ent: Ent) -> Option<usize> {
        let w = &self.w;
        match ent {
            Ent::Monster(i) => Some(i),
            Ent::Critter(id) => (0..sim::critter::MAX_CRITTERS)
                .find(|&i| w.critters[i].alive() && eye::id_of_critter(w, self.meadow(), i) == id)
                .map(|i| view::bars::CRITTERS_AT + i),
            Ent::Bred(kind) => w.bred.slot_of(kind).map(|i| view::bars::BRED_AT + i),
            Ent::Fighter(_) => None,
        }
    }

    /// Your own bar, as `game::vitals` keeps it: a creature's rules, its own memory.
    fn own_fill(&self, s: &mut Screen) -> Option<view::bars::Fill> {
        let me = &self.w.players[0];
        let mut one: view::bars::Creatures = [None; view::bars::SLOTS];
        one[0] = Some(view::bars::Creature {
            key: 1 + me.class as u32,
            crown: [0.0; 3],
            lo: [0.0; 3],
            hi: [0.0; 3],
            health: me.health,
            full: me.full_health(),
            poise: None,
            big: false,
            hunting: false,
            fighting: false,
        });
        s.own.update(self.w.frame, &one)[0]
    }

    // ------------------------------------------------------------------
    // Words
    // ------------------------------------------------------------------

    /// Your own bar.
    pub(crate) fn own_bar(&self) -> &'static str {
        let me = &self.w.players[0];
        bar_word(me.health, me.full_health())
    }

    /// A blow taken: from where, and your bar.
    pub(crate) fn screen_hit(&self, from: Option<V3>, landed: bool) -> String {
        let bar = self.own_bar();
        if landed {
            return format!("you land hard; your bar drops, {bar}");
        }
        let me = self.w.players[0].pos;
        match from {
            Some(at) => format!(
                "you are struck from {}; your bar drops, {bar}",
                way(self.off_look(at.sub(me)))
            ),
            None => format!("you are struck; your bar drops, {bar}"),
        }
    }

    /// `b4 ... winds up`, from the default line's first word; nothing for the
    /// first quarry, whose pose says it.
    fn screen_windup(&self, text: &str) -> Option<String> {
        let ent = Ent::parse(text.split_whitespace().next()?)?;
        if matches!(ent, Ent::Bred(k) if pose::posed(k)) {
            return None;
        }
        let v = self.bodies().into_iter().find(|v| v.ent == ent)?;
        Some(format!(
            "{} {} {}, {}",
            ent.label(),
            v.name,
            plain(&v.doing),
            bearing_text(v.bearing)
        ))
    }

    /// The number over the struck body, its bar, and the run's total.
    fn screen_dealt(&self, text: &str, total: Option<i32>, slice: &str) -> String {
        let (who, rest) = text.rsplit_once(" for ").unwrap_or((text, ""));
        let lost = rest.split(',').next().unwrap_or("");
        let mut out = format!("{who}: {lost} over it");
        let hp = rest
            .split("hp ")
            .nth(1)
            .and_then(|h| h.split(' ').next()?.split_once('/'))
            .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
        if let Some((left, full)) = hp {
            out.push_str(&format!("; its bar {}{slice}", bar_word(left, full)));
        }
        if let Some(total) = total {
            out.push_str(&format!("; running total {total}"));
        }
        out
    }

    /// How a body looks, for `obs`.
    pub(crate) fn screen_doing(&self, v: &View) -> String {
        if let Ent::Bred(kind) = v.ent
            && pose::posed(kind)
            && let Some(slot) = self.w.bred.slot_of(kind)
            && let Some(s) = self.screen.as_ref()
        {
            let l = &self.w.bred.live[slot];
            let pose = pose::now(l, s.seen[slot].as_ref());
            let marks = l.tally.marks();
            let mut out = if pose == Pose::Level && l.act != 3 {
                let word = v.doing.split(", ").next().unwrap_or("standing");
                match s.going[slot] {
                    Some(way) => format!("{word} {way}"),
                    None => word.to_string(),
                }
            } else {
                pose.holds(kind).to_string()
            };
            if marks > 0 {
                out.push_str(&format!(", {marks} marks"));
            }
            if let Some(mark) = self.mark(l).filter(|m| m.shown) {
                out.push_str(&format!("\nfloor: {}", mark.said()));
            } else if kind != sim::breed::homes::FIRST_HUNT
                && let Some(floor) = self.stone_floor(l)
            {
                out.push_str(&format!("\nfloor: {floor}"));
            }
            return out;
        }
        if let Ent::Fighter(i) = v.ent {
            let p = &self.w.players[i];
            let word = action_word(p.action).to_string();
            return match p.marks {
                0 => word,
                n => format!("{word}, {n} marks"),
            };
        }
        plain(&v.doing)
    }

    /// What a walk's passage says a body was doing: the same words, without the
    /// floor, and nothing for one that only stood about.
    pub(crate) fn screen_passed(&self, v: &View) -> Option<String> {
        let all = self.screen_doing(v);
        let first = all.split('\n').next().unwrap_or("").split("; ").next()?;
        let body = match first.rsplit_once(", ") {
            Some((body, last)) if last.ends_with(" marks") => body,
            _ => first,
        };
        (!matches!(body, "" | "prowl" | "free")).then(|| body.to_string())
    }

    /// `its bar about half, `: for a body whose whole health is known.
    pub(crate) fn screen_bar(&self, v: &View, full: Option<i32>) -> String {
        if v.far {
            return String::new();
        }
        let word = match full {
            Some(full) => bar_word(v.hp, full),
            None => match v.ent {
                Ent::Critter(_) => {
                    let w = &self.w;
                    let sp = w.critters.sp();
                    let kind = w
                        .critters
                        .iter()
                        .enumerate()
                        .find(|(i, _)| {
                            Ent::Critter(eye::id_of_critter(w, self.meadow(), *i)) == v.ent
                        })
                        .map_or(0, |(_, c)| c.kind);
                    bar_word(
                        v.hp,
                        sim::critter::stat(sp, kind, sim::critter::CritterField::Health),
                    )
                }
                _ => return String::new(),
            },
        };
        let slice = self
            .screen
            .as_ref()
            .and_then(|s| s.fills[self.bar_slot(v.ent)?]);
        let green = if matches!(v.ent, Ent::Bred(k) if k == sim::breed::homes::FIRST_HUNT) {
            self.screen_mend_word()
        } else {
            String::new()
        };
        format!("its bar {word}{}, {green}", slice_word(slice))
    }

    /// What you are doing, as your own body shows it.
    pub(crate) fn screen_action(&self) -> &'static str {
        action_word(self.w.players[0].action)
    }

    /// A sound in the world, in the mode's words: what, how near, from where.
    pub(crate) fn screen_sound(name: &str, metres: f32, bearing: f32) -> String {
        if metres < 1.5 {
            return format!("{}, at you", sound(name));
        }
        format!(
            "{}, {}, from {}",
            sound(name),
            nearness(metres),
            way(bearing)
        )
    }

    /// The event lines of a stretch of time.
    pub(crate) fn screen_lines(&self, evs: &[Ev]) -> String {
        let mut out = String::new();
        let mut costs = 0;
        let mut lines = 0;
        for e in evs {
            costs += usize::from(e.kind == Kind::Cost);
            if e.kind == Kind::Cost && costs > 1 {
                continue;
            }
            if lines == LINES {
                out.push_str(" ...");
                break;
            }
            lines += 1;
            match e.kind {
                Kind::Seen | Kind::Windup => out.push_str(&format!("\n  ev {}", e.text)),
                k => out.push_str(&format!("\n  ev {} {}", k.name(), e.text)),
            }
        }
        out
    }

    /// Your bar over a stretch of time, if it moved.
    pub(crate) fn screen_summary(&self) -> String {
        let me = &self.w.players[0];
        let (now, was) = (self.own_bar(), bar_word(self.hp0, me.full_health()));
        if now == was {
            String::new()
        } else {
            format!("\n  you: your bar {now} (it was {was})")
        }
    }

    /// What the rig's log keeps of where things stand, for its own reports
    /// (`rig/walk-report.py` reads the health off it): never in a reply.
    pub(crate) fn screen_state_line(&mut self) {
        let me = self.w.players[0];
        self.side.push(format!(
            "t={} {} hp{}/{} @{:.1},{:.1} y{:.1} look {:.0}/{:.0}",
            self.w.frame,
            me.class.name().to_lowercase(),
            me.health,
            me.full_health(),
            m(me.pos.x),
            m(me.pos.z),
            m(me.pos.y),
            crate::observe::deg(self.aim as f32),
            self.pitch as f32 * 360.0 / 65536.0,
        ));
    }

    /// `score` in this mode: the judge's page is for the log, and this for the
    /// tester.
    pub(crate) fn screen_score(&mut self, page: String) -> String {
        let (early, presses, chained) = self
            .screen
            .as_ref()
            .map_or((0, 0, 0), |s| (s.early.len(), s.presses, s.chained));
        let line =
            format!("REACTION early presses: {early} of {presses}; chained answers: {chained}");
        self.side.extend(page.lines().map(|l| format!("SCORE {l}")));
        self.side.push(line.clone());
        format!("score: kept with your run.\n{line}")
    }
}

fn only_hands() -> String {
    "error screen_only: in this mode a fight is fought with your own presses (raw, step)".into()
}

fn colour(live: bool) -> &'static str {
    // `game::spoor`'s own: violet while it fills, red while it runs. The eye
    // draws it so in every mode (`eye::marks`).
    if live { "a red" } else { "a violet" }
}

fn stood(on: bool) -> &'static str {
    if on { ", you are standing in it" } else { "" }
}

/// `growl 27f d6 L40`, as the ear has it.
fn heard(text: &str) -> String {
    let w: Vec<&str> = text.split_whitespace().collect();
    let [name @ .., d, bearing] = &w[..] else {
        return sound(text);
    };
    let metres = d.trim_start_matches('d').parse().unwrap_or(0.0);
    let deg = match bearing.split_at(1) {
        ("R", n) => n.parse().unwrap_or(0.0),
        ("L", n) => -n.parse::<f32>().unwrap_or(0.0),
        _ => 0.0,
    };
    Session::screen_sound(&name.join(" "), metres, deg)
}

/// `you killed b65 ... (it is dead; the last blow 32) (Sword)`.
fn killed(text: &str) -> String {
    let Some((who, rest)) = text.split_once(" (it is dead; the last blow ") else {
        return text.to_string();
    };
    let last = rest.split(')').next().unwrap_or("");
    format!("{who}: {last} in red over it, and it goes down")
}

/// Why a walk a bot was on stops as a fight begins.
pub(crate) const FROM_HERE: &str = "a fight: from here it is your own presses (raw, step)";

/// The class's own meters under its bar, without a count of frames.
pub(crate) fn meters(p: &sim::state::Player) -> String {
    let all = crate::observe::meters_text(p);
    all.split(", ")
        .map(|part| match part.split_once(" not ready for ") {
            Some((name, _)) => format!("{name} not ready"),
            None => match part
                .strip_prefix("momentum ")
                .and_then(|v| v.strip_suffix('%'))
            {
                Some(v) => format!("momentum bar {}", bar_word(v.parse().unwrap_or(0), 100)),
                None => part.to_string(),
            },
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::{plain, state_words};

    #[test]
    fn a_state_is_said_in_the_modes_words_or_not_at_all() {
        for (raw, said) in [
            ("WINDUP raptorial strike, held 26/26f", "winding up"),
            (
                "recovering raptorial strike, held 10f (open)",
                "still, after a blow",
            ),
            ("TOPPLED (open!)", "down on its side"),
            ("flinch (open), 2 marks", "flinching, 2 marks"),
            (
                "WINDUP bite 3/20f, badly hurt, sagging",
                "winding up, badly hurt, sagging",
            ),
            ("climb { left: 8, total: 29, rise: -150 }", "climbing"),
            ("head up, facing you", "head up, facing you"),
        ] {
            assert_eq!(state_words(raw).as_deref(), Some(said), "{raw}");
        }
        for raw in [
            "dead",
            "a state { left: 3 }",
            "HITSTUN 5f",
            "stance broken (open)",
            "",
        ] {
            assert_eq!(state_words(raw), None, "{raw}");
        }
        assert_eq!(
            plain(
                "WINDUP stamp 9/40f -- the floor shivers in a ring 4 m across, its middle 1 m from you, you are on it"
            ),
            "winding up; the floor shivers in a ring, you are on it"
        );
    }
}

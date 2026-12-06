//! **Protocol A of the playtest rig: terse and token-cheap.**
//!
//! A [`Session`] holds a `World` and speaks lines of text: one short command
//! in, a few compact lines out. An agent thinks in seconds while the game
//! runs at sixty frames a second, so time only passes when the agent says so
//! -- a `step`, a `raw` stretch of buttons, or a `do` intent that the reflex
//! layer plays until something *happens* (a hit taken, a wind-up begun, a new
//! body on the screen...) and wakes the agent.
//!
//! Nothing here decides anything about the game. What the agent sees is
//! asked of the simulation's own tests (`aim::in_view` for the screen, the
//! sound crate's cue table for what is heard); what the reflex layer does is
//! `hunt`'s hands and plans, and every aim is `aim::look_onto_closely`.
//! Every frame goes onto a `sim::replay::Tape` fed from the region books
//! (`regions::Ledger::for_tape`), so `save` writes a file the hunter's judge
//! (`cargo run -p hunt --bin replay`) reproduces bit for bit.

mod intent;
mod observe;

use intent::Intent;
use sim::fixed::Fx;
use sim::replay::{Start, Tape};
use sim::state::{MAX_PLAYERS, Phase, QUARRY};
use sim::tutorial::Progress;
use sim::{Class, Input, V3, World};

pub use observe::{Ent, View};

/// The text of `help`: the whole protocol.
pub const HELP: &str = "\
play: one command per line (`;` joins several). Time passes ONLY in step/raw/do.
SETUP   list | start <scn> [class] | kit | save <path> | score | help
SEE     obs (o) | task (hall only)
TIME    step <n|2s> [wake]        wait, no buttons
        raw <keys> <n|2s> [wake]  hold keys, e.g. raw w+lmb 30 ; raw w+dodge 6
        do <intent> [target] [5s] reflex layer, wakes on events (below)
LOOK    look <yaw> [pitch] (deg; yaw 0=+x, 90=+z, clockwise from above; pitch<0 = down)
        look +20 (turn right 20) | look -20 | look at <id|near>
        keys are relative to the look: w=forward a=left s=back d=right
KEYS    w a s d jump dodge(shift) crouch lmb rmb mmb q e f r side1 side2; `-` = none
INTENTS auto (scripted hunter plan for the creature) | approach | attack |
        circle-left | circle-right | retreat | wait | dodge [l|r|b|f] |
        next | prev (hall rooms)
        target: id from obs (c3, m0, d1) or `near` (default). cap: `8s` (default 8s).
WAKE    wake                 show; wake +hit -windup new=on; wake windup=10 (metres)
        events: hit windup new kill dead task (done/cap/won always wake)
OBS     `c3 gnawer d6.1 R25 hp30 prowl`: id name distance(m) bearing from look
        (R/L degrees, 180=behind) hp doing. Only what is on screen and not behind
        a rock is listed (aim::in_view). snd: heard cues, by distance and bearing.
        wall/drop: solid ground ahead f/fr/r/br/b/bl/l/fl of the look.
SAVE    save <path> writes a tape; cargo run -p hunt --bin replay -- <path> scores it.
STDIN   each reply ends with a line `.` .  CLI: play --log FILE 'cmd; cmd'  keeps a
        session across calls (the log is replayed silently; the game is deterministic).";

/// What wakes the agent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Hit,
    Windup,
    New,
    Kill,
    Dead,
    Won,
    Task,
    Done,
    Stuck,
    Cap,
}

impl Kind {
    const ALL: [(Kind, &'static str); 10] = [
        (Kind::Hit, "hit"),
        (Kind::Windup, "windup"),
        (Kind::New, "new"),
        (Kind::Kill, "kill"),
        (Kind::Dead, "dead"),
        (Kind::Won, "won"),
        (Kind::Task, "task"),
        (Kind::Done, "done"),
        (Kind::Stuck, "stuck"),
        (Kind::Cap, "cap"),
    ];

    fn name(self) -> &'static str {
        Kind::ALL.iter().find(|(k, _)| *k == self).unwrap().1
    }

    fn bit(self) -> u16 {
        1 << Kind::ALL.iter().position(|(k, _)| *k == self).unwrap()
    }
}

/// One thing that happened, and when (frames into the command).
#[derive(Clone, Debug)]
pub struct Ev {
    pub kind: Kind,
    pub at: u32,
    pub text: String,
}

/// A sound heard since the last look.
#[derive(Clone, Debug)]
struct Heard {
    frame: u32,
    name: String,
    at: [f32; 3],
}

/// What a scenario is.
#[derive(Clone, Copy, Debug)]
pub struct Scenario {
    pub start: Start,
}

/// The creatures the scripted hunter has a plan for, with their tier.
const TIERS: [(&str, u8); 12] = [
    ("gnawers", 1),
    ("hornback", 1),
    ("sandmaw", 2),
    ("mireback", 2),
    ("ridgeback", 3),
    ("pair", 3),
    ("broodmother", 3),
    ("galewing", 4),
    ("veilstalker", 4),
    ("mantis", 5),
    ("siegeshell", 5),
    ("warden", 0),
];

const BUILD: &str = "play-a";

/// The Oven-free constants of the reflex layer.
const DEFAULT_CAP: u32 = 8 * 60;

/// A session: the world, the tape of it, and everything the agent has set.
pub struct Session {
    pub(crate) w: World,
    pub(crate) tape: Tape,
    books: regions::Ledger,
    pub(crate) class: Class,
    pub(crate) scn: String,
    started: bool,
    /// The crosshair: yaw as the wire's sixteen bits, and pitch.
    pub(crate) aim: u16,
    pub(crate) pitch: i16,
    progress: Progress,
    /// Which events wake an intent, as [`Kind::bit`]s.
    pub(crate) wake: u16,
    /// How near a creature's wind-up has to be to wake the agent, metres.
    pub(crate) windup_within: f32,
    heard: Vec<Heard>,
    /// For each creature (by label) the last frame it was on the screen.
    last_seen: Vec<(Ent, u32)>,
    /// Creature health at the start, for "hp 300/900".
    pub(crate) max_hp: Vec<(Ent, i32)>,
    pub(crate) intent: Option<Intent>,
    /// The creature's scripted hunter, kept watching every frame so that
    /// `do auto` picks up with its memory of the last quarter second.
    pub(crate) hunter: Option<hunt::Hunter>,
    over: Option<String>,
    /// Frames this command has run, for event offsets.
    ran: u32,
}

impl Default for Session {
    fn default() -> Session {
        Session::new()
    }
}

impl Session {
    pub fn new() -> Session {
        let start = Start {
            classes: [Class::Champion; MAX_PLAYERS],
            hunt: None,
            arena: None,
            temper: 0,
            seats: 1,
            draft: false,
        };
        let w = start.world();
        let tape = Tape::begin(&w, BUILD);
        let books = regions::Ledger::for_tape(&tape, &w, false);
        Session {
            w,
            tape,
            books,
            class: Class::Champion,
            scn: String::new(),
            started: false,
            aim: 0,
            pitch: 0,
            progress: Progress::default(),
            wake: Kind::Hit.bit()
                | Kind::Windup.bit()
                | Kind::New.bit()
                | Kind::Kill.bit()
                | Kind::Dead.bit()
                | Kind::Won.bit()
                | Kind::Task.bit()
                | Kind::Done.bit()
                | Kind::Stuck.bit()
                | Kind::Cap.bit(),
            windup_within: 10.0,
            heard: Vec::new(),
            last_seen: Vec::new(),
            max_hp: Vec::new(),
            intent: None,
            hunter: None,
            over: None,
            ran: 0,
        }
    }

    /// The world, to read.
    pub fn world(&self) -> &World {
        &self.w
    }

    /// The tape so far, finished on the frame the world is at.
    pub fn tape(&self) -> Tape {
        let mut t = self.tape.clone();
        t.finish(&self.w);
        t
    }

    // ------------------------------------------------------------------
    // Scenarios
    // ------------------------------------------------------------------

    fn list(&self) -> String {
        let mut out = String::from("fights (tier): ");
        let fights: Vec<String> = TIERS
            .iter()
            .filter(|(n, _)| sim::species::named(n).is_some())
            .map(|(n, t)| {
                if *t == 0 {
                    n.to_string()
                } else {
                    format!("{n}({t})")
                }
            })
            .collect();
        out.push_str(&fights.join(" "));
        out.push_str("\nhall: <class>'s tutorial (start hall champion)\nclasses: ");
        let classes: Vec<String> = sim::class::ALL_CLASSES
            .iter()
            .map(|c| sim::replay::class_slug(*c))
            .collect();
        out.push_str(&classes.join(" "));
        out.push_str("\nstart gnawers champion  = the tier-one pack fight");
        out
    }

    fn start(&mut self, args: &[&str]) -> String {
        let Some(&scn) = args.first() else {
            return "usage: start <scn> [class]   (try `list`)".into();
        };
        let class = match args.get(1) {
            Some(c) => match sim::replay::class_named(c) {
                Some(c) => c,
                None => return format!("no class `{c}` (try `list`)"),
            },
            None => Class::Champion,
        };
        let mut start = Start {
            classes: [class; MAX_PLAYERS],
            hunt: None,
            arena: None,
            temper: 0,
            seats: 1,
            draft: false,
        };
        if scn == "hall" {
            let Some(t) = sim::tutorial::for_class(class) else {
                return format!(
                    "{} has no tutorial hall (try champion, reaver, elementalist, blood, dual)",
                    class.name()
                );
            };
            start.arena = Some(t.arena);
        } else {
            let Some(sp) = sim::species::named(scn) else {
                return format!("no scenario `{scn}` (try `list`)");
            };
            if hunt::plans::card(sp.id).is_none() {
                return format!("{} has no hunter plan here (try `list`)", sp.name);
            }
            start.hunt = Some(sp.id);
        }
        let start = start.tidied();
        self.w = start.world();
        self.tape = Tape::begin(&self.w, BUILD);
        self.books = regions::Ledger::for_tape(&self.tape, &self.w, false);
        self.class = class;
        self.scn = scn.to_string();
        self.started = true;
        self.progress = Progress::default();
        self.heard.clear();
        self.last_seen.clear();
        self.intent = None;
        self.hunter = self.w.hunted().into_iter().flatten().next().and_then(|sp| {
            hunt::plans::card(sp)
                .map(|card| hunt::Hunter::of(card, 0, 0x2545_F491, hunt::jump_apex(class)))
        });
        self.over = None;
        self.ran = 0;
        self.aim = 0;
        self.pitch = 0;
        self.max_hp = self
            .w
            .monsters
            .iter()
            .enumerate()
            .filter_map(|(i, m)| m.map(|m| (Ent::Monster(i), m.health)))
            .collect();
        // A hall's dummy is stood up by the first frame.
        if scn == "hall" {
            self.raw(0, 2, false);
            self.ran = 0;
            self.heard.clear();
        }
        // Face the nearest thing, as a player who has just loaded in would.
        let views = self.views();
        if let Some(v) = views
            .iter()
            .filter(|v| v.ent != Ent::Fighter(0))
            .min_by(|a, b| a.gap.total_cmp(&b.gap))
        {
            let (a, p) = self.look_onto(v.point);
            self.aim = a;
            self.pitch = p;
        }
        let seen = self.observe();
        format!(
            "started {} {} (frame 0). Time is stopped until step/raw/do.\n{seen}",
            self.scn,
            class.name(),
        )
    }

    fn kit(&self) -> String {
        let kit = hunt::duel::Kit::learn(self.class);
        let mut out = format!(
            "{} buttons (startup/active/recovery frames, dmg, reach m):",
            self.class.name()
        );
        for t in kit.iter() {
            let m = sim::moves::get(self.class, t.kind);
            let button = match t.bits {
                Input::LEFT => "lmb",
                Input::RIGHT => "rmb",
                Input::MIDDLE => "mmb",
                Input::SPECIAL => "q",
                Input::MECHANIC => "e",
                _ => "?",
            };
            out.push_str(&format!(
                "\n  {button:<3} {:<20} {}/{}/{} dmg{} reach{:.1}",
                m.name,
                m.startup,
                m.active,
                m.recovery,
                m.damage,
                m.reach.to_f32_for_render()
            ));
        }
        out.push_str("\n  dodge=shift (+w/a/s/d direction)  jump=space  crouch");
        out
    }

    // ------------------------------------------------------------------
    // Time
    // ------------------------------------------------------------------

    /// **One frame**, with these buttons, recorded on the tape and fed the
    /// way the game feeds it. Returns what happened in it.
    pub(crate) fn frame(&mut self, input: Input) -> Vec<Ev> {
        let before = self.w.clone();
        if let Some(h) = self.hunter.as_mut() {
            h.watch(&self.w);
        }
        let inputs = [input, Input::default()];
        self.tape.record(self.w.frame, inputs);
        let mut all = [Input::default(); MAX_PLAYERS];
        all[0] = input;
        self.books.record(&self.w, all);
        let (due, n) = self.books.due(self.w.frame + 1);
        self.w.advance_with(inputs, &due[..n]);
        self.books.confirm_through(self.w.frame, &self.w);
        self.aim = input.aim;
        self.pitch = input.pitch;
        self.ran += 1;
        let mut evs = self.detect(&before);
        // Sounds.
        let mut cues = sound::cue::Cues::default();
        sound::cue::cues(&before, &self.w, &mut cues);
        for c in cues.iter() {
            self.heard.push(Heard {
                frame: self.w.frame,
                name: c.patch.name(),
                at: c.at,
            });
        }
        if self.heard.len() > 200 {
            self.heard.drain(..100);
        }
        if let Phase::RoundOver { winner, .. } = self.w.phase {
            let (kind, text) = if winner == QUARRY {
                (Kind::Dead, "you are dead; the creature won")
            } else {
                (Kind::Won, "the hunt is won")
            };
            if self.over.is_none() {
                self.over = Some(text.to_string());
                evs.push(Ev {
                    kind,
                    at: self.ran,
                    text: text.to_string(),
                });
            }
        }
        evs
    }

    fn can_run(&self) -> Result<(), String> {
        if !self.started {
            return Err("no scenario: `start gnawers champion`".into());
        }
        if let Some(over) = &self.over {
            return Err(format!(
                "over: {over}. `save <path>`, `score`, or `start` again"
            ));
        }
        Ok(())
    }

    /// Hold `bits` for `frames`, with the crosshair where it is.
    fn raw(&mut self, bits: u16, frames: u32, wakeable: bool) -> (Vec<Ev>, u32) {
        let mut all = Vec::new();
        let mut ran = 0;
        self.ran = 0;
        for _ in 0..frames {
            let input = Input::looking_at(bits, self.aim, self.pitch);
            let evs = self.frame(input);
            ran += 1;
            let wake = wakeable && evs.iter().any(|e| self.wake & e.kind.bit() != 0);
            let over = self.over.is_some();
            all.extend(evs);
            if wake || over {
                break;
            }
        }
        (all, ran)
    }

    /// The reply to a command that let time pass.
    fn timed(&mut self, ran: u32, evs: &[Ev], note: &str) -> String {
        let mut out = format!("+{ran}f{note}");
        // The events that happened, but not the same word twice in a row.
        for (shown, e) in evs.iter().enumerate() {
            if shown >= 6 {
                out.push_str(" ...");
                break;
            }
            out.push_str(&format!("\n  ev +{} {} {}", e.at, e.kind.name(), e.text));
        }
        out.push('\n');
        out.push_str(&self.observe());
        out
    }

    // ------------------------------------------------------------------
    // The command line
    // ------------------------------------------------------------------

    /// Run one line (commands joined by `;`) and return the reply.
    pub fn run(&mut self, line: &str) -> String {
        let mut out = Vec::new();
        for part in line.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            out.push(self.command(part));
        }
        out.join("\n")
    }

    fn command(&mut self, line: &str) -> String {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&cmd, args)) = words.split_first() else {
            return String::new();
        };
        match cmd {
            "help" | "h" | "?" => HELP.to_string(),
            "list" | "ls" => self.list(),
            "start" => self.start(args),
            "kit" => self.kit(),
            "obs" | "o" | "look?" => match self.can_see() {
                Err(e) => e,
                Ok(()) => self.observe(),
            },
            "task" | "tasks" => self.tasks(),
            "wake" => self.set_wake(args),
            "look" => self.look_cmd(args),
            "step" | "s" | "wait" => {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let Some(n) = args.first().and_then(|a| frames_of(a)).or(Some(30)) else {
                    return "step <frames|2s>".into();
                };
                let wakeable = args.contains(&"wake");
                let (evs, ran) = self.raw(0, n, wakeable);
                self.timed(ran, &evs, "")
            }
            "raw" | "hold" | "r" => {
                if let Err(e) = self.can_run() {
                    return e;
                }
                let (Some(keys), Some(n)) = (args.first(), args.get(1).and_then(|a| frames_of(a)))
                else {
                    return "raw <keys> <frames|2s>   e.g. raw w+lmb 30".into();
                };
                let bits = match keys_of(keys) {
                    Ok(b) => b,
                    Err(e) => return e,
                };
                let wakeable = args.contains(&"wake");
                let (evs, ran) = self.raw(bits, n, wakeable);
                self.timed(ran, &evs, "")
            }
            "do" | "d" => self.do_intent(args),
            "save" => match args.first() {
                None => "save <path>".into(),
                Some(path) => {
                    let text = self.tape().to_text();
                    match std::fs::write(path, &text) {
                        Ok(()) => format!(
                            "saved {path}: {} frames, end t={}. score it: cargo run -p hunt --bin replay -- {path}",
                            self.tape.len(),
                            self.w.frame
                        ),
                        Err(e) => format!("could not write {path}: {e}"),
                    }
                }
            },
            "score" => {
                let tape = self.tape();
                match hunt::replay::judge(&tape) {
                    Ok(j) => j.render(&tape, false),
                    Err(e) => format!("cannot judge: {e}"),
                }
            }
            "quit" | "exit" => "bye".into(),
            _ => format!("unknown `{cmd}`; `help`"),
        }
    }

    fn can_see(&self) -> Result<(), String> {
        if self.started {
            Ok(())
        } else {
            Err("no scenario: `start gnawers champion`".into())
        }
    }

    fn set_wake(&mut self, args: &[&str]) -> String {
        for a in args {
            if let Some(v) = a.strip_prefix("windup=") {
                if let Ok(m) = v.parse::<f32>() {
                    self.windup_within = m;
                }
                continue;
            }
            let (on, name) = match a.chars().next() {
                Some('-') => (false, &a[1..]),
                Some('+') => (true, &a[1..]),
                _ => (true, *a),
            };
            let (name, on) = match name.split_once('=') {
                Some((n, v)) => (n, v != "off" && v != "0"),
                None => (name, on),
            };
            match Kind::ALL.iter().find(|(_, n)| *n == name) {
                Some((k, _)) => {
                    if on {
                        self.wake |= k.bit();
                    } else {
                        self.wake &= !k.bit();
                    }
                }
                None => return format!("no event `{name}`"),
            }
        }
        let on: Vec<&str> = Kind::ALL
            .iter()
            .filter(|(k, _)| self.wake & k.bit() != 0)
            .map(|(_, n)| *n)
            .collect();
        format!(
            "wake: {} (windup within {}m)",
            on.join(" "),
            self.windup_within
        )
    }

    fn look_cmd(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_see() {
            return e;
        }
        match args {
            [] => {}
            ["at", rest @ ..] => {
                let name = rest.first().copied().unwrap_or("near");
                match self.resolve(name) {
                    Some(v) => {
                        let (a, p) = self.look_onto(v.point);
                        self.aim = a;
                        self.pitch = p;
                    }
                    None => return format!("no `{name}` to look at"),
                }
            }
            [yaw, rest @ ..] => {
                let Ok(d) = yaw.parse::<f32>() else {
                    return "look <yaw> [pitch] | look +20 | look at <id>".into();
                };
                let turns = d / 360.0;
                let raw = (turns * 65536.0).round() as i32;
                if yaw.starts_with('+') || yaw.starts_with('-') {
                    self.aim = (self.aim as i32).wrapping_add(raw) as u16;
                } else {
                    self.aim = raw as u16;
                }
                if let Some(p) = rest.first().and_then(|p| p.parse::<f32>().ok()) {
                    let (down, up) = sim::camera::limits();
                    let raw = ((p / 360.0) * 65536.0).round() as i32;
                    self.pitch = raw.clamp(down.neg().raw(), up.raw()) as i16;
                }
            }
        }
        format!(
            "look {:.0}/{:.0}",
            observe::deg(self.aim as f32),
            self.pitch as f32 * 360.0 / 65536.0
        )
    }

    /// Put the crosshair on a point: the simulation's own model (`aim`).
    pub(crate) fn look_onto(&self, at: V3) -> (u16, i16) {
        let me = &self.w.players[0];
        let to = at.sub(me.pos);
        let aim = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
        let pitch = sim::aim::look_onto_closely(me.pos, aim, me.aloft, me.clear, at);
        (aim, pitch)
    }

    fn do_intent(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let Some((&name, rest)) = args.split_first() else {
            return "do <auto|approach|attack|circle-left|circle-right|retreat|wait|dodge|next|prev> [target] [8s]".into();
        };
        let mut cap = DEFAULT_CAP;
        let mut target = None;
        let mut extra = None;
        for a in rest {
            if let Some(n) = frames_of(a).filter(|_| a.ends_with('s')) {
                cap = n;
            } else if target.is_none() && Ent::parse(a).is_some() || *a == "near" {
                target = Some(a.to_string());
            } else {
                extra = Some(a.to_string());
            }
        }
        let intent = match Intent::make(self, name, target.as_deref(), extra.as_deref()) {
            Ok(i) => i,
            Err(e) => return e,
        };
        self.intent = Some(intent);
        self.ran = 0;
        let mut all = Vec::new();
        let mut note = String::new();
        let mut ran = 0;
        loop {
            if ran >= cap {
                note = format!(" woke: cap ({}s)", cap / 60);
                break;
            }
            let (input, done) = self.intent_frame();
            if let Some(why) = done {
                note = format!(" woke: done ({why})");
                break;
            }
            let evs = self.frame(input);
            ran += 1;
            let hit = evs.iter().find(|e| {
                self.wake & e.kind.bit() != 0 || matches!(e.kind, Kind::Won | Kind::Dead)
            });
            if let Some(e) = hit {
                note = format!(" woke: {}", e.kind.name());
                all.extend(evs);
                break;
            }
            all.extend(evs);
            if self.over.is_some() {
                break;
            }
        }
        self.intent = None;
        self.timed(ran, &all, &note)
    }
}

/// `30` frames, or `2s` / `1.5s` seconds.
pub fn frames_of(s: &str) -> Option<u32> {
    if let Some(sec) = s.strip_suffix('s') {
        let v: f32 = sec.parse().ok()?;
        return Some((v * 60.0).round().max(0.0) as u32);
    }
    s.parse().ok()
}

/// `w+lmb` as the buttons.
pub fn keys_of(s: &str) -> Result<u16, String> {
    let mut bits = 0;
    for k in s.split('+') {
        bits |= match k {
            "-" | "none" | "" => 0,
            "w" => Input::W,
            "a" => Input::A,
            "s" => Input::S,
            "d" => Input::D,
            "jump" | "space" => Input::SPACE,
            "dodge" | "shift" => Input::SHIFT,
            "crouch" | "c" => Input::CROUCH,
            "lmb" | "l" | "left" => Input::LEFT,
            "rmb" | "right" => Input::RIGHT,
            "mmb" | "middle" => Input::MIDDLE,
            "q" | "special" => Input::SPECIAL,
            "e" | "mechanic" => Input::MECHANIC,
            "f" => Input::KEY_F,
            "r" => Input::KEY_R,
            "side1" => Input::SIDE_A,
            "side2" => Input::SIDE_B,
            other => {
                return Err(format!(
                    "no key `{other}` (w a s d jump dodge crouch lmb rmb mmb q e f r side1 side2)"
                ));
            }
        };
    }
    Ok(bits)
}

/// A bearing in degrees as the text prints it: R25, L40, 180 is behind.
pub(crate) fn bearing_text(deg: f32) -> String {
    if deg.abs() < 3.0 {
        "ahead".to_string()
    } else if deg > 0.0 {
        format!("R{:.0}", deg)
    } else {
        format!("L{:.0}", -deg)
    }
}

pub(crate) fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

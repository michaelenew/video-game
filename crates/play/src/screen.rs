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
        comes back once a person could have taken it in, which can be a little after you asked.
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
OBS     `b3 a four-legged creature, about 5 m d6.1 R25 its bar about half, head up`: id, name, distance (m),
        bearing from the look (R/L degrees, 180=behind), its health bar, and how it stands or moves.
        Only what is on your screen is listed. floor: a mark lying on the ground, and whether you stand in it.
        snd: what you heard, how near, and from where.
        A blow of yours that lands shows its number over the body, and a running total while they keep landing.
        A blow you take shows no number: your bar drops.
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

/// What the mode remembers.
pub(crate) struct Screen {
    /// The pose last told of each live slot, and when the move it is in shows.
    told: [Pose; sim::breed::world::LIVE],
    seen: [Option<Seen>; sim::breed::world::LIVE],
    /// Which way each walks, and whether it has been told since its last move.
    going: [Option<&'static str>; sim::breed::world::LIVE],
    gone: [bool; sim::breed::world::LIVE],
    /// The quarry's lane as last told: lying there, then red.
    lane: [Option<bool>; sim::breed::world::LIVE],
    /// The other bodies last seen winding up.
    winding: Vec<Ent>,
    /// Frames on which something new was first seen, and what: the last few.
    fresh: Vec<(u32, &'static str)>,
    /// The last sign of a fight, and with whom.
    fight: Option<(u32, Option<Ent>)>,
    /// The buttons the world was last sent.
    bits: u16,
    /// A bot's walk is pressing the keys, not the tester.
    pub(crate) walked: bool,
    /// Presses of a dodge, an attack or a jump, and those that were early.
    presses: u32,
    pub(crate) early: Vec<Early>,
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
            lane: [None; sim::breed::world::LIVE],
            winding: Vec::new(),
            fresh: Vec::new(),
            fight: None,
            bits: 0,
            walked: false,
            presses: 0,
            early: Vec::new(),
            hits: Box::default(),
        }
    }

    fn show(&mut self, frame: u32, what: &'static str) {
        self.fresh.push((frame, what));
        if self.fresh.len() > 32 {
            self.fresh.drain(..16);
        }
    }
}

/// A health bar, as the eye has it.
pub(crate) fn bar_word(health: i32, full: i32) -> &'static str {
    let share = health.max(0) as f32 / full.max(1) as f32;
    match share {
        s if s <= 0.0 => "empty",
        s if s < 0.18 => "nearly empty",
        s if s < 0.29 => "about a quarter",
        s if s < 0.42 => "about a third",
        s if s < 0.58 => "about half",
        s if s < 0.71 => "about two-thirds",
        s if s < 0.90 => "about three-quarters",
        s if s < 1.0 => "nearly full",
        _ => "full",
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

/// What the other creatures do, without the names and the counts the default
/// mode gives.
fn plain(doing: &str) -> String {
    let (base, floor) = doing
        .split_once(" -- ")
        .map_or((doing, None), |(a, b)| (a, Some(b)));
    let (body, rest) = base
        .split_once(", ")
        .map_or((base, None), |(a, b)| (a, Some(b)));
    let mut out = match body.split_whitespace().next().unwrap_or("") {
        "WINDUP" => "winding up".to_string(),
        "STRIKING" => "striking".to_string(),
        "recovering" => "still, after a blow".to_string(),
        "flinch" => "flinching".to_string(),
        "STUMBLED" => "stumbling".to_string(),
        "TOPPLED" => "down on its side".to_string(),
        // A state's own fields are the game's, not the screen's.
        _ => body.split('{').next().unwrap_or(body).trim().to_string(),
    };
    if let Some(rest) = rest.filter(|_| !body.contains('{')) {
        out.push_str(", ");
        out.push_str(rest);
    }
    if let Some(floor) = floor {
        out.push_str("; ");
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

fn key_name(bit: u16) -> &'static str {
    match bit {
        Input::SHIFT => "dodge",
        Input::SPACE => "jump",
        Input::LEFT => "lmb",
        Input::RIGHT => "rmb",
        _ => "mmb",
    }
}

const PRESSES: [u16; 5] = [
    Input::SHIFT,
    Input::SPACE,
    Input::LEFT,
    Input::RIGHT,
    Input::MIDDLE,
];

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

    /// **In a fight**: in the last ten seconds a creature on the screen, within
    /// the forty metres of `view::bars::RANGE`, wore the game's fighting bar (it was
    /// after you, or in a move: `view::bars::Creature::{hunting, fighting}`), or
    /// a blow landed between you and one. Over at once if that creature falls, or you do.
    pub fn in_fight(&self) -> bool {
        self.screen.as_ref().is_some_and(|s| {
            s.fight.is_some_and(|(at, who)| {
                self.w.frame.saturating_sub(at) < FIGHT_FOR
                    && !who.is_some_and(|e| self.has_fallen(e))
            })
        })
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
        }
    }

    /// Note the presses this frame's input begins, before the world has it.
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
        let starts: Vec<u32> = s.fresh.iter().map(|f| f.0).collect();
        for bit in PRESSES.into_iter().filter(|b| begun & b != 0) {
            s.presses += 1;
            let Some(start) = hunt::hand::too_soon(now, &starts) else {
                continue;
            };
            let of = s.fresh.iter().find(|f| f.0 == start).map_or("", |f| f.1);
            let e = Early {
                frame: now,
                key: key_name(bit),
                after: now - start,
                of,
            };
            s.early.push(e);
            self.side.push(format!(
                "REACTION early press frame={} key={} after={} of={} limit={REACTION}",
                e.frame, e.key, e.after, e.of
            ));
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
    /// in: time runs with no buttons down. What happened in it, and whether any did.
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
            let evs = self.frame(Input::looking_at(0, self.want.0, self.want.1));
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
    pub(crate) fn screen_frame(&mut self, before: &World, evs: Vec<Ev>) -> Vec<Ev> {
        let Some(mut s) = self.screen.take() else {
            return evs;
        };
        s.hits.frame(&self.w, 0, 1);
        let mut out = self.screen_poses(&mut s, before);
        self.screen_windups(&mut s);
        let run = s.hits.run().map(|r| r.amount);
        let last = evs.iter().rposition(|e| e.kind == Kind::Dealt);
        let (mut blow, mut down) = (false, false);
        for (i, mut e) in evs.into_iter().enumerate() {
            match e.kind {
                // The quarry's pose tells its blow; the rest wind up, unnamed.
                Kind::Windup => match self.screen_windup(&e.text) {
                    Some(text) => e.text = text,
                    None => continue,
                },
                Kind::Heard => e.text = heard(&e.text),
                Kind::Dealt => {
                    blow = true;
                    let total = run.filter(|_| Some(i) == last);
                    e.text = self.screen_dealt(&e.text, total);
                }
                Kind::Kill => e.text = killed(&e.text),
                Kind::Cost => e.text = "your own magic takes a slice of your bar".into(),
                Kind::Hit => blow |= !e.text.starts_with("you land"),
                Kind::Dead => down = true,
                _ => {}
            }
            out.push(e);
        }
        self.screen_fight(&mut s, before, blow);
        if down {
            s.fight = None;
        }
        self.screen = Some(s);
        out
    }

    /// The first quarry's pose and the lane on the floor, where they are new.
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
            if l.kind as usize != sim::breed::homes::FIRST_HUNT || !l.alive() {
                (s.told[i], s.seen[i], s.lane[i]) = (Pose::Level, None, None);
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
            let (_, top) = sim::breed::world::size_of(l.kind as usize);
            let middle = sim::breed::world::stands(l).add(V3::new(
                Fx::ZERO,
                Fx::from_raw(top.raw() / 2),
                Fx::ZERO,
            ));
            // The floor first: it lies there from the move's first frame.
            let lane = self.lane(l);
            let told = s.lane[i];
            match lane {
                None => s.lane[i] = None,
                Some((live, on, shown)) if shown && told != Some(live) => {
                    s.lane[i] = Some(live);
                    let text = if live && told.is_some() {
                        "the lane on the floor turns red".to_string()
                    } else {
                        format!("{} lane on the floor ahead of it", colour(live))
                    };
                    say(s, Some("mark"), format!("{text}{}", stood(on)));
                }
                _ => {}
            }
            s.going[i] = pose::going(was, l, w.players[0].pos);
            s.gone[i] &= l.act != 3;
            let pose = pose::now(l, s.seen[i].as_ref());
            // Walking off after a move is a thing to see, once.
            if pose == Pose::Level
                && s.told[i] == Pose::Level
                && !s.gone[i]
                && s.going[i] == Some("away from you")
                && self.visible(middle)
            {
                s.gone[i] = true;
                say(s, None, "it walks away from you, head up".to_string());
            }
            if pose == s.told[i] || !self.visible(middle) {
                continue;
            }
            let from = std::mem::replace(&mut s.told[i], pose);
            if let Some(text) = pose.sentence(from) {
                say(s, pose.to_answer(), text.to_string());
            }
        }
        out
    }

    /// The lane of the first quarry's run: red yet, whether you stand in it,
    /// and whether any of it is on the screen.
    fn lane(&self, l: &sim::breed::world::Live) -> Option<(bool, bool, bool)> {
        let w = &self.w;
        pose::move_of(l)?;
        let ground = w.terrain();
        let cue = sim::breed::world::stone_cue(l, w.frame as i32, w.map_origin(), &ground)?;
        let line = cue.line?;
        let me = w.players[0].pos;
        let to = me.sub(line.from);
        let ahead = m(to.x) * m(line.dir.x) + m(to.z) * m(line.dir.z);
        let aside = (m(to.x) * m(line.dir.z) - m(to.z) * m(line.dir.x)).abs();
        let on = ahead >= 0.0 && ahead <= m(line.length) && aside <= m(line.half);
        let shown = (0..=4).any(|k| {
            let p = pose::along(&line, Fx::ratio(k, 4));
            let y = ground.floor_below(p.add(V3::Y)).add(Fx::ratio(1, 8));
            self.visible(V3::new(p.x, y, p.z))
        });
        Some((cue.live, on, shown))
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
            if kind == sim::breed::homes::FIRST_HUNT || l.act != 3 {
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
            }
        }
        s.winding = now;
    }

    /// Is there a fight: `view::bars` says which creature is after you, as the
    /// game's own bars do.
    fn screen_fight(&self, s: &mut Screen, before: &World, blow: bool) {
        let w = &self.w;
        let me = w.players[0].pos;
        if blow {
            s.fight = Some((w.frame, None));
        }
        let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        let bars = view::bars::collect(before, w, 1.0);
        for (slot, c) in bars.iter().enumerate() {
            let Some(c) = c.filter(|c| c.hunting || c.fighting) else {
                continue;
            };
            let mid = |k: usize| fx((c.lo[k] + c.hi[k]) / 2.0);
            let at = V3::new(mid(0), mid(1), mid(2));
            if flat_gap(at, me) > view::bars::RANGE || !self.visible(at) {
                continue;
            }
            let ent = if slot >= view::bars::BRED_AT {
                Ent::Bred(w.bred.live[slot - view::bars::BRED_AT].kind as usize)
            } else if slot >= view::bars::CRITTERS_AT {
                let i = slot - view::bars::CRITTERS_AT;
                Ent::Critter(eye::id_of_critter(w, self.meadow(), i))
            } else {
                Ent::Monster(slot)
            };
            s.fight = Some((w.frame, Some(ent)));
            return;
        }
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
        if ent == Ent::Bred(sim::breed::homes::FIRST_HUNT) {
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
    fn screen_dealt(&self, text: &str, total: Option<i32>) -> String {
        let (who, rest) = text.rsplit_once(" for ").unwrap_or((text, ""));
        let lost = rest.split(',').next().unwrap_or("");
        let mut out = format!("{who}: {lost} over it");
        let hp = rest
            .split("hp ")
            .nth(1)
            .and_then(|h| h.split(' ').next()?.split_once('/'))
            .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
        if let Some((left, full)) = hp {
            out.push_str(&format!("; its bar {}", bar_word(left, full)));
        }
        if let Some(total) = total {
            out.push_str(&format!("; running total {total}"));
        }
        out
    }

    /// How a body looks, for `obs`.
    pub(crate) fn screen_doing(&self, v: &View) -> String {
        if v.ent == Ent::Bred(sim::breed::homes::FIRST_HUNT)
            && let Some(slot) = self.w.bred.slot_of(sim::breed::homes::FIRST_HUNT)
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
                pose.held().to_string()
            };
            if marks > 0 {
                out.push_str(&format!(", {marks} marks"));
            }
            if let Some((live, on, true)) = self.lane(l) {
                out.push_str(&format!(
                    "\nfloor: {} lane on the floor ahead of it{}",
                    colour(live),
                    stood(on)
                ));
            }
            return out;
        }
        plain(&v.doing)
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
        format!("its bar {word}, ")
    }

    /// What you are doing, as your own body shows it.
    pub(crate) fn screen_action(&self) -> &'static str {
        use sim::state::Action;
        match self.w.players[0].action {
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
        let (early, presses) = self
            .screen
            .as_ref()
            .map_or((0, 0), |s| (s.early.len(), s.presses));
        let line = format!("REACTION early presses: {early} of {presses}");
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
    // draws it so for this mode (`eye::Options::game_lane`).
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

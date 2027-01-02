//! **A fight with a creature told as exchanges**: one line each, joined from the
//! sim's own records (`tell exchange`, docs/context/first-hour/evidence-measures.md
//! "Can a hunt be narrated yet").
//!
//! An *exchange* is one damaging move of a bred creature, from the first frame it
//! is seen winding up to the last frame of its recovery. What each line says:
//!
//! 1. **the warning**: the move (named as the game names it: a stone attack by its
//!    own name, else its `MoveKind`), the frames of notice (`MoveSpec::startup`),
//!    how far and which way off the fighter's look, whether it is on the fighter's
//!    screen (`aim::in_view`), and the floor mark the picture draws (`stone_cue`);
//! 2. **the move**: its reach against the gap to the fighter on the first frame of
//!    its strike, and whether it landed;
//! 3. **the recovery as an opening**: the frames it cannot act (`MoveSpec::recovery`,
//!    counted as observed), whether the fighter's blow landed inside them, and
//!    how many they threw, how many landed and how long they were within reach
//!    ([`crate::opening`]);
//! 4. **the outcome**: taken in full, what armour took of it, dodged, guarded
//!    or out of reach, with the fighter's hp before and after;
//! 5. **the fall**, when the blow threw the fighter: thrown, floored, and how and
//!    when they got up ([`crate::fall`]).
//!
//! After each fight comes the same fight as the fight sheet's row
//! ([`crate::observed`]), one line a column.
//!
//! Every fact is read from the snapshots a frame apart; the few that are not are
//! named in [`INFERRED`]. A blow that stuns without throwing is told as its
//! hit-stun or stagger; one that leaves no health has no fall in the sim (the
//! fighter is stood up at the gate in the same frame), so it is told as felled.
//! `tell` may use floats; the sim it reads does not.

use std::collections::BTreeMap;
use std::fmt::Write;

use sim::breed::build::MoveKind;
use sim::breed::stone::Attack;
use sim::breed::world;
use sim::math::{atan2_turns, wrap_turns};
use sim::replay::Tape;
use sim::state::Action;
use sim::{Class, Fx, Input, V3, World, aim, moves};

use crate::fall::{self, Fall, Falls};
use crate::observed::{Blow, Hit, Row};
use crate::opening::{self, Opening, Ruler};

/// A creature further than this (metres, along the floor) on the first frame of
/// its windup is not in the fight.
const IN_FIGHT: f32 = 40.0;

/// Frames after its strike ends that a hp loss is still its blow (a slab in the air).
const LATE: i32 = 6;

/// What the report reads by inference, not off a field; printed under the summary.
pub const INFERRED: [&str; 12] = [
    "reach vs gap: MoveSpec::reach is printed beside the flat gap to the creature's middle (world::stands); reach is measured from its body, not its middle, so a gap over the reach still lands (stomp 1.9 m reach landed at 3.2 m). The sim's own hit volume (blow_out) is not intersected, so 'why it missed' is told only by dodge, guard or its floor mark",
    "landed: the fighter lost hp, or armour took some, between the warning and LATE frames after the strike; the Live::struck bit is read only to say whose blow threw you",
    "on your screen: the look is the recorded input's aim and pitch, not the folded-in creature turning; the point asked is the creature's middle",
    "floor mark colour (amber, red, purple) is not in the sim: only which mark (ring, line, mark) and whether the fighter stands on it",
    "opening: the move's recovery frames from its spec; for the first quarry this is world::spent_cue's window, for any other kind it is the same arithmetic, not a brain flag",
    "the fall: whose blow threw you is the creature whose struck bit was set on that frame, else the one in its strike; how you got up is read from the state it left and the state it entered, not from the key",
    "early and late: a jump or roll off the floor in the first or the second half of the window; the sim has no such words. A press too soon is a jump, or a roll with a direction, first pressed while neither was allowed",
    "within reach: would the blow last thrown (before any, the class's first click), thrown from that spot and turned level to the animal's nearest part, touch it? A swing is asked of state::hitbox against the posed body, without any step the move itself takes; a blow the crosshair places goes by its declared reach plus the body radius, and the summary says so. It does not ask whether you were free to act",
    "blows thrown and landed: thrown is a move with damage coming out (or still out, unspent, as the recovery began), at whatever it was aimed; landed is a frame the animal lost health, so a move that hits twice, or a mark or effect that bites later, counts each time and can pass the number thrown",
    "recoveries: only of moves seen from their windup within 40 m; the health budget is the animal's full health over the mean of your blows landed in its recoveries, the killing one left out",
    "the observed row, dodges: a press is the frame a dodge began, after the warning's first frame and before the strike ended; of several in one move the last is timed. 'By your dodge' is a dodge out at any time up to the strike's end and no health lost: whether its invulnerable frames or the step it took did it is not read. One move may be told against two animals winding up at once",
    "the observed row, hits: a blow is a frame the animal lost health, whoever struck it; health lost is the whole between a warning and its strike's end, so two animals striking at once share it; the blow that felled you shows what you had left, not what it was worth",
];

/// What a creature's record does not hold, said once a summary.
const ITS_FALL: &str = "not exposed (its record holds a flinch and no fall)";

/// How far the fighter walks from where it was warned before it has "moved", metres.
const MOVED: f32 = 0.6;

/// How fast the first quarry's Charge carries its body along the lane, metres
/// a second (the Fights lead's replay of walk Q, 2027-01-02: about 14).
const CHARGE_SPEED: f32 = 14.0;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

fn flat(a: V3, b: V3) -> f32 {
    m(a.sub(b).flat_len())
}

/// Degrees the point is off the look, right positive.
fn off_look(look: u16, from: V3, to: V3) -> f32 {
    let d = to.sub(from);
    m(wrap_turns(
        atan2_turns(d.z, d.x).sub(Fx::from_raw(i32::from(look))),
    )) * 360.0
}

/// One exchange, as it was read. Frames are simulation frames at 60 a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Exchange {
    pub kind: usize,
    pub name: String,
    /// The move as the game names it.
    pub mv: String,
    pub warn_frame: u32,
    /// Frames of notice left when it was first seen (the whole startup, normally).
    pub notice: i32,
    pub startup: i32,
    pub active: i32,
    pub recovery: i32,
    pub damage: i32,
    pub reach: f32,
    pub dist: f32,
    /// Degrees off the fighter's look, right positive.
    pub bearing: f32,
    pub on_screen: bool,
    /// What the floor shows, if a stone cue is playing.
    pub mark: Option<String>,
    /// Whether the fighter stood on that mark when the strike began.
    pub on_mark: Option<bool>,
    /// The flat gap on the strike's first frame.
    pub gap: Option<f32>,
    pub landed: bool,
    pub hp_before: i32,
    pub hp_after: i32,
    /// The fighter's health at full.
    pub hp_full: i32,
    pub turned: i32,
    pub armour: Option<String>,
    pub dodged: bool,
    /// Dodges begun between its warning and the end of its strike.
    pub dodges: u32,
    /// The last of them, in frames after the warning was first seen.
    pub dodge_at: Option<i32>,
    /// The fighter's place when it was warned (flat), and the frame after
    /// that it first stood `MOVED` m from it. For a tracking Charge: did it
    /// move while the lane was still following, or after it froze?
    pub pos0: Option<V3>,
    pub moved_at: Option<i32>,
    /// Where the fighter and the creature's middle were on the frame the lane
    /// froze, and how far across that line the fighter stood at the strike (m).
    pub freeze: Option<(V3, V3)>,
    pub across: Option<f32>,
    /// A travelling Charge's body takes time to reach a fighter out along its
    /// lane (`CHARGE_SPEED`), so where the fighter stands is asked again when
    /// it arrives (the floor mark's own test stays the strike's first frame): the frame, whether it has been asked, where the
    /// body set off from, and whether the fighter had run beyond its run.
    pub arrive_at: Option<u32>,
    pub arrived: bool,
    pub set_off: Option<V3>,
    pub outran: bool,
    /// At the arrival frame the fighter was beyond the whole run of the lane.
    pub beyond: bool,
    pub guarded: bool,
    /// The hit-stun or stagger the fighter was put in, frames.
    pub stun: Option<(&'static str, u16)>,
    /// What the blow did to the fighter's feet, if it threw them.
    pub fall: Option<Fall>,
    /// The longest flinch a blow of the fighter's put it in, frames.
    pub flinch: u8,
    /// The fighter had no health left (and was stood up at the gate).
    pub felled: bool,
    /// Frames of recovery observed before it could act again.
    pub open_seen: i32,
    /// The fighter's blows that came out in its recovery, whatever they met.
    pub thrown: u32,
    /// Frames of its recovery the fighter was within reach of it.
    pub in_reach: i32,
    /// The fighter's damaging blows on it: in its windup, its strike, its recovery.
    pub blows: [(u32, i32); 3],
    pub died: bool,
    pub end_frame: u32,
}

fn secs(f: i32) -> String {
    format!("{:.1} s ({f} f)", f as f32 / 60.0)
}

impl Exchange {
    fn lost(&self) -> i32 {
        (self.hp_before - self.hp_after).max(0)
    }

    /// Was the recovery an opening the fighter's blow used?
    /// The frames of this move's warning through which its lane follows the
    /// fighter, for the first quarry's Charge (`FirstChargeTrack`), else none.
    pub fn tracks(&self) -> Option<i32> {
        (self.kind == sim::breed::homes::FIRST_HUNT && self.mv == "charge")
            .then(|| (self.startup * sim::tuning::first_charge_track().raw()) >> 16)
    }

    pub fn opening_used(&self) -> bool {
        self.blows[2].0 > 0
    }

    /// What the fighter did with its recovery.
    pub fn opening(&self) -> Opening {
        Opening {
            thrown: self.thrown,
            landed: self.blows[2].0,
            in_reach: self.in_reach,
            seen: self.open_seen,
        }
    }

    /// The exchange in one line.
    pub fn line(&self) -> String {
        let mut s = String::new();
        let t = self.warn_frame as f32 / 60.0;
        write!(
            s,
            "{t:6.1}s (frame {})  {} {}: ",
            self.warn_frame, self.name, self.mv
        )
        .unwrap();
        // 1. the warning.
        let look = if self.bearing.abs() < 3.0 {
            "dead ahead".to_string()
        } else if self.bearing > 0.0 {
            format!("{:.0} deg right of your look", self.bearing)
        } else {
            format!("{:.0} deg left of your look", -self.bearing)
        };
        write!(
            s,
            "WARNING {} of notice{}, {:.0} m off, {look}, {}",
            secs(self.notice),
            if self.startup - self.notice > 2 {
                format!(
                    " (first seen {} f into a {} f windup)",
                    self.startup - self.notice,
                    self.startup
                )
            } else {
                String::new()
            },
            self.dist,
            if self.on_screen {
                "on your screen"
            } else {
                "OFF your screen"
            },
        )
        .unwrap();
        match &self.mark {
            Some(mark) => write!(s, ", floor shows {mark}").unwrap(),
            None => s.push_str(", no floor mark"),
        }
        // 2. the move.
        match self.gap {
            Some(gap) => write!(
                s,
                "; MOVE reach {:.1} m, you stood {gap:.1} m from its middle when it struck{}, {}",
                self.reach,
                match self.on_mark {
                    Some(true) => " on its mark",
                    Some(false) => " off its mark",
                    None => "",
                },
                if self.landed {
                    "it landed"
                } else {
                    "it missed"
                },
            )
            .unwrap(),
            None => s.push_str("; MOVE it never struck (ended in its windup)"),
        }
        // 2b. a Charge whose lane follows the fighter for part of its warning.
        if let Some(t) = self.tracks() {
            write!(
                s,
                "; LANE follows you for the first {t} f of {} then freezes; ",
                self.startup
            )
            .unwrap();
            if let Some(x) = self.across {
                write!(s, "when its body arrived you stood {x:.1} m across its line from where you were when it froze; ").unwrap();
            }
            match (self.moved_at, self.dodge_at) {
                (None, None) => s.push_str("you did not move or dodge in the warning"),
                (moved, dodge) => {
                    let when = |f: i32| {
                        format!(
                            "f{f} ({})",
                            if f < t {
                                "BEFORE the freeze"
                            } else {
                                "AFTER the freeze"
                            }
                        )
                    };
                    if let Some(f) = moved {
                        write!(s, "you first moved {MOVED} m at {}", when(f)).unwrap();
                    }
                    if let Some(f) = dodge {
                        write!(
                            s,
                            "{}dodge pressed at {}",
                            if moved.is_some() { ", " } else { "" },
                            when(f)
                        )
                        .unwrap();
                    }
                }
            }
        }
        // 3. the recovery.
        if self.died && self.open_seen == 0 {
            s.push_str("; RECOVERY none, it died first");
        } else {
            write!(
                s,
                "; RECOVERY unable to act {}{}, {}; {}",
                secs(self.recovery),
                if self.open_seen == self.recovery {
                    String::new()
                } else {
                    format!(" ({} f seen before it moved again)", self.open_seen)
                },
                if self.opening_used() {
                    format!(
                        "your blow landed inside it ({} blow{} for {})",
                        self.blows[2].0,
                        if self.blows[2].0 == 1 { "" } else { "s" },
                        self.blows[2].1
                    )
                } else {
                    "no blow of yours landed in it".to_string()
                },
                self.opening().text()
            )
            .unwrap();
        }
        if self.blows[0].0 + self.blows[1].0 > 0 {
            write!(
                s,
                " (also {} for {} while it wound up or struck)",
                self.blows[0].0 + self.blows[1].0,
                self.blows[0].1 + self.blows[1].1
            )
            .unwrap();
        }
        if self.flinch > 0 {
            write!(s, ", your blow flinched it for {} f", self.flinch).unwrap();
        }
        // 4. the outcome.
        let lost = self.lost();
        let worn = self
            .armour
            .as_ref()
            .map_or(String::new(), |a| format!(" ({a})"));
        let out = if self.felled {
            "blow felled you".to_string()
        } else if self.landed && self.turned > 0 && lost == 0 {
            format!(
                "your armour{worn} took {} of {}, all of it",
                self.turned, self.turned
            )
        } else if self.landed && self.turned > 0 {
            format!(
                "your armour{worn} took {} of {}, {lost} reached you",
                self.turned,
                self.turned + lost
            )
        } else if self.landed {
            format!("blow taken in full, {lost}")
        } else if self.dodged {
            "blow avoided by your dodge".to_string()
        } else if self.guarded {
            "blow avoided by your guard".to_string()
        } else {
            match (self.gap, self.on_mark) {
                _ if self.beyond => {
                    "blow avoided, you were beyond its run when its body arrived".to_string()
                }
                _ if self.outran => {
                    "blow avoided, you outran it (beyond its run when its body arrived)".to_string()
                }
                (_, Some(false)) => "blow avoided, you were off its mark".to_string(),
                _ => "blow avoided".to_string(),
            }
        };
        write!(
            s,
            "; OUTCOME {out}, hp {} -> {}",
            self.hp_before, self.hp_after
        )
        .unwrap();
        if let (Some((what, left)), None) = (self.stun, self.fall) {
            write!(s, ", {what} {left} f (you kept your feet)").unwrap();
        }
        if self.felled {
            s.push_str(", stood up again at the gate");
        }
        // 5. the fall.
        if let Some(fall) = &self.fall {
            write!(s, "; {}", fall.text()).unwrap();
        }
        s
    }
}

/// One creature's fight: the exchanges of it, and the blows outside any.
#[derive(Clone, Debug, Default)]
struct Fight {
    kind: usize,
    name: String,
    first_warn: u32,
    first_blow: Option<u32>,
    dealt: i32,
    outside: (u32, i32),
    /// Blows landed in its recoveries that left it standing, and their damage.
    full: (u32, i32),
    /// Some of the time within reach went by a move's declared reach.
    declared: bool,
    exchanges: Vec<Exchange>,
    /// The fall each exchange began, by its place in the reader's list.
    falls: Vec<Option<usize>>,
    died: Option<u32>,
    /// Which try at it this was (a felled fighter starts over), from 1.
    attempt: u32,
    /// The frame the fighter was felled, which ended this try.
    felled: Option<u32>,
    /// Every blow that took health off it.
    hits: Vec<Hit>,
    /// Its health when last seen.
    left: Option<i32>,
    /// The least it was seen with.
    lowest: Option<i32>,
    /// The fighter's blows thrown during its moves, by which.
    thrown: Vec<((Class, u8), u32)>,
}

struct Open {
    ex: Exchange,
    last_a: i16,
    /// The furthest frame of the move seen.
    peak: i32,
    index: u8,
    late: i32,
    lane: bool,
    /// Its recovery has begun.
    recovering: bool,
    /// Which of the reader's falls this blow began.
    fall: Option<usize>,
}

/// Reads a run frame by frame, as `Tape::play` shows it.
#[derive(Default)]
pub struct Reader {
    open: BTreeMap<usize, Open>,
    fights: BTreeMap<usize, Fight>,
    /// Fights ended by the fighter being felled: each attempt is its own.
    done: Vec<Fight>,
    attempt: u32,
    falls: Falls,
    /// The last blow the fighter threw, and the class they threw it as.
    blow: Option<(Class, u8)>,
    /// Falls no exchange began: another sort of blow.
    stray: Vec<usize>,
}

impl Fight {
    fn close(&mut self, o: Open) {
        self.exchanges.push(o.ex);
        self.falls.push(o.fall);
    }

    /// Its recoveries, in order.
    fn openings(&self) -> Vec<Opening> {
        let seen = self.exchanges.iter().filter(|e| e.open_seen > 0);
        seen.map(Exchange::opening).collect()
    }

    fn threw(&mut self, blow: (Class, u8)) {
        match self.thrown.iter_mut().find(|(b, _)| *b == blow) {
            Some((_, n)) => *n += 1,
            None => self.thrown.push((blow, 1)),
        }
    }

    /// The fight sheet's columns as this try filled them.
    fn row(&self, tries: usize) -> String {
        let blow = self.thrown.iter().rev().max_by_key(|(_, n)| *n);
        let blow = blow.map(|((class, kind), _)| {
            let m = moves::get(*class, *kind);
            Blow {
                name: m.name,
                startup: i32::from(m.startup),
                active: i32::from(m.active),
                recovery: i32::from(m.recovery),
            }
        });
        Row {
            name: &self.name,
            attempt: self.attempt,
            tries,
            exchanges: &self.exchanges,
            hits: &self.hits,
            health: self.health(),
            left: self.left,
            lowest: self.lowest,
            died: self.died,
            felled: self.felled,
            blow,
        }
        .text()
    }

    /// Its health at full, if it has one number for it.
    fn health(&self) -> Option<i32> {
        (self.kind != sim::breed::quarry::QUARRY).then(|| world::health_of(self.kind))
    }
}

fn on_screen(w: &World, input: Input, point: V3) -> bool {
    let stones = sim::stones::gather(&w.players);
    let ground = w.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &ground,
    };
    let look = Input::looking_at(0, input.aim, input.pitch);
    aim::in_view(0, look, point, sim::tuning::SCREEN_HALF_VIEW, &scene)
}

/// What a stone cue is showing on the floor, and whether the fighter is on it.
fn floor(cue: &sim::breed::stone::Cue, me: V3) -> (String, bool) {
    let on_line = |line: &sim::breed::stone::Line| {
        let to = me.sub(line.from);
        let along = m(to.x) * m(line.dir.x) + m(to.z) * m(line.dir.z);
        let side = (m(to.x) * m(line.dir.z) - m(to.z) * m(line.dir.x)).abs();
        along >= 0.0 && along <= m(line.length) && side <= m(line.half)
    };
    match cue.attack {
        Attack::Stamp => {
            let (at, r) = cue.field.or(cue.core).unwrap_or((me, Fx::ZERO));
            (
                format!(
                    "a stamp ring {:.0} m across, its middle {:.0} m from you",
                    m(r) * 2.0,
                    flat(at, me)
                ),
                flat(at, me) <= m(r),
            )
        }
        Attack::Crack => match cue.line {
            Some(l) => (format!("a line {:.0} m long", m(l.length)), on_line(&l)),
            None => ("a crack".to_string(), false),
        },
        Attack::Hurl => match cue.field {
            Some((at, r)) => (
                format!("a hurl mark {:.0} m from you", flat(at, me)),
                flat(at, me) <= m(r),
            ),
            None => ("a hurl".to_string(), false),
        },
    }
}

/// Where in its move a blow of this frame met the creature: 0 its windup, 1 its
/// strike, 2 its recovery. The sim steps the creature before it lands the
/// fighter's blows, so this is the frame after's, or the one before's if the
/// move ended on it.
fn phase(prev: &world::Live, now: &world::Live, ex: &Exchange, index: u8) -> Option<usize> {
    let at = [now, prev]
        .into_iter()
        .find(|l| l.act == 3 && l.index == index)?;
    let a = i32::from(at.act_a);
    Some(if a < ex.startup {
        0
    } else if a < ex.startup + ex.active {
        1
    } else {
        2
    })
}

fn name_of(kind: usize) -> String {
    let body = play::bred_name(kind, false);
    if kind == sim::breed::homes::FIRST_HUNT {
        format!("the quarry ({body})")
    } else {
        format!("b{kind} ({body})")
    }
}

/// Did a dodge begin between these two frames?
fn began_dodge(before: Action, after: Action) -> bool {
    match (before, after) {
        (Action::Dodge { left: was }, Action::Dodge { left }) => left > was,
        (_, Action::Dodge { .. }) => true,
        _ => false,
    }
}

impl Reader {
    /// One frame: the world before, the inputs, the world after.
    pub fn observe(
        &mut self,
        before: &World,
        inputs: [Input; sim::state::MAX_PLAYERS],
        after: &World,
    ) {
        let (me_b, me_a) = (&before.players[0], &after.players[0]);
        let lost = (me_b.health - me_a.health).max(0);
        // Made whole somewhere else by a road or a lesson is no fall.
        let elsewhere = before.arena != after.arena
            || before.standing_course().is_some() != after.standing_course().is_some();
        let felled = me_a.health <= 0 || !elsewhere && hunt::bred::stood_up(me_b, me_a);
        // What the armour took, and only that: a coat lost with the fighter
        // at the gate took nothing.
        let back = match (me_b.kit.armour(), me_a.kit.armour()) {
            (Some(_), Some(_)) => (me_a.kit.turned() - me_b.kit.turned()).max(0),
            (Some(_), None) if !felled => me_b.kit.armour_left().unwrap_or(0),
            _ => 0,
        };
        let thrown = self.falls.observe(before, inputs[0], after, felled);
        if let Some(i) = thrown {
            match self.thrower(before, after) {
                Some(kind) => self.open.get_mut(&kind).unwrap().fall = Some(i),
                None => self.stray.push(i),
            }
        }
        let threw = opening::threw(me_b, me_a);
        if let Some(blow) = threw {
            self.blow = Some((me_a.class, blow));
        }
        let kinds: Vec<usize> = after.bred.drawn(after.arena).collect();
        for kind in kinds {
            let Some(s) = after.bred.slot_of(kind) else {
                continue;
            };
            let l = after.bred.live[s];
            let prev = before
                .bred
                .slot_of(kind)
                .map(|i| before.bred.live[i])
                .filter(|p| p.alive());
            // The fighter's blow on it this frame, by the phase it was in.
            let dealt = prev.map_or(0, |p| (i32::from(p.health) - i32::from(l.health)).max(0));
            let (moves, n) = world::moves_of(kind);
            let phase = match (&prev, self.open.get(&kind)) {
                (Some(p), Some(o)) => Some(phase(p, &l, &o.ex, o.index).unwrap_or(2)),
                _ => None,
            };
            if let (Some(2), Some(o)) = (phase, self.open.get_mut(&kind)) {
                let began = !std::mem::replace(&mut o.recovering, true);
                if threw.is_some() || (began && opening::still_out(me_b)) {
                    o.ex.thrown += 1;
                }
            }
            if let (Some(blow), true) = (threw, self.open.contains_key(&kind)) {
                let fight = self.fights.get_mut(&kind).unwrap();
                fight.threw((me_a.class, blow));
            }
            if dealt > 0 {
                let fight = self.fights.get_mut(&kind);
                let first = fight.as_ref().is_none_or(|f| f.first_blow.is_none());
                if let Some(f) = self.fights.get_mut(&kind) {
                    f.dealt += dealt;
                    if first {
                        f.first_blow = Some(after.frame);
                    }
                    if phase.is_none() {
                        f.outside.0 += 1;
                        f.outside.1 += dealt;
                    }
                } else {
                    // A blow before any warning: kept so the first-blow time is true.
                    self.fights.insert(
                        kind,
                        Fight {
                            kind,
                            name: name_of(kind),
                            first_warn: u32::MAX,
                            first_blow: Some(after.frame),
                            attempt: self.attempt + 1,
                            dealt,
                            outside: (1, dealt),
                            ..Fight::default()
                        },
                    );
                }
                let f = self.fights.get_mut(&kind).unwrap();
                f.hits.push(Hit {
                    in_recovery: phase == Some(2),
                    damage: dealt,
                });
                if phase == Some(2) && l.alive() {
                    f.full.0 += 1;
                    f.full.1 += dealt;
                }
                if let (Some(ph), Some(o)) = (phase, self.open.get_mut(&kind)) {
                    o.ex.blows[ph].0 += 1;
                    o.ex.blows[ph].1 += dealt;
                    if prev.is_some_and(|p| p.stun == 0) {
                        o.ex.flinch = o.ex.flinch.max(l.stun);
                    }
                }
            }
            // Felled, the place is set right again: its health then is the next try's.
            if let (Some(f), false) = (self.fights.get_mut(&kind), felled) {
                let health = i32::from(l.health);
                f.left = Some(health);
                f.lowest = Some(f.lowest.map_or(health, |low| low.min(health)));
            }
            // An open exchange: what this frame did to the fighter.
            if let Some(o) = self.open.get_mut(&kind) {
                let a = i32::from(l.act_a);
                let moving = l.alive() && l.act == 3 && l.index == o.index && l.act_a >= o.last_a;
                let struck_end = o.ex.startup + o.ex.active;
                let phase_a = if moving {
                    a
                } else {
                    struck_end + o.late.max(0)
                };
                if phase_a < struck_end + LATE || !moving {
                    // Windup, strike, and a few frames after: the blow's own hp.
                    if o.late <= LATE {
                        o.ex.hp_after = me_a.health;
                        o.ex.turned += back;
                        if back > 0 && o.ex.armour.is_none() {
                            o.ex.armour =
                                me_b.kit.armour().map(|a| format!("{a:?}").to_lowercase());
                        }
                        if lost > 0 || back > 0 {
                            o.ex.landed = true;
                            // Where the fighter stood as the blow landed (before it threw
                            // them), across the frozen lane's line: not where they ended.
                            if !o.ex.arrived
                                && let Some((at, from)) = o.ex.freeze
                            {
                                o.ex.arrived = true;
                                let (dx, dz) = (m(at.x) - m(from.x), m(at.z) - m(from.z));
                                let (px, pz) =
                                    (m(me_b.pos.x) - m(from.x), m(me_b.pos.z) - m(from.z));
                                let long = (dx * dx + dz * dz).sqrt().max(0.01);
                                o.ex.across = Some(((dx * pz - dz * px) / long).abs());
                            }
                        }
                        if felled {
                            o.ex.felled = true;
                            o.ex.landed = true;
                            // The health after a fall is the gate's, not the blow's.
                            o.ex.hp_after = 0;
                        }
                    }
                }
                if a >= struck_end && moving {
                    o.late += 1;
                }
                // Once it has moved on, its clock is another act's.
                let before_end = moving && a <= struck_end;
                if before_end && began_dodge(me_b.action, me_a.action) {
                    o.ex.dodges += 1;
                    o.ex.dodge_at = Some((after.frame - o.ex.warn_frame) as i32);
                }
                match me_a.action {
                    Action::Dodge { .. } if before_end => o.ex.dodged = true,
                    Action::Guard { .. } | Action::BlockStun { .. } if before_end => {
                        o.ex.guarded = true
                    }
                    Action::HitStun { left } if lost > 0 => o.ex.stun = Some(("hit-stun", left)),
                    Action::Stagger { left } if lost > 0 => o.ex.stun = Some(("stagger", left)),
                    _ => {}
                }
                if o.ex.freeze.is_none() && moving && o.ex.tracks().is_some_and(|t| a >= t) {
                    o.ex.freeze = Some((me_a.pos, world::stands(&l)));
                }
                if o.ex.moved_at.is_none()
                    && before_end
                    && o.ex.pos0.is_some_and(|p| flat(p, me_a.pos) >= MOVED)
                {
                    o.ex.moved_at = Some((after.frame - o.ex.warn_frame) as i32);
                }
                o.peak = o.peak.max(a);
                if moving && a >= o.ex.startup && o.ex.gap.is_none() {
                    o.ex.gap = Some(flat(
                        world::stands(&l),
                        if felled { me_b.pos } else { me_a.pos },
                    ));
                    if o.lane && o.ex.tracks().is_some() {
                        let g = o.ex.gap.unwrap_or(0.0);
                        o.ex.arrive_at = Some(after.frame + (g / CHARGE_SPEED * 60.0) as u32);
                        o.ex.set_off = Some(world::stands(&l));
                    }
                    if let Some((at, from)) = o.ex.freeze {
                        // The lane ran from the creature to where you stood when it froze.
                        let (dx, dz) = (m(at.x) - m(from.x), m(at.z) - m(from.z));
                        let (px, pz) = (m(me_a.pos.x) - m(from.x), m(me_a.pos.z) - m(from.z));
                        let long = (dx * dx + dz * dz).sqrt().max(0.01);
                        o.ex.across = Some(((dx * pz - dz * px) / long).abs());
                    }
                    if o.lane {
                        let ground = after.terrain();
                        let cue =
                            world::stone_cue(&l, after.frame as i32, after.map_origin(), &ground);
                        if let Some(c) = cue {
                            o.ex.on_mark = Some(floor(&c, me_a.pos).1);
                        }
                    }
                }
                if let (Some(f), false) = (o.ex.arrive_at, o.ex.arrived)
                    && after.frame >= f
                {
                    o.ex.arrived = true;
                    if let Some(p) = o.ex.set_off {
                        let far = flat(p, me_a.pos) > o.ex.reach;
                        // Within its run when the strike began and past it when
                        // the body came: a runner.
                        o.ex.outran = far && o.ex.gap.is_some_and(|g| g <= o.ex.reach);
                        o.ex.beyond = far && !o.ex.outran;
                    }
                    if let Some((at, from)) = o.ex.freeze {
                        let (dx, dz) = (m(at.x) - m(from.x), m(at.z) - m(from.z));
                        let (px, pz) = (m(me_a.pos.x) - m(from.x), m(me_a.pos.z) - m(from.z));
                        let long = (dx * dx + dz * dz).sqrt().max(0.01);
                        o.ex.across = Some(((dx * pz - dz * px) / long).abs());
                    }
                }
                if moving && a >= struck_end {
                    o.ex.open_seen += 1;
                    if let Some(blow) = opening::measured_by(me_a, self.blow) {
                        let (near, ruler) = opening::within(after, me_a, blow, &l);
                        o.ex.in_reach += i32::from(near);
                        self.fights.get_mut(&kind).unwrap().declared |= ruler == Ruler::Declared;
                    }
                }
                o.last_a = l.act_a;
                if !moving || !l.alive() {
                    let mut o = self.open.remove(&kind).unwrap();
                    o.ex.end_frame = before.frame;
                    o.ex.died = !l.alive();
                    // A move that ended before its strike never reached it.
                    if o.peak < o.ex.startup {
                        o.ex.gap = None;
                    }
                    self.fights.get_mut(&kind).unwrap().close(o);
                }
            }
            if !l.alive() {
                if let Some(f) = self.fights.get_mut(&kind) {
                    f.died.get_or_insert(after.frame);
                }
                continue;
            }
            // A new damaging move, in sight.
            if l.act == 3 && !self.open.contains_key(&kind) {
                let Some(spec) = moves[..n].get(l.index as usize).copied().flatten() else {
                    continue;
                };
                let a = i32::from(l.act_a);
                if spec.damage <= 0 || a >= spec.startup {
                    continue;
                }
                let at = world::stands(&l);
                let dist = flat(at, me_a.pos);
                if dist > IN_FIGHT {
                    continue;
                }
                let ground = after.terrain();
                let cue = world::stone_cue(&l, after.frame as i32, after.map_origin(), &ground);
                let mv = match cue {
                    Some(c) if spec.kind == MoveKind::Conjure => c.attack.name().to_string(),
                    _ => format!("{:?}", spec.kind).to_lowercase(),
                };
                let (_, top) = world::size_of(kind);
                let point = at.add(V3::new(Fx::ZERO, Fx::from_raw(top.raw() / 2), Fx::ZERO));
                let (mark, on_mark) = match cue.map(|c| floor(&c, me_a.pos)) {
                    Some((text, on)) => (Some(text), Some(on)),
                    None => (None, None),
                };
                let ex = Exchange {
                    kind,
                    name: name_of(kind),
                    mv,
                    warn_frame: after.frame,
                    notice: spec.startup - a,
                    startup: spec.startup,
                    active: spec.active,
                    recovery: spec.recovery,
                    damage: spec.damage,
                    reach: m(spec.reach),
                    dist,
                    bearing: off_look(inputs[0].aim, me_a.pos, at),
                    on_screen: on_screen(after, inputs[0], point),
                    mark,
                    on_mark,
                    pos0: Some(me_a.pos),
                    hp_before: me_b.health,
                    hp_after: me_a.health,
                    hp_full: me_a.full_health(),
                    ..Exchange::default()
                };
                let fight = self.fights.entry(kind).or_insert_with(|| Fight {
                    kind,
                    name: name_of(kind),
                    first_warn: u32::MAX,
                    attempt: self.attempt + 1,
                    ..Fight::default()
                });
                fight.first_warn = fight.first_warn.min(after.frame);
                self.open.insert(
                    kind,
                    Open {
                        lane: cue.is_some(),
                        ex,
                        last_a: l.act_a,
                        peak: a,
                        index: l.index,
                        late: 0,
                        recovering: false,
                        fall: None,
                    },
                );
            }
        }
        // Being felled ends every fight there was: the next try is a new one.
        if felled {
            for (kind, o) in std::mem::take(&mut self.open) {
                let mut o = o;
                o.ex.end_frame = after.frame;
                if let Some(f) = self.fights.get_mut(&kind) {
                    f.close(o);
                }
            }
            for mut f in std::mem::take(&mut self.fights).into_values() {
                f.felled = Some(after.frame);
                self.done.push(f);
            }
            self.attempt += 1;
        }
    }

    /// Whose move threw the fighter this frame: the creature whose blow is newly
    /// marked as landed on them, else the one in its strike.
    fn thrower(&self, before: &World, after: &World) -> Option<usize> {
        let live = |w: &World, kind| w.bred.slot_of(kind).map(|s| w.bred.live[s]);
        let marked = |kind: &usize| {
            let was = live(before, *kind).map_or(0, |l| l.struck);
            live(after, *kind).is_some_and(|l| l.struck & !was & 1 != 0)
        };
        let striking = |(kind, o): (&usize, &Open)| {
            let a = live(after, *kind).filter(|l| l.act == 3 && l.index == o.index)?;
            let (a, from) = (i32::from(a.act_a), o.ex.startup);
            (a >= from && a < from + o.ex.active + LATE).then_some(*kind)
        };
        self.open
            .keys()
            .copied()
            .find(marked)
            .or_else(|| self.open.iter().find_map(striking))
    }

    /// Everything the run held, told.
    pub fn finish(self, end: &World) -> String {
        let (fights, stray) = self.fights(end);
        report(fights, &stray)
    }

    /// The hunt's blows landed a recovery in one line, every try together and
    /// then each, for `tell journey`'s ledger.
    pub fn hunt(self, end: &World) -> String {
        let (fights, _) = self.fights(end);
        let tries: Vec<(u32, Vec<Opening>)> = fights
            .iter()
            .filter(|f| f.kind == sim::breed::homes::FIRST_HUNT)
            .map(|f| (f.attempt, f.openings()))
            .filter(|(_, all)| !all.is_empty())
            .collect();
        let all: Vec<Opening> = tries.iter().flat_map(|t| t.1.iter().copied()).collect();
        let mut s = format!("in the hunt, {}", opening::tally(&all));
        for (n, all) in &tries {
            write!(s, "; try {n}: {:.1} over {}", opening::mean(all), all.len()).unwrap();
        }
        s
    }

    fn fights(mut self, end: &World) -> (Vec<Fight>, Vec<Fall>) {
        for (kind, o) in std::mem::take(&mut self.open) {
            let mut o = o;
            o.ex.end_frame = end.frame;
            self.fights.get_mut(&kind).unwrap().close(o);
        }
        let mut all = self.done;
        all.extend(self.fights.into_values());
        // A fall outlasts the move that began it, so it is joined on here.
        for f in &mut all {
            for (ex, i) in f.exchanges.iter_mut().zip(&f.falls) {
                ex.fall = i.map(|i| self.falls.all[i]);
            }
        }
        let stray: Vec<Fall> = self.stray.iter().map(|i| self.falls.all[*i]).collect();
        (all, stray)
    }
}

fn report(mut fights: Vec<Fight>, stray: &[Fall]) -> String {
    let mut out = String::new();
    fights.retain(|f| !f.exchanges.is_empty());
    if fights.is_empty() && stray.is_empty() {
        return "No creature made a damaging move within 40 m of the fighter in this run.\n".into();
    }
    let mut all: Vec<&Exchange> = fights.iter().flat_map(|f| f.exchanges.iter()).collect();
    all.sort_by_key(|e| e.warn_frame);
    for e in &all {
        writeln!(out, "{}", e.line()).unwrap();
    }
    for f in stray {
        writeln!(
            out,
            "{:6.1}s  a blow outside every exchange above: {}",
            f.at as f32 / 60.0,
            f.text()
        )
        .unwrap();
    }
    for f in &fights {
        let n = f.exchanges.len();
        let hit = f.exchanges.iter().filter(|e| e.landed).count();
        let turned: i32 = f.exchanges.iter().map(|e| e.turned).sum();
        let lost: i32 = f
            .exchanges
            .iter()
            .map(|e| (e.hp_before - e.hp_after).max(0))
            .sum();
        let openings: Vec<&Exchange> = f.exchanges.iter().filter(|e| e.open_seen > 0).collect();
        let used = openings.iter().filter(|e| e.opening_used()).count();
        write!(
            out,
            "\nSUMMARY {} (try {}{}): {n} exchange{}, you were hit {hit} time{} ({lost} hp lost, armour took {turned}); openings used {used} of {}",
            f.name,
            f.attempt,
            if f.felled.is_some() { ", ended when you were felled" } else { "" },
            if n == 1 { "" } else { "s" },
            if hit == 1 { "" } else { "s" },
            openings.len(),
        )
        .unwrap();
        write!(out, "; {}", opening::tally(&f.openings())).unwrap();
        if f.declared {
            out.push_str(" (reach by the move's declared reach)");
        }
        let falls = f.exchanges.iter().filter_map(|e| e.fall.as_ref());
        write!(out, "; {}", fall::tally(falls)).unwrap();
        let flinches = f.exchanges.iter().filter(|e| e.flinch > 0).count();
        write!(
            out,
            "; your blows flinched it in {flinches}; whether they threw or floored it: {ITS_FALL}"
        )
        .unwrap();
        write!(
            out,
            "; your blows outside any of its moves: {} for {}",
            f.outside.0, f.outside.1
        )
        .unwrap();
        match f.first_blow {
            Some(b) if b >= f.first_warn => write!(
                out,
                "; first warning to first blow landed {:.1} s",
                (b - f.first_warn) as f32 / 60.0
            ),
            Some(b) => write!(
                out,
                "; your first blow ({:.1} s) came {:.1} s BEFORE its first warning",
                b as f32 / 60.0,
                (f.first_warn - b) as f32 / 60.0
            ),
            None => write!(out, "; no blow of yours landed on it"),
        }
        .unwrap();
        match f.died {
            Some(d) => writeln!(out, "; it fell at {:.1} s", d as f32 / 60.0),
            None => writeln!(out, "; it was still standing at the end"),
        }
        .unwrap();
        writeln!(out, "  {}", opening::budget(f.health(), f.full)).unwrap();
        let tries = fights.iter().filter(|g| g.kind == f.kind).count();
        out.push_str(&f.row(tries));
    }
    writeln!(out, "\nRead by inference, not off a field:").unwrap();
    for i in INFERRED {
        writeln!(out, "  - {i}").unwrap();
    }
    out
}

/// A tape read through, and the world at its end.
fn read(tape: &Tape) -> Result<(Reader, World), String> {
    let start = tape.world()?;
    let mut reader = Reader::default();
    let mut books = regions::Ledger::for_tape(tape, &start, false);
    let end = tape.play(&mut books, |b, i, a| reader.observe(b, i, a))?;
    Ok((reader, end))
}

/// Replay a tape and tell every exchange in it.
pub fn tell_exchanges(tape: &Tape) -> Result<String, String> {
    let (reader, end) = read(tape)?;
    let told = reader.finish(&end);
    Ok(if tape.matched(&end) == Some(false) {
        format!(
            "WARNING: this tape did not play back to the end it was saved at (another build, or a start set up by hand): what follows is another fight.\n{told}"
        )
    } else {
        told
    })
}

/// Replay a tape and tell only the hunt's blows landed a recovery.
pub fn tell_hunt(tape: &Tape) -> Result<String, String> {
    let (reader, end) = read(tape)?;
    Ok(reader.hunt(&end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn charge() -> Exchange {
        Exchange {
            kind: sim::breed::homes::FIRST_HUNT,
            name: "the quarry (a four-legged creature, about 6 m)".into(),
            mv: "charge".into(),
            warn_frame: 600,
            notice: 54,
            startup: 54,
            active: 20,
            recovery: 72,
            damage: 24,
            reach: 3.0,
            dist: 14.0,
            bearing: 35.0,
            on_screen: true,
            mark: Some("a line 14 m long".into()),
            on_mark: Some(true),
            gap: Some(2.1),
            hp_before: 100,
            hp_after: 76,
            landed: true,
            open_seen: 72,
            blows: [(0, 0), (0, 0), (1, 30)],
            ..Exchange::default()
        }
    }

    #[test]
    fn a_windup_a_recovery_and_a_blow_read_in_order() {
        let s = charge().line();
        let at = |w: &str| s.find(w).unwrap_or_else(|| panic!("{w} missing from {s}"));
        assert!(at("WARNING 0.9 s (54 f) of notice") < at("MOVE reach 3.0 m"));
        assert!(at("MOVE") < at("RECOVERY unable to act 1.2 s (72 f)"));
        assert!(at("RECOVERY") < at("OUTCOME blow taken in full, 24"));
        assert!(s.contains("35 deg right of your look") && s.contains("on your screen"));
        assert!(s.contains("floor shows a line 14 m long"));
        assert!(s.contains("your blow landed inside it (1 blow for 30)"));
        assert!(s.contains("hp 100 -> 76"));
        assert!(!s.contains('\n'));
    }

    #[test]
    fn a_blow_on_armour_says_how_much_the_armour_took() {
        let mut e = charge();
        e.hp_after = 88;
        e.turned = 12;
        e.armour = Some("mail".into());
        assert!(
            e.line()
                .contains("your armour (mail) took 12 of 24, 12 reached you")
        );
        e.hp_after = 100;
        e.turned = 24;
        assert!(
            e.line()
                .contains("your armour (mail) took 24 of 24, all of it")
        );
    }

    #[test]
    fn a_miss_says_why_and_an_unseen_warning_says_so() {
        let mut e = charge();
        e.landed = false;
        e.hp_after = 100;
        e.dodged = true;
        e.on_screen = false;
        e.blows[2] = (0, 0);
        let s = e.line();
        assert!(s.contains("avoided by your dodge") && s.contains("OFF your screen"));
        assert!(s.contains("no blow of yours landed in it"));
        e.dodged = false;
        e.on_mark = Some(false);
        assert!(
            e.line().contains("off its mark")
                && e.line().contains("avoided, you were off its mark")
        );
    }

    #[test]
    fn a_tracking_charge_says_whether_the_fighter_moved_before_the_lane_froze() {
        let mut e = charge();
        e.startup = 66;
        e.dodge_at = None;
        e.moved_at = None;
        assert!(e.line().contains("did not move or dodge"), "{}", e.line());
        e.moved_at = Some(10);
        e.dodge_at = Some(50);
        let line = e.line();
        let t = e.tracks().unwrap();
        assert!(t > 0 && t < 66, "{t}");
        assert!(line.contains("at f10 (BEFORE the freeze)"), "{line}");
        assert!(
            line.contains("dodge pressed at f50 (AFTER the freeze)"),
            "{line}"
        );
        // Another move, or another animal's, is not told a lane.
        e.mv = "stomp".into();
        assert!(!e.line().contains("LANE"), "{}", e.line());
    }
}

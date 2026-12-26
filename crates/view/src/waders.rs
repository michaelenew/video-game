//! **The Lakestilts, posed**: how a wading bird stands, steps, drinks, notices
//! and bolts, from nothing but what the herd's snapshot already says.
//!
//! The body is the family's (`sim::family`, decision 0106): a skeleton and a
//! cut, a [`Cut`] of forty integers, and a gait *computed* from the cut -- a
//! foot's place a function of the cycle's phase, the leg two links solved to
//! meet it. What this file adds is the part the family leaves to a species:
//! **which pose each mood and each frame of a clock asks for**, and the two
//! cuts themselves, sized to the boxes the herd is hit in (an adult's crown
//! 3.6 m, a young one's 1.8; the spike's own entries in `sim::family::entries`
//! are 5.2 m and 2.4, the page's first draft).
//!
//! Everything here is a pure function of one critter, the herd's mood and a
//! fraction of a frame:
//!
//! - **the head** is the box's top. `Critter::body` already says how tall the
//!   creature is this frame -- a head rising or dropping over twelve frames --
//!   so the neck is drawn to where the hit test says the crown is, and the
//!   drawing cannot disagree with the box at either end;
//! - **the feet** are the critter's own clock and speed: a cycle is `speed x
//!   period` metres of ground, so a planted foot never slides, and no
//!   renderer clock is read, so a rollback re-poses a body exactly;
//! - **the moods** are [`lakestilts::Mood`], the sentinel is the leader flag,
//!   a flinch is the critter's own state.
//!
//! Floating point is fine on this side of the boundary; nothing allocates
//! (a [`Pose`] is a few hundred bytes on the stack).

use sim::beast::Pose;
use sim::critter::{Critter, flag, is};
use sim::family::{self, Cut, b};
use sim::fixed::Fx;
use sim::math::V3;
use sim::species::Species;
use sim::species::lakestilts::{self, Duty, Mood};

// ---------------------------------------------------------------------------
// The two cuts
// ---------------------------------------------------------------------------

sim::cut_species!(
    ADULT,
    ADULT_BONES,
    ADULT_PARTS,
    ADULT_SPECIES,
    "Lakestilt",
    Cut {
        name: "Lakestilt",
        thigh: 70,
        shank: 80,
        ankle: 10,
        girth: 3,
        hip_span: 15,
        hip_drop: 8,
        toe: 38,
        toe_wide: 7,
        stand: 96,
        body_len: 100,
        body_deep: 62,
        body_wide: 42,
        tail: 36,
        wing: 52,
        neck: [54, 54, 50],
        neck_girth: 11,
        neck_pitch: [150, 90, -120],
        head: 22,
        head_deep: 12,
        head_wide: 11,
        head_pitch: -150,
        bill: 62,
        bill_deep: 5,
        bill_wide: 4,
        bill_pitch: -50,
        cycle: 240,
        duty: 62,
        lift: 40,
        sway: 4,
        bob: 12,
        drink: -250,
        dip: 130,
    }
);

sim::cut_species!(
    YOUNG,
    YOUNG_BONES,
    YOUNG_PARTS,
    YOUNG_SPECIES,
    "Lakestilt young",
    Cut {
        name: "Lakestilt young",
        // Young proportions, not an adult at half size: a short leg and a
        // short neck under a big round head, a stub of a bill, a plump body.
        thigh: 27,
        shank: 31,
        ankle: 6,
        girth: 4,
        hip_span: 9,
        hip_drop: 5,
        toe: 19,
        toe_wide: 4,
        stand: 96,
        body_len: 52,
        body_deep: 42,
        body_wide: 34,
        tail: 8,
        wing: 16,
        neck: [27, 27, 25],
        neck_girth: 9,
        neck_pitch: [165, 75, -110],
        head: 18,
        head_deep: 13,
        head_wide: 12,
        head_pitch: -150,
        bill: 11,
        bill_deep: 6,
        bill_wide: 6,
        bill_pitch: -40,
        cycle: 117,
        duty: 60,
        lift: 20,
        sway: 2,
        bob: 20,
        drink: -250,
        dip: 130,
    }
);

/// The species table and cut of a kind of the herd.
pub fn of(young: bool) -> (&'static Species, &'static Cut) {
    if young {
        (&YOUNG_SPECIES, &YOUNG)
    } else {
        (&ADULT_SPECIES, &ADULT)
    }
}

// ---------------------------------------------------------------------------
// What the snapshot says
// ---------------------------------------------------------------------------

/// What one body is doing, read off the snapshot. Plain numbers: the pose is
/// a function of nothing else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub young: bool,
    pub mood: Mood,
    /// Flat speed, metres a second.
    pub speed: f32,
    /// Frames on its animation clock, with the fraction of the next one the
    /// picture is drawn at.
    pub clock: f32,
    /// How tall the head is: nought with the crown at its drinking height,
    /// one with it up. The hit box's own top, as a share.
    pub head: f32,
    /// A blow just landed: one at the start, nought when it has passed.
    pub flinch: f32,
    /// Down: nought on its feet, one on its side.
    pub down: f32,
    /// How far a corpse at the end of its time has gone into the ground.
    pub sunk: f32,
    /// The sentinel, the one with a job.
    pub sentinel: bool,
    /// Which body, so no two keep the same time.
    pub slot: usize,
    /// The herd's defence it is in the middle of, if any
    /// (`sim::species::lakestilts`: the kick, the jab, the charge).
    pub defence: Defence,
}

/// **Which of the herd's three answers a body is in the middle of**, and how
/// far through it: the one place the drawing reads the simulation's move
/// clock (`Critter::state`, `act` and `timer`), so that a wind-up is on the
/// body for exactly its startup frames -- as long as the hit test is going
/// to wait -- and the strike and the recovery are on it for theirs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Defence {
    pub answer: Answer,
    pub stage: Stage,
    /// How far through the stage: nought at its first frame, one at its end.
    pub t: f32,
    /// Frames into the stage, with the picture's share of a frame: what the
    /// charge's run-up is eased over.
    pub done: f32,
    /// **How much of the closing stance shows**, nought to one: a mob or the
    /// sentinel on a job and running at a fighter, until it throws. Read off
    /// how fast the body is going (a rise from rest, so it eases in with the
    /// body's own acceleration and out with its braking), and kept through
    /// the wind-up's first frames, which hand over from it.
    pub lead: f32,
}

impl Defence {
    /// Not answering anything.
    pub const NONE: Defence = Defence {
        answer: Answer::None,
        stage: Stage::Wind,
        t: 0.0,
        done: 0.0,
        lead: 0.0,
    };
}

/// How far into a wind-up the full pose is reached, as a share of the
/// startup: fast enough to be a sign at once, and then held, so that the rest
/// of the startup is a pose the fighter can see and decide about.
const WIND_IN: f32 = 0.3;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Speed, in metres a second, at which the closing stance is all there.
const CLOSE_FULL: f32 = 2.5;
/// Frames the charge's neck takes to go from the lowered horns to the run, and
/// back out of it.
const RUN_IN: f32 = 6.0;
const RUN_OUT: f32 = 12.0;

/// What a [`Defence`] asks of the pose: every one is nought to one, and a pure
/// function of the move clock, so none of them can pop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weights {
    /// The closing stance.
    pub lead: f32,
    /// The wind-up.
    pub wind: f32,
    /// The blow thrown.
    pub thrust: f32,
    /// The charge's neck, out of its lowered horns and into the run.
    pub run: f32,
}

impl Defence {
    /// **How much of each part shows**: the wind-up comes in over the first
    /// [`WIND_IN`] of the startup and stays to its last frame, the blow goes
    /// out through the active frames, and both come back through the recovery
    /// (the blow first). The closing stance is handed over from, not cut.
    pub fn weights(&self) -> Weights {
        let none = Weights {
            lead: self.lead,
            wind: 0.0,
            thrust: 0.0,
            run: 0.0,
        };
        if self.answer == Answer::None {
            return none;
        }
        match self.stage {
            Stage::Wind => Weights {
                wind: smooth(self.t / WIND_IN),
                ..none
            },
            Stage::Strike => Weights {
                lead: 0.0,
                wind: 1.0,
                thrust: smooth(self.t * 2.0),
                run: smooth(self.done / RUN_IN),
            },
            Stage::Recover => Weights {
                lead: 0.0,
                wind: 1.0 - smooth(self.t),
                thrust: 1.0 - smooth(self.t * 3.0),
                run: 1.0 - smooth(self.done / RUN_OUT),
            },
        }
    }
}

/// The herd's three answers (`lakestilts::KICK`, `JAB`, `CHARGE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    None,
    /// A leg cocked, then thrown round: the cornered adult.
    Kick,
    /// The neck coiled and the bill drawn back, then thrown out: the mob.
    Jab,
    /// The head down and a foot at the ground, then the run: the sentinel.
    Charge,
}

/// A move's three stages, the simulation's own: startup (the warning),
/// active (the blow), recovery (the opening).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Wind,
    Strike,
    Recover,
}

/// A body's cue. `alpha` is how far between the last two simulation frames the
/// picture is; `slot` the body's index in the herd.
pub fn cue(c: &Critter, sp: &Species, mood: Mood, alpha: f32, slot: usize) -> Cue {
    let young = c.kind == lakestilts::YOUNG;
    let body = c.body(sp);
    let up = sim::critter::stat_fx(sp, c.kind, sim::critter::CritterField::Height);
    let leads = c.has(flag::LEADER) && !young;
    let top = if leads {
        up.add(lakestilts::knob_fx(lakestilts::Knob::SentinelExtra))
    } else {
        up
    };
    let low = lakestilts::knob_fx(if young {
        lakestilts::Knob::DownYoung
    } else {
        lakestilts::Knob::DownAdult
    });
    let (h, t, l) = (
        body.height.to_f32_for_render(),
        top.to_f32_for_render(),
        low.to_f32_for_render().min(t_of(up)),
    );
    let flinch_for = 20.0;
    let speed = Vec2(c.vel.x.to_f32_for_render(), c.vel.z.to_f32_for_render()).len();
    Cue {
        young,
        mood,
        speed,
        clock: c.clock as f32 + alpha,
        head: ((h - l) / (t - l).max(0.01)).clamp(0.0, 1.0),
        flinch: if c.state == is::FLINCH {
            (c.timer as f32 / flinch_for).clamp(0.0, 1.0)
        } else {
            0.0
        },
        // Over by its death clock, a tall one slower than a short one; and at
        // the very end it goes into the ground rather than being gone.
        down: sim::critter::died(sp, c).map_or(0.0, |d| {
            crate::wild::toppled(d as f32 + alpha, t_of(up)).max(0.001)
        }),
        sunk: if c.state == is::DEAD {
            smooth(1.0 - (c.timer as f32 - alpha) / SINKS_FOR)
        } else {
            0.0
        },
        sentinel: leads,
        slot,
        defence: defence(c, sp, alpha),
    }
}

/// **The defence a critter is in**, read off its move clock: which row, which
/// stage, and how far through it, with the fraction of a frame the picture is
/// drawn at. A stage's timer counts down to its end (`pack::tick`), so the
/// share done is what has gone of its span.
fn defence(c: &Critter, sp: &Species, alpha: f32) -> Defence {
    // Closing: on a job and not yet thrown (`act` is still the bolt), or in
    // the wind-up of the job's own answer, which hands over from it.
    let job = matches!(lakestilts::duty(c), Duty::Mob | Duty::Charge);
    let going = Vec2(c.vel.x.to_f32_for_render(), c.vel.z.to_f32_for_render()).len();
    let closing = job
        && (c.state == is::PROWL && c.act == lakestilts::BOLT
            || c.state == is::STARTUP && matches!(c.act, lakestilts::JAB | lakestilts::CHARGE));
    let lead = if closing {
        smooth(going / CLOSE_FULL)
    } else {
        0.0
    };
    let answer = match c.act {
        lakestilts::KICK => Answer::Kick,
        lakestilts::JAB => Answer::Jab,
        lakestilts::CHARGE => Answer::Charge,
        _ => Answer::None,
    };
    let row = sp.attack(c.act);
    let (stage, span) = match c.state {
        is::STARTUP => (Stage::Wind, row.startup),
        is::ACTIVE => (Stage::Strike, row.active),
        is::RECOVERY => (Stage::Recover, row.recovery),
        _ => {
            return Defence {
                lead,
                ..Defence::NONE
            };
        }
    };
    if answer == Answer::None || span == 0 {
        return Defence {
            lead,
            ..Defence::NONE
        };
    }
    let done = span.saturating_sub(c.timer) as f32 + alpha;
    Defence {
        answer,
        stage,
        t: (done / span as f32).clamp(0.0, 1.0),
        done,
        lead,
    }
}

/// A corpse goes into the ground over its last so many frames.
const SINKS_FOR: f32 = 120.0;

fn t_of(v: Fx) -> f32 {
    v.to_f32_for_render()
}

struct Vec2(f32, f32);

impl Vec2 {
    fn len(&self) -> f32 {
        self.0.hypot(self.1)
    }
}

// ---------------------------------------------------------------------------
// The shapes a neck takes
// ---------------------------------------------------------------------------

/// Where the five links of the neck point, **in the world**, in turns, up
/// positive: three neck links, the head and the bill. A body's neck is drawn
/// by blending these.
type Line = [f32; 5];

/// Head up and easy: a long S, the lower neck leaning forward, the middle
/// drawn back, the head carried level.
const EASY: Line = [0.195, 0.29, 0.215, -0.02, -0.10];
/// Head up and **taut**: the neck straight as a post, the bill level and
/// pointed. What a noticing animal does, and the sentinel's whole job.
const TAUT: Line = [0.225, 0.26, 0.25, 0.0, -0.02];
/// Head down, drinking: the neck hooked tight in front of the chest, the
/// bill into the water.
const DRINK: Line = [0.02, -0.08, -0.17, -0.17, -0.14];
/// Running: the neck thrown straight out forward and low, level with the
/// back, the head and bill stretched on in front -- the line of a bird that
/// is not looking, but going. (The first line rose off the shoulders and bent
/// back down: a hump, and a crouching monkey.)
const FLEE: Line = [0.03, 0.0, -0.01, -0.03, -0.05];
/// **The jab's wind-up**: the neck reared into an S, the lower neck up and the
/// rest leaned back over the shoulders, the head held *high* and cocked
/// forward on its last hinge, the bill levelled at the fighter -- a heron or
/// a goose rearing to strike. (The first line brought the head down and round
/// at the height of the shoulders, and from the front that was a bird
/// drinking.)
const JAB_WIND: Line = [0.235, 0.36, 0.33, -0.05, -0.05];
/// **The jab, thrown**: the coil let go in one line, the neck straight out
/// level and the bill reaching.
const JAB_STRIKE: Line = [0.10, 0.07, 0.04, 0.0, -0.02];
/// **The charge's wind-up**: the head down and thrust out low in front of the
/// shoulders, the bill pointed at the ground ahead -- a bull's lowered horns.
const CHARGE_WIND: Line = [0.05, -0.03, -0.07, -0.17, -0.15];
/// **Closing on a fighter**: a mob or a sentinel on its way to throw
/// something. The head comes down off the easy line and the bill points at
/// the one it is coming for.
const CLOSING: Line = [0.16, 0.12, 0.04, -0.07, -0.12];
/// The kick's neck: held up, drawn back and taut, the head cocked above the
/// raised leg.
const KICK_WIND: Line = [0.20, 0.22, 0.20, -0.04, -0.07];
/// The young's easy line, a little shorter in the neck and rounder.
const EASY_YOUNG: Line = [0.205, 0.29, 0.21, -0.03, -0.09];

fn blend(a: Line, b: Line, t: f32) -> Line {
    let mut o = [0.0; 5];
    for i in 0..5 {
        o[i] = a[i] + (b[i] - a[i]) * t;
    }
    o
}

/// A sine of `period` frames, a power of two, so the clock's wrap at 65536 is
/// a whole number of them and a body that has lived eighteen minutes does not
/// jump; `offset` is a share of a period.
fn wave(tick: f32, period: f32, offset: f32) -> f32 {
    ((tick / period + offset).fract() * std::f32::consts::TAU).sin()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

// ---------------------------------------------------------------------------
// The gait: a cycle is speed x period
// ---------------------------------------------------------------------------

/// Frames in one cycle (two steps) at each gait, **powers of two** so that the
/// clock's wrap at 65536 is a whole number of cycles and nothing pops: a
/// walk, a brisk walk (the herd going back to its place) and a run.
fn period(young: bool, speed: f32) -> f32 {
    match (young, speed) {
        (false, s) if s < 2.4 => 128.0,
        (false, s) if s < 5.5 => 64.0,
        (false, _) => 32.0,
        (true, s) if s < 2.4 => 64.0,
        (true, s) if s < 5.5 => 32.0,
        (true, _) => 16.0,
    }
}

/// How the legs are held: a crouch (the share of the leg's length it stands
/// at, percent), and how a foot leaves the ground.
#[derive(Clone, Copy)]
struct Style {
    stand: i32,
    duty: i32,
    lift: i32,
    /// The body pitched about its hips, turns, nose up positive.
    pitch: f32,
    neck: Line,
    /// The tail's pitch.
    tail: f32,
    /// How far the wings stand off the body, turns.
    wings: f32,
}

// ---------------------------------------------------------------------------
// The pose
// ---------------------------------------------------------------------------

/// **The pose a cue asks for**: the family's legs at the gait's phase, the
/// neck drawn to the crown, the body held as the mood holds it.
pub fn pose(cue: &Cue) -> Pose {
    let (_, cut) = of(cue.young);
    let tick = cue.clock;
    let slot = cue.slot as f32;
    let (easy, up_stand) = if cue.young {
        (EASY_YOUNG, 96)
    } else {
        (EASY, 96)
    };

    // How hard it is running, how loud the herd's mood is.
    let bolting = cue.mood == Mood::Bolting;
    let alert = cue.mood == Mood::Alert || cue.sentinel && cue.mood != Mood::Calm;
    let run = if bolting {
        ((cue.speed - 0.5) / 5.0).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // The head's up line: easy when the herd is at ease, taut when it is not.
    let up_line = if alert { TAUT } else { easy };
    // Slow life in a standing neck: a sway, and the sentinel's looking about.
    let sway = 0.012 * wave(tick, 512.0, slot * 0.27);
    let mut up_line = up_line;
    if !alert {
        up_line[0] += sway;
        up_line[2] -= sway * 0.6;
        up_line[3] += sway * 1.5;
    }
    let mut line = blend(DRINK, up_line, cue.head);
    // Running throws the neck forward as the legs gather speed.
    line = blend(line, FLEE, run);

    let up = Style {
        stand: up_stand,
        duty: cut.duty,
        lift: cut.lift,
        pitch: 0.0,
        neck: line,
        tail: 0.0,
        wings: 0.0,
    };
    // Drinking is a crouch, the body pitched down over its legs.
    let drinking = 1.0 - cue.head;
    let mut s = up;
    s.stand = lerp(up.stand as f32, 94.0, drinking) as i32;
    s.pitch = lerp(0.0, -0.02, drinking);
    s.tail = lerp(0.0, 0.07, drinking);
    // Tension: alert holds the legs straight and the body a little back.
    if alert && cue.head > 0.5 {
        s.stand = 100;
        s.pitch = 0.012;
        s.tail = -0.02;
    }
    // Running: the body level and a little forward on long straight legs
    // (a crouch bent the knees and read as a monkey), reaching and
    // airborne between strides, the wings half open for balance.
    if run > 0.0 {
        s.stand = lerp(s.stand as f32, 93.0, run) as i32;
        s.duty = lerp(s.duty as f32, 34.0, run) as i32;
        s.lift = lerp(s.lift as f32, cut.lift as f32 * 2.3, run) as i32;
        s.pitch = lerp(s.pitch, -0.03, run);
        s.tail = lerp(s.tail, 0.03, run);
        s.wings = lerp(s.wings, 0.16, run);
    }

    // **The herd's answers**: what the body does through a move's startup,
    // blow and recovery, from the move's own clock. The wind-up is the
    // warning, so it is the loudest thing on the body: a different line of
    // neck, a different height, the wings out, one leg doing something.
    let d = cue.defence;
    let Weights {
        lead,
        wind: w,
        thrust,
        run: run_up,
    } = d.weights();
    let mut leg: Option<[(f32, f32); 2]> = None;
    let side = if cue.slot % 2 == 0 { 0 } else { 1 };
    // The jab's head is cocked over to one side as well, so that from the
    // front the bill is a line across the picture and not a point at it.
    let mut cock = 0.0;
    if lead > 0.0 {
        s.neck = blend(s.neck, CLOSING, 0.85 * lead);
        s.wings = s.wings.max(0.07 * lead);
        s.pitch = lerp(s.pitch, -0.02, 0.85 * lead);
    }
    match d.answer {
        Answer::None => {}
        Answer::Jab => {
            s.neck = blend(s.neck, blend(JAB_WIND, JAB_STRIKE, thrust), w);
            // Reared up on straight legs, the body back, the wings thrown
            // right out so they show from the front; and the lunge forward.
            s.stand = lerp(s.stand as f32, 100.0, w) as i32;
            s.pitch = lerp(s.pitch, 0.05 - 0.08 * thrust, w);
            s.wings = s.wings.max(0.25 * w);
            s.tail = lerp(s.tail, -0.03, w);
            cock = (if side == 0 { 0.13 } else { -0.13 }) * w * (1.0 - thrust);
        }
        Answer::Charge => {
            s.neck = blend(s.neck, blend(CHARGE_WIND, FLEE, run_up), w);
            s.stand = lerp(s.stand as f32, 88.0, w) as i32;
            s.pitch = lerp(s.pitch, -0.05, w);
            s.wings = s.wings.max(0.18 * w);
            // The paw: a foot raised and dragged back, again and again, a
            // sixteen-frame beat (a power of two, so the clock's wrap is a
            // whole number of them).
            let u = (tick / 16.0 + slot * 0.31).fract();
            let (thigh, shin) = if u < 0.5 {
                let r = smooth(u * 2.0);
                (lerp(-0.02, 0.17, r), lerp(0.0, -0.22, r))
            } else {
                let r = smooth((u - 0.5) * 2.0);
                (lerp(0.17, -0.07, r), lerp(-0.22, 0.04, r))
            };
            let mut l = [(0.0, 0.0); 2];
            l[side] = (thigh * w * (1.0 - thrust), shin * w * (1.0 - thrust));
            leg = Some(l);
        }
        Answer::Kick => {
            s.neck = blend(s.neck, KICK_WIND, w);
            s.stand = lerp(s.stand as f32, 100.0, w) as i32;
            s.pitch = lerp(s.pitch, 0.04, w);
            s.wings = s.wings.max(0.20 * w);
            s.tail = lerp(s.tail, -0.05, w);
            // The leg: the thigh up and forward to the level, the shank
            // folded back under it while it winds; thrown out straight when
            // it strikes. A little shiver in it as it gathers.
            let shiver = 0.008 * wave(tick, 4.0, 0.0) * (1.0 - thrust);
            let mut l = [(0.0, 0.0); 2];
            l[side] = ((0.25 + shiver) * w, lerp(-0.34, -0.03, thrust) * w);
            leg = Some(l);
        }
    }

    // The legs: the family's walk, cut to the style, a cycle of ground long.
    let per = period(cue.young, cue.speed);
    let phase = fx(((tick + slot * 13.0) / per).rem_euclid(1.0));
    let ground = (cue.speed * per / 60.0).clamp(0.0, 6.0);
    let gait = Cut {
        stand: s.stand,
        duty: s.duty,
        lift: s.lift,
        ..*cut
    };
    let mut p = family::walk(&gait, phase, fx(ground));
    // The bones are the standing cut's; a crouch lowers the hips by how much
    // shorter the legs now stand.
    let lowered = (cut.hold() - gait.hold()) as f32 / 100.0;
    p.hips = V3::new(p.hips.x, fx(-lowered), p.hips.z);
    // The answer's leg, over whatever the gait left it.
    if let Some(l) = leg {
        for (k, (thigh, shin)) in l.into_iter().enumerate() {
            if thigh == 0.0 && shin == 0.0 {
                continue;
            }
            let (t, sh) = if k == 0 {
                (b::THIGH_L, b::SHIN_L)
            } else {
                (b::THIGH_R, b::SHIN_R)
            };
            p.bone[t] = V3::new(p.bone[t].x.add(fx(thigh)), p.bone[t].y, p.bone[t].z);
            p.bone[sh] = V3::new(fx(shin), p.bone[sh].y, p.bone[sh].z);
        }
    }

    // **Flinch**: the body snaps back and the neck kinks away from the blow.
    let f = cue.flinch;
    let jerk = f * wave(tick, 16.0, 0.0);
    s.pitch += 0.05 * f;
    s.wings = s.wings.max(0.14 * f);

    // The body's pitch about the hips: the legs stay where they stand.
    let root = fx(s.pitch);
    p.bone[b::ROOT] = V3::new(root, Fx::ZERO, Fx::ZERO);
    for thigh in [b::THIGH_L, b::THIGH_R] {
        p.bone[thigh] = p.bone[thigh].sub(V3::new(root, Fx::ZERO, Fx::ZERO));
    }

    // The neck, link by link: each link's own angle is what is left of its
    // line over the link before it. The head bobs as it walks.
    let bob = if cue.speed > 0.2 && !bolting {
        0.02 * (tick / per * std::f32::consts::TAU * 2.0 + slot).cos()
    } else {
        0.0
    };
    let mut prior = s.pitch;
    for (i, bone) in [b::NECK1, b::NECK2, b::NECK3, b::HEAD, b::BILL]
        .into_iter()
        .enumerate()
    {
        let mut want = s.neck[i];
        if i == 0 {
            want += bob;
        }
        if i == 3 {
            want -= bob * 1.5 - 0.03 * jerk;
        }
        p.bone[bone] = V3::new(fx(want - prior), p.bone[bone].y, Fx::ZERO);
        prior = want;
    }

    // Looking: a standing head turns; the sentinel's sweeps the lake on a
    // slow irregular beat (two sines that never agree), the others glance.
    let look = if cue.mood == Mood::Alert || bolting || cue.head < 0.6 {
        0.0
    } else if cue.sentinel {
        0.13 * (wave(tick, 1024.0, 0.0) + 0.5 * wave(tick, 256.0, 0.2))
    } else {
        0.05 * (wave(tick, 2048.0, slot * 0.37) + 0.4 * wave(tick, 256.0, slot * 0.11))
    } + 0.07 * jerk
        + cock;
    for bone in [b::NECK2, b::NECK3, b::HEAD] {
        p.bone[bone] = V3::new(p.bone[bone].x, fx(look / 3.0), Fx::ZERO);
    }

    // Wings: folded, or stood off the body a little.
    p.bone[b::WING_L] = V3::new(Fx::ZERO, fx(-s.wings), Fx::ZERO);
    p.bone[b::WING_R] = V3::new(Fx::ZERO, fx(s.wings), Fx::ZERO);
    p.bone[b::TAIL] = V3::new(fx(s.tail), Fx::ZERO, Fx::ZERO);

    // Down: on its side, the neck let go.
    if cue.down > 0.0 {
        // Over from as it stood.
        let hips = cut.hips_at() as f32 / 100.0;
        let mut lain = p;
        lain.bone[b::ROOT] = V3::new(Fx::ZERO, Fx::ZERO, fx(0.25));
        lain.hips = V3::new(Fx::ZERO, fx(-hips * 0.82), Fx::ZERO);
        for bone in [b::NECK1, b::NECK2, b::NECK3] {
            lain.bone[bone] = V3::new(fx(-0.04), Fx::ZERO, Fx::ZERO);
        }
        p = p.blend(&lain, fx(cue.down));
        p.hips.y = p.hips.y.sub(fx(hips * 0.4 * cue.sunk));
    }
    p
}

/// A uniform scale for one body: no two adults are one height, and the
/// sentinel stands taller by its knob (the hit box says so too).
pub fn scale(c: &Critter, sp: &Species, slot: usize) -> f32 {
    let young = c.kind == lakestilts::YOUNG;
    // Never taller than the box: a spread below one.
    let spread = 1.0 - 0.03 * ((slot * 37) % 7) as f32 / 6.0;
    if c.has(flag::LEADER) && !young {
        let up = sim::critter::stat_fx(sp, c.kind, sim::critter::CritterField::Height);
        let extra = lakestilts::knob_fx(lakestilts::Knob::SentinelExtra);
        1.0 + extra.to_f32_for_render() / up.to_f32_for_render().max(0.1)
    } else {
        spread
    }
}

// ---------------------------------------------------------------------------
// The far shape's poses
// ---------------------------------------------------------------------------

/// **Which of the far shape's poses a body is in** (`game::far_waders`): the
/// herd past seventy metres is one unskinned shape, and a few fixed poses of
/// its legs and neck, swapped by the clock, are all the walking and bolting
/// a body twelve pixels high can show. The same inputs as the skinned body's
/// ([`cue`]), and the same gait: a cycle is two steps, as long as
/// [`period`] says, and no two bodies keep the same time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Far {
    /// Both feet down, head up.
    Stand,
    /// Both feet down, head to the water.
    Drink,
    /// A walk's four beats: the left foot forward, the left foot passing,
    /// the right foot forward, the right passing.
    StepL,
    PassL,
    StepR,
    PassR,
    /// A bolt's two beats: the legs thrown wide, then the other way, the
    /// neck out level and the body low.
    RunL,
    RunR,
    /// Killed: on its side on the floor, the neck let go.
    Down,
}

/// How many poses there are.
pub const FAR_POSES: usize = 9;

impl Far {
    /// Every pose, in the order the shapes are made.
    pub const ALL: [Far; FAR_POSES] = [
        Far::Stand,
        Far::Drink,
        Far::StepL,
        Far::PassL,
        Far::StepR,
        Far::PassR,
        Far::RunL,
        Far::RunR,
        Far::Down,
    ];
}

/// **The far shape's pose for a cue**: standing still it is up or drinking
/// by how high the head is; moving it is a walk of four beats a cycle or a
/// bolt of two, by speed and mood, in the skinned body's own gait
/// ([`period`]) and with its phase (`slot` offsets it).
pub fn far(cue: &Cue) -> Far {
    let bolting = cue.mood == Mood::Bolting && cue.speed > 3.0;
    if cue.down > 0.5 {
        return Far::Down;
    }
    if cue.speed < 0.2 {
        return if cue.head < 0.5 {
            Far::Drink
        } else {
            Far::Stand
        };
    }
    let per = period(cue.young, cue.speed);
    let phase = ((cue.clock + cue.slot as f32 * 13.0) / per).rem_euclid(1.0);
    if bolting || cue.speed >= 5.5 {
        return if phase < 0.5 { Far::RunL } else { Far::RunR };
    }
    match (phase * 4.0) as u32 {
        0 => Far::StepL,
        1 => Far::PassL,
        2 => Far::StepR,
        _ => Far::PassR,
    }
}

#[cfg(test)]
mod far_tests {
    use super::*;

    fn cue(speed: f32, clock: f32, mood: Mood) -> Cue {
        Cue {
            young: false,
            mood,
            speed,
            clock,
            head: 1.0,
            flinch: 0.0,
            down: 0.0,
            sunk: 0.0,
            sentinel: false,
            slot: 0,
            defence: Defence::NONE,
        }
    }

    #[test]
    fn a_standing_body_is_up_or_drinking() {
        assert_eq!(far(&cue(0.0, 5.0, Mood::Calm)), Far::Stand);
        let mut c = cue(0.0, 5.0, Mood::Calm);
        c.head = 0.0;
        assert_eq!(far(&c), Far::Drink);
    }

    #[test]
    fn a_walk_runs_through_its_four_beats_and_a_run_through_two() {
        let beats: Vec<Far> = (0..4)
            .map(|k| far(&cue(1.0, k as f32 * 32.0 + 1.0, Mood::Calm)))
            .collect();
        assert_eq!(
            beats,
            [Far::StepL, Far::PassL, Far::StepR, Far::PassR],
            "a walk's cycle is 128 frames"
        );
        assert_eq!(far(&cue(8.0, 1.0, Mood::Bolting)), Far::RunL);
        assert_eq!(far(&cue(8.0, 20.0, Mood::Bolting)), Far::RunR);
    }

    #[test]
    fn no_two_bodies_keep_step() {
        let mut a = cue(1.0, 0.0, Mood::Calm);
        let mut b = a;
        b.slot = 3;
        a.slot = 0;
        assert_ne!(far(&a), far(&b));
    }
}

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
use sim::species::lakestilts::{self, Mood};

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
        thigh: 31,
        shank: 35,
        ankle: 6,
        girth: 3,
        hip_span: 8,
        hip_drop: 5,
        toe: 20,
        toe_wide: 4,
        stand: 96,
        body_len: 50,
        body_deep: 36,
        body_wide: 28,
        tail: 10,
        wing: 18,
        neck: [30, 30, 28],
        neck_girth: 8,
        neck_pitch: [165, 75, -110],
        head: 14,
        head_deep: 10,
        head_wide: 9,
        head_pitch: -150,
        bill: 16,
        bill_deep: 5,
        bill_wide: 5,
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
    /// The sentinel, the one with a job.
    pub sentinel: bool,
    /// Which body, so no two keep the same time.
    pub slot: usize,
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
    let alive = c.state != is::DEAD;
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
        down: if alive { 0.0 } else { 1.0 },
        sentinel: leads,
        slot,
    }
}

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
    } + 0.07 * jerk;
    for bone in [b::NECK2, b::NECK3, b::HEAD] {
        p.bone[bone] = V3::new(p.bone[bone].x, fx(look / 3.0), Fx::ZERO);
    }

    // Wings: folded, or stood off the body a little.
    p.bone[b::WING_L] = V3::new(Fx::ZERO, fx(-s.wings), Fx::ZERO);
    p.bone[b::WING_R] = V3::new(Fx::ZERO, fx(s.wings), Fx::ZERO);
    p.bone[b::TAIL] = V3::new(fx(s.tail), Fx::ZERO, Fx::ZERO);

    // Down: on its side, the neck let go.
    if cue.down > 0.0 {
        p.bone[b::ROOT] = V3::new(Fx::ZERO, Fx::ZERO, fx(0.25 * cue.down));
        p.hips = V3::new(
            Fx::ZERO,
            fx(-(cut.hips_at() as f32 / 100.0) * 0.82 * cue.down),
            Fx::ZERO,
        );
        for bone in [b::NECK1, b::NECK2, b::NECK3] {
            p.bone[bone] = V3::new(fx(-0.04), Fx::ZERO, Fx::ZERO);
        }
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
    /// Dead: on its belly on the floor, the legs folded under it, the neck
    /// let go along the ground. What the hunter's kill looks like from the
    /// far side of the lake.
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
    if cue.down > 0.0 {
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
            sentinel: false,
            slot: 0,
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
    fn a_dead_body_is_down_whatever_it_was_doing() {
        for (speed, mood, head) in [(0.0, Mood::Calm, 1.0), (8.0, Mood::Bolting, 0.0)] {
            let mut c = cue(speed, 5.0, mood);
            c.head = head;
            c.down = 1.0;
            assert_eq!(far(&c), Far::Down);
        }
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

//! Standing, walking and running.
//!
//! This is the worked example the other clip files are written against, and it
//! is the family that matters most: a player looks at the idle for more of a
//! match than at any attack, and foot skate in a walk cycle is the single most
//! legible sign of animation done badly.
//!
//! ## Whose strides these are
//!
//! A person's ([`super::recorded`]): one stride of a run and one of a walk,
//! taken from motion capture and fitted to this body, played ahead, sideways
//! and back ([`recorded`]). The strides built here by hand until 2026-12-26
//! are in the history.
//!
//! ## How a stride avoids skating
//!
//! A planted foot must move backwards, relative to the body, at exactly the
//! rate the body moves forwards. So the feet are put where the ground our
//! stride covers needs them (`retarget.py`, which is told `RUN_STRIDE` and
//! `WALK_STRIDE`), and `tests/clips.rs` (`a_planted_foot_does_not_slide`)
//! holds the clips to the numbers the renderer plays them at. The easing
//! between keys is **linear** for the same reason: an ease-in on a planted
//! foot is a skate with good manners.

use crate::bake::{Feel, Key, Looseness, Recipe};
use crate::ease::Ease;
use view::clips::Clip;
use view::ik::reach;
use view::pose::{ANKLE_ON_GROUND as GROUND, Pose, reference};
use view::skeleton::Joint;

/// Where the feet sit either side of the centre line.
const L: f32 = -0.115;
const R: f32 = 0.115;

pub fn clips() -> Vec<Recipe> {
    vec![
        idle(),
        recorded(Clip::WalkForward, &super::recorded::WALK, Travel::Forward),
        recorded(Clip::WalkBack, &super::recorded::WALK, Travel::Back),
        recorded(Clip::WalkLeft, &super::recorded::WALK, Travel::Left),
        recorded(Clip::WalkRight, &super::recorded::WALK, Travel::Right),
        recorded(Clip::RunForward, &super::recorded::RUN, Travel::Forward),
        recorded(Clip::RunBack, &super::recorded::RUN, Travel::Back),
        recorded(Clip::RunLeft, &super::recorded::RUN, Travel::Left),
        recorded(Clip::RunRight, &super::recorded::RUN, Travel::Right),
    ]
}

// ---------------------------------------------------------------------------
// Idle
// ---------------------------------------------------------------------------

/// The stance everything else is read against: bladed, knees soft, hands up.
///
/// Not a neutral A-pose. A fighter at rest is already in a fighting stance, and
/// the difference between "standing" and "ready" is most of what tells a player
/// the match has started.
pub fn stance() -> Pose {
    Pose::rest()
        .hips(0.0, -0.055, 0.0)
        .root(2.0, 0.0, -13.0)
        .spine(5.0, 0.0, 6.0)
        .chest(2.0, 0.0, 7.0)
        .head(-3.0, 0.0, 4.0)
        .shoulder_l(14.0, 13.0, 0.0)
        .elbow_l(52.0)
        .wrist_l(-8.0, 0.0, 0.0)
        .shoulder_r(6.0, 15.0, 0.0)
        .elbow_r(44.0)
        .wrist_r(-8.0, 0.0, 0.0)
        .plant_l([L - 0.03, GROUND, 0.16])
        // The rear heel is off the floor, which is what a bladed stance does.
        // Raising it means raising the *ankle* and pivoting on the toe -- tipping
        // the foot about an ankle that is still at floor height just drives the
        // toe through the ground, which is what the first version of this did.
        .plant_r([R + 0.03, GROUND + 0.032, -0.15])
        .toe_l(0.0)
        .toe_floor_r()
}

fn idle() -> Recipe {
    // Two things happen on different clocks: a breath every two seconds, and a
    // weight shift every four. Keying them against each other is what stops an
    // idle reading as a metronome -- the body is never in the same place twice.
    let breathe_in = stance()
        .hips(0.0, -0.043, 0.0)
        .spine(3.5, 0.0, 6.0)
        .chest(0.0, 0.0, 7.0)
        .shoulder_l(14.0, 15.5, 0.0)
        .shoulder_r(6.0, 17.5, 0.0)
        .head(-4.5, 0.0, 4.0);

    let weight_left = stance()
        .hips(-0.022, -0.062, 0.0)
        .root(2.0, -3.0, -13.0)
        .spine(5.0, 2.5, 6.0)
        .head(-3.0, 1.5, 7.0)
        .plant_l([L - 0.03, GROUND, 0.16])
        .plant_r([R + 0.03, GROUND + 0.038, -0.15])
        .toe_l(0.0)
        .toe_floor_r();

    let weight_right = stance()
        .hips(0.018, -0.058, 0.0)
        .root(2.0, 2.0, -13.0)
        .spine(5.0, -2.0, 6.0)
        .head(-2.0, -1.0, 2.0)
        .plant_r([R + 0.03, GROUND + 0.012, -0.15])
        .plant_l([L - 0.03, GROUND, 0.16])
        .plant_r([R + 0.03, GROUND, -0.15])
        .toe_l(-2.0)
        .toe_floor_r();

    Recipe {
        clip: Clip::Idle,
        looseness: Looseness::STRIDE,
        notes: "Ready stance, not a rest pose. The breath and the weight shift \
                run on different periods so the loop never reads as a metronome. \
                Both feet stay planted throughout: an idle that lifts a foot \
                looks like it is about to do something, and it is not."
            .into(),
        keys: vec![
            Key::eased(0, stance(), Ease::SMOOTH),
            Key::eased(26, breathe_in, Ease::SMOOTH),
            Key::eased(52, weight_left, Ease::SMOOTH),
            Key::eased(74, breathe_in.blend(&weight_left, 0.5), Ease::SMOOTH),
            Key::eased(96, weight_right, Ease::SMOOTH),
        ],
    }
}

// ---------------------------------------------------------------------------
// Strides
// ---------------------------------------------------------------------------

/// Which way the body is going. The stride machinery is the same in all four
/// directions; only where the feet go changes.
#[derive(Clone, Copy, PartialEq)]
pub enum Travel {
    Forward,
    Back,
    Left,
    Right,
}

impl Travel {
    /// A sidestep is a shorter step than a stride forward, and has to be: a leg
    /// swung sideways runs out of hip long before one swung forward runs out of
    /// leg. The renderer shortens the stride it plays these clips at by the
    /// same factor, so the feet still do not skate.
    fn stride_scale(self) -> f32 {
        match self {
            Travel::Left | Travel::Right => view::play::STRAFE_STRIDE,
            _ => 1.0,
        }
    }

    /// +1 when travelling to the character's right, -1 to its left, 0 ahead or
    /// behind.
    fn sideways(self) -> f32 {
        match self {
            Travel::Left => -1.0,
            Travel::Right => 1.0,
            _ => 0.0,
        }
    }
}

/// A row between two rows of a stride, round and round. A foot is down in it
/// if it is in both.
fn row_at(rows: &[[f32; 33]], at: f32) -> [f32; 33] {
    let at = at.rem_euclid(rows.len() as f32);
    let (i, k) = (at.floor() as usize % rows.len(), at.fract());
    let (a, b) = (&rows[i], &rows[(i + 1) % rows.len()]);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * k)
}

/// How far the hips turn toward the way a sidestep goes, in degrees.
const HIPS_TURNED: f32 = 55.0;

/// **A clip out of a person's own stride** ([`super::recorded`]), a key a
/// frame: the body as it was, the feet where the ground our stride covers
/// needs them.
///
/// **Going sideways is the same stride** (2026-12-26). Nobody shuffles at
/// seven metres a second: a person keeping their front to something turns the
/// hips and legs toward where they are going and runs, the waist wound back
/// so that the chest stays on it. So the feet go along the way travelled, the
/// pelvis turns most of the way there, and the spine and the chest take the
/// turn back out between them.
///
/// **And going backward is it run the other way**: the hip and the knee of a
/// person walking or running backward go through very nearly the forward
/// stride in reverse (Winter and others, 1989, *Backward walking: a simple
/// reversal of forward walking?*; DeVita and Stribling, 1991, for running). It
/// starts where the foot that was pushing off comes down, so that every way of
/// going has its left foot landing at the start.
fn recorded(clip: Clip, rows: &[[f32; 33]], travel: Travel) -> Recipe {
    let side = travel.sideways();
    let scale = travel.stride_scale();
    // As far as the waist winds without its limits: `Joint::Spine` and
    // `Joint::Chest` have thirty-five and forty-five degrees.
    let turned = side * HIPS_TURNED;
    let (sin, cos) = turned.to_radians().sin_cos();
    // A point on the ground of the stride, turned to the way travelled.
    let on_the_way = move |x: f32, z: f32| {
        if side == 0.0 {
            (x, z)
        } else {
            (side * z * scale, -side * x)
        }
    };
    let back = matches!(travel, Travel::Back);
    let long = clip.length() as usize;
    // How much of the stride the left foot is down for.
    let down = rows.iter().take_while(|r| r[27] > 0.5).count() as f32;
    let keys = (0..long)
        .map(|f| {
            let through = f as f32 / long as f32 * rows.len() as f32;
            let r = &row_at(rows, if back { down - 1.0 - through } else { through });
            let arm = |a: &[f32]| (a[0], a[1], a[2], a[3]);
            let ((ls, lp, lt, le), (rs, rp, rt, re)) = (arm(&r[15..19]), arm(&r[19..23]));
            let (hip_x, hip_z) = on_the_way(r[0], r[2]);
            let mut pose = Pose::rest()
                .hips(hip_x, r[1], hip_z)
                .root(
                    r[3] * cos + r[4] * sin,
                    r[4] * cos - r[3] * sin,
                    r[5] + turned,
                )
                .spine(r[6], r[7], r[8] - turned * 0.42)
                .chest(r[9], r[10], r[11] - turned * 0.58)
                .neck(r[12] * 0.35, r[13] * 0.35, r[14] * 0.35)
                .head(r[12] * 0.65, r[13] * 0.65, r[14] * 0.65)
                .shoulder_l(ls, lp, lt)
                .elbow_l(le)
                .shoulder_r(rs, rp, rt)
                .elbow_r(re);
            // The knees go where the pelvis faces.
            for (thigh, at) in [(Joint::ThighL, &r[23..26]), (Joint::ThighR, &r[28..31])] {
                let (x, z) = on_the_way(at[0], at[2]);
                reach(
                    &mut pose,
                    reference(),
                    thigh,
                    [x, at[1], z],
                    [sin, 0.0, cos],
                );
            }
            for (left, foot) in [(true, &r[23..28]), (false, &r[28..33])] {
                let (height, point, down) = (foot[1] - GROUND, foot[3], foot[4] > 0.5);
                pose = match (left, down) {
                    // Flat while the heel is down, up on the toe after.
                    (true, true) if height < 0.012 => pose.level_l(),
                    (false, true) if height < 0.012 => pose.level_r(),
                    (true, true) => pose.toe_floor_l(),
                    (false, true) => pose.toe_floor_r(),
                    (true, false) => pose.ankle_l(point, 0.0, 0.0),
                    (false, false) => pose.ankle_r(point, 0.0, 0.0),
                };
            }
            Key::eased(f as u16, pose, Ease::LINEAR)
        })
        .collect();
    // A person's lateness is in the recording already: hardly any of ours.
    let near = Feel::new(0.4, 1.0);
    let looseness = Looseness {
        root: near,
        spine: near,
        chest: near,
        head: near,
        arms: near,
        legs: near,
    };
    Recipe {
        clip,
        keys,
        looseness,
        notes: "A person's own stride, from motion capture, fitted to this body.".into(),
    }
}

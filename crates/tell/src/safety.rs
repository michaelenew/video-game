//! **How long she could stand still**, at the end of a stretch, before
//! something fails her (feel-and-engagement section C, "cost of failure, and
//! safety"; Thorson's room variable, which that report tags as an excerpt of
//! a third party's account, so nothing here is a threshold: it is a measured
//! time, or "no limit").
//!
//! Three things can force a fighter who does nothing, and each is read from
//! what the simulation exposes:
//!
//! - **a section's clock** (`World::section_time`): a course part that fails
//!   if it is not all broken within so many frames of its first blow;
//! - **a floor that moves or a creature** (drifts, a monster awake): the
//!   world is stepped on with nothing pressed, in a copy, until she falls,
//!   is hurt or is carried off, for at most [`PROBE`] frames. A copy of a
//!   world is a clone and a few hundred `advance` calls, so it is run only
//!   when something in the place could move, and at most [`MOST_PROBES`]
//!   times a narration;
//! - **the course clock**, which does not force anything but takes a medal:
//!   it is told as a cost, not a limit.
//!
//! A falling or collapsing box is not something this simulation has (the
//! only boxes that move are drifts and the Elementalist's own stones), so
//! there is nothing to read for it.

use sim::TICK_HZ;
use sim::input::Input;
use sim::state::{MAX_PLAYERS, World};

/// The longest a copy of the world is stepped idle: 10 s.
pub const PROBE: u32 = 600;
/// The most copies one narration steps.
pub const MOST_PROBES: u32 = 24;

fn secs(frames: u32) -> String {
    format!("{:.1} s", frames as f32 / TICK_HZ as f32)
}

/// What forces her, and when, in frames; `None` is "nothing does".
fn forced(w: &World, seat: usize, probes: &mut u32) -> Option<(u32, String)> {
    let mut least: Option<(u32, String)> = None;
    let mut offer = |at: u32, why: String| {
        if least.as_ref().is_none_or(|(a, _)| at < *a) {
            least = Some((at, why));
        }
    };
    // The section's clock, once it is running.
    if let Some((left, total)) = w.section_time()
        && left < total
    {
        offer(left, "the section's clock ran out".to_string());
    }
    // A floor that moves, or a creature, in a copy of the world.
    let moves = w.drifts().next().is_some() || w.monsters.iter().any(|m| m.is_some());
    if moves && *probes < MOST_PROBES {
        *probes += 1;
        let mut copy = w.clone();
        let (hp, falls) = (copy.players[seat].health, copy.course[seat].falls);
        let plane = crate::stretch::kill_plane(&copy);
        for f in 0..PROBE {
            copy.advance([Input::default(); MAX_PLAYERS]);
            let p = &copy.players[seat];
            let fell = plane.is_some_and(|pit| p.pos.y.raw() < pit.raw());
            if p.health < hp || copy.course[seat].falls > falls || fell {
                let why = if fell || copy.course[seat].falls > falls {
                    "the floor under her carried her off"
                } else {
                    "something hurt her"
                };
                offer(f + 1, why.to_string());
                break;
            }
        }
    }
    least
}

/// **What the place does to somebody who stands still where `seat` is**:
/// one clause, or `None` when she is in the air (nothing to stand on).
/// `probes` counts the copies stepped so far.
pub fn limit(w: &World, seat: usize, probes: &mut u32, detail: bool) -> Option<String> {
    let p = &w.players[seat];
    if !p.grounded {
        return None;
    }
    let mut out = match forced(w, seat, probes) {
        Some((at, why)) => format!("she could stand still for {} here before {why}", secs(at)),
        None if detail => {
            "nothing forces her here: she could stand still without limit".to_string()
        }
        None => "no limit on standing still".to_string(),
    };
    if !detail {
        return Some(out);
    }
    if let Some(now) = w.standing_course()
        && now.time.is_none()
        && now.started
    {
        let medals = now.course.medal_times();
        let names = ["gold", "silver", "bronze"];
        match medals.iter().position(|t| *t > now.clock) {
            Some(i) => {
                out += &format!(
                    "; the clock is at {} and the {} time ({}) goes on passing as she stands",
                    secs(now.clock),
                    names[i],
                    secs(medals[i])
                )
            }
            None => out += "; every medal time has passed",
        }
    }
    if let Some((left, total)) = w.section_time()
        && left == total
    {
        out += &format!(
            "; the section's {} clock has not started: it starts at the section's first blow",
            secs(total)
        );
    }
    Some(out)
}

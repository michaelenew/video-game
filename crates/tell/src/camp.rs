//! **What a walk did in the camp before the hunt** (the owner, 2027-01-02:
//! "2-7 minutes in camp before the hunt seems right ... they have to walk past
//! all the things they cannot yet do"): from a tape, when the fighter left the
//! camp for the first time and what it stopped at on the way. A "thing" is a
//! veteran where the game stands them, the captain's board, and what else
//! the camp holds; a "visit" is being within `NEAR` metres of it, counted in
//! seconds, with the first time it came near and how many of its buttons it
//! pressed there (the left button, the dodge, jump).

use std::fmt::Write;

use regions::Ledger;
use sim::replay::Tape;
use sim::{Fx, Input, V3, World};

/// Within this of a thing is a visit, metres.
const NEAR: f32 = 6.0;
/// Farther than this from the middle hunter is out of the camp, metres.
const OUT: f32 = 50.0;

fn flat(a: V3, b: V3) -> f32 {
    let (dx, dz) = (a.x.sub(b.x), a.z.sub(b.z));
    dx.to_f32_for_render().hypot(dz.to_f32_for_render())
}

struct Thing {
    name: String,
    at: V3,
    frames: u32,
    first: Option<u32>,
    swings: u32,
    last_swing: u32,
    closest: f32,
}

pub fn tell_camp(tape: &Tape) -> Result<String, String> {
    let start = tape.world()?;
    let mut books = Ledger::for_tape(tape, &start, false);
    let mut things: Vec<Thing> = Vec::new();
    let mut began: Option<u32> = None;
    let mut herd: Option<u32> = None;
    let mut closest = f32::MAX;
    let mut first_in: Option<u32> = None;
    let mut in_frames = 0u32;
    let end = tape.play(
        &mut books,
        |_, inputs: [Input; sim::state::MAX_PLAYERS], after: &World| {
            if things.is_empty() {
                let spot = |x: i32, z: i32| {
                    V3::new(sim::arena::cm(x), Fx::ZERO, sim::arena::cm(z)).sub(after.map_origin())
                };
                let t = sim::harrow::TEACHER;
                things.push(Thing::new(
                    "the captain at his board (the teacher)",
                    spot(t.x - 120, t.z),
                ));
                for (h, label) in sim::harrow::camp::HUNTERS.iter().zip([
                    "the veteran with the sword and the training post",
                    "the veteran with the dark second body",
                    "the veteran with the stone, flame and wind",
                    "the veteran with the red orb and pool",
                    "the veteran with the book and the two orbs",
                ]) {
                    things.push(Thing::new(label, spot(h.body.0, h.body.1)));
                }
            }
            if !sim::harrow::is(after.arena) {
                return;
            }
            began.get_or_insert(after.frame);
            // The first time the fighter is within 90 m of the herd's mark (where
            // the herd comes into view), whatever else it has done.
            if herd.is_none() {
                let (mx, mz) = sim::breed::homes::HARROW_HUNT_MARK;
                let mark = V3::new(sim::arena::cm(mx * 100), Fx::ZERO, sim::arena::cm(mz * 100))
                    .sub(after.map_origin());
                let d = flat(after.players[0].pos, mark);
                closest = closest.min(d);
                if d <= 90.0 {
                    herd = Some(after.frame);
                }
            }
            let me = after.players[0].pos;
            if herd.is_none() {
                let mid = sim::harrow::camp::HUNTERS[sim::harrow::camp::HUNTERS.len() / 2].mark;
                let mid = V3::new(sim::arena::cm(mid.x), Fx::ZERO, sim::arena::cm(mid.z))
                    .sub(after.map_origin());
                if flat(me, mid) <= OUT {
                    first_in.get_or_insert(after.frame);
                    in_frames += 1;
                }
            }
            if herd.is_some() {
                return;
            }
            let swing = inputs[0].bits & Input::LEFT != 0;
            for t in &mut things {
                let gap = flat(me.add(after.map_origin()), t.at);
                t.closest = t.closest.min(gap);
                if gap <= NEAR {
                    t.frames += 1;
                    t.first.get_or_insert(after.frame);
                    if swing && after.frame > t.last_swing + 20 {
                        t.swings += 1;
                        t.last_swing = after.frame;
                    }
                }
            }
        },
    )?;
    let _ = end;
    let began = began.unwrap_or(0);
    let mut out = String::new();
    match herd {
        Some(f) => writeln!(
            out,
            "first within 90 m of the herd's mark {:.0} s after the walk began",
            f.saturating_sub(began) as f32 / 60.0
        ),
        None => writeln!(
            out,
            "never came within 90 m of the herd's mark (closest {closest:.0} m)"
        ),
    }
    .unwrap();
    match first_in {
        Some(f) => writeln!(
            out,
            "in the camp (within {OUT:.0} m of the middle hunter): first at {:.0} s, {:.0} s in all before the herd's mark came within 90 m of it",
            f.saturating_sub(began) as f32 / 60.0,
            in_frames as f32 / 60.0
        ),
        None => writeln!(out, "never within {OUT:.0} m of the middle hunter before the herd's mark came within 90 m"),
    }
    .unwrap();
    let mut any = false;
    for t in &things {
        if let Some(first) = t.first {
            any = true;
            writeln!(
                out,
                "  near {}: first at {:.0} s, {:.1} s within {NEAR:.0} m, {} left-button swing{}",
                t.name,
                first.saturating_sub(began) as f32 / 60.0,
                t.frames as f32 / 60.0,
                t.swings,
                if t.swings == 1 { "" } else { "s" },
            )
            .unwrap();
        }
    }
    if !any {
        out.push_str("  it came within 6 m of none of the camp's people; closest to each:\n");
        for t in &things {
            writeln!(out, "    {:.0} m from {}", t.closest, t.name).unwrap();
        }
    }
    Ok(out)
}

impl Thing {
    fn new(name: &str, at: V3) -> Thing {
        Thing {
            name: name.to_string(),
            at,
            frames: 0,
            first: None,
            swings: 0,
            last_swing: 0,
            closest: f32::MAX,
        }
    }
}

//! **What the fall's course costs a frame** (`docs/world/course8/README.md`):
//! a simulation frame at the Lip, where the fighters start, and one with both
//! fighters on the lake's bed at the foot of the course. Printed, not
//! asserted: run it alternately on the code before and after a change
//! (`cargo test --release -p sim --test course_cost -- --ignored --nocapture`)
//! and compare the minimum of each. The budget itself is `tests/budget.rs`.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};
use std::time::Instant;

fn arrive() -> World {
    World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// Both fighters standing at map point `(x, z)` metres, on whatever is under
/// them.
fn at_the_foot(x: i32, z: i32) -> World {
    let mut w = arrive();
    let o = w.map_origin();
    let ground = w.terrain();
    for (i, p) in w.players.iter_mut().take(2).enumerate() {
        let spot = V3::new(
            Fx::from_int(x + i as i32),
            Fx::from_int(30),
            Fx::from_int(z),
        )
        .sub(o);
        p.pos = V3::new(spot.x, ground.ground_under(spot), spot.z);
        p.vel = V3::ZERO;
        p.grounded = true;
    }
    w
}

/// Microseconds a frame, the least of three runs of a few thousand.
fn per_frame(mut w: World) -> f64 {
    for _ in 0..600 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = Instant::now();
        for _ in 0..4000 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        best = best.min(t.elapsed().as_secs_f64() * 1e6 / 4000.0);
    }
    best
}

#[test]
#[ignore = "prints timings"]
fn what_a_frame_costs_at_the_lip_and_at_the_foot_of_the_course() {
    let lip = per_frame(arrive());
    let foot = per_frame(at_the_foot(8, 534));
    let near = per_frame(at_the_foot(3, 548));
    println!("COST lip {lip:.2} us, foot {foot:.2} us, in the spiral {near:.2} us");
}

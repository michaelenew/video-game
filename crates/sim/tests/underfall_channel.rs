//! **The channel's bank at (1.8, 291.7) is walked out of** (reported as a
//! wall, 2026-12-23). It is the north-east end of the west bank
//! (`layout::bank`), 1.7 m at 45 degrees: under the steepest walkable slope,
//! but in the band where a climb goes at a quarter of a walk
//! (`tuning::slope_band`), which is why a dodge into it covers so little. What
//! is held here: nothing about it is over the limit, and a body walks up out
//! of it in two seconds.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};

#[test]
fn a_body_walks_up_out_of_the_channel() {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.players[1].health = 0;
    let at = |w: &World, x: i32, z: i32| {
        V3::new(Fx::ratio(x, 100), Fx::ZERO, Fx::ratio(z, 100)).sub(w.map_origin())
    };
    // No footing within ten metres of the place is steeper than the limit.
    let t = w.terrain();
    for i in -40..=40 {
        for j in -40..=40 {
            let p = at(&w, 180 + i * 25, 29170 + j * 25);
            assert!(
                t.downhill(sim::atlas::lower_land(p.x, p.z)).is_none(),
                "no footing at {p:?}"
            );
        }
    }
    let feet = at(&w, 300, 29220);
    let p = &mut w.players[0];
    (p.pos, p.vel, p.grounded) = (feet, V3::ZERO, true);
    for _ in 0..30 {
        w.advance([Input::default(); 2]);
    }
    let bed = w.players[0].pos.y;
    // Straight up the fall line: 203 degrees from +x toward +z.
    let up = (203u32 * 65536 / 360) as u16;
    for _ in 0..120 {
        w.advance([Input::looking_at(Input::W, up, 0), Input::default()]);
    }
    let rose = w.players[0].pos.y.sub(bed);
    assert!(rose > Fx::ratio(3, 2), "rose {rose:?}");
}

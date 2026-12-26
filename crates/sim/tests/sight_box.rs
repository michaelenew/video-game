//! The coarse test a line makes of the solids beside it (`math::solid_in_box`)
//! never lets a solid the full arithmetic would stop slip by: every line in
//! the Great Wood that `ray_hits_solid` says is blocked is blocked.

use sim::arena::ArenaId;
use sim::class::Class;
use sim::state::MAX_PLAYERS;
use sim::{Fx, V3, World};

#[test]
fn a_line_the_trees_stop_is_stopped_with_the_coarse_test_too() {
    let w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::WOOD,
        Some(0),
        MAX_PLAYERS as u8,
    );
    let o = w.map_origin();
    let terrain = w.terrain();
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move |m: i64| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng >> 11) as i64 % m
    };
    let (mut blocked, mut lines) = (0, 0);
    for _ in 0..3000 {
        let at = |next: &mut dyn FnMut(i64) -> i64| {
            let x = sim::arena::cm(-1500 + next(3000) as i32).sub(o.x);
            let z = sim::arena::cm(-33500 - 1500 + next(3000) as i32).sub(o.z);
            let y = terrain
                .relief_at(sim::atlas::lower_land(x, z))
                .add(Fx::from_raw((next(3 << 16) as i32 + 1) << 14));
            V3::new(x, y, z)
        };
        let (a, b) = (at(&mut next), at(&mut next));
        let span = b.sub(a);
        let reach = sim::math::wide_len(span);
        if reach.raw() <= 0 {
            continue;
        }
        let dir = sim::math::wide_normalized(span);
        let stopped = terrain.along(a, dir, reach, Fx::ONE).any(|s| {
            sim::math::ray_hits_solid(a, dir, &s, Fx::ZERO).is_some_and(|d| d.raw() < reach.raw())
        });
        lines += 1;
        if stopped {
            blocked += 1;
            assert!(
                !sim::aim::terrain_sight(a, b, &terrain),
                "a line from {a:?} to {b:?} is stopped by a solid and was let through"
            );
        }
    }
    assert!(
        blocked > 100,
        "only {blocked} of {lines} lines were blocked: the wood is not being tested"
    );
}

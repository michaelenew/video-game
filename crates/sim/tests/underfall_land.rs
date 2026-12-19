//! **The crossing is land** (round 9, `docs/world/land9/README.md`): the
//! owner's "this isn't a game about swimming". The way from the foot of the
//! terraces to the fall is walked on dry ground, more than one way, and ends
//! on the apron the course's first step rises from.

use sim::underfall::layout::{self, APRON};

fn cm(v: sim::Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn ground(land: &sim::valley::land::Land, x: i32, z: i32) -> i32 {
    cm(land.height(sim::arena::cm(x), sim::arena::cm(z)))
}

/// **The apron is dry, round and at the height it says** (the contract with
/// the course): inside its radius the ground is 50 to 160 cm over the lake's
/// surface, its middle at `top`, and it is at least 14 m across.
#[test]
fn the_apron_is_dry_and_as_it_says() {
    let land = layout::land();
    assert!(APRON.radius >= 700, "an apron is 14 m across at the least");
    assert!((50..=150).contains(&APRON.top), "top {}", APRON.top);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for ring in 0..=APRON.radius / 100 {
        let r = ring * 100;
        for k in 0..24 {
            let a = k as f32 * std::f32::consts::TAU / 24.0;
            let (x, z) = (
                APRON.x + (r as f32 * a.cos()) as i32,
                APRON.z + (r as f32 * a.sin()) as i32,
            );
            let y = ground(&land, x, z);
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    let mid = ground(&land, APRON.x, APRON.z);
    println!("apron: middle {mid}, over its disc {lo}..{hi}");
    assert!((mid - APRON.top).abs() <= 20, "the middle is {mid}");
    assert!(lo >= 50 && hi <= 160, "the apron's ground is {lo}..{hi}");
}

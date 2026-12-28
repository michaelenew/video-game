//! What a simulation step costs as a fighter goes up through the Underfall's
//! waterfall hole: for heights from the pit's floor to the bowl above, the
//! microseconds of `World::advance`, best of several, with the fighter put
//! there (`cargo run --release -p sim --example hole_step`).
use sim::{Fx, Input, V3, World};
use std::time::Instant;
fn main() {
    let mut w = World::arrive(
        [sim::Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    for _ in 0..120 {
        w.advance([Input::default(); 2]);
    }
    for (name, x, z) in [("fall hole (0,54)", 0, 54), ("away (0,20)", 0, 20)] {
        println!("{name}");
        for y in [1, 4, 8, 12, 15, 17, 18, 20, 24] {
            let mut best = f64::MAX;
            let mut worst = 0.0f64;
            for _ in 0..40 {
                let mut v = w.clone();
                let p = &mut v.players[0];
                p.pos = V3::new(Fx::from_int(x), Fx::from_int(y), Fx::from_int(z));
                p.vel = V3::ZERO;
                v.advance([Input::default(); 2]);
                let t = Instant::now();
                v.advance([Input::default(); 2]);
                let us = t.elapsed().as_secs_f64() * 1e6;
                best = best.min(us);
                worst = worst.max(us);
            }
            println!("  y {y:>2}: best {best:.0} us, worst {worst:.0} us");
        }
    }
}

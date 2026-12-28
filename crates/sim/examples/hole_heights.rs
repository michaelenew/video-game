//! The floors at the Underfall's two holes, from below and from above: what a
//! path up through one passes through (`cargo run --release -p sim --example hole_heights`).
use sim::{Fx, V3, World};
fn main() {
    let w = World::arrive(
        [sim::Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let t = w.terrain();
    let o = w.map_origin();
    let f = |v: Fx| v.to_f32_for_render();
    println!("map origin {:.1},{:.1},{:.1}", f(o.x), f(o.y), f(o.z));
    for (name, cx, cz) in [
        ("FALL_HOLE", 0, 5400),
        ("NEW_HOLE", -3400, 3600),
        ("CLIMB_OUT", -24, 574),
    ] {
        let (x, z) = (
            Fx::from_raw(cx * 65536 / if name == "CLIMB_OUT" { 1 } else { 100 }),
            Fx::from_raw(cz * 65536 / if name == "CLIMB_OUT" { 1 } else { 100 }),
        );
        for y in [-20, 0, 20, 60, 100, 140, 200, 400] {
            let at = V3::new(x, Fx::from_int(y), z);
            println!(
                "{name} ({:.1},{:.1}) from y {y}: floor {:.2}",
                f(x),
                f(z),
                f(t.floor_below(at))
            );
        }
    }
}

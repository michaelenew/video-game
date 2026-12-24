//! The roof's crystals as they stand (`underfall::crystals::table`), and which
//! of the geology's could not hang: one line each, map metres.
use sim::underfall::{crystals, geology, layout, rent};
fn main() {
    let t = crystals::table();
    for c in t {
        println!(
            "C {} {} {} {}",
            c.at.x.raw() >> 16,
            c.at.z.raw() >> 16,
            c.size,
            c.at.y.to_f32_for_render()
        );
    }
    let land = layout::land();
    for ((x, z), size, _) in geology::crystals() {
        let (x, z) = (x.div_euclid(100), z.div_euclid(100));
        if !t
            .iter()
            .any(|c| c.at.x.raw() >> 16 == x && c.at.z.raw() >> 16 == z)
        {
            println!(
                "X {x} {z} {size} floor {:.0}",
                land.height(sim::Fx::from_int(x), sim::Fx::from_int(z))
                    .to_f32_for_render()
            );
        }
    }
    println!("front at -30: {}", rent::front_z(-30));
    for (k, r) in geology::ROOTS.iter().enumerate() {
        for p in *r {
            println!("R {k} {} {} {}", p.0, p.1, p.2);
        }
    }
    // The rock's lift, and the ground's height, every 12 m.
    for z in (60..960).step_by(12) {
        for x in (-560..560).step_by(12) {
            let h = land.height(sim::Fx::from_int(x), sim::Fx::from_int(z));
            println!(
                "G {x} {z} {} {:.0}",
                geology::lift(x * 100, z * 100),
                h.to_f32_for_render()
            );
        }
    }
    for k in 0..geology::CRACKS.len() {
        for p in geology::line(k) {
            println!("L {k} {} {} {}", p.0, p.1, p.2);
        }
    }
}

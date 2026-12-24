//! **A place on the Shelf's roof at a moment of the run**
//! (`sim::shelf::open::run`), from the fighter's camera, as the testers'
//! picture draws it.
//!
//! ```text
//! cargo run --release -p eye --example roof -- <x> <z> <tenths> <look x> <look z> <out.png>
//! ```
//!
//! He stands at map (x, z) from a second before that tenth of the round and
//! looks at the other point.

use sim::input::Input;
use sim::shelf::open::run;
use sim::{Class, Fx, V3, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n: Vec<i32> = args.iter().take(5).filter_map(|a| a.parse().ok()).collect();
    let [x, z, tenths, tx, tz] = n[..] else {
        eprintln!("roof <x> <z> <tenths> <look x> <look z> <out.png>");
        std::process::exit(2);
    };
    let out = args.get(5).map_or("target/roof.png", |s| s.as_str());
    let mut w = World::arrive(
        [Class::Champion],
        sim::valley::Journey::default(),
        sim::underfall::START,
        None,
        1,
    );
    let frame = tenths * run::CYCLE / run::ROUND;
    w.frame = (frame - 60) as u32;
    let up = Fx::from_int(sim::underfall::layout::SHELF_TOP);
    let at = V3::new(Fx::from_int(x), up, Fx::from_int(z)).sub(w.map_origin());
    let look = eye::Look::toward([x as f32, 0.0, z as f32], [tx as f32, -3.0, tz as f32]);
    for _ in 0..60 {
        w.players[0].pos = at;
        w.players[0].fall_over = up;
        w.advance([Input::looking_at(0, look.aim, 0)]);
    }
    for k in [run::RUNNER, run::HUMPBACK, run::HUNTER] {
        let l = w
            .bred
            .body_of(k, w.frame as i32, w.map_origin(), &w.terrain(), true)
            .expect("one of the run");
        let p = l.pos();
        println!(
            "U{k}: {:.0} m off, {}",
            sim::math::wide_flat_dist(p, at).to_f32_for_render(),
            if w.bred.slot_of(k).is_some() {
                "awake"
            } else {
                "asleep"
            }
        );
    }
    let mut opts = eye::Options::new(640, 360);
    opts.look = Some(look);
    eye::draw_with(&w, 0, &opts)
        .write_png(out)
        .expect("the picture");
    println!("{out}");
}

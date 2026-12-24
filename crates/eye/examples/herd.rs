//! **A herd of the Shelf's plain, on the walk through it** (`sim::breed::herd`):
//! he walks from one point to another on real input, and every so often the
//! picture he has is drawn.
//!
//! ```text
//! cargo run --release -p eye --example herd -- <climb|foot> <x> <z> <to x> <to z> <frames> <every> <out stem> [strike]
//! ```
//!
//! `strike`: he swings as he goes, and stands from his first blow.

use sim::input::Input;
use sim::{Class, Fx, V3, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let n: Vec<i32> = args
        .iter()
        .skip(1)
        .take(6)
        .filter_map(|a| a.parse().ok())
        .collect();
    let [x, z, tx, tz, frames, every] = n[..] else {
        eprintln!("herd <climb|foot> <x> <z> <to x> <to z> <frames> <every> <out stem> [strike]");
        std::process::exit(2);
    };
    let kind = if args[0] == "foot" {
        sim::breed::herd::MOUNTAIN
    } else {
        sim::breed::herd::CLIMB_OUT
    };
    let stem = args.get(7).map_or("target/herd", |s| s.as_str());
    let strike = args.get(8).is_some();
    let j = sim::valley::Journey::default();
    let mut w = World::arrive([Class::Champion], j, sim::underfall::START, None, 1);
    let up = Fx::from_int(sim::underfall::layout::SHELF_TOP);
    let o = w.map_origin();
    w.players[0].pos = V3::new(Fx::from_int(x), up, Fx::from_int(z)).sub(o);
    w.players[0].fall_over = w.players[0].pos.y;
    let to = V3::new(Fx::from_int(tx), up, Fx::from_int(tz)).sub(o);
    let mut full = None;
    for t in 1..=frames {
        let d = to.sub(w.players[0].pos);
        let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let l = w
            .bred
            .body_of(kind, w.frame as i32, o, &w.terrain(), true)
            .expect("the herd");
        let hit = strike && full.is_some_and(|h| l.health < h);
        full = full.or(Some(l.health));
        let swing = if strike && t % 40 < 4 { Input::LEFT } else { 0 };
        let keys = if hit { 0 } else { Input::W | swing };
        w.advance([Input::looking_at(keys, yaw, 0)]);
        if t % every == 0 {
            let far = sim::math::wide_flat_dist(l.pos(), w.players[0].pos);
            println!(
                "{t}: {:.0} m off, health {}",
                far.to_f32_for_render(),
                l.health
            );
            let (s, c) = (yaw as f32 / 65536.0 * std::f32::consts::TAU).sin_cos();
            let mut opts = eye::Options::new(640, 360);
            opts.look = Some(eye::Look::toward([0.0; 3], [c * 40.0, -3.0, s * 40.0]));
            let out = format!("{stem}-{t}.png");
            eye::draw_with(&w, 0, &opts)
                .write_png(&out)
                .expect("the picture");
        }
    }
}

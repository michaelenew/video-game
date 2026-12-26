//! **What a step costs on the bowl and in the pit**, walking in circles:
//! `cargo run --release -p sim --example bowlcost`. Best and middle of nine
//! runs of 600 frames, microseconds a step.
use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};

const SPOTS: [(&str, i32, i32, i32); 8] = [
    ("climb-out", -30, 578, 400),
    ("camp", -52, 592, 400),
    ("the tail's place", -111, 297, 400),
    ("the new hole's rim", -95, 20, 400),
    ("east grove", 230, 470, 400),
    ("the mountain's foot", -325, 590, 400),
    ("pit: the shore", 0, 90, 130),
    ("pit: under the fall", 3, 540, 130),
];

fn main() {
    for (name, x, z, from) in SPOTS {
        let mut us: Vec<f64> = (0..9).map(|_| run(x, z, from)).collect();
        us.sort_by(f64::total_cmp);
        println!("{name:22} best {:5.1}  middle {:5.1} us", us[0], us[4]);
    }
}

fn run(x: i32, z: i32, from: i32) -> f64 {
    let c = Class::Champion;
    let mut w = World::arrive(
        [c, c],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    let mut at = V3::new(Fx::from_int(x), Fx::from_int(from), Fx::from_int(z)).sub(w.map_origin());
    at.y = w.terrain().ground_under(at);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(at.y);
    let step = |w: &mut World, n: u32| {
        let turn = (n as u16).wrapping_mul(400);
        w.advance([Input::looking_at(Input::W, turn as _, 0), Input::new(0)]);
    };
    for n in 0..120 {
        step(&mut w, n);
    }
    let began = std::time::Instant::now();
    for n in 0..600 {
        step(&mut w, n);
    }
    began.elapsed().as_secs_f64() * 1e6 / 600.0
}

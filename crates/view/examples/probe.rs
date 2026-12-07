use sim::arena::ArenaId;
use sim::replay::Start;
use sim::species::lakestilts as lk;
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3};

fn main() {
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
    }
    .tidied()
    .world();
    let pk = w.pack.unwrap();
    println!(
        "home {} {}",
        pk.home.x.to_f32_for_render(),
        pk.home.z.to_f32_for_render()
    );
    let (hx, hz) = (pk.home.x.to_int(), pk.home.z.to_int());
    let fx = Fx::from_int(hx);
    let fz = Fx::from_int(hz - 40);
    let y = w.terrain().floor_below(V3::new(fx, Fx::from_int(1000), fz));
    w.players[0].pos = V3::new(fx, y, fz);
    w.players[0].facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
    let mut last = String::new();
    for f in 0..6000u32 {
        let mut bits = 0;
        if (300..1500).contains(&f) {
            bits = Input::W;
        }
        let inp = [Input::new(bits).looking(16384, 0), Input::new(0)];
        w.advance(inp);
        let p = w.pack.unwrap();
        let m = lk::mood(&p);
        let s = m.name().to_string();
        if s != last || f % 60 == 0 && f > 300 && f < 1500 {
            let mut sp = vec![];
            for c in w.critters.iter() {
                if c.present() {
                    sp.push(
                        (c.vel.x.to_f32_for_render().hypot(c.vel.z.to_f32_for_render()) * 10.0)
                            .round()
                            / 10.0,
                    );
                }
            }
            let c = w.critters.iter().find(|c| c.present()).unwrap();
            let dx = (c.pos.x.raw() - w.players[0].pos.x.raw()) as f32 / 65536.0;
            let dz = (c.pos.z.raw() - w.players[0].pos.z.raw()) as f32 / 65536.0;
            println!(
                "f{f} {s} d={:.1} speeds {:?} clock {} st {} y {:.2}",
                dx.hypot(dz),
                sp,
                c.clock,
                c.state,
                c.pos.y.to_f32_for_render()
            );
            last = s;
        }
    }
}

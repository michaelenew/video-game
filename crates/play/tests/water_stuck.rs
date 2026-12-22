//! **A climb does not end for good in the lake**: against the side of a round boulder, or on a
//! stone at the surface with nothing over it. Asked as a tester asks, in short asks.
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// Feet height on the map, metres.
fn y_of(s: &Session) -> f32 {
    let w = s.world();
    m(w.players[0].pos.y.add(w.map_origin().y))
}

/// Stood on what is under (x, z) below `from`, having looked all the way round.
fn stood(x: f32, from: f32, z: f32) -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(x).sub(o.x), f(from).sub(o.y), f(z).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(x, y + 0.02, z);
    s.run("step 30");
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("obs");
        }
    }
    s
}

/// Ask until the feet are `over` metres up, at most `asks` times.
fn climbs_out(s: &mut Session, ask: &str, over: f32, asks: u32) {
    let mut last = String::new();
    for _ in 0..asks {
        last = s.run(ask);
        if y_of(s) > over {
            return;
        }
    }
    let p = s.world().players[0].pos.add(s.world().map_origin());
    panic!(
        "still at ({:.1},{:.1},{:.1}) after {asks} asks: {last}",
        m(p.x),
        m(p.y),
        m(p.z)
    );
}

/// The way to the dry ground swum for first ran through a round rock's flank, which stands
/// well outside its top: the body jumped at it for as long as it was asked.
#[test]
fn a_swimmer_against_a_round_boulder_goes_another_way() {
    let mut s = stood(5.1, -0.5, 560.7);
    climbs_out(&mut s, "climb course 10s", 2.0, 1);
}

/// The sunk stone: on its feet at the surface, deep water all round, and nothing over it.
#[test]
fn a_climb_on_a_sunk_stone_swims_off_to_the_steps() {
    let mut s = stood(-30.0, 1.0, 570.8);
    climbs_out(&mut s, "climb course 3s", 2.0, 12);
}

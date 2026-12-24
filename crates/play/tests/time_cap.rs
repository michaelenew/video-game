//! **A run out of time comes down before it lets go**: the stick and the jump let go mid-leap
//! drop the body short of the stone it was jumping for.
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

fn y_of(s: &Session) -> f32 {
    let w = s.world();
    m(w.players[0].pos.y.add(w.map_origin().y))
}

fn look_round(s: &mut Session) {
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
}

/// At the foot of the Underfall's course, having looked round.
fn apron() -> Session {
    let (ax, az) = sim::underfall::course::APRON.0;
    let (ax, az) = (ax as f32 / 100.0, az as f32 / 100.0 - 3.0);
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(ax).sub(o.x), Fx::from_int(60).sub(o.y), f(az).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(ax, y, az);
    s.run("step 2");
    look_round(&mut s);
    // The harness's own climber: what these hold is the walk through it.
    s.pilot(true);
    s
}

#[test]
fn a_climb_asked_a_second_at_a_time_never_stops_in_the_air() {
    let mut s = apron();
    for i in 0..8 {
        let r = s.run("climb course 1s");
        let w = s.world();
        let me = w.players[0];
        if r.contains("woke: time") {
            assert!(
                me.grounded || me.ledge.is_some() || sim::water::afloat(&me, &w.terrain()),
                "ask {i} stopped in the air at y {:.1}",
                y_of(&s)
            );
        }
    }
}

/// The whole course on an untouched hand, asked 15 s at a time: the third ask ran out of time
/// mid-jump, and the body fell from y 62 to the lake.
#[test]
fn a_perfect_hand_climbs_to_the_lid() {
    let mut s = apron();
    s.run("skill 100 seed 0");
    let lid = sim::underfall::course::LID_TOP as f32 / 100.0 - 1.5;
    let mut r = String::new();
    for _ in 0..12 {
        r = s.run("climb course 15s");
        if y_of(&s) >= lid {
            return;
        }
        if r.contains("woke: unseen") {
            look_round(&mut s);
        }
    }
    panic!("at y {:.1}, short of the lid: {r}", y_of(&s));
}

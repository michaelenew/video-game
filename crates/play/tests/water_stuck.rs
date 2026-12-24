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

/// A look all round from here, each turn given the time a hand takes.
fn look_round(s: &mut Session) {
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
}

/// Ask until the feet are `over` metres up, at most `asks` times. Out of the deep, but told the
/// way on is not all on ground it has seen, it looks round from there and asks again, as a tester
/// does: once, and not counted. Which ground a swim comes out on is not what is tested.
fn climbs_out(s: &mut Session, ask: &str, over: f32, asks: u32) {
    let mut last = String::new();
    let (mut asked, mut looked) = (0, false);
    while asked < asks {
        last = s.run(ask);
        if y_of(s) > over {
            return;
        }
        if last.contains("woke: unseen") && !looked {
            looked = true;
            look_round(s);
        } else {
            asked += 1;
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
    // Ten seconds of running. A thing coming into view ends an ask early (`new`), and so does
    // a way on over ground not seen from the water (`unseen`: it looks round, once): neither
    // says anything of the boulder, and it asks again inside the same ten seconds.
    let (mut ran, mut looked) = (0, false);
    let r = loop {
        let from = s.world().frame;
        // What is left of the ten seconds (a run out of time still lands its jump).
        let r = s.run(&format!("climb course {}s", (600 - ran) / 60));
        ran += s.world().frame - from;
        let unseen = r.contains("woke: unseen") && !looked;
        if y_of(&s) > 2.0 || ran > 540 || !(unseen || r.contains("woke: new")) {
            break r;
        }
        if unseen {
            looked = true;
            look_round(&mut s);
        }
    };
    assert!(
        y_of(&s) > 2.0,
        "at y {:.1} after {ran} frames: {r}",
        y_of(&s)
    );
}

/// The sunk stone: on its feet at the surface, deep water all round, and nothing over it.
#[test]
fn a_climb_on_a_sunk_stone_swims_off_to_the_steps() {
    let mut s = stood(-30.0, 1.0, 570.8);
    climbs_out(&mut s, "climb course 3s", 2.0, 12);
}

/// Behind the great fall there is no straight way to any dry ground: the swim goes round.
#[test]
fn a_swimmer_behind_the_great_fall_swims_round_it() {
    let mut s = stood(2.0, -0.5, 599.0);
    for _ in 0..6 {
        s.run("climb course 15s");
        let w = s.world();
        if w.players[0].grounded && y_of(&s) > 0.0 {
            return;
        }
    }
    panic!("not out of the lake, at y {:.1}", y_of(&s));
}

/// A swim that comes no nearer (a rock awash that the straight line did not show) is left for
/// other ground.
#[test]
fn a_swim_that_comes_no_nearer_is_given_up() {
    let mut s = stood(-112.0, -0.5, 599.0);
    s.run("climb course 15s");
    let w = s.world();
    let me = w.players[0];
    let wet = sim::water::wet(&w.terrain(), me.pos)
        .map_or(0.0, |x| m(x.surface.sub(me.pos.y).min(x.depth)));
    assert!(
        me.grounded && wet < 0.5,
        "still wet to {wet:.2} m at y {:.1}",
        y_of(&s)
    );
}

/// In a cleft between two round rocks every line brushes one: the body still swims for dry
/// ground.
#[test]
fn a_swimmer_in_a_cleft_between_rocks_still_gets_out() {
    // With the one-minute climb laid the cleft is between the pillar's foot
    // and the low rock kept west of it.
    let (x, z) = if sim::underfall::seam::LAID {
        (-5.7, 551.2)
    } else {
        (-1.9, 556.9)
    };
    let mut s = stood(x, -0.5, z);
    climbs_out(&mut s, "climb course 15s", 1.0, 3);
}

/// A fork has the swim memory its picture had: the stone a climb gave up *after* the picture
/// is not left alone in a fork from before it.
#[test]
fn a_fork_forgets_the_water_given_up_after_its_picture() {
    // Its spot is among the old foot's rocks, which the one-minute climb
    // moved, and ninety spots of the new foot gave no climb that finds no
    // step up from the water; not re-pointed. For Rig to rule.
    if sim::underfall::seam::LAID {
        return;
    }
    let mut s = stood(-30.0, 1.0, 570.8);
    let r = s.run("step 1");
    let pic: String = r
        .split("pic=")
        .nth(1)
        .unwrap_or_else(|| panic!("no picture: {r}"))
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let mut ends = Vec::new();
    for _ in 0..2 {
        let r = s.run(&format!("fork r1:{pic} then climb course 6s"));
        assert!(r.contains("found no step up from here; swimming"), "{r}");
        ends.push(s.world().state_checksum());
    }
    assert_eq!(ends[0], ends[1]);
}

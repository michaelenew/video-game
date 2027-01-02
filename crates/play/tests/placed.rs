//! **The starts that put a tester in the water and over it**: `start
//! underfall_lake` and `start underfall_stones`. What a walk from the spawn
//! seldom reaches, so that somebody plays it.

use play::Session;
use sim::Input;

fn feet(s: &Session) -> (f32, f32, f32) {
    let p = s.world().players[0].pos.add(s.world().map_origin());
    let m = |v: sim::Fx| v.to_f32_for_render();
    (m(p.x), m(p.y), m(p.z))
}

#[test]
fn the_lake_start_swims_with_the_brackenmaw_after_her() {
    let mut s = Session::new();
    let said = s.run("start underfall_lake champion");
    assert!(said.contains("started place underfall_lake"), "{said}");
    let gap = |s: &Session| {
        let w = s.world();
        let m = w.monsters[0].as_ref().expect("the maw");
        m.pos.sub(w.players[0].pos).flat_len().to_f32_for_render()
    };
    assert!((gap(&s) - 11.0).abs() < 1.0);
    s.run("step 5");
    assert!(sim::water::afloat(
        &s.world().players[0],
        &s.world().terrain()
    ));
    assert_eq!(s.world().players[0].health, 1000, "put there, not dropped");
    // It comes: hurt or reached, with nobody moving, inside ten seconds.
    let mut near = gap(&s);
    for _ in 0..600 {
        s.world_mut().advance([Input::default(); 2]);
        near = near.min(gap(&s));
    }
    assert!(
        near < 6.0 || s.world().players[0].health < 1000,
        "it stayed {near} m off"
    );
}

/// The far one starts 26 m off and comes all the way.
#[test]
fn the_range_start_has_it_come_from_further_off() {
    let mut s = Session::new();
    s.run("start underfall_range elementalist");
    let gap = |s: &Session| {
        let w = s.world();
        let m = w.monsters[0].as_ref().expect("a creature");
        m.pos.sub(w.players[0].pos).flat_len().to_f32_for_render()
    };
    let began = gap(&s);
    assert!((24.0..28.0).contains(&began), "{began}");
    let mut arrives = None;
    for i in 0..1800 {
        s.world_mut().advance([Input::default(); 2]);
        if gap(&s) < 8.0 {
            arrives = Some(i);
            break;
        }
    }
    println!("within 8 m after {arrives:?} frames");
    assert!(arrives.is_some(), "it stayed {} m off", gap(&s));
}

/// The three are awake, about twenty metres off, in deep water, and they come.
#[test]
fn the_deep_start_has_three_swimmers_at_range() {
    let mut s = Session::new();
    let said = s.run("start underfall_deep elementalist");
    assert!(said.contains("started place underfall_deep"), "{said}");
    let gaps = |s: &Session| -> Vec<f32> {
        let w = s.world();
        [4, 5, 20]
            .iter()
            .filter_map(|&k| w.bred.slot_of(k))
            .map(|i| {
                let l = &w.bred.live[i];
                l.pos().sub(w.players[0].pos).flat_len().to_f32_for_render()
            })
            .collect()
    };
    let began = gaps(&s);
    assert_eq!(began.len(), 3, "{began:?}");
    assert!(began.iter().all(|g| (18.0..26.0).contains(g)), "{began:?}");
    s.run("step 5");
    assert!(sim::water::afloat(
        &s.world().players[0],
        &s.world().terrain()
    ));
    let mut near = began.clone();
    for _ in 0..1200 {
        s.world_mut().advance([Input::default(); 2]);
        for (n, g) in near.iter_mut().zip(gaps(&s)) {
            *n = n.min(g);
        }
    }
    println!(
        "from {began:?} to {near:?}, health {}",
        s.world().players[0].health
    );
    assert!(near.iter().any(|g| *g < 8.0), "none came: {near:?}");
}

#[test]
fn the_stones_start_stands_over_the_pool() {
    let mut s = Session::new();
    let said = s.run("start underfall_stones novice");
    assert!(said.contains("started place underfall_stones"), "{said}");
    s.run("step 2s");
    let (x, y, z) = feet(&s);
    // The highest floating stand of the course under 23 m that is over a metre of water
    // (the first rest's shelf is land now: no stone is over the pool's deep water).
    let w = s.world();
    let o = w.map_origin();
    let deep = |at: (i32, i32)| {
        let (x, z) = (sim::Fx::ratio(at.0, 100), sim::Fx::ratio(at.1, 100));
        w.terrain()
            .water_depth_at(sim::atlas::lower_land(x.sub(o.x), z.sub(o.z)))
            .map_or(0.0, |d| d.to_f32_for_render())
    };
    // The one-minute climb's stones are low until its first slab.
    let (low, over) = if sim::underfall::seam::LAID {
        (300, 3.0)
    } else {
        (900, 17.0)
    };
    let stone = sim::underfall::course::course()
        .stands
        .iter()
        .filter(|s| matches!(s.sort, sim::underfall::course::Sort::Float))
        .filter(|s| (low..2300).contains(&s.top) && deep(s.at) >= 1.0)
        .max_by_key(|s| s.top)
        .expect("a stone over the pool");
    let (sx, sz) = (stone.at.0 as f32 / 100.0, stone.at.1 as f32 / 100.0);
    assert!((x - sx).abs() < 0.3 && (z - sz).abs() < 0.3, "{x} {z}");
    let top = stone.top as f32 / 100.0;
    assert!((y - top).abs() < 0.3 && y > over, "standing at {y}");
    assert!(s.world().players[0].grounded);
}

#[test]
fn the_hill_start_stands_on_the_last_step() {
    let mut s = Session::new();
    let said = s.run("start underfall_hill novice");
    assert!(said.contains("started place underfall_hill"), "{said}");
    s.run("step 2s");
    let (x, y, z) = feet(&s);
    // The last step of the crag's front way, or of the low hill's ring.
    let (at, high) = if sim::underfall::layout::CRAG_LAID {
        ((-162.3, 398.7), 79.0..79.6)
    } else {
        ((-193.0, 352.0), 43.0..43.6)
    };
    assert!((x - at.0).abs() < 0.3 && (z - at.1).abs() < 0.3, "{x} {z}");
    assert!(high.contains(&y), "standing at {y}");
    assert!(s.world().players[0].grounded);
}

#[test]
fn the_climb_start_stands_on_the_dry_land_and_says_no_more() {
    let mut s = Session::new();
    let said = s.run("start underfall_climb novice");
    assert!(said.contains("started place underfall "), "{said}");
    let first = said.lines().next().unwrap_or("").to_lowercase();
    assert!(
        !first.contains("climb") && !first.contains("course"),
        "{said}"
    );
    s.run("step 2s");
    let (x, y, z) = feet(&s);
    assert!((x - 3.0).abs() < 0.3 && (z - 540.0).abs() < 0.3, "{x} {z}");
    assert!((1.0..2.0).contains(&y), "standing at {y}");
    assert!(s.world().players[0].grounded);
}

/// None says more than where it is: the list names no creature, no fall
/// and no pool, for a tester reads it.
#[test]
fn the_list_gives_nothing_away() {
    let mut s = Session::new();
    let list = s.run("list");
    for line in list.lines().filter(|l| {
        l.contains("underfall_lake")
            || l.contains("underfall_range")
            || l.contains("underfall_deep")
            || l.contains("underfall_stones")
            || l.contains("underfall_climb")
            || l.contains("underfall_hill")
    }) {
        for word in ["maw", "pool", "drop", "chase", "deep", "view", "rock"] {
            let says = line.split('=').nth(1).unwrap_or("").to_lowercase();
            assert!(!says.contains(word), "{line}");
        }
    }
    assert!(!s.run("help").contains("underfall_lake"));
}

/// On dry land it comes at them, and on the plain the creatures that live
/// there are awake ahead of them.
#[test]
fn the_shore_and_the_plain_have_something_to_meet() {
    let mut s = Session::new();
    let said = s.run("start underfall_shore novice");
    assert!(said.contains("started place underfall_shore"), "{said}");
    let gap = |s: &Session| {
        let w = s.world();
        let m = w.monsters[0].as_ref().expect("a creature");
        m.pos.sub(w.players[0].pos).flat_len().to_f32_for_render()
    };
    assert!((24.0..28.0).contains(&gap(&s)), "{}", gap(&s));
    s.run("step 600");
    assert!(!sim::water::afloat(
        &s.world().players[0],
        &s.world().terrain()
    ));
    assert!(gap(&s) < 14.0, "it stayed {} m off", gap(&s));

    let mut s = Session::new();
    s.run("start underfall_plain novice");
    let said = s.run("step 60; obs");
    println!("{said}");
    assert!(
        said.contains("legged") || said.contains("crawler"),
        "{said}"
    );
}

/// Looking at a body a metre off and punching hits it: `look at` looks as
/// `do attack` does close to, not down at the floor under it. And a start set
/// up by hand says it has no score, rather than scoring a fight nobody played.
#[test]
fn looked_at_close_to_it_can_be_punched_and_the_start_has_no_score() {
    let mut s = play::Session::new();
    s.run("start underfall_shore novice");
    s.run("look round");
    s.run("watch 6s every 3s");
    s.run("raw d+dodge 8; raw d 40");
    let r = s.run("look at m0; raw lmb 4; raw - 30");
    assert!(r.contains("dealt you hit m0"), "{r}");
    let r = s.run("score");
    assert!(r.contains("no_score") && !r.contains("REPLAY"), "{r}");
}

/// **`get away` with the creature on top of her runs.** Every way out began
/// within its reach, so every one was refused, in seven blind walks of nine.
#[test]
fn get_away_runs_from_a_creature_on_top_of_her() {
    let mut s = play::Session::new();
    s.run("start underfall_shore novice");
    s.run("look round");
    s.run("wake -hit -windup -new");
    let mut near = 0;
    for _ in 0..12 {
        s.run("step 30");
        let w = s.world();
        let m = w.monsters[0].expect("the maw");
        if m.pos.sub(w.players[0].pos).flat_len() < sim::Fx::from_int(6) {
            near += 1;
            break;
        }
    }
    assert!(near > 0, "it never came near");
    let r = s.run("get away from m0 3s");
    assert!(!r.contains("woke: cannot"), "{r}");
    let r2 = s.run("obs");
    assert!(r.contains("+") && !r.contains("+0f"), "{r}\n{r2}");
}

/// **`do attack` does not swing at the air for ever**: at the hunter lying at
/// its den, from all round it, it lands blows within its half minute (it steps
/// nearer when nothing lands) or says that it cannot.
#[test]
fn an_attack_on_a_body_lying_down_lands_or_says_so() {
    let f = |v: sim::Fx| v.raw() as f32 / 65536.0;
    let mut s = play::Session::new();
    s.run("start underfall bloodmage");
    s.run("wake -hit -windup -new -seen");
    let hurt = s.world_mut().monsters[0].as_mut().expect("it");
    hurt.health = hurt.sp().health() / 10;
    sim::species::brackenmaw::go_home(hurt);
    for _ in 0..40 {
        s.run("step 120");
        if sim::species::brackenmaw::resting(&s.world().monsters[0].expect("it")) {
            break;
        }
    }
    let lying = s.world().monsters[0].expect("it");
    assert!(
        sim::species::brackenmaw::resting(&lying),
        "it never got home"
    );
    let o = s.world().map_origin();
    let mut landed = 0;
    for turn in 0..SIDES {
        s.world_mut().monsters[0] = Some(lying);
        let a = turn as f32 * std::f32::consts::TAU / SIDES as f32;
        let (x, z) = (
            f(lying.pos.x) + 12.0 * a.cos(),
            f(lying.pos.z) + 12.0 * a.sin(),
        );
        let y = f(s.world().terrain().relief_at(sim::atlas::lower_land(
            sim::Fx::from_raw((x * 65536.0) as i32),
            sim::Fx::from_raw((z * 65536.0) as i32),
        )));
        s.stand_at(x + f(o.x), y + f(o.y), z + f(o.z));
        if turn == 0 {
            // Where the walker stood, in reach by the numbers, and swung.
            let m = s.world_mut().monsters[0].as_mut().expect("it");
            let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
            m.pos = sim::math::V3::new(fx(-43.3668), fx(1.0676), fx(87.2052));
            m.yaw = fx(1.0038);
            s.stand_at(-39.2606, 1.0829, 81.0241);
        }
        s.world_mut().players[0].health = 1000;
        s.run("look round");
        // As they had watched it: the crosshair on it, the view tipped down.
        s.run("look at m0; step 20");
        let mut said = false;
        let mut hit = false;
        let mut r = String::new();
        for _ in 0..15 {
            r = s.run("do attack m0 30s");
            hit |= r.contains("dealt you hit m0");
            said |= r.contains("stuck");
            if hit || said || r.contains("woke: cap") {
                break;
            }
        }
        landed += u32::from(hit);
        assert!(hit || said, "from side {turn}: {r}");
    }
    assert!(
        landed * 4 >= SIDES * 3,
        "landed from {landed} of {SIDES} sides"
    );
}

/// Not the walk's own case, which no placing has made again (checked by playing
/// its script back: nothing in 30 s before, the kill in 19 s now).
const SIDES: u32 = 6;

/// **The hole in the roof is told and drawn as one**: on the last stone of the
/// climb, looking along the rim, a tester playing by the picture is told the
/// ground ends and that it is a long way down, and most of the picture ahead
/// is not the colour of the roof. (Three walkers of three went down it.)
#[test]
fn an_edge_in_view_is_told_to_a_tester_who_plays_by_the_picture() {
    let mut s = play::Session::new();
    s.set_picture(true);
    s.run("start underfall top novice");
    s.run("wake -hit -windup -new -seen");
    let r = s.run("look 30 -20; step 20; obs");
    let edge = r.lines().find(|l| l.starts_with("edge: ")).expect(&r);
    assert!(edge.contains("the ground ends") && edge.contains("a very long way down"));
    // Turned away from it, and well back from it: nothing.
    let r = s.run("look 210 0; step 20; raw w 110; obs");
    assert!(!r.contains("edge: "), "{r}");
}

/// **`go` crosses the lake**: from the west shore where two walkers were
/// stopped, `go waterfall swim` goes over the water and gets there. Planned a
/// hop at a time it went up and down twenty metres of the shore.
#[test]
fn go_swims_the_lake_to_the_great_fall() {
    for (x, z) in [(-103.0, 449.5), (-116.2, 458.3)] {
        let mut s = play::Session::new();
        s.set_picture(true);
        s.run("start underfall novice");
        s.stand_at(x, 1.1, z);
        s.run("wake -hit -windup -new -seen");
        s.run("step 5");
        s.run("look round");
        let r = s.run("go waterfall swim 60s");
        assert!(r.contains("woke: arrived"), "from ({x}, {z}): {r}");
    }
}

/// **The real start's orders** (`sim::underfall::orders`): the first line is in
/// the opening, the rest are told as they fall due, none twice, and none
/// after a death; the start at the top of the climb has none.
#[test]
fn the_hunter_gives_the_orders_once() {
    use sim::underfall::orders::{LINES, SPEAKER};
    let mut s = Session::new();
    let mut all = s.run("start underfall novice");
    assert!(all.contains(LINES[0].says), "{all}");
    for _ in 0..25 {
        all.push_str(&s.run("step 60"));
    }
    for l in &LINES {
        assert_eq!(all.matches(l.says).count(), 1, "{:?}", l.says);
    }
    s.world_mut().players[0].health = 1;
    s.stand_at(-21.0, 80.0, 23.0);
    let after = s.run("step 10s");
    assert!(!after.contains(SPEAKER), "{after}");
    let top = s.run("start underfall top novice") + &s.run("step 5s");
    assert!(!top.contains(SPEAKER), "{top}");
}

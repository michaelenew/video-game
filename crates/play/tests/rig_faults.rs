//! **What the tester's bot does at the water, the roof and the climb**, kept from the faults round 12 found in the rig: a bot in
//! deep water swims out first, a climb goes on past its landmark's height, a verb aimed at a hole in the roof is refused before a
//! step, a walk goes back up to where they woke. Each test names one such rule (docs/world/playtests/round12/skill.md).
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
fn underfall() -> Session {
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    s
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
fn woke(r: &str) -> &str {
    r.lines()
        .rev()
        .find(|l| l.starts_with("woke:"))
        .unwrap_or("")
}

fn reason(r: &str) -> &str {
    woke(r)
        .trim_start_matches("woke: ")
        .split_whitespace()
        .next()
        .unwrap_or("")
}
fn why(r: &str) -> String {
    let w = woke(r);
    match w.find("why=\"") {
        Some(i) => w[i + 5..].split('"').next().unwrap_or("").to_string(),
        None => String::new(),
    }
}
fn ran(r: &str) -> u32 {
    woke(r)
        .split("ran=")
        .nth(1)
        .and_then(|t| t.split('f').next())
        .and_then(|t| t.parse().ok())
        .unwrap_or(0)
}

/// **Round 12, fault 1**: in the pool at the fall's foot, `go` swims to the nearest seen dry
/// ground first (and says so), instead of "a jump from here lands nowhere nearer".
#[test]
fn a_bot_in_deep_water_swims_out_first() {
    let mut s = underfall();
    s.stand_at(3.2, -1.3, 583.5);
    s.run("step 2");
    look_round(&mut s);
    let r = s.run("go course 30s");
    println!("{r}");
    assert!(
        r.starts_with("note: you are in water too deep to walk; swimming out to dry ground first"),
        "{r}"
    );
    assert!(!r.contains("lands nowhere nearer"), "{r}");
    assert!(ran(&r) > 0, "{r}");
    let w = s.world();
    let me = w.players[0];
    let wet = sim::water::wet(&w.terrain(), me.pos);
    assert!(
        wet.is_none_or(|x| m(x.surface.sub(me.pos.y)) < 1.0),
        "still deep: y {}",
        m(me.pos.y)
    );
}

/// **Round 12, fault 2**: `go <landmark>` never says `arrived` with no time run unless the body
/// is already on the spot, and a landmark well above or below is not arrived at.
#[test]
fn a_landmark_is_not_arrived_at_from_where_it_is_not() {
    let c = sim::underfall::course::course();
    let mut spots: Vec<(String, f32, f32, f32)> = Vec::new();
    // On the stones, 5 to 10 m up the course, a few metres from the lookout's own place.
    for i in [3usize, 4, 5] {
        let st = &c.stands[i];
        spots.push((
            format!("stone {i}"),
            st.at.0 as f32 / 100.0,
            st.top as f32 / 100.0 + 0.1,
            st.at.1 as f32 / 100.0,
        ));
    }
    // Dry ground on the apron and short of it, inside the arrival radius.
    for z in [537.0, 545.0, 552.0] {
        spots.push((format!("apron z{z}"), 3.0, f32::NAN, z));
    }
    let mut asked = 0;
    for (name, x, y, z) in spots {
        let mut s = underfall();
        let o = s.world().map_origin();
        let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        let y = if y.is_nan() {
            // From 3 m over the apron, not 60: a stone of the line hung over it is not the apron (round 12).
            let p = V3::new(f(x).sub(o.x), Fx::from_int(3).sub(o.y), f(z).sub(o.z));
            m(s.world().terrain().ground_under(p).add(o.y))
        } else {
            y
        };
        s.stand_at(x, y, z);
        s.run("step 2");
        look_round(&mut s);
        let me0 = s.world().players[0].pos;
        let r = s.run("go course 30s");
        println!("{name}: {}", woke(&r));
        asked += 1;
        if reason(&r) == "arrived" {
            let foot = if sim::underfall::seam::LAID {
                sim::underfall::seam::STONES[0].at
            } else {
                c.stands[c.lookout].at
            };
            let lm = (foot.0 as f32 / 100.0, foot.1 as f32 / 100.0);
            let on_it = (m(me0.x.add(o.x)) - lm.0).hypot(m(me0.z.add(o.z)) - lm.1) <= 2.5;
            assert!(
                ran(&r) > 0 || on_it,
                "{name}: arrived with no time run: {r}"
            );
            // And where it says it is, it is not a stone's height above the foot.
            let here = m(s.world().players[0].pos.y.add(o.y));
            let flat: f32 = why(&r)
                .split('(')
                .nth(1)
                .and_then(|t| t.split(' ').next())
                .and_then(|t| t.parse().ok())
                .unwrap_or(99.0);
            assert!(
                flat <= 2.5 || here < -3.0 + 6.5,
                "{name}: `arrived` at y {here}: {}",
                why(&r)
            );
        }
    }
    assert_eq!(asked, 6);
}

/// **Round 12, fault 3**, mended in the roof rule: `climb lid hole` from the floor under the
/// hole in the cave's roof is refused before a step, in the same words as `go`. It was "as high
/// as the steps go toward lid hole", and a tester was led 500 m to a dead end before that.
#[test]
fn a_climb_to_a_hole_in_the_roof_is_refused_before_a_step() {
    use sim::underfall::rent;
    let n = rent::NEW_HOLE_BACK.len() as f32;
    let (sx, sz) = rent::NEW_HOLE_BACK
        .iter()
        .fold((0.0, 0.0), |a, p| (a.0 + p.0 as f32, a.1 + p.1 as f32));
    let (hx, hz) = (sx / n, sz / n);
    let mut s = underfall();
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(
        f(hx).sub(o.x),
        Fx::from_int(150).sub(o.y),
        f(hz - 4.0).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p).add(o.y);
    s.stand_at(hx, m(y), hz - 4.0);
    s.run("step 2");
    for pitch in [30, 60] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
    let r = s.run("climb lid hole 30s");
    println!("{r}");
    assert_eq!(reason(&r), "cannot", "{r}");
    assert_eq!(ran(&r), 0, "{r}");
    assert!(
        why(&r).starts_with("lid hole is up in the roof, about "),
        "{r}"
    );
}

/// **Round 14**: every verb that walks at a hole in the roof refuses it at once, from the wake
/// spot and from the apron: `go`, `go ... swim` and `climb`. No frame runs, the reason is
/// `cannot`, and the words say nothing of whether a way up exists or name another landmark.
#[test]
fn every_verb_refuses_a_hole_in_the_roof_before_a_step() {
    for spot in ["wake", "apron"] {
        let mut s = underfall();
        if spot == "apron" {
            let o = s.world().map_origin();
            let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
            let p = V3::new(
                f(-4.0).sub(o.x),
                Fx::from_int(3).sub(o.y),
                f(543.4).sub(o.z),
            );
            let y = m(s.world().terrain().ground_under(p).add(o.y));
            s.stand_at(-4.0, y, 543.4);
        }
        s.run("step 2");
        // The hole is high in the roof: looked up at as well as round.
        let mut last = String::new();
        for pitch in [80, 65, 50, 40, 30, 20, 10, 0, -25, -50] {
            for k in 0..12 {
                s.run(&format!("look {} {pitch}", k * 30));
                last = s.run("step 20");
                s.run("obs");
            }
        }
        // Each verb starts from the same picture. Fork on its own so the
        // last view is remembered before the bot resolves the landmark.
        let (_, pic) = woke(&last).rsplit_once(" pic=").expect("last scan picture");
        let before = s.world().clone();
        let cells = s.seen_cells();
        for verb in [
            "go lid hole 90s",
            "go lid hole swim 90s",
            "climb lid hole 60s",
        ] {
            let fork = s.run(&format!("fork r1:{pic}"));
            assert!(fork.starts_with("fork: "), "{spot} [{verb}]: {fork}");
            assert_eq!(s.world(), &before, "{spot} [{verb}] fork");
            assert_eq!(s.seen_cells(), cells, "{spot} [{verb}] ground memory");
            let r = s.run(verb);
            println!("{spot} [{verb}]: {r}");
            assert_eq!(reason(&r), "cannot", "{spot} [{verb}]: {r}");
            assert_eq!(ran(&r), 0, "{spot} [{verb}]: {r}");
            let w = why(&r);
            assert!(
                w.starts_with("lid hole is up in the roof, about ")
                    && w.contains(
                        " m above your feet; choose a place you can see on the ground or on a stone"
                    ),
                "{spot} [{verb}]: {r}"
            );
            for banned in ["course", "way up", "no way"] {
                assert!(!w.contains(banned), "{spot} [{verb}] says {banned:?}: {w}");
            }
            assert_eq!(s.world(), &before, "{spot} [{verb}] changed the world");
        }
    }
}

/// **Round 13**: `go lid hole` took walkers south for hundreds of metres and left them under a
/// ledge, round and round, or said `arrived` ninety metres under it. The hole is in the roof:
/// it is said at once, and no step is taken.
#[test]
fn go_to_a_hole_in_the_roof_is_refused_before_a_step() {
    for (x, z, from) in [
        (-34.0, 34.0, 60.0),
        (0.0, 200.0, 20.0),
        (3.0, 537.0, 3.0),
        (7.4, 544.1, 3.0),
        (-159.6, 359.9, 30.0),
    ] {
        let mut s = underfall();
        let o = s.world().map_origin();
        let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        let p = V3::new(f(x).sub(o.x), f(from).sub(o.y), f(z).sub(o.z));
        let y = m(s.world().terrain().ground_under(p).add(o.y));
        s.stand_at(x, y + 0.05, z);
        s.run("step 5");
        for pitch in [80, 65, 50, 40, 30, 20, 10, 0] {
            for k in 0..12 {
                s.run(&format!("look {} {pitch}", k * 30));
                s.run("step 20");
                s.run("obs");
            }
        }
        let r = s.run("go lid hole 90s");
        println!("({x},{z}): {r}");
        assert_eq!(reason(&r), "cannot", "({x},{z}): {r}");
        assert_eq!(ran(&r), 0, "({x},{z}): {r}");
        assert!(
            why(&r).starts_with("lid hole is up in the roof, about "),
            "{r}"
        );
    }
}

/// **Round 12, tester A's stop at y 142**: the line of stones goes on over the waterfall's own
/// height (the lid's underside, 135 m), and `climb waterfall` goes on with it, to the top of
/// the line. Where it runs out it says so, and says no more than that.
#[test]
fn a_climb_goes_on_past_its_landmarks_height_to_the_top_of_the_steps() {
    let c = sim::underfall::course::course();
    // The first stone of the line over the waterfall's top (the 65th, y 142, until round 12's
    // line was eased: it has more, lower stones; the stone is found, not numbered).
    // On the one-minute climb it is the rest the third slab stops at, and the line goes on from
    // it by stones to the last rest, where only a slab goes higher (`climb` rides none).
    let laid = sim::underfall::seam::LAID;
    let first_over = *c
        .line
        .iter()
        .find(|&&i| c.stands[i].top >= 13800)
        .expect("the line goes over the fall's top");
    let st = &c.stands[first_over];
    let mut s = underfall();
    s.stand_at(
        st.at.0 as f32 / 100.0,
        st.top as f32 / 100.0 + 0.05,
        st.at.1 as f32 / 100.0,
    );
    s.run("step 5");
    look_round(&mut s);
    let mut r = String::new();
    for _ in 0..8 {
        r = s.run("climb waterfall 30s");
        println!("{}", woke(&r));
        if !matches!(reason(&r), "new" | "time") {
            break;
        }
    }
    let y = m(s.world().players[0].pos.y.add(s.world().map_origin().y));
    let end = if laid {
        sim::underfall::seam::RESTS[6].top as f32 / 100.0 - 0.5
    } else {
        180.0
    };
    assert!(y > end, "the line goes on from over the fall: y {y}");
    assert_eq!(reason(&r), "done", "{r}");
    let w = why(&r);
    assert!(w.contains("past the top of waterfall (y 135 m)"), "{w}");
    assert!(w.contains("no higher step to take from here"), "{w}");
    assert!(!w.contains("higher ground"), "{w}");
}

/// A threat seen 16 m off on `bearing`, then gone (what is remembered is where it was), and a
/// `get away` asked from standing in the shallows at (x, z): the `woke:` line.
fn away_in_shallows(x: f32, z: f32, bearing: f32) -> String {
    let mut s = underfall();
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(x).sub(o.x), Fx::from_int(60).sub(o.y), f(z).sub(o.z));
    let y = s.world().terrain().ground_under(p).add(o.y);
    s.stand_at(x, m(y), z);
    s.run("step 2");
    look_round(&mut s);
    let a = bearing.to_radians();
    let (tx, tz) = (x + a.cos() * 16.0, z + a.sin() * 16.0);
    let tp = V3::new(f(tx).sub(o.x), Fx::from_int(60).sub(o.y), f(tz).sub(o.z));
    let ty = s.world().terrain().ground_under(tp);
    if let Some(mon) = s.world_mut().monsters[0].as_mut() {
        mon.pos = V3::new(tp.x, ty, tp.z);
    }
    s.run(&format!("look {bearing} 0"));
    s.run("step 5");
    s.run("obs");
    // Gone again (the place it was seen is what is remembered): the run is a flight, not a fight.
    if let Some(mon) = s.world_mut().monsters[0].as_mut() {
        mon.pos = V3::new(mon.pos.x.add(Fx::from_int(600)), mon.pos.y, mon.pos.z);
    }
    s.run("step 1");
    let r = s.run("get away 10s");
    woke(&r).to_string()
}

/// **Round 12, fault 4**: water a body can wade is ground for fleeing. These two asks, in the
/// shallows of the Underfall's lake (0.7 to 0.9 m over the feet), were `cannot: nowhere further
/// ... water up to 0.8 m deep round it`; the runs are made now.
#[test]
fn get_away_wades_the_shallows() {
    for (x, z, bearing) in [(10.0, 130.0, 270.0), (30.0, 130.0, 0.0)] {
        let r = away_in_shallows(x, z, bearing);
        println!("({x},{z}) b{bearing}: {r}");
        assert!(!r.contains("woke: cannot"), "({x},{z}) b{bearing}: {r}");
        assert!(!r.contains("ran=0f"), "({x},{z}) b{bearing}: {r}");
    }
}

/// A body standing on a shelf under a metre of lake (not afloat, but over the waist, with deep
/// water all round it) swims out as well: the bot's own falls from the course land there.
#[test]
fn a_bot_on_a_shelf_over_its_waist_swims_out_too() {
    let mut s = underfall();
    let (ax, az) = sim::underfall::course::APRON.0;
    let (ax, az) = (ax as f32 / 100.0, az as f32 / 100.0 - 3.0);
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(ax).sub(o.x), Fx::from_int(60).sub(o.y), f(az).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(ax, y, az);
    s.run("step 2");
    look_round(&mut s);
    s.stand_at(-2.4, -1.1, 557.0);
    s.run("step 2");
    let r = s.run("climb course 5s");
    assert!(
        r.starts_with("note: you are in water too deep to walk; swimming out"),
        "{r}"
    );
    assert!(ran(&r) > 0, "{r}");
}

/// From where one wakes, half a kilometre from the fall, `climb waterfall` is a walk first: it
/// went up the stones nearest, to the ledge one woke on (four times over, two walkers).
#[test]
fn a_climb_to_a_far_landmark_says_to_go_there_first() {
    let mut s = underfall();
    s.run("step 10");
    look_round(&mut s);
    let r = s.run("climb waterfall 60s");
    assert_eq!(reason(&r), "cannot", "{r}");
    assert!(
        why(&r).contains(" m off: `go waterfall` first, then `climb waterfall`"),
        "{r}"
    );
    assert_eq!(ran(&r), 0);
}

/// Back up to the hunter from the wagon and from the valley floor: `go` circled below, and four
/// walkers of eleven never got back to them (2026-12-24).
#[test]
fn a_walk_goes_back_up_to_where_they_woke() {
    for away in ["go -34 34 30s", "go -46 181 90s"] {
        let mut s = Session::new();
        s.set_passing(false);
        s.run("start underfall novice; wake new=off; look round");
        let begun = s.world().players[0].pos.y;
        for ask in ["go -34 34 30s", away, away] {
            s.run(ask);
            s.run("look round");
        }
        let left = s.world().players[0].pos.y;
        assert!(left.raw() < begun.raw(), "{away} left the ledge");
        let mut last = String::new();
        for _ in 0..3 {
            last = s.run("go -21 24 60s");
            if last.contains("woke: arrived") {
                break;
            }
            s.run("look round");
        }
        assert!(last.contains("woke: arrived"), "after {away}: {last}");
        let up = s.world().players[0].pos.y.sub(begun).to_f32_for_render();
        assert!(up > -3.0, "arrived {up:.1} m from the height of the ledge");
    }
}

/// On the lid the hole is a hole in the ground: `go` walks to its rim and not over it. It said
/// "up in the roof, about 55 m below your feet" (2026-12-24).
#[test]
fn go_to_the_hole_from_the_lid_walks_to_its_rim() {
    let mut s = Session::new();
    s.run("start shelf reaver; wake -new");
    s.stand_at(-57.9, 190.05, 394.5);
    s.run("step 5; look 270 0; step 30; look round");
    let mut last = String::new();
    for _ in 0..3 {
        last = s.run("go lid hole 90s");
        let y = m(s.world().players[0].pos.y.add(s.world().map_origin().y));
        assert!(y > 188.0, "over the rim, at y {y:.0}: {last}");
        if last.contains("woke: arrived") {
            break;
        }
        s.run("look round");
    }
    println!("{last}");
    assert!(last.contains("woke: arrived"), "{last}");
    assert!(last.contains("on the way:"), "{last}");
}

/// A long way walked on the keys is told like one the walker is sent on.
#[test]
fn a_long_way_on_the_keys_says_what_it_passed() {
    let mut s = Session::new();
    s.run("start shelf reaver");
    assert!(s.run("raw w 600").contains("on the way:"));
    assert!(!s.run("raw w 60").contains("on the way:"));
    assert!(!s.run("step 600").contains("on the way:"));
}

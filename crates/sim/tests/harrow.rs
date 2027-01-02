//! **The hunters' camp** (`sim::harrow`): every mover walks the road to the
//! gate, the camp, the yard and the stream and back; nobody leaves over the
//! ridges or stands on the city's wall; the wall's ends are not seen; and the
//! costs are printed.
//!
//! ```text
//! cargo test --release -p sim --test harrow -- --nocapture
//! ```

use sim::breed::homes::HARROW_HUNT_GATE;
use sim::class::MOVERS;
use sim::harrow::{self, land, wall};
use sim::search::Rng;
use sim::{Class, Fx, Input, V3, World};

type P = (f64, f64);

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn world(class: Class) -> World {
    let mut w = World::yard([class], 0);
    // The course's targets are not in the way.
    for c in w.critters.iter_mut() {
        *c = sim::critter::Critter::EMPTY;
    }
    w
}

fn feet(w: &World) -> (P, f64) {
    let p = w.players[0].pos;
    ((f(p.x), f(p.z)), f(p.y))
}

fn put(w: &mut World, at: P, up: f64) {
    let mut pos = V3::new(q(at.0), Fx::from_int(60), q(at.1));
    pos.y = w.terrain().ground_under(pos).add(q(up));
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = up == 0.0;
    p.falling_from(pos.y);
}

fn far(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn heading(from: P, to: P) -> u16 {
    sim::math::atan2_turns(q(to.1 - from.1), q(to.0 - from.0)).raw() as u16
}

/// Walk from point to point, going round what is in the way: frames taken, or
/// where it was held.
fn walk(w: &mut World, line: &[P]) -> Result<u32, String> {
    let (mut frame, mut aside, mut last) = (0u32, 0u32, feet(w).0);
    for &goal in line {
        let began = frame;
        while far(feet(w).0, goal) > 1.5 {
            let here = feet(w).0;
            let mut keys = Input::W;
            if frame % 60 == 59 {
                if far(here, last) < 1.0 {
                    aside = 50;
                }
                last = here;
            }
            if aside > 0 {
                aside -= 1;
                keys |= if (frame / 600) % 2 == 0 {
                    Input::A
                } else {
                    Input::D
                };
                if aside % 25 == 0 {
                    keys |= Input::SPACE;
                }
            }
            w.advance([
                Input::looking_at(keys, heading(here, goal), 0),
                Input::new(0),
            ]);
            if far(here, feet(w).0) > 1. {
                return Err(format!(
                    "discontinuous step from {here:?} to {:?}",
                    feet(w).0
                ));
            }
            frame += 1;
            if frame - began > 60 * 90 {
                let (p, y) = feet(w);
                return Err(format!(
                    "held at ({:.1}, {:.1}, {y:.1}) short of ({}, {})",
                    p.0, p.1, goal.0, goal.1
                ));
            }
        }
    }
    Ok(frame)
}

#[test]
fn every_mover_walks_the_camp() {
    let arrive = (-62.0, 24.0);
    let legs: [(&str, &[P]); 6] = [
        ("road to the gate", &[(-62.0, -36.0)]),
        ("to the camp", &[(-57.0, -8.0), (-46.0, -7.0)]),
        ("to the start", &[(-34.0, -1.0), (-23.0, 0.0)]),
        ("to the yard's end", &[(28.0, 0.0)]),
        (
            "to the stream",
            &[
                (-23.0, 0.0),
                (-33.0, 0.0),
                (-33.0, 22.0),
                (-15.0, 35.0),
                (0.0, 74.0),
            ],
        ),
        (
            "and back to the road",
            &[(-20.0, 35.0), (-33.0, 24.0), (-57.0, 20.0), (-62.0, 24.0)],
        ),
    ];
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        put(&mut w, arrive, 0.0);
        let mut said = format!("{class:?}:");
        for (name, line) in legs {
            match walk(&mut w, line) {
                Ok(frames) => said += &format!(" {name} {:.1} s;", f64::from(frames) / 60.0),
                Err(why) => {
                    failed.push(format!("{class:?}, {name}: {why}"));
                    break;
                }
            }
        }
        println!("{said}");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// Walk the low route out and the ridge home, including a detour to
/// the head of the meadow. No hunt, assistance or teleport at the edge.
#[test]
fn the_stream_and_saddle_make_a_circuit() {
    let mut w = world(Class::Champion);
    put(&mut w, (-62., 24.), 0.);
    let line = [
        (-92., 64.),
        (-145., 78.),
        (-184., 99.),
        (-220., 112.),
        (-257., 119.),
        (-258., 54.),
        (-219., 57.),
        (-177., 58.),
        (-155., 28.),
        (-127., 49.),
        (-91., 40.),
        (-62., 24.),
    ];
    walk(&mut w, &line).unwrap();
}

/// Ground impacts need the same pasture, cart tracks and water the hunter sees.
#[test]
fn the_meadow_is_grass_on_both_sides_of_the_ruts() {
    use sim::arena::Material::{Grass, Ground, Rock, Water};
    let w = world(Class::Champion);
    let terrain = w.terrain();
    let under = |x, z| terrain.floor_at(V3::new(q(x), Fx::ZERO, q(z)));
    assert_eq!(under(-219., 57.), Grass);
    assert_eq!(under(-188., 68.), Grass);
    assert_eq!(under(-176., 70.), Grass);
    assert_eq!(under(-177., 58.), Ground);
    assert_eq!(under(-197., 91.), Ground);
    assert_eq!(under(-219., 113.), Water);
    assert_eq!(under(-322., 67.), Rock);
    assert_eq!(under(-46., 0.), Ground);
}

/// Follow an open lane without the walk pilot’s jumps or sidesteps.
fn straight(w: &mut World, goal: P) {
    for _ in 0..15 * 60 {
        let here = feet(w).0;
        if far(here, goal) < 1.5 {
            return;
        }
        w.advance([
            Input::looking_at(Input::W, heading(here, goal), 0),
            Input::default(),
        ]);
    }
    panic!(
        "{:?} held at {:?} short of {goal:?}",
        w.players[0].class,
        feet(w)
    );
}

/// A fight can end below the bend in the road. A hunter following the
/// return light should reach the saddle without jumping or circling a bank.
#[test]
fn every_mover_can_walk_straight_up_from_the_lower_pasture() {
    for class in MOVERS {
        let mut w = world(class);
        put(&mut w, (-188.1, 68.), 0.);
        let crest = w.harrow_saddle();
        straight(&mut w, (f(crest.x), f(crest.z)));
    }
}

fn past(w: &World) -> bool {
    harrow::past_the_edge(w.players[0].pos).is_some()
}

/// Every button at random while going `yaw`.
fn flail(w: &mut World, rng: &mut Rng, yaw: u16, frames: u32) {
    let mut keys = Input::W;
    for n in 0..frames {
        if n % 8 == 0 {
            keys = Input::W | ((rng.draw() as u32) as u16);
            keys &= !Input::S;
        }
        let pitch = ((rng.draw() as u32) % 12000) as i16 - 2000;
        w.advance([Input::looking_at(keys, yaw, pitch), Input::new(0)]);
        assert!(!past(w), "a frame ended past the edge at {:?}", feet(w));
    }
}

#[test]
fn nobody_gets_out_over_the_ridges_or_the_wall() {
    let ring = wall::ring();
    for class in MOVERS {
        let mut rng = Rng(9 + class as u64);
        for (i, s) in ring.iter().enumerate() {
            let next = ring[(i + 1) % ring.len()];
            let mid = (
                f64::from(s.0 + next.0) / 200.0,
                f64::from(s.1 + next.1) / 200.0,
            );
            let land = (f64::from(s.2) / 100.0, f64::from(s.3) / 100.0);
            let mut w = world(class);
            // Eight metres in from the stretch, or at its landing.
            let d = far(mid, land).max(0.1);
            let t = (8.0 / d).min(1.0);
            put(
                &mut w,
                (mid.0 + (land.0 - mid.0) * t, mid.1 + (land.1 - mid.1) * t),
                0.0,
            );
            if past(&w) {
                put(&mut w, land, 0.0);
            }
            let yaw = heading(feet(&w).0, mid);
            flail(&mut w, &mut rng, yaw, 360);
        }
    }
}

#[test]
fn the_top_of_the_wall_is_nobodys() {
    let mut tried = 0;
    // The towers' tops too.
    for tower in wall::TOWERS {
        let r = wall::RUNS[tower.run];
        let share = f64::from(tower.x - r.from.0) / f64::from(r.to.0 - r.from.0);
        let z = f64::from(r.from.1) + f64::from(r.to.1 - r.from.1) * share;
        let mut w = world(Class::Champion);
        put(&mut w, (f64::from(tower.x) / 100.0, z / 100.0), 0.0);
        assert!(feet(&w).1 > 20.0, "no tower at {}: {:?}", tower.x, feet(&w));
        w.advance([Input::new(0), Input::new(0)]);
        assert!(feet(&w).1 < 15.0, "stood on a tower: {:?}", feet(&w));
    }
    for (k, r) in wall::RUNS.iter().enumerate() {
        for share in [0.1, 0.35, 0.65, 0.9] {
            let x = f64::from(r.from.0) / 100.0 * (1.0 - share) + f64::from(r.to.0) / 100.0 * share;
            let z = f64::from(r.from.1) / 100.0 * (1.0 - share) + f64::from(r.to.1) / 100.0 * share;
            // On the top, at the face's lip and in the middle of the walk.
            for back in [0.05, 4.0] {
                let mut w = world(Class::Champion);
                put(&mut w, (x, z - back), 0.0);
                if feet(&w).1 < 20.0 {
                    continue;
                }
                tried += 1;
                w.advance([Input::new(0), Input::new(0)]);
                assert!(
                    feet(&w).1 < 15.0,
                    "stood on the wall: run {k} at {:?}",
                    feet(&w)
                );
            }
        }
    }
    assert!(tried > 40, "only {tried} places on the top were tried");
}

/// No trap: every mover walks from every place the edge sets a body down, and
/// from behind the yard's corners, back to the camp's side of the yard.
#[test]
fn every_landing_is_walked_away_from() {
    // A way round the outside of the yard and the camp, clear of both.
    const PACKERS: P = (-65., -12.);
    let round: [P; 8] = [
        PACKERS,
        (-72.0, 30.0),
        (-33.0, 30.0),
        (40.0, 30.0),
        (40.0, 0.0),
        (40.0, -19.5),
        (-33.0, -19.5),
        (-57.0, -8.0),
    ];
    let mut failed = Vec::new();
    for class in [MOVERS[0], Class::Elementalist] {
        for (x, z) in wall::LANDINGS {
            let from = (f64::from(x) / 100.0, f64::from(z) / 100.0);
            let mut w = world(class);
            put(&mut w, from, 0.0);
            let near = |a: &P| (far(*a, from) * 100.0) as i64;
            let to = *round.iter().min_by_key(|a| near(a)).unwrap();
            if from.1 < -29.0 && (0.0..60.0).contains(&from.0) {
                // Set down between the Span and the city's wall: out round the
                // Span's east end, past the descent block (`harrow::span`),
                // then to the lane.
                for goal in [(60., -31.), (60., -20.), to] {
                    if let Err(why) = walk(&mut w, &[goal]) {
                        failed.push(format!("{class:?} from {from:?}: {why}"));
                        break;
                    }
                }
            } else if to == PACKERS {
                // Walk between the two northern tents and down the camp road.
                // The forecourt wall cuts off the lane north of the tents.
                for goal in [(-86., -12.), PACKERS, (-62., 24.)] {
                    straight(&mut w, goal);
                }
            } else if let Err(why) = walk(&mut w, &[to]) {
                failed.push(format!("{class:?} from {from:?}: {why}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_edge_is_on_steep_ground_or_the_wall() {
    let atlas = sim::atlas::of(sim::arena::ArenaId::YARD);
    let land = atlas.land.as_ref().expect("the camp has land");
    for (x, z) in wall::RIDGES {
        let (x, z) = (Fx::ratio(x, 100), Fx::ratio(z, 100));
        println!(
            "edge ({:.0}, {:.0}): {:.1} m up, slope {:.2}",
            f(x),
            f(z),
            f(land.height(x, z)),
            f(land.steepness(x, z))
        );
    }
}

#[test]
fn the_walls_ends_are_not_seen() {
    let atlas = sim::atlas::of(sim::arena::ArenaId::YARD);
    let land = atlas.land.as_ref().expect("the camp has land");
    let h = |x: f64, z: f64| f(land.height(q(x), q(z)));
    let ends = [wall::RUNS[0].from, wall::RUNS[wall::RUNS.len() - 1].to];
    // Eyes: over the walkable floor at a fighter's eye, and 12 m over the yard.
    let mut eyes = Vec::new();
    for i in -31..=9 {
        for j in -3..=14 {
            let (x, z) = (f64::from(i) * 10.0, f64::from(j) * 10.0);
            if h(x, z) < 8.0 {
                eyes.push((x, h(x, z) + 2.0, z));
            }
        }
    }
    for x in [-30.0, 0.0, 30.0] {
        for z in [-15.0, 0.0, 15.0] {
            eyes.push((x, 12.0, z));
        }
    }
    let mut seen = Vec::new();
    for end in ends {
        for high in [5.0, 15.0, 27.0] {
            let to = (f64::from(end.0) / 100.0, high, f64::from(end.1) / 100.0);
            for &eye in &eyes {
                let hidden = (1..400).any(|n| {
                    let t = f64::from(n) / 400.0;
                    let at = (
                        eye.0 + (to.0 - eye.0) * t,
                        eye.1 + (to.1 - eye.1) * t,
                        eye.2 + (to.2 - eye.2) * t,
                    );
                    h(at.0, at.2) > at.1
                });
                if !hidden {
                    seen.push((end, high, eye));
                    break;
                }
            }
        }
    }
    assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn what_it_costs() {
    let began = std::time::Instant::now();
    let atlas = sim::atlas::Atlas::compose(&harrow::plan());
    println!(
        "the map: {:.1} ms, {} solids",
        began.elapsed().as_secs_f64() * 1000.0,
        atlas.solids.len()
    );
    for (name, at) in [
        ("start", (-23.0, 0.0)),
        ("camp", (-50.0, -8.0)),
        ("stream", (0.0, 74.0)),
    ] {
        for class in [Class::Champion, Class::Elementalist] {
            let mut w = world(class);
            put(&mut w, at, 0.0);
            let began = std::time::Instant::now();
            for n in 0..1200u32 {
                let yaw = (n * 180) as u16;
                w.advance([Input::looking_at(Input::W, yaw, 0), Input::new(0)]);
            }
            println!(
                "a step at the {name}, {class:?}: {:.1} us",
                began.elapsed().as_secs_f64() * 1e6 / 1200.0
            );
        }
    }
}

/// **The sky from the start line**: east and south-east, nothing of the land
/// stands higher than takes the top third of the screen (the eye behind the
/// start, the game's 58 degrees of view, the look a little up).
#[test]
fn the_sky_is_seen_from_the_start_line() {
    let atlas = sim::atlas::of(sim::arena::ArenaId::YARD);
    let land = atlas.land.as_ref().expect("the camp has land");
    let eye: (f64, f64, f64) = (-28.0, 4.0, 0.0);
    let mut too_high = Vec::new();
    for bearing in (-24..=48).step_by(6) {
        let (s, c) = f64::from(bearing).to_radians().sin_cos();
        let mut top: (f64, f64) = (-90.0, 0.0);
        for n in 1..450 {
            let r = f64::from(n) * 2.0;
            let h = f(land.height(q(eye.0 + c * r), q(eye.2 + s * r)));
            let up = ((h - eye.1) / r).atan().to_degrees();
            if up > top.0 {
                top = (up, r);
            }
        }
        println!(
            "bearing {bearing}: the land to {:.1} degrees, {} m off",
            top.0, top.1
        );
        if top.0 > 12.5 {
            too_high.push((bearing, top));
        }
    }
    assert!(too_high.is_empty(), "{too_high:?}");
}

/// Leave the packers, climb the ridge instead of following the ruts and
/// watch from the broken parapet. No teleport to the observation point.
#[test]
fn from_the_packing_camp_to_the_broken_watch_and_the_flank() {
    let mut w = world(Class::ShadowReaver);
    put(&mut w, (-62., 24.), 0.);
    walk(
        &mut w,
        &[
            (-66., 4.),
            (-75., 0.),
            (-68., 3.),
            (-64., 24.),
            (-91., 40.),
            (-126., 45.),
            (-151., 31.),
            (-163., 33.),
            (-173., 34.),
        ],
    )
    .unwrap();
    let (here, height) = feet(&w);
    assert!((height - 12.).abs() < 0.1, "watch {here:?} at {height}");
    let (x, z) = sim::breed::homes::HARROW_HUNT_MARK;
    let animal = (f64::from(x), f64::from(z));
    // From eye level to the back of a grazing animal, including the lip.
    for i in 1..100 {
        let t = f64::from(i) / 100.;
        let line = V3::new(
            q(here.0 + (animal.0 - here.0) * t),
            q(50.),
            q(here.1 + (animal.1 - here.1) * t),
        );
        let ground = f(w.terrain().ground_under(line));
        assert!(
            ground < 13.6 * (1. - t) + 2. * t,
            "blocked at {t} by {ground}"
        );
    }
    walk(&mut w, &[(-185., 35.), (-204., 44.), animal]).unwrap();
}

/// The road from the east rise to the saddle's crest, in metres, as the map
/// has it ([`land::road`]).
fn through_road() -> Vec<P> {
    let mut line: Vec<P> = land::road()
        .take_while(|&(x, _)| x > HARROW_HUNT_GATE.0 * 100 + 2000)
        .map(|(x, z)| (f64::from(x) / 100.0, f64::from(z) / 100.0))
        .collect();
    line.push((f64::from(HARROW_HUNT_GATE.0), f64::from(HARROW_HUNT_GATE.1)));
    line
}

/// **The arrival walks through the camp** (the owner, 2027-01-02: "walk past
/// all the things they cannot yet do"): every mover, and the Recruit, walk the
/// road end to end from the east rise to the saddle's crest, and it takes
/// them 40 to 60 s (the plan's 43 s, `docs/design/plans/camp-before-the-hunt.md`;
/// until then it was 17 s). No bridge, no carry: a walk.
#[test]
fn every_mover_and_the_recruit_walk_the_through_road_from_the_rise() {
    let line = through_road();
    let mut failed = Vec::new();
    for class in MOVERS.into_iter().chain([Class::Recruit]) {
        let mut w = world(class);
        put(&mut w, line[0], 0.0);
        match walk(&mut w, &line[1..]) {
            Ok(frames) => {
                let s = f64::from(frames) / 60.0;
                println!("{class:?}: arrival to the crest {s:.1} s");
                if !(40.0..=60.0).contains(&s) {
                    failed.push(format!("{class:?}: {s:.1} s"));
                }
            }
            Err(why) => failed.push(format!("{class:?}: {why}")),
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// **No steeper than the roads that were there**: the rise's slope, in the
/// steps of a metre along the road, is nowhere more than the hunt road's
/// steepest and is well inside what a body climbs (`terrain_steepest`).
#[test]
fn the_road_up_the_rise_is_no_steeper_than_the_hunt_road() {
    let w = world(Class::Recruit);
    let line = through_road();
    let height = |p: P| {
        f(w.terrain()
            .ground_under(V3::new(q(p.0), Fx::from_int(80), q(p.1))))
    };
    let (mut east, mut west) = (0.0f64, 0.0f64);
    for pair in line.windows(2) {
        let d = far(pair[0], pair[1]);
        let steps = d.ceil() as i32;
        let at = |i: i32| {
            let t = f64::from(i) / f64::from(steps);
            (
                pair[0].0 + (pair[1].0 - pair[0].0) * t,
                pair[0].1 + (pair[1].1 - pair[0].1) * t,
            )
        };
        for i in 0..steps {
            let slope = (height(at(i + 1)) - height(at(i))).abs() / (d / f64::from(steps));
            if pair[0].0 > 0.0 {
                east = east.max(slope);
            } else {
                west = west.max(slope);
            }
        }
    }
    let limit = f(sim::tuning::terrain_steepest());
    println!("steepest: rise {east:.3}, rest of the road {west:.3}, a body's limit {limit:.3}");
    assert!(
        east <= west + 0.02,
        "the rise {east:.3} vs the road {west:.3}"
    );
    assert!(east < limit * 0.8, "{east:.3} against {limit:.3}");
}

/// **A first crossing stands inside the edge, still, on the rise facing west;
/// and the rise is no way out**: standing, nothing moves him (no slide off a
/// slope too steep), and every mover going east over it at every button ends
/// the frame inside the ridge ring ([`harrow::past_the_edge`]).
#[test]
fn the_arrival_is_inside_the_edge_and_stable_and_the_rise_is_no_way_out() {
    let start = harrow::start::recruit_arrival_start();
    let mut w = start.world();
    let at = w.players[0].pos.add(w.map_origin());
    assert_eq!(
        (at.x.raw(), at.z.raw()),
        (
            q(f64::from(harrow::ARRIVAL.x) / 100.0).raw(),
            q(f64::from(harrow::ARRIVAL.z) / 100.0).raw()
        )
    );
    assert!(w.players[0].facing.x.raw() < 0, "facing west");
    assert!(!past(&w), "inside the edge");
    let (was, _) = feet(&w);
    for _ in 0..600 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    assert!(
        far(was, feet(&w).0) < 0.05,
        "stands still: {was:?} to {:?}",
        feet(&w).0
    );
    assert!(w.players[0].grounded);
    for class in MOVERS {
        let mut rng = Rng(31 + class as u64);
        let mut w = world(class);
        put(
            &mut w,
            (
                f64::from(harrow::ARRIVAL.x) / 100.0,
                f64::from(harrow::ARRIVAL.z) / 100.0,
            ),
            0.0,
        );
        flail(&mut w, &mut rng, 0, 900);
        assert!(!past(&w));
    }
}

/// **The captain is walked up to from the through road** (the four blind
/// walks, 2027-01-02: "stood 3 m from the captain and nothing happened ... he
/// was behind a fence"): from the road's own points abreast of him, a Recruit
/// holding W and looking at him walks into the teacher's marked spot (the box his X works in, so the captain
/// is 1.2 m from its edge) with no sidestep and no jump: the fence does not stand between.
#[test]
fn a_recruit_on_the_through_road_walks_straight_up_to_the_captain() {
    let mark = (
        f64::from(harrow::TEACHER.x) / 100.0,
        f64::from(harrow::TEACHER.z) / 100.0,
    );
    let inside = |p: P| (p.0 - mark.0).abs() <= 2.0 && (p.1 - mark.1).abs() <= 2.0;
    // The road's points between the yard's corner and its mouth.
    let mut starts: Vec<P> = land::road()
        .map(|(x, z)| (f64::from(x) / 100.0, f64::from(z) / 100.0))
        .filter(|&(x, z)| (-34.0..-31.0).contains(&x) && (-12.0..-3.0).contains(&z))
        .collect();
    starts.push((-33.0, -8.5));
    starts.push((-33.0, -4.0));
    for class in [Class::Recruit, Class::Champion] {
        for &from in &starts {
            let mut w = world(class);
            put(&mut w, from, 0.0);
            for _ in 0..10 * 60 {
                let here = feet(&w).0;
                if inside(here) {
                    break;
                }
                w.advance([
                    Input::looking_at(Input::W, heading(here, mark), 0),
                    Input::default(),
                ]);
            }
            assert!(
                inside(feet(&w).0),
                "{class:?} from {from:?} held at {:?}",
                feet(&w)
            );
        }
    }
}

/// **Nothing stands between the road and the captain's head**: from the
/// road's own points from the yard's corner down to its mouth, within ten metres of him, with the eye at a
/// fighter's height, the line to the captain's head meets no solid (the time
/// board at the mouth's edge once stood in it from the north).
#[test]
fn nothing_hides_the_captain_from_the_through_road() {
    let w = world(Class::Recruit);
    let captain = (
        f64::from(harrow::CAPTAIN.x) / 100.0,
        f64::from(harrow::CAPTAIN.z) / 100.0,
    );
    let at = |p: P, up: f64| {
        let mut v = V3::new(q(p.0), Fx::from_int(30), q(p.1));
        v.y = w.terrain().ground_under(v).add(q(up));
        v
    };
    let road: Vec<(i32, i32)> = land::road().collect();
    let mut seen = 0;
    for pair in road.windows(2) {
        // The road's line a metre at a time.
        let ((x0, z0), (x1, z1)) = (pair[0], pair[1]);
        let long = f64::from(x1 - x0).hypot(f64::from(z1 - z0)) / 100.0;
        for k in 0..long as i32 {
            let t = f64::from(k) / long;
            let x = (f64::from(x0) + f64::from(x1 - x0) * t) / 100.0;
            let z = (f64::from(z0) + f64::from(z1 - z0) * t) / 100.0;
            if !(-34.0..-31.0).contains(&x)
                || !(-16.0..-2.5).contains(&z)
                || far((x, z), captain) > 10.0
            {
                continue;
            }
            let (eye, head) = (at((x, z), 1.6), at(captain, 1.6));
            let d = head.sub(eye);
            let room = sim::aim::room_along(eye, d.normalized(), d.len(), &w.terrain());
            assert!(
                f(room) >= f(d.len()) - 0.05,
                "from the road at ({x}, {z}) a solid stops the sight {:.2} m short",
                f(d.len()) - f(room)
            );
            seen += 1;
        }
    }
    assert!(seen >= 10, "the road's points near the corner: {seen}");
}

//! **The run** (`sim::shelf::open::run`, `docs/world/creatures/the-run.md`):
//! a hunter and its two quarry on the lid, on a score the frame number reads.
//! Its score keeps off what it must, its animals are really stepped to it,
//! asleep they go round in the very stride they would awake, and a rollback
//! agrees. And the quarrel, the other scene of the same make, south of
//! it. That none of it ever pops is `tests/no_pops.rs`.

use sim::arena::ArenaId;
use sim::breed::world as bw;
use sim::shelf::open::{fauna, run};
use sim::shelf::{self, way};
use sim::{Class, Fx, Input, V3, World, underfall, valley};

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// The Underfall with a fighter on the lid at map (x, z) from `frame`.
fn world(at: (i32, i32), frame: i32) -> World {
    let c = Class::Champion;
    let mut w = World::arrive(
        [c, c],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.frame = frame as u32;
    stand(&mut w, at);
    w
}

fn stand(w: &mut World, at: (i32, i32)) {
    let p = V3::new(m(at.0), m(underfall::layout::SHELF_TOP), m(at.1)).sub(w.map_origin());
    for q in &mut w.players[..2] {
        q.pos = p;
        q.vel = V3::ZERO;
        q.health = 1000;
        q.fall_over = p.y;
    }
}

fn watch(w: &mut World, at: (i32, i32)) {
    stand(w, at);
    w.advance([Input::default(), Input::default()]);
}

/// Where a kind is on the map, if it is awake.
fn is_at(w: &World, kind: usize) -> Option<V3> {
    let l = w.bred.live[w.bred.slot_of(kind)?];
    Some(l.pos().add(w.map_origin()))
}

/// An animal of it asleep on a frame, with the one it is about alive or long
/// dead: on the map.
fn asleep(kind: usize, frame: i32, hunted: bool) -> bw::Live {
    asleep_on(
        sim::breed::senses::Surroundings::OPEN.place,
        kind,
        frame,
        hunted,
    )
}

/// The same, standing on a given ground: the world's own, where it is to be
/// told from one awake there (the bowl's ground is not the lid's flat top).
fn asleep_on(
    place: &dyn sim::breed::place::Place,
    kind: usize,
    frame: i32,
    hunted: bool,
) -> bw::Live {
    let mut pool = bw::Pool::NONE;
    pool.on = true;
    if !hunted {
        let foe = run::part(kind).unwrap().foe;
        pool.slain = 1 << foe;
        pool.wounds[0] = 1 << (2 * foe);
    }
    pool.resting(kind, frame, V3::ZERO, place, true).unwrap()
}

/// Where it is asleep on a frame: its walk along the score.
fn point(kind: usize, frame: i32) -> V3 {
    asleep(kind, frame, true).pos()
}

/// Where a kind is drawn on the map, awake or asleep.
fn shown(w: &World, kind: usize) -> Option<V3> {
    let l = w.bred.body_of(
        kind,
        w.frame as i32,
        w.map_origin(),
        &w.terrain(),
        bw::on_the_lid(w),
    )?;
    Some(bw::stands(&l).add(w.map_origin()))
}

fn flat(a: V3, b: V3) -> f32 {
    f(sim::math::wide_flat_dist(a, b))
}

/// How far a point (m) is from a line of points (cm).
fn off_line(line: &[(i32, i32)], x: f32, z: f32) -> f32 {
    line.windows(2)
        .map(|w| {
            let g = |p: (i32, i32)| (p.0 as f32 / 100.0, p.1 as f32 / 100.0);
            let (a, b) = (g(w[0]), g(w[1]));
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (z - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
            (x - a.0 - dx * t).hypot(z - a.1 - dz * t)
        })
        .fold(f32::MAX, f32::min)
}

/// The rest of the ground the scene keeps off, at a point of the map: what
/// it breaks. `half` is half the body's length.
/// `run`: one of the run's, which stops at the reeds.
fn breaks(x: f32, z: f32, half: f32, run: bool) -> Option<&'static str> {
    // North of the camp's ground; the quarrel is south of it, on the bowl's
    // open middle.
    if x > -36.0 - half && z > 420.0 {
        return Some("the climb-out's");
    }
    if x < -325.0 {
        return Some("the mountain's foot");
    }
    if (-126.0..=-46.0).contains(&x) && (538.0..=584.0).contains(&z) {
        return Some("the ridge");
    }
    if way::legs().iter().any(|l| off_line(l, x, z) < 6.0 + half) {
        return Some("the way");
    }
    if (x + 27.0).hypot(z - 565.0) < 60.0 {
        return Some("the climb-out");
    }
    // Under any of its body, whichever way it stands.
    let open = (0..12).any(|k| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / 12.0).sin_cos();
        underfall::rent::open_to_sky((x + c * half) as i32, (z + s * half) as i32)
    });
    if open || (run && z < 500.0 && x > -118.0) {
        return Some("the rent");
    }
    if (x + 212.0).hypot(z - 540.0) < 25.0 {
        return Some("the bone guard");
    }
    None
}

fn half_of(kind: usize) -> f32 {
    f(bw::size_of(kind).0) / 2.0
}

/// **The score's own ground**: every tenth of a second of it, hunted and not,
/// the points and the walk along them on clear rock and off the other animals'
/// rings; its ends meet; and it never asks more than the animal's legs have.
#[test]
fn the_score_keeps_off_everything_and_within_their_legs() {
    let solids: Vec<_> = shelf::parts()
        .into_iter()
        .flat_map(|(_, p)| p.solids)
        // And whatever else stands up out of the lid.
        .chain(world((-141, 268), 0).terrain().solids().collect::<Vec<_>>())
        .filter(|s| f(s.max.y) > 190.2 && f(s.min.y) < 196.0)
        .collect();
    for p in &run::CAST {
        let half = half_of(p.kind);
        let quiet = Some(p.quiet).filter(|q| !q.is_empty());
        for score in [Some(p.score), quiet].into_iter().flatten() {
            let (first, last) = (score[0], score[score.len() - 1]);
            assert_eq!((first.0, last.0), (0, run::ROUND), "{}", p.name);
            assert_eq!((first.1, first.2), (last.1, last.2), "{}", p.name);
            assert_eq!(
                first, p.score[0],
                "{}: one takes over from the other",
                p.name
            );
            assert!(score.windows(2).all(|w| w[0].0 < w[1].0), "{}", p.name);
        }
        let top = f(bw::top_speed(p.kind));
        for w in p.score.windows(2).chain(p.quiet.windows(2)) {
            let d = ((w[1].1 - w[0].1) as f32).hypot((w[1].2 - w[0].2) as f32);
            let v = d / ((w[1].0 - w[0].0) as f32 / 10.0);
            assert!(v <= top, "{} is asked for {v:.1} of {top:.1} m/s", p.name);
        }
        for hunted in [true, false] {
            if !hunted && quiet.is_none() {
                continue;
            }
            for frame in (0..run::CYCLE).step_by(6) {
                let meant = run::at(p, frame, hunted);
                let walked = asleep(p.kind, frame, hunted).pos();
                for (x, z) in [meant, (walked.x, walked.z)] {
                    let (x, z) = (f(x), f(z));
                    if let Some(why) = breaks(x, z, half, p.spot == run::SPOT) {
                        panic!("{} at frame {frame} ({x:.1}, {z:.1}): {why}", p.name);
                    }
                    for s in &solids {
                        let near = |v: f32, a: Fx, b: Fx| (f(a) - v).max(v - f(b)).max(0.0);
                        let d = near(x, s.min.x, s.max.x).hypot(near(z, s.min.z, s.max.z));
                        assert!(
                            d > half,
                            "{} at ({x:.1}, {z:.1}): {d:.1} m of a rock",
                            p.name
                        );
                    }
                    for h in &fauna::HOMES {
                        let d = (x - h.x as f32).hypot(z - h.z as f32) - h.beat as f32;
                        assert!(
                            d > half + half_of(h.kind),
                            "{} at ({x:.1}, {z:.1}): {d:.1} m of {}'s ring",
                            p.name,
                            h.name
                        );
                    }
                }
            }
        }
    }
}

/// **Asleep they walk like animals**: a frame never moves one further than its
/// legs go nor turns it round, its legs go, the round ends as it begins, with
/// the hunter or without, and no two are ever in one another.
#[test]
fn asleep_they_walk_as_they_would_awake() {
    let two =
        |frame: i32, hunted: bool| KINDS.map(|k| asleep(k, frame, hunted || k == run::HUNTER));
    let pairs = [(0, 1), (0, 2), (1, 2), (3, 4)];
    let mut nearest = [f32::MAX; 4];
    for hunted in [true, false] {
        let mut was = two(run::CYCLE - 1, true);
        let mut strode = [0; 5];
        let seam = two(0, hunted);
        println!(
            "the seam: {:?}",
            [0, 1, 2, 3, 4].map(|i| flat(was[i].pos(), seam[i].pos()))
        );
        for frame in 0..run::CYCLE {
            let is = two(frame, hunted);
            for (i, (a, b)) in was.iter().zip(&is).enumerate() {
                if !hunted && KINDS[i] == run::HUNTER {
                    continue;
                }
                let most = if frame == 0 {
                    0.1
                } else {
                    f(bw::top_speed(KINDS[i])) / 60.0 + 0.01
                };
                let turned = (b.facing().raw() - a.facing().raw()) as i16 as f32 / 65536.0;
                let moved = flat(a.pos(), b.pos());
                assert!(moved < most, "U{} {moved} m at {frame}", KINDS[i]);
                assert!(
                    turned.abs() < 0.02,
                    "U{} turned {turned} at {frame}",
                    KINDS[i]
                );
                strode[i] += (moved > 0.01 && a.act_a != b.act_a) as i32;
                assert!(
                    frame == 0 || moved < 0.01 || a.act == 1 || b.act == 1,
                    "U{} slides at {frame}: {moved}",
                    KINDS[i]
                );
            }
            for (n, (i, j)) in pairs.into_iter().enumerate() {
                if hunted || (KINDS[j] != run::HUNTER && j != 4) {
                    nearest[n] = nearest[n].min(flat(is[i].pos(), is[j].pos()));
                }
            }
            was = is;
        }
        println!("hunted {hunted}: frames on their legs {strode:?}");
    }
    println!(
        "nearest runner-humpback, runner-hunter, humpback-hunter, charger-giant: {nearest:.1?}"
    );
    for (n, (i, j)) in pairs.into_iter().enumerate() {
        let both = half_of(KINDS[i]) + half_of(KINDS[j]);
        assert!(nearest[n] > both, "{:.1} of {both:.1}", nearest[n]);
    }
}

const KINDS: [usize; 5] = [
    run::RUNNER,
    run::HUMPBACK,
    run::HUNTER,
    run::CHARGER,
    run::GIANT,
];

/// The reeds: where the runner's score takes it.
fn reeds() -> V3 {
    let far = run::part(run::RUNNER).unwrap().score.iter();
    let at = far.max_by_key(|m| m.1).unwrap();
    V3::new(m(at.1), m(underfall::layout::SHELF_TOP), m(at.2))
}

/// **From the way the whole scene is there**, awake or asleep: a watcher
/// anywhere on it, or round the grazing, is shown each of them at its own
/// step of the round on every frame of it, to the bit (round the turn of the
/// cycle, to what no eye would catch), and none comes to him.
#[test]
fn from_the_way_the_cast_is_there_and_awake_is_as_asleep() {
    let way = (-325..=-130).step_by(15).map(|x| (x, 578));
    let round = [(-245, 566), (-300, 470), (-250, 440), (-215, 470)];
    for at in way.chain(round) {
        let mut w = world(at, 0);
        let here = V3::new(m(at.0), m(underfall::layout::SHELF_TOP), m(at.1));
        let (mut awake, mut together, mut near) = ([0; 5], 0, f32::MAX);
        for frame in 1..2 * run::CYCLE {
            watch(&mut w, at);
            for (i, k) in KINDS.into_iter().enumerate() {
                let p = shown(&w, k).unwrap();
                near = near.min(flat(p, here));
                let Some(slot) = w.bred.slot_of(k) else {
                    assert_eq!(p, asleep_on(&w.terrain(), k, frame, true).pos());
                    continue;
                };
                awake[i] += 1;
                let l = w.bred.live[slot];
                let r = asleep_on(&w.terrain(), k, frame, true);
                if frame >= run::CYCLE {
                    let far = flat(p, r.pos());
                    assert!(far < 0.25, "{at:?}: U{k} {far} m off at {frame}");
                    continue;
                }
                assert_eq!(p, r.pos(), "{at:?}: U{k} at {frame}");
                assert_eq!(
                    (l.facing, l.act, l.act_a, l.act_b, l.age),
                    (r.facing, r.act, r.act_a, r.act_b, r.age),
                    "{at:?}: U{k} at {frame}"
                );
            }
            together += KINDS[..3].iter().all(|&k| w.bred.slot_of(k).is_some()) as i32;
        }
        println!("{at:?}: frames awake {awake:?}, all three {together}, nearest {near:.1} m");
        assert!(near > f(m(fauna::CALM)), "{at:?}: the scene comes to him");
    }
}

/// **The runner, really stepped, gets to the reeds and the hunter does not.**
#[test]
fn the_runner_gets_to_the_reeds_and_the_hunter_gives_up() {
    let at = (-190, 578);
    let mut w = world(at, 0);
    let (mut runner, mut hunter, mut closest) = (f32::MAX, f32::MAX, f32::MAX);
    let mut before: Option<V3> = None;
    for _ in 0..run::CYCLE {
        watch(&mut w, at);
        let r = shown(&w, run::RUNNER);
        if let (Some(a), Some(b)) = (before, r) {
            // Stepped, never put: no frame moves it further than its legs.
            assert!(flat(a, b) * 60.0 < f(bw::top_speed(run::RUNNER)) + 0.1);
        }
        before = r;
        if let Some(r) = r {
            runner = runner.min(flat(r, reeds()));
            if let Some(h) = shown(&w, run::HUNTER) {
                closest = closest.min(flat(r, h));
            }
        }
        if let Some(h) = shown(&w, run::HUNTER) {
            hunter = hunter.min(flat(h, reeds()));
        }
    }
    println!("runner {runner:.1} m, hunter {hunter:.1} m from the reeds; {closest:.1} m apart");
    assert!(runner < 2.0, "the runner stops {runner} m short");
    assert!(hunter > 50.0, "the hunter comes within {hunter} m of them");
    assert!(
        closest < 14.0,
        "it was never near being caught: {closest} m"
    );
}

/// **An animal wakes where it has got to** on the frame it wakes on.
#[test]
fn each_wakes_at_its_point_of_the_score() {
    for frame in (0..run::CYCLE).step_by(300) {
        for k in KINDS {
            let p = point(k, frame);
            let at = ((f(p.x) as i32) + 25, f(p.z) as i32);
            let mut w = world(at, frame);
            assert_eq!(w.bred.slot_of(k), None);
            watch(&mut w, at);
            let to = is_at(&w, k).unwrap_or_else(|| panic!("U{k} asleep at {frame}, 25 m off"));
            assert!(
                flat(to, p) < 0.5,
                "U{k} woke {} m off at {frame}",
                flat(to, p)
            );
        }
    }
}

/// **A rollback agrees**: the same snapshot stepped twice, with another world
/// stepped in between so the derived halves are somebody else's, and with a
/// player coming up out of reach so that the cast wakes mid-scene.
#[test]
fn a_rollback_agrees() {
    let walk = |w: &mut World, k: i32| watch(w, (-245, 700 - k / 6));
    for from in [100, 2300, 4700] {
        let mut a = world((-245, 700), from);
        let (mut woke, mut early, mut late) = (0, None, None);
        for k in 0..1200 {
            if k == 200 {
                early = Some(a.clone());
            }
            if k == 900 {
                late = Some(a.clone());
            }
            let n = KINDS
                .iter()
                .filter(|&&k| a.bred.slot_of(k).is_some())
                .count();
            walk(&mut a, k);
            let m = KINDS
                .iter()
                .filter(|&&k| a.bred.slot_of(k).is_some())
                .count();
            woke += (m > n && k > 200) as i32;
        }
        assert!(woke > 0, "nobody woke after the snapshot");
        let mut other = world((-300, 520), from + 777);
        for (start, snap) in [(200, early.unwrap()), (900, late.unwrap())] {
            let mut b = snap;
            for k in start..1200 {
                watch(&mut other, (-300, 520));
                walk(&mut b, k);
            }
            assert_eq!(
                a.checksum(),
                b.checksum(),
                "from frame {from}, snapshot at {start}"
            );
            assert!(a.bred == b.bred);
        }
    }
}

/// **Joining in**: a fighter by the hunter has the hunter, off its score and
/// after him; gone, it goes back to the scene.
#[test]
fn a_fighter_by_the_hunter_has_it_and_it_goes_back_after() {
    let hold = |frame: i32| {
        let p = point(run::HUNTER, frame);
        (f(p.x) as i32 + 12, f(p.z) as i32)
    };
    // While it watches the runner go.
    let start = 210 * 6;
    let at = hold(start);
    let mut w = world(at, start);
    let mut hurt = false;
    for _ in 0..600 {
        w.players[0].health = 1000;
        w.advance([Input::default(), Input::default()]);
        hurt |= w.players[0].health < 1000;
    }
    assert!(
        hurt,
        "a fighter twelve metres from it for ten seconds is left be"
    );
    // Out of its senses, in sight of the scene, for as long as a round.
    // It walks there with him looking at it: it is not put.
    let mut on_score = 0;
    let mut was: Option<V3> = None;
    for _ in 0..run::CYCLE {
        stand(&mut w, (-245, 598));
        let to = was.unwrap_or(point(run::HUNTER, 0));
        let to = to.sub(w.players[0].pos.add(w.map_origin()));
        let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
        w.advance([Input::looking_at(0, yaw, 0), Input::default()]);
        let is = shown(&w, run::HUNTER).unwrap();
        if let Some(was) = was.replace(is) {
            let striking = w
                .bred
                .slot_of(run::HUNTER)
                .is_some_and(|s| w.bred.live[s].act == 3);
            let far = flat(was, is);
            assert!(striking || far < 0.15, "it jumped {far} at {}", w.frame);
        }
        let on = flat(is, point(run::HUNTER, w.frame as i32)) < 9.0;
        on_score = if on { on_score + 1 } else { 0 };
    }
    assert!(on_score > 600, "back on its score {on_score} frames");
}

/// **With the hunter dead nothing bolts**: the others graze to and fro.
#[test]
fn with_the_hunter_dead_the_others_graze() {
    let at = (-245, 575);
    // From before the round begins.
    let mut w = world(at, -1);
    w.bred.slain |= 1 << run::HUNTER;
    for frame in 0..run::CYCLE {
        watch(&mut w, at);
        assert_eq!(w.bred.slot_of(run::HUNTER), None);
        for k in [run::RUNNER, run::HUMPBACK] {
            let p = shown(&w, k).unwrap_or_else(|| panic!("U{k} gone at {frame}"));
            assert!(
                (-270.0..-215.0).contains(&f(p.x)),
                "U{k} left the grazing: {p:?}"
            );
        }
    }
}

/// **The hunter killed in the middle of a rush, nobody jumps**: the others
/// finish the round they are in, and do not begin another.
#[test]
fn killed_mid_rush_the_others_finish_the_round_and_then_graze() {
    let at = (-245, 575);
    let from = 150 * 6;
    let mut w = world(at, from);
    watch(&mut w, at);
    w.bred.slain |= 1 << run::HUNTER;
    let mut was = [run::RUNNER, run::HUMPBACK].map(|k| shown(&w, k).unwrap());
    let mut east = [f32::MIN; 2];
    for frame in from + 2..3 * run::CYCLE {
        watch(&mut w, at);
        for (i, k) in [run::RUNNER, run::HUMPBACK].into_iter().enumerate() {
            let p = shown(&w, k).unwrap();
            let far = flat(p, was[i]);
            assert!(far < 0.12, "U{k} jumped {far} at {frame}");
            was[i] = p;
            let round = (frame >= run::CYCLE) as usize;
            if i == 0 {
                east[round] = east[round].max(f(p.x));
            }
        }
    }
    println!("the runner's furthest east, that round and after: {east:?}");
    assert!(east[0] > -121.0 && east[1] < -215.0);
}

/// **One of the quarrel killed in the middle of a drive, the other does not
/// jump**: it finishes its round and then keeps to the north or south end of
/// the ground, driving nobody.
#[test]
fn one_of_the_quarrel_dead_the_other_goes_quiet() {
    for (dead, left) in [(run::CHARGER, run::GIANT), (run::GIANT, run::CHARGER)] {
        // East of its ground, near enough to wake it and not to turn it.
        let at = (15, 230);
        let from = 200 * 6;
        let mut w = world(at, from);
        watch(&mut w, at);
        w.bred.slain |= 1 << dead;
        let mut was = shown(&w, left).unwrap();
        let first = point(left, 0);
        let mut far = 0f32;
        for frame in from + 2..3 * run::CYCLE {
            watch(&mut w, at);
            let p = shown(&w, left).unwrap();
            assert!(flat(p, was) < 0.12, "U{left} jumped at {frame}");
            was = p;
            if frame > run::CYCLE {
                far = far.max(flat(p, first));
            }
        }
        println!("U{left} alone goes {far:.0} m from where it stood");
        assert!(far < 60.0);
    }
}

/// The scene costs no snapshot space. Each live animal carries its own
/// Reaver tally even away from the Shelf. Account for those bytes separately.
#[test]
fn the_pool_is_no_bigger() {
    println!(
        "Pool {} World {}",
        size_of::<bw::Pool>(),
        size_of::<World>()
    );
    assert_eq!(size_of::<sim::shadow::Tally>(), 4);
    let tallies = size_of::<[sim::shadow::Tally; bw::LIVE]>();
    assert_eq!(size_of::<bw::Pool>() - tallies, 976);
    assert!(size_of::<bw::Pool>() <= 1024);
}

/// Walk the way west on real input from the fork to the mountain's foot,
/// from a frame: how many frames it took, how many of them a hunter in its
/// rush was within 80 m with what it was after, and the nearest.
fn walk_from(frame: i32) -> (i32, i32, f32) {
    let mut w = world((-62, 573), frame);
    let (mut all, mut seen, mut nearest) = (0, 0, f32::MAX);
    for &(x, z) in &way::TO_MOUNTAIN[1..] {
        let mut stuck = 0;
        loop {
            let at = w.players[0].pos.add(w.map_origin());
            let d = V3::new(
                Fx::ratio(x, 100).sub(at.x),
                Fx::ZERO,
                Fx::ratio(z, 100).sub(at.z),
            );
            if f(sim::math::wide_flat_len(d)) < 2.0 || stuck > 3000 {
                break;
            }
            stuck += 1;
            all += 1;
            let yaw = (sim::math::atan2_turns(d.z, d.x).raw() & 0xFFFF) as u16;
            let hop = if stuck % 90 > 80 { Input::SPACE } else { 0 };
            w.players[0].health = 1000;
            w.advance([Input::looking_at(Input::W | hop, yaw, 0), Input::default()]);
            let t = (w.frame as i32).rem_euclid(run::CYCLE) / 6;
            let Some(h) = shown(&w, run::HUNTER) else {
                continue;
            };
            for (i, (from, long)) in run::RUSHES.into_iter().enumerate() {
                let prey = [run::RUNNER, run::HUMPBACK][i];
                let d = flat(h, at);
                if (from..from + long).contains(&t) && d <= 80.0 && shown(&w, prey).is_some() {
                    seen += 1;
                    nearest = nearest.min(d);
                }
            }
        }
    }
    (all, seen, nearest)
}

/// **A walker passes a rush, not a rest**: setting out along the way at any of
/// twenty moments of the round, at an unbroken walk.
#[test]
fn a_walker_on_the_way_passes_a_rush() {
    const STARTS: i32 = 20;
    let mut good = 0;
    for k in 0..STARTS {
        let (all, seen, nearest) = walk_from(k * run::CYCLE / STARTS);
        println!("set out at {k}/{STARTS}: {all} frames, {seen} of a rush, nearest {nearest:.0} m");
        good += (seen >= 180) as i32;
    }
    assert!(
        good >= 14,
        "only {good} of {STARTS} pass three seconds of a rush"
    );
}

/// **The ways over the plain to the sinkhole**, map centimetres, and at how
/// many of twenty moments of the round each shows three seconds of a drive:
/// from the mountain's thicket down the middle, and held to either side; from
/// the climb-out; and from the mountain's foot.
type Over = (&'static str, [(i32, i32); 5], i32);
const SOUTH: [Over; 5] = [
    (
        "the middle",
        [
            (-19000, 60000),
            // Follow the shoulder of the river bank toward the plain.
            // The old approach slid back down the north face.
            (-8500, 42000),
            (-5500, 25000),
            (-6000, 13000),
            (-9200, 5000),
        ],
        18,
    ),
    (
        "the west side",
        [
            (-19000, 60000),
            (-9200, 42000),
            (-8500, 25000),
            (-6500, 12000),
            (-9200, 5000),
        ],
        17,
    ),
    (
        "the east side",
        [
            (-19000, 60000),
            (-3000, 42000),
            (-1500, 25000),
            (-2000, 13000),
            (-3000, 9500),
        ],
        14,
    ),
    (
        "from the climb-out",
        [
            (-3800, 57200),
            (-4500, 45000),
            (-4000, 30000),
            (-4500, 19500),
            (-9000, 7000),
        ],
        18,
    ),
    (
        "from the mountain's foot",
        [
            (-28000, 56000),
            (-21500, 42000),
            (-16400, 31000),
            (-10000, 17000),
            (-9200, 5000),
        ],
        // Measured, not asked for: it passes 70 m and more from them, and a few
        // metres of land decide it. The west herd's ground is on this way.
        0,
    ),
];

/// What one crossing shows of the quarrel, in frames.
#[derive(Debug, Default, Clone, Copy)]
struct Shown {
    /// The whole walk.
    all: i32,
    /// Both of them on his screen, looking where he goes, the nearer within
    /// 80 m, in the open, one driving the other.
    drive: i32,
    /// The longest of those without a break.
    run: i32,
    /// The same with them standing at bay.
    bay: i32,
    nearest: f32,
    /// Both on his screen in a drive and neither nearer than 30 m.
    clear: i32,
    /// A drive with both of them within 50 m, where the small one still reads
    /// in the testers' picture.
    plain: i32,
    hurt: i32,
}

fn cross(line: &[(i32, i32)], frame: i32) -> Shown {
    let mut w = world((line[0].0 / 100, line[0].1 / 100), frame);
    let mut out = Shown {
        nearest: f32::MAX,
        ..Default::default()
    };
    let mut unbroken = 0;
    for &(x, z) in &line[1..] {
        for held in 1..3000 {
            let at = w.players[0].pos.add(w.map_origin());
            let to = V3::new(Fx::ratio(x, 100), at.y, Fx::ratio(z, 100)).sub(at);
            if f(sim::math::wide_flat_len(to)) < 2.0 {
                break;
            }
            assert!(held < 2999, "stuck at {at:?}");
            let yaw = (sim::math::atan2_turns(to.z, to.x).raw() & 0xFFFF) as u16;
            let hop = if held % 90 > 80 { Input::SPACE } else { 0 };
            out.hurt += 1000 - w.players[0].health;
            w.players[0].health = 1000;
            let look = Input::looking_at(Input::W | hop, yaw, 0);
            w.advance([look, Input::default()]);
            out.all += 1;
            let ground = w.terrain();
            let scene = sim::aim::Scene {
                stones: &[None; sim::stones::MAX_STONES],
                players: &w.players,
                effects: &w.effects,
                quarry: &w.monsters,
                critters: &w.critters,
                bred: sim::aim::BredView::NONE,
                arena: &ground,
            };
            let up = V3::new(Fx::ZERO, m(2), Fx::ZERO);
            let both = [run::CHARGER, run::GIANT].map(|k| shown(&w, k).unwrap());
            let on = both.iter().all(|p| {
                let p = p.sub(w.map_origin()).add(up);
                sim::aim::in_view(0, look, p, sim::tuning::SCREEN_HALF_VIEW, &scene)
            });
            let near = both.iter().map(|p| flat(*p, at)).fold(f32::MAX, f32::min);
            let t = (w.frame as i32).rem_euclid(run::CYCLE) / 6;
            // At it, and not drawn off by him.
            let at_it = |(p, k): (&V3, usize)| flat(*p, point(k, w.frame as i32)) < 3.0;
            let drive = both.iter().zip([run::CHARGER, run::GIANT]).all(at_it)
                && run::DRIVES
                    .iter()
                    .any(|&(from, long)| (from..from + long).contains(&t));
            if on && near <= 80.0 {
                out.nearest = out.nearest.min(near);
                if drive {
                    out.drive += 1;
                    out.clear += (near >= 30.0) as i32;
                    out.plain += both.iter().all(|p| flat(*p, at) <= 50.0) as i32;
                } else {
                    out.bay += 1;
                }
            }
            unbroken = if on && near <= 80.0 && drive {
                unbroken + 1
            } else {
                0
            };
            out.run = out.run.max(unbroken);
        }
    }
    out
}

/// **Whoever crosses the plain sees one animal drive another**: to the
/// sinkhole at a run, at any of twenty moments of the round. Down the middle
/// both of them are on his screen within eighty metres at every one.
#[test]
fn whoever_crosses_to_the_sinkhole_sees_the_quarrel() {
    const STARTS: i32 = 20;
    for (name, line, least) in &SOUTH {
        let (mut good, mut any, mut plain) = (0, 0, 0);
        for k in 0..STARTS {
            let s = cross(line, k * run::CYCLE / STARTS);
            println!("line {name}, {k}/{STARTS}: {s:?}");
            good += (s.run >= 180) as i32;
            any += (s.drive > 0) as i32;
            plain += (s.plain >= 120) as i32;
            if *name == "the middle" {
                assert!(s.run >= 90 && s.drive + s.bay >= 180, "{k}: {s:?}");
            }
        }
        println!(
            "{name}: {good} of {STARTS} see three seconds of a drive, {any} any of one, \
             {plain} two seconds with both within 50 m"
        );
        assert!(good >= *least, "{name}: only {good} of {STARTS}");
    }
}

/// What it costs: `cargo test --release -p sim --test shelf_run -- --ignored
/// --nocapture`. A frame with a watcher on the way, the scene awake, against
/// the same with its five slain (what the lid had there before it).
#[test]
#[ignore = "a measurement"]
fn what_it_costs() {
    let at = (-245, 578);
    for (what, slain) in [("without", true), ("the run", false)] {
        let mut start = world(at, 0);
        if slain {
            start.bred.slain = KINDS.iter().fold(0, |b, k| b | 1 << k);
        }
        // The least of seven goes at each frame: the machine is shared.
        let mut least = vec![u128::MAX; run::CYCLE as usize];
        for _ in 0..7 {
            let mut w = start.clone();
            for l in least.iter_mut() {
                stand(&mut w, at);
                let t = std::time::Instant::now();
                w.advance([Input::default(), Input::default()]);
                *l = (*l).min(t.elapsed().as_nanos());
            }
        }
        let mean = least.iter().sum::<u128>() / least.len() as u128;
        let worst = least[1..].iter().max().unwrap();
        println!(
            "{what}: mean {mean} ns, worst {worst} ns, first {} ns",
            least[0]
        );
    }
}

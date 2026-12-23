//! **The run** (`sim::shelf::open::run`, `docs/world/creatures/the-run.md`):
//! a hunter and its two quarry on the lid, on a score the frame number reads.
//! Its score keeps off what it must, its animals are really stepped to it,
//! they wake at their points of it, and a rollback agrees.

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

fn point(kind: usize, frame: i32) -> V3 {
    let (x, z) = run::at(run::part(kind).unwrap(), frame, true);
    V3::new(x, m(underfall::layout::SHELF_TOP), z)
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
fn breaks(x: f32, z: f32, half: f32) -> Option<&'static str> {
    if x > -36.0 - half {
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
    if underfall::rent::open_to_sky(x as i32, z as i32) || (z < 500.0 && x > -118.0) {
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
/// on clear rock; its ends meet; and it never asks more than the animal's
/// legs have.
#[test]
fn the_score_keeps_off_everything_and_within_their_legs() {
    let solids: Vec<_> = shelf::parts()
        .into_iter()
        .flat_map(|(_, p)| p.solids)
        .filter(|s| f(s.max.y) > 190.2)
        .collect();
    for p in &run::CAST {
        let half = half_of(p.kind);
        let (first, last) = (p.score[0], p.score[p.score.len() - 1]);
        assert_eq!((first.0, last.0), (0, run::ROUND), "{}", p.name);
        assert_eq!((first.1, first.2), (last.1, last.2), "{}", p.name);
        assert!(p.score.windows(2).all(|w| w[0].0 < w[1].0), "{}", p.name);
        let top = f(bw::top_speed(p.kind));
        for w in p.score.windows(2) {
            let d = ((w[1].1 - w[0].1) as f32).hypot((w[1].2 - w[0].2) as f32);
            let v = d / ((w[1].0 - w[0].0) as f32 / 10.0);
            assert!(v <= top, "{} is asked for {v:.1} of {top:.1} m/s", p.name);
        }
        for hunted in [true, false] {
            for frame in (0..run::CYCLE).step_by(6) {
                let (x, z) = run::at(p, frame, hunted);
                let (x, z) = (f(x), f(z));
                if let Some(why) = breaks(x, z, half) {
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
            }
        }
    }
}

const KINDS: [usize; 3] = [run::RUNNER, run::GRAZER, run::HUNTER];

/// The reeds: where the runner's score takes it.
fn reeds() -> V3 {
    let far = run::part(run::RUNNER).unwrap().score.iter();
    let at = far.max_by_key(|m| m.1).unwrap();
    V3::new(m(at.1), m(underfall::layout::SHELF_TOP), m(at.2))
}

/// What a watcher standing still has awake through a whole round: the share
/// of it (runner, grazer, hunter), the furthest any was from its point, how
/// near one came, and the frames of the rushes a player in them was asleep.
fn round_from(at: (i32, i32)) -> ([f32; 3], f32, f32, i32) {
    let mut w = world(at, 0);
    let here = V3::new(m(at.0), m(underfall::layout::SHELF_TOP), m(at.1));
    let (mut awake, mut lag, mut near, mut missed) = ([0.0; 3], 0f32, f32::MAX, 0);
    for frame in 0..run::CYCLE {
        watch(&mut w, at);
        let is = KINDS.map(|k| is_at(&w, k));
        for (i, p) in is.iter().enumerate() {
            let Some(p) = *p else { continue };
            awake[i] += 1.0 / run::CYCLE as f32;
            lag = lag.max(flat(p, point(KINDS[i], frame)));
            near = near.min(flat(p, here));
            assert_eq!(f(p.y), 190.0, "off the lid");
        }
        // The first rush, until the runner is well away: all three. The
        // second: the hunter and the one it is after.
        let t = frame / 6;
        let second = run::RUSHES[1];
        if (t < 120 && is.contains(&None))
            || ((second.0..second.0 + second.1).contains(&t)
                && (is[1].is_none() || is[2].is_none()))
        {
            missed += 1;
        }
    }
    (awake, lag, near, missed)
}

/// **From the way the cast is awake together**, abreast of the scene and from
/// any side of it, through both rushes, each of them near its point.
#[test]
fn from_the_way_the_cast_is_awake_together() {
    let way = (-325..=-130).step_by(15).map(|x| (x, 578));
    let round = [(-245, 560), (-300, 470), (-250, 440), (-215, 470)];
    for at in way.chain(round) {
        let (awake, lag, near, missed) = round_from(at);
        println!("{at:?}: awake {awake:.2?} lag {lag:.1} nearest {near:.1} missed {missed}");
        if at.1 != 578 || (-295..=-190).contains(&at.0) {
            assert_eq!(missed, 0, "{at:?}: one of a rush was asleep in it");
        }
        assert!(near > f(m(fauna::CALM)), "{at:?}: the scene comes to him");
        assert!(lag < 10.0, "{at:?}: {lag} m off the score");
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
        let r = is_at(&w, run::RUNNER);
        if let (Some(a), Some(b)) = (before, r) {
            // Stepped, never put: no frame moves it further than its legs.
            assert!(flat(a, b) * 60.0 < f(bw::top_speed(run::RUNNER)) + 0.1);
        }
        before = r;
        if let Some(r) = r {
            runner = runner.min(flat(r, reeds()));
            if let Some(h) = is_at(&w, run::HUNTER) {
                closest = closest.min(flat(r, h));
            }
        }
        if let Some(h) = is_at(&w, run::HUNTER) {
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

/// **An animal wakes at its score's point** for the frame it wakes on, and
/// facing the way it is going.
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
    let walk = |w: &mut World, k: i32| watch(w, (-245, 700 - k / 8));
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
    let mut on_score = 0;
    for _ in 0..run::CYCLE {
        watch(&mut w, (-245, 598));
        let frame = w.frame as i32 - 1;
        let on = is_at(&w, run::HUNTER).is_some_and(|p| flat(p, point(run::HUNTER, frame)) < 9.0);
        on_score = if on { on_score + 1 } else { 0 };
    }
    assert!(on_score > 600, "back on its score {on_score} frames");
}

/// **With the hunter dead nothing bolts**: the others graze to and fro.
#[test]
fn with_the_hunter_dead_the_others_graze() {
    let at = (-245, 575);
    let mut w = world(at, 0);
    w.bred.slain |= 1 << run::HUNTER;
    for frame in 0..run::CYCLE {
        watch(&mut w, at);
        assert_eq!(w.bred.slot_of(run::HUNTER), None);
        for k in [run::RUNNER, run::GRAZER] {
            let p = is_at(&w, k).unwrap_or_else(|| panic!("U{k} asleep at {frame}"));
            assert!(
                (-270.0..-215.0).contains(&f(p.x)),
                "U{k} left the grazing: {p:?}"
            );
        }
    }
}

/// Nothing of the scene is in the snapshot: the pool is the four records and
/// the two sets of bits it was before there was one.
#[test]
fn the_pool_is_no_bigger() {
    println!(
        "Pool {} World {}",
        size_of::<bw::Pool>(),
        size_of::<World>()
    );
    assert_eq!(size_of::<bw::Pool>(), 496);
}

/// Walk the way west on real input from the fork to the mountain's foot,
/// from a frame: how many frames it took, how many of them a hunter in its
/// rush was within 80 m and awake with what it was after, and the nearest.
/// **None of the cast comes or goes in front of him**: one that wakes or
/// rests does it seventy metres off or more.
fn walk_from(frame: i32) -> (i32, i32, f32) {
    let mut w = world((-62, 573), frame);
    let (mut all, mut seen, mut nearest) = (0, 0, f32::MAX);
    let mut was = KINDS.map(|k| is_at(&w, k));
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
            let is = KINDS.map(|k| is_at(&w, k));
            for (a, b) in was.into_iter().zip(is) {
                if let (Some(p), None) | (None, Some(p)) = (a, b) {
                    let d = flat(p, at);
                    assert!(
                        d > 70.0,
                        "one came or went {d:.0} m off, set out at {frame}"
                    );
                }
            }
            was = is;
            let t = (w.frame as i32).rem_euclid(run::CYCLE) / 6;
            let Some(h) = is_at(&w, run::HUNTER) else {
                continue;
            };
            for (i, (from, long)) in run::RUSHES.into_iter().enumerate() {
                let prey = [run::RUNNER, run::GRAZER][i];
                let d = flat(h, at);
                if (from..from + long).contains(&t) && d <= 80.0 && is_at(&w, prey).is_some() {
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

/// What it costs: `cargo test --release -p sim --test shelf_run -- --ignored
/// --nocapture`. A frame with a watcher on the way, the scene awake, against
/// the same with its three slain (what the lid had there before it).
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

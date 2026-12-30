//! **The way up the near trunk** (`sim::underfall::root`,
//! `docs/world/trunk25`): up the long root over its cleft, a burl, two
//! shelves, out along the low limb, on to the hanging end of the crown limb,
//! in and up it, and out its fork. Walked by the Novice and every one of
//! [`MOVERS`].

use sim::arena::Solid;
use sim::class::MOVERS;
use sim::underfall::root::{self, LIMBS, RESTS, ROOTS, Root};
use sim::{Class, Fx, Input, V3, World, valley};

/// Who climbs: the Novice, and every mover.
fn bodies() -> Vec<(Class, bool)> {
    let mut out = vec![(Class::Champion, true)];
    out.extend(MOVERS.iter().map(|&c| (c, false)));
    out
}

fn name((class, recruit): (Class, bool)) -> &'static str {
    if recruit {
        Class::Recruit.name()
    } else {
        class.name()
    }
}

fn world((class, recruit): (Class, bool)) -> World {
    let mut w = World::arrive(
        [class, Class::Champion],
        valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    if recruit {
        w.recruited(0);
    }
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// A map point at a height (centimetres), in the world's frame.
fn wp(w: &World, p: (i32, i32), y: i32) -> V3 {
    V3::new(cm(p.0), cm(y), cm(p.1)).sub(w.map_origin())
}

fn flat(a: V3, b: V3) -> Fx {
    sim::math::wide_flat_len(V3::new(b.x.sub(a.x), Fx::ZERO, b.z.sub(a.z)))
}

fn yaw(from: V3, to: V3) -> u16 {
    sim::math::atan2_turns(to.z.sub(from.z), to.x.sub(from.x)).raw() as u16
}

fn stand(w: &mut World, at: V3) {
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
    p.ledge = sim::state::Ledge::NONE;
}

fn step(w: &mut World, bits: u16, aim: u16) {
    w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
}

/// A stretch run without a jump: `(x, z, top, half)` about every half
/// metre, in the order it is climbed.
struct Run {
    name: &'static str,
    at: Vec<(i32, i32, i32, i32)>,
}

fn gap(a: (i32, i32), b: (i32, i32)) -> i64 {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    ((dx * dx + dz * dz) as u64).isqrt() as i64
}

/// The long root's two stretches: from the water to the cleft, and from the
/// cleft to the burl.
fn root_runs() -> [Run; 2] {
    let r = &ROOTS[0];
    let (from, to, _) = r.cleft;
    let burl = &RESTS[0];
    let at = |s: i32| {
        let n = root::root_at(r, s);
        (n.x, n.z, n.crest, n.half)
    };
    let len = root::root_length(r);
    let head = (0..from)
        .step_by(50)
        .find(|&s| gap((at(s).0, at(s).1), (burl.x, burl.z)) < burl.radius as i64 - 100)
        .map_or(0, |_| {
            (0..from)
                .rev()
                .step_by(50)
                .find(|&s| gap((at(s).0, at(s).1), (burl.x, burl.z)) < burl.radius as i64 - 100)
                .unwrap_or(0)
        });
    let down = |a: i32, b: i32| (b..=a).rev().step_by(50).map(at).collect();
    [
        Run {
            name: "long root, foot",
            // The tip is under the lake: walked from where it is dry.
            at: down(len - 500, to),
        },
        Run {
            name: "long root, head",
            at: down(from, head),
        },
    ]
}

/// How far along a limb comes nearest a place.
fn nearest(k: usize, near: (i32, i32)) -> i32 {
    let l = &LIMBS[k];
    (0..=root::limb_length(l))
        .step_by(50)
        .min_by_key(|&s| {
            let n = root::limb_at(l, s);
            gap((n.x, n.z), near)
        })
        .unwrap_or(0)
}

/// A stretch of a limb, from and to how far along it.
fn limb_run(k: usize, from: i32, to: i32) -> Run {
    let l = &LIMBS[k];
    let at = |s: i32| {
        let n = root::limb_at(l, s);
        (n.x, n.z, n.top, n.half)
    };
    let at = if from <= to {
        (from..=to).step_by(50).map(at).collect()
    } else {
        (to..=from).rev().step_by(50).map(at).collect()
    };
    Run { name: l.name, at }
}

/// How far along a root its place nearest a point is.
fn along(r: &Root, near: (i32, i32)) -> i32 {
    (0..=root::root_length(r))
        .step_by(10)
        .min_by_key(|&s| {
            let n = root::root_at(r, s);
            gap((n.x, n.z), near)
        })
        .unwrap_or(0)
}

/// Where the arched root comes down on to the forked root.
fn bend() -> (i32, i32) {
    let n = ROOTS[2].nodes[3];
    (n.x, n.z)
}

fn root_stretch(name: &'static str, r: &Root, from: i32, to: i32) -> Run {
    let at = (to..=from)
        .rev()
        .step_by(50)
        .map(|s| {
            let n = root::root_at(r, s);
            (n.x, n.z, n.crest, n.half)
        })
        .collect();
    Run { name, at }
}

/// The forked root from where it is dry to its bend.
fn stair_run() -> Run {
    let r = &ROOTS[2];
    let len = root::root_length(r);
    root_stretch("forked root", r, len - 300, along(r, bend()))
}

/// Its fork from where it is dry to the same place.
fn fork_run() -> Run {
    let r = &ROOTS[3];
    let len = root::root_length(r);
    root_stretch("its fork", r, len - 300, 0)
}

/// A toe from where it is dry up to the root it grows from, short of the
/// last metres, which are inside that root.
fn toe_run(k: usize) -> Run {
    let r = &ROOTS[k];
    root_stretch("a toe", r, root::root_length(r) - 100, 250)
}

/// The arched root, from the bend up into the burl.
fn arch_run() -> Run {
    let burl = &RESTS[0];
    let from = nearest(3, bend());
    // To a little inside the burl's rim.
    let to = (0..=from)
        .rev()
        .step_by(50)
        .find(|&s| {
            let n = root::limb_at(&LIMBS[3], s);
            gap((n.x, n.z), (burl.x, burl.z)) < burl.radius as i64 - 100
        })
        .unwrap_or(0);
    limb_run(3, from, to)
}

/// Where the crown limb lies across the low one: how far along each.
fn crossing() -> (i32, i32) {
    let c = &LIMBS[1];
    let on = c.nodes[c.nodes.len() - 2];
    (nearest(0, (on.x, on.z)), nearest(1, (on.x, on.z)))
}

/// The five runs in the order they are climbed: two of the long root, the low
/// limb out to where the crown limb lies across it, the crown limb in and up,
/// and its fork out to its end.
/// Where the jump off the last shelf comes down on the low limb.
const LANDS: (i32, i32) = (23730, 32950);

fn runs() -> Vec<Run> {
    let [a, b] = root_runs();
    let (low, crown) = crossing();
    let fork = &LIMBS[2];
    vec![
        a,
        b,
        // To where the crown limb, coming down across it, is in the way.
        limb_run(0, nearest(0, LANDS), low - 600),
        limb_run(1, crown, nearest(1, (fork.nodes[0].x, fork.nodes[0].z))),
        limb_run(2, 0, root::limb_length(fork)),
        // The other way on to the burl, from the forked root's end: its
        // stair, the arched root straight on, and its fork from the north.
        stair_run(),
        arch_run(),
        fork_run(),
        // The toe in the hollow, up out of the water to the fork.
        toe_run(11),
    ]
}

/// A point `i` of a run, `k` thousandths of its half width to one side.
fn beside(r: &Run, i: usize, k: i32) -> ((i32, i32), i32) {
    let (x, z, top, half) = r.at[i];
    let a = r.at[i.saturating_sub(2)];
    let b = r.at[(i + 2).min(r.at.len() - 1)];
    let (dx, dz) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
    let l = gap((a.0, a.1), (b.0, b.1)).max(1);
    let out = half as i64 * k as i64 / 1000;
    ((x - (dz * out / l) as i32, z + (dx * out / l) as i32), top)
}

/// What a body did along a run.
#[derive(Debug, Default)]
struct Ran {
    frames: u32,
    grounded: u32,
    /// Metres travelled over the flat.
    went: f32,
    done: bool,
    /// Fell off it.
    fell: bool,
    hung: u32,
    /// Longest stretch with next to no headway, frames.
    stuck: u32,
    hurt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum With {
    Walk,
    Dodge,
    Jump,
}

/// Run a run from 1.5 m inside one end to 1.5 m inside the other, `W` held
/// toward a point 2.5 m ahead.
fn run(who: (Class, bool), r: &Run, up: bool, k: i32, with: With) -> Ran {
    let mut w = world(who);
    let len = r.at.len() as i32;
    let (start, end) = if up { (2, len - 3) } else { (len - 3, 2) };
    let spot = |i: i32| beside(r, i.clamp(0, len - 1) as usize, k);
    let (p, top) = spot(start);
    let at = wp(&w, p, top + 5);
    stand(&mut w, at);
    for _ in 0..10 {
        step(&mut w, 0, 0);
    }
    let full = w.players[0].health;
    let mut s = start;
    let mut out = Ran::default();
    let mut still = 0;
    for frame in 0..1800 {
        // How far along: the nearest point of the run, looking on only.
        let here = w.players[0].pos;
        let dir = if up { 1 } else { -1 };
        let best = (0..8)
            .map(|i| (s + dir * i).clamp(0, len - 1))
            .min_by_key(|&t| flat(here, wp(&w, spot(t).0, 0)).raw())
            .unwrap_or(s);
        s = best;
        if (up && s >= end) || (!up && s <= end) {
            out.done = true;
            break;
        }
        let ahead = (s + dir * 5).clamp(0, len - 1);
        let to = wp(&w, spot(ahead).0, 0);
        let extra = match with {
            With::Walk => 0,
            With::Dodge if frame % 90 == 20 => Input::SHIFT,
            With::Jump if frame % 80 >= 20 && frame % 80 < 30 => Input::SPACE,
            _ => 0,
        };
        let aim = yaw(w.players[0].pos, to);
        step(&mut w, Input::W | extra, aim);
        let pl = &w.players[0];
        out.frames += 1;
        out.grounded += pl.grounded as u32;
        let d = f(flat(here, pl.pos));
        out.went += d;
        if d < 0.03 {
            if std::env::var_os("ROOT_TRACE").is_some() && still == 8 {
                let at = pl.pos.add(w.map_origin());
                eprintln!(
                    "  {} {} up={up} k={k} still at ({:.1}, {:.2}, {:.1}) s {s}",
                    name(who),
                    r.name,
                    f(at.x),
                    f(at.y),
                    f(at.z)
                );
            }
            still += 1;
            out.stuck = out.stuck.max(still);
        } else {
            still = 0;
        }
        out.hung += pl.ledge.is_some() as u32;
        out.hurt |= pl.health < full;
        let (_, under) = spot(s);
        if pl.pos.y.raw() < wp(&w, (0, 0), under - 150).y.raw() {
            out.fell = true;
            break;
        }
    }
    out
}

/// Metres a second, walking the Lip from the spawn.
fn on_the_flat(who: (Class, bool)) -> f32 {
    let mut w = world(who);
    for _ in 0..30 {
        step(&mut w, 0, 0);
    }
    let aim = 0;
    for _ in 0..20 {
        step(&mut w, Input::W, aim);
    }
    let a = w.players[0].pos;
    for _ in 0..60 {
        step(&mut w, Input::W, aim);
    }
    f(flat(a, w.players[0].pos))
}

#[test]
fn a_walking_body_runs_every_run_up_and_down_without_a_snag() {
    let mut bad = Vec::new();
    for who in bodies() {
        let flat_speed = on_the_flat(who);
        for r in runs().iter() {
            for up in [true, false] {
                for k in [0, -700, 700] {
                    let got = run(who, r, up, k, With::Walk);
                    let speed = got.went / (got.frames.max(1) as f32 / 60.0);
                    let share = got.grounded * 100 / got.frames.max(1);
                    println!(
                        "{} | {} | {} | {k:+} | {speed:.2} of {flat_speed:.2} m/s | grounded {share}% | stuck {} hung {}",
                        name(who),
                        r.name,
                        if up { "up" } else { "down" },
                        got.stuck,
                        got.hung
                    );
                    if !got.done
                        || got.fell
                        || got.hurt
                        || got.hung > 0
                        || got.stuck > 6
                        || speed < flat_speed * 0.9
                    {
                        bad.push(format!("{} {} up={up} k={k}: {got:?}", name(who), r.name));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A dodge or a hop on the way may carry a body off an edge: asked is that
/// none snags, hangs or is hurt.
#[test]
fn a_dodge_or_a_jump_on_the_way_catches_on_nothing() {
    let mut bad = Vec::new();
    for who in bodies() {
        for with in [With::Dodge, With::Jump] {
            let mut fell = 0;
            for r in runs().iter() {
                for up in [true, false] {
                    let got = run(who, r, up, 0, with);
                    fell += got.fell as u32;
                    if got.hurt || got.stuck > 30 || (!got.done && !got.fell) {
                        bad.push(format!(
                            "{} {} {with:?} up={up}: {got:?}",
                            name(who),
                            r.name
                        ));
                    }
                }
            }
            println!("{} {with:?}: off the edge on {fell} of 10", name(who));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The points a climb steers by, in order: map `(x, z)` and height.
fn way() -> Vec<((i32, i32), i32)> {
    let mut out = Vec::new();
    let runs = runs();
    let along = |r: &Run, out: &mut Vec<((i32, i32), i32)>| {
        // Every third metre, the last a little short of the end, so that the
        // edge is what is met first.
        for p in r.at.iter().skip(2).step_by(6) {
            out.push(((p.0, p.1), p.2));
        }
        let p = r.at[r.at.len() - 3];
        out.push(((p.0, p.1), p.2));
    };
    let rest = |i: usize| ((RESTS[i].x, RESTS[i].z), RESTS[i].top);
    along(&runs[0], &mut out);
    along(&runs[1], &mut out);
    out.extend((0..RESTS.len()).map(rest));
    along(&runs[2], &mut out);
    along(&runs[3], &mut out);
    along(&runs[4], &mut out);
    out
}

/// From the water off the root's foot to the end of the fork, by one
/// scripted pair of hands: walk at the next point, and jump where the floor
/// ahead falls away; a rim caught is climbed. The frames it took.
fn climb(who: (Class, bool)) -> Result<u32, String> {
    drive(who, off_the_foot(), way(), false)
}

/// Where a swimmer is let go off the end of a root: along its last stretch,
/// five metres out.
fn off_the_end(k: usize) -> (i32, i32) {
    let r = &ROOTS[k];
    let tip = r.nodes[r.nodes.len() - 1];
    let n = root::root_at(r, root::root_length(r) - 500);
    (tip.x + (tip.x - n.x), tip.z + (tip.z - n.z))
}

/// The steering points from a root's end to pod B: on to the burl (`from` 0
/// the long root, 1 the forked root, 2 its fork), the shelves, the low limb,
/// over the crown limb's hanging end, and out to the low limb's tip.
fn way_to_pod(from: usize) -> Vec<((i32, i32), i32)> {
    let runs = runs();
    let mut out = Vec::new();
    let along = |r: &Run, out: &mut Vec<((i32, i32), i32)>| {
        for p in r.at.iter().skip(2).step_by(6) {
            out.push(((p.0, p.1), p.2));
        }
        let p = r.at[r.at.len() - 3];
        out.push(((p.0, p.1), p.2));
    };
    match from {
        0 => {
            along(&runs[0], &mut out);
            along(&runs[1], &mut out);
        }
        k => {
            along(&runs[if k == 1 { 5 } else { 7 }], &mut out);
            along(&runs[6], &mut out);
        }
    }
    out.extend(RESTS.iter().map(|r| ((r.x, r.z), r.top)));
    along(&runs[2], &mut out);
    let (low, crown) = crossing();
    let on = root::limb_at(&LIMBS[1], crown);
    out.push(((on.x, on.z), on.top));
    let len = root::limb_length(&LIMBS[0]);
    for s in [low + 500, len - 300] {
        let n = root::limb_at(&LIMBS[0], s);
        out.push(((n.x, n.z), n.top));
    }
    out
}

/// The worst health lost, and the frames to have pod B in the hands.
fn drive(
    who: (Class, bool),
    from: (i32, i32),
    way: Vec<((i32, i32), i32)>,
    pod: bool,
) -> Result<u32, String> {
    let mut w = world(who);
    let start = wp(&w, from, -130);
    stand(&mut w, start);
    w.players[0].grounded = false;
    for _ in 0..30 {
        step(&mut w, 0, 0);
    }
    let full = w.players[0].health;
    let mut next = 0;
    let mut jumping = 0u32;
    for frame in 0..60 * 120 {
        let (p, top) = way[next];
        let to = wp(&w, p, top);
        let pl = &w.players[0];
        let (pos, grounded) = (pl.pos, pl.grounded);
        if flat(pos, to).raw() < cm(120).raw() && pos.y.raw() > to.y.sub(cm(120)).raw() && grounded
        {
            next += 1;
            jumping = 0;
            if next == way.len() && pod {
                return take_the_pod(&mut w, who, frame).map_err(|e| format!("at the pod: {e}"));
            }
            if next == way.len() {
                return Ok(frame);
            }
            continue;
        }
        let (bits, aim) = if pl.ledge.is_some() {
            let n = pl.ledge.edge.normal;
            (
                Input::W,
                sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16,
            )
        } else {
            let d = sim::math::wide_normalized(V3::new(to.x.sub(pos.x), Fx::ZERO, to.z.sub(pos.z)));
            let ahead = pos.add(d.scale(cm(20)));
            let drop = w
                .terrain()
                .ground_under(ahead.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)))
                .raw()
                < pos.y.sub(cm(60)).raw();
            let up = to.y.sub(pos.y).raw() > cm(220).raw() && flat(pos, to).raw() < cm(800).raw();
            if grounded && (drop || up) && jumping == 0 {
                if std::env::var_os("ROOT_TRACE").is_some() {
                    let at = pos.add(w.map_origin());
                    eprintln!(
                        "  {} jumps at ({:.1}, {:.2}, {:.1}) for point {next}",
                        name(who),
                        f(at.x),
                        f(at.y),
                        f(at.z)
                    );
                }
                jumping = 1;
            } else if jumping > 0 {
                jumping += 1;
                if grounded && jumping > 12 {
                    jumping = 0;
                }
            }
            let held = if jumping > 0 && jumping < 60 {
                Input::SPACE
            } else {
                0
            };
            let there = flat(pos, to).raw() < cm(30).raw();
            (if there { held } else { Input::W | held }, yaw(pos, to))
        };
        step(&mut w, bits, aim);
        let pl = &w.players[0];
        if pl.health < full {
            return Err(format!("hurt on the way to point {next}"));
        }
        if next > 3 && pl.pos.y.raw() < cm(-50).sub(w.map_origin().y).raw() {
            return Err(format!(
                "in the water on the way to point {next} of {}: {p:?} at {top}",
                way.len()
            ));
        }
    }
    let pl = &w.players[0];
    let at = pl.pos.add(w.map_origin());
    let (p, top) = way[next];
    Err(format!(
        "never got past point {next} of {} ({p:?} at {top}); stood at ({:.1}, {:.1}, {:.1})",
        way.len(),
        f(at.x),
        f(at.y),
        f(at.z)
    ))
}

/// Run on at pod B and jump with space held till it is in the hands.
fn take_the_pod(w: &mut World, who: (Class, bool), since: u32) -> Result<u32, String> {
    let (x, y, z) = sim::glide::PODS[1];
    let pod = wp(w, (x, z), y);
    for frame in 0..180 {
        let here = w.players[0].pos;
        let aim = yaw(here, pod);
        // Jumped from where every body takes it: 4.5 m short of the pod is
        // inside each one's stretch of the limb (`docs/world/trunk25`).
        // The Dual mage's stretch is further back.
        let from_here = if who.0 == Class::DualMage { 800 } else { 450 };
        let near = flat(here, pod).raw() <= cm(from_here).raw();
        let jump = if near { Input::SPACE } else { 0 };
        step(w, Input::W | jump, aim);
        if w.players[0].glide > 0 {
            if who.1 {
                fly_to_the_fall(w);
            }
            return Ok(since + frame);
        }
    }
    let at = w.players[0].pos.add(w.map_origin());
    Err(format!(
        "missed, at ({:.1}, {:.1}, {:.1})",
        f(at.x),
        f(at.y),
        f(at.z)
    ))
}

/// From a running jump off the limb, steer the Recruit to the foot of
/// the climb. A pod that merely floats over the old shore is no reward.
fn fly_to_the_fall(w: &mut World) {
    let (x, _, z) = sim::glide::PODS[2];
    let pad = sim::underfall::course::EAST_PAD;
    assert!((55 * pad.1..=65 * pad.1).contains(&(100 * z)));
    let goal = wp(w, pad, 0);
    let launched = w.players[0].pos;
    let health = w.players[0].health;
    let mut nearest = flat(launched, goal);
    for _ in 0..900 {
        let pos = w.players[0].pos;
        nearest = nearest.min(flat(pos, goal));
        if w.players[0].glide == 0 {
            break;
        }
        step(w, 0, yaw(pos, goal));
    }
    let at = w.players[0].pos.add(w.map_origin());
    println!(
        "from the root at x {}, flew {:.1} m to ({:.1}, {:.1}, {:.1}), within {:.1} m of the climb",
        x / 100,
        f(flat(launched, w.players[0].pos)),
        f(at.x),
        f(at.y),
        f(at.z),
        f(nearest)
    );
    assert!(nearest < cm(1700), "fell short by {:.1} m", f(nearest));
    assert!(w.players[0].grounded);
    assert_eq!(w.players[0].health, health);
}

#[test]
fn every_body_gets_from_either_roots_end_to_a_pod() {
    let mut bad = Vec::new();
    for who in bodies() {
        for (from, k) in [(0, 0), (1, 2), (2, 3)] {
            match drive(who, off_the_end(k), way_to_pod(from), true) {
                Ok(frames) => println!(
                    "{} from {}: {:.1} s",
                    name(who),
                    ROOTS[k].name,
                    frames as f32 / 60.0
                ),
                Err(e) => bad.push(format!("{} from {}: {e}", name(who), ROOTS[k].name)),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **No turn on the way over 55 degrees, and the next stand in front**: the
/// places stood on from each root's end to pod B.
#[test]
fn no_turn_on_the_way_to_a_pod_is_sharp() {
    let rest = |r: &sim::underfall::root::Rest| (r.x, r.z);
    let node = |k: usize, i: usize| (ROOTS[k].nodes[i].x, ROOTS[k].nodes[i].z);
    let limb = |k: usize, s: i32| {
        let n = root::limb_at(&LIMBS[k], s);
        (n.x, n.z)
    };
    let burl = rest(&RESTS[0]);
    // On to the low limb at the run's start, out along it, and to the pod.
    let (low, _) = crossing();
    let lands = nearest(0, LANDS);
    let mut rest_of_way: Vec<(i32, i32)> = RESTS[1..].iter().map(rest).collect();
    rest_of_way.extend([lands, lands + 500, lands + 1500, lands + 2500, low].map(|s| limb(0, s)));
    rest_of_way.push(limb(0, root::limb_length(&LIMBS[0])));
    let (x, _, z) = sim::glide::PODS[1];
    rest_of_way.push((x, z));
    let ways = [
        vec![node(0, 12), node(0, 10), node(0, 7), node(0, 4), burl],
        vec![node(2, 4), bend(), limb(3, nearest(3, bend()) - 1500), burl],
        vec![
            node(3, 2),
            node(3, 1),
            bend(),
            limb(3, nearest(3, bend()) - 1500),
            burl,
        ],
    ];
    let mut bad = Vec::new();
    for mut way in ways {
        way.extend(rest_of_way.iter().copied());
        let heading: Vec<f32> = way
            .windows(2)
            .map(|p| {
                ((p[1].1 - p[0].1) as f32)
                    .atan2((p[1].0 - p[0].0) as f32)
                    .to_degrees()
            })
            .collect();
        for (i, p) in heading.windows(2).enumerate() {
            let turn = ((p[1] - p[0] + 540.0) % 360.0 - 180.0).abs();
            println!("at {:?}: {turn:.0} degrees", way[i + 1]);
            if turn > 55.0 {
                bad.push(format!("at {:?}: {turn:.0} degrees", way[i + 1]));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn every_body_climbs_from_the_water_to_the_end_of_the_fork() {
    let mut bad = Vec::new();
    for who in bodies() {
        match climb(who) {
            Ok(frames) => {
                println!("{}: {:.1} s", name(who), frames as f32 / 60.0);
                if frames > 60 * 60 {
                    bad.push(format!("{}: over a minute", name(who)));
                }
            }
            Err(e) => bad.push(format!("{}: {e}", name(who))),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_swimmer_gets_up_on_to_the_foot_of_the_root() {
    let mut bad = Vec::new();
    for who in bodies() {
        // From off the foot's end, and from either side of its first metres.
        // By the tip its crest is at the water: further up its flanks are a
        // wall.
        let r = &ROOTS[0];
        let side = |k: i32| {
            let len = root::root_length(r);
            let (a, b) = (root::root_at(r, len - 300), root::root_at(r, len - 200));
            let (dx, dz) = ((b.x - a.x) * k, (b.z - a.z) * k);
            (a.x - dz, a.z + dx)
        };
        let starts = [off_the_foot(), side(6), side(-6)];
        for (i, from) in starts.into_iter().enumerate() {
            let mut w = world(who);
            let at = wp(&w, from, -130);
            stand(&mut w, at);
            w.players[0].grounded = false;
            for _ in 0..30 {
                step(&mut w, 0, 0);
            }
            let n = root::root_at(r, root::root_length(r) - 500);
            let (to, top) = ((n.x, n.z), n.crest);
            let to = wp(&w, to, top);
            let mut up = false;
            for _ in 0..600 {
                let aim = yaw(w.players[0].pos, to);
                step(&mut w, Input::W, aim);
                let p = &w.players[0];
                if p.grounded && p.pos.y.raw() > wp(&w, (0, 0), 0).y.raw() {
                    up = true;
                    break;
                }
            }
            if !up {
                bad.push(format!(
                    "{} from start {i}: {:?}",
                    name(who),
                    w.players[0].pos
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ------------------------------------------------------------------ falls

/// Off the long root's tip, in open water.
fn off_the_foot() -> (i32, i32) {
    let r = &ROOTS[0];
    let tip = r.nodes[r.nodes.len() - 1];
    let n = root::root_at(r, root::root_length(r) - 500);
    (tip.x + (tip.x - n.x), tip.z + (tip.z - n.z))
}

/// Walk off from `from` toward `to` until the body has landed; a rim caught
/// is pushed at. The health it cost, or what went wrong.
fn walk_off(w: &mut World, who: (Class, bool), from: V3, to: V3) -> Result<i32, String> {
    *w = world(who);
    stand(w, from);
    for _ in 0..5 {
        step(w, 0, 0);
    }
    let full = w.players[0].health;
    let aim = yaw(from, to);
    let mut fell = false;
    for frame in 0..900 {
        let pl = &w.players[0];
        fell |= pl.pos.y.raw() < from.y.sub(cm(150)).raw();
        let (bits, a) = if pl.ledge.is_some() {
            let n = pl.ledge.edge.normal;
            (
                Input::W,
                sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16,
            )
        } else if fell {
            (0, aim)
        } else {
            (Input::W, aim)
        };
        step(w, bits, a);
        let pl = &w.players[0];
        if pl.health <= 0 {
            let at = pl.pos.add(w.map_origin());
            return Err(format!(
                "killed at ({:.1}, {:.2}, {:.1}) from y {:.1}",
                f(at.x),
                f(at.y),
                f(at.z),
                f(from.add(w.map_origin()).y)
            ));
        }
        if fell && frame > 30 && pl.vel.y.raw() == 0 && pl.ledge == sim::state::Ledge::NONE {
            if full - pl.health > 400 && std::env::var_os("ROOT_TRACE").is_some() {
                let a = from.add(w.map_origin());
                let b = pl.pos.add(w.map_origin());
                eprintln!(
                    "LAND from ({:.1},{:.1},{:.1}) to ({:.1},{:.1},{:.1}) frames {frame}",
                    f(a.x) - f(cm(root::AXIS.0)),
                    f(a.y),
                    f(a.z) - f(cm(root::AXIS.1)),
                    f(b.x) - f(cm(root::AXIS.0)),
                    f(b.y),
                    f(b.z) - f(cm(root::AXIS.1))
                );
            }
            return Ok(full - pl.health);
        }
    }
    let pl = &w.players[0];
    if pl.ledge.is_some() {
        Err(format!("left hanging at {:?}", pl.pos))
    } else if !fell {
        Ok((full - pl.health).max(0))
    } else {
        Err(format!("still falling at {:?}", pl.pos))
    }
}

#[test]
fn a_walk_off_any_side_or_end_kills_nobody_and_hangs_nobody() {
    let mut bad = Vec::new();
    let (mut walks, mut free, mut most) = (0, 0, 0);
    for who in [(Class::Champion, true), (Class::DualMage, false)] {
        let mut w = world(who);
        let mut go = |what: String, from: V3, to: V3| {
            walks += 1;
            match walk_off(&mut w, who, from, to) {
                Ok(cost) => {
                    if cost > 250 {
                        println!("  {} {what}: {cost}", name(who));
                    }
                    free += (cost < 10) as i32;
                    most = most.max(cost);
                }
                Err(e) => bad.push(format!("{} {what}: {e}", name(who))),
            }
        };
        let here = world(who);
        for r in runs().iter() {
            let n = r.at.len();
            for i in (1..n).step_by(5) {
                let (p, top) = beside(r, i, 0);
                for k in [3000, -3000] {
                    let from = wp(&here, p, top + 40);
                    let to = wp(&here, beside(r, i, k).0, 0);
                    go(format!("{} at {i} side {k}", r.name), from, to);
                }
            }
            for (i, j) in [(1, 3), (n - 2, n - 4)] {
                let (p, top) = beside(r, i, 0);
                let (b, _) = beside(r, j, 0);
                let to = (p.0 * 9 - b.0 * 8, p.1 * 9 - b.1 * 8);
                let from = wp(&here, p, top + 40);
                go(format!("{} end {i}", r.name), from, wp(&here, to, 0));
            }
        }
        for r in RESTS.iter() {
            for (dx, dz) in [
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ] {
                let from = wp(&here, (r.x, r.z), r.top + 10);
                let to = wp(&here, (r.x + dx * 2000, r.z + dz * 2000), 0);
                go(format!("{} toward ({dx}, {dz})", r.name), from, to);
            }
        }
    }
    println!("{walks} walks off: {free} free, the worst {most} health");
    // No single fall here takes more than a third of a bar.
    assert!(most <= 334, "a walk off costs {most}");
    assert!(
        bad.is_empty(),
        "{} of {walks}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
    assert!(
        free * 10 >= walks * 7,
        "most should cost nothing: {free} of {walks}"
    );
}

/// **Where the walkers failed** (2026-12-24, Rig's blind walks): swum from
/// each place toward the tree with one jump a second, the Novice stands on a
/// root inside twenty seconds.
#[test]
fn a_swimmer_from_where_the_walkers_failed_stands_on_a_root() {
    let who = (Class::Champion, true);
    let tries: [(i32, i32); 6] = [
        (16600, 33500),
        (20000, 31600),
        (19500, 28500),
        (15900, 26600),
        (23700, 25300),
        (22900, 24600),
    ];
    let mut bad = Vec::new();
    for from in tries {
        let mut w = world(who);
        let at = wp(&w, from, -130);
        stand(&mut w, at);
        w.players[0].grounded = false;
        let tree = wp(&w, root::AXIS, 0);
        let up = wp(&w, (0, 0), 40).y;
        let mut got = None;
        let mut path = String::new();
        for frame in 0..60 * 20 {
            let p = &w.players[0];
            let (bits, aim) = if p.ledge.is_some() {
                let n = p.ledge.edge.normal;
                (
                    Input::W,
                    sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16,
                )
            } else {
                let jump = if frame % 60 < 30 { Input::SPACE } else { 0 };
                (Input::W | jump, yaw(p.pos, tree))
            };
            step(&mut w, bits, aim);
            let p = &w.players[0];
            if frame % 60 == 0 {
                let q = p.pos.add(w.map_origin());
                path += &format!(" ({:.0},{:.1},{:.0})", f(q.x), f(q.y), f(q.z));
            }
            // On a root, not on some stone of the lake.
            let q = p.pos.add(w.map_origin());
            let on_a_root = (0..ROOTS.len()).flat_map(root::root_solids).any(|s| {
                s.covers_at(q.x, q.z, q.y.sub(cm(5)), cm(45))
                    && sim::Fx::from_raw((s.max.y.raw() - q.y.raw()).abs()).raw() < cm(10).raw()
            });
            if p.grounded && p.pos.y.raw() >= up.raw() && on_a_root {
                got = Some((frame, p.pos.add(w.map_origin())));
                break;
            }
        }
        println!("from {from:?} went{path}");
        let p = w.players[0].pos.add(w.map_origin());
        match got {
            Some((frame, q)) => println!(
                "from {from:?}: up in {:.1} s at ({:.1}, {:.1}, {:.1})",
                frame as f32 / 60.0,
                f(q.x),
                f(q.y),
                f(q.z)
            ),
            None => bad.push(format!(
                "from {from:?}: ended at ({:.1}, {:.1}, {:.1})",
                f(p.x),
                f(p.y),
                f(p.z)
            )),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **Whoever stands on a low toe sees where to go**: a line from over
/// its nose that meets first the back of the long root or the forked root within fifteen
/// metres of its end. The toe in the hollow walks up to the fork instead.
#[test]
fn from_each_low_toe_the_end_of_a_way_is_in_view() {
    let all = root::solids();
    let solid = |x: i32, y: i32, z: i32| {
        all.iter().any(|s| {
            s.min.y <= cm(y) && s.max.y >= cm(y) && s.covers_at(cm(x), cm(z), cm(y), Fx::ZERO)
        })
    };
    // Clear as far as the point, or as far as the way itself: the first wood
    // met is that root, within fifteen metres of its end.
    let sees = |a: (i32, i32, i32), b: (i32, i32, i32), k: usize| {
        let way = &ROOTS[k];
        let end = way.nodes[way.nodes.len() - 1];
        let mine = root::root_solids(k);
        for i in 1..200 {
            let at = |p: i32, q: i32| p + (q - p) * i / 200;
            let (x, y, z) = (at(a.0, b.0), at(a.1, b.1), at(a.2, b.2));
            if solid(x, y, z) {
                return gap((x, z), (end.x, end.z)) <= 1500
                    && mine.iter().any(|s| {
                        s.min.y <= cm(y)
                            && s.max.y >= cm(y)
                            && s.covers_at(cm(x), cm(z), cm(y), Fx::ZERO)
                    });
            }
        }
        true
    };
    let mut bad = Vec::new();
    // The flat toes: under the long root, and the far end of the arm
    // between the roots.
    for r in [&ROOTS[8], &ROOTS[10]] {
        let n = r.nodes[r.nodes.len() - 1];
        let eye = (n.x, n.crest + 200, n.z);
        let seen = [0, 2].iter().any(|&k| {
            let way = &ROOTS[k];
            let len = root::root_length(way);
            (0..=1500).step_by(100).any(|short| {
                let m = root::root_at(way, len - short);
                sees(eye, (m.x, m.crest + 20, m.z), k)
            })
        });
        if !seen {
            bad.push(r.name);
        }
    }
    assert!(bad.is_empty(), "no way in view from {bad:?}");
}

// --------------------------------------------------------- what it is beside

#[test]
fn nothing_else_stands_within_three_metres_of_the_way() {
    let mut mine: Vec<Solid> = root::way_solids();
    mine.extend(root::root_solids(0));
    let ours = root::solids();
    println!(
        "{} boxes of the way, {} of the shape",
        mine.len(),
        ours.len()
    );
    let overlaps = |a: &Solid, b: &Solid, pad: Fx| {
        a.min.x.raw() < b.max.x.add(pad).raw()
            && b.min.x.raw() < a.max.x.add(pad).raw()
            && a.min.y.raw() < b.max.y.add(pad).raw()
            && b.min.y.raw() < a.max.y.add(pad).raw()
            && a.min.z.raw() < b.max.z.add(pad).raw()
            && b.min.z.raw() < a.max.z.add(pad).raw()
    };
    // The waterfall's climb is at the fall, x near nought.
    for s in &mine {
        assert!(
            s.min.x.raw() > cm(9000).raw(),
            "{s:?} is out toward the fall"
        );
    }
    let mut near = Vec::new();
    for other in sim::atlas::underfall().solids.iter() {
        // The trunk itself is what the way is on.
        let shaft = other.middle() == (cm(root::AXIS.0), cm(root::AXIS.1));
        // Stones on the lake's bed, under the water, are no matter.
        if shaft || ours.contains(other) || other.max.y.raw() < 0 {
            continue;
        }
        if mine.iter().any(|m| overlaps(m, other, Fx::from_int(3))) {
            near.push(format!("{:?} {:?}", other.min, other.max));
        }
    }
    assert!(
        near.is_empty(),
        "within 3 m of the way:\n{}",
        near.join("\n")
    );
}

#[test]
fn a_body_down_the_cleft_gets_out_of_it() {
    let r = &ROOTS[0];
    let (from, to, floor) = r.cleft;
    let mut bad = Vec::new();
    for who in bodies() {
        // Out on the side toward the bark.
        let mut w = world(who);
        let mid = root::root_at(r, (from + to) / 2);
        let on = root::root_at(r, from - 300);
        let at = wp(&w, (mid.x, mid.z), floor + 10);
        stand(&mut w, at);
        for _ in 0..10 {
            step(&mut w, 0, 0);
        }
        let goal = wp(&w, (on.x, on.z), on.crest);
        let mut out = false;
        for frame in 0..900 {
            let p = &w.players[0];
            if p.grounded && p.pos.y.raw() > goal.y.sub(cm(100)).raw() {
                out = true;
                break;
            }
            let (bits, aim) = if p.ledge.is_some() {
                let n = p.ledge.edge.normal;
                (
                    Input::W,
                    sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16,
                )
            } else {
                let jump = if frame % 90 < 50 { Input::SPACE } else { 0 };
                (Input::W | jump, yaw(p.pos, goal))
            };
            step(&mut w, bits, aim);
        }
        if !out {
            bad.push(format!("{}: {:?}", name(who), w.players[0].pos));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// --------------------------------------------------------- that it is a tree

/// Thinner all the way from the bark, none bent up at its end, and the crown
/// limb's hanging part within a jump of the low limb it lies across.
#[test]
fn every_limb_tapers_and_sags_and_the_crown_hangs_within_a_jump() {
    for l in LIMBS.iter() {
        for w in l.nodes.windows(2) {
            assert!(w[1].half < w[0].half, "{} thickens", l.name);
        }
        let n = l.nodes.len();
        assert!(
            l.nodes[n - 1].top < l.nodes[n - 2].top,
            "{} turns up",
            l.name
        );
    }
    let (low, crown) = crossing();
    let a = root::limb_at(&LIMBS[0], low);
    let b = root::limb_at(&LIMBS[1], crown);
    let rise = b.top - a.top;
    println!("the crown limb lies {rise} cm over the low one");
    assert!((200..=360).contains(&rise), "{rise}");
    // And nowhere on it, fork to crossing, steeper than 18 degrees.
    let l = &LIMBS[1];
    for s in (0..crown - 400).step_by(400) {
        let drop = (root::limb_at(l, s).top - root::limb_at(l, s + 400).top).abs();
        assert!(drop <= 131, "{s}: {drop} in 4 m");
    }
}

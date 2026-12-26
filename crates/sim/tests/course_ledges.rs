//! **A ledge can be grabbed because it's a ledge** (the owner, 2026-12-23):
//! every edge of every stone of the Underfall's climb that a body reaches is
//! held, and climbed where there is room to stand on top.
//!
//! Every stone of the course (the bobbing ones at three phases), 16 bearings,
//! eleven ways of arriving, the stick into the wall and no stick, flown by the
//! Novice's body (the Champion's). It asks only what happened, never how the
//! catch decides, so a new rule is held to it as the old one is. The evidence
//! and the reasons the old rule refused are in `docs/world/ledges21`.
//!
//! **A body reaches an edge** when, its feet inside the hands' window under
//! the top, it is within the reach of the rim or against the stone's rock.
//! Not counted: a flight that lands on top, one that takes hold of a different
//! stone first, and the shore plates, whose hands' window is under water (a
//! swimmer climbs out, another way).

use sim::arena::{ArenaId, Shape, Solid, Terrain};
use sim::input::Travel;
use sim::replay::Start;
use sim::state::{MAX_PLAYERS, World};
use sim::underfall::course::{self, Sort};
use sim::{Class, Fx, Input, V3, tuning as t};

const SKIN: f32 = 1.0 / 32.0;
fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
fn f(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3::new(f(x), f(y), f(z))
}

/// A thing to take hold of: its solids in the world's frame, top one first.
struct Target {
    name: String,
    solids: Vec<Solid>,
    cx: f32,
    cz: f32,
    top: f32,
    /// A bobbing stone's frame at which the arrival starts.
    frame: Option<u32>,
}

fn start(class: Class, arena: ArenaId, novice: bool) -> World {
    let mut w = Start {
        classes: [class; MAX_PLAYERS],
        hunt: None,
        arena: Some(arena),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world();
    if novice {
        w.advance([
            Input::default().travelling(Travel::NOVICE),
            Input::default(),
        ]);
        assert!(w.players[0].kit.is_novice());
    }
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

/// A class's full running jump, from the sim: (run speed, apex height over
/// takeoff, and after the apex per frame (forward distance, height lost)).
struct Jump {
    speed: f32,
    apex: f32,
    after: Vec<(f32, f32)>,
}

fn jump_of(class: Class, novice: bool) -> Jump {
    let mut w = start(class, ArenaId::PROVING_GROUND, novice);
    for _ in 0..30 {
        w.advance([Input::default(), Input::default()]);
    }
    let run = |bits| [Input::looking_at(bits, 16384, 0), Input::default()];
    for _ in 0..12 {
        w.advance(run(Input::W));
    }
    let base = w.players[0].pos;
    let mut track = vec![];
    for k in 0..120 {
        w.advance(run(Input::W | Input::SPACE));
        let p = &w.players[0];
        track.push((p.pos, p.vel));
        if k > 5 && p.grounded {
            break;
        }
    }
    let top = (0..track.len())
        .max_by(|&a, &b| m(track[a].0.y).partial_cmp(&m(track[b].0.y)).unwrap())
        .unwrap();
    let (at, vel) = track[top];
    let flat = |a: V3, b: V3| ((m(a.x) - m(b.x)).powi(2) + (m(a.z) - m(b.z)).powi(2)).sqrt();
    let after = track[top..]
        .iter()
        .map(|(p, _)| (flat(*p, at), m(at.y) - m(p.y)))
        .collect();
    Jump {
        speed: (m(vel.x).powi(2) + m(vel.z).powi(2)).sqrt(),
        apex: m(at.y) - m(base.y),
        after,
    }
}

const APPROACHES: [&str; 11] = [
    "short", "jump0.5", "jump1.0", "jump1.5", "high0.5", "high1.0", "high1.5", "rising", "fast12",
    "fast18", "along",
];

/// Where a flight begins: distance out from the rim (the body's middle, less
/// its radius), feet over the top, inward and tangent speeds, upward speed.
#[derive(Clone, Copy)]
struct Shot {
    gap: f32,
    dy: f32,
    vin: f32,
    vtan: f32,
    vy: f32,
}

fn shots(a: &str, j: &Jump) -> Vec<Shot> {
    let s = |gap, dy, vin, vtan, vy| Shot {
        gap,
        dy,
        vin,
        vtan,
        vy,
    };
    let jumped = |short: f32| {
        // Takeoff one metre under the top: the feet come down to the top's
        // height `short` metres before the body would be over it.
        let over = j.apex - 1.0;
        let d = j
            .after
            .iter()
            .find(|(_, lost)| *lost >= over)
            .map_or(2.0, |(d, _)| *d);
        s(short + d, over, j.speed, 0.0, 0.0)
    };
    match a {
        "short" => vec![
            s(0.3, -0.2, 6.0, 0.0, 0.0),
            s(0.3, -0.9, 6.0, 0.0, 0.0),
            s(0.5, -0.6, 7.0, 0.0, 0.0),
        ],
        "jump0.5" => vec![jumped(0.5)],
        "jump1.0" => vec![jumped(1.0)],
        "jump1.5" => vec![jumped(1.5)],
        // A full-speed jump whose apex is that far under the top, run at it
        // from a metre and a half out.
        "high0.5" | "high1.0" | "high1.5" => {
            let under: f32 = a[4..].parse().unwrap();
            vec![s(
                1.5,
                -under - 1.0,
                j.speed,
                0.0,
                (2.0 * m(t::gravity()).abs()).sqrt(),
            )]
        }
        // Up from three metres under: apex half a metre under, and half over.
        "rising" => {
            let g = m(t::gravity()).abs();
            vec![
                s(0.1, -3.0, 1.0, 0.0, (2.0 * g * 2.5).sqrt()),
                s(0.1, -3.0, 1.0, 0.0, (2.0 * g * 3.5).sqrt()),
            ]
        }
        "fast12" => vec![s(0.1, 0.5, 1.0, 0.0, -12.0)],
        "fast18" => vec![s(0.1, 0.5, 1.0, 0.0, -18.0)],
        _ => vec![s(0.1, -1.3, 0.5, 3.0, 0.0), s(0.1, -0.7, 0.5, 3.0, 0.0)],
    }
}

/// The nearest point of the target's tops, flat, and how far it is.
fn nearest(tg: &Target, x: f32, z: f32) -> (f32, f32, f32) {
    let mut best = (f32::MAX, x, z);
    for s in tg.solids.iter().filter(|s| m(s.max.y) >= tg.top - 0.15) {
        let (ex, ez) = s.nearest_on_top(f(x), f(z));
        let d = ((x - m(ex)).powi(2) + (z - m(ez)).powi(2)).sqrt();
        if d < best.0 {
            best = (d, m(ex), m(ez));
        }
    }
    best
}

/// Coming in on a bearing, the first place `out` from the outline: the place,
/// and the outline's own way out there.
fn place(tg: &Target, dx: f32, dz: f32, out: f32) -> (f32, f32, f32, f32) {
    let mut r = 14.0f32;
    loop {
        let (x, z) = (tg.cx + dx * r, tg.cz + dz * r);
        let (d, ex, ez) = nearest(tg, x, z);
        if d <= out || r <= 0.0 {
            return (x, z, (x - ex) / d.max(0.001), (z - ez) / d.max(0.001));
        }
        r -= 0.02;
    }
}

fn pushes(s: &Solid, x: Fx, z: Fx, radius: Fx, lo: Fx, hi: Fx) -> bool {
    s.min.y.raw() < hi.raw()
        && s.max.y.raw() > lo.raw()
        && match s.shape {
            Shape::Box => s.over(x, z, radius),
            _ => s.side_push(x, z, radius, lo, hi).is_some(),
        }
}

/// Whether any rock stands in a body at `at`.
fn blocked(g: &Terrain, at: V3) -> bool {
    let (r, h) = (t::body_radius(), t::body_height());
    let (lo, hi) = (at.y.add(f(SKIN)), at.y.add(h));
    g.around(at, r).any(|s| pushes(&s, at.x, at.z, r, lo, hi))
}

/// One arrival. `Some` is a refusal, and what happened.
fn fly(base: &World, tg: &Target, a: f32, shot: Shot, stick: bool) -> Option<String> {
    let (bx, bz) = (a.cos(), a.sin());
    let mut w = base.clone();
    if let Some(fr) = tg.frame {
        w.frame = fr;
    }
    let top = tg.top;
    let rad = m(t::body_radius());
    let mut gap = shot.gap;
    let y = top + shot.dy;
    // A start inside rock is moved out until it is clear.
    {
        let g = w.terrain();
        for _ in 0..80 {
            let (x, z, _, _) = place(tg, bx, bz, rad + gap);
            if !blocked(&g, v3(x, y, z)) {
                break;
            }
            gap += 0.1;
        }
    }
    // Square to the outline where it starts: `dx, dz` is its way out there.
    let (x, z, dx, dz) = place(tg, bx, bz, rad + gap);
    let (tx, tz) = (-dz, dx);
    let p = &mut w.players[0];
    p.pos = v3(x, y, z);
    p.vel = v3(
        -dx * shot.vin + tx * shot.vtan,
        shot.vy,
        -dz * shot.vin + tz * shot.vtan,
    );
    p.grounded = false;
    p.fall_over = p.pos.y;
    p.health = 1000;
    // The stick: into the wall, or for `along` along it and a little in.
    let (wx, wz) = if shot.vtan != 0.0 {
        (tx - dx * 0.35, tz - dz * 0.35)
    } else {
        (-dx, -dz)
    };
    let yaw = |x: f32, z: f32| {
        (z.atan2(x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 65536.0) as u32
            as u16
    };
    let input = Input::looking_at(if stick { Input::W } else { 0 }, yaw(wx, wz), 0);
    let (low, high) = (m(t::ledge_reach_low()), m(t::ledge_reach_high()));
    let mut reached = false;
    let mut closest = f32::MAX;
    for k in 0..240 {
        w.advance([input, Input::default()]);
        let p = w.players[0];
        let y = m(p.pos.y);
        // A bobbing stone's top, as it stands this frame.
        let top_now = if tg.frame.is_some() {
            let s0 = tg.solids[0];
            w.terrain()
                .around(v3(tg.cx, top, tg.cz), Fx::ONE)
                .find(|s| {
                    (m(s.min.x) - m(s0.min.x)).abs() < 0.03
                        && (m(s.min.z) - m(s0.min.z)).abs() < 0.03
                })
                .map_or(top, |s| m(s.max.y))
        } else {
            top
        };
        let rel = top_now - y;
        if p.ledge.is_some() {
            let e = p.ledge.edge.at;
            let beside = tg.solids.iter().any(|s| {
                let (x, z) = s.nearest_on_top(e.x, e.z);
                (m(x) - m(e.x)).powi(2) + (m(z) - m(e.z)).powi(2) < 0.75 * 0.75
            });
            if !(beside && (m(e.y) - top_now).abs() < 0.16) {
                // A rock of this same stone, under its top.
                let own_lower = m(e.y) < top_now - 0.16
                    && tg.solids.iter().any(|s| {
                        let (x, z) = s.nearest_on_top(e.x, e.z);
                        (m(s.max.y) - m(e.y)).abs() < 0.05
                            && (m(x) - m(e.x)).abs() < 0.08
                            && (m(z) - m(e.z)).abs() < 0.08
                    });
                if !own_lower {
                    return None;
                }
                // Held by a rock of its own under the top: a hold, if it gets
                // the body up.
            }
            // Climb: press into the face that is held.
            let n = p.ledge.edge.normal;
            let up = Input::looking_at(Input::W, yaw(-m(n.x), -m(n.z)), 0);
            let mut edge = p.ledge.edge;
            for _ in 0..200 {
                w.advance([up, Input::default()]);
                let q = &w.players[0];
                if !q.ledge.is_some() {
                    if q.grounded {
                        return None;
                    }
                    break;
                }
                edge = q.ledge.edge;
            }
            // Room, within a step of the edge's own height.
            let stand = edge.stand();
            let room = !blocked(&w.terrain(), V3::new(stand.x, stand.y.add(f(0.1)), stand.z));
            return room.then(|| "held, with room to stand, and not climbed".to_string());
        }
        if rel >= low && rel <= high {
            let pad = t::body_radius().add(f(0.01));
            let (lo, hi) = (p.pos.y.add(f(SKIN)), p.pos.y.add(t::body_height()));
            let d = nearest(tg, m(p.pos.x), m(p.pos.z)).0 - rad;
            if d <= m(t::ledge_reach()) - 0.03
                || tg
                    .solids
                    .iter()
                    .any(|s| pushes(s, p.pos.x, p.pos.z, pad, lo, hi))
            {
                reached = true;
                closest = closest.min(d);
            }
        }
        if p.grounded && k > 0 {
            if (y - top_now).abs() < 0.2 {
                return None;
            }
            break;
        }
        if sim::water::afloat(&p, &w.terrain()) || (m(p.vel.y) <= 0.0 && rel > high + 0.4) {
            break;
        }
    }
    // Somewhere to stand less than a hang below the rim is a step up, not a
    // hang (the bank beside a foot boulder).
    let (sx, sz, ..) = place(tg, bx, bz, rad);
    let floor = m(w.terrain().floor_below(v3(sx, top + 1.0, sz)));
    if top - floor < m(t::ledge_depth()) + 0.1 {
        return None;
    }
    // Flying past along it, just out of reach, is not a refusal.
    if shot.vtan != 0.0 && closest > m(t::ledge_reach()) {
        return None;
    }
    reached.then(|| format!("not held, {closest:.2} m past the body from the rim"))
}

/// The climb's stones, in the world's frame; bobbing ones at three phases.
fn stones(w0: &World) -> Vec<Target> {
    let o = w0.map_origin();
    let c = course::course();
    let sh = |s: Solid| Solid {
        min: s.min.sub(o),
        max: s.max.sub(o),
        ..s
    };
    let mut out: Vec<Target> = vec![];
    let exit = c.stands.len();
    for (i, s) in c.stands.iter().chain(std::iter::once(&c.exit)).enumerate() {
        let top = s.top as f32 / 100.0;
        let line = c.line.iter().position(|&k| k == i);
        // The pillar is no stand, the spire's top is under the lookout, and a
        // shore plate is met swimming.
        let shore = matches!(s.sort, Sort::Float) && line.is_none() && top < 1.0;
        if matches!(s.sort, Sort::Pillar | Sort::Spire) || shore {
            continue;
        }
        let label = if i == exit {
            "EXIT".to_string()
        } else if let Some(k) = line {
            format!("L{k}")
        } else {
            format!("stand {i} {:?}", s.sort)
        };
        let (cx, cz) = (
            s.at.0 as f32 / 100.0 - m(o.x),
            s.at.1 as f32 / 100.0 - m(o.z),
        );
        if let Some(d) = s.drift() {
            let p = d.period();
            let (wait, go, stay) = (d.wait as u32, d.go as u32, d.stay as u32);
            for (phase, k) in [
                ("low", wait / 2),
                ("rising", wait + go / 2),
                ("sinking", wait + go + stay + go / 2),
            ] {
                // The arrival starts 20 frames before the named moment.
                let start = (k + p * 4 - d.phase as u32 - 20) % p + p;
                let q = sh(d.at(start + 20));
                out.push(Target {
                    name: format!("{label}@{phase}"),
                    solids: vec![q],
                    cx,
                    cz,
                    top: m(q.max.y),
                    frame: Some(start),
                });
            }
        } else {
            let solids: Vec<Solid> = s.solids().into_iter().map(sh).collect();
            out.push(Target {
                name: label,
                top: m(solids[0].max.y),
                solids,
                cx,
                cz,
                frame: None,
            });
        }
    }
    out
}

#[test]
#[ignore = "a minute long: tests/every_edge.rs is the daily one"]
fn every_edge_of_the_climb_that_a_body_reaches_is_held() {
    let base = start(Class::Champion, ArenaId::UNDERFALL, true);
    let j = jump_of(Class::Champion, true);
    let mut refused = vec![];
    for tg in stones(&base) {
        for ap in APPROACHES {
            for stick in [true, false] {
                for b in 0..16 {
                    let a = b as f32 * std::f32::consts::TAU / 16.0;
                    for (k, shot) in shots(ap, &j).into_iter().enumerate() {
                        if let Some(what) = fly(&base, &tg, a, shot, stick) {
                            let stick = if stick { "stick in" } else { "no stick" };
                            refused
                                .push(format!("{} bearing {b} {ap}.{k} {stick}: {what}", tg.name));
                        }
                    }
                }
            }
        }
    }
    for line in &refused {
        println!("{line}");
    }
    assert!(
        refused.is_empty(),
        "{} arrivals reached an edge and were refused",
        refused.len()
    );
}

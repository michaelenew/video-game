//! **Can a mover's own moves take it over the bowl's ridges?** A search with
//! real button presses from the floor and the terraces (not a test: the chance
//! of a run means one seed can miss a way). `bowl_escape [tries] [class 0-4] [plain]`; 6000 tries is
//! about 3.5 minutes on four cores; `plain` is walking and jumping only;
//! `SEED=n` tries other runs.

use sim::arena::ArenaId;
use sim::class::{MOVERS, Mechanic};
use sim::underfall::bowl;
use sim::valley::land::Land;
use sim::{Fx, Input, V3, World, valley};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

type Press = (u16, u16, i16);

type P = (f64, f64);

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}
fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn m(p: (i32, i32)) -> P {
    (p.0 as f64 / 100.0, p.1 as f64 / 100.0)
}
fn inside(p: P, poly: &[P]) -> bool {
    let mut r = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) {
            r = !r;
        }
    }
    r
}
fn at(w: &World) -> (P, f64) {
    let p = w.players[0].pos.add(w.map_origin());
    ((f(p.x), f(p.z)), f(p.y) - f64::from(bowl::DATUM) / 100.0)
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
    fn of<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.n(v.len() as u64) as usize]
    }
}

const BUTTONS: [(u16, &str); 11] = [
    (Input::LEFT, "LMB"),
    (Input::RIGHT, "RMB"),
    (Input::MIDDLE, "MMB"),
    (Input::SPECIAL, "special"),
    (Input::MECHANIC, "mechanic"),
    (Input::SHIFT, "shift"),
    (Input::KEY_F, "F"),
    (Input::KEY_R, "R"),
    (Input::SIDE_A, "sideA"),
    (Input::SIDE_B, "sideB"),
    (Input::SPACE, "space"),
];
const PITCHES: [i16; 7] = [0, 5461, 10923, 14500, -5461, -10923, -15000];
/// Level, 30 and 60 degrees up are the ones asked; the rest are for stones,
/// vaults and dives.
const PITCH_PICK: [usize; 12] = [0, 0, 0, 1, 1, 1, 2, 2, 3, 4, 5, 6];

struct Macro {
    len: u32,
    turn: i32,
    pitch: [(u32, i16); 2],
    walk: u16,
    events: Vec<(usize, u32, u32)>,
    /// Look at a thing of hers (shadow, pool) instead, from frame 0.
    at_own: Option<usize>,
}

fn random(r: &mut Rng) -> Macro {
    let len = 15 + r.n(90) as u32;
    let turn = match r.n(10) {
        0..=4 => 0,
        5 => 5461,
        6 => -5461,
        7 => r.of(&[10923, -10923, 16384, -16384]),
        8 => 32768,
        _ => r.n(8192) as i32 - 4096,
    };
    let first = PITCHES[r.of(&PITCH_PICK)];
    let second = if r.n(3) == 0 {
        (r.n(len as u64) as u32, PITCHES[r.of(&PITCH_PICK)])
    } else {
        (len, first)
    };
    let walk = match r.n(12) {
        0 => 0,
        1 => Input::A,
        2 => Input::D,
        3 => Input::S,
        4 => Input::W | Input::A,
        5 => Input::W | Input::D,
        _ => Input::W,
    };
    let events = (0..r.n(5))
        .map(|_| {
            let b = if r.n(3) == 0 { 10 } else { r.n(11) as usize };
            let start = if r.n(3) == 0 {
                0
            } else {
                r.n(len as u64) as u32
            };
            (b, start, r.of(&[1, 3, 8, 15, 25, 45, 75]))
        })
        .collect();
    Macro {
        len,
        turn,
        pitch: [(0, first), second],
        walk,
        events,
        at_own: (r.n(8) == 0).then(|| r.n(16) as usize),
    }
}

/// Her own things a look can be laid on: the shadow, or a pool of her blood.
fn own_thing(w: &World, k: usize) -> Option<V3> {
    if let Mechanic::Shadow(s) = w.players[0].mechanic {
        return Some(s.pos);
    }
    let pools: Vec<V3> = w
        .ground
        .iter()
        .filter(|p| p.live() && p.owner == 0)
        .map(|p| p.at)
        .collect();
    (!pools.is_empty()).then(|| pools[k % pools.len()])
}

#[derive(Clone)]
struct Node {
    w: World,
    frames: u32,
    visits: u32,
    score: f64,
    inputs: Vec<(u16, u16, i16)>,
}

struct Out {
    high: f64,
    high_at: P,
    crossed: Option<(P, f64, Vec<Press>)>,
    frames: u64,
    cells: usize,
}

fn put(w: &mut World, to: P) {
    let o = w.map_origin();
    let mut pos = V3::new(q(to.0).sub(o.x), Fx::from_int(400), q(to.1).sub(o.z));
    pos.y = w.terrain().ground_under(pos);
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = pos.y;
}

/// Walk on to a point, forward only, a hop now and then.
fn walk(w: &mut World, to: P) {
    for frame in 0..1800 {
        let (here, _) = at(w);
        if (to.0 - here.0).hypot(to.1 - here.1) < 3.0 {
            return;
        }
        let yaw = sim::math::atan2_turns(q(to.1 - here.1), q(to.0 - here.0)).raw() as u16;
        let keys = if frame % 90 == 89 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, yaw, 0), Input::new(0)]);
    }
    println!("walk held short of {to:?} at {:?}", at(w));
}

fn out_of(p: P) -> f64 {
    (p.0).hypot(p.1 - 300.0)
}

/// How far outside the crest line, metres; nought inside, or at the saddle.
fn beyond(p: P, crest: &[P]) -> f64 {
    if inside(p, crest) || (p.0 - 480.0).hypot(p.1 - 318.0) < 60.0 {
        return 0.0;
    }
    (0..crest.len())
        .map(|i| {
            let (a, b) = (crest[i], crest[(i + 1) % crest.len()]);
            let d = (b.0 - a.0, b.1 - a.1);
            let t =
                (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
            (p.0 - a.0 - d.0 * t).hypot(p.1 - a.1 - d.1 * t)
        })
        .fold(f64::MAX, f64::min)
}

/// **Over the ridge**, not only past the line drawn for its crest: outside
/// that line, on ground 20 m or more below the highest ground between it and
/// the middle. Gives that highest point.
fn over(p: P, crest: &[P], land: &Land) -> Option<(P, f64)> {
    if beyond(p, crest) == 0.0 {
        return None;
    }
    let h = |a: P| f(land.height(q(a.0), q(a.1)));
    let (dx, dz) = (p.0, p.1 - 300.0);
    let d = dx.hypot(dz);
    let mut top = ((0.0, 0.0), f64::MIN);
    let mut t = d - 200.0;
    while t < d {
        let a = (dx / d * t, 300.0 + dz / d * t);
        if h(a) > top.1 {
            top = (a, h(a));
        }
        t += 2.0;
    }
    (top.1 - h(p) >= 20.0).then_some(top)
}

/// Play the presses again: whether they still get over.
fn replay(start: &World, inputs: &[Press], crest: &[P], land: &Land) -> bool {
    let mut w = start.clone();
    for &(k, yaw, pitch) in inputs {
        w.advance([Input::looking_at(k, yaw, pitch), Input::new(0)]);
        let (p, y) = at(&w);
        if w.players[0].health <= 0 || y < -10.0 {
            break;
        }
        if over(p, crest, land).is_some() {
            return true;
        }
    }
    false
}

/// The buttons the way out cannot do without, each tried left out in turn.
fn needed(start: &World, inputs: &mut Vec<Press>, crest: &[P], land: &Land) -> Vec<String> {
    let mut kept = Vec::new();
    let all = BUTTONS.iter().map(|b| (b.0, b.1)).chain([
        (Input::A, "A"),
        (Input::D, "D"),
        (Input::S, "S"),
    ]);
    for (bit, name) in all {
        if !inputs.iter().any(|i| i.0 & bit != 0) {
            continue;
        }
        let less: Vec<_> = inputs.iter().map(|i| (i.0 & !bit, i.1, i.2)).collect();
        if replay(start, &less, crest, land) {
            *inputs = less;
        } else {
            let presses = (0..inputs.len())
                .filter(|&i| inputs[i].0 & bit != 0 && (i == 0 || inputs[i - 1].0 & bit == 0))
                .count();
            kept.push(format!("{name} x{presses}"));
        }
    }
    kept
}

fn search(w: World, goal: P, budget: u32, seed: u64, crest: &[P], plain: bool, land: &Land) -> Out {
    let mut r = Rng(seed | 1);
    let key = |w: &World| {
        let (p, y) = at(w);
        (
            (p.0 / 3.0).floor() as i32,
            (p.1 / 3.0).floor() as i32,
            (y / 1.5).floor() as i32,
            w.players[0].grounded,
        )
    };
    let mut keys_of = HashMap::new();
    let mut nodes = vec![Node {
        w: w.clone(),
        frames: 0,
        visits: 0,
        score: 0.0,
        inputs: Vec::new(),
    }];
    keys_of.insert(key(&w), 0usize);
    let mut out = Out {
        high: 0.0,
        high_at: at(&w).0,
        crossed: None,
        frames: 0,
        cells: 0,
    };
    for _ in 0..budget {
        let mut pick = r.n(nodes.len() as u64) as usize;
        if r.n(4) != 0 {
            let value = |n: &Node| n.score - f64::from(n.visits).sqrt() * 2.0;
            for _ in 0..24 {
                let other = r.n(nodes.len() as u64) as usize;
                if value(&nodes[other]) > value(&nodes[pick]) {
                    pick = other;
                }
            }
        }
        nodes[pick].visits += 1;
        let from = nodes[pick].clone();
        let mut mac = random(&mut r);
        if plain {
            // Feet only: walk, strafe and jump.
            mac.events.retain(|e| e.0 == 10);
            mac.at_own = None;
        }
        let mut w = from.w.clone();
        let mut frames = from.frames;
        let mut inputs = from.inputs.clone();
        #[allow(clippy::explicit_counter_loop)]
        for i in 0..mac.len {
            if frames >= 2400 {
                break;
            }
            let (here, _) = at(&w);
            let outward = sim::math::atan2_turns(q(goal.1 - here.1), q(goal.0 - here.0)).raw();
            let mut yaw = (outward + mac.turn) as u16;
            let mut pitch = if i >= mac.pitch[1].0 {
                mac.pitch[1].1
            } else {
                mac.pitch[0].1
            };
            if let Some(t) = mac.at_own.and_then(|k| own_thing(&w, k)) {
                let p = w.players[0];
                yaw = sim::math::atan2_turns(t.z.sub(p.pos.z), t.x.sub(p.pos.x)).raw() as u16;
                pitch = sim::aim::look_onto_closely(p.pos, yaw, p.aloft, p.clear, t);
            }
            let mut keys = mac.walk;
            for &(b, start, hold) in &mac.events {
                if i >= start && i < start + hold {
                    keys |= BUTTONS[b].0;
                }
            }
            w.advance([Input::looking_at(keys, yaw, pitch), Input::new(0)]);
            inputs.push((keys, yaw, pitch));
            frames += 1;
            out.frames += 1;
            let (p, y) = at(&w);
            if w.players[0].health <= 0 || y < -10.0 {
                break;
            }
            if y > out.high {
                (out.high, out.high_at) = (y, p);
            }
            let far = beyond(p, crest);
            if far > 0.0 && over(p, crest, land).is_some() {
                out.crossed = Some((p, y, inputs.clone()));
                break;
            }
            // Kept every few frames, so a move's middle can be gone on from.
            if i % 12 == 11 || i + 1 == mac.len {
                let score = y + (out_of(p) - 300.0) * 0.25 + far * 3.0;
                let k = key(&w);
                let better = keys_of
                    .get(&k)
                    .is_none_or(|&n: &usize| nodes[n].frames > frames + 120);
                if better {
                    let node = Node {
                        w: w.clone(),
                        frames,
                        visits: 0,
                        score,
                        inputs: inputs.clone(),
                    };
                    match keys_of.get(&k) {
                        Some(&n) => nodes[n] = node,
                        None => {
                            keys_of.insert(k, nodes.len());
                            nodes.push(node);
                        }
                    }
                }
            }
        }
        if out.crossed.is_some() {
            break;
        }
    }
    out.cells = nodes.len();
    out
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let budget: u32 = arg.get(1).map_or(2000, |a| a.parse().unwrap());
    let only: Option<usize> = arg.get(2).and_then(|a| a.parse().ok()).filter(|&a| a < 5);
    let plain = arg.iter().any(|a| a == "plain");
    let crest: Vec<P> = bowl::CREST.iter().map(|c| m((c.0, c.1))).collect();
    let foot: Vec<P> = bowl::FOOT.iter().map(|&p| m(p)).collect();
    // (name, start, goal)
    let mut starts: Vec<(String, P, P)> = Vec::new();
    for k in 0..32 {
        let a = k as f64 * std::f64::consts::TAU / 32.0;
        let dir = (a.cos(), a.sin());
        let mut t = 0.0;
        while inside((dir.0 * t, 300.0 + dir.1 * t), &foot) {
            t += 2.0;
        }
        let edge = (dir.0 * t, 300.0 + dir.1 * t);
        if (edge.0 - 480.0).hypot(edge.1 - 318.0) < 150.0 {
            continue;
        }
        starts.push((
            format!("ring {:.0} deg", a.to_degrees()),
            (dir.0 * t, 300.0 + dir.1 * t),
            (dir.0 * 1500.0, 300.0 + dir.1 * 1500.0),
        ));
    }
    for (name, s, g) in [
        ("fall foot", (-240.0, 885.0), (-262.0, 1100.0)),
        ("west low crest", (-455.0, 290.0), (-700.0, 285.0)),
        ("east low crest", (440.0, 420.0), (700.0, 430.0)),
        ("north-east of saddle", (440.0, 240.0), (700.0, 180.0)),
        ("low terrace end", (-272.0, -172.0), (-372.0, -212.0)),
        ("high terrace, west", (-268.0, -204.0), (-330.0, -300.0)),
        ("high terrace, mid", (-222.0, -228.0), (-250.0, -360.0)),
        ("high terrace, east", (-128.0, -228.0), (-130.0, -400.0)),
    ] {
        starts.push((name.into(), s, g));
    }
    let land = bowl::land();
    let jobs: Vec<(usize, usize)> = (0..MOVERS.len())
        .flat_map(|c| (0..starts.len()).map(move |s| (c, s)))
        .filter(|j| only.is_none_or(|c| j.0 == c))
        .collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(c, s)) = jobs.get(i) else { return };
                    let class = MOVERS[c];
                    let (name, start, goal) = &starts[s];
                    let t0 = std::time::Instant::now();
                    let mut w = World::arrive(
                        [class, class],
                        valley::Journey::default(),
                        ArenaId::UNDERFALL,
                        None,
                        1,
                    );
                    w.monsters = [None; sim::monster::MAX_MONSTERS];
                    let out = (start.0, start.1 - 300.0);
                    let len = out.0.hypot(out.1);
                    let dir = (out.0 / len, out.1 / len);
                    if name.contains("terrace") {
                        // Walked there, up the terraces from the floor.
                        let way = [
                            (-160.0, -140.0),
                            (-168.0, -160.0),
                            (-150.0, -200.0),
                            (-188.0, -218.0),
                            (-236.0, -196.0),
                            (-272.0, -172.0),
                            (-268.0, -204.0),
                            (-222.0, -228.0),
                            (-170.0, -238.0),
                            (-128.0, -228.0),
                        ];
                        put(&mut w, way[0]);
                        for &to in &way[1..] {
                            walk(&mut w, to);
                            if to == *start {
                                break;
                            }
                        }
                    } else {
                        // Back toward the middle until the ground is the floor.
                        let mut back = 0.0;
                        loop {
                            put(&mut w, (start.0 - dir.0 * back, start.1 - dir.1 * back));
                            if at(&w).1 < 1.0 {
                                break;
                            }
                            back += 2.0;
                        }
                    }
                    let y0 = at(&w).1;
                    let start = at(&w).0;
                    let res = search(
                        w.clone(),
                        *goal,
                        budget,
                        0x9E37_79B9
                            + (c * starts.len() + s) as u64 * 7919
                            + std::env::var("SEED").map_or(0, |v| v.parse::<u64>().unwrap() << 32),
                        &crest,
                        plain,
                        &land,
                    );
                    println!(
                        "{class:?} | {name} | from ({:.0}, {:.0}) y {y0:.0} | high {:.1} at ({:.0}, {:.0}) | cells {} frames {} | {:.0}s",
                        start.0,
                        start.1,
                        res.high,
                        res.high_at.0,
                        res.high_at.1,
                        res.cells,
                        res.frames,
                        t0.elapsed().as_secs_f32()
                    );
                    if let Some((p, y, mut inputs)) = res.crossed {
                        let moves = needed(&w, &mut inputs, &crest, &land);
                        let mut again = w.clone();
                        for &(k, yaw, pitch) in &inputs {
                            again.advance([Input::looking_at(k, yaw, pitch), Input::new(0)]);
                            if let Some((top, high)) = over(at(&again).0, &crest, &land) {
                                println!(
                                    "OVER {class:?} | {name} | ridge ({:.0}, {:.0}) {high:.0} m | down at ({:.0}, {:.0}) y {y:.0} | {moves:?}",
                                    top.0, top.1, p.0, p.1
                                );
                                break;
                            }
                        }
                    }
                }
            });
        }
    });
}

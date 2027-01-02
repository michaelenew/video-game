//! Where the first hunt's animal (bred kind 65) puts a thrown, standing
//! Champion, relative to the animal, for each damaging move, and whether it is
//! in reach of the animal again when the fall ends. The answer is no input
//! ("wait"): the fighter is left to the fall. See
//! docs/world/first-hour/first-hunt/knockdown/README.md.
//!
//! Each move is forced on the animal as `first_hunt_falls` does, the fighter
//! is put on a grid round it, and from the frame the blow lands the world is
//! played on with no input. Three things are read:
//!
//! - the **contact** (the fighter's feet when the blow lands);
//! - the **landing** (the first grounded frame after contact), its distance
//!   from the nearest of the animal's boxes (its body edge) and where it is
//!   relative to the blow: along it (away) or across it, and `under` when
//!   the edge is within a body's width of the landing;
//! - the **fall's end** (the first free frame): the distance to the body edge
//!   again, against the reaches of the animal's damaging moves, and what the
//!   animal is doing then.
//!
//! The blow's direction is the animal's facing for a charge and the line from
//! the animal to the fighter for a stomp or a slam.
//!
//! Usage: first_hunt_throw [--step-m 1.0] [--angles 8]
use hunt::bred::harrow_world;
use sim::{
    Fx, Input, V3, World,
    beast::MAX_PARTS,
    breed::{
        homes::FIRST_HUNT,
        world::{self, Live, PartBox},
    },
    state::ImpactRecovery,
};

const WIRE: usize = sim::state::MAX_PLAYERS;

fn run(w: &mut World, hand: Input) {
    let mut wire = [Input::default(); WIRE];
    wire[0] = hand;
    w.advance(wire);
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Nearest distance from a point to any of the animal's boxes, horizontal
/// (the fighter's middle and the box's own height are both in it).
fn edge(w: &World, l: &Live, at: V3) -> f32 {
    let blank = PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut out = [blank; MAX_PARTS];
    let n = world::boxes(l, w.frame as i32, w.map_origin(), &mut out);
    let p = [f(at.x), f(at.y) + 0.9, f(at.z)];
    let mut best = f32::MAX;
    for b in &out[..n] {
        let c = [f(b.centre.x), f(b.centre.y), f(b.centre.z)];
        let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let h = [f(b.half.x), f(b.half.y), f(b.half.z)];
        let mut sq = 0.0;
        for i in 0..3 {
            let a = [f(b.axes[i].x), f(b.axes[i].y), f(b.axes[i].z)];
            let c = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
            let excess = (c.abs() - h[i]).max(0.0);
            sq += excess * excess;
        }
        best = best.min(sq.sqrt());
    }
    best
}

struct Throw {
    /// Displacement contact to landing, along the blow and across it, metres.
    along: f32,
    across: f32,
    /// Landing's distance from the animal's nearest box, and the same at the
    /// fall's end.
    edge_land: f32,
    edge_end: f32,
    /// Frames from contact to the landing, and to the fall's end.
    t_land: u32,
    t_end: u32,
    /// The animal is mid-move (act 3) at the fall's end, and which move.
    busy: bool,
    /// Its move (an index) and the frame of it, when it is.
    doing: (u8, i16),
    /// Damaging moves whose reach is at least `edge_end`.
    in_reach: u32,
    /// Distance to the body edge on the frame the animal's recovery starts
    /// (the blow's active frames are over), if that is after contact and the
    /// fighter is still there; and whether a damaging move reaches it.
    edge_rec: Option<(f32, bool)>,
}

fn med(v: &mut [f32]) -> (f32, f32, f32) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v[0], v[v.len() / 2], v[v.len() - 1])
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut step = 1.0_f32;
    let mut angles = 8;
    let mut class = sim::Class::Champion;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--step-m" => step = args.next().unwrap().parse().unwrap(),
            "--angles" => angles = args.next().unwrap().parse().unwrap(),
            "--class" => {
                let name = args.next().unwrap().to_lowercase();
                class = sim::class::KITTED
                    .iter()
                    .copied()
                    .find(|c| format!("{c:?}").to_lowercase() == name)
                    .expect("a class");
            }
            _ => {}
        }
    }
    let moves = world::moves_of(FIRST_HUNT).0;
    let reaches: Vec<(usize, f32)> = moves
        .iter()
        .enumerate()
        .filter_map(|(i, m)| m.as_ref().filter(|m| m.damage > 0).map(|m| (i, f(m.reach))))
        .collect();
    println!("defender: {class:?}");
    let mut base = harrow_world(class).expect("camp arrival");
    for goal in [base.harrow_witness(), base.harrow_saddle()] {
        for _ in 0..2400 {
            let to = goal.sub(base.players[0].pos);
            if to.flat_len() < Fx::ratio(3, 2) {
                break;
            }
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            run(&mut base, Input::looking_at(Input::W, yaw, 0));
        }
    }
    let slot = base.bred.slot_of(FIRST_HUNT).expect("quarry awake");
    let full = base.players[0].health;
    println!(
        "player class {:?} health {} weight {:?}",
        base.players[0].class,
        base.players[0].health,
        sim::tuning::weight_of(base.players[0].class)
    );
    println!("reaches of the damaging moves: {reaches:?}");
    for (mi, spec) in moves.iter().enumerate() {
        let Some(spec) = spec else { continue };
        if spec.damage <= 0 {
            continue;
        }
        let mut rows: Vec<Throw> = Vec::new();
        let mut floored = 0;
        let mut hits = 0;
        for a in 0..angles {
            for d in 1..=(9.0 / step) as i32 {
                let dist = d as f32 * step;
                let mut w = base.clone();
                w.players[0].health = full;
                let l: Live = w.bred.live[slot];
                let at = l.pos();
                let face = l.facing().raw();
                let ang = face + (a * 65536 / angles);
                let dir = V3::new(
                    sim::fixed::cos_turns(Fx::from_raw(ang)),
                    Fx::ZERO,
                    sim::fixed::sin_turns(Fx::from_raw(ang)),
                );
                let spot = at.add(dir.scale(Fx::from_raw((dist * 65536.0) as i32)));
                w.players[0].pos = V3::new(spot.x, at.y, spot.z);
                w.players[0].vel = V3::ZERO;
                let to = at.sub(w.players[0].pos);
                let aim = sim::math::atan2_turns(to.z, to.x).raw() as u16;
                let off = w.players[0].pos.sub(at);
                let toward = sim::math::atan2_turns(off.z, off.x).raw() - face;
                // Charge lane: the animal turns to the fighter first, as
                // `first_hunt_falls` commits it (front).
                let bearing = (toward & 0xFFFF) as i32;
                let bearing = if bearing >= 0x8000 {
                    bearing - 0x10000
                } else {
                    bearing
                };
                {
                    let l = &mut w.bred.live[slot];
                    l.act = 3;
                    l.index = mi as u8;
                    l.act_a = 0;
                    l.act_b = bearing.clamp(-32768, 32767) as i16;
                    l.dist = (dist * 65536.0) as i32;
                    l.struck = 0;
                    l.stun = 0;
                    l.grace = 0;
                }
                let total = spec.startup + spec.active + spec.recovery + 4;
                for _ in 0..total {
                    let before = w.bred.live[slot];
                    run(&mut w, Input::looking_at(0, aim, 0));
                    let after = w.bred.live[slot];
                    if (after.struck & !before.struck) & 1 == 0 {
                        if after.act != 3 || w.players[0].health <= 0 {
                            break;
                        }
                        continue;
                    }
                    hits += 1;
                    if !matches!(
                        w.players[0].impact_recovery(),
                        ImpactRecovery::Airborne { .. }
                    ) {
                        break;
                    }
                    floored += 1;
                    let contact = w.players[0].pos;
                    let an = after.pos();
                    let blow = if matches!(spec.kind, sim::breed::build::MoveKind::Charge) {
                        let fa = after.facing();
                        [f(sim::fixed::cos_turns(fa)), f(sim::fixed::sin_turns(fa))]
                    } else {
                        let (x, z) = (f(contact.x) - f(an.x), f(contact.z) - f(an.z));
                        let n = x.hypot(z).max(1e-3);
                        [x / n, z / n]
                    };
                    let (mut t, mut landed) = (0u32, None);
                    let mut row = None;
                    let mut rec = None;
                    let opens = spec.startup + spec.active;
                    for _ in 0..400 {
                        run(&mut w, Input::looking_at(0, aim, 0));
                        t += 1;
                        let p = &w.players[0];
                        let l = w.bred.live[slot];
                        if rec.is_none() && l.act == 3 && i32::from(l.act_a) >= opens {
                            let e = edge(&w, &l, p.pos);
                            rec = Some((e, reaches.iter().any(|r| r.1 >= e)));
                        }
                        if landed.is_none() && p.grounded {
                            let (dx, dz) = (f(p.pos.x) - f(contact.x), f(p.pos.z) - f(contact.z));
                            landed = Some((
                                dx * blow[0] + dz * blow[1],
                                -dx * blow[1] + dz * blow[0],
                                edge(&w, &l, p.pos),
                                t,
                            ));
                        }
                        if p.action.actionable() && p.impact_recovery() == ImpactRecovery::None {
                            let e = edge(&w, &l, p.pos);
                            if let Some((along, across, edge_land, t_land)) = landed {
                                row = Some(Throw {
                                    along,
                                    across,
                                    edge_land,
                                    edge_end: e,
                                    t_land,
                                    t_end: t,
                                    busy: l.act == 3,
                                    doing: (l.index, l.act_a),
                                    in_reach: reaches.iter().filter(|r| r.1 >= e).count() as u32,
                                    edge_rec: rec,
                                });
                            }
                            break;
                        }
                    }
                    rows.extend(row);
                    break;
                }
            }
        }
        println!(
            "MOVE {mi} {:?}: {hits} hits from the grid, {floored} floor the defender, {} played out",
            spec.kind,
            rows.len()
        );
        if rows.is_empty() {
            continue;
        }
        let pr = |name: &str, mut v: Vec<f32>| {
            let (lo, m, hi) = med(&mut v);
            println!("  {name:34} min {lo:6.1}  median {m:6.1}  max {hi:6.1}");
        };
        pr(
            "along the blow, contact to landing m",
            rows.iter().map(|r| r.along).collect(),
        );
        pr("across the blow m", rows.iter().map(|r| r.across).collect());
        pr(
            "|across| the blow m",
            rows.iter().map(|r| r.across.abs()).collect(),
        );
        pr(
            "landing to body edge m",
            rows.iter().map(|r| r.edge_land).collect(),
        );
        pr(
            "fall's end to body edge m",
            rows.iter().map(|r| r.edge_end).collect(),
        );
        pr(
            "frames contact to landing",
            rows.iter().map(|r| r.t_land as f32).collect(),
        );
        pr(
            "frames contact to fall's end",
            rows.iter().map(|r| r.t_end as f32).collect(),
        );
        let recs: Vec<(f32, bool)> = rows.iter().filter_map(|r| r.edge_rec).collect();
        if !recs.is_empty() {
            let mut e: Vec<f32> = recs.iter().map(|r| r.0).collect();
            let (lo, m, hi) = med(&mut e);
            println!(
                "  at the animal's recovery start ({} of {} rows): body edge min {lo:.1} median {m:.1} max {hi:.1}; in some move's reach {:.0}%",
                recs.len(),
                rows.len(),
                100.0 * recs.iter().filter(|r| r.1).count() as f32 / recs.len() as f32
            );
        }
        let n = rows.len() as f32;
        let pc = |k: usize| 100.0 * k as f32 / n;
        println!(
            "  lands under or against the body (edge < 1 m): {:.0}%   away (along > 2 m): {:.0}%",
            pc(rows.iter().filter(|r| r.edge_land < 1.0).count()),
            pc(rows.iter().filter(|r| r.along > 2.0).count()),
        );
        let mut tally: Vec<(u8, usize)> = Vec::new();
        for r in rows.iter().filter(|r| r.busy) {
            match tally.iter_mut().find(|t| t.0 == r.doing.0) {
                Some(t) => t.1 += 1,
                None => tally.push((r.doing.0, 1)),
            }
        }
        let mut frames: Vec<f32> = rows
            .iter()
            .filter(|r| r.busy)
            .map(|r| f32::from(r.doing.1))
            .collect();
        if !frames.is_empty() {
            let (lo, m, hi) = med(&mut frames);
            println!(
                "  animal's move at the fall's end (index, count): {tally:?}; frame of it {lo} / {m} / {hi}"
            );
        }
        println!(
            "  at the fall's end: inside some damaging move's reach {:.0}%, animal mid-move {:.0}%",
            pc(rows.iter().filter(|r| r.in_reach > 0).count()),
            pc(rows.iter().filter(|r| r.busy).count()),
        );
    }
}

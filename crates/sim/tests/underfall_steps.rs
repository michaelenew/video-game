//! **No step that looks makeable and is not** (round 15). Round 12's walks
//! were told of eight steps 4.0 to 4.5 m up, over a Novice's held jump of
//! 3.97 m. A held jump is not her limit: the hands catch a ledge above it and
//! she climbs (6.25 m, `docs/world/underfall-sections.md`), and the play
//! tool's figure leaves that out. So the question is put to a real body.
//!
//! Every standable top of the map's solids is sampled; one with nothing to
//! stand on within 3 m of it that is less than 3.97 m under it, and something
//! 3.97 to 4.5 m under it, is a **step**. Each step is then jumped, run-ups,
//! timings and a little steering, until a Novice stands on it. Stone must
//! give; a tree's own trunk may not only where [`TRUNKS`] says.
//!
//! What it does not see: a way up that is further off than 3 m, and whether
//! the lower top can itself be reached.

use sim::arena::{ArenaId, Material, Shape, Solid};
use sim::{Class, Fx, Input, V3, World, valley};
use std::collections::HashMap;

/// **The trunk tops left as they are**, map metres: `(x, z)`. The big tree at
/// (67.6, 171.2) is 32 m tall; its collision ends at 8.5 m inside its drawn
/// trunk, which forks at 11 m or more, so there is no step to be seen there.
const TRUNKS: [(f64, f64); 1] = [(67.6, 171.2)];

fn novice() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}
fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}
fn fx(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// Standable heights at (x, z), world metres.
fn surfaces(w: &World, x: f64, z: f64) -> Vec<(f64, Option<Solid>)> {
    let t = w.terrain();
    let at = V3::new(fx(x), Fx::ZERO, fx(z));
    let near: Vec<Solid> = t.around(at, fx(1.0)).collect();
    let o = w.map_origin();
    let mut tops: Vec<(f64, Option<Solid>)> =
        vec![(f(t.relief_at(sim::atlas::lower_land(at.x, at.z))), None)];
    if tops[0].0 + f(o.y) < -0.6 {
        tops.clear();
    }
    for s in &near {
        if s.material == Material::Water {
            continue;
        }
        if s.outside_at(at.x, at.z, s.max.y).raw() == 0 {
            tops.push((f(s.max.y), Some(*s)));
        }
    }
    let land = f(t.relief_at(sim::atlas::lower_land(at.x, at.z)));
    tops.retain(|&(h, _)| {
        h >= land - 0.05
            && !near.iter().any(|s| {
                s.material != Material::Water
                    && f(s.min.y) < h + 1.7
                    && f(s.max.y) > h + 0.08
                    && s.outside_at(at.x, at.z, fx((h + 0.5).min(f(s.max.y))))
                        .raw()
                        < fx(0.3).raw()
            })
    });
    tops
}

fn samples(s: &Solid) -> Vec<(f64, f64)> {
    let (mx, mz) = s.middle();
    let (mx, mz) = (f(mx), f(mz));
    let mut v = vec![(mx, mz)];
    // the rim of the top, drawn in by 0.15 m
    for i in 0..48 {
        let a = i as f64 / 48.0 * std::f64::consts::TAU;
        let far = V3::new(fx(mx + a.cos() * 200.0), Fx::ZERO, fx(mz + a.sin() * 200.0));
        let (x, z) = s.nearest_on_top(far.x, far.z);
        let (x, z) = if matches!(s.shape, Shape::Box) {
            // ray from the middle to the box's outline
            let hx = f(s.max.x.sub(s.min.x)) / 2.0;
            let hz = f(s.max.z.sub(s.min.z)) / 2.0;
            let k = (hx / a.cos().abs().max(1e-6)).min(hz / a.sin().abs().max(1e-6));
            (mx + a.cos() * k, mz + a.sin() * k)
        } else {
            (f(x), f(z))
        };
        let (dx, dz) = (mx - x, mz - z);
        let d = (dx * dx + dz * dz).sqrt().max(1e-6);
        v.push((x + dx / d * 0.15f64.min(d), z + dz / d * 0.15f64.min(d)));
    }
    v
}

/// A lower spot to jump from and the point of the top jumped at, world metres.
type Pair = ((f64, f64, f64), (f64, f64, f64));

fn root(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

/// Jump from L (world) at U with a real body: true if she ends standing at U's height or higher.
fn body(w: &mut World, l: (f64, f64, f64), u: (f64, f64, f64)) -> bool {
    let (dx, dz) = (u.0 - l.0, u.2 - l.2);
    let d = (dx * dx + dz * dz).sqrt().max(1e-6);
    let (dx, dz) = (dx / d, dz / d);
    for back in [0.0, 0.7, 1.5, 3.0] {
        let (sx, sz) = (l.0 - dx * back, l.2 - dz * back);
        if back > 0.0 && !surfaces(w, sx, sz).iter().any(|s| (s.0 - l.1).abs() < 0.6) {
            continue;
        }
        for jump_at in [0, 6, 14, 24, 36, 50] {
            for steer in [0.0f64, -25.0, 25.0] {
                let start = surfaces(w, sx, sz)
                    .iter()
                    .map(|s| s.0)
                    .filter(|h| (h - l.1).abs() < 0.6)
                    .fold(l.1, f64::max);
                let p = &mut w.players[0];
                p.pos = V3::new(fx(sx), fx(start), fx(sz));
                p.vel = V3::ZERO;
                p.grounded = true;
                p.fall_over = p.pos.y;
                p.ledge = sim::state::Ledge::NONE;
                p.health = 1000;
                for fr in 0..300 {
                    let p = &w.players[0];
                    let (tx, tz) = (u.0 - f(p.pos.x), u.2 - f(p.pos.z));
                    let mut ang = tz.atan2(tx);
                    if fr < jump_at + 20 {
                        ang += steer.to_radians();
                    }
                    let aim = sim::math::atan2_turns(fx(ang.sin() * 100.0), fx(ang.cos() * 100.0))
                        .raw() as u16;
                    let hang = p.ledge.is_some();
                    let aim = if hang {
                        let n = p.ledge.edge.normal;
                        sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16
                    } else {
                        aim
                    };
                    let over = (tx * tx + tz * tz).sqrt() < 0.3 && f(p.pos.y) > u.1;
                    let mut bits = if over { 0 } else { Input::W };
                    if fr >= jump_at && fr < jump_at + 60 && !hang {
                        bits |= Input::SPACE;
                    }
                    w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
                    let p = &w.players[0];
                    if p.grounded && f(p.pos.y) > u.1 - 0.15 {
                        return true;
                    }
                    if p.grounded && fr > jump_at + 30 && !p.ledge.is_some() {
                        break;
                    }
                }
            }
        }
    }
    false
}

#[test]
fn a_novice_makes_every_step_that_stands_alone() {
    let mut w = novice();
    let o = w.map_origin();
    let (ox, oy, oz) = (f(o.x), f(o.y), f(o.z));
    let lo = V3::new(fx(-1150.0 - ox), Fx::ZERO, fx(-400.0 - oz));
    let hi = V3::new(fx(1150.0 - ox), Fx::ZERO, fx(1600.0 - oz));
    let mut solids: Vec<Solid> = Vec::new();
    for s in w.terrain().near(lo, hi) {
        if !solids.contains(&s) {
            solids.push(s);
        }
    }
    solids.retain(|s| s.material != Material::Water);
    let n = solids.len();
    let mut p: Vec<usize> = (0..n).collect();
    for i in 0..n {
        for j in i + 1..n {
            let (a, b) = (&solids[i], &solids[j]);
            if (f(a.max.y) - f(b.max.y)).abs() > 0.6 {
                continue;
            }
            let g = fx(0.4);
            if a.min.x.sub(g) > b.max.x
                || b.min.x.sub(g) > a.max.x
                || a.min.z.sub(g) > b.max.z
                || b.min.z.sub(g) > a.max.z
            {
                continue;
            }
            let (x, y) = (root(&mut p, i), root(&mut p, j));
            p[x] = y;
        }
    }
    // per platform: the least rise from anything near, and the pairs in the band
    struct P {
        easy: bool,
        pairs: Vec<Pair>,
    }
    let mut plats: HashMap<usize, P> = HashMap::new();
    let groups: Vec<usize> = (0..n).map(|i| root(&mut p, i)).collect();
    for i in 0..n {
        let s = solids[i];
        let g = groups[i];
        let top = f(s.max.y);
        for (ux, uz) in samples(&s) {
            if !surfaces(&w, ux, uz)
                .iter()
                .any(|h| (h.0 - top).abs() < 0.02)
            {
                continue;
            }
            let e = plats.entry(g).or_insert(P {
                easy: false,
                pairs: Vec::new(),
            });
            if e.easy {
                break;
            }
            for r in [0.45, 0.9, 1.5, 2.2, 3.0] {
                for k in 0..16 {
                    let a = k as f64 / 16.0 * std::f64::consts::TAU;
                    let (lx, lz) = (ux + a.cos() * r, uz + a.sin() * r);
                    for (h, ls) in surfaces(&w, lx, lz) {
                        if let Some(ls) = ls {
                            if let Some(j) = solids.iter().position(|q| *q == ls) {
                                if groups[j] == g {
                                    continue;
                                }
                            }
                        }
                        let rise = top - h;
                        if rise < 3.965 && rise > -3.0 {
                            e.easy = true;
                        } else if (3.965..=4.505).contains(&rise) {
                            e.pairs.push(((lx, h, lz), (ux, top, uz)));
                        }
                    }
                }
            }
        }
    }
    let mut out: Vec<(usize, &P)> = plats
        .iter()
        .filter(|(_, p)| !p.easy && !p.pairs.is_empty())
        .map(|(g, p)| (*g, p))
        .collect();
    out.sort_by_key(|a| a.0);
    let steps = out.len();
    let mut fails = Vec::new();
    for (g, pl) in out {
        let mut pairs = pl.pairs.clone();
        pairs.sort_by(|a, b| (a.1.1 - a.0.1).partial_cmp(&(b.1.1 - b.0.1)).unwrap());
        let step = (pairs.len() / 40).max(1);
        let made = pairs
            .iter()
            .step_by(step)
            .take(40)
            .any(|(l, u)| body(&mut w, *l, *u));
        let (l, u) = pairs[0];
        let s = solids[g];
        let (x, z) = s.middle();
        let (x, z) = (f(x) + ox, f(z) + oz);
        let left =
            s.material == Material::Wood && TRUNKS.iter().any(|t| (t.0 - x).hypot(t.1 - z) < 0.5);
        println!(
            "{} {:?} top ({x:.1}, {:.2}, {z:.1}) rise {:.2}",
            if made { "made " } else { "FAILS" },
            s.material,
            u.1 + oy,
            u.1 - l.1
        );
        if !made && !left {
            fails.push((x, u.1 + oy, z, u.1 - l.1));
        }
    }
    println!("{n} solids, {steps} steps, {} not made", fails.len());
    assert!(n > 2000, "only {n} solids looked at");
    assert!(
        fails.is_empty(),
        "steps a Novice cannot make (x, top, z, rise): {fails:?}"
    );
}

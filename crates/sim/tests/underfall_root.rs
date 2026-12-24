//! **The near trunk's shape** (`sim::underfall::root`): the solids stand
//! where the smooth face says.

use sim::arena::Solid;
use sim::underfall::root::{self, ROOTS};
use sim::{Fx, V3};

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

fn covered(solids: &[Solid], x: i32, z: i32, y: i32) -> bool {
    solids
        .iter()
        .any(|s| s.min.y <= cm(y) && s.max.y >= cm(y) && s.covers_at(cm(x), cm(z), cm(y), Fx::ZERO))
}

/// In the shaft's wood: nobody sees or reaches it.
fn buried(x: i32, z: i32, y: i32) -> bool {
    let (dx, dz) = (x - root::AXIS.0, z - root::AXIS.1);
    let turn = sim::math::atan2_turns(cm(dz), cm(dx)).raw() as u16;
    let d = ((dx as i64 * dx as i64 + dz as i64 * dz as i64) as u64).isqrt() as i32;
    d < root::shaft_radius(y, turn) + 100
}

#[test]
fn the_solids_stand_where_the_face_says() {
    let all = root::solids();
    println!("{} solids", all.len());
    let mut bad = Vec::new();
    // Highest over, deepest under the crest; furthest out, furthest in on
    // the flanks. Centimetres.
    let mut worst = [0; 4];
    let mut asked = 0u32;
    for (k, r) in ROOTS.iter().enumerate() {
        let mine = root::root_solids(k);
        println!("{}: {} solids", r.name, mine.len());
        let len = root::root_length(r);
        let mut s = 100;
        while s < len - 100 {
            // A cleft's two faces are walls on purpose.
            let (from, to, _) = r.cleft;
            if to > 0 && s > from - 500 && s < to + 500 {
                s += 100;
                continue;
            }
            let n = root::root_at(r, s);
            let (a, b) = (root::root_at(r, s - 50), root::root_at(r, s + 50));
            let d = V3::new(cm(b.x - a.x), Fx::ZERO, cm(b.z - a.z));
            let d = sim::math::wide_normalized(d);
            if n.crest > 0 && !buried(n.x, n.z, n.crest) {
                let top = mine
                    .iter()
                    .filter(|p| p.over(cm(n.x), cm(n.z), Fx::ZERO))
                    .map(|p| p.max.y)
                    .max_by_key(|y| y.raw())
                    .map_or(-9999, |y| (y.to_f32_for_render() * 100.0) as i32);
                asked += 1;
                worst[0] = worst[0].max(top - n.crest);
                worst[1] = worst[1].max(n.crest - top);
                if top - n.crest > 80 || n.crest - top > 20 {
                    bad.push(format!("{} at {s}: top {top}, crest {}", r.name, n.crest));
                }
            }
            for side in [-1, 1] {
                for tenths in [1, 3, 5, 7, 9] {
                    let y = n.crest * tenths / 10;
                    if y <= 0 {
                        continue;
                    }
                    let at = |o: i32| {
                        let o = cm(o * side);
                        let x = cm(n.x).sub(d.z.mul(o));
                        let z = cm(n.z).add(d.x.mul(o));
                        let back = |v: Fx| (v.to_f32_for_render() * 100.0) as i32;
                        (back(x), back(z))
                    };
                    let want = root::root_half(&n, y);
                    let (x, z) = at(want);
                    if buried(x, z, y) {
                        continue;
                    }
                    // The outermost covered point of its own solids.
                    let mut o = want + 400;
                    while o > 0 {
                        let (x, z) = at(o);
                        if covered(&mine, x, z, y) {
                            break;
                        }
                        o -= 5;
                    }
                    // How far that is from the smooth face, square to it.
                    let (x, z) = at(o);
                    let off = (0..=len / 25)
                        .map(|i| root::root_at(r, i * 25))
                        .filter(|m| m.crest >= y)
                        .map(|m| {
                            let (dx, dz) = ((x - m.x) as f64, (z - m.z) as f64);
                            (dx * dx + dz * dz).sqrt() as i32 - root::root_half(&m, y)
                        })
                        .min()
                        .unwrap_or(9999);
                    asked += 1;
                    worst[2] = worst[2].max(off);
                    worst[3] = worst[3].max(-off);
                    if !(-80..=80).contains(&off) {
                        bad.push(format!("{} at {s} side {side} y {y}: {off}", r.name));
                    }
                }
            }
            s += 100;
        }
    }
    println!(
        "crest: {} cm over, {} under; flanks: {} out, {} in",
        worst[0], worst[1], worst[2], worst[3]
    );
    println!("{} of {asked} samples over 0.8 m off", bad.len());
    // Under one in a hundred, at the steep spurs, the tips and the outer
    // corner of a bend (`docs/world/trunk25`, "what may stand proud").
    assert!(bad.len() as u32 * 100 < asked, "{}", bad.join("\n"));
    assert!(
        worst[0] <= 230 && worst[2] <= 65 && worst[3] <= 350,
        "{worst:?}"
    );
}

//! **A fall on the main line costs time, not the run** (round 13, LINE;
//! `docs/world/line13/README.md`). Every stone of the main line, every edge:
//! the real Novice walks off it in eight directions, at rest and at a run,
//! and comes down in the world's own physics. What it lands on is read off
//! (deep water, or a stone of the line), and what the fall cost.
//!
//! `LINE_FALLS=1 cargo test --release -p sim --test underfall_line_falls -- --nocapture`
//! prints the table.

use sim::arena::ArenaId;
use sim::underfall::course::{self, Stand};
use sim::{Class, Fx, Input, V3, World, valley};

fn novice() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[0].kit = sim::salvage::Carry::novice();
    // The Brackenmaw on its loop is no part of the question.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn cmf(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}
fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// Is the point inside the stand's outline (centimetres)?
fn inside(s: &Stand, x: i32, z: i32) -> bool {
    let poly = s.poly();
    let (x, z) = (x as i64, z as i64);
    let mut c = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, zi) = poly[i];
        let (xj, zj) = poly[j];
        if (zi > z) != (zj > z) && x < (xj - xi) * (z - zi) / (zj - zi) + xi {
            c = !c;
        }
        j = i;
    }
    c
}

/// Is the point on the stand, or within a body's reach of its edge (centimetres)?
fn on_it(s: &Stand, x: i32, z: i32) -> bool {
    if inside(s, x, z) {
        return true;
    }
    let poly = s.poly();
    let n = poly.len();
    let (px, pz) = (x as i64, z as i64);
    (0..n).any(|i| {
        let (ax, az) = poly[i];
        let (bx, bz) = poly[(i + 1) % n];
        let (dx, dz) = (bx - ax, bz - az);
        let len2 = (dx * dx + dz * dz).max(1);
        let t = (((px - ax) * dx + (pz - az) * dz) * 1000 / len2).clamp(0, 1000);
        let (cx, cz) = (ax + dx * t / 1000, az + dz * t / 1000);
        (px - cx).pow(2) + (pz - cz).pow(2) <= 55 * 55
    })
}

/// Where a fall landed.
#[derive(Clone, Debug)]
pub struct Landing {
    pub stone: usize,
    pub dir: usize,
    pub run: bool,
    pub at: (i32, i32, i32),
    pub drop: i32,
    pub lost: i32,
    pub dead: bool,
    pub water: bool,
    /// The line stone stood on, when there is one.
    pub on: Option<usize>,
    /// A stone of the line is under the landing but the body is not on it, or
    /// it stopped on something that is neither stone nor water.
    pub strand: bool,
    /// A stone of a bonus branch stood on.
    pub branch: bool,
}

const DIRS: usize = 8;
/// A stumble off an edge: a step's momentum outward, cm/s.
const STUMBLE: i32 = 250;

/// The Novice walks off `line[k]` toward `dir` (a bearing in eighths), at
/// rest or running, and falls.
pub fn fall_off(k: usize, dir: usize, run: bool) -> Landing {
    let c = course::course();
    let s = c.stands[c.line[k]];
    let mut w = novice();
    let o = w.map_origin();
    let ang = Fx::ratio(dir as i32, DIRS as i32);
    let (sn, cs) = (sim::fixed::sin_turns(ang), sim::fixed::cos_turns(ang));
    let (dx, dz) = (cmf(cs).clamp(-100, 100), cmf(sn));
    // First stand on the middle, so the body's fall starts from this stone.
    let place = |w: &mut World, x: i32, y: i32, z: i32, vx: i32, vz: i32, grounded: bool| {
        let p = &mut w.players[0];
        p.pos = V3::new(m(x).sub(o.x), m(y).sub(o.y), m(z).sub(o.z));
        p.vel = V3::new(m(vx), Fx::ZERO, m(vz));
        p.grounded = grounded;
        p.health = 1000;
    };
    place(&mut w, s.at.0, s.top + 2, s.at.1, 0, 0, true);
    for _ in 0..3 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    // At rest: put just past the edge. Walking: start from the middle with the stick held toward
    // the edge and kept held all the way down (a hand that has missed a hop and still pushes on).
    let start = s.top;
    let mut still = 0;
    let mut least = 1000;
    let mut last_seen = (0, 0, 0);
    let mut died_at: Option<(i32, i32, i32)> = None;
    // At rest: just past the edge. Stumbling: the same place with a step's momentum outward.
    let mut r = 0;
    while inside(&s, s.at.0 + dx * r / 100, s.at.1 + dz * r / 100) && r < 3000 {
        r += 10;
    }
    r += 90;
    let v = if run { STUMBLE } else { 0 };
    place(
        &mut w,
        s.at.0 + dx * r / 100,
        s.top,
        s.at.1 + dz * r / 100,
        dx * v / 100,
        dz * v / 100,
        false,
    );
    let mut left_stone = true;
    for _ in 0..1400 {
        // The second fighter only idles at the Lip, and the round ends if it dies, which
        // would stand the faller back up in mid-air.
        w.players[1].health = 1000;
        w.advance([Input::new(0), Input::new(0)]);
        let p = &w.players[0];
        least = least.min(p.health);
        let here = (
            cmf(p.pos.x.add(o.x)),
            cmf(p.pos.y.add(o.y)),
            cmf(p.pos.z.add(o.z)),
        );
        if here.2 >= 40000 {
            last_seen = here;
        } else {
            died_at = Some(last_seen);
            break;
        }
        if !p.grounded {
            left_stone = true;
        }
        if !left_stone {
            continue;
        }
        let ground = w.terrain();
        // The first landing is the fall: on a stone, or in the water.
        if sim::water::afloat(p, &ground) {
            still += 1;
            if still > 12 {
                break;
            }
        } else if p.grounded {
            break;
        }
    }
    let p = &w.players[0];
    let ground = w.terrain();
    let water = sim::water::afloat(p, &ground);
    let at = died_at.unwrap_or((
        cmf(p.pos.x.add(o.x)),
        cmf(p.pos.y.add(o.y)),
        cmf(p.pos.z.add(o.z)),
    ));
    let dead = least <= 0 || died_at.is_some();
    let mut on = None;
    let mut foot = false;
    for (i, st) in c.stands.iter().enumerate() {
        if !c.line.contains(&i) && (at.1 - st.top).abs() <= 80 && on_it(st, at.0, at.2) {
            foot = true;
        }
    }
    for (i, &si) in c.line.iter().enumerate() {
        let t = &c.stands[si];
        if (at.1 - t.top).abs() <= 80 && on_it(t, at.0, at.2) {
            on = Some(i);
        }
    }
    // A surfaced swimmer is floated onto a stop up to 0.8 m over the surface
    // by the Engine; the water is what counts here.
    let branch = c
        .branches
        .iter()
        .flat_map(|b| b.levels.iter().flatten())
        .any(|&i| (at.1 - c.stands[i].top).abs() <= 80 && on_it(&c.stands[i], at.0, at.2));
    let strand = !water && on.is_none() && !(foot && !dead);
    Landing {
        stone: k,
        dir,
        run,
        at,
        drop: start - at.1,
        lost: 1000 - least.max(0),
        dead,
        water,
        on,
        strand,
        branch,
    }
}

pub fn all() -> Vec<Landing> {
    let n = course::course().line.len();
    let mut out = Vec::new();
    for k in 0..n {
        for dir in 0..DIRS {
            for run in [false, true] {
                out.push(fall_off(k, dir, run));
            }
        }
    }
    out
}

#[test]
fn measure() {
    if std::env::var("LINE_FALLS").is_err() {
        return;
    }
    let c = course::course();
    let all = all();
    let mut worst: Vec<&Landing> = all.iter().collect();
    worst.sort_by_key(|l| -l.lost);
    println!("line stones: {}", c.line.len());
    for l in worst.iter().take(25) {
        let s = &c.stands[c.line[l.stone]];
        println!(
            "stone {} ({},{}) top {} dir {} run {}: landed {:?} drop {} lost {} water {} on {:?}",
            l.stone, s.at.0, s.at.1, s.top, l.dir, l.run, l.at, l.drop, l.lost, l.water, l.on
        );
    }
    let class = |l: &Landing| {
        if l.dead {
            'D'
        } else if l.water {
            if l.lost >= 150 { 'w' } else { 'W' }
        } else if l.on.is_some() {
            'L'
        } else {
            'F'
        }
    };
    for run in [false, true] {
        let mine: Vec<&Landing> = all.iter().filter(|l| l.run == run).collect();
        println!(
            "{}: {} falls, {} heavy, {} dead, {} water",
            if run { "stumbled" } else { "at rest" },
            mine.len(),
            mine.iter().filter(|l| l.lost >= 150 || l.dead).count(),
            mine.iter().filter(|l| l.dead).count(),
            mine.iter().filter(|l| l.water).count()
        );
    }
    for cl in ['W', 'w', 'L', 'F', 'D'] {
        let n = all.iter().filter(|l| class(l) == cl).count();
        let heavy = all
            .iter()
            .filter(|l| class(l) == cl && l.lost >= 150)
            .count();
        println!("class {cl}: {n} falls, {heavy} heavy");
    }
    let strands = all.iter().filter(|l| l.strand).count();
    let heavy = all.iter().filter(|l| l.lost >= 150).count();
    let dead = all.iter().filter(|l| l.dead).count();
    println!(
        "falls {} heavy(>=150hp) {} strand {} dead {}",
        all.len(),
        heavy,
        strands,
        dead
    );
    for k in 0..c.line.len() {
        let mine: Vec<&Landing> = all.iter().filter(|l| l.stone == k).collect();
        let w = mine.iter().map(|l| l.lost).max().unwrap();
        let wet = mine.iter().filter(|l| l.water).count();
        let s = &c.stands[c.line[k]];
        println!(
            "  {k:2} ({:5},{:5}) top {:5} worst {:4} water {:2}/{}",
            s.at.0,
            s.at.1,
            s.top,
            w,
            wet,
            mine.len()
        );
    }
}

#[test]
fn water_map() {
    if std::env::var("LINE_MAP").is_err() {
        return;
    }
    let w = novice();
    let g = w.terrain();
    let o = w.map_origin();
    let (x0, x1, z0, z1) = (-4000, 4400, 51000, 61000);
    let mut z = z0;
    while z <= z1 {
        let mut row = String::new();
        let mut x = x0;
        while x <= x1 {
            let d = g.water_depth_at(sim::atlas::lower_land(m(x).sub(o.x), m(z).sub(o.z)));
            let ch = match d {
                None => '.',
                Some(d) => {
                    let c = cmf(d);
                    if c < 50 {
                        '1'
                    } else if c < 100 {
                        '2'
                    } else if c < 200 {
                        '3'
                    } else if c < 300 {
                        '4'
                    } else {
                        '5'
                    }
                }
            };
            row.push(ch);
            x += 200;
        }
        println!("{z:6} {row}");
        z += 400;
    }
}

#[test]
fn where_they_land() {
    if std::env::var("LINE_LAND").is_err() {
        return;
    }
    let all = all();
    println!("water {}", all.iter().filter(|l| l.water).count());
    let mut other: Vec<&Landing> = all.iter().filter(|l| !l.water && l.on.is_none()).collect();
    other.sort_by_key(|l| (l.at.1, l.at.0));
    for l in other.iter().step_by(12) {
        println!(
            "stone {} dir {} run {}: {:?} lost {}",
            l.stone, l.dir, l.run, l.at, l.lost
        );
    }
}

#[test]
fn one_stone() {
    let Ok(k) = std::env::var("LINE_STONE") else {
        return;
    };
    let k: usize = k.parse().unwrap();
    let c = course::course();
    let s = c.stands[c.line[k]];
    println!("stone {k} at {:?} top {} {:?}", s.at, s.top, s.form);
    for dir in 0..DIRS {
        for run in [false, true] {
            let l = fall_off(k, dir, run);
            println!(
                "  dir {dir} run {run}: {:?} drop {} lost {} dead {} water {} on {:?} strand {}",
                l.at, l.drop, l.lost, l.dead, l.water, l.on, l.strand
            );
        }
    }
}

#[test]
fn damage_curve() {
    if std::env::var("LINE_CURVE").is_err() {
        return;
    }
    let mut best: std::collections::BTreeMap<i32, (i32, i32)> = Default::default();
    for l in all().iter().filter(|l| l.on.is_some() && !l.dead) {
        let e = best.entry(l.drop / 100).or_insert((9999, 0));
        e.0 = e.0.min(l.lost);
        e.1 = e.1.max(l.lost);
    }
    for (d, (lo, hi)) in best {
        println!("drop {d} m: lost {lo}..{hi}");
    }
}

#[test]
fn the_low_stones() {
    if std::env::var("LINE_LOW").is_err() {
        return;
    }
    let c = course::course();
    for (i, s) in c.stands.iter().enumerate() {
        if c.line.contains(&i) || s.top > 3000 {
            continue;
        }
        println!(
            "{i:3} {:?} ({},{}) top {} {:?}",
            s.sort, s.at.0, s.at.1, s.top, s.form
        );
    }
}

#[test]
fn the_coil() {
    if std::env::var("LINE_COIL").is_err() {
        return;
    }
    let c = course::course();
    let ev = |k: &str, d: i32| -> i32 {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let ax = (ev("XAX", course::AXIS.0), ev("XAZ", course::AXIS.1));
    for (k, &i) in c.line.iter().enumerate() {
        let s = &c.stands[i];
        let (dx, dz) = ((s.at.0 - ax.0) as i64, (s.at.1 - ax.1) as i64);
        let r = (dx * dx + dz * dz).isqrt();
        let a = sim::math::atan2_turns(
            Fx::from_raw((dz as i32) << 4),
            Fx::from_raw((dx as i32) << 4),
        )
        .raw()
        .rem_euclid(65536)
            * 360
            / 65536;
        println!(
            "{k:2} top {:5} ang {a:3} rho {r:4} {:?} {:?}",
            s.top, s.sort, s.form
        );
    }
}

#[test]
fn free_water() {
    if std::env::var("LINE_FREE").is_err() {
        return;
    }
    let c = course::course();
    let low: Vec<&Stand> = c
        .stands
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            !c.line.contains(i) && s.top < 2500 && !matches!(s.sort, course::Sort::Spire)
        })
        .map(|(_, s)| s)
        .collect();
    let mut best = vec![];
    let mut x = -2200;
    while x <= 2400 {
        let mut z = 56000;
        while z <= 57800 {
            let under = low
                .iter()
                .filter(|s| {
                    let d = (((s.at.0 - x) as i64).pow(2) + ((s.at.1 - z) as i64).pow(2)).isqrt()
                        as i32;
                    d < std::env::var("XFOOT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1000)
                        + s.radius_at(s.top)
                })
                .count();
            best.push((under, x, z));
            z += 100;
        }
        x += 100;
    }
    best.sort();
    for b in best
        .iter()
        .filter(|b| b.1 >= -2000 && b.1 <= 2200 && b.2 >= 55000 && b.2 <= 57600)
        .take(40)
    {
        println!("free {:?}", b);
    }
}
#[test]
fn swim_depth() {
    println!(
        "swim from {} cm, float {} cm",
        cmf(sim::tuning::water_swim_from()),
        cmf(sim::tuning::water_float())
    );
}

#[test]
fn the_dead() {
    if std::env::var("LINE_DEAD").is_err() {
        return;
    }
    let c = course::course();
    let all = all();
    let mut v: Vec<&Landing> = all.iter().filter(|l| l.dead || l.lost >= 150).collect();
    v.sort_by_key(|l| (l.at.2 / 300, l.at.0 / 300));
    let w = novice();
    let g = w.terrain();
    let o = w.map_origin();
    for l in v
        .iter()
        .filter(|l| std::env::var("LINE_RUN").is_ok() == l.run)
    {
        let depth = g
            .water_depth_at(sim::atlas::lower_land(
                m(l.at.0).sub(o.x),
                m(l.at.2).sub(o.z),
            ))
            .map_or(-1, cmf);
        let s = &c.stands[c.line[l.stone]];
        let under = c
            .stands
            .iter()
            .enumerate()
            .filter(|(i, st)| {
                !c.line.contains(i) && (l.at.1 - st.top).abs() <= 120 && on_it(st, l.at.0, l.at.2)
            })
            .map(|(i, st)| format!("{:?}#{i}", st.sort))
            .next()
            .unwrap_or_default();
        let ln = c.line.iter().position(|&i| {
            (l.at.1 - c.stands[i].top).abs() <= 120 && on_it(&c.stands[i], l.at.0, l.at.2)
        });
        println!(
            "dead from stone {} top {} dir {} run {}: at ({}, {}, {}) water {} under {} line {:?}",
            l.stone, s.top, l.dir, l.run, l.at.0, l.at.1, l.at.2, depth, under, ln
        );
    }
}

/// The stones of the line past the lead-in, which run over the deep water.
fn coil_from() -> usize {
    course::LEAD
}

/// The direction (in eighths of a turn) nearest the bearing from one stone toward another.
fn toward(a: (i32, i32), b: (i32, i32)) -> usize {
    let t = sim::math::atan2_turns(m(b.1 - a.1), m(b.0 - a.0))
        .raw()
        .rem_euclid(65536) as i64;
    (((t * 8 + 32768) / 65536) % 8) as usize
}

/// A landing that is the line's own: deep water or a stone of the line (a bonus branch, which may
/// still hurt, the owner's call).
fn own(l: &Landing) -> bool {
    l.water || l.on.is_some()
}

fn fine(l: &Landing) -> bool {
    !l.dead && l.lost < 150 && own(l)
}

/// **A slip off any stone of the line past the lead-in, in any of eight directions: whatever it
/// comes down on (deep water, a stone of the line, anything else) costs under 150 hp and kills
/// nothing.** (Round 13 allowed up to 70 of these on the foot's rock at any cost.)
#[test]
fn a_slip_off_the_coil_costs_time_not_the_run() {
    // The old climb's: `underfall_seam` asks every way off the new one. For the coordinator to rule
    // (`docs/world/climb25/README.md`); it runs with `seam::LAID` false.
    if sim::underfall::seam::LAID {
        return;
    }
    let c = course::course();
    let (mut bad, mut rock) = (Vec::new(), 0);
    for k in coil_from()..c.line.len() {
        for dir in 0..DIRS {
            let l = fall_off(k, dir, false);
            rock += usize::from(!own(&l));
            if l.dead || l.lost >= 150 {
                bad.push(format!(
                    "stone {k} top {} dir {dir}: landed {:?}, drop {}, lost {}, dead {}, water {}",
                    c.stands[c.line[k]].top, l.at, l.drop, l.lost, l.dead, l.water
                ));
            }
        }
    }
    println!(
        "{rock} slips of {} came down on neither water nor the line, none hurt",
        (c.line.len() - coil_from()) * DIRS
    );
    assert!(bad.is_empty(), "{} falls:\n{}", bad.len(), bad.join("\n"));
}

/// **A hop that comes up short is the fall that is made**: a stumble toward the next stone, and
/// back toward the last, off every stone of the coil: what is the line's own is fine.
#[test]
fn a_short_hop_off_the_coil_is_not_the_end_of_the_run() {
    // The old climb's: `underfall_seam` asks every way off the new one. For the coordinator to rule
    // (`docs/world/climb25/README.md`); it runs with `seam::LAID` false.
    if sim::underfall::seam::LAID {
        return;
    }
    let c = course::course();
    let from = coil_from();
    let mut bad = Vec::new();
    for k in from.max(1)..c.line.len() - 1 {
        let (a, b) = (c.stands[c.line[k]].at, c.stands[c.line[k + 1]].at);
        let p = c.stands[c.line[k - 1]].at;
        for dir in [toward(a, b), toward(a, p)] {
            let l = fall_off(k, dir, true);
            if own(&l) && !fine(&l) {
                bad.push(format!(
                    "stone {k} top {} dir {dir}: landed {:?}, drop {}, lost {}, dead {}",
                    c.stands[c.line[k]].top, l.at, l.drop, l.lost, l.dead
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{} falls:\n{}", bad.len(), bad.join("\n"));
}

/// **The lead-in, said plainly**: the stones from the lookout to the coil stand low over the
/// foot's boulders, and a fall off them is the worst there is, which is still no death.
#[test]
fn a_slip_off_the_lead_in_is_a_fall_and_no_more() {
    let c = course::course();
    for k in 0..coil_from() {
        for dir in 0..DIRS {
            let l = fall_off(k, dir, false);
            assert!(
                !l.dead && l.lost < 450,
                "stone {k} dir {dir}: lost {} dead {}",
                l.lost,
                l.dead
            );
        }
    }
    assert!(coil_from() <= 3, "the lead-in is {} stones", coil_from());
    assert!(c.stands[c.line[coil_from()]].top < 4000);
}

/// How many stones a window of the line's variety is asked over (about two
/// of the old coil's laps).
const WINDOW: usize = 14;

/// **The line is fallen rock, not a made stair** (round 14). Over any
/// [`WINDOW`] stones past the lead-in: their distances from the middle of
/// where the line wanders differ by 5 m or more (the coil's own: under 3 m,
/// its knobs' whole play), the sharpest and gentlest swing between hops by a
/// third of a turn or more (the coil: the same swing each hop), the rises by
/// 15 cm or more (a weak one: the coil's rises varied too) and the widest reaches from a middle by 1.2 m or more. And
/// no lap repeats: at no period of 2 to 24 stones does more than a third of
/// the line stand within 1.5 m, in the plan, of the stone that period before
/// (the coil: all of it, at 7).
#[test]
fn the_line_is_not_regular() {
    // The old climb's: `underfall_seam` asks every way off the new one. For the coordinator to rule
    // (`docs/world/climb25/README.md`); it runs with `seam::LAID` false.
    if sim::underfall::seam::LAID {
        return;
    }
    let c = course::course();
    let line: Vec<&Stand> = c.line[course::LEAD..]
        .iter()
        .map(|&i| &c.stands[i])
        .collect();
    let apart = |a: (i32, i32), b: (i32, i32)| {
        (((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2)).isqrt() as i32
    };
    let range = |v: &[i32]| v.iter().max().unwrap() - v.iter().min().unwrap();
    let across = |s: &Stand| {
        s.poly()
            .iter()
            .map(|p| apart(s.at, (p.0 as i32, p.1 as i32)))
            .max()
            .unwrap()
    };
    let heading = |a: &Stand, b: &Stand| {
        sim::math::atan2_turns(m(b.at.1 - a.at.1), m(b.at.0 - a.at.0))
            .raw()
            .rem_euclid(65536)
    };
    let mut least = [i32::MAX; 4];
    for w in line.windows(WINDOW) {
        let radius: Vec<i32> = w.iter().map(|s| apart(s.at, course::AXIS)).collect();
        let swing: Vec<i32> = w
            .windows(3)
            .map(|t| (heading(t[1], t[2]) - heading(t[0], t[1]) + 32768).rem_euclid(65536) - 32768)
            .collect();
        let rise: Vec<i32> = w.windows(2).map(|p| p[1].top - p[0].top).collect();
        let size: Vec<i32> = w.iter().map(|s| across(s)).collect();
        for (l, v) in least.iter_mut().zip([&radius, &swing, &rise, &size]) {
            *l = (*l).min(range(v));
        }
    }
    let mut worst = (0, 0);
    for p in 2..=24 {
        let near = (p..line.len())
            .filter(|&i| apart(line[i].at, line[i - p].at) < 150)
            .count();
        let share = near * 100 / (line.len() - p);
        if share > worst.0 {
            worst = (share, p);
        }
    }
    println!(
        "least spread in {WINDOW}: radius {} cm, swing {}/65536, rise {} cm, size {} cm; \
         most repeated: {}% at period {}",
        least[0], least[1], least[2], least[3], worst.0, worst.1
    );
    assert!(least[0] >= 500, "radius spread {}", least[0]);
    assert!(least[1] >= 65536 / 3, "swing spread {}", least[1]);
    assert!(least[2] >= 15, "rise spread {}", least[2]);
    assert!(least[3] >= 120, "size spread {}", least[3]);
    assert!(worst.0 <= 33, "{}% repeat at period {}", worst.0, worst.1);
}

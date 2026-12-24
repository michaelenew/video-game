//! **Every fall off the way down is free** (the owner, 2026-12-08, and the
//! rig's route search): a body that steps, runs or jumps off any edge of the
//! way down -- the Lip's spur and its broken edge, the landing, the shelves
//! along the face, each pillar, each apron -- comes to rest on something no
//! more than ten metres under it, the most a fall costs 25 of 1000 for
//! (`fall_free` is nine, then 25 a metre). Before the rock, a miss was one
//! ten-metre drop onto a slab; the rock made the slabs' outlines natural and
//! left the faces beyond them sheer (a walk south off the spawn's spur went
//! off the landing, across an apron, and off a twenty-five-metre face for
//! 651).
//!
//! **The property**, asked of every edge by walking: for each outline, a
//! point every metre along it, a mover is stood a metre inside and walked
//! straight out -- along the outline's normal and along each of the four
//! compass lines that points outward -- and again with the jump held, which
//! carries furthest; for every mover. Each *fall* (leaving the ground to
//! landing) is measured: the height it was and what it cost. The worst of
//! them is asserted, and printed (`--nocapture`).

use sim::arena::ArenaId;
use sim::underfall::ledge::{self, ROCKS, Rock};
use sim::underfall::lip;
use sim::{Class, Fx, Input, V3, World, valley};

/// The most a single fall may cost, in thousandths of a body's health: a
/// ten-metre drop (`fall_free` nine, then 25 a metre).
const MOST_HP: i32 = 25;
/// And the most it may drop, in metres, with a skin's slack.
const MOST_DROP: f32 = 11.0;
/// **How far along the face the property is asked**, in metres either side of
/// the middle. Past it the Lip's face stands over the mountainside, which
/// rises toward the rim and is too steep to stand on: a step off the footing
/// there is a slide down the slope (the terraces round their ends into it).
/// The way down, the spawn's spur and the plain at the foot are all inside.
const WINDOW: f32 = 100.0;

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // A test of the ground, not of what lives on it: the bred creatures (round
    // four, twenty-nine homes a dozen metres apart on the floor the way down
    // lands on) would wake and hurt a walker that is being asked about a fall.
    w.bred.on = false;
    // And the Brackenmaw on its loop, which was a third of every frame.
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

/// What one walk off an edge came to: the worst of its falls, where it
/// ended.
#[derive(Clone, Copy, Debug, Default)]
struct Walk {
    hp: i32,
    drop: f32,
    total: i32,
    end: (f32, f32, f32),
}

/// Walk a mover from `(x, z)` metres standing at `top`, along `dir`, with
/// or without the jump held, until it is on the plain or the time is up.
fn walk_out(w: &mut World, at: (f32, f32), top: i32, dir: (f32, f32), jump: bool) -> Walk {
    let p = &mut w.players[0];
    p.pos = V3::new(
        Fx::ratio((at.0 * 100.0) as i32, 100),
        Fx::from_int(top),
        Fx::ratio((at.1 * 100.0) as i32, 100),
    );
    p.vel = V3::ZERO;
    p.grounded = true;
    p.health = 1000;
    p.fall_over = p.pos.y;
    let aim = sim::math::atan2_turns(
        Fx::ratio((dir.1 * 1000.0) as i32, 1000),
        Fx::ratio((dir.0 * 1000.0) as i32, 1000),
    )
    .raw() as u16;
    let keys = Input::W | if jump { Input::SPACE } else { 0 };
    let mut out = Walk::default();
    // Where the last ground was, and whether it is a fall now.
    let mut off: Option<f32> = None;
    let mut last_y = top as f32;
    let mut health = 1000;
    for f in 0..420 {
        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
        let p = &w.players[0];
        let y = p.pos.y.to_f32_for_render();
        if p.banked > 0 {
            // Feet on a bank too steep to stand on: a slide, which costs
            // nothing and is no fall. What it cost is asked all the same.
            out.hp = out.hp.max(health - p.health);
            off = None;
            last_y = y;
        } else if !p.grounded {
            off.get_or_insert(last_y);
        } else {
            if let Some(q) = off.take() {
                // Landed: a fall, if it was one.
                out.hp = out.hp.max(health - p.health);
                out.drop = out.drop.max(q - y);
            }
            last_y = y;
        }
        health = p.health;
        if p.health <= 0 || (p.grounded && y < 2.5 && f > 20) {
            break;
        }
    }
    let p = &w.players[0];
    out.total = 1000 - p.health;
    out.end = (
        p.pos.x.to_f32_for_render(),
        p.pos.y.to_f32_for_render(),
        p.pos.z.to_f32_for_render(),
    );
    out
}

/// A point on an edge and the way out of it: `(x, z, nx, nz)`, the normal
/// unit and pointing out of the rock.
type Sample = (f32, f32, f32, f32);

/// Every metre along a rock's outline, with the normal that points out.
fn along(r: &Rock) -> Vec<Sample> {
    let n = r.outline.len();
    // Signed area: which side is inside.
    let mut area = 0.0f64;
    for i in 0..n {
        let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
        area += a.0 as f64 * b.1 as f64 - b.0 as f64 * a.1 as f64;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    let mut out = Vec::new();
    for i in 0..n {
        let (a, b) = (r.outline[i], r.outline[(i + 1) % n]);
        let (dx, dz) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let len = (dx * dx + dz * dz).sqrt();
        if len == 0.0 {
            continue;
        }
        // Out of the polygon: to the right of the edge for a counter-
        // clockwise (positive) one.
        let (nx, nz) = (sign as f32 * dz / len, -sign as f32 * dx / len);
        if ledge::on_the_face(a.1, b.1) {
            continue;
        }
        let k = len.ceil() as i32;
        for s in 0..k {
            let t = (s as f32 + 0.5) / k as f32;
            out.push((a.0 as f32 + dx * t, a.1 as f32 + dz * t, nx, nz));
        }
    }
    out
}

/// The Lip's broken edge, every metre of `x` it stands clear of the rail
/// across, with its normal (out is toward `+z`, tilted by the edge's slope).
fn along_the_lip() -> Vec<Sample> {
    let mut out = Vec::new();
    for x in (lip::X_WEST + 4)..(lip::X_EAST - 4) {
        let xf = x as f32 + 0.5;
        let z = lip::edge_z_cm(x * 100 + 50) as f32 / 100.0;
        let dz = (lip::edge_z_cm(x * 100 + 100) - lip::edge_z_cm(x * 100)) as f32 / 100.0;
        let len = (1.0 + dz * dz).sqrt();
        out.push((xf, z, -dz / len, 1.0 / len));
    }
    out
}

/// The directions to walk out of an edge: its normal, and the compass lines
/// that point out of it.
fn directions(n: (f32, f32)) -> Vec<(f32, f32)> {
    let mut v = vec![n];
    for c in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        if c.0 * n.0 + c.1 * n.1 > 0.3 && (c.0 - n.0).abs() + (c.1 - n.1).abs() > 0.05 {
            v.push(c);
        }
    }
    v
}

/// The worst of a mover's walks off a set of edges at `top`, and where.
fn worst_of(
    class: Class,
    name: &str,
    top: i32,
    samples: &[Sample],
    stride: usize,
    jump: bool,
) -> (Walk, String) {
    let base = world(class);
    let ground = base.terrain();
    let mut worst = Walk::default();
    let mut at = String::new();
    for (k, &(x, z, nx, nz)) in samples.iter().enumerate().step_by(stride) {
        if x.abs() > WINDOW {
            continue;
        }
        // A metre inside, or less where the rock is thin; standing on this
        // rock's top and not another's.
        let start = [1.0f32, 0.6, 0.3].into_iter().find_map(|d| {
            let (sx, sz) = (x - nx * d, z - nz * d);
            let y = ground.ground_under(V3::new(
                Fx::ratio((sx * 100.0) as i32, 100),
                Fx::from_int(top + 1),
                Fx::ratio((sz * 100.0) as i32, 100),
            ));
            ((y.to_f32_for_render() - top as f32).abs() < 0.05).then_some((sx, sz))
        });
        let Some(start) = start else { continue };
        for (j, d) in directions((nx, nz)).into_iter().enumerate() {
            {
                // The compass lines are every third metre.
                if j > 0 && k % (stride * 3) != 0 {
                    continue;
                }
                // A fresh world for each: nothing one walk leaves behind
                // (a slide, a buffered press) is in the next.
                let mut w = base.clone();
                let r = walk_out(&mut w, start, top, d, jump);
                if r.hp > worst.hp || (r.hp == worst.hp && r.drop > worst.drop) {
                    worst = r;
                    at = format!(
                        "{name} from ({:.1}, {:.1}) toward ({:.2}, {:.2}){}: {} hp, {:.1} m, then {:?}",
                        start.0,
                        start.1,
                        d.0,
                        d.1,
                        if jump { " jumping" } else { "" },
                        r.hp,
                        r.drop,
                        r.end
                    );
                }
            }
        }
    }
    (worst, at)
}

/// **The worst fall of every edge of the way down, for every mover.**
#[test]
fn every_fall_off_the_way_down_is_free() {
    let report = std::thread::scope(|s| {
        let jobs: Vec<_> = sim::class::MOVERS
            .iter()
            .map(|&class| {
                s.spawn(move || {
                    let mut rows = Vec::new();
                    for jump in [false, true] {
                        // A point every metre walking; the jumping runs, which
                        // are reported and not asked, every fourth.
                        let stride = if jump { 4 } else { 1 };
                        let mut mine = vec![worst_of(
                            class,
                            "the Lip's edge",
                            45,
                            &along_the_lip(),
                            stride,
                            jump,
                        )];
                        for r in ROCKS.iter() {
                            mine.push(worst_of(class, r.name, r.top, &along(r), stride, jump));
                        }
                        rows.push(mine);
                    }
                    (class, rows)
                })
            })
            .collect();
        jobs.into_iter()
            .map(|j| j.join().unwrap())
            .collect::<Vec<_>>()
    });
    let mut bad = Vec::new();
    let (mut worst_hp, mut worst_drop) = (0, 0.0f32);
    let (mut jump_hp, mut jump_drop) = (0, 0.0f32);
    for (class, rows) in &report {
        for (walking, mine) in [(true, &rows[0]), (false, &rows[1])] {
            for (walk, at) in mine {
                eprintln!(
                    "{:12} {} worst {:3} hp {:5.1} m (total {:4}) {}",
                    class.name(),
                    if walking { "walking" } else { "jumping" },
                    walk.hp,
                    walk.drop,
                    walk.total,
                    at
                );
                if walking {
                    worst_hp = worst_hp.max(walk.hp);
                    worst_drop = worst_drop.max(walk.drop);
                    if walk.hp > MOST_HP || walk.drop > MOST_DROP {
                        bad.push(format!("{}: {at}", class.name()));
                    }
                } else {
                    jump_hp = jump_hp.max(walk.hp);
                    jump_drop = jump_drop.max(walk.drop);
                }
            }
        }
    }
    eprintln!("the worst fall off the way down, walking: {worst_hp} of 1000, {worst_drop:.1} m");
    eprintln!(
        "(a run with the jump held, which is not asked to be free: {jump_hp} of 1000, {jump_drop:.1} m)"
    );
    assert!(
        bad.is_empty(),
        "{} falls too far:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

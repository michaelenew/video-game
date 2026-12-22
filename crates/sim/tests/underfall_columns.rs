//! **The Underfall's tree columns** (`sim::underfall::columns`, the owner,
//! 2026-12-16: "trees as columns", up by jumping and dashing). A few of the
//! tallest dry trees have a spiral of branches up the trunk and a perch at
//! the top.
//!
//! The rule is asked of the data (a rise of no more than 3.5 m, a gap of no
//! more than 5 m, boards no thinner than 0.3 m, columns apart, on dry
//! ground, clear of what is kept clear), and then **walked**: every board of
//! every column is jumped to from the one under it by every class in
//! [`MOVERS`] (the Bulwark is not a mover), from the ground to the perch,
//! and **back down** from each to the one under it; and a crossing's perch is
//! jumped on to the terrace it was made for. Each hop stands the fighter on
//! the start, so a miss names the column and the board.

use sim::arena::{ArenaId, Shape, Solid};
use sim::class::MOVERS;
use sim::underfall::columns::{self, Board, Column};
use sim::underfall::growth;
use sim::{Class, Fx, V3, World, valley};

fn cm(v: i32) -> Fx {
    sim::arena::cm(v)
}

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // Nothing else is on the field: the Brackenmaw sleeps by its den, and a
    // body that wakes it is not what is asked.
    for m in w.monsters.iter_mut() {
        *m = None;
    }
    w
}

/// A point `out` along a board's own direction from the trunk's axis.
fn along(c: &Column, b: &Board, out: i32) -> (i32, i32) {
    columns::at(c, b, out, 0)
}

// ------------------------------------------------------------- the data

#[test]
fn there_are_a_few_columns_and_they_are_spaced_by_rule() {
    let cs = columns::columns();
    println!("{} columns, {} boxes", cs.len(), columns::solids().len());
    for c in cs {
        println!(
            "  ({}, {}) h {} m, {} boards, perch {} m over the ground{}{}",
            c.tree.x / 100,
            c.tree.z / 100,
            c.tree.h / 100,
            c.boards.len(),
            (c.boards.last().unwrap().top - c.tree.y) as f32 / 100.0,
            if c.on_route { ", on the route" } else { "" },
            c.crosses.map_or(String::new(), |t| format!(
                ", crosses to a terrace at {} m",
                t / 100
            )),
        );
    }
    assert!((4..=8).contains(&cs.len()), "{} columns", cs.len());
    for (i, a) in cs.iter().enumerate() {
        for b in &cs[i + 1..] {
            let (dx, dz) = ((a.tree.x - b.tree.x) as i64, (a.tree.z - b.tree.z) as i64);
            assert!(
                (dx * dx + dz * dz).isqrt() >= columns::SPACING as i64,
                "two columns closer than {} m",
                columns::SPACING / 100
            );
        }
        assert!(a.tree.kind == growth::Kind::Tree && a.tree.hard);
        assert!(a.tree.h >= columns::MIN_HEIGHT);
        assert!(growth::damp(a.tree.x, a.tree.z) <= columns::DRY_MAX);
    }
    assert!(
        cs.iter().any(|c| c.on_route),
        "a few stand near the route to the fall"
    );
}

#[test]
fn every_rise_is_a_jump_and_every_gap_is_short() {
    for c in columns::columns() {
        let name = format!("({}, {})", c.tree.x / 100, c.tree.z / 100);
        // The ground the first board is measured from: the middle of the ring.
        let first = &c.boards[0];
        let mut last = first.top;
        for b in &c.boards[1..] {
            let rise = b.top - last;
            assert!(
                (0..=350).contains(&rise),
                "{name}: a rise of {rise} cm (the most is 350)"
            );
            last = b.top;
        }
        let (fc, fs) = (along(c, first, first.out + columns::FOOT_OUT), 0);
        let _ = fs;
        let ground = growth::height(fc.0, fc.1);
        assert!(
            (first.top - ground - columns::FIRST).abs() <= 5 || first.top - ground < columns::FIRST,
            "{name}: the first board is {} cm over the ground at its foot",
            first.top - ground
        );
        // Gaps: the nearest the plans of two neighbouring boards come,
        // sampled along each, is under five metres.
        let pts = |b: &Board| {
            let (mid, wide, long) = columns::plank(c, b);
            let mut v = Vec::new();
            for i in -2..=2 {
                for j in -4..=4 {
                    v.push(columns::at(c, b, mid + long * j / 4, wide * i / 2));
                }
            }
            v
        };
        for w in c.boards.windows(2) {
            let (pa, pb) = (pts(&w[0]), pts(&w[1]));
            let mut best = i64::MAX;
            for p in &pa {
                for q in &pb {
                    let (dx, dz) = ((p.0 - q.0) as i64, (p.1 - q.1) as i64);
                    best = best.min((dx * dx + dz * dz).isqrt());
                }
            }
            assert!(best <= 500, "{name}: boards {best} cm apart");
        }
    }
}

#[test]
fn every_box_is_thick_enough_to_draw_and_stand_on() {
    for c in columns::columns() {
        for s in columns::column_solids(c) {
            let t = s.max.y.sub(s.min.y).raw();
            let w = s.max.x.sub(s.min.x).raw().min(s.max.z.sub(s.min.z).raw());
            assert!(
                t >= cm(30).raw(),
                "{:?} is {} cm thick",
                s.shape,
                t * 100 / 65536
            );
            assert!(
                w >= cm(30).raw(),
                "{:?} is {} cm across",
                s.shape,
                w * 100 / 65536
            );
        }
    }
}

// ------------------------------------------------------------ the climb

/// **One hop**, jumped, from a spot on `from` toward a spot on `to` (both in
/// the world's frame), as somebody climbing would try it: a run-up of nothing
/// to two metres, the jump held or tapped, braked or steered onto the point,
/// a metre or two along `slide` either way. `Ok` once the fighter stands on
/// `to`'s top -- or on something higher; the last miss if none does.
fn hop(
    w: &mut World,
    from: &Solid,
    to: &Solid,
    (p, q0): (V3, V3),
    (cos, sin): (Fx, Fx),
) -> Result<(), String> {
    let mut last = String::new();
    let tries = [(240, false), (240, true), (8, true), (8, false)]
        .into_iter()
        .flat_map(|(hold, steer)| {
            [0, 100, -100, 200, -200]
                .into_iter()
                .flat_map(move |shift| [0, 60, 120, 200].map(move |run| (hold, steer, run, shift)))
        });
    for (hold, steer, run, shift) in tries {
        let q = q0.add(V3::new(cos.mul(cm(shift)), Fx::ZERO, sin.mul(cm(shift))));
        if !to.over(q.x, q.z, Fx::ZERO) {
            continue;
        }
        let flat = V3::new(q.x.sub(p.x), Fx::ZERO, q.z.sub(p.z));
        let d = sim::math::wide_normalized(flat);
        let start = p.sub(d.scale(cm(run)));
        if !from.over(start.x, start.z, Fx::ZERO) {
            continue;
        }
        let pl = &mut w.players[0];
        pl.pos = V3::new(start.x, from.max.y, start.z);
        pl.vel = V3::ZERO;
        pl.grounded = true;
        pl.facing = d;
        pl.fall_over = pl.pos.y;
        pl.health = 1000;
        pl.ledge = sim::state::Ledge::NONE;
        let mut jumped = false;
        let mut took_off = 0;
        let mut landed = None;
        for f in 0..240 {
            let pl = &w.players[0];
            let (dx, dz) = (q.x.sub(pl.pos.x), q.z.sub(pl.pos.z));
            let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
            let ahead = pl.pos.add(d.scale(Fx::ratio(8, 10)));
            if !jumped && pl.grounded && (!from.over(ahead.x, ahead.z, Fx::ZERO) || f > 40) {
                jumped = true;
                took_off = f;
            }
            let over = jumped && to.over(pl.pos.x, pl.pos.z, Fx::ZERO);
            let there =
                sim::math::wide_flat_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(3, 10).raw();
            let walk = match (steer, over, jumped && there) {
                (false, true, _) => sim::Input::S,
                (true, _, true) => 0,
                _ => sim::Input::W,
            };
            let bits = walk
                | if jumped && f - took_off < hold {
                    sim::Input::SPACE
                } else {
                    0
                };
            // A hop that falls short and catches the edge climbs it.
            let edge = pl.ledge.edge.at;
            let on_to = to.max.y.sub(edge.y).abs().raw() <= Fx::ratio(1, 10).raw();
            let (bits, aim) = if pl.ledge.is_some() && on_to {
                let n = pl.ledge.edge.normal;
                (
                    sim::Input::W,
                    sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16,
                )
            } else {
                (bits, aim)
            };
            w.advance([sim::Input::looking_at(bits, aim, 0), sim::Input::new(0)]);
            let pl = &w.players[0];
            if jumped && f > 12 && pl.grounded {
                landed = Some(pl.pos);
                break;
            }
        }
        match landed {
            Some(at) if at.y.raw() > to.max.y.sub(Fx::ratio(1, 10)).raw() => return Ok(()),
            Some(at) => {
                last = format!(
                    "landed at ({:.1}, {:.1}, {:.1}), not on the top at {:.2} m",
                    at.x.to_f32_for_render(),
                    at.y.to_f32_for_render(),
                    at.z.to_f32_for_render(),
                    to.max.y.to_f32_for_render()
                )
            }
            None => last = format!("never landed: at {:?}", w.players[0].pos),
        }
    }
    Err(last)
}

fn local(w: &World, s: Solid) -> Solid {
    let o = w.map_origin();
    Solid {
        min: s.min.sub(o),
        max: s.max.sub(o),
        ..s
    }
}

/// A map point at a height, in the world's frame.
fn wp(w: &World, p: (i32, i32), y: Fx) -> V3 {
    V3::new(cm(p.0), y, cm(p.1)).sub(w.map_origin())
}

/// The direction a board runs along, as `hop` wants it for sliding.
fn slide(s: &Solid) -> (Fx, Fx) {
    match s.shape {
        Shape::Turned { cos, sin, .. } => (cos, sin),
        _ => (Fx::ONE, Fx::ZERO),
    }
}

/// The ground at a map point, in the world's frame.
fn floor(w: &World, p: (i32, i32)) -> Fx {
    w.terrain()
        .ground_under(V3::new(cm(p.0), Fx::from_int(60), cm(p.1)).sub(w.map_origin()))
}

/// The ground a column's foot is jumped from: a slab along the first board's
/// way out, [`FOOT_SLAB`] long, starting at its end -- so a hop leaves it at
/// its edge, as somebody at the foot of a ledge would.
const FOOT_SLAB: i32 = 600;

fn slab(w: &World, c: &Column) -> Solid {
    let b = &c.boards[0];
    let mid = along(c, b, b.out + 30 + FOOT_SLAB / 2);
    let g = floor(w, along(c, b, b.out + 100));
    let o = w.map_origin();
    let mut s = Solid::turned(
        cm(mid.0),
        cm(mid.1),
        g.sub(Fx::from_int(2)),
        g,
        cm(FOOT_SLAB / 2),
        cm(300),
        Fx::from_raw(b.yaw as i32),
        sim::arena::Material::Grass,
    );
    for v in [&mut s.min, &mut s.max] {
        v.x = v.x.sub(o.x);
        v.z = v.z.sub(o.z);
    }
    s
}

/// Every hop of a column, up (the ground to the first board, each board to
/// the next) or down (each board to the one under it): the misses, named.
fn climb(class: Class, c: &Column, up: bool) -> Vec<String> {
    let mut failed = Vec::new();
    let boards: Vec<Solid> = c
        .boards
        .iter()
        .map(|b| columns::board_solid(c, b))
        .collect();
    let name = format!("{} ({}, {})", class.name(), c.tree.x / 100, c.tree.z / 100);
    // A spot on a board: its middle out and `t` along it, toward the way the
    // spiral goes on (negative: back toward the one before).
    // A spot on a board's middle line, `back` in from its outer end.
    let spot = |i: usize, back: i32| columns::at(c, &c.boards[i], c.boards[i].out - back, 0);
    for i in 0..boards.len() {
        let mut w = world(class);
        let top = |i: usize| local(&w, boards[i]).max.y;
        let (from, to, p, q, label);
        if up {
            to = local(&w, boards[i]);
            if i == 0 {
                let out = along(c, &c.boards[0], c.boards[0].out + 100);
                from = slab(&w, c);
                p = wp(&w, out, from.max.y);
                q = wp(&w, along(c, &c.boards[0], c.boards[0].out - 60), top(0));
                label = "ground to 0".to_string();
            } else {
                from = local(&w, boards[i - 1]);
                p = wp(&w, spot(i - 1, 40), top(i - 1));
                q = wp(&w, spot(i, 100), top(i));
                label = format!("{} to {i}", i - 1);
            }
        } else {
            if i == 0 {
                continue;
            }
            from = local(&w, boards[i]);
            to = local(&w, boards[i - 1]);
            p = wp(&w, spot(i, 40), top(i));
            q = wp(&w, spot(i - 1, 100), top(i - 1));
            label = format!("{i} to {}", i - 1);
        }
        if let Err(e) = hop(&mut w, &from, &to, (p, q), slide(&to)) {
            failed.push(format!(
                "{name}: {} {label}: {e}",
                if up { "up" } else { "down" }
            ));
        }
    }
    failed
}

/// **Off the first board and down to the ground**: walked out along it, no
/// jump, until it lands; alive, on the ground.
fn off_the_first(class: Class, c: &Column) -> Result<(), String> {
    let mut w = world(class);
    let b = &c.boards[0];
    let s = local(&w, columns::board_solid(c, b));
    let at = along(c, b, b.out - 60);
    let p = wp(&w, at, s.max.y);
    let d = V3::from_turns(Fx::from_raw(b.yaw as i32));
    let pl = &mut w.players[0];
    pl.pos = p;
    pl.vel = V3::ZERO;
    pl.grounded = true;
    pl.facing = d;
    pl.fall_over = p.y;
    pl.health = 1000;
    pl.ledge = sim::state::Ledge::NONE;
    let aim = Fx::from_raw(b.yaw as i32);
    let aim = aim.raw() as u16;
    let mut left = false;
    for _ in 0..300 {
        w.advance([
            sim::Input::looking_at(sim::Input::W, aim, 0),
            sim::Input::new(0),
        ]);
        let pl = &w.players[0];
        if !pl.grounded {
            left = true;
        }
        if left && pl.grounded {
            return if pl.health > 900 && pl.pos.y.raw() < cm(c.boards[0].top - 120).raw() {
                Ok(())
            } else {
                Err(format!("landed at {:?}, health {}", pl.pos, pl.health))
            };
        }
    }
    Err("never left the board".into())
}

/// **A crossing's perch to its terrace**: jumped, from the perch's end to the
/// nearest point of the terrace, just inside its edge.
fn across(class: Class, c: &Column) -> Result<(), String> {
    let (Some(top), Some(near)) = (c.crosses, c.cross_at) else {
        return Ok(());
    };
    let mut w = world(class);
    let perch = c.boards.last().unwrap();
    let from = local(&w, columns::board_solid(c, perch));
    let target = sim::underfall::ledge::ROCKS
        .iter()
        .flat_map(sim::underfall::ledge::slices)
        .find(|s| {
            let cm_of = |v: Fx| ((v.raw() as i64 * 100) >> 16) as i32;
            cm_of(s.max.y) == top
                && (cm_of(s.min.x)..=cm_of(s.max.x)).contains(&near.0)
                && (cm_of(s.min.z)..=cm_of(s.max.z)).contains(&near.1)
        })
        .ok_or("no terrace there")?;
    let to = local(&w, target);
    // A step in from its edge, along the way from the trunk to it.
    let (dx, dz) = ((near.0 - c.tree.x) as i64, (near.1 - c.tree.z) as i64);
    let l = (dx * dx + dz * dz).isqrt().max(1);
    let inside = (near.0 + (dx * 60 / l) as i32, near.1 + (dz * 60 / l) as i32);
    let p = wp(&w, along(c, perch, perch.out - 40), from.max.y);
    let q = wp(&w, inside, to.max.y);
    hop(&mut w, &from, &to, (p, q), (Fx::ONE, Fx::ZERO))
}

#[test]
fn every_mover_jumps_every_column_to_its_top() {
    let mut failed = Vec::new();
    for class in MOVERS {
        for c in columns::columns() {
            failed.extend(climb(class, c, true));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_crossing_s_perch_is_jumped_on_to_its_terrace() {
    let mut failed = Vec::new();
    let mut n = 0;
    for class in MOVERS {
        for c in columns::columns() {
            if c.crosses.is_some() {
                n += 1;
            }
            if let Err(e) = across(class, c) {
                failed.push(format!(
                    "{} ({}, {}): {e}",
                    class.name(),
                    c.tree.x / 100,
                    c.tree.z / 100
                ));
            }
        }
    }
    assert!(n > 0, "there is a crossing");
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn and_every_mover_gets_back_down_each_board_to_the_one_under_it() {
    let mut failed = Vec::new();
    for class in MOVERS {
        for c in columns::columns() {
            failed.extend(climb(class, c, false));
            if let Err(e) = off_the_first(class, c) {
                failed.push(format!(
                    "{} ({}, {}): off the first board: {e}",
                    class.name(),
                    c.tree.x / 100,
                    c.tree.z / 100
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

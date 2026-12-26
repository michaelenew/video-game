//! **The Lip's edge is one outline** (the owner, 2026-12-08: "natural terrain
//! needs to have a natural shape to it"): the collision follows
//! `sim::underfall::lip::EDGE`, so the edge a fighter walks to is the edge
//! the drawing shows. The way down is unchanged (`tests/underfall.rs` walks
//! it with every mover); what is asked here is that the top tier stands
//! where the outline says, the ledge a bay leaves lies at the landing's
//! level, a fighter walked at the edge goes over it where the outline is, the
//! spawn is on rock a metre and a quarter from the edge, and the first frame
//! is clear of anything solid.

use sim::arena::{ArenaId, Solid};
use sim::underfall::layout::{self, FACE, LANDING_Y, LIP_Y};
use sim::underfall::lip;
use sim::{Fx, Input, V3, World, valley};

fn world() -> World {
    World::arrive(
        [sim::Class::Champion, sim::Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// Every solid of the Lip's own table and of the map's, as boxes.
fn solids() -> Vec<Solid> {
    let mut all: Vec<Solid> = sim::underfall::ARENA.solids.to_vec();
    all.extend(layout::extras(&layout::land()));
    all
}

fn cm(s: &Solid) -> ([i32; 3], [i32; 3]) {
    let c = |v: Fx| ((v.raw() as i64 * 100) >> 16) as i32;
    (
        [c(s.min.x), c(s.min.y), c(s.min.z)],
        [c(s.max.x), c(s.max.y), c(s.max.z)],
    )
}

/// **The collision follows the outline**: of the boxes that make up the
/// Lip's top (their tops are `LIP_Y`), the furthest `z` covered at each `x`
/// is the outline's -- never beyond it, and short of it by no more than the
/// slice's own slack (a quarter metre of rounding and the slope across the
/// half metre it was cut on).
#[test]
fn the_top_is_tiled_to_the_outline() {
    let tops: Vec<([i32; 3], [i32; 3])> = solids()
        .iter()
        .map(cm)
        .filter(|(lo, hi)| hi[1] == LIP_Y * 100 && lo[0] > -13100 && hi[0] < 13100 && lo[2] <= 1000)
        .filter(|(lo, hi)| hi[0] - lo[0] <= 26000)
        .collect();
    assert!(tops.len() > 40, "{} boxes of the top tier", tops.len());
    let mut worst_short = 0;
    let mut bays = 0;
    for x_cm in (-12990..=12990).step_by(37) {
        let e = lip::edge_z_cm(x_cm);
        let front = tops
            .iter()
            .filter(|(lo, hi)| lo[0] <= x_cm && x_cm < hi[0])
            .map(|(_, hi)| hi[2])
            .max()
            .expect("rock at this x");
        assert!(
            front <= e,
            "x {x_cm}: the top reaches {front}, the edge is {e}"
        );
        let slope = (lip::edge_z_cm(x_cm + 50) - e)
            .abs()
            .max((e - lip::edge_z_cm(x_cm - 50)).abs());
        let slack = 30 + slope;
        assert!(
            e - front <= slack,
            "x {x_cm}: the top stops at {front}, {} cm short of the edge {e}",
            e - front
        );
        worst_short = worst_short.max(e - front);
        if e < FACE * 100 - 500 {
            bays += 1;
        }
    }
    eprintln!(
        "the tier is {} slices, the Lip's block 1, the carrier 1 (of the Lip's table)",
        lip::tier().len()
    );
    eprintln!(
        "{} boxes tile the edge; the top is at most {worst_short} cm short of the outline; \
         {bays} samples in a bay",
        tops.len()
    );
    assert!(bays > 100, "the edge is broken for {bays} samples");
}

/// Where a bay has fallen in, what is left is a ledge at the landing's
/// level, out to the face: a step off the rim is the nine free metres.
#[test]
fn what_a_bay_leaves_is_a_ledge_at_the_landings_level() {
    let all = solids();
    let mut bays = 0;
    for x in lip::X_WEST..=lip::X_EAST {
        // The deepest the edge is across this metre.
        let e = lip::edge_z_cm(x * 100).max(lip::edge_z_cm(x * 100 + 100)) / 100 + 1;
        if e >= FACE - 1 {
            continue;
        }
        bays += 1;
        for z in (e + 1)..FACE {
            let (px, pz) = (x * 100 + 50, z * 100 + 50);
            let covers = |s: &&Solid| {
                let (lo, hi) = cm(s);
                lo[0] <= px && px < hi[0] && lo[2] <= pz && pz < hi[2]
            };
            let top = all
                .iter()
                .filter(covers)
                .map(|s| cm(s).1[1])
                .filter(|&t| t <= LIP_Y * 100)
                .max();
            assert_eq!(top, Some(LANDING_Y * 100), "under the bay at ({x}, {z})");
        }
    }
    assert!(bays > 60, "{bays} metres of bay");
}

/// **A fighter walked at the edge goes over it where the outline is**: from
/// three metres back, forward, until the feet are off the rock. A body's
/// radius is a few tenths of a metre, so what is asked is within a metre and
/// a half of the outline, and short of it.
#[test]
fn a_fighter_walked_at_the_edge_goes_over_where_the_outline_is() {
    // Spurs, bays and the notch, in the middle of the Lip where the land
    // is the plain: the walk's x is the middle of a metre the edge is
    // gently sloped across.
    for x in [-86, -73, -66, -50, -24, -4, 9, 22, 38, 56, 66, 83, 94] {
        let mut w = world();
        let e = lip::edge_z(x) as f32;
        w.players[0].pos = V3::new(
            Fx::from_int(x),
            Fx::from_int(LIP_Y),
            Fx::from_int(e as i32 - 3),
        );
        let mut went = None;
        for _ in 0..240 {
            w.advance([Input::looking_at(Input::W, 0x4000, -1500), Input::new(0)]);
            if w.players[0].pos.y.to_f32_for_render() < LIP_Y as f32 - 0.5 {
                went = Some(w.players[0].pos.z.to_f32_for_render());
                break;
            }
        }
        let z = went.unwrap_or_else(|| panic!("x {x}: never went over the edge"));
        eprintln!("x {x:4}: the outline is at {e:5.2}, the fighter went over at {z:5.2}");
        assert!(
            (-1.5..=2.2).contains(&(z - e)),
            "x {x}: went over at z {z:.2}, the outline is at {e}"
        );
    }
}

/// **The spawn is on rock**, 1.2 m from the edge, level with the top, and
/// the first frame is clear: rock round the fighter and nothing over the
/// head.
#[test]
fn the_spawn_is_on_the_spur_with_the_first_frame_clear() {
    let w = world();
    let t = w.terrain();
    let p = w.players[0].pos;
    let (x, y, z) = (
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    );
    assert_eq!(y, LIP_Y as f32);
    assert!((x - lip::SPAWN_X[0] as f32).abs() < 0.01, "x {x}");
    assert!((z - 23.8).abs() < 0.01, "z {z}");
    assert_eq!(lip::edge_z(x as i32), FACE, "the spur at the face");
    // Rock under both spawns and a metre and a half round the first.
    for sx in lip::SPAWN_X {
        for dx in [-150, -50, 0, 50, 150] {
            for dz in [-150, 0, 100] {
                let at = V3::new(
                    Fx::ratio(sx * 100 + dx, 100),
                    Fx::from_int(80),
                    Fx::ratio(2380 + dz, 100),
                );
                assert_eq!(
                    t.floor_below(at),
                    Fx::from_int(LIP_Y),
                    "under spawn {sx} + ({dx}, {dz}) cm"
                );
            }
        }
    }
    // Nothing over the head up to the lid's underside.
    assert!(t.ceiling_over(p.x, p.z, p.y.add(Fx::from_int(3))).is_none());
}

/// **No long run of the edge is a ruled line** over the part of the Lip that
/// stands clear of the mountainside: the spawn's spur, the chimney's face
/// and the walls' ends are the only places it is at the face.
#[test]
fn no_long_run_of_the_edge_is_a_ruled_line() {
    let (mut longest, mut run) = (0, 0);
    for x in -104..=104 {
        if lip::edge_z(x) == FACE {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    assert!(longest <= 18, "{longest} m of ruled edge");
}

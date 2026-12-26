//! **The Underfall is roofed, with two holes** (the owner, 2026-12-16): from
//! above, every point of the pit is rock but the great fall's hole and the
//! new one; the crystals hang from that rock; the pit ends in a wall.

use sim::arena::ArenaId;
use sim::underfall::{crystals, layout, rent, roof};
use sim::{Fx, V3, World, valley};

fn on_underfall() -> World {
    World::arrive(
        [sim::Class::Champion, sim::Class::Elementalist],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// The bowl's grass over a point, asked at its half metres.
fn grass(x: i32, z: i32) -> f32 {
    static LAND: std::sync::OnceLock<sim::valley::land::Land> = std::sync::OnceLock::new();
    let land = LAND.get_or_init(sim::underfall::bowl::land);
    layout::SHELF_TOP as f32 + land.height(half(x), half(z)).to_f32_for_render()
}

/// A metre and a half-metre: off the seams between boxes.
fn half(m: i32) -> Fx {
    Fx::ratio(2 * m + 1, 2)
}

fn from_above(w: &World, x: i32, z: i32) -> f32 {
    w.terrain()
        .ground_under(V3::new(half(x), Fx::from_int(1000), half(z)))
        .to_f32_for_render()
}

#[test]
fn the_sky_shows_through_two_holes_and_nowhere_else() {
    let w = on_underfall();
    let (mut open, mut shut) = (0, 0);
    for z in (-60..=1000).step_by(3) {
        for x in (-560..=560).step_by(3) {
            let top = from_above(&w, x, z);
            if rent::open_to_sky(x, z) {
                if !deep_in(x, z) || under_the_course(x, z) {
                    continue;
                }
                // The holes: the ground, the Lip, the water -- never rock.
                assert!(top < 100.0, "({x}, {z}) is a hole but has a roof at {top}");
                open += 1;
            } else if !near_edge(x, z) {
                assert!(
                    top >= grass(x, z) - 0.4,
                    "({x}, {z}) is under the sky: the ground from above is {top}"
                );
                shut += 1;
            }
        }
    }
    println!("{open} open, {shut} shut");
    assert!(open > 500 && shut > 50_000, "{open} open, {shut} shut");
}

/// **The fall's course hangs in the hole** (`underfall::course`: the roots,
/// the floating stones and the bare ones of the lip, 2026-12-19): a stone is
/// not a roof, and the sky shows round it. A column through one of the
/// course's stones is not asked.
fn under_the_course(x: i32, z: i32) -> bool {
    let (px, pz) = (x * 100, z * 100);
    // The climb's rests (`underfall::seam`) are stones hung in the hole like
    // the rest of the course, and a stone is not a roof: left out.
    if sim::underfall::seam::LAID
        && sim::underfall::seam::RESTS.iter().any(|r| {
            let reach = r.reach + 100;
            (r.at.0 - px).abs() <= reach && (r.at.1 - pz).abs() <= reach
        })
    {
        return true;
    }
    // The broken slabs of the way off at the top (`underfall::summit::SPUR`)
    // are stones of the climb too, by their own footprint and the same metre.
    // They passed unasked while the old climb's second stone hung under one
    // of them, at (-20, 534).
    if under_the_spur(x, z) {
        return true;
    }
    sim::underfall::course::course().stands.iter().any(|s| {
        let r = s.radius_at(s.top - 1).max(match s.form {
            sim::underfall::course::Form::Slab { half, wide, .. } => half.max(wide),
            _ => 0,
        }) + 100;
        (s.at.0 - px).abs() <= r && (s.at.1 - pz).abs() <= r
    })
}

fn under_the_spur(x: i32, z: i32) -> bool {
    use sim::underfall::summit;
    summit::SPUR.iter().any(|slab| {
        let s = summit::slab_solid(slab);
        s.covers_at(Fx::from_int(x), Fx::from_int(z), s.max.y, Fx::ONE)
    })
}

/// Is a point open with every neighbour a few metres round it open too?
fn deep_in(x: i32, z: i32) -> bool {
    let r = layout::SLICE + 1;
    [
        (0, 0),
        (r, 0),
        (-r, 0),
        (0, r),
        (0, -r),
        (r, r),
        (-r, -r),
        (r, -r),
        (-r, r),
    ]
    .iter()
    .all(|&(dx, dz)| rent::open_to_sky(x + dx, z + dz))
}

/// Within a few metres of a hole's edge the boxes follow the outline to the
/// slice, as the lid's do (`tests/rent.rs`).
fn near_edge(x: i32, z: i32) -> bool {
    let r = layout::SLICE + 1;
    (-r..=r).any(|d| {
        rent::open_to_sky(x + d, z)
            || rent::open_to_sky(x, z + d)
            || rent::open_to_sky(x + d, z + d)
            || rent::open_to_sky(x - d, z + d)
    })
}

#[test]
fn the_two_holes_are_where_they_are_said_to_be() {
    // The new hole: over the Lip's spawn and out to the wreck.
    assert!(rent::open_to_sky(-21, 24));
    assert!(rent::open_to_sky(-37, 80));
    assert!(!rent::open_to_sky(-37, 95));
    // The great fall's: the notch and the bay behind it.
    assert!(rent::open_to_sky(0, 580));
    assert!(rent::open_to_sky(0, 520));
    assert!(!rent::open_to_sky(0, 600));
    // Not the old rent's middle.
    assert!(!rent::open_to_sky(0, 300));
    assert!(!rent::open_to_sky(0, 125));
    // No third.
    let mut cells = 0;
    for z in (-190..900).step_by(5) {
        for x in (-700..700).step_by(5) {
            if rent::open_to_sky(x, z) {
                cells += 1;
            }
        }
    }
    // The new hole is ~8000 m2, the fall's ~4000 m2.
    assert!((300..900).contains(&cells), "{cells} cells of 25 m2");
}

#[test]
fn the_pit_ends_in_a_wall() {
    let w = on_underfall();
    let t = w.terrain();
    // Walk a line of bodies along the flat behind the pool: none gets past.
    for x in (-700..=700).step_by(10) {
        let top = from_above(&w, x, roof::WALL_Z + 12);
        assert!(top >= grass(x, roof::WALL_Z + 12) - 0.4, "x {x}: {top}");
        // A ceiling over the floor in front of it, a wall between.
        let ceil = t.ceiling_over(Fx::from_int(x), Fx::from_int(700), Fx::from_int(100));
        assert!(ceil.is_some(), "no roof over ({x}, 700)");
    }
}

#[test]
fn every_crystal_hangs_from_the_roof() {
    let w = on_underfall();
    let t = w.terrain();
    let land = layout::land();
    let table = crystals::table();
    assert!(table.len() > 150);
    // Or stands on a rest of the climb (`underfall::seam`), growing up.
    let (stood, roof): (Vec<&crystals::Cluster>, Vec<&crystals::Cluster>) =
        table.iter().partition(|c| c.dir.y.raw() > 0);
    for c in stood {
        assert!(sim::underfall::seam::lights().any(|l| l == *c), "{c:?}");
    }
    for c in roof {
        // The lowest rock over it, hidden boxes (the lid's) included, and off
        // the seams between boxes: a cluster is a few metres across.
        let (x, z) = (c.at.x, c.at.z);
        let (px, pz) = (x.add(Fx::ratio(1, 2)), z.add(Fx::ratio(1, 2)));
        let ceil = t
            .around(V3::new(px, Fx::ZERO, pz), Fx::ZERO)
            .filter(|s| s.min.y.raw() > Fx::from_int(100).raw() && s.under(px, pz, Fx::ZERO))
            .map(|s| s.min.y)
            .min_by_key(|y| y.raw())
            .unwrap_or_else(|| panic!("nothing over ({}, {})", x.raw() >> 16, z.raw() >> 16));
        assert_eq!(
            ceil.raw(),
            c.at.y.raw(),
            "at ({}, {})",
            x.raw() >> 16,
            z.raw() >> 16
        );
        assert!(!rent::open_to_sky(x.raw() >> 16, z.raw() >> 16));
        let floor = land.height(x, z);
        assert!(c.at.y.sub(floor).raw() >= Fx::from_int(crystals::MIN_HEAD).raw());
        assert_eq!(c.over_water, floor.raw() < 0);
    }
}

#[test]
fn the_crystals_are_dense_in_places_and_bare_in_others() {
    let table = crystals::table();
    // Per 100 m square of the pit's floor: some squares rich, some empty.
    let mut count = std::collections::BTreeMap::new();
    for c in table {
        *count
            .entry((
                (c.at.x.raw() >> 16).div_euclid(100),
                (c.at.z.raw() >> 16).div_euclid(100),
            ))
            .or_insert(0u32) += 1;
    }
    let most = count.values().max().copied().unwrap_or(0);
    let squares = (11 * 9) as usize;
    assert!(most >= 12, "no rich patch: {most}");
    assert!(count.len() < squares, "no bare square");
    // Sizes vary and so do seeds.
    assert!(
        table
            .iter()
            .map(|c| c.size)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            >= 4
    );
    assert!(
        table
            .iter()
            .map(|c| c.seed)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            > table.len() * 9 / 10
    );
    assert!(table.iter().any(|c| c.over_water) && table.iter().any(|c| !c.over_water));
}

/// **A point exactly on a seam has ground under it.** The roof is boxes, and
/// a box covers only what is strictly inside it: wherever a point has rock a
/// couple of centimetres to all four sides of it, it has rock under it too.
/// Asked at every `x` and `z` any box of the roof starts or ends at, and half
/// way between each two, round the fall's hole and everywhere else.
#[test]
fn no_seam_of_the_roof_drops_a_body() {
    let mut boxes = layout::lid();
    boxes.extend(roof::near());
    boxes.extend(roof::infill());
    let lines = |of: fn(&sim::arena::Solid) -> [Fx; 2]| {
        let mut v: Vec<i32> = boxes.iter().flat_map(of).map(|e| e.raw()).collect();
        v.sort_unstable();
        v.dedup();
        let mids: Vec<i32> = v.windows(2).map(|w| w[0] + (w[1] - w[0]) / 2).collect();
        v.extend(mids);
        v
    };
    let xs = lines(|s| [s.min.x, s.max.x]);
    let zs = lines(|s| [s.min.z, s.max.z]);
    let near = Fx::ratio(3, 100).raw();
    let (mut asked, mut dropped) = (0u32, Vec::new());
    for &z in &zs {
        // The boxes whose z is anywhere by this line.
        let row: Vec<_> = boxes
            .iter()
            .filter(|s| s.min.z.raw() <= z + near && s.max.z.raw() >= z - near)
            .collect();
        let covered = |x: i32, z: i32| {
            row.iter()
                .any(|s| s.over(Fx::from_raw(x), Fx::from_raw(z), Fx::ZERO))
        };
        for &x in &xs {
            let round = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
            if !round
                .iter()
                .all(|&(a, b)| covered(x + a * near, z + b * near))
            {
                continue;
            }
            asked += 1;
            if !covered(x, z) {
                dropped.push((
                    Fx::from_raw(x).to_f32_for_render(),
                    Fx::from_raw(z).to_f32_for_render(),
                ));
            }
        }
    }
    assert!(asked > 50_000, "{asked} points asked");
    assert!(
        dropped.is_empty(),
        "{} points drop through, the first {:?}",
        dropped.len(),
        &dropped[..dropped.len().min(12)]
    );
}

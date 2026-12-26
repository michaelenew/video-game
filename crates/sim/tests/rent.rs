//! **The rent is one outline** (the owner, 2026-12-08): the lid's boxes tile
//! what `sim::underfall::rent::OUTLINE` leaves, to within `layout::SLICE`
//! metres, and the water of each fall stands at its notch.

use sim::arena::Material;
use sim::underfall::layout::{self, SHELF_EDGE_Z, SHELF_END_Z, SHELF_HALF, SHELF_TOP, SHELF_UNDER};
use sim::underfall::rent;

/// The lid's boxes, in whole metres: `[x0, x1, z0, z1]`.
fn lid() -> Vec<[i32; 4]> {
    let m = |v: sim::Fx| v.raw() >> 16;
    layout::extras(&layout::land())
        .iter()
        .filter(|s| {
            s.material == Material::Rock
                && matches!(s.shape, sim::arena::Shape::Box)
                && m(s.min.y) == SHELF_UNDER
                && m(s.max.y) == SHELF_TOP
        })
        .map(|s| [m(s.min.x), m(s.max.x), m(s.min.z), m(s.max.z)])
        .collect()
}

fn covered(boxes: &[[i32; 4]], x: i32, z: i32) -> bool {
    boxes
        .iter()
        .any(|b| x >= b[0] && x < b[1] && z >= b[2] && z < b[3])
}

/// Distance in metres from a point to the outline.
fn off_the_outline(x: i32, z: i32) -> i32 {
    let n = rent::OUTLINE.len();
    let mut least = i64::MAX;
    for i in 0..n {
        let (a, b) = (rent::OUTLINE[i], rent::OUTLINE[(i + 1) % n]);
        let (ax, az, bx, bz) = (a.0 as i64, a.1 as i64, b.0 as i64, b.1 as i64);
        let (px, pz) = (x as i64, z as i64);
        let (dx, dz) = (bx - ax, bz - az);
        let len2 = dx * dx + dz * dz;
        // The nearest point on the segment, in tenths of a metre.
        let t = (((px - ax) * dx + (pz - az) * dz) * 10 / len2).clamp(0, 10);
        let (qx, qz) = (ax * 10 + dx * t, az * 10 + dz * t);
        let (ex, ez) = (px * 10 - qx, pz * 10 - qz);
        least = least.min(ex * ex + ez * ez);
    }
    ((least as f64).sqrt() / 10.0).ceil() as i32
}

#[test]
fn the_lids_boxes_follow_the_outline_to_within_a_slice() {
    let boxes = lid();
    let tol = layout::SLICE;
    let mut checked = 0;
    for z in rent::Z_NEAR - 20..rent::Z_FAR + 30 {
        for x in -170..=170 {
            let (inside, solid) = (rent::contains(x, z), covered(&boxes, x, z));
            if inside == solid {
                // Covered where it should not be, or open where it should
                // not be, is allowed only at the edge.
                if inside && solid {
                    assert!(
                        off_the_outline(x, z) <= tol,
                        "({x}, {z}) is in the rent but covered, {} m in",
                        off_the_outline(x, z)
                    );
                }
                if !inside && !solid {
                    assert!(
                        off_the_outline(x, z) <= tol,
                        "({x}, {z}) is lid but open, {} m out",
                        off_the_outline(x, z)
                    );
                }
            }
            checked += 1;
        }
    }
    assert!(checked > 100_000);
}

#[test]
fn the_near_rim_follows_the_front_line() {
    let boxes = lid();
    let tol = layout::SLICE;
    for x in (-SHELF_HALF..SHELF_HALF).step_by(3) {
        let front = rent::front_z(x);
        for z in (SHELF_EDGE_Z - 5)..rent::Z_NEAR {
            let solid = covered(&boxes, x, z);
            if z >= front + tol {
                assert!(solid, "({x}, {z}) is behind the rim and open");
            }
            if z < front - tol {
                assert!(!solid, "({x}, {z}) is in front of the rim and covered");
            }
        }
    }
}

#[test]
fn the_lid_ends_where_it_did_and_is_made_of_few_boxes() {
    let boxes = lid();
    assert_eq!(boxes.iter().map(|b| b[1]).max(), Some(SHELF_HALF));
    assert_eq!(boxes.iter().map(|b| b[0]).min(), Some(-SHELF_HALF));
    assert_eq!(boxes.iter().map(|b| b[3]).max(), Some(SHELF_END_Z));
    assert!(covered(&boxes, 0, 1000) && covered(&boxes, 1400, rent::Z_FAR + 1));
    eprintln!("the lid is {} boxes", boxes.len());
    assert!(boxes.len() < 400, "{} boxes", boxes.len());
}

#[test]
fn each_fall_stands_at_its_notch() {
    let m = |v: sim::Fx| v.raw() >> 16;
    let water: Vec<[i32; 3]> = layout::extras(&layout::land())
        .iter()
        .filter(|s| s.material == Material::Water)
        .map(|s| [m(s.min.x), m(s.max.x), m(s.min.z)])
        .collect();
    assert_eq!(water.len(), rent::FALLS.len());
    for f in rent::FALLS {
        assert!(
            water.contains(&[f.x[0], f.x[1], f.tip + 2]),
            "no water at {f:?}"
        );
    }
}

/// **What a step costs on the Lip** (run with `--release --ignored
/// --nocapture`): idle on the Lip, microseconds an `advance`, best of five
/// runs of 2000. The lid's many boxes are on the map; this is what they cost.
#[test]
#[ignore]
fn step_cost_on_the_lip() {
    use sim::arena::ArenaId;
    use sim::{Class, Input, World};
    let mut best = u128::MAX;
    for _ in 0..5 {
        let mut w = World::arrive(
            [Class::Champion, Class::Elementalist],
            sim::valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let t = std::time::Instant::now();
        for _ in 0..2000 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        best = best.min(t.elapsed().as_nanos() / 2000);
    }
    eprintln!("step cost on the Lip: {} ns per advance", best);
}

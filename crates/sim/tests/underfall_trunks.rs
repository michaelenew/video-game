//! **The near trunk's head is rock where it is drawn**
//! (`sim::underfall::layout::heads`): at the heights of the table in
//! `docs/world/trunks23/README.md` the widest solid on each trunk's axis is
//! within a metre or so of the drawing's surface between its ribs, the head
//! leaves the shaft without a lip, and none of its pieces is drawn.

use sim::arena::Shape;
use sim::underfall::layout::{HEAD_Y, STEMS};
use sim::{Fx, atlas};

/// The drawing between ribs, metres of radius, at [`AT`], of `STEMS[0]`.
const DRAWN: [i32; 6] = [68, 71, 74, 77, 81, 84];
const AT: [i32; 6] = [75, 95, 105, 115, 125, 135];

/// The widest round rock on a trunk's axis at a height, in centimetres.
fn radius_cm(x: i32, z: i32, y: i32) -> i64 {
    let (x, z, y) = (Fx::from_int(x), Fx::from_int(z), Fx::from_int(y));
    atlas::underfall()
        .solids
        .iter()
        .filter(|s| s.middle() == (x, z) && y >= s.min.y && y <= s.max.y)
        .filter_map(|s| match s.shape {
            Shape::Round { bottom, top, .. } => {
                let t = y.sub(s.min.y).raw() as i64;
                let span = s.max.y.sub(s.min.y).raw() as i64;
                let r = bottom.raw() as i64 + (top.raw() - bottom.raw()) as i64 * t / span;
                Some((r * 100) >> 16)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn the_head_is_solid_where_it_is_drawn() {
    let (x, z, ..) = STEMS[0];
    for (y, r) in AT.into_iter().zip(DRAWN) {
        let got = radius_cm(x, z, y);
        assert!(
            (got - r as i64 * 100).abs() <= 125,
            "at y {y}: solid {got} cm, drawn {r} m"
        );
    }
}

#[test]
fn the_head_leaves_its_shaft_without_a_lip_and_is_not_drawn() {
    let a = atlas::underfall();
    let heads = sim::underfall::layout::heads();
    assert_eq!(heads.len(), HEAD_Y.len() - 1);
    for (i, s) in a.solids.iter().enumerate() {
        if heads.contains(s) {
            assert!(a.hidden[i], "a head's piece would be drawn as a trunk");
        }
    }
    // The shaft runs -5 to 135: half way up it is at y 65.
    let (x, z, r, flare) = STEMS[0];
    let shaft = (r + r * flare / 100) as i64 * 50;
    let got = radius_cm(x, z, HEAD_Y[0]);
    assert!(
        (got - shaft).abs() <= 2,
        "{got} cm where the shaft is {shaft}"
    );
}

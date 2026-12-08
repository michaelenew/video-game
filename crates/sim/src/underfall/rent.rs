//! **The rent in the Underfall's Shelf, as one outline** (the owner,
//! 2026-12-08: "natural terrain needs to have a natural shape to it"). The
//! lid is cut away over this closed, irregular curve and nowhere else: the
//! lid's collision (`super::layout::extras`) is tiled from it, and the
//! renderer (`game::forms`) and the pool of light on the lake
//! (`look::lightwell`) are drawn from the same points. Nothing else says
//! where the hole is.
//!
//! **Data, in whole metres on the map, in `x` and `z` only**: the heights of
//! the lid are `layout::SHELF_*`, and nothing here knows them. Like
//! [`super::signs`], a table and a few pure integer queries, nothing in the
//! snapshot.
//!
//! **The shape** is a collapse, not a cut: a tongue of sky reaching toward
//! the Lip, a bay and a shoulder on each side of it, a wide mouth with a lobe
//! a side, a fallen-in corner (the stepped break in the far east), and in the
//! far edge two notches where the water runs over: a wide one for the great
//! fall and a narrow one for the small one ([`FALLS`]).

/// The outline, clockwise seen from above with `+x` right and `+z` away from
/// the Lip: the tongue's tip, round the east side, along the far edge with
/// its two notches, and back up the west side. It closes on its first point.
pub const OUTLINE: &[(i32, i32)] = &[
    // The tongue toward the Lip.
    (5, 110),
    (15, 111),
    (24, 114),
    (31, 122),
    (35, 134),
    (38, 150),
    // A bay, then a shoulder, going out east.
    (48, 160),
    (62, 164),
    (78, 170),
    (94, 180),
    (108, 194),
    (116, 212),
    (121, 234),
    (136, 257),
    // A bite in the east side.
    (122, 278),
    (114, 304),
    (116, 330),
    (128, 355),
    // The east lobe.
    (138, 386),
    (141, 422),
    (133, 453),
    (120, 474),
    // The fallen-in corner: a block that came down, stepped.
    (116, 492),
    (105, 497),
    (102, 512),
    (92, 516),
    (89, 532),
    // The small fall's notch (box x 56..64).
    (77, 537),
    (76, 554),
    (72, 567),
    (63, 572),
    (53, 567),
    (49, 553),
    (48, 535),
    // The far edge between the falls, lobed.
    (40, 526),
    (31, 532),
    // The great fall's notch (box x -18..18).
    (26, 549),
    (24, 568),
    (17, 581),
    (7, 584),
    (-7, 584),
    (-17, 581),
    (-24, 568),
    (-28, 548),
    // The far edge, west of it, and the west lobe.
    (-38, 528),
    (-54, 518),
    (-72, 525),
    (-90, 520),
    (-106, 502),
    (-117, 478),
    (-124, 450),
    // A bay in the west side.
    (-131, 425),
    (-135, 397),
    (-129, 369),
    (-117, 350),
    (-114, 325),
    // A bite, where an arm of the lid reaches in.
    (-122, 301),
    (-133, 282),
    (-121, 250),
    (-120, 230),
    (-113, 212),
    // Back toward the tongue, in three bays.
    (-101, 199),
    (-87, 190),
    (-79, 178),
    (-66, 170),
    (-54, 166),
    (-46, 156),
    (-40, 144),
    (-36, 134),
    (-31, 124),
    (-23, 117),
    (-14, 113),
    (-5, 111),
];

/// **A fall's notch**: the water's box spans `x` (its two ends, in metres) and
/// stands just past the notch's tip, `tip` the notch's furthest `z`.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub x: [i32; 2],
    pub tip: i32,
}

/// The two falls: the great one, and the small one beside it.
pub const FALLS: [Fall; 2] = [
    Fall {
        x: [-18, 18],
        tip: 584,
    },
    Fall {
        x: [56, 64],
        tip: 572,
    },
];

/// The least and greatest `z` of the outline, and the least and greatest `x`.
pub const Z_NEAR: i32 = 110;
pub const Z_FAR: i32 = 584;
pub const X_WEST: i32 = -135;
pub const X_EAST: i32 = 141;

/// **The lid's near rim, over the Lip's face**: a ragged line, `(x, z)` in
/// metres from one side of the lid to the other, never nearer than
/// `layout::SHELF_EDGE_Z` (60). Bays of up to twenty metres, a few hundred
/// metres across; the lid is solid beyond it.
pub const FRONT: &[(i32, i32)] = &[
    (-1500, 61),
    (-1380, 70),
    (-1260, 64),
    (-1140, 78),
    (-1020, 66),
    (-900, 74),
    (-780, 62),
    (-660, 72),
    (-540, 80),
    (-440, 68),
    (-360, 76),
    (-290, 63),
    (-220, 70),
    (-160, 82),
    (-110, 71),
    (-70, 64),
    (-30, 74),
    (10, 84),
    (50, 72),
    (90, 66),
    (130, 76),
    (180, 63),
    (230, 72),
    (290, 80),
    (350, 69),
    (410, 62),
    (480, 73),
    (560, 79),
    (650, 65),
    (740, 72),
    (830, 62),
    (920, 76),
    (1010, 68),
    (1100, 80),
    (1190, 66),
    (1260, 73),
    (1330, 62),
    (1400, 71),
    (1450, 66),
    (1480, 74),
    (1500, 62),
];

/// **Is this point in the rent?** Whole metres; pure integers.
pub fn contains(x: i32, z: i32) -> bool {
    inside(x as i64, z as i64, 1)
}

/// The same for a point in centimetres (a fighter's, a render's).
pub fn contains_cm(x: i32, z: i32) -> bool {
    inside(x as i64, z as i64, 100)
}

/// Crossing-number test against the outline scaled by `scale`.
fn inside(x: i64, z: i64, scale: i64) -> bool {
    let n = OUTLINE.len();
    let mut inside = false;
    let mut j = n - 1;
    for &(oxi, ozi) in OUTLINE {
        let (xi, zi) = (oxi as i64 * scale, ozi as i64 * scale);
        let (xj, zj) = (OUTLINE[j].0 as i64 * scale, OUTLINE[j].1 as i64 * scale);
        if (zi > z) != (zj > z) {
            // Is the point left of the edge, at this z? Compared without
            // dividing.
            let lhs = (x - xi) * (zj - zi);
            let rhs = (xj - xi) * (z - zi);
            if (zj > zi && lhs < rhs) || (zj < zi && lhs > rhs) {
                inside = !inside;
            }
        }
        j = (j + 1) % n;
    }
    inside
}

/// The most intervals a scanline of the rent can have.
pub const MAX_SPANS: usize = 6;

/// **The rent along one line of constant `z`**: its `x` intervals in metres,
/// west to east, as far as `n`; each end is rounded to the whole metre
/// outward of the rent.
#[derive(Clone, Copy, Debug)]
pub struct Spans {
    pub n: usize,
    pub x: [(i32, i32); MAX_SPANS],
}

pub fn spans(z: i32) -> Spans {
    let n = OUTLINE.len();
    let mut cross = [0i32; 16];
    let mut k = 0;
    let mut j = n - 1;
    let z = z as i64;
    for &(oxi, ozi) in OUTLINE {
        let (xi, zi) = (oxi as i64, ozi as i64);
        let (xj, zj) = (OUTLINE[j].0 as i64, OUTLINE[j].1 as i64);
        if (zi > z) != (zj > z) && k < cross.len() {
            // Floored: a span's west end is right (it is the rent's), its
            // east end is one short and is made up below.
            cross[k] = (xi + ((xj - xi) * (z - zi)).div_euclid(zj - zi)) as i32;
            k += 1;
        }
        j = (j + 1) % n;
    }
    cross[..k].sort_unstable();
    let mut out = Spans {
        n: 0,
        x: [(0, 0); MAX_SPANS],
    };
    let mut a = 0;
    while a + 1 < k && out.n < MAX_SPANS {
        out.x[out.n] = (cross[a], cross[a + 1] + 1);
        out.n += 1;
        a += 2;
    }
    out
}

/// **The lid's near rim at `x`**, in metres of `z`, by the straight lines
/// between [`FRONT`]'s points. The lid is solid from this out.
pub fn front_z(x: i32) -> i32 {
    let x = x.clamp(FRONT[0].0, FRONT[FRONT.len() - 1].0);
    for w in FRONT.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        if x <= x1 {
            return z0 + (z1 - z0) * (x - x0) / (x1 - x0);
        }
    }
    FRONT[FRONT.len() - 1].1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cross(o: (i32, i32), a: (i32, i32), b: (i32, i32)) -> i64 {
        (a.0 - o.0) as i64 * (b.1 - o.1) as i64 - (a.1 - o.1) as i64 * (b.0 - o.0) as i64
    }

    /// Do two segments properly cross (sharing an end is not crossing)?
    fn cuts(a: (i32, i32), b: (i32, i32), c: (i32, i32), d: (i32, i32)) -> bool {
        let (d1, d2, d3, d4) = (
            cross(a, b, c),
            cross(a, b, d),
            cross(c, d, a),
            cross(c, d, b),
        );
        d1 != 0 && d2 != 0 && d3 != 0 && d4 != 0 && ((d1 > 0) != (d2 > 0)) && ((d3 > 0) != (d4 > 0))
    }

    #[test]
    fn the_outline_is_a_simple_closed_curve() {
        let n = OUTLINE.len();
        assert!((24..=96).contains(&n), "{n} points");
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (a, b) = (OUTLINE[i], OUTLINE[(i + 1) % n]);
                let (c, d) = (OUTLINE[j], OUTLINE[(j + 1) % n]);
                assert!(!cuts(a, b, c, d), "edges {i} and {j} cross");
            }
        }
    }

    #[test]
    fn nothing_is_a_cut_edge() {
        let n = OUTLINE.len();
        for i in 0..n {
            let (a, b, c) = (OUTLINE[i], OUTLINE[(i + 1) % n], OUTLINE[(i + 2) % n]);
            assert_ne!(a, b, "point {i} repeats");
            assert_ne!(cross(a, b, c), 0, "points {i}.. are on one line");
            let (dx, dz) = ((b.0 - a.0) as i64, (b.1 - a.1) as i64);
            assert!(
                dx * dx + dz * dz <= 45 * 45,
                "edge {i} is a long straight run"
            );
        }
    }

    #[test]
    fn the_extent_is_what_it_says() {
        let pick = |f: fn(i32, i32) -> i32, v: i32, axis: usize| {
            OUTLINE
                .iter()
                .fold(v, |m, p| f(m, if axis == 0 { p.0 } else { p.1 }))
        };
        assert_eq!(pick(i32::min, i32::MAX, 1), Z_NEAR);
        assert_eq!(pick(i32::max, i32::MIN, 1), Z_FAR);
        assert_eq!(pick(i32::min, i32::MAX, 0), X_WEST);
        assert_eq!(pick(i32::max, i32::MIN, 0), X_EAST);
    }

    #[test]
    fn the_middle_is_sky_and_the_outside_is_lid() {
        assert!(contains(0, 300));
        assert!(!contains(0, 100));
        assert!(!contains(0, 600));
        assert!(!contains(-150, 300));
        assert!(!contains(150, 300));
        assert!(contains_cm(0, 30000));
        assert!(!contains_cm(0, 10000));
    }

    #[test]
    fn spans_agree_with_contains() {
        for z in (Z_NEAR - 3)..=(Z_FAR + 3) {
            let s = spans(z);
            for x in (X_WEST - 5)..=(X_EAST + 5) {
                let in_span = s.x[..s.n].iter().any(|&(a, b)| x >= a && x <= b);
                if contains(x, z) {
                    assert!(in_span, "({x}, {z}) is in the rent but in no span");
                }
            }
        }
    }

    #[test]
    fn each_fall_leaves_from_a_notch() {
        for f in FALLS {
            let mid = (f.x[0] + f.x[1]) / 2;
            assert!(contains(mid, f.tip - 4), "{f:?}: no notch at the tip");
            assert!(!contains(mid, f.tip + 2), "{f:?}: rent goes past the tip");
            assert!(contains(f.x[0] + 3, f.tip - 12) && contains(f.x[1] - 3, f.tip - 12));
        }
        // The great fall's notch is a bite below the far edge round it.
        assert!(contains(0, 579) && !contains(45, 579));
    }

    #[test]
    fn the_front_rim_is_ragged_and_never_nearer_than_the_lid() {
        use super::super::layout::{SHELF_EDGE_Z, SHELF_HALF};
        assert_eq!(FRONT[0].0, -SHELF_HALF);
        assert_eq!(FRONT[FRONT.len() - 1].0, SHELF_HALF);
        for w in FRONT.windows(2) {
            assert!(w[1].0 > w[0].0);
        }
        for &(x, z) in FRONT {
            assert!(z >= SHELF_EDGE_Z, "{x}");
            assert!(z < Z_NEAR - 20);
        }
        assert_eq!(front_z(10), 84);
    }
}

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
    // **The new hole's front edge** ([`NEW_HOLE_BACK`] is the rest of it):
    // the lid's rim bulges out to z 89 over the wreck, so the roof is open
    // between this line and the back edge. Its two ends (-84, 67) and
    // (16, 78) are where the two edges meet.
    (-84, 67),
    (-76, 80),
    (-62, 86),
    (-46, 89),
    (-30, 86),
    (-14, 88),
    (0, 86),
    (10, 84),
    (16, 78),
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
    inside(x as i64, z as i64, 1, OUTLINE)
}

/// The same for a point in centimetres (a fighter's, a render's).
pub fn contains_cm(x: i32, z: i32) -> bool {
    inside(x as i64, z as i64, 100, OUTLINE)
}

/// Crossing-number test against the outline scaled by `scale`.
pub(crate) fn inside(x: i64, z: i64, scale: i64, outline: &[(i32, i32)]) -> bool {
    let n = outline.len();
    let mut inside = false;
    let mut j = n - 1;
    for &(oxi, ozi) in outline {
        let (xi, zi) = (oxi as i64 * scale, ozi as i64 * scale);
        let (xj, zj) = (outline[j].0 as i64 * scale, outline[j].1 as i64 * scale);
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

/// **The roof of the pit** (the owner, 2026-12-16: "the old tunnels of
/// something enormous", roofed, with two holes). The rent above is only
/// where the *lid's* boxes leave a gap; [`super::roof`] fills it, so the sky
/// is open at exactly two places: [`FALL_HOLE`] and the new hole, between
/// [`NEW_HOLE_BACK`] and the lid's own near rim [`FRONT`].
///
/// **The great fall's hole**: the old widened leak, the notch of [`OUTLINE`]
/// at the great fall and the ragged bay behind it, all inside the rent.
pub const FALL_HOLE: &[(i32, i32)] = &[
    (7, 584),
    (-7, 584),
    (-17, 581),
    (-24, 568),
    (-28, 548),
    (-26, 538),
    (-38, 522),
    (-30, 508),
    (-12, 500),
    (8, 498),
    (26, 504),
    (30, 520),
    (22, 536),
    (26, 549),
    (24, 568),
    (17, 581),
];

/// **The new hole's back edge**, west to east, in `(x, z)`: the roof is
/// solid from the mountain to this line, open from it to the lid's front rim
/// ([`FRONT`]), which it meets at `(-84, 67)` and `(16, 78)`. Over the Lip's
/// spawn (-21, 24) and the first terraces, and out to the wreck at
/// (-37, 88) on its front edge.
pub const NEW_HOLE_BACK: &[(i32, i32)] = &[
    (-84, 67),
    (-83, 45),
    (-79, 18),
    (-70, -4),
    (-56, -16),
    (-38, -22),
    (-20, -18),
    (-6, -6),
    (4, 14),
    (11, 40),
    (15, 64),
    (16, 78),
];

/// The new hole's west and east ends, in `x`.
pub const NEW_HOLE_X: (i32, i32) = (-84, 16);

/// The new hole's back edge at `x`, if `x` is inside it.
pub fn new_hole_back(x: i32) -> Option<i32> {
    if x < NEW_HOLE_X.0 || x > NEW_HOLE_X.1 {
        return None;
    }
    for w in NEW_HOLE_BACK.windows(2) {
        let ((x0, z0), (x1, z1)) = (w[0], w[1]);
        if x >= x0 && x <= x1 {
            return Some(z0 + (z1 - z0) * (x - x0) / (x1 - x0));
        }
    }
    None
}

/// **Is this point (whole metres) open to the sky**: in the fall's hole or in
/// the new one. Pure integers.
pub fn open_to_sky(x: i32, z: i32) -> bool {
    inside(x as i64, z as i64, 1, FALL_HOLE)
        || new_hole_back(x).is_some_and(|b| z > b && z < front_z(x))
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
    spans_in(OUTLINE, z)
}

/// [`spans`] for any closed outline (the roof's holes use it).
pub fn spans_in(outline: &[(i32, i32)], z: i32) -> Spans {
    let n = outline.len();
    let mut cross = [0i32; 16];
    let mut k = 0;
    let mut j = n - 1;
    let z = z as i64;
    for &(oxi, ozi) in outline {
        let (xi, zi) = (oxi as i64, ozi as i64);
        let (xj, zj) = (outline[j].0 as i64, outline[j].1 as i64);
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

/// **The lid's near rim as the growth table was made against it**
/// (`tests/underfall_table.rs` pins that table): before the new hole, with the
/// rim straight where the hole's front edge now bulges. What a plant counts as
/// "deep under the lid" is read off this line, so the plants stay where they
/// were until the Look lead re-rules them under a roof with two holes.
pub fn shade_front_z(x: i32) -> i32 {
    const OLD: [(i32, i32); 5] = [(-110, 71), (-70, 64), (-30, 74), (10, 84), (50, 72)];
    if x > OLD[0].0 && x < OLD[4].0 {
        for w in OLD.windows(2) {
            let ((x0, z0), (x1, z1)) = (w[0], w[1]);
            if x <= x1 {
                return z0 + (z1 - z0) * (x - x0) / (x1 - x0);
            }
        }
    }
    front_z(x)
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

    #[test]
    fn the_falls_hole_is_a_simple_curve_inside_the_rent() {
        let n = FALL_HOLE.len();
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (a, b) = (FALL_HOLE[i], FALL_HOLE[(i + 1) % n]);
                let (c, d) = (FALL_HOLE[j], FALL_HOLE[(j + 1) % n]);
                assert!(!cuts(a, b, c, d), "edges {i} and {j} cross");
            }
        }
        for z in 498..584 {
            let (rent, hole) = (spans(z), spans_in(FALL_HOLE, z));
            for &(a, c) in &hole.x[..hole.n] {
                assert!(
                    rent.x[..rent.n].iter().any(|&(ra, rc)| ra <= a && c <= rc),
                    "z {z}: the hole {a}..{c} is not inside the rent"
                );
            }
        }
    }

    #[test]
    fn the_new_hole_is_between_its_back_edge_and_the_lids_rim() {
        let (w, e) = NEW_HOLE_X;
        assert_eq!(NEW_HOLE_BACK[0].0, w);
        assert_eq!(NEW_HOLE_BACK[NEW_HOLE_BACK.len() - 1].0, e);
        // It meets the rim at both ends, and is behind it between.
        assert_eq!(NEW_HOLE_BACK[0].1, front_z(w));
        assert_eq!(NEW_HOLE_BACK[NEW_HOLE_BACK.len() - 1].1, front_z(e));
        for x in w + 1..e {
            let back = new_hole_back(x).expect("inside");
            assert!(back < front_z(x), "x {x}: back {back}, rim {}", front_z(x));
        }
        // The Lip's spawn is under it, and the wreck is on its edge.
        assert!(open_to_sky(-21, 24) && open_to_sky(-37, 85));
        // The growth table's old rim is not the hole's.
        assert_eq!(shade_front_z(-110), front_z(-110));
        assert_eq!(shade_front_z(-30), 74);
    }
}

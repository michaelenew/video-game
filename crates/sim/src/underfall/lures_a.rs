//! **Lures, round 1, ideator A** (`docs/world/lures.md`, rows under `## A`).
//! Round 1's six blind walks cut A1 (the shelf stair), A2 (the throat and its
//! updraft) and A4 (the cairn road): never seen, 500-1300 m out. What is kept
//! is **A3, the bucket** (the waterfall): a slab on a lift that rises beside
//! the great fall to a gallery stuck to the water's face 58 m up.
//!
//! **The reward is a stand-in.** The pull ends at a [`Spot`] marked by a pale
//! stub; [`reached`] says whether a body is on it, for the play tool and the
//! tests.
//!
//! All of it is [`add`]ed to the plan with one call from [`super::plan`].
//! Positions are map metres, centimetres where a name says `cm`.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;

/// Fixed point metres to centimetres.
fn to_cm(v: Fx) -> i32 {
    ((v.raw() as i64 * 100 + 32768) >> 16) as i32
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

// ---------------------------------------------------------------------------
// A3: the bucket, at the great fall
// ---------------------------------------------------------------------------

/// The gallery's height, the platform's footing and where it stands (cm).
pub const A3_TOP: i32 = 5800;
pub const A3_PLATFORM: (i32, i32) = (700, 56900);
/// The gallery's lumps: (x, z, radius), against the water's face at z 586.
const A3_LUMPS: [(i32, i32, i32); 3] = [(500, 57900, 560), (-380, 58000, 640), (1300, 57800, 360)];

fn a3() -> Vec<Solid> {
    let mut out = Vec::new();
    for &(x, z, r) in A3_LUMPS.iter() {
        out.push(Solid::round(
            cm(x),
            cm(z),
            cm(A3_TOP - 200),
            cm(A3_TOP),
            cm(r - 40),
            cm(r),
            Material::Sand,
        ));
    }
    // The cue, on the gallery's rim.
    out.push(Solid::round(
        cm(500),
        cm(57750),
        cm(A3_TOP - 30),
        cm(A3_TOP + 260),
        cm(90),
        cm(60),
        Material::Sand,
    ));
    out
}

/// **The bucket**: a round slab on the lake's bed, a metre and a bit over it,
/// that rises to the gallery's height, stays, and comes back. Ten seconds
/// waiting at the bottom, fifteen up, fifteen at the top, fifteen down.
pub fn a3_drift(land: &Land) -> Drift {
    let (x, z) = A3_PLATFORM;
    let bed = land.height(cm(x), cm(z));
    let foot = bed.add(cm(100));
    let top = cm(A3_TOP);
    Drift {
        solid: Solid::round(
            cm(x),
            cm(z),
            foot.sub(cm(150)),
            foot,
            cm(420),
            cm(380),
            Material::Sand,
        ),
        travel: V3::new(Fx::ZERO, top.sub(foot), Fx::ZERO),
        wait: 600,
        go: 900,
        stay: 900,
        back: 900,
        phase: 0,
    }
}

// ---------------------------------------------------------------------------
// The whole, and where it ends
// ---------------------------------------------------------------------------

/// Every box of the bucket's gallery.
pub fn solids() -> Vec<Solid> {
    a3()
}

/// **Put the lures on the plan**: the gallery and the bucket.
pub fn add(land: &Land, plan: &mut Plan) {
    plan.extras.extend(solids());
    plan.drifts.push(a3_drift(land));
}

/// **Where a pull ends**: a place to stand, the height of its top, how near
/// counts, in centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub id: &'static str,
    pub x: i32,
    pub z: i32,
    pub top: i32,
    pub r: i32,
}

/// The one end: the gallery.
pub fn spots() -> [Spot; 1] {
    [Spot {
        id: "A3 gallery",
        x: A3_LUMPS[0].0,
        z: A3_LUMPS[0].1,
        top: A3_TOP,
        r: 900,
    }]
}

/// Which pull's end is a body at `feet` standing on, if any (map metres).
pub fn reached(feet: V3) -> Option<&'static str> {
    let (x, y, z) = (to_cm(feet.x), to_cm(feet.y), to_cm(feet.z));
    spots().iter().find_map(|s| {
        let (dx, dz) = ((x - s.x) as i64, (z - s.z) as i64);
        let near = dx * dx + dz * dz <= (s.r as i64) * (s.r as i64);
        (near && (y - s.top).abs() <= 250).then_some(s.id)
    })
}

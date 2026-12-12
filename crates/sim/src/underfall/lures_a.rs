//! **Lures, round 1, ideator A** (`docs/world/lures-brief.md`, rows in
//! `docs/world/lures.md` under `## A`): four throwaway pulls on the far shore
//! of the lake, built from stand-in shapes and meant to be played blind and
//! cut. Nothing here is the design of anything; it exists to find out what a
//! walker goes to.
//!
//! - **A1, the shelf stair** (up there): fourteen pale brackets, like fungus
//!   on a trunk, wind up the north-east face of the nearest stem
//!   ([`S0`]) to a nest shelf 37 m over the water. Walked: every step is a
//!   2.7 m jump with a gap of a metre or two.
//! - **A2, the throat** (up there, a different column): a ring of low stones
//!   round an updraft at the foot of [`S4`], which lifts a body to a shelf
//!   40 m up; the only way down is a bracket stair that winds round the stem
//!   and ends 8.5 m over the plain (a drop that costs nothing). Up by wind,
//!   down by foot.
//! - **A3, the bucket** (the waterfall): a slab on a lift that rises beside
//!   the great fall to a gallery stuck to the water's face 58 m up.
//! - **A4, the cairn road** (out there): eleven pale standing stones, no two
//!   alike, from the foot of A1 across the plain to the throat of A2, so the
//!   first pull leaves a line to the second.
//!
//! **The reward is a stand-in.** Each pull ends at a [`Spot`] marked by a
//! pale stub; [`reached`] says which one a body is on, for the play tool and
//! the tests. What the top gives is the sight of the next pull.
//!
//! All of it is [`add`]ed to the plan with one call from [`super::plan`].
//! Positions are map metres, centimetres where a name says `cm`.

use super::layout::SHELF_UNDER;
use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::Vent;
use crate::valley::land::Land;

/// A stem, as `layout::parts` stands it: metres, its foot's radius and how
/// much of it is left at the top (percent). It stands from -5 to the lid.
#[derive(Clone, Copy, Debug)]
pub struct Stem {
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub flare: i32,
}

/// The nearest stem, at the lake's south-west corner.
pub const S0: Stem = Stem {
    x: -250,
    z: 640,
    r: 95,
    flare: 42,
};
/// A slim stem, 570 m on from it across the plain.
pub const S4: Stem = Stem {
    x: -340,
    z: 1210,
    r: 64,
    flare: 48,
};

impl Stem {
    /// Its radius at a height, in centimetres.
    pub fn radius_cm(&self, y_cm: i32) -> i32 {
        let (rb, rt) = (self.r * 100, self.r * self.flare);
        let span = (SHELF_UNDER + 5) * 100;
        rb + ((rt - rb) as i64 * (y_cm as i64 + 500) / span as i64) as i32
    }

    /// A point at `turn` (ten-thousandths of a turn, from +x toward +z) and
    /// `radial` centimetres from its axis, in centimetres.
    pub fn at(&self, turn: i32, radial: i32) -> (i32, i32) {
        let d = V3::from_turns(Fx::ratio(turn.rem_euclid(10_000), 10_000));
        (
            self.x * 100 + round(d.x.mul(Fx::from_int(radial))),
            self.z * 100 + round(d.z.mul(Fx::from_int(radial))),
        )
    }
}

/// Fixed point to the nearest whole number.
fn round(v: Fx) -> i32 {
    ((v.raw() as i64 + 32768) >> 16) as i32
}

/// Fixed point metres to centimetres.
fn to_cm(v: Fx) -> i32 {
    ((v.raw() as i64 * 100 + 32768) >> 16) as i32
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A hash of a few numbers, 0 to `m - 1`, by integer mixing alone.
fn mix(a: i32, b: i32, c: i32, m: i32) -> i32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA6B)
        ^ (c as u32).wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h % m as u32) as i32
}

/// A bit either side of nought, from a hash.
fn wobble(a: i32, b: i32, c: i32, span: i32) -> i32 {
    mix(a, b, c, 2 * span + 1) - span
}

/// **One bracket of a stair**: the middle of its main lump, in centimetres,
/// and the height of its top.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub x: i32,
    pub z: i32,
    pub top: i32,
    /// Where it is round the stem (ten-thousandths of a turn) and how far
    /// out its middle is.
    pub turn: i32,
    pub radial: i32,
}

/// The tangential spacing between one step's middle and the next's, in
/// centimetres: leaves a gap of about a metre between lumps (it was 1750, a
/// gap of 2.5 m, which walking down a step fell short of; 1600 overlapped the
/// slabs in places).
const SPACING: i32 = 1650;

/// **A stair's steps**: from `turn0`, `count` of them, each `rise` higher
/// (lower if negative) than the last and round the stem the way `sign`
/// says, the first at `top0`.
pub fn steps(stem: &Stem, turn0: i32, sign: i32, top0: i32, rise: i32, count: i32) -> Vec<Step> {
    let mut out = Vec::new();
    let mut turn = turn0;
    for k in 0..count {
        let top = top0 + rise * k + wobble(stem.x, k, 3, 12);
        let radial = stem.radius_cm(top) + 400;
        let (x, z) = stem.at(turn, radial);
        out.push(Step {
            x,
            z,
            top,
            turn,
            radial,
        });
        // The angle a spacing's arc takes at this radius.
        let dt = SPACING as i64 * 1_591_549 / 1000 / radial as i64;
        turn += sign * dt as i32;
    }
    out
}

/// Where a lump of a step is, in centimetres: out from the step's middle and
/// along the tangent (toward increasing turn).
pub fn lump_at(stem: &Stem, s: &Step, along: i32, out_by: i32) -> (i32, i32) {
    let d = V3::from_turns(Fx::ratio(s.turn.rem_euclid(10_000), 10_000));
    let rad = s.radial + out_by;
    (
        stem.x * 100
            + round(d.x.mul(Fx::from_int(rad)))
            + round(d.z.neg().mul(Fx::from_int(along))),
        stem.z * 100 + round(d.z.mul(Fx::from_int(rad))) + round(d.x.mul(Fx::from_int(along))),
    )
}

/// **The way from the end of the shelf's arm to its middle**, lump by lump,
/// in centimetres: the shelf is not a floor, and a straight line from one
/// end to the other cuts across air.
pub fn a2_walk() -> Vec<(i32, i32)> {
    let s = &a2_steps()[0];
    [
        (A2_ARM_TAN, A2_ARM_OUT),
        (A2_ARM_TAN, 700),
        (1300, 500),
        (900, 300),
        (420, 200),
        (0, 0),
    ]
    .iter()
    .map(|&(along, out_by)| lump_at(&S4, s, along, out_by))
    .collect()
}

/// The lumps of one step: a main one and a lobe either side, no two steps'
/// alike. A slab (thin, undercut) from the third step up; the first ones
/// stand on the ground.
fn bracket(stem: &Stem, s: &Step, k: i32, kind: u8) -> Vec<Solid> {
    let d = V3::from_turns(Fx::ratio(s.turn.rem_euclid(10_000), 10_000));
    // The tangent, toward increasing turn.
    let t = (d.z.neg(), d.x);
    let mut lumps: Vec<(i32, i32, i32)> = vec![
        // (along the tangent, out from the middle, radius)
        (-430 + wobble(k, 1, 5, 35), 100, 350 + wobble(k, 2, 5, 25)),
        (wobble(k, 3, 5, 25), 0, 520 + wobble(k, 4, 5, 30)),
        (420 + wobble(k, 5, 5, 35), 200, 380 + wobble(k, 6, 5, 25)),
    ];
    // Extra lumps go on the side away from the next step (a nest on the
    // way up, with the step below it on the increasing side; a shelf on the
    // way down, with the step below it on the decreasing side), so none
    // roofs a step it is 0.7 m over.
    if kind == 1 {
        lumps.push((-900 + wobble(k, 7, 5, 60), 350, 420));
    }
    if kind == 2 {
        lumps.push((900 + wobble(k, 8, 5, 60), 300, 450));
        lumps.push((1300, 500, 420));
        // An arm out over the plain to the throat's edge.
        lumps.push((A2_ARM_TAN, 700, 450));
        lumps.push((A2_ARM_TAN, A2_ARM_OUT, 380));
    }
    let mut out = Vec::new();
    for (along, out_by, r) in lumps {
        let rad = Fx::ratio(s.radial + out_by, 100);
        let ofs = Fx::ratio(along, 100);
        // The lump's middle: the step's own, moved out and along.
        let mid = V3::new(
            Fx::from_int(stem.x).add(d.x.mul(rad)).add(t.0.mul(ofs)),
            Fx::ZERO,
            Fx::from_int(stem.z).add(d.z.mul(rad)).add(t.1.mul(ofs)),
        );
        let (y0, y1) = if k < 2 {
            (cm(-300), cm(s.top))
        } else {
            (cm(s.top - 200), cm(s.top))
        };
        out.push(Solid::round(
            mid.x,
            mid.z,
            y0,
            y1,
            cm(r * 92 / 100),
            cm(r),
            Material::Sand,
        ));
    }
    out
}

/// The main lump of each of A1's steps, for walking the hops one at a time.
pub fn a1_mains() -> Vec<Solid> {
    let n = A1_COUNT as usize;
    a1_steps()
        .iter()
        .enumerate()
        .map(|(k, s)| bracket(&S0, s, k as i32, (k == n - 1) as u8).remove(1))
        .collect()
}

/// The main lump of each of A2's steps, the shelf first.
pub fn a2_mains() -> Vec<Solid> {
    a2_steps()
        .iter()
        .enumerate()
        .map(|(k, s)| bracket(&S4, s, 20 + k as i32, if k == 0 { 2 } else { 0 }).remove(1))
        .collect()
}

/// The stand-in cue: a pale stub, 2.6 m, on the edge of a step.
fn cue(stem: &Stem, s: &Step) -> Solid {
    // On the outer side of the step's middle, out of the way of a walk across.
    let (x, z) = stem.at(s.turn, s.radial + 330);
    Solid::round(
        cm(x),
        cm(z),
        cm(s.top - 30),
        cm(s.top + 260),
        cm(90),
        cm(60),
        Material::Sand,
    )
}

// ---------------------------------------------------------------------------
// A1: the shelf stair on the nearest stem
// ---------------------------------------------------------------------------

/// How many steps A1 has, and the height of the first and of each rise (cm).
pub const A1_COUNT: i32 = 14;
const A1_TOP0: i32 = 200;
const A1_RISE: i32 = 270;
/// Where A1's first step is round the stem: the east-north-east side, in the
/// water's edge, turning north as it climbs (toward the Lip's side).
const A1_TURN0: i32 = 1200;

/// A1's steps, the nest shelf last.
pub fn a1_steps() -> Vec<Step> {
    steps(&S0, A1_TURN0, -1, A1_TOP0, A1_RISE, A1_COUNT)
}

fn a1() -> Vec<Solid> {
    let st = a1_steps();
    let mut out = Vec::new();
    for (k, s) in st.iter().enumerate() {
        out.extend(bracket(&S0, s, k as i32, (k as i32 == A1_COUNT - 1) as u8));
    }
    out.push(cue(&S0, st.last().expect("steps")));
    out
}

// ---------------------------------------------------------------------------
// A2: the throat and the stair down
// ---------------------------------------------------------------------------

pub const A2_COUNT: i32 = 12;
const A2_TOP0: i32 = 4000;
const A2_RISE: i32 = -273;
/// The shelf's place round S4: on the side toward the Lip.
const A2_TURN0: i32 = 7960;
const A2_VENT_R: i32 = 400;
/// Where the vent lets go: three metres over the shelf.
const A2_VENT_TOP: i32 = 4300;

/// A2's steps from the shelf down.
pub fn a2_steps() -> Vec<Step> {
    steps(&S4, A2_TURN0, -1, A2_TOP0, A2_RISE, A2_COUNT)
}

/// The throat's middle, in centimetres: out along the shelf's arm, its rim
/// touching the arm's end.
pub fn a2_vent_at() -> (i32, i32) {
    let s = &a2_steps()[0];
    let d = V3::from_turns(Fx::ratio(s.turn.rem_euclid(10_000), 10_000));
    let (rad, tan) = (s.radial + A2_ARM_OUT + 380 + A2_VENT_R, A2_ARM_TAN);
    (
        S4.x * 100 + round(d.x.mul(Fx::from_int(rad))) + round(d.z.neg().mul(Fx::from_int(tan))),
        S4.z * 100 + round(d.z.mul(Fx::from_int(rad))) + round(d.x.mul(Fx::from_int(tan))),
    )
}

/// The middle of the arm's last lump, in centimetres: where a body let go by
/// the throat is steered.
pub fn a2_arm_end() -> (i32, i32) {
    let s = &a2_steps()[0];
    let d = V3::from_turns(Fx::ratio(s.turn.rem_euclid(10_000), 10_000));
    let (rad, tan) = (s.radial + A2_ARM_OUT, A2_ARM_TAN);
    (
        S4.x * 100 + round(d.x.mul(Fx::from_int(rad))) + round(d.z.neg().mul(Fx::from_int(tan))),
        S4.z * 100 + round(d.z.mul(Fx::from_int(rad))) + round(d.x.mul(Fx::from_int(tan))),
    )
}

/// How far out and along the shelf's arm reaches (cm).
const A2_ARM_OUT: i32 = 1300;
const A2_ARM_TAN: i32 = 1700;

fn a2() -> Vec<Solid> {
    let st = a2_steps();
    let mut out = Vec::new();
    for (k, s) in st.iter().enumerate() {
        out.extend(bracket(&S4, s, 20 + k as i32, if k == 0 { 2 } else { 0 }));
    }
    out.push(cue(&S4, &st[0]));
    // The ring: five low stones round the column, with the way in to the
    // north-east (toward the cairns) left open. Distances and sizes differ.
    let (vx, vz) = a2_vent_at();
    for (k, &(deg, dist, r, h)) in [
        (10, 760, 190, 220),
        (75, 820, 240, 160),
        (140, 700, 170, 280),
        (205, 850, 220, 190),
        (330, 790, 200, 240),
    ]
    .iter()
    .enumerate()
    {
        let d = V3::from_turns(Fx::ratio(deg + wobble(k as i32, 1, 9, 6), 360));
        let (x, z) = (
            vx + round(d.x.mul(Fx::from_int(dist))),
            vz + round(d.z.mul(Fx::from_int(dist))),
        );
        out.push(Solid::round(
            cm(x),
            cm(z),
            cm(-200),
            cm(h),
            cm(r + 40),
            cm(r - 30),
            Material::Rock,
        ));
    }
    out
}

fn a2_vents() -> Vec<Vent> {
    let (x, z) = a2_vent_at();
    vec![Vent::cm(x, z, A2_VENT_R, A2_VENT_TOP)]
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
// A4: the cairn road
// ---------------------------------------------------------------------------

/// The cairns, in centimetres: from the foot of A1 to the throat of A2, forty
/// metres apart give or take, wandering off the line a few.
pub const CAIRNS: [(i32, i32); 11] = [
    (-20800, 74200),
    (-22100, 78100),
    (-22600, 82600),
    (-24900, 86100),
    (-24700, 90300),
    (-26800, 93100),
    (-26200, 98000),
    (-28100, 101300),
    (-27500, 105800),
    (-29200, 108400),
    (-29000, 111500),
];

fn a4() -> Vec<Solid> {
    let mut out = Vec::new();
    for (k, &(x, z)) in CAIRNS.iter().enumerate() {
        let k = k as i32;
        // Three stacked lumps, a tapering column leaning a little.
        let h = 380 + mix(k, 1, 9, 220);
        let r = 85 + mix(k, 2, 9, 45);
        for layer in 0..3 {
            let y0 = -150 + (h + 150) * layer / 3;
            let y1 = -150 + (h + 150) * (layer + 1) / 3;
            let shrink = [100, 82, 58][layer as usize];
            let (dx, dz) = (wobble(k, layer, 4, 14), wobble(k, layer, 6, 14));
            out.push(Solid::round(
                cm(x + dx),
                cm(z + dz),
                cm(y0),
                cm(y1),
                cm(r * shrink / 100),
                cm(r * [88, 66, 40][layer as usize] / 100),
                Material::Sand,
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The whole, and where it ends
// ---------------------------------------------------------------------------

/// Every box of the four, in map order.
pub fn solids() -> Vec<Solid> {
    let mut out = a1();
    out.extend(a2());
    out.extend(a3());
    out.extend(a4());
    out
}

/// **Put the lures on the plan**: their boxes, the bucket and the updraft.
pub fn add(land: &Land, plan: &mut Plan) {
    plan.extras.extend(solids());
    plan.drifts.push(a3_drift(land));
    plan.vents.extend(a2_vents());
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

/// The four ends: the nest, the shelf over the throat, the gallery, and the
/// last cairn.
pub fn spots() -> [Spot; 4] {
    let n = a1_steps();
    let n = n.last().expect("steps");
    let s = a2_steps();
    let s = &s[0];
    let c = CAIRNS[CAIRNS.len() - 1];
    [
        Spot {
            id: "A1 nest",
            x: n.x,
            z: n.z,
            top: n.top,
            r: 900,
        },
        Spot {
            id: "A2 shelf",
            x: s.x,
            z: s.z,
            top: s.top,
            r: 3000,
        },
        Spot {
            id: "A3 gallery",
            x: A3_LUMPS[0].0,
            z: A3_LUMPS[0].1,
            top: A3_TOP,
            r: 900,
        },
        Spot {
            id: "A4 last cairn",
            x: c.0,
            z: c.1,
            top: 150,
            r: 800,
        },
    ]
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

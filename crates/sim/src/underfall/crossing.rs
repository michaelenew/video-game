//! **What stands on the crossing besides land** (round 9, the owner:
//! "a little more intricate than a true natural marsh- or lake-scape, with
//! some natural land bridges, a floating island or two, stone ledge overhangs,
//! etc, since the underfall seems to be an earth-primary light/dark-secondary
//! place in its magic"; `docs/world/land9/README.md`).
//!
//! The land bridges are the land itself ([`super::layout::CROSSING`]). This
//! file is the two kinds of thing that are not:
//!
//! - **Floating islands** (magicked stone, the course's magnetism rule): a
//!   disc of rock hung in the air over a pool, wide on top and narrowing
//!   under, a Novice's jump from the shore. One is *fixed* ([`FIXED`], a
//!   solid, pale and still) and one *bobs* ([`BOBBING`], a drift of
//!   [`BOB_TRAVEL`] up over [`BOB_GO`] frames, `sim::drift`). **Nothing is
//!   on them and nothing depends on them**: they are a place to see the lake
//!   from and the pit's plain statement that its stone does what stone does
//!   not. Each stands [`GAP`] or less off the shore and its top is at most
//!   [`REACH`] over the ground it is jumped from at its lowest, inside the
//!   Novice's tier (rise 3.0 m, run 4.5 m, `docs/world/underfall-sections.md`).
//! - **Ledge overhangs** ([`OVERHANGS`]): a bluff of rock on a bank with a slab
//!   stuck out of its top over the water, its underside [`CLEARANCE`] over the
//!   ground, and a step beside it to climb onto its roof. Three, on the main
//!   way's banks, none on the line itself.
//!
//! **Level data, no I/O, nothing in the snapshot**: positions are baked; each
//! height is the land's own ([`super::layout::land`]), so a change to the ground
//! moves the rock with it. Every shape is a [`Shape::Round`] or a
//! [`Shape::Turned`], never a box.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::drift::Drift;
use crate::fixed::Fx;
use crate::math::V3;
use crate::valley::land::Land;

/// How far an island's edge is from the shore it is jumped from, at the most,
/// centimetres (the Novice's tier: 4.5 m of run).
pub const GAP: i32 = 450;
/// How far over the ground it is jumped from an island's top is at its
/// lowest, at the most, centimetres (the Novice's tier: 3.0 m of rise).
pub const REACH: i32 = 300;
/// A floating island: where its middle is, the radius of its top and of its
/// underside, its top and its underside over the lake's surface (`y` 0), all
/// in centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Island {
    pub at: (i32, i32),
    pub top_radius: i32,
    pub under_radius: i32,
    pub top: i32,
    pub under: i32,
}

/// **The fixed island**, over the central pool between the two bridges.
pub const FIXED: Island = Island {
    at: (2600, 46800),
    top_radius: 520,
    under_radius: 250,
    top: 400,
    under: 90,
};

/// **The bobbing island**, in the lagoon east of the second bridge: at its
/// lowest its top is [`BOBBING`]`.top`, and it rises [`BOB_TRAVEL`] in
/// [`BOB_GO`] frames, stays [`BOB_WAIT`], and comes back.
pub const BOBBING: Island = Island {
    at: (9400, 43000),
    top_radius: 500,
    under_radius: 230,
    top: 340,
    under: 20,
};

pub const BOB_TRAVEL: i32 = 150;
pub const BOB_GO: u16 = 90;
pub const BOB_WAIT: u16 = 90;

/// How far under an overhang's slab the ground is, at the pillar, centimetres.
pub const CLEARANCE: i32 = 240;

/// **The three overhangs**: where the bluff stands (map centimetres) and the
/// way its slab points, out over the water, in thousandths of a turn from +x
/// (`z` a quarter).
pub const OVERHANGS: [(i32, i32, i32); 3] =
    [(5860, 22210, 0), (5430, 33200, 0), (1170, 49220, 875)];

impl Island {
    /// The island as a solid at its lowest.
    pub fn solid(&self) -> Solid {
        Solid::round(
            c(self.at.0),
            c(self.at.1),
            c(self.under),
            c(self.top),
            c(self.under_radius),
            c(self.top_radius),
            Material::Rock,
        )
    }
}

fn c(v: i32) -> Fx {
    crate::arena::cm(v)
}

fn height(land: &Land, x: i32, z: i32) -> i32 {
    (land.height(c(x), c(z)).raw() as i64 * 100 / 65536) as i32
}

/// One overhang: the bluff, the slab and the step, `[pillar, slab, step]`.
pub fn overhang(land: &Land, o: (i32, i32, i32)) -> [Solid; 3] {
    let (x, z, yaw) = o;
    let g = height(land, x, z);
    let d = V3::from_turns(Fx::ratio(yaw, 1000));
    let (dx, dz) = (
        (d.x.raw() as i64 * 100 / 65536) as i32,
        (d.z.raw() as i64 * 100 / 65536) as i32,
    );
    let pillar = Solid::round(
        c(x),
        c(z),
        c(g - 60),
        c(g + CLEARANCE + 20),
        c(170),
        c(130),
        Material::Rock,
    );
    let slab = Solid::turned(
        c(x + dx * 190 / 100),
        c(z + dz * 190 / 100),
        c(g + CLEARANCE),
        c(g + CLEARANCE + 80),
        c(340),
        c(190),
        Fx::ratio(yaw, 1000),
        Material::Rock,
    );
    // The step: beside the slab's near end, across its width, 1.4 m high.
    let (px, pz) = (-dz, dx);
    let (sx, sz) = (
        x + px * 330 / 100 + dx * 40 / 100,
        z + pz * 330 / 100 + dz * 40 / 100,
    );
    let sg = height(land, sx, sz);
    let step = Solid::round(
        c(sx),
        c(sz),
        c(sg - 60),
        c(g + 140),
        c(140),
        c(105),
        Material::Rock,
    );
    [pillar, slab, step]
}

/// **Every solid of the crossing's rock**: the overhangs and the fixed island.
pub fn solids(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    for o in OVERHANGS {
        out.extend(overhang(land, o));
    }
    out.push(FIXED.solid());
    out
}

/// **The bobbing island**, as a drift (map coordinates).
pub fn drifts() -> Vec<Drift> {
    vec![Drift {
        solid: BOBBING.solid(),
        travel: V3::new(Fx::ZERO, c(BOB_TRAVEL), Fx::ZERO),
        wait: BOB_WAIT,
        go: BOB_GO,
        stay: BOB_WAIT,
        back: BOB_GO,
        phase: 0,
    }]
}

/// **Put them on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
    plan.drifts.extend(drifts());
}

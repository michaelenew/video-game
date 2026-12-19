//! **The hill beside the great fall, the den at the foot of it, and the
//! stones in the spray** (round 4, `docs/world/up4-ideas-h.md` #3, #4 and #5;
//! the blind testers asked for "a way up the cliffs" and "the den"). **Rebuilt
//! on raised land** (2026-12-18, `docs/world/mound6`) and **reshaped**
//! (2026-12-19, `docs/world/course8`): the owner's rule is that natural terrain
//! has a natural shape, and the crag of the earlier passes -- a stepped
//! pyramid of boxes, then a 58 m wall with three spiral ways of treads laid
//! on it -- was called, by a blind tester, "a golden shrine with pillars".
//!
//! **What stands here now is a hill, and it is the land** (`layout::mounds`,
//! `valley::land::Mound`): a broad low dome off the lake's bed, walkable all
//! round, and two lower shoulders so the outline is not one cone. **Its
//! planned reason is the collapse's spoil**: when the ground gave way under
//! the roof (the opening, backlog 3) the big earth thing threw the heap up
//! beside the fall, and the den is where something burrowed into it. It is
//! natural, walkable, and a place to be. The crag and its three treads are
//! gone: what they did, a way to a height in sight of the fall, the course
//! does at the fall itself (`super::course`).
//!
//! **What this file adds to it, and all of it**:
//!
//! - **The den** ([`den`]): the porch, the mouth and the 18 m tunnel, a
//!   roofed block of boxes at the hill's east foot (the land over a tunnel
//!   cannot be a ceiling: a heightfield has no under), `x` -53 to -29.
//!   The den's way ([`den_way`]: the foot block, the spill, the porch) is a
//!   branch off the bed.
//! - **The stones in the spray** ([`stones`]): slabs standing out of the
//!   lake's floor in front of the fall, by a rule: a jittered grid, a chance
//!   that falls off with the distance from the fall's foot, and a height that
//!   rises toward it. Low (never over 3.4 m: a held jump gets onto any),
//!   and clear of the course's foot.
//!
//! **Data and rules, no I/O, nothing in the snapshot.** Every box is 0.3 m
//! thick or more (the renderer panics under 0.24). All in centimetres.

use crate::arena::{Material, Solid};

/// The lake's floor under the fall, `y`: the land there is flat at -3 m.
pub const FLOOR: i32 = -300;
/// How far down a pillar goes, so it never hangs over a sloping bank.
const FOOT: i32 = -1000;

/// The den's face, `z`, and where its back is.
pub const FACE_Z: i32 = 60000;

/// **The den's mouth**, in `x` from, to; its height; how deep the tunnel
/// runs; how far a corbel cuts in at the top (to a rounder hole).
pub const MOUTH_X: (i32, i32) = (-4500, -3700);
pub const MOUTH_H: i32 = 700;
pub const TUNNEL_DEEP: i32 = 1800;
pub const CORBEL: (i32, i32) = (100, 200);
/// The den's shell: how far the walls stand out of each side of the tunnel
/// and over the roof of the mouth, and the height of its top.
pub const SHELL_SIDE: i32 = 450;
pub const SHELL_TOP: i32 = 2000;

/// **The foot of the porch way**: a block at the lake's bed, the spill, the
/// porch. Each rises [`FOOT_RISE`] over the last (a Novice's held jump rises
/// 4.0; the first stands 30 cm clear of the water, which is at `y` 0).
pub const FOOT_RISE: i32 = 330;
pub const PORCH_TOP: i32 = FLOOR + 3 * FOOT_RISE;
/// The porch is as wide as the mouth and this much more at each side.
pub const PORCH_MARGIN: i32 = 200;
pub const PORCH_DEEP: i32 = 900;
/// A slab: `x`, `z`, and a height (a top, or over the floor).
pub type Slab = ((i32, i32), (i32, i32), i32);

/// The first block of the foot, and the two spilled slabs under the porch
/// (`x`, `z`; the second is the lower and lies beside the first, an
/// alternative way and the loose end of a spill).
pub const FOOT_BLOCK: ((i32, i32), (i32, i32)) = ((-4450, -3900), (57700, 58250));
pub const SPILLS: [Slab; 2] = [
    ((-4700, -3980), (58500, 59100), PORCH_TOP - FOOT_RISE),
    ((-3980, -3500), (58700, 59100), PORCH_TOP - FOOT_RISE - 30),
];
/// Blocks that fell beside the foot and lie as they fell: `x`, `z`, height
/// over the floor.
pub const FOOT_SCATTER: [Slab; 3] = [
    ((-5200, -4560), (57800, 58350), 160),
    ((-3820, -3240), (57450, 57950), 220),
    ((-5350, -4850), (58500, 59000), 270),
];

/// **The spray field**: where the fall's foot is (`x`, `z`) and the reach of
/// the field about it, the box the cells fill, the cell, how far a stone
/// stands off its cell's middle, the chance at the fall (percent), a
/// stone's size and its height over the floor (least, and the rise at the
/// fall's foot).
pub const FOOT_AT: (i32, i32) = (0, 59000);
pub const REACH: i32 = 5600;
pub const FIELD_X: (i32, i32) = (-6000, 4500);
pub const FIELD_Z: (i32, i32) = (53600, 58200);
pub const CELL: i32 = 700;
pub const OFF: i32 = 200;
pub const CHANCE: i32 = 85;
pub const STONE_SIZE: (i32, i32) = (300, 250);
pub const STONE_LOW: i32 = 100;
pub const STONE_RISE: i32 = 300;
/// A stone's top is never over this above the floor.
pub const STONE_MAX: i32 = 340;
/// How near the route and the fall's water a stone may stand.
pub const CLEAR: i32 = 400;
/// The great fall's water box in `x` and `z` (`layout`, `rent::FALLS`).
pub const WATER: ((i32, i32), (i32, i32)) = ((-1800, 1800), (58600, 59800));

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A value in `-r..=r`.
fn jitter(seed: u32, k: u32, r: i32) -> i32 {
    (mix(seed, k) % (2 * r as u32 + 1)) as i32 - r
}

/// One stand: `x`, `z` from-to, and the height of its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ledge {
    pub x: (i32, i32),
    pub z: (i32, i32),
    pub top: i32,
}

impl Ledge {
    /// The stand as a box a test can put a body on: a pillar from the floor, of
    /// rock. (A tread's own rock is [`Heap::boxes`], none of them a pillar.)
    pub fn solid(&self) -> Solid {
        Solid::cm(
            [self.x.0, FOOT, self.z.0],
            [self.x.1, self.top, self.z.1],
            Material::Rock,
        )
    }
}

// ---------------------------------------------------------------------------
// The ways: level data, baked from a walk of the land
// ---------------------------------------------------------------------------

/// A rectangle on the ground: `x` from-to, `z` from-to, centimetres.
pub type Rect = ((i32, i32), (i32, i32));

// ---------------------------------------------------------------------------
// The routes
// ---------------------------------------------------------------------------

/// How one stand is left for the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hop {
    /// A jump, up or down.
    Jump,
    /// A walk across a level.
    Walk,
}

/// **A way from the foot of the hill to the top**: its stands in order and
/// how each is left.
#[derive(Clone, Debug)]
pub struct Route {
    pub name: &'static str,
    /// Every stand: the ground it is entered from, the treads, the ground it
    /// is left onto.
    pub stands: Vec<Ledge>,
    /// How stand `i` is left for stand `i + 1`.
    pub hops: Vec<Hop>,
}

/// The porch: the stand in front of the den's mouth.
pub fn porch() -> Ledge {
    Ledge {
        x: (MOUTH_X.0 - PORCH_MARGIN, MOUTH_X.1 + PORCH_MARGIN),
        z: (FACE_Z - PORCH_DEEP, FACE_Z),
        top: PORCH_TOP,
    }
}

/// **The foot**: the block at the bed, the first spilled slab and the porch,
/// each [`FOOT_RISE`] over the last.
pub fn foot() -> Vec<Ledge> {
    let (fx, fz) = FOOT_BLOCK;
    let (sx, sz, st) = SPILLS[0];
    vec![
        Ledge {
            x: fx,
            z: fz,
            top: FLOOR + FOOT_RISE,
        },
        Ledge {
            x: sx,
            z: sz,
            top: st,
        },
        porch(),
    ]
}

/// A flat pad in front of the foot's first block, on the bed, to hop up from.
pub fn foot_pad() -> Ledge {
    let (fx, fz) = FOOT_BLOCK;
    Ledge {
        x: (fx.0 + 100, fx.0 + 100 + 300),
        z: (fz.0 - 150 - 300, fz.0 - 150),
        top: FLOOR,
    }
}

/// **The den's way**: the bed, the foot's block, the spill and the porch. A
/// branch off the bed and no route to the top.
pub fn den_way() -> Route {
    let mut stands = vec![foot_pad()];
    stands.extend(foot());
    let hops = vec![Hop::Jump; stands.len() - 1];
    Route {
        name: "the den's way",
        stands,
        hops,
    }
}

/// A stand that is a place on the ground and no block of its own: a pad.
pub fn is_pad(l: &Ledge) -> bool {
    l.top == FLOOR
}

// ---------------------------------------------------------------------------
// The den
// ---------------------------------------------------------------------------

fn sand(x: (i32, i32), z: (i32, i32), top: i32) -> Solid {
    Solid::cm([x.0, FOOT, z.0], [x.1, top, z.1], Material::Rock)
}

/// **The den**: the tunnel's floor (the porch's height) and its roof, the
/// wall at its end, the corbels that make the top of the hole round, and a
/// shell round them, a block that steps in as it rises. Its walls stand over
/// the ground beside it, and the land over the tunnel stays under the floor.
pub fn den() -> Vec<Solid> {
    let mut out = Vec::new();
    let p = PORCH_TOP;
    let (mx0, mx1) = MOUTH_X;
    let end = FACE_Z + TUNNEL_DEEP;
    let (wx0, wx1) = (mx0 - SHELL_SIDE, mx1 + SHELL_SIDE);
    let roof = p + MOUTH_H;
    // The tunnel's floor, in the porch's height, and the corbels.
    out.push(sand((mx0, mx1), (FACE_Z, end), p));
    for (a, b) in [(mx0, mx0 + CORBEL.0 + 100), (mx1 - CORBEL.0 - 100, mx1)] {
        out.push(Solid::cm(
            [a, roof - CORBEL.1, FACE_Z],
            [b, roof, end],
            Material::Rock,
        ));
    }
    // The walls beside the tunnel and the one at its end, to the roof.
    out.push(sand((wx0, mx0), (FACE_Z - 150, end + 500), roof));
    out.push(sand((mx1, wx1), (FACE_Z - 150, end + 500), roof));
    out.push(sand((mx0, mx1), (end, end + 500), roof));
    // The roof: over the walls and the hole, then one more block over it, in
    // from the edges, and a small one, so the top is a slope of steps.
    out.push(Solid::cm(
        [wx0, roof, FACE_Z - 150],
        [wx1, roof + 450, end + 500],
        Material::Rock,
    ));
    out.push(Solid::cm(
        [wx0 + 220, roof + 450 - 100, FACE_Z + 150],
        [wx1 - 160, SHELL_TOP, end + 300],
        Material::Rock,
    ));
    out.push(Solid::cm(
        [wx0 + 560, SHELL_TOP - 100, FACE_Z + 600],
        [wx1 - 520, SHELL_TOP + 280, end - 200],
        Material::Rock,
    ));
    out
}

/// A spilled slab under the porch.
pub fn spill(i: usize) -> Solid {
    let (x, z, top) = SPILLS[i];
    Solid::cm([x.0, FOOT, z.0], [x.1, top, z.1], Material::Rock)
}

/// The height of the porch and of the tunnel's floor.
pub fn porch_top() -> i32 {
    PORCH_TOP
}

/// **The ground the den and the foot of its way keep clear**, `x` and `z` from,
/// to (centimetres): the shell, the porch and the foot's blocks and a margin.
pub const fn den_clear() -> (i32, i32, i32, i32) {
    let foot_z = FOOT_BLOCK.1;
    (
        MOUTH_X.0 - SHELL_SIDE - 300,
        MOUTH_X.1 + SHELL_SIDE + 300,
        foot_z.0 - 600,
        FACE_Z + TUNNEL_DEEP + 800,
    )
}

/// **The mouth** as the space a body goes through: `x` from, to; `y` from
/// (the porch), to (under the lintel); `z` from the face to the tunnel's end.
pub fn mouth() -> ([i32; 3], [i32; 3]) {
    (
        [MOUTH_X.0, PORCH_TOP, FACE_Z],
        [MOUTH_X.1, PORCH_TOP + MOUTH_H, FACE_Z + TUNNEL_DEEP],
    )
}

/// **The blocks of the den's way**, and what lies at the foot of the porch way:
/// the foot's own, the other spill, and the blocks that fell beside it.
pub fn blocks() -> Vec<Solid> {
    let mut out: Vec<Solid> = Vec::new();
    for l in foot() {
        if l.top != PORCH_TOP && l.top != SPILLS[0].2 {
            out.push(l.solid());
        }
    }
    out.push(spill(0));
    out.push(spill(1));
    out.push(porch().solid());
    for &(x, z, h) in &FOOT_SCATTER {
        out.push(Solid::cm(
            [x.0, FOOT, z.0],
            [x.1, FLOOR + h, z.1],
            Material::Rock,
        ));
    }
    out
}

/// **The crag's boxes that are not a way**: the den.
pub fn crag() -> Vec<Solid> {
    den()
}

/// Every stand of the way up that is a block, for what keeps clear of it.
fn way() -> Vec<Ledge> {
    let mut out: Vec<Ledge> = foot();
    out.push(foot_pad());
    out.push(Ledge {
        x: SPILLS[1].0,
        z: SPILLS[1].1,
        top: SPILLS[1].2,
    });
    // The fall's course (`super::course`): its foot is a cluster of its own
    // stones, and the field's low ones keep clear of each.
    for s in super::course::course().stands.iter() {
        if s.top < super::course::LOOKOUT_TOP + 1000 {
            let r = s.radius_at(FLOOR).max(match s.form {
                super::course::Form::Slab { half, wide, .. } => half.max(wide),
                _ => 0,
            });
            out.push(Ledge {
                x: (s.at.0 - r, s.at.0 + r),
                z: (s.at.1 - r, s.at.1 + r),
                top: s.top,
            });
        }
    }
    out
}

/// **The stones in the spray**: one per cell of a jittered grid, by chance,
/// densest and highest at the fall's foot.
pub fn stones() -> Vec<Solid> {
    let route = way();
    let mut out = Vec::new();
    let (nx, nz) = (
        (FIELD_X.1 - FIELD_X.0) / CELL,
        (FIELD_Z.1 - FIELD_Z.0) / CELL,
    );
    for i in 0..nx {
        for j in 0..nz {
            let s = 5000 + (i * 97 + j) as u32;
            let cx = FIELD_X.0 + i * CELL + CELL / 2 + jitter(s, 1, OFF);
            let cz = FIELD_Z.0 + j * CELL + CELL / 2 + jitter(s, 2, OFF);
            let (dx, dz) = ((cx - FOOT_AT.0) as i64, (cz - FOOT_AT.1) as i64);
            let d = (dx * dx + dz * dz).isqrt() as i32;
            let near = (REACH - d).max(0);
            if near == 0 || (mix(s, 3) % 100) as i32 >= CHANCE * near / REACH {
                continue;
            }
            let w = STONE_SIZE.0 + (mix(s, 4) % STONE_SIZE.1 as u32) as i32;
            let dp = STONE_SIZE.0 + (mix(s, 5) % STONE_SIZE.1 as u32) as i32;
            let top = (FLOOR + STONE_LOW + near * STONE_RISE / REACH + jitter(s, 6, 30))
                .min(FLOOR + STONE_MAX);
            let b = Solid::cm(
                [cx - w / 2, FOOT, cz - dp / 2],
                [cx + w / 2, top, cz + dp / 2],
                Material::Rock,
            );
            if !clear_of(&b, &route) {
                continue;
            }
            out.push(b);
        }
    }
    out
}

/// Is a stone clear of the way up, the den and the fall's water by
/// [`CLEAR`]?
fn clear_of(b: &Solid, route: &[Ledge]) -> bool {
    let cm = |v: crate::fixed::Fx| (v.raw() as i64 * 100 / 65536) as i32;
    let (x0, x1, z0, z1) = (cm(b.min.x), cm(b.max.x), cm(b.min.z), cm(b.max.z));
    let apart = |ax: (i32, i32), az: (i32, i32)| {
        x1 + CLEAR <= ax.0 || x0 - CLEAR >= ax.1 || z1 + CLEAR <= az.0 || z0 - CLEAR >= az.1
    };
    route.iter().all(|l| apart(l.x, l.z))
        && apart(
            (MOUTH_X.0 - SHELL_SIDE, MOUTH_X.1 + SHELL_SIDE),
            (FACE_Z - 150, FACE_Z + TUNNEL_DEEP + 500),
        )
        && apart(WATER.0, WATER.1)
}

/// **Every box**, for the plan.
pub fn solids() -> Vec<Solid> {
    let mut out = crag();
    out.extend(blocks());
    out.extend(stones());
    out
}

/// **Where the way up stands**, as a box in metres `(x0, x1, z0, z1)` that
/// nothing else is to be put in (the growth's table asks): the hill, its
/// foot's shallows and the den.
pub const fn footprint() -> (i32, i32, i32, i32) {
    (-170, 5, 530, 700)
}

/// **Put the way up on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut crate::atlas::Plan) {
    plan.extras.extend(solids());
}

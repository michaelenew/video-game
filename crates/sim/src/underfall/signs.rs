//! **The first sign of the herd**, read on the way down before it is seen
//! close (`docs/world/creatures/lakestilts.md` C4: three-toed prints in the
//! mud as big as a player's chest, a down feather, a pale patch where a young
//! one stood).
//!
//! **Drawn-only, and data**: a table of marks on the ground, in centimetres
//! on the map, with no collision and nothing in the snapshot -- where a mark
//! is is a constant, so it cannot differ between two machines and a rollback
//! has nothing to restore. It costs the simulation nothing: no frame reads it.
//! `tests/underfall_herd.rs` holds that every mark is on dry or wading ground
//! and that the trail leads from the foot of the way down to the herd.
//!
//! Nothing draws it yet: there is no decal pattern in `crates/game` for a map
//! to follow (floor marks are drawn by the arenas' own tables), so this is for
//! the Picture lead -- lay each as a flat quad on the ground at `(x, z)`
//! (height from the land), turned `yaw` (a 16-bit turn, 0 along `+x`),
//! `size` centimetres across.

/// What a mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A three-toed print, a chest's width across, pointing the way it walked.
    Print,
    /// A pale down feather, a hand long, lying where it fell.
    Feather,
    /// A pale patch of trodden ground where a young one stood.
    Patch,
}

/// One mark: centre in centimetres on the map, a 16-bit turn, a width in
/// centimetres.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub yaw: u16,
    pub size: i32,
}

/// Where the trail starts: a few metres past the foot of the way down (the
/// last ledge, `x` 50, ends at `z` 101), by the carcass, in metres.
pub const FROM: (i32, i32) = (50, 110);
/// Where it ends: the edge of the shallows, at the herd's near rim.
pub const TO: (i32, i32) = (0, 324);

const PRINTS: usize = 29;
const FEATHERS: [(i32, i32); 3] = [(-3, 246), (4, 291), (-2, 318)];
const PATCH: (i32, i32) = (3, 326);

/// A small number in `-range..=range` from a slot: the trail wanders a little
/// and the two feet of a stride are not on one line.
const fn wobble(i: usize, salt: u32, range: i32) -> i32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h % (2 * range as u32 + 1)) as i32 - range
}

const COUNT: usize = PRINTS + FEATHERS.len() + 1;

const fn table() -> [Sign; COUNT] {
    let blank = Sign {
        kind: Kind::Print,
        x: 0,
        z: 0,
        yaw: 0,
        size: 0,
    };
    let mut out = [blank; COUNT];
    let (dx, dz) = (TO.0 - FROM.0, TO.1 - FROM.1);
    let mut i = 0;
    while i < PRINTS {
        // Along the line, a stride apart, the two feet 90 cm either side.
        let along = i as i32 * 100 / (PRINTS as i32 - 1);
        let side = if i % 2 == 0 { -90 } else { 90 };
        out[i] = Sign {
            kind: Kind::Print,
            x: FROM.0 * 100 + dx * along + side + wobble(i, 1, 60),
            z: FROM.1 * 100 + dz * along + wobble(i, 2, 120),
            // Walking toward the water: +z is a quarter turn from +x.
            yaw: (0x4000 + wobble(i, 3, 600)) as u16,
            size: 55 + wobble(i, 4, 8),
        };
        i += 1;
    }
    let mut k = 0;
    while k < FEATHERS.len() {
        out[PRINTS + k] = Sign {
            kind: Kind::Feather,
            x: FEATHERS[k].0 * 100,
            z: FEATHERS[k].1 * 100,
            yaw: wobble(k, 5, 30000) as u16,
            size: 30,
        };
        k += 1;
    }
    out[COUNT - 1] = Sign {
        kind: Kind::Patch,
        x: PATCH.0 * 100,
        z: PATCH.1 * 100,
        yaw: 0,
        size: 180,
    };
    out
}

/// **Every mark of the trail**, in the order it is walked: prints from the
/// foot of the way down to the shallows, three feathers, and the pale patch
/// at the water's edge.
pub static SIGNS: [Sign; COUNT] = table();

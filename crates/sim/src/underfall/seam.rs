//! **The climb in one minute: stone to stone, caught by light**
//! (`docs/world/climb22/README.md`, built in `docs/world/climb25/README.md`).
//! The climb's own table: every stone; the **rests**, broad ones each with a
//! great crystal, where a fighter is set down again, and the **slabs** that rise
//! when they are stood on. What they do is `crate::catch`.
//!
//! Level data, no state: integers, centimetres of the map.

use crate::arena::{Material, Solid, cm};
use crate::drift::{Drift, Kind};
use crate::fixed::Fx;
use crate::math::V3;

/// **Is the one-minute climb on the map**: the one place that swaps it for the
/// old climb beside the fall.
pub const LAID: bool = true;

/// A resting place: its middle, its top, and how far from its middle counts
/// as reached (and lights it), and where its crystal stands from the middle.
#[derive(Clone, Copy, Debug)]
pub struct Rest {
    pub at: (i32, i32),
    pub top: i32,
    pub reach: i32,
    pub crystal: (i32, i32),
}

/// The rests, from the bottom up.
pub const RESTS: [Rest; 7] = [
    rest((-2410, 53710), 615, 520, (-344, -119)),  // R0
    rest((-2300, 55220), 4600, 680, (-347, 175)),  // R1
    rest((820, 54540), 5060, 580, (-58, 402)),     // R2
    rest((2340, 55370), 10200, 550, (460, -154)),  // R3
    rest((-240, 56690), 10680, 680, (-315, 273)),  // R4
    rest((-1100, 55500), 15200, 500, (-299, 181)), // R5
    rest((-2150, 55030), 15710, 470, (327, 37)),   // R6
];

const fn rest(at: (i32, i32), top: i32, reach: i32, crystal: (i32, i32)) -> Rest {
    Rest {
        at,
        top,
        reach,
        crystal,
    }
}

/// A slab: its middle, half its width, its top at the bottom of its travel,
/// how far it rises, and its cruising speed (cm/s).
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub at: (i32, i32),
    pub half: i32,
    pub top: i32,
    pub rise: i32,
    pub speed: u16,
}

/// The slabs, from the bottom up: two throws, the long ride for the view, and
/// the way out. Each waits level with one rest and stops level with the next.
pub const SLABS: [Slab; 4] = [
    slab((-2290, 54480), 220, 615, 3985, 1600),  // S1
    slab((1730, 54620), 300, 5060, 5140, 600),   // S2
    slab((-370, 55970), 240, 10680, 4520, 1600), // S3
    slab((-2320, 55770), 240, 15710, 3290, 500), // S4
];

const fn slab(at: (i32, i32), half: i32, top: i32, rise: i32, speed: u16) -> Slab {
    Slab {
        at,
        half,
        top,
        rise,
        speed,
    }
}

/// A stone of the climb as it is laid: its middle, its top, its outline and how
/// thick. `underfall::course` makes its stands of these, and draws them so.
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub at: (i32, i32),
    pub top: i32,
    /// A disc's radius or a slab's half length; a slab's half width (0 for a
    /// disc) and its yaw, thousandths of a turn.
    pub half: i32,
    pub wide: i32,
    pub yaw: i32,
    pub deep: i32,
}

const fn disc(at: (i32, i32), top: i32, r: i32, deep: i32) -> Stone {
    long(at, top, (r, 0, 0), deep)
}
const fn long(at: (i32, i32), top: i32, shape: (i32, i32, i32), deep: i32) -> Stone {
    Stone {
        at,
        top,
        half: shape.0,
        wide: shape.1,
        yaw: shape.2,
        deep,
    }
}

/// Every stone, in the order of the way up (the rests among them; the slabs
/// are [`SLABS`]).
pub const STONES: [Stone; 21] = [
    disc((150, 52850), 275, 300, 110),                // A1
    long((-820, 52700), 325, (440, 280, 40), 90),     // A2
    disc((-1680, 53030), 485, 280, 160),              // A3
    disc((-1450, 53180), 485, 190, 160),              // A3 (its second piece)
    disc((-2410, 53710), 615, 520, 140),              // R0
    long((-2300, 55220), 4600, (680, 380, 60), 140),  // R1
    disc((-1260, 55970), 4730, 340, 240),             // B1
    long((-600, 55250), 4780, (290, 450, 30), 80),    // B2
    disc((-180, 54340), 4940, 280, 180),              // B3
    disc((820, 54540), 5060, 580, 140),               // R2
    long((2340, 55370), 10200, (550, 420, 0), 140),   // R3
    long((2090, 55730), 10200, (300, 260, 0), 140),   // R3 (its second piece)
    disc((2300, 56520), 10360, 380, 130),             // C1
    disc((1710, 57190), 10500, 280, 260),             // C2
    long((1020, 57110), 10560, (430, 280, 220), 100), // C3
    long((-240, 56690), 10680, (680, 400, 20), 140),  // R4
    disc((-1100, 55500), 15200, 500, 140),            // R5
    disc((-1190, 54510), 15260, 320, 150),            // D1
    long((-1300, 53630), 15420, (420, 280, 280), 90), // D2
    disc((-2150, 54120), 15550, 280, 220),            // D3
    disc((-2150, 55030), 15710, 470, 140),            // R6
];

/// Where the way out lets a fighter off: on the lid's top, west of the last
/// slab, and half how wide that place is.
pub const OUT: ((i32, i32), i32) = ((-2720, 55800), 120);

/// How thick a slab is.
pub const SLAB_THICK: i32 = 60;
/// A crystal: how far into the stone it starts, how tall, how thick at the
/// foot and at the tip.
const CRYSTAL: (i32, i32, i32, i32) = (30, 320, 45, 15);
/// The climb's own ground, where a fall is caught: `(x0, x1, z0, z1)`.
pub const GROUND: (i32, i32, i32, i32) = (-4500, 4000, 51000, 60000);

/// **Is this point (map metres) over the climb's own ground**?
pub fn over(p: V3) -> bool {
    p.x.raw() > cm(GROUND.0).raw()
        && p.x.raw() < cm(GROUND.1).raw()
        && p.z.raw() > cm(GROUND.2).raw()
        && p.z.raw() < cm(GROUND.3).raw()
}

impl Rest {
    /// The middle of its top, map metres.
    pub fn middle(&self) -> V3 {
        V3::new(cm(self.at.0), cm(self.top), cm(self.at.1))
    }

    /// Is a body with its feet here (map metres) standing on it?
    pub fn holds(&self, feet: V3) -> bool {
        // A quarter of a metre either way of its top is on it.
        let level = feet.y.sub(cm(self.top)).abs().raw() < Fx::ONE.raw() >> 2;
        level && feet.sub(self.middle()).flat_len().raw() <= cm(self.reach).raw()
    }

    fn great_crystal(&self) -> Solid {
        let (x, z) = (self.at.0 + self.crystal.0, self.at.1 + self.crystal.1);
        Solid::round(
            cm(x),
            cm(z),
            cm(self.top - CRYSTAL.0),
            cm(self.top + CRYSTAL.1),
            cm(CRYSTAL.2),
            cm(CRYSTAL.3),
            Material::Crystal,
        )
    }
}

/// The rests' crystals. The stones are the course's (`underfall::course`).
pub fn solids() -> Vec<Solid> {
    RESTS.iter().map(Rest::great_crystal).collect()
}

/// The slabs as drifts, each at the bottom of its travel.
pub fn slabs() -> Vec<Drift> {
    SLABS
        .iter()
        .zip(0u8..)
        .map(|(s, slot)| Drift {
            solid: Solid::cm(
                [s.at.0 - s.half, s.top - SLAB_THICK, s.at.1 - s.half],
                [s.at.0 + s.half, s.top, s.at.1 + s.half],
                Material::Rock,
            ),
            travel: V3::new(Fx::ZERO, cm(s.rise), Fx::ZERO),
            wait: 0,
            go: 0,
            stay: 0,
            back: 0,
            phase: 0,
            kind: Kind::Ridden {
                slot,
                speed: s.speed,
            },
            hands_speed: false,
        })
        .collect()
}

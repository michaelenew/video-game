//! **The climb in one minute: stone to stone, caught by light**
//! (`docs/world/climb22/README.md`, built in `docs/world/climb25/README.md`).
//! The climb's own table: the **rests**, broad stones each with a great
//! crystal, where a fighter is set down again, and the **slabs** that rise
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
    rest((-1600, 53050), 640, 560, (-360, 250)),
    rest((-2460, 52100), 4600, 580, (-380, 200)),
    rest((280, 50260), 5200, 600, (-150, -420)),
    rest((2190, 50400), 10200, 600, (320, -300)),
    rest((-140, 52130), 10800, 600, (-330, 300)),
    rest((-980, 51200), 15200, 540, (-360, 100)),
    rest((-2120, 51000), 15800, 520, (340, -150)),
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
    slab((-1600, 52240), 220, 640, 3960, 1600),
    slab((1200, 50330), 300, 5200, 5000, 600),
    slab((-140, 51270), 240, 10800, 4400, 1600),
    slab((-2250, 51780), 240, 15800, 3200, 500),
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

/// How thick a slab is, and how deep a rest's stone and how much narrower
/// under than over.
pub const SLAB_THICK: i32 = 60;
const REST_DEEP: i32 = 140;
/// A crystal: how far into the stone it starts, how tall, how thick at the
/// foot and at the tip.
const CRYSTAL: (i32, i32, i32, i32) = (30, 220, 35, 15);
/// The climb's own ground, where a fall is caught: `(x0, x1, z0, z1)`.
pub const GROUND: (i32, i32, i32, i32) = (-4500, 4000, 47500, 60000);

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

    fn stone(&self) -> Solid {
        Solid::round(
            cm(self.at.0),
            cm(self.at.1),
            cm(self.top - REST_DEEP),
            cm(self.top),
            cm(self.reach * 3 / 4),
            cm(self.reach),
            Material::Rock,
        )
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

/// The rests' stones and their crystals.
pub fn solids() -> Vec<Solid> {
    RESTS
        .iter()
        .flat_map(|r| [r.stone(), r.great_crystal()])
        .collect()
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

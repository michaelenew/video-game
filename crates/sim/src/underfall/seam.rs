//! **The climb in one minute: stone to stone, caught by light**
//! (`docs/world/climb22/README.md`, built in `docs/world/climb25/README.md`).
//! The climb's own table: every stone; the **rests**, broad ones each with a
//! great crystal, where a fighter is set down again, and the **slabs** that rise
//! when they are stood on. What they do is `crate::catch`.
//!
//! Level data, no state: integers, centimetres of the map.

use super::crystals::Cluster;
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
    rest((-990, 55370), 545, 460, (-280, -160)),   // R0
    rest((-1860, 56500), 4600, 380, (-158, 249)),  // R1
    rest((580, 54620), 5060, 580, (-171, -368)),   // R2
    rest((2360, 55340), 10200, 550, (460, -196)),  // R3
    rest((-220, 56690), 10680, 680, (-307, 274)),  // R4
    rest((-1300, 55500), 15200, 500, (-299, 181)), // R5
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
    slab((-1755, 55760), 280, 545, 4055, 1600),  // S1
    slab((1530, 54540), 300, 5060, 5140, 600),   // S2
    slab((-500, 55895), 240, 10680, 4520, 1600), // S3
    slab((-2320, 55810), 240, 15710, 3290, 500), // S4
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
    // Ahead of whoever arrives on the fall's apron, looking the way they
    // came: two steps and the first rest, its crystal on the way on. The row
    // turns no more than 25 degrees at either step.
    disc((80, 54660), 245, 290, 300),   // A1
    disc((-275, 55045), 395, 180, 120), // A2
    disc((-265, 55155), 395, 150, 90),  // A2 (its second piece)
    disc((-990, 55370), 545, 460, 140), // R0
    // Off the lift an arc, no turn over 55 degrees, round to the second rest.
    disc((-1860, 56500), 4600, 380, 140),             // R1
    disc((-1240, 57070), 4690, 260, 240),             // B1
    disc((-620, 56960), 4780, 270, 110),              // B2
    disc((-290, 56260), 4870, 250, 190),              // B3
    disc((30, 55560), 4960, 280, 150),                // B4
    disc((580, 54620), 5060, 580, 140),               // R2
    long((2360, 55340), 10200, (550, 420, 0), 140),   // R3
    long((2110, 55700), 10200, (300, 260, 0), 140),   // R3 (its second piece)
    disc((2400, 56380), 10320, 380, 130),             // C1
    disc((1700, 57200), 10460, 280, 260),             // C2
    long((980, 57260), 10560, (430, 280, 220), 100),  // C3
    long((-220, 56690), 10680, (680, 400, 20), 140),  // R4
    disc((-1300, 55500), 15200, 500, 140),            // R5
    disc((-1190, 54510), 15260, 320, 150),            // D1
    long((-1300, 53630), 15420, (420, 280, 280), 90), // D2
    disc((-2150, 54120), 15550, 280, 220),            // D3
    disc((-2150, 55030), 15710, 470, 140),            // R6
];

/// **The foot of the first step**, part of the same boulder: low lips that
/// cannot be missed. The first, against it on the shore side and half on the
/// bank, a body coming along the shore from either way meets as a step up from
/// the turf. The others stand a hand's breadth under a swimmer's climb
/// (`water_climb_out`) round its water sides and the second step's west and
/// north, so that whoever wades or swims at them is lifted on; the last of
/// them fills the hollow west of the second step, where a wader stopped.
pub const LIPS: [Stone; 5] = [
    disc((90, 54520), 130, 320, 100), // the shore's
    disc((-240, 54680), 50, 210, 0),  // west
    disc((140, 54920), 50, 240, 0),   // north
    disc((440, 54730), 50, 180, 0),   // east
    disc((-470, 55030), 50, 300, 0),  // the second step's, over the hollow
];

/// **The outcrop on the first rest's fall side**: three rocks grown together,
/// two large and one small, so that whoever gets up there by the near edge
/// faces stone and not the water. Its middle, its radius and its top; it goes
/// down the rest's own face, so that edge is closed. The slab's side is open.
pub const OUTCROP: [((i32, i32), i32, i32); 3] = [
    ((-775, 55745), 110, 785),
    ((-975, 55805), 130, 765),
    ((-1150, 55765), 70, 690),
];
/// How far down the outcrop goes: the first rest's underside.
const OUTCROP_FOOT: i32 = 405;

/// Where the way out lets a fighter off: on the lid's top, west of the last
/// slab, and half how wide that place is.
pub const OUT: ((i32, i32), i32) = ((-2720, 55800), 120);

/// How thick a slab is.
pub const SLAB_THICK: i32 = 60;
/// A crystal: how far into the stone it starts, how tall, how thick at the
/// foot and at the tip.
const CRYSTAL: (i32, i32, i32, i32) = (30, 220, 22, 8);
/// Where the crystal of rest `k` stands: on its top, map metres.
pub fn crystal_at(k: usize) -> V3 {
    let r = &RESTS[k];
    V3::new(
        cm(r.at.0 + r.crystal.0),
        cm(r.top),
        cm(r.at.1 + r.crystal.1),
    )
}

/// **The burst after rest `k`**: the stones of [`STONES`], in order, hopped
/// from it on the way to the slab of the next rest -- the next rest's own
/// stone or stones last. Empty where a slab leaves rest `k` (the even ones).
pub fn burst(k: usize) -> core::ops::Range<usize> {
    let first = |rest: usize| {
        let r = &RESTS[rest];
        STONES.iter().position(|s| s.at == r.at && s.top == r.top)
    };
    let end = |rest: usize| {
        let r = &RESTS[rest];
        STONES.iter().rposition(|s| s.top == r.top)
    };
    match k {
        // A slab leaves rests 0, 2, 4 and 6.
        _ if k % 2 == 0 => 0..0,
        _ => match (end(k), end(k + 1), first(k + 1)) {
            (Some(a), Some(b), Some(_)) => a + 1..b + 1,
            _ => 0..0,
        },
    }
}

/// The great light drawn about each rest's crystal
/// (`super::crystals::table`): its size (metres to the longest shard), the
/// ones above the third, the last one's, and its lean, hundredths of a metre in every metre up.
const LIGHT: (u8, u8, u8, i32) = (5, 6, 8, 8);

/// **Two small lights on the first two stones**, at their far edges, off
/// the line walked: `(x, z, top)`. What glows at eye height from the way in,
/// with the first rest's great one behind it.
const FIRST_LIGHTS: [(i32, i32, i32); 2] = [(170, 54790, 245), (-225, 55195, 395)];
const SMALL_LIGHT: u8 = 2;
/// A slab rest's small light: how far in from the reach toward the slab, and
/// how far to the side of the way, centimetres.
const EDGE: (i32, i32) = (130, 230);

/// **Three small lights round the first rest**, from where hands bring one up
/// over its front to beside the way on to the slab, closing up toward it:
/// `(bearing from the middle, thousandths of a turn from +x toward +z; how far
/// out, centimetres)`.
const ROUND_R0: [(i32, i32); 3] = [(83, 400), (250, 250), (355, 380)];
/// **The stones a small light says to go to**, where the way turns hard: the
/// second rest off the lift, the curve after it, and the one after the third.
const TURNS: [usize; 7] = [4, 5, 6, 7, 12, 13, 14];
/// On the side one comes from, how far in from the rim and how far round from
/// the line walked, away from the next stone (thousandths of a turn).
const ON_RIM: (i32, i32) = (45, 139);

/// Where the light on stone `i` of [`TURNS`] stands: map metres.
fn turn_light(i: usize) -> V3 {
    let s = &STONES[i];
    let mid = V3::new(cm(s.at.0), cm(s.top), cm(s.at.1));
    let toward = |p: (i32, i32)| {
        V3::new(cm(p.0 - s.at.0), Fx::ZERO, cm(p.1 - s.at.1)).normalized()
    };
    // The second rest is come to off the first slab.
    let from = if i == 4 { SLABS[0].at } else { STONES[i - 1].at };
    let (came, next) = (toward(from), toward(STONES[i + 1].at));
    let turns = crate::math::atan2_turns(came.z, came.x);
    let round = |by: i32| V3::from_turns(turns.add(Fx::ratio(by, 1000)));
    let (a, b) = (round(ON_RIM.1), round(-ON_RIM.1));
    let dot = |v: V3| v.x.mul(next.x).add(v.z.mul(next.z)).raw();
    let way = if dot(a) < dot(b) { a } else { b };
    let r = if s.wide > 0 { s.half.min(s.wide) } else { s.half };
    mid.add(way.scale(cm(r - ON_RIM.0)))
}

/// **The seven lights that climb beside the fall**: one cluster standing on
/// each rest, growing up where its solid crystal is. Lit from the start until
/// the drawing has a dark one.
pub fn lights() -> impl Iterator<Item = Cluster> {
    let n = if LAID { RESTS.len() } else { 0 };
    let up = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
    let small = move |at: V3, seed: u32| Cluster {
        at,
        dir: up,
        size: SMALL_LIGHT,
        seed,
        over_water: true,
    };
    let first = FIRST_LIGHTS
        .iter()
        .take(if LAID { FIRST_LIGHTS.len() } else { 0 })
        .map(move |&(x, z, top)| small(V3::new(cm(x), cm(top), cm(z)), z as u32));
    // And one at the edge of each slab's rest, toward the slab and a step to
    // one side of the way on to it: that stone is the one that lifts.
    let lifts = (0..if LAID { SLABS.len() } else { 0 }).map(move |k| {
        let (r, s) = (&RESTS[2 * k], &SLABS[k]);
        let way = V3::new(cm(s.at.0 - r.at.0), Fx::ZERO, cm(s.at.1 - r.at.1)).normalized();
        let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
        let at = r
            .middle()
            .add(way.scale(cm(r.reach - EDGE.0)))
            .add(side.scale(cm(EDGE.1)));
        small(at, k as u32)
    });
    let round = ROUND_R0
        .iter()
        .take(if LAID { ROUND_R0.len() } else { 0 })
        .map(move |&(bearing, out)| {
            let way = V3::from_turns(Fx::ratio(bearing, 1000));
            let at = RESTS[0].middle().add(way.scale(cm(out)));
            small(at, bearing as u32)
        });
    let turns = TURNS
        .iter()
        .take(if LAID { TURNS.len() } else { 0 })
        .map(move |&i| small(turn_light(i), i as u32));
    (0..n)
        .map(|k| {
            let r = &RESTS[k];
            let size = if k + 1 == RESTS.len() {
                LIGHT.2
            } else if k < 3 {
                // Smaller at the lowest three, which are seen from close by.
                LIGHT.0
            } else {
                LIGHT.1
            };
            // Each leans its own way, a little: away from the stone's middle.
            let lean = |v: i32| Fx::ratio(if v < 0 { -LIGHT.3 } else { LIGHT.3 }, 100);
            Cluster {
                at: crystal_at(k),
                dir: V3::new(lean(r.crystal.0), Fx::ONE, lean(r.crystal.1)).normalized(),
                size,
                seed: (k as u32).wrapping_mul(0x9E37_79B9),
                over_water: true,
            }
        })
        .chain(first)
        .chain(lifts)
        .chain(round)
        .chain(turns)
}

/// **Where one goes on from rest `k`**: the point on its rim, map
/// centimetres at its top, and the yaw from its middle toward the next stand
/// -- the slab's waiting place, or the first stone of the burst after it --
/// in thousandths of a turn, as [`Stone::yaw`] is (nought toward `+x`, a
/// quarter toward `+z`). Worked out from the tables, so a stone moved moves it.
pub fn leaving(k: usize) -> ((i32, i32, i32), i32) {
    let r = &RESTS[k];
    let to = if k % 2 == 0 {
        SLABS[k / 2].at
    } else {
        STONES[burst(k).start].at
    };
    let way = V3::new(cm(to.0 - r.at.0), Fx::ZERO, cm(to.1 - r.at.1));
    let turns = crate::math::atan2_turns(way.z, way.x);
    let dir = way.normalized();
    // Out from the middle while still on any piece of the rest's own stone:
    // two of the rests are two stones grown together.
    let mut out = 0;
    for far in (0..1500).step_by(5) {
        let x = r.at.0 + (dir.x.raw() as i64 * far as i64 >> 16) as i32;
        let z = r.at.1 + (dir.z.raw() as i64 * far as i64 >> 16) as i32;
        if STONES.iter().any(|s| s.top == r.top && s.covers((x, z))) {
            out = far;
        }
    }
    let at = |from: i32, d: Fx| from + (d.raw() as i64 * out as i64 >> 16) as i32;
    let yaw = ((turns.raw() & 0xFFFF) as i64 * 1000 >> 16) as i32;
    ((at(r.at.0, dir.x), r.top, at(r.at.1, dir.z)), yaw)
}

impl Stone {
    /// Is a point of the map (centimetres) within its outline?
    fn covers(&self, p: (i32, i32)) -> bool {
        let (dx, dz) = ((p.0 - self.at.0) as i64, (p.1 - self.at.1) as i64);
        if self.wide == 0 {
            return dx * dx + dz * dz <= (self.half as i64).pow(2);
        }
        let way = V3::from_turns(Fx::ratio(self.yaw, 1000));
        let (c, s) = (way.x.raw() as i64, way.z.raw() as i64);
        let along = (dx * c + dz * s) >> 16;
        let across = (dz * c - dx * s) >> 16;
        along.abs() <= self.half as i64 && across.abs() <= self.wide as i64
    }
}

/// Where the hole's shaft begins, its walls over the roof's underside.
pub const SHAFT_FOOT: i32 = 13500;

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

/// The outcrop's rocks ([`OUTCROP`]).
pub fn outcrop() -> impl Iterator<Item = Solid> {
    OUTCROP.iter().map(|&((x, z), r, top)| {
        Solid::round(
            cm(x),
            cm(z),
            cm(OUTCROP_FOOT),
            cm(top),
            cm(r),
            cm(r * 7 / 10),
            Material::Rock,
        )
    })
}

/// Slab `k` as a drift, at the bottom of its travel.
pub fn slab_drift(k: usize) -> Drift {
    let s = &SLABS[k];
    Drift {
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
            slot: k as u8,
            speed: s.speed,
        },
        hands_speed: false,
    }
}

/// The slabs as drifts, from the bottom up. An array: it is asked in a frame.
pub fn slabs() -> [Drift; SLABS.len()] {
    core::array::from_fn(slab_drift)
}

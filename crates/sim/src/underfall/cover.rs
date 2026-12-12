//! **The shore's cover, as one table** (the owner, 2026-12-08: "natural
//! terrain needs to have a natural shape to it", and the Look lead's list of
//! what natural shore cover is, `docs/world/status/look.md`). Where to stand
//! and watch the herd from was two rock outcrops and a row of reed stalks, all
//! ruled boxes (one hid the fallen body from every spot behind it); it is now
//! [`PROPS`], and **nothing else says what is on the bank**: the collision
//! ([`solids`]) and the renderer (`game::arenas`, which draws a boulder
//! layer, a reed stalk, a leaning step and a log from the solid's own
//! numbers) both read the table, as `rent.rs` and `lip.rs` are read.
//!
//! **Four kinds**, each made of what a body can stand on and shoot past:
//!
//! - **a boulder** ([`Prop::Boulder`]): a water-worn lump, rounder than it
//!   is wide, **stacked in two or three round layers** whose radii follow a
//!   sphere's, so a body steps up it and shots meet a curve; some are sunk
//!   to the shoulder (`sink`), standing in the shallows' edge;
//! - **a leaning pair** ([`Prop::Lean`]): two tilted slabs, each a stair of
//!   turned boxes stepped toward the other, that lean together and touch at
//!   the top: a tent of rock with a slot of shade between;
//! - **a reed bed** ([`Prop::Reeds`]): thin stalks, a body's width and more
//!   between, standing in a ragged oval (its radius swings with the bearing,
//!   the stalks thin out toward the edge, no two are alike in height);
//! - **a log** ([`Prop::Log`]): a driftwood trunk lying turned, grey and
//!   barkless, waist high at most.
//!
//! **Where**: all of it is on the dry bank at `z` 93-101, 26-37 m from the
//! herd's home ([`super::HERD_HOME`]) and out of its room (the herd wades `x`
//! +-24, `z` 105-145); the hunter's loop along `z` 89-90 and its drag from the
//! shallows to `(10, 90)` ([`super::LOOP`]) stay open: no boulder, slab or log
//! stands on the corridor `x -3..12`, and the stalks of the west bed stand a
//! body's width apart. **Heights are chosen for [`SPOTS`]**: a low boulder or
//! log (about a metre) is cover for a fighter who crouches and a rest for one
//! who stands, so from each spot the herd and the fallen body are in sight
//! standing and a line to the herd is covered crouched
//! (`tests/underfall.rs`).
//!
//! Data in centimetres on the map. A boulder's layers and the stalks are made
//! here by integer arithmetic from the numbers in the table; nothing is
//! random.

use crate::arena::{Material, Solid};
use crate::fixed::Fx;
use crate::valley::land::Land;

/// One thing on the bank. `x`, `z` are the middle, in centimetres.
#[derive(Clone, Copy, Debug)]
pub enum Prop {
    /// A boulder `r` across (a radius at its fattest) and `h` above the
    /// ground, sunk `sink` into it. All centimetres.
    Boulder {
        x: i32,
        z: i32,
        r: i32,
        h: i32,
        sink: i32,
    },
    /// Two slabs leaning together: the pair's middle, the way each slab runs
    /// (`yaw`, thousandths of a turn: 0 along `+x`, 250 along `+z`), their
    /// `half` length and `gap` apart at the foot, each stair `steps` of 70 cm
    /// leaning `lean` cm toward the other a step.
    Lean {
        x: i32,
        z: i32,
        yaw: i32,
        half: i32,
        gap: i32,
        steps: i32,
        lean: i32,
    },
    /// A bed of `n` stalks round the middle: `rx`, `rz` across (half-axes,
    /// cm), the tallest `tall` cm, a different `seed` for each bed.
    Reeds {
        x: i32,
        z: i32,
        rx: i32,
        rz: i32,
        n: i32,
        tall: i32,
        seed: i32,
    },
    /// A driftwood log: `len` long, `girth` across and tall, turned `yaw`.
    Log {
        x: i32,
        z: i32,
        yaw: i32,
        len: i32,
        girth: i32,
    },
}

/// **The bank's cover.** Two clusters of boulders, east and west of the
/// hunter's corridor, a leaning pair in the east, a reed bed in the west and
/// driftwood along the water's edge.
pub const PROPS: &[Prop] = &[
    // The east cluster: a tall heap to crouch behind, a low one beside it, a
    // half-sunk one at the water's edge, a pebble.
    Prop::Boulder {
        x: 1710,
        z: 9790,
        r: 150,
        h: 140,
        sink: 20,
    },
    Prop::Boulder {
        x: 2080,
        z: 9640,
        r: 115,
        h: 100,
        sink: 10,
    },
    Prop::Boulder {
        x: 2150,
        z: 9900,
        r: 160,
        h: 150,
        sink: 40,
    },
    Prop::Boulder {
        x: 1390,
        z: 9840,
        r: 85,
        h: 70,
        sink: 0,
    },
    Prop::Boulder {
        x: 1560,
        z: 9950,
        r: 95,
        h: 60,
        sink: 45,
    },
    Prop::Lean {
        x: 2420,
        z: 9760,
        yaw: 120,
        half: 120,
        gap: 150,
        steps: 3,
        lean: 26,
    },
    // The west cluster, with its own half-sunk stones.
    Prop::Boulder {
        x: -1500,
        z: 9820,
        r: 165,
        h: 150,
        sink: 15,
    },
    Prop::Boulder {
        x: -1000,
        z: 9760,
        r: 120,
        h: 95,
        sink: 10,
    },
    Prop::Boulder {
        x: -1720,
        z: 9950,
        r: 90,
        h: 130,
        sink: 30,
    },
    Prop::Boulder {
        x: -500,
        z: 9950,
        r: 105,
        h: 70,
        sink: 50,
    },
    Prop::Lean {
        x: -1180,
        z: 9930,
        yaw: 262,
        half: 120,
        gap: 150,
        steps: 3,
        lean: 28,
    },
    // The reeds: a ragged bed on the west flank, and a few stalks in the
    // shallows' edge.
    Prop::Reeds {
        x: -2290,
        z: 9860,
        rx: 190,
        rz: 190,
        n: 10,
        tall: 300,
        seed: 3,
    },
    Prop::Reeds {
        x: -900,
        z: 9560,
        rx: 260,
        rz: 110,
        n: 5,
        tall: 240,
        seed: 11,
    },
    // Driftwood: one across the west flank, one lying along the shallows' edge.
    Prop::Log {
        x: -1960,
        z: 9700,
        yaw: 400,
        len: 480,
        girth: 105,
    },
    Prop::Log {
        x: -700,
        z: 9500,
        yaw: 30,
        len: 320,
        girth: 55,
    },
];

/// **Where to stand**: the named places to watch the herd from, `(name, x, z)`
/// in centimetres, on dry ground. From each, standing, the herd's middle and
/// the fallen body ([`super::LOOP`]'s drag end) are in sight; crouched, a
/// line to the herd is covered. `tests/underfall.rs`.
pub const SPOTS: &[(&str, i32, i32)] = &[
    ("east heap", 1950, 9400),
    ("west heap", -1700, 9500),
    ("the log", -2100, 9600),
];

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

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A boulder's radii, by layer boundary, as a percent of `r`: a sphere's
/// profile with the poles cut off, which is what a stacked boulder is.
const THREE: [i32; 4] = [88, 99, 92, 56];
const TWO: [i32; 3] = [86, 100, 56];

/// The solids of one boulder, bottom layer first. The layers' middles are
/// out of true by a few centimetres, a different few each, so no two stand
/// like a stack of coins.
fn boulder(land: &Land, x: i32, z: i32, r: i32, h: i32, sink: i32) -> Vec<Solid> {
    boulder_on(land.height(cm(x), cm(z)), x, z, r, h, sink)
}

/// [`boulder`] on a surface of the caller's choosing (`growth`'s, which may be
/// a terrace's top rather than the land).
pub(super) fn boulder_on(ground: Fx, x: i32, z: i32, r: i32, h: i32, sink: i32) -> Vec<Solid> {
    let total = h + sink;
    let table: &[i32] = if total >= 120 { &THREE } else { &TWO };
    let layers = table.len() as i32 - 1;
    let mut out = Vec::new();
    for k in 0..layers {
        let y0 = ground.sub(cm(sink)).add(cm(total * k / layers));
        let y1 = ground.sub(cm(sink)).add(cm(total * (k + 1) / layers));
        let (rb, rt) = (r * table[k as usize] / 100, r * table[k as usize + 1] / 100);
        let slip = r / 10 + 1;
        let (dx, dz) = (
            mix(x, z, k, 2 * slip + 1) - slip,
            mix(z, x, k + 7, 2 * slip + 1) - slip,
        );
        out.push(Solid::round(
            cm(x + dx),
            cm(z + dz),
            y0,
            y1,
            cm(rb.max(30)),
            cm(rt.max(30)),
            Material::Rock,
        ));
    }
    out
}

/// A leaning pair: each slab a stair of `steps` turned boxes, 70 cm a step,
/// the first sunk a little in the ground.
fn lean(land: &Land, p: &Prop) -> Vec<Solid> {
    let Prop::Lean {
        x,
        z,
        yaw,
        half,
        gap,
        steps,
        lean,
    } = *p
    else {
        return Vec::new();
    };
    let ground = land.height(cm(x), cm(z));
    let turns = Fx::ratio(yaw, 1000);
    let d = crate::math::V3::from_turns(turns);
    // The slab's normal, in the floor plane.
    let (nx, nz) = (d.z.neg(), d.x);
    let mut out = Vec::new();
    for side in [-1i32, 1] {
        for k in 0..steps {
            // The foot is `gap / 2` out each way, and each step leans in.
            let off = side * gap / 2 - side * k * lean;
            let (ox, oz) = (nx.mul(cm(off)), nz.mul(cm(off)));
            let y0 = ground.add(cm(70 * k - if k == 0 { 20 } else { 0 }));
            let y1 = ground.add(cm(70 * (k + 1)));
            // A step is a little shorter than the one under it, as a slab
            // is cut.
            out.push(Solid::turned(
                cm(x).add(ox),
                cm(z).add(oz),
                y0,
                y1,
                cm(half - 8 * k),
                cm(18),
                turns,
                Material::Rock,
            ));
        }
    }
    out
}

/// A reed bed's stalks: thin boxes at places picked by the table's numbers.
/// The bed's reach swings with the bearing (a lobe or two), the stalks thin
/// out toward the edge, and no stalk is within a body's width of another.
fn reeds(land: &Land, p: &Prop) -> Vec<Solid> {
    let Prop::Reeds {
        x,
        z,
        rx,
        rz,
        n,
        tall,
        seed,
    } = *p
    else {
        return Vec::new();
    };
    let mut out: Vec<(i32, i32)> = Vec::new();
    let mut tries = 0;
    while (out.len() as i32) < n && tries < n * 40 {
        tries += 1;
        // A spot in the oval, more of them near the middle: the product of
        // two draws is thin at the edge. The lobes make the edge ragged.
        let (u, v) = (
            mix(seed, tries, 1, 2001) - 1000,
            mix(seed, tries, 2, 2001) - 1000,
        );
        let lobe = 70 + mix(seed, u / 250, 3, 40) + 12 * ((u / 200) % 3).abs();
        let (px, pz) = (
            x + rx * u / 1000 * lobe / 100,
            z + rz * v / 1000 * lobe / 100,
        );
        let edge = (u * u / 1000 + v * v / 1000).min(1000);
        if mix(seed, tries, 4, 1000) < edge {
            continue;
        }
        if out
            .iter()
            .any(|&(qx, qz)| (qx - px).abs() < 90 && (qz - pz).abs() < 90)
        {
            continue;
        }
        out.push((px, pz));
    }
    out.iter()
        .enumerate()
        .map(|(i, &(px, pz))| {
            let ground = land.height(cm(px), cm(pz));
            let h = tall * (62 + mix(seed, i as i32, 5, 38)) / 100;
            let w = 12 + mix(seed, i as i32, 6, 8);
            Solid {
                min: crate::math::V3::new(cm(px - w), ground.sub(cm(20)), cm(pz - w)),
                max: crate::math::V3::new(cm(px + w), ground.add(cm(h)), cm(pz + w)),
                material: Material::Grass,
                shape: crate::arena::Shape::Box,
            }
        })
        .collect()
}

/// A log lying on the ground.
fn log(land: &Land, p: &Prop) -> Vec<Solid> {
    let Prop::Log {
        x,
        z,
        yaw,
        len,
        girth,
    } = *p
    else {
        return Vec::new();
    };
    let ground = land.height(cm(x), cm(z));
    vec![Solid::turned(
        cm(x),
        cm(z),
        ground.sub(cm(girth / 4)),
        ground.add(cm(girth)),
        cm(len / 2),
        cm(girth / 2),
        Fx::ratio(yaw, 1000),
        Material::Wood,
    )]
}

/// **Every solid of the table**, in the table's order, for `land`.
pub fn solids(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    for p in PROPS {
        match *p {
            Prop::Boulder { x, z, r, h, sink } => out.extend(boulder(land, x, z, r, h, sink)),
            Prop::Lean { .. } => out.extend(lean(land, p)),
            // **A reed bed has no collision** (the blind playtest, 2026-12-12:
            // a blood mage hung by the hands from a stalk's top, 1.9 m up and
            // two hands wide, and no stick into the wall climbs a top with no
            // room on it, so every `w`, jump and goto held it there for 324
            // frames). A stalk is no cover and nothing to stand on; the
            // reeds that grow here are the growth table's (`growth.rs`).
            Prop::Reeds { .. } => {}
            Prop::Log { .. } => out.extend(log(land, p)),
        }
    }
    out
}

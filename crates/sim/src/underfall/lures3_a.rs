//! **Lures, round 3, ideator A: six stops** (`docs/world/lures3-ideas.md`,
//! rows `L3-1` .. `L3-6` of `docs/world/lures.md`). The owner (12-16): the
//! waterfall is the objective; the work is "several interesting stops that the
//! player can traverse, some of which come find them (fights)", in no order,
//! with no corridor. So these are places, not a path, spread over the plain
//! between the way down and the fall, each with something to overcome that a
//! **Novice** can (walk 7 m/s, a held jump of about 4 m, no wall-jump, no
//! ability) and something gained.
//!
//! **Sizing, all of it**: a step up is at most [`STEP`] (3.2 m) from the
//! footing a body stands on, a gap at most 5 m, every drop free (at most 9 m).
//! `tests/lures3_a.rs` walks every stop with a body that only walks and
//! holds the jump.
//!
//! - **L3-1 the root stair** ([`PILLAR`]): the near pillar, off the line to
//!   the fall: a trunk to the roof with three root steps winding up it to a
//!   gallery 9 m up. Going up pays: the pit, the fall's light.
//! - **L3-2 the hulk** ([`HULK`]): the caravan's wagon on its side near where
//!   you come to; a bed to hop on, a planked wall to hop on again, litter.
//! - **L3-3 the echo ring** ([`RING`]): fallen slabs round a bare floor with
//!   three gaps and a stone in the middle: where a fight comes to you and a
//!   Novice with one dodge can step out of its line by hopping a slab.
//! - **L3-4 the drip garden** ([`GARDEN`]): flowstone steps up the fall's west
//!   flank out of the deep, among stalagmites of every size.
//! - **L3-5 the plug** ([`PLUG`]): the caved-in tunnel, a rubble stair up the
//!   west wall to a ledge under a lintel, the mouth packed solid.
//! - **L3-6 the gouge** ([`GOUGE`]): two spoil berms 3 m high along the track
//!   of something that passed under, from the plug's side toward the ring.
//!
//! Every shape is a natural lump ([`blob`], tiled in strips by [`strips`], a handful of boxes each)
//! except the hulk, which is a made thing (boxes). Nothing is in the
//! snapshot. **Stand-ins:** the pillar's trunk reads as a stem, the roots as
//! wood; nothing here is a creature, a find or a drawn tunnel.

use crate::arena::{Material, Solid};
use crate::atlas::Plan;
use crate::fixed::Fx;
use crate::valley::land::Land;

use super::crag::Crag;
use super::layout::SHELF_UNDER;

/// The most a step up may be from the footing a body stands on, metres: the
/// Novice's held jump is 3.9-4.0.
pub const STEP: i32 = 3;

/// The pillar's foot, `(x, z)` in metres: 60 m west of the line to the fall.
pub const PILLAR: (i32, i32) = (-70, 205);
/// The trunk's radius, centimetres.
pub const TRUNK_R: i32 = 350;
/// The gallery's height, metres over the lake (the plain here is -0.7): three
/// steps of three over it.
pub const GALLERY_Y: i32 = 8;
/// Angles of the three root steps round the trunk, degrees (`x` = cos,
/// `z` = sin), the first facing the way down; the distance of each from the
/// trunk's middle, centimetres; the height of each top.
pub const ROOTS: [(i32, i32, i32); 3] = [(-72, 950, 2), (-36, 900, 5), (0, 880, 8)];

/// The hulk's middle, `(x, z)` metres.
pub const HULK: (i32, i32) = (-37, 88);
/// The top of the hulk's planked wall, metres (x10).
pub const HULK_WALL: i32 = 34;
/// The top of its bed, metres (x10).
pub const HULK_BED: i32 = 16;

/// The ring's middle, `(x, z)` metres; its radius, centimetres.
pub const RING: (i32, i32) = (30, 290);
pub const RING_R: i32 = 1500;
/// The slabs' angles, degrees: every thirty, but the three that are gaps
/// (north toward the fall, west toward the gouge, south toward the start).
pub const RING_GAPS: [i32; 3] = [90, 180, 270];
/// The stone in the middle, top in metres.
pub const RING_STONE: i32 = 3;

/// The garden's four steps, `(x, z)` centimetres and the radii, the first
/// step's height from the bed under it (the rest are three metres apart).
pub const GARDEN: [(i32, i32, i32, i32); 4] = [
    (-5000, 54000, 700, 650),
    (-4450, 54800, 700, 650),
    (-3900, 55600, 700, 650),
    (-3350, 56400, 650, 600),
];

/// The plug's stair: `x` of the first lump, metres, then each 5 m further
/// up the wall; `z` of the stair; how many.
pub const PLUG: (i32, i32, usize) = (-138, 252, 4);

/// The gouge: its stations `(x, z)` metres, the berms either side of it.
pub const GOUGE: [(i32, i32); 10] = [
    (-98, 272),
    (-88, 275),
    (-78, 280),
    (-68, 285),
    (-58, 288),
    (-48, 292),
    (-38, 291),
    (-28, 290),
    (-18, 291),
    (-8, 290),
];
/// How far each berm's middle is from the trench's, metres; the berm's top.
pub const BERM_OFF: i32 = 6;
pub const BERM_TOP: i32 = 3;
/// Stations where one berm is left open, `(station, north?)`: the trench's
/// saddles.
pub const SADDLES: [(usize, bool); 2] = [(3, true), (7, false)];

const UNIT: [(i32, i32); 16] = [
    (1000, 0),
    (924, 383),
    (707, 707),
    (383, 924),
    (0, 1000),
    (-383, 924),
    (-707, 707),
    (-924, 383),
    (-1000, 0),
    (-924, -383),
    (-707, -707),
    (-383, -924),
    (0, -1000),
    (383, -924),
    (707, -707),
    (924, -383),
];

fn mix(seed: u32, k: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h
}

/// A lump's outline in centimetres (raw material from round 2's `lures2_b`):
/// sixteen points, each pulled in by up to `wobble` percent, no two alike.
fn blob(cx: i32, cz: i32, rx: i32, rz: i32, seed: u32, wobble: i32) -> Vec<(i32, i32)> {
    blob_n(cx, cz, rx, rz, seed, wobble, 1)
}

/// The same lump with eight points (`every` 2): half the boxes.
fn blob8(cx: i32, cz: i32, rx: i32, rz: i32, seed: u32, wobble: i32) -> Vec<(i32, i32)> {
    blob_n(cx, cz, rx, rz, seed, wobble, 2)
}

fn blob_n(
    cx: i32,
    cz: i32,
    rx: i32,
    rz: i32,
    seed: u32,
    wobble: i32,
    every: usize,
) -> Vec<(i32, i32)> {
    UNIT.iter()
        .enumerate()
        .filter(|(k, _)| k % every == 0)
        .map(|(k, &(ux, uz))| {
            let r = 100 - (mix(seed, k as u32) % (wobble as u32 + 1)) as i32;
            (
                cx + (rx as i64 * ux as i64 * r as i64 / 100_000) as i32,
                cz + (rz as i64 * uz as i64 * r as i64 / 100_000) as i32,
            )
        })
        .collect()
}

fn lump(name: &'static str, outline: Vec<(i32, i32)>, bottom: i32, top: i32) -> Crag {
    Crag {
        name,
        bottom,
        top,
        lean: 0,
        ends: 0,
        step: STRIP,
        outline: Box::leak(outline.into_boxed_slice()),
    }
}

/// How wide a strip of a lump's collision is, centimetres: a lump is tiled in
/// boxes this wide along `x` (each as long in `z` as the outline leaves
/// across the whole strip), so a lump is a handful of boxes and not the
/// twenty `crag::slices` tiles it in to a quarter of a metre. The collision
/// is inside the outline by up to a third of a metre at its edges.
pub const STRIP: i32 = 120;

/// The span in `z` of a closed outline at `x`, centimetres.
fn span(outline: &[(i32, i32)], x: i32) -> Option<(i32, i32)> {
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for k in 0..outline.len() {
        let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        if x < x0 || x > x1 {
            continue;
        }
        let z = if a.0 == b.0 {
            for z in [a.1, b.1] {
                lo = lo.min(z);
                hi = hi.max(z);
            }
            continue;
        } else {
            a.1 as i64 + (b.1 - a.1) as i64 * (x - a.0) as i64 / (b.0 - a.0) as i64
        } as i32;
        lo = lo.min(z);
        hi = hi.max(z);
    }
    (lo < hi).then_some((lo, hi))
}

/// **A lump's collision in strips** (see [`STRIP`]): the outline must be
/// convex enough that a strip's span is what its two edges and middle leave.
fn strips(c: &Crag) -> Vec<Solid> {
    let xs: Vec<i32> = c.outline.iter().map(|p| p.0).collect();
    let (x0, x1) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
    let n = ((x1 - x0) / c.step.max(50)).max(1);
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (x0 + (x1 - x0) * k / n, x0 + (x1 - x0) * (k + 1) / n);
        let (mut lo, mut hi) = (i32::MIN, i32::MAX);
        for x in [a + 1, (a + b) / 2, b - 1] {
            match span(c.outline, x) {
                Some((l, h)) => {
                    lo = lo.max(l);
                    hi = hi.min(h);
                }
                None => {
                    lo = i32::MAX;
                }
            }
        }
        if hi - lo >= 50 {
            out.push(Solid::cm(
                [a, c.bottom * 100, lo],
                [b, c.top * 100, hi],
                Material::Rock,
            ));
        }
    }
    out
}

/// cos and sin of whole degrees, thousandths.
pub fn cos_sin(deg: i32) -> (i32, i32) {
    let d = deg.rem_euclid(360) as i64;
    let seg = d * 16 / 360;
    let t = d * 16 * 1000 / 360 - seg * 1000;
    let a = UNIT[seg as usize % 16];
    let b = UNIT[(seg as usize + 1) % 16];
    let x = a.0 as i64 + (b.0 - a.0) as i64 * t / 1000;
    let z = a.1 as i64 + (b.1 - a.1) as i64 * t / 1000;
    let n = isqrt(x * x + z * z).max(1);
    ((x * 1000 / n) as i32, (z * 1000 / n) as i32)
}

fn isqrt(v: i64) -> i64 {
    if v < 2 {
        return v;
    }
    let mut r = v;
    let mut x = (r + 1) / 2;
    while x < r {
        r = x;
        x = (r + v / r) / 2;
    }
    r
}

/// The land's height at a map point, whole metres (floor).
pub fn ground(land: &Land, x: i32, z: i32) -> i32 {
    land.height(Fx::from_int(x), Fx::from_int(z)).raw() >> 16
}

/// A box in centimetres.
fn cm(lo: [i32; 3], hi: [i32; 3], material: Material) -> Solid {
    Solid::cm(lo, hi, material)
}

/// **The stair up the wall to the plug's ledge**: for each lump, its middle
/// `(x, z)` in metres and its top. Each top is three over the last (the first
/// over the plain at the wall's foot), and each lump stands where the slope
/// has come up to meet it: the first `x` going up the wall, at least three
/// from the last lump, whose back edge is flush with its top, so the stair
/// is never a long step nor a gap.
pub fn plug_steps(land: &Land) -> Vec<(i32, i32, i32)> {
    let z = PLUG.1;
    let mut out: Vec<(i32, i32, i32)> = Vec::new();
    let mut x = PLUG.0;
    let mut prev = ground(land, PLUG.0 + 5, z);
    for _ in 0..PLUG.2 {
        let top = prev + 3;
        while ground(land, x - 3, z) < top - 1 && x > PLUG.0 - 60 {
            x -= 1;
        }
        out.push((x, z, top));
        prev = top;
        x -= 3;
    }
    out
}

/// **The first step's top of the garden**: three metres over the bed under
/// its middle (the land's floor, whole metres), so a hop from the bed makes it.
pub fn garden_tops(land: &Land) -> [i32; 4] {
    let bed = ground(land, GARDEN[0].0 / 100, GARDEN[0].1 / 100);
    [bed + 3, bed + 6, bed + 9, bed + 12]
}

/// Where the garden's stalagmites stand: `(x, z, radius, top)` in
/// centimetres / metres, scattered by hash with a floor on how near they
/// stand to each other (so no gap between two is under two metres) and how
/// near the steps' middles.
pub fn stalagmites(land: &Land) -> Vec<(i32, i32, i32, i32)> {
    let bed = ground(land, GARDEN[0].0 / 100, GARDEN[0].1 / 100);
    let mut out: Vec<(i32, i32, i32, i32)> = Vec::new();
    for k in 0..400u32 {
        if out.len() >= 15 {
            break;
        }
        let x = -7800 + (mix(77, k * 2) % 6800) as i32;
        let z = 52400 + (mix(77, k * 2 + 1) % 5400) as i32;
        let r = 55 + (mix(78, k) % 90) as i32;
        // Off the steps' footprints, and the lane to them.
        let on_steps = GARDEN
            .iter()
            .any(|&(sx, sz, rx, rz)| (x - sx).abs() < rx + 450 && (z - sz).abs() < rz + 450);
        // Off the fall's own sheet and the pool beyond.
        if on_steps || z > 58000 {
            continue;
        }
        let near = out
            .iter()
            .any(|&(ox, oz, or, _)| (x - ox).pow(2) + (z - oz).pow(2) < (r + or + 350).pow(2));
        if near {
            continue;
        }
        let top = bed + 4 + (mix(79, k) % 9) as i32;
        out.push((x, z, r, top));
    }
    out
}

/// **Every box of the six stops**, map coordinates.
pub fn solids(land: &Land) -> Vec<Solid> {
    let mut out = Vec::new();
    let add = |c: Crag, m: Material, out: &mut Vec<Solid>| {
        for mut s in strips(&c) {
            s.material = m;
            out.push(s);
        }
    };
    // L3-1: the trunk to the roof, the three root steps, the gallery, two nests.
    let (px, pz) = (PILLAR.0 * 100, PILLAR.1 * 100);
    add(
        lump(
            "the near pillar",
            blob(px, pz, TRUNK_R, TRUNK_R - 30, 3, 8),
            -4,
            SHELF_UNDER - 1,
        ),
        Material::Wood,
        &mut out,
    );
    for (k, &(deg, dist, top)) in ROOTS.iter().enumerate() {
        let (c, s) = cos_sin(deg);
        add(
            lump(
                "a root",
                blob(
                    px + dist * c / 1000,
                    pz + dist * s / 1000,
                    440,
                    420,
                    10 + k as u32,
                    8,
                ),
                -4,
                top,
            ),
            Material::Wood,
            &mut out,
        );
    }
    add(
        lump("the gallery", blob(px, pz, 650, 620, 20, 6), -4, GALLERY_Y),
        Material::Wood,
        &mut out,
    );
    for (k, &(dx, dz)) in [(-380, -300), (330, -380)].iter().enumerate() {
        add(
            lump(
                "a nest",
                blob8(px + dx, pz + dz, 90, 80, 30 + k as u32, 10),
                GALLERY_Y - 1,
                GALLERY_Y + 1,
            ),
            Material::Wood,
            &mut out,
        );
    }
    // L3-2: the hulk. The bed (a sideboard, now the floor), the planked floor
    // standing up behind it, a wheel, litter.
    let (hx, hz) = (HULK.0 * 100, HULK.1 * 100);
    let b = HULK_BED * 10;
    let w = HULK_WALL * 10;
    out.push(cm(
        [hx - 300, 0, hz - 130],
        [hx + 300, b, hz + 130],
        Material::Wood,
    ));
    out.push(cm(
        [hx - 300, 0, hz + 130],
        [hx + 300, w, hz + 230],
        Material::Wood,
    ));
    // The driver's bench at the head, a step on the bed.
    out.push(cm(
        [hx - 300, b, hz - 130],
        [hx - 150, b + 70, hz + 60],
        Material::Wood,
    ));
    // The bows: broken posts, pairs at three places along it, none in the
    // lane up to the wall.
    for (k, bx) in [-200, 20, 220].iter().enumerate() {
        let tall = if k == 1 { 150 } else { 290 };
        out.push(cm(
            [hx + bx, b, hz - 125],
            [hx + bx + 30, b + tall, hz - 95],
            Material::Wood,
        ));
    }
    // The wheel, standing against the wall's far side: hub and two spokes.
    out.push(cm(
        [hx + 380, 40, hz + 100],
        [hx + 420, 360, hz + 140],
        Material::Wood,
    ));
    out.push(cm(
        [hx + 380, 180, hz - 60],
        [hx + 420, 220, hz + 280],
        Material::Wood,
    ));
    out.push(cm(
        [hx + 370, 170, hz + 90],
        [hx + 430, 230, hz + 150],
        Material::Wood,
    ));
    // The tongue and the litter: crates thrown clear, a metre each.
    out.push(cm(
        [hx - 780, 0, hz - 30],
        [hx - 300, 40, hz + 30],
        Material::Wood,
    ));
    for &(dx, dz, e) in &[
        (-500, -420, 100),
        (-250, -520, 90),
        (620, -330, 110),
        (700, 50, 80),
    ] {
        out.push(cm(
            [hx + dx, 0, hz + dz],
            [hx + dx + e, e, hz + dz + e],
            Material::Wood,
        ));
    }
    // L3-3: the ring of slabs and the stone.
    let (rx, rz) = (RING.0 * 100, RING.1 * 100);
    let tops = [2, 3, 2, 3, 3, 2, 3, 3, 2, 3, 2, 3];
    for k in 0..12i32 {
        let deg = 30 * k;
        if RING_GAPS.contains(&deg) {
            continue;
        }
        let (c, s) = cos_sin(deg);
        add(
            lump(
                "a fallen slab",
                blob8(
                    rx + RING_R * c / 1000,
                    rz + RING_R * s / 1000,
                    370,
                    370,
                    50 + k as u32,
                    14,
                ),
                -4,
                tops[k as usize],
            ),
            Material::Rock,
            &mut out,
        );
    }
    add(
        lump(
            "the ring's stone",
            blob8(rx, rz, 230, 210, 70, 12),
            -4,
            RING_STONE,
        ),
        Material::Rock,
        &mut out,
    );
    // L3-4: the garden, stepped flowstone and its stalagmites.
    let g = garden_tops(land);
    for (k, &(x, z, a, b)) in GARDEN.iter().enumerate() {
        add(
            lump(
                "a flowstone step",
                blob(x, z, a, b, 90 + k as u32, 12),
                g[0] - 8,
                g[k],
            ),
            Material::Rock,
            &mut out,
        );
    }
    for (k, &(x, z, r, top)) in stalagmites(land).iter().enumerate() {
        add(
            lump(
                "a stalagmite",
                blob8(x, z, r, r, 110 + k as u32, 18),
                g[0] - 8,
                top,
            ),
            Material::Rock,
            &mut out,
        );
    }
    // L3-5: the plug's stair, its ledge, the lintel and the two jambs.
    let steps = plug_steps(land);
    for (k, &(x, z, top)) in steps.iter().enumerate() {
        add(
            lump(
                "rubble of the cave-in",
                blob(x * 100, z * 100, 450, 650, 130 + k as u32, 8),
                -4,
                top,
            ),
            Material::Rock,
            &mut out,
        );
    }
    if let Some(&(x, z, top)) = steps.last() {
        for (k, dz) in [-700, 700].iter().enumerate() {
            add(
                lump(
                    "a jamb",
                    blob8(x * 100 - 100, z * 100 + dz, 180, 160, 140 + k as u32, 8),
                    top,
                    top + 5,
                ),
                Material::Rock,
                &mut out,
            );
        }
        add(
            lump(
                "the lintel",
                blob(x * 100 - 150, z * 100, 280, 920, 150, 6),
                top + 3,
                top + 5,
            ),
            Material::Rock,
            &mut out,
        );
    }
    // L3-6: the berms.
    for (k, &(x, z)) in GOUGE.iter().enumerate() {
        for (north, dz) in [(true, BERM_OFF), (false, -BERM_OFF)] {
            if SADDLES.contains(&(k, north)) {
                continue;
            }
            let j = (mix(160, k as u32 * 2 + north as u32) % 60) as i32 - 30;
            add(
                Crag {
                    step: 260,
                    ..lump(
                        "a spoil berm",
                        blob8(
                            x * 100 + j,
                            (z + dz) * 100 + j,
                            650,
                            260,
                            170 + k as u32 * 2 + north as u32,
                            10,
                        ),
                        -4,
                        BERM_TOP,
                    )
                },
                Material::Ground,
                &mut out,
            );
        }
    }
    out
}

/// **Put the six stops on the plan**: one call from [`super::plan`].
pub fn put(plan: &mut Plan, land: &Land) {
    plan.extras.extend(solids(land));
}

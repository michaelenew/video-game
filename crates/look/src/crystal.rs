//! **The crystals of the Underfall's roof, as colour and as light**
//! (`docs/world/roof/light-plan.md`, step 2): the table
//! (`sim::underfall::crystals`) says where 1265 clusters hang; this says what
//! colour a shard is and what the whole roof of them does to the pit under it.
//!
//! The light is **a field, baked once**: a coarse grid over the pit, each
//! cell the sum of every cluster's falloff, turned into the colour and
//! strength of crystal light that reaches the ground, the walls and the
//! growth there. `game::crystal` puts it in a texture the paint shader reads
//! (`paint.wgsl`, `glow`), so all 1265 light the world for the price of one
//! texture read, and a roof that is bare over a place leaves it dark.
//!
//! Colours are sRGB, each channel at or under one, judged lit.

use sim::underfall::crystals::Cluster;

/// Where the grid starts, `[x, z]` in map metres, and how big a cell is and
/// how many a side: it covers the pit and its walls, 1280 m a side.
pub const MIN: [f32; 2] = [-640.0, -80.0];
pub const CELL: f32 = 5.0;
pub const SIDE: usize = 256;

/// **The light of a crystal**: a cool aqua, a little green, as a shard is
/// seen lit from inside. What the ground takes on under them.
pub const LIGHT: [f32; 3] = [0.42, 0.82, 0.96];

/// How far a cluster's light reaches, metres, by its size (1 to 5): its
/// falloff is `1 / (1 + (d / reach)^2)^2`, so most of it is inside this.
pub fn reach(size: u8) -> f32 {
    30.0 + 8.0 * size as f32
}

/// How much one cluster counts for, by its size.
pub fn weight(size: u8) -> f32 {
    (size as f32).powf(1.3)
}

/// What a roof this rich is worth in a cell, so that the sum saturates
/// rather than burns: `1 - exp(-energy / ENERGY)` is how much of the
/// brightest crystal light a cell has.
pub const ENERGY: f32 = 12.0;

/// **The least crystal light anywhere under the roof**, as a share of the
/// most: the roof is never quite bare of the glow in the rock, and a place a
/// player walks must read.
pub const FLOOR: f32 = 0.30;

/// **What the crystals give the lake**: the water is the standard material
/// (a lit translucent plane, not the paint), so it cannot read the field per
/// pixel; it glows with the field's own colour at about its average, as an
/// emissive (cd/m^2, pre-exposure) in a roofed place.
pub const WATER_LIGHT: f32 = 0.14;

/// How the field's share (0..1) becomes the light a cell is given: the
/// floor, then the rest by the sum.
pub fn level(energy: f32) -> f32 {
    FLOOR + (1.0 - FLOOR) * (1.0 - (-energy / ENERGY).exp())
}

/// The energy of the whole roof at a map point: the sum of every cluster's
/// falloff there. The reference the baked grid is tested against.
pub fn energy(clusters: &[Cluster], x: f32, z: f32) -> f32 {
    let mut e = 0.0;
    for c in clusters {
        let (cx, cz) = (c.at.x.to_f32_for_render(), c.at.z.to_f32_for_render());
        e += tail(c.size, x - cx, z - cz);
    }
    e
}

/// One cluster's share at an offset from it (flat), nothing past three reaches.
fn tail(size: u8, dx: f32, dz: f32) -> f32 {
    let r = reach(size);
    let u2 = (dx * dx + dz * dz) / (r * r);
    if u2 > 9.0 {
        return 0.0;
    }
    let f = 1.0 / ((1.0 + u2) * (1.0 + u2));
    weight(size) * f
}

/// **The grid, baked**: `SIDE * SIDE` texels, row by row from `MIN`, four
/// channels, all smooth to read between: **red** the crystals' level (0..1,
/// the light is `LIGHT` times it), **green** the sky's share through the
/// holes (the light is `SKY_LIGHT` times it), **blue and alpha** the way the
/// crystal light grows brighter, `x` and `z` as `0.5 + 0.5 v`, `v` the unit
/// direction times how sure the slope is (`SHAPE_SOFT`): the paint shader
/// reads the colour and the direction in the one fetch. Every cluster is
/// splatted into the cells it reaches, so it costs the clusters and not the
/// cells times the clusters.
pub fn bake(clusters: &[Cluster]) -> Vec<[u8; 4]> {
    let mut sum = vec![0.0f32; SIDE * SIDE];
    for c in clusters {
        let (cx, cz) = (c.at.x.to_f32_for_render(), c.at.z.to_f32_for_render());
        let reach3 = 3.0 * reach(c.size);
        let cells = |v: f32, lo: f32| {
            let a = ((v - reach3 - lo) / CELL).floor().max(0.0) as usize;
            let b = (((v + reach3 - lo) / CELL).ceil().max(0.0) as usize).min(SIDE - 1);
            (a, b)
        };
        let (i0, i1) = cells(cx, MIN[0]);
        let (j0, j1) = cells(cz, MIN[1]);
        for j in j0..=j1 {
            let z = MIN[1] + (j as f32 + 0.5) * CELL;
            for i in i0..=i1 {
                let x = MIN[0] + (i as f32 + 0.5) * CELL;
                sum[j * SIDE + i] += tail(c.size, x - cx, z - cz);
            }
        }
    }
    let level_at = |i: isize, j: isize| {
        let (i, j) = (
            i.clamp(0, SIDE as isize - 1) as usize,
            j.clamp(0, SIDE as isize - 1) as usize,
        );
        level(sum[j * SIDE + i])
    };
    let sky = sky_field();
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    (0..SIDE * SIDE)
        .map(|n| {
            let (i, j) = ((n % SIDE) as isize, (n / SIDE) as isize);
            let s = sky_at(
                &sky,
                MIN[0] + (i as f32 + 0.5) * CELL,
                MIN[1] + (j as f32 + 0.5) * CELL,
            );
            // Which way the crystal light grows brighter, from the crystals
            // alone (the sky's is brightest at a hole, and would point every
            // face there at the sky): the level's slope over 20 m, as a unit
            // direction times how sure it is.
            let g = [
                level_at(i + 2, j) - level_at(i - 2, j),
                level_at(i, j + 2) - level_at(i, j - 2),
            ];
            let len = g[0].hypot(g[1]);
            let k = if len > 0.0 {
                len / (len + SHAPE_SOFT) / len
            } else {
                0.0
            };
            [
                byte(level_at(i, j)),
                byte(s),
                byte(0.5 + 0.5 * g[0] * k),
                byte(0.5 + 0.5 * g[1] * k),
            ]
        })
        .collect()
}

/// **The sky's light through a hole**, added to the grid (step 3): the ground
/// under and round each opening is lit by the sky through it, brightest
/// under the hole and falling away with the distance from its edge, so the
/// Lip under the new hole is no longer the colour of the cave. Colour: the
/// sky's own, pale and a little warm. `SKY_PEAK` is the most of the grid's
/// light it gives a cell (the crystals' own is at most 1), and `SKY_REACH`
/// how far out from each hole's edge, metres, it falls to a third: the new
/// hole's (the Lip and the wreck's plain) and the fall's.
pub const SKY_LIGHT: [f32; 3] = [0.80, 0.90, 1.0];
pub const SKY_PEAK: f32 = 0.8;
/// Each hole's share of [`SKY_PEAK`], the new hole first: the new hole's ground is where the
/// fighter wakes and must not outshine the fall (`docs/world/fallgoal`).
pub const SKY_SHARE: [f32; 2] = [0.25, 1.0];
pub const SKY_REACH: [f32; 2] = [42.0, 60.0];

/// The holes' outlines, and the reach of each.
fn sky_field() -> Vec<(Vec<[f32; 2]>, f32)> {
    crate::lightwell::holes()
        .into_iter()
        .zip(SKY_REACH)
        .map(|(h, r)| (h.outline, r))
        .collect()
}

/// How much sky a map point gets through the holes, 0..1: for each, the
/// whole of it inside the opening, `exp(-d / reach)` outside it by `d`
/// metres from its edge; the brightest of them.
pub fn sky_at(holes: &[(Vec<[f32; 2]>, f32)], x: f32, z: f32) -> f32 {
    let mut best: f32 = 0.0;
    for (i, (outline, reach)) in holes.iter().enumerate() {
        let d = -crate::lightwell::depth_in(outline, x, z);
        let s = if d <= 0.0 { 1.0 } else { (-d / reach).exp() };
        best = best.max(s * SKY_SHARE.get(i).copied().unwrap_or(1.0));
    }
    best * SKY_PEAK
}

/// The glow's strength in the shader: the texel's light (0..1, linear) times
/// this is added to a surface's own colour as it is lit. Mirrored in
/// `paint.wgsl` (`GLOW_GAIN`), which a test holds the same.
pub const GAIN: f32 = 360.0;

/// **How the glow gives a surface its shape** (`paint.wgsl`): the share of it
/// a face turned straight down takes (`SHAPE_FLOOR`, a face turned up takes
/// all of it), how much a face turned toward the glow's bright side gains or
/// one turned from it loses (`SHAPE_TURN`), and how sure the
/// field's slope is read, 20 m, is baked: `SHAPE_SOFT` is the slope over it
/// that counts as sure. Mirrored in the shader.
pub const SHAPE_SOFT: f32 = 0.03;
pub const SHAPE_FLOOR: f32 = 0.2;
pub const SHAPE_TURN: f32 = 0.35;

/// **Above the roof it is day**: anything higher than this (metres: just
/// under the roof's top at 190, because the lid's own underside is ragged
/// and rises well over its 135) is lit by the sky at this many lux, flat,
/// because the sun's own light is off for the pit; what is seen through a
/// hole would otherwise be black. Mirrored in `paint.wgsl`.
pub const DAY_Y: f32 = 188.5;
pub const DAY_LUX: f32 = 5000.0;

/// **A shard**: its colour `t` of the way from root (0) to tip (1), for a
/// cluster's `seed` in `0..1` (`pick`): glassy, paler and brighter toward
/// the tip, a little teal or violet by the shard. Unlit, so it is what is
/// seen: judged against the dark of the cave, at or under one.
pub fn shard(pick: f32, t: f32, facet: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    // The hue wanders between aqua and a blue-violet, and stays a colour:
    // snow is what a crystal looks like when its tips go white, and the
    // glow is in the saturation and in the halo (`HALO`), not in white.
    let body = crate::tint::mix([0.06, 0.66, 0.90], [0.36, 0.48, 1.0], pick.clamp(0.0, 1.0));
    let tip = crate::tint::mix(body, [0.40, 1.0, 0.96], 0.55);
    let root = crate::tint::mix(body, [0.03, 0.12, 0.24], 0.6);
    let c = crate::tint::mix(root, tip, t * t * (3.0 - 2.0 * t));
    // A facet turned from the light is a step darker.
    let k = 0.66 + 0.34 * facet.clamp(0.0, 1.0);
    c.map(|v| (v * k).clamp(0.0, 1.0))
}

/// Where round a blade's section a corner is: one of its two sharp edges,
/// the middle of a broad face, or the face between.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Edge,
    Face,
    Heart,
}

/// **A blade of a great crystal**: [`shard`]'s colour, deeper on the faces so
/// that the edges read bright, and lit at the heart. `t` is 0 at the root and
/// 1 at the point.
pub fn blade(pick: f32, t: f32, facet: f32, part: Part) -> [f32; 3] {
    let skin = shard(pick, t, facet);
    let c = match part {
        Part::Edge => crate::tint::mix(skin, BLADE_EDGE, 0.45 + 0.55 * t),
        Part::Face => crate::tint::mix(skin, BLADE_DEEP, 0.45),
        Part::Heart => crate::tint::mix(skin, BLADE_HEART, 0.55 * (1.0 - (t - 0.55).abs())),
    };
    c.map(|v| v.clamp(0.0, 1.0))
}
pub const BLADE_EDGE: [f32; 3] = [0.90, 1.0, 1.0];
pub const BLADE_DEEP: [f32; 3] = [0.03, 0.20, 0.46];
pub const BLADE_HEART: [f32; 3] = [0.55, 0.96, 1.0];

/// **A cluster's halo**: a soft disc of its own colour laid over the dark
/// round it, in light added to the picture, so that from a long way off a
/// cluster is a lamp and not a fleck of ice. Its colour, its radius in
/// metres by the cluster's size (1 to 5), and how much of the colour is there
/// at the middle (alpha, 0..1; the rim is nothing).
pub const HALO: [f32; 3] = [0.16, 0.62, 0.95];
/// How much narrower a halo is across a cluster's axis than along it.
pub const HALO_NARROW: f32 = 0.6;
/// A great crystal's halo is laid blade by blade: the colour at the middle of
/// one blade's, and of the long one along the crack at their roots.
pub const HALO_BLADE: f32 = 0.20;
pub const HALO_ROOT: f32 = 0.30;
pub fn halo_radius(size: u8) -> f32 {
    3.0 + 1.6 * size as f32
}
pub fn halo_core(size: u8) -> f32 {
    0.07 + 0.02 * size as f32
}

/// **The light a shard gives off, for the point lights**: its colour and
/// how many lumens a cluster of `size` is given (the fixed pool of
/// `game::crystal`, shadowless).
pub fn pool_lumens(size: u8) -> f32 {
    18_000_000.0 * (0.5 + 0.25 * size as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::underfall::crystals::table;

    #[test]
    fn the_ground_under_a_hole_is_lit_by_the_sky_and_falls_away() {
        let holes = sky_field();
        // Under the new hole (the Lip's front) against far in the pit.
        let (under, near, far) = (
            sky_at(&holes, -30.0, 30.0),
            sky_at(&holes, -30.0, -60.0),
            sky_at(&holes, -400.0, 700.0),
        );
        assert!(under > near && near > far, "{under} {near} {far}");
        assert!(far < 0.01 * SKY_PEAK + 1e-3);
        let grid = bake(table());
        // And in the baked grid: the cell under the opening has sky in it, one
        // far from both holes none.
        let at = |x: f32, z: f32| {
            let (i, j) = (
                ((x - MIN[0]) / CELL) as usize,
                ((z - MIN[1]) / CELL) as usize,
            );
            grid[j * SIDE + i][1]
        };
        assert!(at(-30.0, 30.0) > at(-400.0, 700.0) + 30);
    }

    #[test]
    fn the_light_is_never_above_one() {
        assert!(LIGHT.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(
            SKY_LIGHT
                .iter()
                .chain(&HALO)
                .all(|v| (0.0..=1.0).contains(v))
        );
        for pick in [0.0, 0.5, 1.0] {
            for t in [0.0, 0.5, 1.0] {
                for f in [0.0, 1.0] {
                    assert!(shard(pick, t, f).iter().all(|v| (0.0..=1.0).contains(v)));
                    for part in [Part::Edge, Part::Face, Part::Heart] {
                        let c = blade(pick, t, f, part);
                        assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
                    }
                }
            }
        }
    }

    #[test]
    fn the_baked_grid_is_the_sum_and_is_brighter_under_a_rich_roof() {
        let t = table();
        let grid = bake(t);
        assert_eq!(grid.len(), SIDE * SIDE);
        // A cell agrees with the sum worked out directly.
        let (i, j) = (SIDE / 2, SIDE / 3);
        let (x, z) = (
            MIN[0] + (i as f32 + 0.5) * CELL,
            MIN[1] + (j as f32 + 0.5) * CELL,
        );
        let want = (level(energy(t, x, z)) * 255.0).round() as i32;
        assert!((grid[j * SIDE + i][0] as i32 - want).abs() <= 1);
        // Nowhere in the pit is it below the floor, and somewhere it is full.
        let pit = |x: f32, z: f32| x.abs() < 500.0 && z > 0.0 && z < 900.0;
        let mut top = 0;
        for (n, g) in grid.iter().enumerate() {
            let (i, j) = (n % SIDE, n / SIDE);
            let (x, z) = (
                MIN[0] + (i as f32 + 0.5) * CELL,
                MIN[1] + (j as f32 + 0.5) * CELL,
            );
            if pit(x, z) {
                assert!(g[0] as f32 >= FLOOR * 255.0 - 1.0);
            }
            top = top.max(g[0]);
        }
        assert!(top > 230, "the brightest cell is {top}");
    }

    /// How long the bake takes (the hitch on first entering a roofed place):
    /// `cargo test --release -p look the_bake_takes -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn the_bake_takes() {
        let t = table();
        let start = std::time::Instant::now();
        let grid = bake(t);
        eprintln!("bake: {:?} for {} texels", start.elapsed(), grid.len());
    }
}

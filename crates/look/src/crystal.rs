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

/// **The grid, baked**: `SIDE * SIDE` texels, row by row from `MIN`, each the
/// linear crystal light there (`LIGHT` times its level) in bytes, and the
/// level itself in the alpha. Every cluster is splatted into the cells it
/// reaches, so it costs the clusters and not the cells times the clusters.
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
    let lin = crate::tint::linear(LIGHT);
    sum.iter()
        .map(|&e| {
            let l = level(e);
            let b = |v: f32| (v * l * 255.0).round().clamp(0.0, 255.0) as u8;
            [b(lin[0]), b(lin[1]), b(lin[2]), (l * 255.0).round() as u8]
        })
        .collect()
}

/// The glow's strength in the shader: the texel's light (0..1, linear) times
/// this is added to a surface's own colour as it is lit. Mirrored in
/// `paint.wgsl` (`GLOW_GAIN`), which a test holds the same.
pub const GAIN: f32 = 360.0;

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
    // The hue wanders between aqua and a blue-violet.
    let body = crate::tint::mix([0.20, 0.72, 0.88], [0.42, 0.55, 0.98], pick.clamp(0.0, 1.0));
    let tip = crate::tint::mix(body, [0.86, 0.99, 1.0], 0.65);
    let root = crate::tint::mix(body, [0.05, 0.16, 0.26], 0.55);
    let c = crate::tint::mix(root, tip, t * t * (3.0 - 2.0 * t));
    // A facet turned from the light is a step darker.
    let k = 0.62 + 0.38 * facet.clamp(0.0, 1.0);
    c.map(|v| (v * k).clamp(0.0, 1.0))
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
    fn the_light_is_never_above_one() {
        assert!(LIGHT.iter().all(|v| (0.0..=1.0).contains(v)));
        for pick in [0.0, 0.5, 1.0] {
            for t in [0.0, 0.5, 1.0] {
                for f in [0.0, 1.0] {
                    assert!(shard(pick, t, f).iter().all(|v| (0.0..=1.0).contains(v)));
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
        assert!((grid[j * SIDE + i][3] as i32 - want).abs() <= 1);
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
                assert!(g[3] as f32 >= FLOOR * 255.0 - 1.0);
            }
            top = top.max(g[3]);
        }
        assert!(top > 230, "the brightest cell is {top}");
    }
}

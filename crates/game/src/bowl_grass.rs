//! **The bowl's grass near the eye**: the pit's own blades and tufts
//! (`crate::cover::build`, swaying in the same wind), placed by what the
//! bowl's ground is at each spot (`crate::bowl_ground`), in its patches' own
//! shades. Small white and yellow flowers in drifts, taller grass at the
//! trees' feet and along the trail, and none on trail, rock or water.

use std::collections::HashMap;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::mesh::MeshTag;
use look::bowl::Kind as Ground;
use look::cover::{self, Band, Kind, Tuft};
use sim::atlas::Atlas;
use sim::underfall::bowl;

use crate::bowl_ground::{Lie, kind, lie, patch};
use crate::country::Country;
use crate::paint::{Materials, Paint, Sway};
use crate::shapes::hash01;

/// Metres between sites, close under the eye and further off.
const DENSE_SPACE: f32 = 0.55;
const NEAR_SPACE: f32 = 0.9;
/// A tile whose nearest point is this close is built dense, and kept so to
/// the second.
const DENSE: (f32, f32) = (13.0, 19.0);
/// Lattice points a side of a tile at which the land's slow questions are
/// asked, and read between.
const ASK: usize = 5;

/// The tiles of grass drawn: the entity, if anything grows there, and whether
/// it was built dense.
#[derive(Default)]
pub struct Grass {
    tiles: HashMap<(i32, i32), (Option<Entity>, bool)>,
    paint: Option<Handle<Paint>>,
}

impl Grass {
    /// Let go of all of it.
    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, (e, _)) in self.tiles.drain() {
            if let Some(e) = e {
                commands.entity(e).despawn();
            }
        }
    }
}

struct Land<'a> {
    atlas: &'a Atlas,
    country: Country,
}

impl cover::Ground for Land<'_> {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.country.height(self.atlas, x, z)
    }

    fn depth(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}

/// Is the water over this point, if any, a hand deep at most?
fn atlas_dry(atlas: &Atlas, x: f32, z: f32) -> bool {
    let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
    atlas.upper.as_ref().is_none_or(|u| {
        u.land
            .sample(fx(x), fx(z))
            .water
            .is_none_or(|w| w.sub(u.land.height(fx(x), fx(z))).to_f32_for_render() < 0.15)
    })
}

/// A tile's tufts, and for each the colours it takes.
fn place(atlas: &Atlas, t: (i32, i32), dense: bool) -> (Vec<Tuft>, Vec<[[f32; 3]; 3]>) {
    let size = cover::TILE;
    let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
    let step = size / (ASK - 1) as f32;
    let mut lies = [(Lie::default(), 0.0f32); ASK * ASK];
    for (i, l) in lies.iter_mut().enumerate() {
        let (x, z) = (x0 + (i % ASK) as f32 * step, z0 + (i / ASK) as f32 * step);
        let h = |x: f32, z: f32| crate::storey::upper_height(atlas, x, z);
        let slope = ((h(x + 0.5, z) - h(x - 0.5, z)).hypot(h(x, z + 0.5) - h(x, z - 0.5))) / 1.0;
        *l = (lie(atlas, x, z), slope);
    }
    let asked = |x: f32, z: f32| {
        let (u, v) = (
            ((x - x0) / step).clamp(0.0, (ASK - 1) as f32 - 1e-3),
            ((z - z0) / step).clamp(0.0, (ASK - 1) as f32 - 1e-3),
        );
        let (i, j) = (u as usize, v as usize);
        let at = |i: usize, j: usize| lies[j * ASK + i];
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        let (fu, fv) = (u - i as f32, v - j as f32);
        let slope = (a.1 + (b.1 - a.1) * fu) * (1.0 - fv) + (c.1 + (d.1 - c.1) * fu) * fv;
        (Lie::between(a.0, b.0, c.0, d.0, fu, fv), slope)
    };
    let mut tufts = Vec::new();
    let mut colours = Vec::new();
    let mut add = |x: f32, z: f32, grows: Kind, size: f32, seed: u32, ground: Ground| {
        // The unsupported meadow grows on the moving turf in
        // bowl_holes::breakage. A streamed tuft here would hang in air.
        if crate::bowl_holes::edge_off(x, z) < 0. {
            return;
        }
        let (_, mine) = patch(x, z);
        let h = |salt| hash01(seed, salt, 161);
        // A colour to a drift: white, yellow, and here and there violet.
        let bloom = match crate::land::patches(x, z, 19.0, 163) {
            v if v > 0.54 => 0,
            v if v > 0.27 => 1,
            _ => 2,
        };
        tufts.push(Tuft {
            x,
            z,
            kind: grows,
            size,
            yaw: h(1) * std::f32::consts::TAU,
            lean: 0.25 + 0.4 * h(2),
            tone: h(3),
            damp: 0.3,
            seed,
        });
        colours.push(if size > 1.5 {
            look::river::REED
        } else {
            look::bowl::blade(ground, mine, bloom)
        });
    };
    let grassy = |g: Ground| {
        matches!(
            g,
            Ground::Meadow | Ground::Straw | Ground::Clover | Ground::Lush
        )
    };
    let space = if dense { DENSE_SPACE } else { NEAR_SPACE };
    let n = (size / space) as u32;
    let each = size / n as f32;
    for j in 0..n {
        for i in 0..n {
            let seed = (t.0 as u32)
                .wrapping_mul(73_856_093)
                .wrapping_add((t.1 as u32).wrapping_mul(19_349_663))
                .wrapping_add(j * n + i);
            let h = |salt| hash01(seed, salt, 165);
            let x = x0 + (i as f32 + h(1)) * each;
            let z = z0 + (j as f32 + h(2)) * each;
            let (l, slope) = asked(x, z);
            let ground = kind(x, z, slope, l);
            // A few reeds, in clumps, where the water meets the bank.
            if !l.wet()
                && (-0.6..1.4).contains(&l.bank())
                && atlas_dry(atlas, x, z)
                && crate::land::patches(x, z, 6.0, 175) > 0.72
                && h(8) < 0.3
            {
                // The stems are tall grass in the reed's colours, with no
                // seed head: a head stays when its blades have thinned away.
                add(x, z, Kind::Grass, 1.9 + 0.8 * h(9), seed, ground);
                continue;
            }
            if !grassy(ground) {
                // A few stones on the gravel and the scree.
                if matches!(ground, Ground::Scree | Ground::Gravel) && !l.wet() && h(3) < 0.12 {
                    add(x, z, Kind::Pebble, h(4), seed, ground);
                }
                continue;
            }
            let bare = crate::bowl_ground::bare(x, z);
            // Stands of long grass through the bare stretches.
            if bare > 0.4 && crate::land::patches(x, z, 9.0, 177) > 0.67 && h(11) < 0.45 {
                add(x, z, Kind::Grass, 1.1 + 0.4 * h(12), seed, ground);
                continue;
            }
            // Thick in patches, thin between them.
            let thick = crate::land::patches(x, z, 4.5, 167);
            let beside = crate::bowl_ground::trail_off(x, z) < look::bowl::TRAIL_HALF + 1.3;
            if h(3) > 0.25 + 1.3 * (thick - 0.25) + 0.25 * bare && !beside {
                continue;
            }
            let drift = crate::land::patches(x, z, 11.0, 169) > 0.56 - 0.1 * bare
                && crate::land::patches(x, z, 3.0, 171) > 0.42;
            if drift {
                // Short in a drift, so the heads stand clear of it.
                let flower = h(5) < 0.34 + 0.2 * bare;
                let grows = if flower { Kind::Flower } else { Kind::Grass };
                let tall = if flower { 1.0 } else { 0.0 };
                add(x, z, grows, tall, seed, ground);
            } else if h(10) < 0.008 + 0.05 * bare {
                add(x, z, Kind::Flower, h(4), seed, ground);
            } else if beside {
                add(x, z, Kind::Grass, 0.6 + 0.4 * h(4), seed, ground);
            } else if h(6) < 0.012 {
                add(x, z, Kind::Pebble, 1.0, seed, ground);
            } else {
                add(x, z, Kind::Grass, 0.05 + 0.45 * thick * h(4), seed, ground);
            }
        }
    }
    // Taller round the foot of each tree that stands on this tile.
    for (k, &(tx, tz, _, thick)) in bowl::TREES.iter().enumerate() {
        let (tx, tz) = (tx as f32 / 100.0, tz as f32 / 100.0);
        if tx < x0 || tx >= x0 + size || tz < z0 || tz >= z0 + size {
            continue;
        }
        let thick = thick as f32 / 100.0;
        let many = if dense { 22 } else { 12 };
        for i in 0..many {
            let h = |salt| hash01(k as u32, i * 8 + salt, 173);
            let turn = h(1) * std::f32::consts::TAU;
            let far = thick * 1.5 + 1.1 * h(2) * h(2);
            let (x, z) = (tx + turn.cos() * far, tz + turn.sin() * far);
            let (l, slope) = asked(x.clamp(x0, x0 + size), z.clamp(z0, z0 + size));
            let ground = kind(x, z, slope, l);
            if grassy(ground) {
                let seed = (k as u32) << 8 | i;
                add(x, z, Kind::Grass, 0.55 + 0.25 * h(3), seed, ground);
            }
        }
    }
    (tufts, colours)
}

/// **Load, level and drop the grass round the camera.** True if there is more
/// to build.
#[allow(clippy::too_many_arguments)]
pub fn tiles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Materials,
    grass: &mut Grass,
    atlas: &Atlas,
    country: Country,
    root: Entity,
    at: Vec3,
    started: &Instant,
    max_tiles: usize,
    max_ms: f32,
) -> bool {
    let size = cover::TILE;
    let near = |t: (i32, i32)| {
        let (x0, z0) = (t.0 as f32 * size, t.1 as f32 * size);
        let dx = (x0 - at.x).max(at.x - x0 - size).max(0.0);
        let dz = (z0 - at.z).max(at.z - z0 - size).max(0.0);
        dx.hypot(dz)
    };
    grass.tiles.retain(|&t, &mut (e, dense)| {
        let d = near(t);
        let keep =
            d <= cover::NEAR_TILE + cover::KEEP && if dense { d <= DENSE.1 } else { d > DENSE.0 };
        if !keep && let Some(e) = e {
            commands.entity(e).despawn();
        }
        keep
    });
    let paint = grass
        .paint
        .get_or_insert_with(|| {
            materials.paint.add(Paint {
                sway: Sway::Near,
                // Half: the bowl's grass, which takes no ink (`paint.wgsl`).
                color: Vec4::new(1.0, 1.0, 1.0, 0.5),
                ..Paint::white()
            })
        })
        .clone();
    let reach = cover::NEAR_TILE;
    let lo = ((at.x - reach) / size).floor() as i32;
    let lz = ((at.z - reach) / size).floor() as i32;
    let mut work: Vec<(f32, (i32, i32))> = Vec::new();
    for tz in lz..=((at.z + reach) / size).floor() as i32 {
        for tx in lo..=((at.x + reach) / size).floor() as i32 {
            let t = (tx, tz);
            let d = near(t);
            if d <= reach && !grass.tiles.contains_key(&t) {
                work.push((d, t));
            }
        }
    }
    work.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut behind = work.len() > max_tiles;
    let ground = Land { atlas, country };
    let palette = look::palette::Palette::under(&look::skies::bowl().resolved());
    for (n, (d, t)) in work.into_iter().take(max_tiles).enumerate() {
        if n > 0 && started.elapsed().as_secs_f32() * 1000.0 > max_ms {
            behind = true;
            break;
        }
        let dense = d <= DENSE.0;
        let (tufts, colours) = match country {
            Country::Bowl => place(atlas, t, dense),
            Country::Camp => crate::camp_grass::place(atlas, t, dense),
        };
        let e = (!tufts.is_empty()).then(|| {
            let corner = Vec3::new(t.0 as f32 * size, 0.0, t.1 as f32 * size);
            // The colours are by the tuft's place in the list.
            let own = |one: &Tuft| {
                let i = (one as *const Tuft as usize - tufts.as_ptr() as usize)
                    / std::mem::size_of::<Tuft>();
                colours.get(i).copied()
            };
            let band = if dense { Band::Dense } else { Band::Near };
            let mesh = crate::cover::build(&tufts, band, &ground, &palette, corner, 1.0, &own);
            commands
                .spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_translation(corner),
                    MeshTag(0),
                    crate::cover::Swaying,
                    bevy::pbr::NotShadowCaster,
                    ChildOf(root),
                    Name::new("the grass"),
                ))
                .id()
        });
        grass.tiles.insert(t, (e, dense));
    }
    behind
}

//! **What stands and grows in the bowl**: the table's trees
//! (`sim::underfall::bowl::TREES`) with crowns, broad ones in the groves and
//! pines among them, bushes under the groves, and pines on the ridges and the
//! walls' ledges. Drawn with the pit's tree forms (`forms::growth`), by the
//! same near and far hand-over (`crate::growth`).
//!
//! The table's trees are the simulation's: their trunks are what a body meets.
//! The copse moves with the back's plates. Reeds, bushes and remote
//! ridge trees add cover and distance without blocking a path.

use bevy::prelude::*;
use sim::atlas::Atlas;
use sim::underfall::bowl;
use sim::underfall::growth::{Kind, Plant};

use crate::country::Country;
use crate::shapes::hash01;

/// How many of the table's first trees stand in the groves.
const IN_GROVES: usize = 346;

fn height(atlas: &Atlas, x: f32, z: f32) -> f32 {
    crate::storey::upper_height(atlas, x, z)
}

/// The land's normal and slope there.
fn normal(atlas: &Atlas, x: f32, z: f32) -> (Vec3, f32) {
    let e = 0.5;
    let dx = (height(atlas, x + e, z) - height(atlas, x - e, z)) / (2.0 * e);
    let dz = (height(atlas, x, z + e) - height(atlas, x, z - e)) / (2.0 * e);
    (Vec3::new(-dx, 1.0, -dz).normalize(), dx.hypot(dz))
}

/// How far a map point is from the crest's line, metres.
fn from_crest(at: Vec2) -> f32 {
    let mut best = f32::MAX;
    for (i, a) in bowl::CREST.iter().enumerate() {
        let b = bowl::CREST[(i + 1) % bowl::CREST.len()];
        let a = Vec2::new(a.0 as f32, a.1 as f32) / 100.0;
        let along = Vec2::new(b.0 as f32, b.1 as f32) / 100.0 - a;
        let t = ((at - a).dot(along) / along.length_squared().max(1e-3)).clamp(0.0, 1.0);
        best = best.min(at.distance(a + along * t));
    }
    best
}

/// Where a plant stands and what it is, metres, `n` its own number.
fn plant(kind: Kind, at: Vec3, r: f32, h: f32, variant: u8, n: u32) -> Plant {
    let cm = |v: f32| (v * 100.0).round() as i32;
    Plant {
        kind,
        x: cm(at.x),
        z: cm(at.z),
        y: cm(at.y),
        r: cm(r),
        h: cm(h),
        yaw: (hash01(n, 3, 131) * 65535.0) as u16,
        variant,
        sink: 0,
        hard: false,
    }
}

/// **Everything that grows in the bowl**, worked out once for a map.
pub fn table(atlas: &Atlas) -> Vec<Plant> {
    let mut out = Vec::new();
    for (k, &(x, z, high, thick)) in bowl::TREES.iter().enumerate() {
        let (x, z) = (x as f32 / 100.0, z as f32 / 100.0);
        let pick = hash01(k as u32, 1, 131);
        let variant = if k < IN_GROVES && pick < 0.22 {
            1
        } else if pick > 0.9 {
            2
        } else {
            0
        };
        let at = Vec3::new(x, height(atlas, x, z), z);
        let (h, r) = (high as f32 / 100.0, thick as f32 / 100.0);
        out.push(plant(Kind::Tree, at, r, h, variant, k as u32));
    }
    let (x, z) = sim::underfall::root::AXIS;
    out.push(plant(
        Kind::Tree,
        Vec3::new(x as f32, bowl::SHOULDER as f32, z as f32) / 100.,
        bowl::GIRTH as f32 / 100.,
        255.,
        4,
        1701,
    ));
    // Variants 5..=8 carry the index back to the fork in LEADERS.
    for (i, (x, z, r, _, h)) in bowl::leaders().enumerate() {
        out.push(plant(
            Kind::Tree,
            Vec3::new(x as f32, bowl::SHOULDER as f32, z as f32) / 100.,
            r as f32 / 100.,
            h as f32 / 100.,
            5 + i as u8,
            1702 + i as u32,
        ));
    }
    // Under the actual crowns. Seeds catch behind a trunk and on the
    // sheltered side of a bank. Gaps between stands stay open.
    let wind = Vec2::from(look::cover::WIND_DIR);
    let sun = Vec3::from(look::skies::BOWL_SUN).normalize();
    for (k, &(x, z, high, thick)) in bowl::TREES.iter().enumerate() {
        let foot = Vec2::new(x as f32, z as f32) * 0.01;
        for i in 0..5 {
            let h = |salt| hash01(k as u32, i, salt);
            let turn = h(132) * std::f32::consts::TAU;
            let drift = (Vec2::from_angle(turn) + 0.48 * wind).normalize_or(wind);
            let distance = 0.01 * thick as f32 + 0.75 + high as f32 * 0.004 * h(133);
            let at = foot + drift * distance;
            if crate::bowl_ground::trail_off(at.x, at.y) < look::bowl::TRAIL_HALF + 0.9
                || crate::bowl_holes::edge_off(at.x, at.y) < 2.0
                || Country::Bowl.water(atlas, at.x, at.y).is_some()
            {
                continue;
            }
            let (n, slope) = normal(atlas, at.x, at.y);
            let lee = (n.xz().dot(wind) + drift.dot(wind)) * 0.5;
            if slope > 0.68 || h(136) > 0.68 + 0.35 * lee - 0.25 * n.dot(sun) {
                continue;
            }
            let size = (0.4 + 0.84 * h(134)) * (1. - 0.5 * slope);
            let rich = crate::land::patches(at.x, at.y, 14., 174);
            let tall = size * (0.65 + rich + 0.3 * h(135));
            let base = Vec3::new(at.x, height(atlas, at.x, at.y) - size * slope * 0.4, at.y);
            let kind = if rich < 0.28 { Kind::Sedge } else { Kind::Bush };
            out.push(plant(
                kind,
                base,
                size,
                tall,
                u8::from(lee > 0.34),
                k as u32 * 5 + i,
            ));
        }
    }
    // Stands of reeds in the shallows. Probe the real water over the bed,
    // from the table's margin outwards. Keep the fords open.
    for (reach, (line, depth)) in crate::river::tables().0.into_iter().enumerate() {
        if depth < bowl::DEPTH {
            continue;
        }
        for (j, pair) in line.windows(2).enumerate() {
            let [(x, z, _, half), (u, v, _, end)] = [pair[0], pair[1]];
            let a = Vec2::new(x as f32, z as f32) * 0.01;
            let b = Vec2::new(u as f32, v as f32) * 0.01;
            let across = (b - a).normalize_or_zero().perp();
            for i in 0..(a.distance(b) * 2.0) as u32 {
                let seed = (reach * 10000 + j * 1000) as u32 + i;
                let h = |salt| hash01(seed, 175, salt);
                let t = (i as f32 + h(1)) / (a.distance(b) * 2.);
                let r = (half as f32 + (end - half) as f32 * t) * 0.01;
                let dir = if i % 2 == 0 { across } else { -across };
                let edge = a.lerp(b, t) + dir * r;
                let stand = crate::land::patches(edge.x, edge.y, 12., 182);
                if stand < 0.48 || !(0.08..=0.92).contains(&t) {
                    continue;
                }
                for step in 0..10 {
                    let p = edge + dir * (0.40 * step as f32 + 0.35 * h(2));
                    let Some(w) = Country::Bowl.water(atlas, p.x, p.y) else {
                        break;
                    };
                    let y = height(atlas, p.x, p.y);
                    let depth = w.to_f32_for_render() - y;
                    if (0.03..0.52).contains(&depth) && normal(atlas, p.x, p.y).1 < 0.7 {
                        out.push(plant(
                            Kind::Reed,
                            Vec3::new(p.x, y, p.y),
                            0.4 + h(3) * 0.44,
                            0.6 + stand + h(4) * 0.7,
                            0,
                            seed,
                        ));
                        break;
                    }
                }
            }
        }
    }
    out.extend(rim(atlas));
    // Stones turned out along the trail's sides.
    for (i, pair) in bowl::TRAIL.windows(2).enumerate() {
        let a = Vec2::new(pair[0].0 as f32, pair[0].1 as f32) / 100.0;
        let b = Vec2::new(pair[1].0 as f32, pair[1].1 as f32) / 100.0;
        let along = (b - a).normalize_or_zero();
        let across = Vec2::new(-along.y, along.x);
        for k in 0..(a.distance(b) / 3.5) as u32 {
            let h = |salt| hash01(i as u32, k, salt);
            if h(136) > 0.6 {
                continue;
            }
            let side = if h(137) > 0.5 { 1.0 } else { -1.0 };
            let at =
                a + along * (k as f32 * 3.5 + 2.0 * h(138)) + across * side * (2.6 + 2.4 * h(139));
            let at = Vec3::new(at.x, height(atlas, at.x, at.y), at.y);
            let (r, tall) = (0.25 + 0.45 * h(140), 0.15 + 0.2 * h(147));
            out.push(plant(Kind::Scree, at, r, tall, 0, i as u32 * 977 + k));
        }
    }
    // Pines on the ridges, and small ones on the ledges of the walls.
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for c in bowl::CREST {
        let p = Vec2::new(c.0 as f32, c.1 as f32) / 100.0;
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    const STEP: f32 = 5.0;
    let across = ((hi.x - lo.x + 200.0) / STEP) as u32;
    let down = ((hi.y - lo.y + 200.0) / STEP) as u32;
    for j in 0..down {
        for i in 0..across {
            let h = |salt| hash01(i, j, salt);
            let at =
                lo - Vec2::splat(100.0) + Vec2::new(i as f32 + h(141), j as f32 + h(142)) * STEP;
            let crest = from_crest(at);
            if crest > 170.0 || h(143) > 0.55 {
                continue;
            }
            let up = height(atlas, at.x, at.y);
            let high = up - crate::storey::FLOOR;
            if high < 14.0 {
                continue;
            }
            let (n, slope) = normal(atlas, at.x, at.y);
            let clump = crate::land::patches(at.x, at.y, 28.0, 144);
            let seed = j * across + i;
            // Blocks come down off the walls and lie at their feet.
            if (0.3..0.8).contains(&slope) && high < 24.0 && h(147) < 0.09 && clump > 0.4 {
                let big = h(148) * h(148);
                let p = Vec3::new(at.x, up - 0.2, at.y);
                let (r, tall) = (0.7 + 2.0 * big, 0.6 + 1.4 * big);
                out.push(plant(Kind::Scree, p, r, tall, 0, seed));
            }
            if slope < 1.1 {
                // A ridge's shoulder or crest.
                if clump > 0.52 {
                    let tall = 7.0 + 9.0 * h(145);
                    let p = Vec3::new(at.x, up - 0.4, at.y);
                    out.push(plant(Kind::Tree, p, 0.3, tall, 1, seed));
                }
            } else if clump > 0.45 && look::bowl::line(look::bowl::level(high, at.x, at.y)) == 1 {
                // The top of a great bed: a ledge.
                let off = crate::bowl_ground::stand(at.x, high, at.y, n, 4.0);
                let p = Vec3::new(at.x + off.x, up - 0.5, at.y + off.y);
                out.push(plant(Kind::Tree, p, 0.15, 3.0 + 4.0 * h(146), 1, seed));
            }
        }
    }
    out
}

/// **The camp's trees** (`sim::harrow::trees`), pines on the high ground and
/// broad ones among them on the floor, each on its own trunk.
pub fn camp(atlas: &Atlas) -> Vec<Plant> {
    let country = crate::country::Country::Camp;
    let trees = sim::harrow::trees::TREES.iter().enumerate();
    trees
        .map(|(k, &(x, z, high))| {
            let (x, z) = (x as f32 / 100.0, z as f32 / 100.0);
            let up = country.height(atlas, x, z);
            let pine = hash01(k as u32, 1, 241) < if up > 2.0 { 0.75 } else { 0.25 };
            let at = Vec3::new(x, up, z);
            let thick = sim::harrow::trees::TRUNK.0 as f32 / 100.0;
            plant(
                Kind::Tree,
                at,
                thick,
                high as f32 / 100.0,
                pine as u8,
                k as u32,
            )
        })
        .collect()
}

/// **A thicket a body meets**, a round box of grass `lo` to `hi`, its foot
/// sunk 0.6 m: a bush filling it, in a mesh about `at`.
pub fn thicket(lo: Vec3, hi: Vec3, at: Vec3, palette: &look::Palette) -> Mesh {
    let foot = Vec3::new(at.x, lo.y + 0.6, at.z);
    let (r, h) = ((hi.x - lo.x) * 0.5, hi.y - foot.y);
    let n = (foot.x * 7.0 + foot.z * 13.0) as i32 as u32;
    let variant = (hash01(n, 1, 151) * 4.0) as u8;
    // The forms spread some habits wide and tall: ask for what comes out at
    // the box's size.
    let (spread, tall) = match variant {
        1 => (1.2, 0.7),
        2 => (0.75, 1.35),
        3 => (0.95, 1.0),
        _ => (1.0, 1.0),
    };
    let p = plant(
        Kind::Bush,
        foot,
        r * 1.1 / spread,
        h * 1.1 / tall,
        variant,
        n,
    );
    let mut kit = crate::forms::Kit::new();
    crate::forms::growth::draw(&mut kit, at, &p, palette);
    kit.build()
}

/// **What stands round the holes' brinks**: a few pines and bushes, far
/// enough back that the edge is clear, near enough to be seen against the sky
/// from the pit. Drawn only.
pub fn rim(atlas: &Atlas) -> Vec<Plant> {
    let mut out = Vec::new();
    for (k, hole) in look::lightwell::holes().into_iter().enumerate() {
        let line: Vec<Vec2> = hole.outline.iter().map(|&[x, z]| Vec2::new(x, z)).collect();
        let middle = line.iter().copied().sum::<Vec2>() / line.len() as f32;
        for (i, &p) in line.iter().enumerate() {
            let n = (k * 1000 + i) as u32;
            let h = |salt| hash01(n, salt, 181);
            if h(1) > 0.55 {
                continue;
            }
            let at = p + (p - middle).normalize_or_zero() * (2.5 + 4.0 * h(2));
            if crate::bowl_holes::edge_off(at.x, at.y) < 1.5 {
                continue;
            }
            let at = Vec3::new(at.x, height(atlas, at.x, at.y), at.y);
            if h(3) > 0.6 {
                out.push(plant(Kind::Tree, at, 0.25, 5.0 + 5.0 * h(4), 1, n));
            } else {
                out.push(plant(
                    Kind::Bush,
                    at,
                    0.6 + 0.8 * h(4),
                    0.8 + 0.9 * h(5),
                    0,
                    n,
                ));
            }
        }
    }
    out
}

/// Upper trees have their own root on the map. The lower-land broken
/// ground stream can be absent or following a different line below them.
#[derive(Component)]
struct Copse(usize);

fn copse(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    stream: Res<crate::stream::Stream>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<crate::paint::Paint>>,
    mut trees: Query<(&Copse, &mut Transform)>,
    mut owner: Local<Option<(Entity, bool, bool)>>,
) {
    let w = &sim.cur;
    let Some(root) = stream.root().filter(|_| w.arena == sim::underfall::START) else {
        *owner = None;
        return;
    };
    let live = w.heave.line == sim::heave::BODY_LINE;
    let state = Some((root, live, w.roof_intact()));
    // Neither the standing nor the fallen grove moves while the only
    // disturbance is down in the pit.
    if !live && *owner == state {
        return;
    }
    let atlas = sim::atlas::underfall();
    let pose = |k| {
        let ends = |world: &sim::World| {
            let tr = world.copse_tree(k)?;
            let place = |p| {
                let mut v = crate::fx3(p);
                v.y += height(atlas, v.x, v.z);
                v
            };
            Some((place(tr.foot), place(tr.tip)))
        };
        let (foot, tip) = ends(w)?;
        let (a, b) = ends(&sim.prev).unwrap_or((foot, tip));
        let alpha = sim.clock.alpha();
        let p = a.lerp(foot, alpha);
        let axis = b.lerp(tip, alpha) - p;
        Some(
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y))),
        )
    };
    let resident = owner.is_some_and(|(entity, ..)| entity == root);
    *owner = state;
    if resident {
        for (&Copse(k), mut at) in &mut trees {
            if let Some(next) = pose(k) {
                *at = next;
            }
        }
        return;
    }
    let palette = look::palette::Palette::under(&look::skies::bowl().resolved());
    let paint = paints.add(crate::paint::Paint::white());
    for (k, tr) in bowl::COPSE.iter().enumerate() {
        let Some(place) = pose(k) else { continue };
        let base = Vec3::new(tr.x as f32, 0., tr.z as f32) / 100.;
        let p = plant(
            Kind::Tree,
            base,
            tr.thick as f32 / 100.,
            tr.high as f32 / 100.,
            u8::from(k % 4 == 1),
            3001 + k as u32,
        );
        let mut kit = crate::forms::Kit::new();
        crate::forms::growth::trees::bowl_tree(&mut kit, base, &p, &palette, true);
        commands.spawn((
            ChildOf(root),
            Copse(k),
            Mesh3d(meshes.add(kit.build())),
            MeshMaterial3d(paint.clone()),
            place,
        ));
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, copse.after(crate::stream::stream));
}

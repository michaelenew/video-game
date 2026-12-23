//! **What the Underfall's kinds leave where they live, drawn**
//! (`sim::breed::marks`, `docs/world/creatures/marks.md`): a den mouth at the
//! home of each kind that holds one.
//!
//! The simulation says which kinds leave a mark, where, how wide and whether
//! the kind is alive; nothing in it reads this file and **nothing here is
//! kept in the snapshot**. A mark is a function of that table, the land, and
//! one bit the pool already keeps (`World::bred.slain`: the kind has been
//! killed in this match), so a rollback has nothing to restore and a mark that
//! goes cold is the same on both machines.
//!
//! **Fresh** is the work of a kind that lives: a heap of bare spoil thrown up
//! round the mouth, the mouth a dark arch, a worn scrape before it where the
//! creature goes in and out. **Cold** -- the ecology run's relict, or a kind
//! killed in this match -- is the same hole gone over: the heap slumped and
//! turfed, the mouth half fallen in, no scrape.
//!
//! Drawn by distance with the rest of the map (`stream.rs` calls
//! [`update`] where it calls the growth's): one small mesh a mark, built when
//! the camera comes within [`REACH`] and dropped past it. Standard `Paint`
//! material, so no new pipeline for `game::warm`.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use look::Palette;
use sim::breed::marks::{self, Mark};
use sim::valley::land::Land;

use crate::forms::Kit;
use crate::paint::Paint;
use crate::shapes::hash01;
use crate::stream::drawn_only;

/// How far from the camera a mark is built, metres, and how much further it
/// is kept. A den mouth is two metres of earth: past this the fog has it.
const REACH: f32 = 140.0;
const SLACK: f32 = 30.0;

/// The marks drawn: the table (made the first time), and each one's entity
/// and whether it was built cold.
#[derive(Default)]
pub struct Marked {
    table: Option<Vec<Mark>>,
    drawn: Vec<Option<(Entity, bool)>>,
}

/// Whether mark `m` is cold now: the ecology's relict, or slain here.
fn cold(m: &Mark, slain: u64) -> bool {
    !m.lives || (m.row < 64 && (slain >> m.row) & 1 == 1)
}

/// **Load, drop and cool the marks round the camera.** `at` is the camera on
/// the map, metres. Underfall only.
pub fn update(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    st: &mut Marked,
    root: Entity,
    white: &Handle<Paint>,
    at: Vec3,
    slain: u64,
) {
    let table = st.table.get_or_insert_with(|| marks::underfall().collect());
    st.drawn.resize(table.len(), None);
    let palette = look::palette::of(sim::arena::ArenaId::UNDERFALL);
    for (i, m) in table.iter().enumerate() {
        let (x, z) = (m.x as f32 / 100.0, m.z as f32 / 100.0);
        let d = Vec2::new(x - at.x, z - at.z).length();
        let now = cold(m, slain);
        if let Some((e, was)) = st.drawn[i] {
            if d > REACH + SLACK || was != now {
                commands.entity(e).despawn();
                st.drawn[i] = None;
            }
        }
        if st.drawn[i].is_none() && d <= REACH {
            let mesh = den(crate::forms::trail::land(), m, now, &palette);
            let aabb = bevy::render::mesh::MeshAabb::compute_aabb(&mesh).unwrap_or_default();
            let e = commands
                .spawn((
                    Mesh3d(meshes.add(drawn_only(mesh))),
                    MeshMaterial3d(white.clone()),
                    aabb,
                    Transform::from_xyz(x, 0.0, z),
                    Visibility::default(),
                    bevy::pbr::NotShadowCaster,
                    ChildOf(root),
                    Name::new("a den"),
                ))
                .id();
            st.drawn[i] = Some((e, now));
        }
    }
}

/// A colour a little off its own, by `k` in 0..1.
fn off(rgb: [f32; 3], k: f32, by: f32) -> [f32; 3] {
    let m = 1.0 + by * (k - 0.5) * 2.0;
    rgb.map(|v| (v * m).clamp(0.0, 1.0))
}

fn ground(land: &Land, x: f32, z: f32) -> f32 {
    let m = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
    land.sample(m(x), m(z)).height.to_f32_for_render()
}

/// **A den mouth**, in coordinates about the mark's own point (`x`, `z`) and
/// the land's own heights: the mouth opens along the mark's yaw.
fn den(land: &Land, m: &Mark, cold: bool, p: &Palette) -> Mesh {
    let w = m.width as f32 / 100.0;
    let turn = m.yaw as f32 / 65536.0 * TAU;
    let (cx, cz) = (m.x as f32 / 100.0, m.z as f32 / 100.0);
    let d = Vec2::new(turn.cos(), turn.sin());
    let n = Vec2::new(-d.y, d.x);
    // A point `a` along the opening, `b` across it, on the ground.
    let at = |a: f32, b: f32, lift: f32| {
        let v = d * a + n * b;
        Vec3::new(v.x, ground(land, cx + v.x, cz + v.y) + lift, v.y)
    };
    let mut kit = Kit::new();
    let seed = 9000 + m.row as u32 * 31;
    // The heap is never smaller than a metre's mouth would throw up: a
    // gnawer's hole is small, the spoil of digging it is what is seen.
    let wh = w.max(1.1);
    // Turned earth: dark, warm and damp, against turf that is green and cool.
    let (spoil, turf) = (look::cover::spoil(p), p.bank_worn(0.3));
    let height = if cold { 0.4 } else { 1.1 };
    let lumps = if cold { 9 } else { 16 } + (w * 3.0) as u32;
    for k in 0..lumps {
        let t = (k as f32 + hash01(seed, k, 1) * 0.6) / lumps as f32;
        // Not in the mouth's front arc.
        let around = PI * 0.47 + t * PI * 1.06;
        let reach = wh * (0.62 + 0.42 * hash01(seed, k, 2));
        let (a, b) = (around.cos() * reach, around.sin() * reach);
        let size = wh * (0.3 + 0.22 * hash01(seed, k, 3));
        let rise = size * 0.55 * height;
        let base = at(a, b, 0.0);
        // Old spoil has turfed over, a bare clod here and there.
        let rgb = if cold && k % 4 != 1 { turf } else { spoil };
        kit.nugget(
            base + Vec3::Y * rise * 0.45,
            Vec3::new(size * 1.5, rise * 2.0, size * 1.3),
            seed + k,
            off(rgb, hash01(seed, k, 4), 0.22),
        );
        // The second row, on the back of the horseshoe only.
        if k % 3 == 0 {
            kit.nugget(
                at(a * 0.6, b * 0.6, 0.0) + Vec3::Y * rise * 1.1,
                Vec3::new(size * 1.1, rise * 1.6, size),
                seed + 200 + k,
                off(rgb, hash01(seed, k, 5), 0.22),
            );
        }
    }
    // **The mouth is a hole**: three arches going back into the heap, each
    // smaller and darker than the last, and black at the end. A fallen-in one
    // is low and shallow.
    let up = w * if cold { 0.3 } else { 0.66 };
    let hollow = p.bank_hollow();
    let shade = |k: f32| hollow.map(|v| v * k);
    let deep = if cold { 0.2 } else { 0.55 };
    let front = 0.3;
    // Seven points round an arch `a` along the opening, `s` of the mouth's size.
    let arch = |a: f32, s: f32| -> [Vec3; 9] {
        std::array::from_fn(|k| {
            let t = PI * (1.0 - k as f32 / 8.0);
            let q = at(a, t.cos() * w * 0.5 * s, 0.0);
            let jag = 0.9 + 0.2 * hash01(seed, k as u32, 11);
            Vec3::new(q.x, q.y - 0.03 + t.sin().max(0.0) * up * s * jag, q.z)
        })
    };
    let rings = [
        (arch(front, 1.0), shade(if cold { 0.6 } else { 0.42 })),
        (arch(front - deep * w * 0.5, 0.82), shade(0.2)),
        (arch(front - deep * w, 0.6), shade(0.07)),
    ];
    let along = Vec3::new(d.x, 0.0, d.y);
    for r in rings.windows(2) {
        let ((near, rgb), (far, _)) = (r[0], r[1]);
        let axis = (near[0] + near[8] + far[0] + far[8]) * 0.25 + Vec3::Y * up * 0.3;
        for k in 0..8 {
            let q = [near[k], near[k + 1], far[k + 1], far[k]];
            let inward = axis - (q[0] + q[1] + q[2] + q[3]) * 0.25;
            // Lit as if it faced down: the sun does not get in.
            kit.poly_lit(&q, inward, Vec3::NEG_Y, rgb);
        }
    }
    let (end, black) = rings[2];
    kit.poly_lit(&end, along, Vec3::NEG_Y, black);
    // Earth packed round the arch, so the dark has an edge to be seen by.
    for k in 0..9u32 {
        let t = PI * (1.0 - k as f32 / 8.0);
        let s = wh * (0.17 + 0.09 * hash01(seed, k, 12));
        let q = at(
            front - 0.1 * w,
            t.cos() * (w * 0.5 + s * 0.4),
            t.sin().max(0.0) * (up + s * 0.3),
        );
        // Lighter than the heap: the black wants a bright edge.
        let rgb = if cold && k % 3 != 0 {
            turf
        } else {
            look::tint::mix(spoil, p.bank_heave(), 0.45)
        };
        kit.nugget(
            q,
            Vec3::new(s * 1.3, s, s * 1.3),
            seed + 400 + k,
            off(rgb, hash01(seed, k, 13), 0.25),
        );
    }
    // The scrape before it, where it comes and goes: bare soil in a ragged
    // fan, and a few clods thrown out of it. Only a living den has one.
    if !cold {
        let soil = look::cover::worn_earth(p);
        let mut fan = vec![at(front, 0.0, 0.04)];
        for k in 0..=14u32 {
            let a = -PI * 0.5 + PI * k as f32 / 14.0;
            let r = w * (1.05 + 0.4 * hash01(seed, k, 6)) * (0.7 + 0.3 * a.cos());
            fan.push(at(front + a.cos() * r * 1.2, a.sin() * r * 0.9, 0.025));
        }
        kit.poly_lit(&fan, Vec3::Y, Vec3::Y, off(soil, 0.5, 0.1));
        for k in 0..9u32 {
            let (a, b) = (
                w * (0.9 + 1.2 * hash01(seed, k, 7)),
                w * (hash01(seed, k, 8) - 0.5) * 1.8,
            );
            let s = 0.1 + 0.12 * hash01(seed, k, 9);
            kit.nugget(
                at(a, b, 0.0) + Vec3::Y * s * 0.3,
                Vec3::new(s * 1.6, s, s * 1.4),
                seed + 300 + k,
                off(spoil, hash01(seed, k, 10), 0.2),
            );
        }
    }
    kit.build()
}

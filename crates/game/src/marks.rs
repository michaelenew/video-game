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
    // The heap: lumps of spoil in a horseshoe behind the mouth and along its
    // sides, a second row riding on the first.
    // Spoil is dug from under the turf: damp, darker than the dry heave of a print.
    let (earth, turf) = (
        look::tint::mix(p.bank_heave(), p.soil(), 0.5),
        p.bank_worn(0.12),
    );
    let height = if cold { 0.7 } else { 1.5 };
    let lumps = if cold { 9 } else { 14 } + (w * 3.0) as u32;
    for k in 0..lumps {
        let t = (k as f32 + hash01(seed, k, 1) * 0.6) / lumps as f32;
        // Not in the mouth's front arc.
        let around = PI * 0.45 + t * PI * 1.1;
        let reach = w * (0.62 + 0.42 * hash01(seed, k, 2));
        let (a, b) = (around.cos() * reach, around.sin() * reach);
        let size = w * (0.34 + 0.22 * hash01(seed, k, 3));
        let rise = size * 0.55 * height;
        let base = at(a, b, 0.0);
        let rgb = if cold { turf } else { earth };
        kit.nugget(
            base + Vec3::Y * rise * 0.45,
            Vec3::new(size * 1.5, rise * 2.0, size * 1.3),
            seed + k,
            off(rgb, hash01(seed, k, 4), 0.14),
        );
        // The second row, on the back of the horseshoe only.
        if k % 3 == 0 {
            kit.nugget(
                at(a * 0.55, b * 0.55, 0.0) + Vec3::Y * rise * 1.1,
                Vec3::new(size * 1.1, rise * 1.6, size),
                seed + 200 + k,
                off(rgb, hash01(seed, k, 5), 0.14),
            );
        }
    }
    // The mouth: a dark arch standing in the heap's opening, turned along the
    // way it faces. A fallen-in one is shallower and paler.
    let up = w * if cold { 0.26 } else { 0.62 };
    let dark = p.bank_hollow().map(|v| v * if cold { 0.55 } else { 0.28 });
    let mut arch = vec![at(0.18, -w * 0.5, 0.0), at(0.18, w * 0.5, 0.0)];
    for k in 1..8 {
        let a = PI * (1.0 - k as f32 / 8.0);
        let q = at(0.18, a.cos() * w * 0.5, 0.0);
        arch.push(Vec3::new(q.x, q.y + a.sin().abs() * up, q.z));
    }
    arch.sort_by(|a, b| {
        // Round the outline: bottom edge left to right, then the crown back.
        let s = |p: &Vec3| (p.x * n.x + p.z * n.y, p.y);
        s(a).0.total_cmp(&s(b).0)
    });
    let (bottom, crown): (Vec<_>, Vec<_>) = arch
        .into_iter()
        .partition(|q| q.y < ground(land, cx + q.x, cz + q.z) + 0.02);
    let mut outline = bottom;
    outline.extend(crown.into_iter().rev());
    kit.poly(&outline, Vec3::new(d.x, 0.1, d.y), dark);
    // The scrape before it, where it comes and goes: bare soil in a ragged
    // fan, and a few clods thrown out of it. Only a living den has one.
    if !cold {
        let soil = p.bank_trodden();
        let mut fan = vec![at(0.3, 0.0, 0.03)];
        for k in 0..=14u32 {
            let a = -PI * 0.5 + PI * k as f32 / 14.0;
            let r = w * (1.05 + 0.4 * hash01(seed, k, 6)) * (0.7 + 0.3 * a.cos());
            fan.push(at(0.3 + a.cos() * r * 1.2, a.sin() * r * 0.9, 0.025));
        }
        kit.poly_lit(&fan, Vec3::Y, Vec3::Y, off(soil, 0.5, 0.1));
        for k in 0..5u32 {
            let (a, b) = (
                w * (0.9 + 1.2 * hash01(seed, k, 7)),
                w * (hash01(seed, k, 8) - 0.5) * 1.8,
            );
            let s = 0.1 + 0.12 * hash01(seed, k, 9);
            kit.nugget(
                at(a, b, 0.0) + Vec3::Y * s * 0.3,
                Vec3::new(s * 1.6, s, s * 1.4),
                seed + 300 + k,
                off(earth, hash01(seed, k, 10), 0.2),
            );
        }
    }
    kit.build()
}

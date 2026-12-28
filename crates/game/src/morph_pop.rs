//! **A meal you cannot miss** (the owner, 2026-12-28: "I want the morph to be
//! hard to miss ... some zoom in and focus or other way to emphasize the morph
//! transforming immediately after the player feeds it a thing"; "give it a
//! visual, not just text").
//!
//! The moment `meal::watch` notices a meal (the count of them rising, so a
//! rollback never plays it twice), the morph pops (`meal::Meals::pose`), and
//! this draws round it, in the eaten creature's colour: a ring that opens on
//! the floor, a column of light, and the one new thing the meal gave it in at
//! most three words. **The change reads with the words off.** Nothing here
//! touches the camera (the Engine seat's) and nothing blinds the screen: a
//! player mid-fight still sees the fight.
//!
//! Draw-only: a fixed pool of two meshes a seat and one text, no allocation
//! after setup beyond the colour written into a material while it plays.

use bevy::prelude::*;
use sim::state::MAX_PLAYERS;

use crate::meal::{BURST, Meals};

#[derive(Component)]
pub struct Ring(usize);
#[derive(Component)]
pub struct Column(usize);
#[derive(Component)]
pub struct Callout(usize);

#[derive(Resource)]
pub struct Light {
    ring: [Handle<StandardMaterial>; MAX_PLAYERS],
    column: [Handle<StandardMaterial>; MAX_PLAYERS],
}

/// How tall the column of light stands (m).
const HEIGHT: f32 = 7.0;
/// The callout's box, and how far from a screen edge it stays (px).
const CALLOUT_W: f32 = 360.0;
const CALLOUT_H: f32 = 56.0;
const MARGIN: f32 = 24.0;
/// How the five copies are offset: four outline, then the colour (px).
const OFFSETS: [(f32, f32); 5] = [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0), (0.0, 0.0)];

fn lit(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    })
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ring = meshes.add(Torus::new(0.34, 0.5));
    let column = meshes.add(Cylinder::new(0.5, 1.0));
    let light = Light {
        ring: std::array::from_fn(|_| lit(&mut materials)),
        column: std::array::from_fn(|_| lit(&mut materials)),
    };
    for seat in 0..MAX_PLAYERS {
        commands.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(light.ring[seat].clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            Ring(seat),
        ));
        commands.spawn((
            Mesh3d(column.clone()),
            MeshMaterial3d(light.column[seat].clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            Column(seat),
        ));
    }
    commands.insert_resource(light);
    // The callout is outlined: four black copies a couple of pixels off, and
    // the colour on top. Placed over the morph's head every frame.
    for k in 0..5 {
        commands.spawn((
            Text::new(""),
            crate::typeface::reading(38.0),
            TextColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(CALLOUT_W),
                ..default()
            },
            TextLayout::new_with_justify(JustifyText::Center),
            Visibility::Hidden,
            Callout(k),
        ));
    }
}

/// Ease out: fast at first, then settling.
fn out(u: f32) -> f32 {
    1.0 - (1.0 - u) * (1.0 - u)
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn draw(
    sim: Res<crate::Sim>,
    meals: Res<Meals>,
    heels: Res<crate::heel::Heels>,
    light: Option<Res<Light>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rings: Query<(&Ring, &mut Transform, &mut Visibility), (Without<Column>, Without<Callout>)>,
    mut columns: Query<
        (&Column, &mut Transform, &mut Visibility),
        (Without<Ring>, Without<Callout>),
    >,
    shown: Res<crate::meal::Shown>,
    camera: Query<(&Camera, &GlobalTransform), With<crate::MainCamera>>,
    mut callout: Query<
        (
            &Callout,
            &mut Text,
            &mut TextColor,
            &mut Node,
            &mut Visibility,
        ),
        (Without<Ring>, Without<Column>),
    >,
) {
    let Some(light) = light else { return };
    let me = sim.local_player().min(MAX_PLAYERS - 1);
    // **One saturated colour, not the eaten animal's grey** (`meal::PET`).
    let colour_of = |_of: u8| crate::meal::PET;
    for (Ring(seat), mut tr, mut vis) in rings.iter_mut() {
        let heel = heels.seat[*seat];
        let Some((age, of, _)) = meals.burst(*seat).filter(|_| heel.placed) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let u = age / BURST;
        let c = colour_of(of);
        if let Some(m) = materials.get_mut(&light.ring[*seat]) {
            m.base_color = Color::srgba(c[0], c[1], c[2], bright(age, 1.0));
            m.emissive = LinearRgba::rgb(c[0] * 4.0, c[1] * 4.0, c[2] * 4.0);
        }
        let wide = 0.9 + 3.6 * out(u);
        *tr = Transform {
            translation: heel.at + Vec3::Y * 0.08,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(wide, wide * 0.6, wide),
        };
        vis.set_if_neq(Visibility::Inherited);
    }
    for (Column(seat), mut tr, mut vis) in columns.iter_mut() {
        let heel = heels.seat[*seat];
        let Some((age, of, _)) = meals.burst(*seat).filter(|_| heel.placed) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let u = age / BURST;
        let c = colour_of(of);
        if let Some(m) = materials.get_mut(&light.column[*seat]) {
            m.base_color = Color::srgba(c[0], c[1], c[2], bright(age, 0.5));
            m.emissive = LinearRgba::rgb(c[0] * 4.0, c[1] * 4.0, c[2] * 4.0);
        }
        let thin = 0.55 * (1.0 - 0.6 * out(u));
        *tr = Transform {
            translation: heel.at + Vec3::Y * HEIGHT * 0.5,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(thin, HEIGHT, thin),
        };
        vis.set_if_neq(Visibility::Inherited);
    }
    // The callout, over the morph's head, kept inside the screen.
    let burst = meals.burst(me);
    let placed = (|| {
        let (camera, at) = camera.single().ok()?;
        let out = shown.seat[me].as_ref()?;
        let top = (0..out.count)
            .map(|i| out.blocks[i].at.y + out.blocks[i].size.y * 0.5)
            .fold(f32::MIN, f32::max);
        let mid = out.blocks[0].at;
        let head = Vec3::new(mid.x, top + 0.45, mid.z);
        let p = camera.world_to_viewport(at, head).ok()?;
        let size = camera.logical_viewport_size()?;
        // Behind the camera it projects mirrored: not drawn.
        (at.forward().dot(head - at.translation()) > 0.2).then_some((p, size))
    })();
    for (Callout(k), mut text, mut colour, mut node, mut vis) in callout.iter_mut() {
        let (Some((age, of, what)), Some((p, size))) = (burst, placed) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let c = colour_of(of);
        // In at once, held, then out.
        let a = (age / 0.12).min(1.0) * ((BURST - age) / 0.5).clamp(0.0, 1.0);
        let words = crate::typeface::set(what);
        if text.0 != words {
            *text = Text::new(words);
        }
        let (dx, dy) = OFFSETS[*k];
        let left = (p.x - CALLOUT_W * 0.5).clamp(MARGIN, (size.x - MARGIN - CALLOUT_W).max(MARGIN));
        let top = (p.y - CALLOUT_H).clamp(MARGIN, (size.y - MARGIN - CALLOUT_H).max(MARGIN));
        node.left = Val::Px(left + dx);
        node.top = Val::Px(top + dy);
        *colour = if *k < 4 {
            TextColor(Color::srgba(0.0, 0.0, 0.0, a))
        } else {
            TextColor(Color::srgba(1.0, 0.55 + 0.2 * c[1], 0.92, a))
        };
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// Bright for the 0.6 s of the pop, then fading out over the rest of the burst.
fn bright(age: f32, peak: f32) -> f32 {
    let fade = ((BURST - age) / (BURST - 0.6)).clamp(0.0, 1.0);
    peak * if age < 0.6 { 1.0 } else { fade * fade }
}

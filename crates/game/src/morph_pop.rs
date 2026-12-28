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
pub struct Callout;

#[derive(Resource)]
pub struct Light {
    ring: [Handle<StandardMaterial>; MAX_PLAYERS],
    column: [Handle<StandardMaterial>; MAX_PLAYERS],
}

/// How tall the column of light stands (m).
const HEIGHT: f32 = 7.0;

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
    let ring = meshes.add(Torus::new(0.46, 0.5));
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
    commands.spawn((
        Text::new(""),
        crate::typeface::reading(38.0),
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(24.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
        crate::typeface::SHADOW,
        Callout,
    ));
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
    mut rings: Query<(&Ring, &mut Transform, &mut Visibility), Without<Column>>,
    mut columns: Query<(&Column, &mut Transform, &mut Visibility), Without<Ring>>,
    mut callout: Query<(&mut Text, &mut TextColor), With<Callout>>,
) {
    let Some(light) = light else { return };
    let me = sim.local_player().min(MAX_PLAYERS - 1);
    let colour_of = |of: u8| {
        let c = look::morsel::hide(of);
        // Brought up so it glows on a dark floor.
        let lift = |v: f32| (v * 0.7 + 0.3).min(1.0);
        [lift(c[0]), lift(c[1]), lift(c[2])]
    };
    for (Ring(seat), mut tr, mut vis) in rings.iter_mut() {
        let heel = heels.seat[*seat];
        let Some((age, of, _)) = meals.burst(*seat).filter(|_| heel.placed) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let u = age / BURST;
        let c = colour_of(of);
        if let Some(m) = materials.get_mut(&light.ring[*seat]) {
            m.base_color = Color::srgba(c[0], c[1], c[2], 0.9 * (1.0 - u));
        }
        let wide = 0.7 + 3.4 * out(u);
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
            m.base_color = Color::srgba(c[0], c[1], c[2], 0.45 * (1.0 - u * u));
        }
        let thin = 0.9 * (1.0 - 0.6 * out(u));
        *tr = Transform {
            translation: heel.at + Vec3::Y * HEIGHT * 0.5,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(thin, HEIGHT, thin),
        };
        vis.set_if_neq(Visibility::Inherited);
    }
    if let Ok((mut text, mut colour)) = callout.single_mut() {
        match meals.burst(me) {
            Some((age, of, what)) => {
                let c = colour_of(of);
                // In at once, held, then out.
                let a = (age / 0.12).min(1.0) * ((BURST - age) / 0.5).clamp(0.0, 1.0);
                let words = crate::typeface::set(what);
                if text.0 != words {
                    *text = Text::new(words);
                }
                *colour = TextColor(Color::srgba(c[0], c[1], c[2], a));
            }
            None => {
                if !text.0.is_empty() {
                    *text = Text::new("");
                }
            }
        }
    }
}

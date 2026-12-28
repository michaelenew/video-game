//! Drawing the creatures.
//!
//! Any species, from its own table: one box per part, placed from the same rig
//! and the same boxes the simulation collides against. What a species looks
//! like -- its paint, and the decorations only it has -- is declared in its own
//! file under `crate::species`; nothing here knows which animal it is drawing. Nothing here rebuilds the creature's geometry:
//! if you can see a box, that box is what stops you walking through it and what
//! your attacks are hitting.
//!
//! The parts are boxes and the creature is a skeleton, so consecutive segments
//! of a limb open a wedge between them whenever the joint bends. A **sphere at
//! each joint** closes it -- the classic capsule silhouette, built out of the
//! shapes that were already there. It is the one thing drawn that the
//! simulation does not collide against, and it is deliberately *inside* the
//! parts it joins, so it can never make the animal look bigger than it is.
//!
//! The weak points are a different colour from everything else on purpose.
//! They are the only places on the animal worth hitting, and a player should be
//! able to see that from across the arena without being told.
//!
//! Every creature slot in the world (`sim::monster::MAX_MONSTERS`) has its own
//! pool of parts, joints and floor markers, so the Pair are two animals drawn
//! the same way one is.

use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    NotShadowCaster,
};
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use sim::breed::world;
use sim::monster::{Doing, MAX_MONSTERS, Monster};
use sim::species::{self as kinds, SpeciesId};

use crate::species::{Look, Paint};

/// One drawable part: which creature slot, which part. A fixed pool, spawned
/// once: the creature comes and goes with the match, and spawning meshes when
/// it does would put allocation on a path the rollback re-runs.
#[derive(Component)]
pub struct Limb(pub usize, pub usize);

/// **A part's brushwork** (`--painted-cast`, exploration 0025): the strokes
/// over one drawable part, a child of its [`Limb`] with the part's scale
/// taken back out. Which strokes depend on the species and the part, so
/// they are swapped with them, as the form is.
#[derive(Component)]
pub struct Strokes(pub usize);

/// Every species' parts' strokes, placed once at setup: by species, then
/// part, with the size they were placed at. Empty without `--painted-cast`.
#[derive(Resource, Default)]
pub struct PartStrokes(Vec<Vec<Option<Placed>>>);

/// One part's strokes, and the size they were placed at.
type Placed = (Handle<Mesh>, Vec3);

/// One drawable joint filler: which creature slot, which bone.
#[derive(Component)]
pub struct Knuckle(pub usize, pub usize);

/// Materials, made once per species. Which one a part wears changes when it
/// breaks.
#[derive(Clone)]
struct Skin {
    armour: Handle<StandardMaterial>,
    weak: Handle<StandardMaterial>,
    limb: Handle<StandardMaterial>,
    broken: Handle<StandardMaterial>,
    /// The hide of every body after the first, in a fight of more than one:
    /// the same paint, darker, so two of a kind can be told apart and named.
    second: Handle<StandardMaterial>,
    /// **A part shown at less than whole** (`World::shown`, the
    /// Veilstalker's veil): the hide as a pale, see-through shimmer, in
    /// [`VEIL_LEVELS`] steps of strength. The design's shimmer is the frame
    /// behind it, displaced; this is its stated fallback -- a silhouette at
    /// the same strength -- and costs nothing `view`'s budget can see.
    veil: [Handle<StandardMaterial>; VEIL_LEVELS],
    /// The species' [`crate::species::Tint`] paints, in its order; empty for
    /// one without.
    stages: Vec<Handle<StandardMaterial>>,
}

/// How many strengths a part shown at less than whole is drawn in.
const VEIL_LEVELS: usize = 4;

/// The veil material for a part shown at `s`, nought to one.
fn veil_level(s: f32) -> usize {
    ((s * VEIL_LEVELS as f32).ceil() as usize).clamp(1, VEIL_LEVELS) - 1
}

/// The shimmer: the hide lightened toward the snow and see-through, lit a
/// little from inside so it reads against a white floor as well as a dark
/// trunk.
fn veil_material(
    materials: &mut Assets<StandardMaterial>,
    paint: Paint,
    level: usize,
) -> Handle<StandardMaterial> {
    let k = (level + 1) as f32 / VEIL_LEVELS as f32;
    let [r, g, b] = paint.rgb;
    let lift = |c: f32| c + (1.0 - c) * 0.35 * (1.0 - k);
    materials.add(StandardMaterial {
        base_color: Color::srgba(lift(r), lift(g), lift(b), 0.12 + 0.55 * k),
        emissive: LinearRgba::rgb(0.06 * k, 0.07 * k, 0.09 * k),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.3,
        ..default()
    })
}

/// How many bodies are drawn: every creature slot, one more for a body that
/// is drawn and not in the world (`World::apparition`, the mimic), and the
/// valley's sleeping creatures seen from afar (`crate::sighted`).
const BODIES: usize = MAX_MONSTERS + 1 + crate::sighted::BODIES;

/// The pool the apparition is drawn in; past it, the sightings.
const APPARITION: usize = MAX_MONSTERS;

/// The body drawn in pool `slot`, how strongly, and which of its herd it is:
/// a creature, the apparition, or a sleeping creature far off.
fn body_in(
    world: &sim::World,
    sighted: &crate::sighted::Sighted,
    slot: usize,
) -> Option<(Monster, Option<sim::Fx>, usize)> {
    if slot < MAX_MONSTERS {
        world.monsters[slot].map(|m| (m, None, slot))
    } else if slot == APPARITION {
        world
            .apparition()
            .map(|(m, s)| (m, Some(s), MAX_MONSTERS - 1))
    } else {
        sighted.bodies[slot - APPARITION - 1].map(|(m, n)| (m, None, n.min(MAX_MONSTERS - 1)))
    }
}

/// How much of a part of the body in pool `slot` the simulation says is
/// seen: a sleeping creature's is all of it.
fn shown_of(world: &sim::World, slot: usize, index: usize) -> sim::Fx {
    if slot < MAX_MONSTERS {
        world.shown(slot, index)
    } else {
        sim::Fx::ONE
    }
}

#[derive(Resource)]
pub struct Hide {
    /// By species id; every registered species has one.
    skins: Vec<Option<Skin>>,
}

impl Hide {
    fn of(&self, id: SpeciesId) -> &Skin {
        self.skins[id.0 as usize]
            .as_ref()
            .or_else(|| self.skins.iter().flatten().next())
            .expect("at least one species is registered")
    }
}

fn material(materials: &mut Assets<StandardMaterial>, paint: Paint) -> Handle<StandardMaterial> {
    let [r, g, b] = paint.rgb;
    let [er, eg, eb] = paint.glow;
    materials.add(StandardMaterial {
        base_color: Color::srgb(r, g, b),
        emissive: LinearRgba::rgb(er, eg, eb),
        perceptual_roughness: paint.roughness,
        ..default()
    })
}

/// The most parts and bones any registered species has: how many of each a
/// slot's pool needs.
fn most() -> (usize, usize) {
    kinds::all().fold((0, 0), |(p, b), s| {
        (p.max(s.parts.len()), b.max(s.bones.len()))
    })
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut brushes: ResMut<Assets<crate::brushwork::Brushwork>>,
) {
    let mut skins = vec![None; kinds::COUNT];
    for sp in kinds::all() {
        let look = crate::species::look(sp.id);
        skins[sp.id.0 as usize] = Some(Skin {
            armour: material(&mut materials, look.armour),
            weak: material(&mut materials, look.weak),
            limb: material(&mut materials, look.breakable),
            broken: material(&mut materials, look.broken),
            second: material(&mut materials, darker(look.armour)),
            veil: std::array::from_fn(|level| veil_material(&mut materials, look.armour, level)),
            stages: crate::species::tint(sp.id)
                .map(|t| {
                    t.stages
                        .iter()
                        .map(|p| material(&mut materials, *p))
                        .collect()
                })
                .unwrap_or_default(),
        });
    }
    let hide = Hide { skins };
    let any = hide.of(SpeciesId::RIDGEBACK).armour.clone();
    // A unit rounded box, scaled per part. The part boxes are axis-aligned in
    // their own bone's frame, so one mesh covers all of them; rounded rather
    // than a cube so a flank reads as a flank and not a crate, with the box
    // the simulation collides against unchanged (`docs/design/forms.md`).
    let shapes = [
        crate::shapes::soft_box(Vec3::ONE, 0.22, 10, None),
        crate::shapes::soft_box(Vec3::ONE, 0.5, 10, None),
        crate::shapes::soft_box(Vec3::ONE, 0.7, 12, None),
    ];
    let cube = meshes.add(shapes[0].clone());
    // Three forms a part can take, by what it is: a plate (armour, the body)
    // keeps most of its edge, a limb is rounder, a weak point is soft.
    let forms = Forms {
        plate: cube.clone(),
        limb: meshes.add(shapes[1].clone()),
        weak: meshes.add(shapes[2].clone()),
    };
    // **The painted creatures** (`--painted-cast`): each part's strokes,
    // placed over its own form at its own size, so a stroke is the same
    // size in metres on every part. Any species -- a bred one too -- is
    // painted from its table, as it is drawn from it.
    let mut strokes = PartStrokes::default();
    if crate::brushwork::on() {
        strokes.0 = vec![Vec::new(); kinds::COUNT];
        for sp in kinds::all() {
            strokes.0[sp.id.0 as usize] = (0..sp.parts.len())
                .map(|index| {
                    let form = if sp.is_weak_point(index) {
                        &shapes[2]
                    } else if sp.parts[index].shape.breakable {
                        &shapes[1]
                    } else {
                        &shapes[0]
                    };
                    let shape = sp.shape(index);
                    let size = fx3(shape.max.sub(shape.min)).max(Vec3::splat(0.01));
                    let salt = (sp.id.0 as u32) * 9_973 + index as u32 * 131;
                    crate::brushwork::place_rigid(
                        form,
                        size,
                        crate::brushwork::creature_broad(size),
                        salt,
                    )
                    .map(|m| (meshes.add(m), size))
                })
                .collect();
        }
    }
    let brush = brushes.add(crate::brushwork::creature_brush());
    commands.insert_resource(forms);
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let (parts, bones) = most();
    for slot in 0..BODIES {
        for index in 0..parts {
            let mut limb = commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(any.clone()),
                Transform::default(),
                Visibility::Hidden,
                Limb(slot, index),
            ));
            if !strokes.0.is_empty() {
                limb.with_child((
                    Mesh3d::default(),
                    MeshMaterial3d(brush.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    Strokes(index),
                    NotShadowCaster,
                    bevy::render::view::NoFrustumCulling,
                ));
            }
        }
        for bone in 0..bones {
            commands.spawn((
                Mesh3d(ball.clone()),
                MeshMaterial3d(any.clone()),
                Transform::default(),
                Visibility::Hidden,
                Knuckle(slot, bone),
            ));
        }
    }
    commands.insert_resource(hide);
    commands.insert_resource(strokes);
}

/// **A part's brushwork follows it** (`--painted-cast`): the strokes the
/// part's species and index call for, the part's scale taken back out, and
/// drawn only where the part is drawn whole -- a stroke reads its colour
/// from the picture, and over the Veilstalker's shimmer it would paint the
/// floor through it.
pub fn paint_parts(
    sim: Res<crate::Sim>,
    sighted: Res<crate::sighted::Sighted>,
    placed: Res<PartStrokes>,
    limbs: Query<(&Limb, &Visibility), Without<Strokes>>,
    mut strokes: Query<
        (
            &Strokes,
            &ChildOf,
            &mut Mesh3d,
            &mut Transform,
            &mut Visibility,
        ),
        Without<Limb>,
    >,
) {
    if placed.0.is_empty() {
        return;
    }
    for (of, parent, mut mesh, mut transform, mut visible) in strokes.iter_mut() {
        let hidden = || Visibility::Hidden;
        let Ok((limb, seen)) = limbs.get(parent.parent()) else {
            *visible = hidden();
            continue;
        };
        let Some((beast, strength, _)) = body_in(&sim.cur, &sighted, limb.0) else {
            *visible = hidden();
            continue;
        };
        let whole = match strength {
            Some(s) => s.raw() >= sim::Fx::ONE.raw(),
            None => shown_of(&sim.cur, limb.0, of.0).raw() >= sim::Fx::ONE.raw(),
        };
        let Some(Some((made, size))) = placed
            .0
            .get(beast.species.0 as usize)
            .and_then(|parts| parts.get(of.0))
        else {
            *visible = hidden();
            continue;
        };
        if *seen == Visibility::Hidden
            || !whole
            || crate::grown::covers(beast.sp(), of.0)
            || crate::brackenmaw::covers(limb.0, beast.species)
        {
            *visible = hidden();
            continue;
        }
        if mesh.0 != *made {
            mesh.0 = made.clone();
        }
        // The part's transform scales the unit form to the part; the strokes
        // were placed at the part's size, so they take that back out.
        *transform = Transform::from_scale(Vec3::ONE / *size);
        *visible = Visibility::Inherited;
    }
}

pub fn setup_signs(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut marks: ResMut<Assets<MarkMaterial>>,
) {
    make_signs(&mut commands, &mut meshes, &mut materials, &mut marks);
}

/// A hide two shades down, for the second of two bodies.
fn darker(paint: Paint) -> Paint {
    Paint {
        rgb: paint.rgb.map(|c| c * 0.45),
        ..paint
    }
}

/// The camera's arm this frame: from the eye to the middle of the fighter it
/// follows. Written by the camera, read by [`place`] to cut away a part the
/// arm runs through.
#[derive(Resource, Default, Clone, Copy)]
pub struct Boom {
    pub eye: Vec3,
    pub to: Vec3,
}

/// **How near the camera's arm may pass a part before it is drawn away**,
/// metres from its box, at its widest: a body beside the fighter keeps its
/// plates round the thin line of the arm, and it is the whole of the fighter in
/// frame that is wanted, not a hole just wide enough for the line.
pub const ARM_CLEAR: f32 = 1.5;

/// How far outside a grown part's box the arm still counts as through it: a
/// fighter's half width, so what stands between the lens and any of the
/// fighter is taken (2026-12-28: at 0.15 m an animal between the camera and
/// its attacker hid them and nothing was cut).
pub const PASS_MARGIN: f32 = 0.45;

impl Boom {
    /// **Is a box in the way of the fighter**: centred at `at`, with axes `x` and
    /// `y` and extents `size`, is any of it within [`ARM_CLEAR`] of the arm from
    /// the eye to the fighter. The width of the cut **comes in to nothing at the
    /// fighter** (half a metre at them, the full width three metres out), so a
    /// part beside them, or ahead of them where a blow lands, is never taken:
    /// the struck plate stands there.
    pub fn cuts(&self, at: Vec3, x: Vec3, y: Vec3, size: Vec3) -> bool {
        let line = self.to - self.eye;
        let long = line.length();
        if long < 1e-3 {
            return false;
        }
        // Stop a fighter's half width short of them.
        let end = (long - 0.45).max(0.0);
        let (x, y) = (x.normalize_or_zero(), y.normalize_or_zero());
        let z = x.cross(y);
        let half = size * 0.5;
        (0..=24).any(|step| {
            let along = end * step as f32 / 24.0;
            let p = self.eye + line * (along / long) - at;
            let local = Vec3::new(p.dot(x), p.dot(y), p.dot(z));
            let off = (local.abs() - half).max(Vec3::ZERO).length();
            let wide = (0.3 + 0.5 * (long - along)).min(ARM_CLEAR);
            off < wide
        })
    }

    /// **Does the arm run through this part's own box**, with a fighter's
    /// half width of margin and no more: the test for a grown skin, which is drawn inside
    /// its boxes (`cuts` clears a metre and a half, for boxes, and took most of
    /// an animal when the fighter stood beside it, 2026-12-28).
    pub fn passes_through(&self, at: Vec3, x: Vec3, y: Vec3, size: Vec3) -> bool {
        let line = self.to - self.eye;
        let long = line.length();
        if long < 1e-3 {
            return false;
        }
        let end = (long - 0.45).max(0.0);
        let (x, y) = (x.normalize_or_zero(), y.normalize_or_zero());
        let z = x.cross(y);
        let half = size * 0.5;
        (0..=48).any(|step| {
            let p = self.eye + line * (end * step as f32 / 48.0 / long) - at;
            let local = Vec3::new(p.dot(x), p.dot(y), p.dot(z));
            (local.abs() - half).max(Vec3::ZERO).length() < PASS_MARGIN
        })
    }
}

/// Put every part where the simulation says it is.
/// The unit forms a creature's parts are drawn as, by what the part is
/// (`docs/design/forms.md`): a plate, a limb, a weak point.
#[derive(Resource)]
pub struct Forms {
    plate: Handle<Mesh>,
    limb: Handle<Mesh>,
    weak: Handle<Mesh>,
}

impl Forms {
    fn of(&self, sp: &kinds::Species, index: usize) -> &Handle<Mesh> {
        if sp.is_weak_point(index) {
            &self.weak
        } else if sp.parts[index].shape.breakable {
            &self.limb
        } else {
            &self.plate
        }
    }
}

/// A part's drawn state: where, whether, what skin, what form.
type Limbs<'w, 's> = Query<
    'w,
    's,
    (
        &'static Limb,
        &'static mut Transform,
        &'static mut Visibility,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Mesh3d,
    ),
    Without<Knuckle>,
>;

pub fn place(
    sim: Res<crate::Sim>,
    sighted: Res<crate::sighted::Sighted>,
    hide: Res<Hide>,
    forms: Res<Forms>,
    boom: Res<Boom>,
    mut limbs: Limbs,
    mut knuckles: Query<
        (
            &Knuckle,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Limb>,
    >,
) {
    // Each body posed once a frame, not once a part: the Siegeshell is
    // forty-four parts and thirty joints, and a pose is a full skeleton.
    let mut rigs: [Option<sim::beast::Rig>; BODIES] = [None; BODIES];
    let mut rig_of = |slot: usize, beast: &Monster| {
        *rigs[slot.min(BODIES - 1)].get_or_insert_with(|| beast.rig())
    };
    for (limb, mut transform, mut visible, mut material, mut mesh) in limbs.iter_mut() {
        let (slot, index) = (limb.0, limb.1);
        let Some((beast, strength, herd)) =
            body_in(&sim.cur, &sighted, slot).filter(|(b, _, _)| index < b.sp().parts.len())
        else {
            *visible = Visibility::Hidden;
            continue;
        };
        // **What the simulation says can be seen of it** (`World::shown`):
        // the Veilstalker's veil, owned by the snapshot because a decloak is a
        // tell. A part shown at nothing is not drawn; a part shown at some is
        // drawn as a shimmer at that strength. Every creature without a veil
        // is shown whole, as it always was. The apparition is shown at its
        // own strength.
        let shown = match strength {
            Some(s) => s,
            None => shown_of(&sim.cur, slot, index),
        };
        if shown.raw() <= 0 {
            *visible = Visibility::Hidden;
            continue;
        }
        // **Drawn as the grown body** (`grown`): the part is the body there.
        if crate::grown::covers(beast.sp(), index) || crate::brackenmaw::covers(slot, beast.species)
        {
            *visible = Visibility::Hidden;
            continue;
        }
        let rig = rig_of(slot, &beast);
        let shape = beast.sp().shape(index);
        let mid = shape.min.add(shape.max).scale(sim::Fx::ratio(1, 2));
        let size = shape.max.sub(shape.min);
        let frame = rig.of(index);

        // The bone's frame, read off the transform itself rather than
        // reconstructed from angles: step one unit along each axis and
        // subtract. There is no handedness convention here to get wrong.
        let at = |offset: sim::V3| fx3(frame.local_to_world(mid.add(offset)));
        let origin = at(sim::V3::ZERO);
        let x = at(sim::V3::new(sim::Fx::ONE, sim::Fx::ZERO, sim::Fx::ZERO)) - origin;
        let y = at(sim::V3::new(sim::Fx::ZERO, sim::Fx::ONE, sim::Fx::ZERO)) - origin;

        // **Cut away where the camera's arm runs through it**, for a body
        // the arm is not pulled in by (`FightDecl::camera_passes`): a part
        // between the eye and the fighter is not drawn, rather than filling
        // the screen.
        if view::camera::lets_the_arm_through(&beast, boom.to.to_array())
            && boom.cuts(origin, x, y, fx3(size))
        {
            *visible = Visibility::Hidden;
            continue;
        }
        *transform = Transform {
            translation: origin,
            rotation: orient(x, y),
            scale: fx3(size),
        };
        *visible = Visibility::Inherited;

        let skin_of = hide.of(beast.species);
        let tinted = crate::species::tint(beast.species)
            .filter(|_| slot < MAX_MONSTERS)
            .and_then(|t| (t.stage)(&sim.cur, index))
            .and_then(|i| skin_of.stages.get(i));
        let wanted = if shown.raw() < sim::Fx::ONE.raw() {
            &skin_of.veil[veil_level(shown.to_f32_for_render())]
        } else {
            tinted.unwrap_or_else(|| skin(skin_of, &beast, herd, index))
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
        let form = forms.of(beast.sp(), index);
        if mesh.0 != *form {
            mesh.0 = form.clone();
        }
    }

    // The joints. Each is sized to the thinner of the parts meeting there, so
    // it disappears inside them and only shows in the wedge a bend opens up.
    for (knuckle, mut transform, mut visible, mut material) in knuckles.iter_mut() {
        let (slot, bone) = (knuckle.0, knuckle.1);
        let Some((beast, strength, herd)) = body_in(&sim.cur, &sighted, slot) else {
            *visible = Visibility::Hidden;
            continue;
        };
        // A joint is drawn only where the body round it is drawn whole: a
        // ball inside a shimmer reads as a bead hanging in the air.
        let whole = strength.is_none_or(|s| s.raw() >= sim::Fx::ONE.raw())
            && (0..beast.sp().parts.len())
                .filter(|p| beast.sp().parts[*p].shape.bone == bone)
                .all(|p| {
                    strength.is_some() || shown_of(&sim.cur, slot, p).raw() >= sim::Fx::ONE.raw()
                });
        if !whole {
            *visible = Visibility::Hidden;
            continue;
        }
        if crate::grown::grows(beast.species) || crate::brackenmaw::covers(slot, beast.species) {
            *visible = Visibility::Hidden;
            continue;
        }
        let look = crate::species::look(beast.species);
        let Some(width) = joint_width(beast.sp(), look, bone) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let rig = rig_of(slot, &beast);
        *transform = Transform {
            translation: fx3(rig.bone[bone].at),
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(width),
        };
        *visible = Visibility::Inherited;
        let wanted = hide_of(hide.of(beast.species), herd);
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}

/// How wide a filler at this bone should be, or `None` where nothing meets.
///
/// The narrower of the two parts hanging off the joint: a sphere the size of
/// the *wider* one would bulge out of the slimmer segment and read as a bead on
/// a string rather than as an elbow.
fn joint_width(sp: &kinds::Species, look: &Look, bone: usize) -> Option<f32> {
    if bone >= sp.bones.len() || look.no_knuckles.contains(&bone) {
        return None;
    }
    let mut narrowest: Option<sim::Fx> = None;
    for (index, part) in sp.parts.iter().enumerate() {
        if part.shape.bone != bone || !part.shape.solid {
            continue;
        }
        let shape = sp.shape(index);
        let size = shape.max.sub(shape.min);
        let thin = size.y.min(size.z);
        if narrowest.is_none_or(|seen| thin.raw() < seen.raw()) {
            narrowest = Some(thin);
        }
    }
    narrowest.map(|w| w.to_f32_for_render() * 0.95)
}

/// The plain hide of the body in `slot`.
fn hide_of(hide: &Skin, slot: usize) -> &Handle<StandardMaterial> {
    if slot == 0 {
        &hide.armour
    } else {
        &hide.second
    }
}

fn skin<'a>(
    hide: &'a Skin,
    beast: &Monster,
    slot: usize,
    index: usize,
) -> &'a Handle<StandardMaterial> {
    let sp = beast.sp();
    if sp.is_weak_point(index) {
        &hide.weak
    } else if beast.broken(index) {
        &hide.broken
    } else if sp.parts[index].shape.breakable {
        &hide.limb
    } else {
        hide_of(hide, slot)
    }
}

/// A rotation from two nearly-orthogonal axes.
///
/// Re-orthogonalised rather than trusted: the axes come through the fixed-point
/// sine table and are a fraction of a degree off square, which a quaternion
/// built straight from them turns into a visible shear.
fn orient(x: Vec3, y: Vec3) -> Quat {
    let x = x.normalize_or_zero();
    let y = (y - x * x.dot(y)).normalize_or_zero();
    if x == Vec3::ZERO || y == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

fn fx3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

// ---------------------------------------------------------------------------
// The overlay
// ---------------------------------------------------------------------------

/// The creature's live attack volume, and where you can stand on it.
///
/// Both come from the simulation's own functions. An overlay that rebuilds the
/// shape it illustrates is worse than none: it is confidently wrong at exactly
/// the moment you are using it to work out why something missed.
pub fn overlay(show: Res<crate::debug::ShowDebug>, sim: Res<crate::Sim>, mut gizmos: Gizmos) {
    if !show.0 {
        return;
    }
    for beast in sim.cur.monsters.iter().flatten() {
        overlay_one(&mut gizmos, beast);
    }
}

fn overlay_one(gizmos: &mut Gizmos, beast: &Monster) {
    let rig = beast.rig();
    let sp = beast.sp();

    // Mountable tops, so it is obvious where the climb goes and where it dead
    // ends. Straight off the rig's own top-face corners.
    for (index, part) in sp.parts.iter().enumerate() {
        if !part.shape.mountable {
            continue;
        }
        let quad = rig.top_face(index).map(fx3);
        for i in 0..4 {
            gizmos.line(quad[i], quad[(i + 1) % 4], MOUNTABLE);
        }
    }

    // The attack out this frame -- a vertical cylinder, which is what the hit
    // test compares against. Drawn as two rings and a spine, so the height band
    // is visible: unlike the fighters' own attacks, this one genuinely cares
    // how high you are standing.
    if let Some((anchor, radius, low, high)) = beast.hit_volume() {
        let spent = beast.hit_used;
        let colour = if spent { HIT_SPENT } else { HIT };
        let ring = |gizmos: &mut Gizmos, y: sim::Fx| {
            let centre = fx3(sim::V3::new(anchor.x, y, anchor.z));
            gizmos.circle(
                Isometry3d::new(centre, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                radius.to_f32_for_render(),
                colour,
            );
            centre
        };
        let bottom = ring(gizmos, low);
        let top = ring(gizmos, high);
        gizmos.line(bottom, top, colour);
    }

    // What it is doing, as a line off the nose: long for a committed move,
    // short while it is only looking.
    let head_part = crate::species::look(beast.species).head;
    let head = sp.shape(head_part);
    let nose = fx3(rig.part_to_world(
        head_part,
        sim::V3::new(head.max.x, head.max.y, sim::Fx::ZERO),
    ));
    let ahead = fx3(rig.dir_to_world(sim::V3::new(sim::Fx::ONE, sim::Fx::ZERO, sim::Fx::ZERO)));
    let length = match beast.doing {
        Doing::Startup { .. } => 2.5,
        Doing::Active { .. } => 4.0,
        _ => 1.0,
    };
    gizmos.line(nose, nose + ahead * length, intent_colour(beast));
}

// ---------------------------------------------------------------------------
// Reading it: what is coming, drawn on the floor, and the spikes
// ---------------------------------------------------------------------------

/// One piece of the floor marker under a windup. See [`signs`].
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The whole footprint of the hit: where it lands.
    Area,
    /// The far end of a lane, for a hit that travels.
    AreaEnd,
    /// The ground a travelling hit crosses.
    Lane,
    /// Growing out of the middle through the windup. Full is now.
    Fill,
    /// The same, down the lane.
    FillLane,
}

/// Everything [`signs`] moves on one floor marker.
type MarkParts = (
    &'static Mark,
    &'static Of,
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut MeshMaterial3d<MarkMaterial>,
);

/// Which creature slot a marker or a spike belongs to -- or, past
/// `MAX_MONSTERS`, which critter slot a marker is drawn for.
#[derive(Component)]
pub struct Of(pub usize);

/// One of a volley's spikes (the Ridgeback's spray): bristling along the tail
/// through the windup, then flying as a volley. See `species::Spikes`.
#[derive(Component)]
pub struct Spike(pub usize);

/// **Drawn over the arena, not under it.** A marker lies on the floor, and a
/// raised platform between it and the camera hid it -- while the hit it marks
/// reaches a fighter standing on top of that platform just the same. So the
/// markers skip the depth test: they read as projected onto whatever you are
/// standing on. They are faint and see-through, so passing over a body or a
/// leg tints it rather than hiding it.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct OnTop {}

impl MaterialExtension for OnTop {
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_compare = CompareFunction::Always;
            depth.depth_write_enabled = false;
        }
        Ok(())
    }
}

/// A marker's material: a flat tint that ignores depth.
pub type MarkMaterial = ExtendedMaterial<StandardMaterial, OnTop>;

/// Materials for the signs, made once and swapped between rather than edited.
#[derive(Resource)]
pub struct Signs {
    area: Handle<MarkMaterial>,
    fill: Handle<MarkMaterial>,
    live: Handle<MarkMaterial>,
    /// The first hunt's charge lane while it is told: violet, a colour neither
    /// the meadow nor the path is (the orange was the path's).
    lane_area: Handle<MarkMaterial>,
    lane_fill: Handle<MarkMaterial>,
}

fn make_signs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    marks: &mut Assets<MarkMaterial>,
) {
    let mut tint = |c: Color| {
        marks.add(MarkMaterial {
            base: StandardMaterial {
                base_color: c,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            },
            extension: OnTop {},
        })
    };
    let signs = Signs {
        area: tint(Color::srgba(1.0, 0.72, 0.22, 0.16)),
        fill: tint(Color::srgba(1.0, 0.55, 0.12, 0.42)),
        live: tint(Color::srgba(1.0, 0.16, 0.18, 0.55)),
        lane_area: tint(Color::srgba(0.78, 0.24, 1.0, 0.22)),
        lane_fill: tint(Color::srgba(0.78, 0.24, 1.0, 0.5)),
    };
    // Both shapes lie flat on the floor: built in the XY plane, turned down.
    let disc = meshes.add(Circle::new(1.0));
    let strip = meshes.add(Rectangle::new(1.0, 1.0));
    let spike = meshes.add(Cone::new(SPIKE_RADIUS, 1.0));
    // One volley's worth of paint: the first species that throws one. A second
    // species with spikes of another colour would keep a material per species,
    // the way the hide does.
    let paint = kinds::all()
        .find_map(|s| crate::species::look(s.id).spikes)
        .map(|s| s.paint);
    let bone = paint.map(|p| material(materials, p));
    // A set of markers per creature slot, then one per critter slot: a pack's
    // bites are drawn the same way a creature's are (`SIGN_SLOTS`).
    for slot in 0..SIGN_SLOTS {
        for (mark, mesh, material) in [
            (Mark::Area, &disc, &signs.area),
            (Mark::AreaEnd, &disc, &signs.area),
            (Mark::Lane, &strip, &signs.area),
            (Mark::Fill, &disc, &signs.fill),
            (Mark::FillLane, &strip, &signs.fill),
        ] {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                mark,
                Of(slot),
            ));
        }
        let Some(bone) = bone.as_ref().filter(|_| slot < MAX_MONSTERS) else {
            continue;
        };
        for i in 0..SPIKES {
            commands.spawn((
                Mesh3d(spike.clone()),
                MeshMaterial3d(bone.clone()),
                Transform::default(),
                Visibility::Hidden,
                Spike(i),
                Of(slot),
            ));
        }
    }
    commands.insert_resource(signs);
}

/// **What is coming, and where it will land**, always drawn.
///
/// Through a windup, the floor under the hit it is winding up: the whole
/// footprint faintly, and a fill growing out of the middle that reaches the
/// edge on the frame the hit comes out. A move that travels -- the charge, the
/// spray -- draws the lane it will cross as well. While the hit is out the
/// marker turns red, and it is gone once it has caught somebody, because the
/// simulation has stopped testing it.
///
/// Every shape comes from `Monster::telegraph`, which asks the hit test's own
/// volume where the hit will be; nothing here knows how big a bite is. That is
/// the overlay's rule applied to what a player sees: a picture of a hit that
/// is not the hit is worse than no picture. The hits are far bigger than the
/// parts that throw them -- the bite's is six metres across behind a head one
/// metre wide -- and before this nothing on the screen said so.
pub fn signs(
    sim: Res<crate::Sim>,
    signs: Res<Signs>,
    mut emits: ResMut<crate::swing::Emits>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut marks: Query<MarkParts, Without<Spike>>,
    mut spikes: Query<(&Spike, &Of, &mut Transform, &mut Visibility), Without<Mark>>,
) {
    let alive: [Option<Monster>; MAX_MONSTERS] =
        std::array::from_fn(|slot| sim.cur.monsters[slot].filter(|b| b.alive()));
    // The pack's bites after the creatures': **the same markers, from the same
    // kind of answer** -- `Critter::telegraph` asks the critter's own hit
    // volume where its bite will be, as `Monster::telegraph` does. Drawn over
    // everything, as every marker is (`OnTop`), which for a knee-high biter at
    // your heels is the point: the character's own body would hide it.
    let crowd = &sim.cur.critters;
    let ghost = sim.cur.apparition();
    let terrain = sim.cur.terrain();
    // What each stone creature is doing, once, for its two sets of markers.
    let stones: [Option<sim::breed::stone::Cue>; world::LIVE] = std::array::from_fn(|i| {
        sim.cur
            .bred
            .on
            .then(|| {
                world::stone_cue(
                    &sim.cur.bred.live[i],
                    sim.cur.frame as i32,
                    sim.cur.map_origin(),
                    &terrain,
                )
            })
            .flatten()
    });
    let coming: [Option<sim::monster::Telegraph>; SIGN_SLOTS] = std::array::from_fn(|slot| {
        // The last set: a body drawn that is not in the world marks the
        // floor its rear would, exactly as a real one does.
        if slot == SIGN_SLOTS - 1 {
            return ghost.and_then(|(m, _)| m.telegraph());
        }
        // **A stone creature's attack**, in two sets of markers a slot
        // (`view::wild::stone_marks`): the same machinery, from the cue the
        // hit is drawn from.
        if (BRED_FIRST..BRED_FIRST + 2 * world::LIVE).contains(&slot) {
            let (live, which) = ((slot - BRED_FIRST) / 2, (slot - BRED_FIRST) % 2);
            return view::wild::stone_marks(&stones[live]?)[which];
        }
        if slot >= MAX_MONSTERS {
            let c = crowd.get(slot - MAX_MONSTERS)?;
            if sim.cur.pack.is_none() || !c.alive() {
                return None;
            }
            // As its species says it really is: the charge's lane cut short
            // at the rock that will stop it (`pack::telegraph`).
            return sim::pack::telegraph(sim.cur.pack.as_ref(), crowd, slot - MAX_MONSTERS)
                .filter(|t| !(t.live && c.has(sim::critter::flag::HIT_USED)));
        }
        let beast = alive[slot];
        beast
            .and_then(|b| b.telegraph())
            .filter(|t| !(t.live && beast.is_some_and(|b| b.hit_used)))
    });

    for (mark, of, mut transform, mut visible, mut material) in marks.iter_mut() {
        let Some(t) = coming[of.0] else {
            *visible = Visibility::Hidden;
            continue;
        };
        let anchor = fx3(t.anchor);
        // On the floor it lands on: zero in every arena with a flat floor, the
        // plateau's top on the Cliffs.
        let ground = terrain.floor_below(t.anchor).to_f32_for_render();
        let at = Vec3::new(anchor.x, ground + FLOOR, anchor.z);
        let along = fx3(t.along).with_y(0.0).normalize_or_zero();
        let r = t.radius.to_f32_for_render();
        let sweep = t.sweep.to_f32_for_render();
        let progress = t.progress.to_f32_for_render().clamp(0.0, 1.0);
        let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        // The strip's long side along the lane.
        let lane_turn = Quat::from_rotation_y(-along.z.atan2(along.x)) * flat;
        let travels = sweep > 0.05;
        let (show, place) = match mark {
            Mark::Area => (
                true,
                Transform {
                    translation: at,
                    rotation: flat,
                    scale: Vec3::new(r, r, 1.0),
                },
            ),
            Mark::AreaEnd => (
                travels,
                Transform {
                    translation: at + along * sweep,
                    rotation: flat,
                    scale: Vec3::new(r, r, 1.0),
                },
            ),
            Mark::Lane => (
                travels,
                Transform {
                    translation: at + along * (sweep * 0.5),
                    rotation: lane_turn,
                    scale: Vec3::new(sweep, r * 2.0, 1.0),
                },
            ),
            Mark::Fill => (
                !t.live,
                Transform {
                    translation: at + Vec3::Y * LIFT,
                    rotation: flat,
                    scale: Vec3::new(r * progress, r * progress, 1.0),
                },
            ),
            Mark::FillLane => (
                !t.live && travels,
                Transform {
                    translation: at + along * (sweep * progress * 0.5) + Vec3::Y * LIFT,
                    rotation: lane_turn,
                    scale: Vec3::new(sweep * progress, r * 2.0, 1.0),
                },
            ),
        };
        if !show {
            *visible = Visibility::Hidden;
            continue;
        }
        *transform = place;
        *visible = Visibility::Inherited;
        // The first hunt's animal's marks are its charge's lane.
        let charging = (BRED_FIRST..BRED_FIRST + 2 * world::LIVE).contains(&of.0)
            && sim.cur.bred.live[(of.0 - BRED_FIRST) / 2].kind as usize
                == sim::breed::homes::FIRST_HUNT;
        let wanted = match (mark, t.live) {
            (_, true) => &signs.live,
            (Mark::Fill | Mark::FillLane, false) if charging => &signs.lane_fill,
            (Mark::Fill | Mark::FillLane, false) => &signs.fill,
            _ if charging => &signs.lane_area,
            _ => &signs.area,
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }

    // The spikes. Only a move a species' look says throws a volley has any:
    // the Ridgeback's spray.
    for (spike, of, mut transform, mut visible) in spikes.iter_mut() {
        let volley = alive
            .get(of.0)
            .copied()
            .flatten()
            .zip(coming[of.0])
            .and_then(|(beast, t)| {
                crate::species::look(beast.species)
                    .spikes
                    .filter(|s| s.kind == t.kind)
                    .map(|s| (beast, t, s.along))
            });
        let Some((beast, t, along)) = volley else {
            *visible = Visibility::Hidden;
            continue;
        };
        let i = spike.0;
        let u = i as f32 / (SPIKES - 1) as f32;
        if !t.live {
            // **Bristling along the tail through the windup**, growing as it
            // comes over the back -- the tell reads from in front, where the
            // person it is for is standing, as a row of spikes standing up.
            let progress = t.progress.to_f32_for_render().clamp(0.0, 1.0);
            let rig = beast.rig();
            // Half along the middle of the tail, half along its tip, in two
            // rows either side of the spine. Worked out in the simulation's
            // own numbers and only turned into floats to be drawn.
            let (part, k) = if i < SPIKES / 2 {
                (along[0], i)
            } else {
                (along[1], i - SPIKES / 2)
            };
            let shape = beast.sp().shape(part);
            let size = shape.max.sub(shape.min);
            let side = if i % 2 == 0 {
                sim::Fx::ONE
            } else {
                sim::Fx::ONE.neg()
            };
            let spread = sim::Fx::ratio(15 + 70 * k as i32 / (SPIKES as i32 / 2 - 1), 100);
            let base = sim::V3::new(
                shape.min.x.add(size.x.mul(spread)),
                shape.max.y,
                shape
                    .min
                    .z
                    .add(size.z.mul(sim::Fx::ratio(1, 2)))
                    .add(size.z.mul(sim::Fx::ratio(35, 100)).mul(side)),
            );
            let out = base.add(sim::V3::new(
                sim::Fx::ZERO,
                sim::Fx::ONE,
                side.mul(sim::Fx::ratio(35, 100)),
            ));
            let root = fx3(rig.part_to_world(part, base));
            let tip = fx3(rig.part_to_world(part, out));
            let dir = (tip - root).normalize_or(Vec3::Y);
            let length = BRISTLE * (0.25 + 0.75 * progress);
            *transform = Transform {
                translation: root + dir * (length * 0.5),
                rotation: Quat::from_rotation_arc(Vec3::Y, dir),
                scale: Vec3::new(1.0, length, 1.0),
            };
        } else {
            // **The volley**, spread across the width of the hit and up its
            // height, staggered along the flight so it reads as a flight of
            // spikes rather than a wall, each pointing the way it is going.
            let along = fx3(t.along).with_y(0.0).normalize_or_zero();
            let across = Vec3::new(-along.z, 0.0, along.x);
            // Between the frame before and this one, as the bodies are, so
            // the flight -- and the streak behind it -- moves every picture.
            let then = (of.0 < MAX_MONSTERS && sim.prev.map_origin() == sim.cur.map_origin())
                .then(|| sim.prev.monsters[of.0].and_then(|m| m.telegraph()))
                .flatten()
                .filter(|p| p.live && p.kind == t.kind);
            let centre = match then {
                Some(p) => fx3(p.anchor).lerp(fx3(t.anchor), sim.clock.alpha()),
                None => fx3(t.anchor),
            };
            let r = t.radius.to_f32_for_render();
            let (lo, hi) = (t.low.to_f32_for_render(), t.high.to_f32_for_render());
            let side = (u * 2.0 - 1.0) * r * 0.9;
            let up = lo + (hi - lo) * (0.2 + 0.6 * ((i * 7 % SPIKES) as f32 / SPIKES as f32));
            let back = ((i * 3 % 5) as f32) * 0.35;
            let point = Vec3::new(centre.x, up, centre.z) + across * side - along * back;
            *transform = Transform {
                translation: point - along * (FLIGHT * 0.5),
                rotation: Quat::from_rotation_arc(Vec3::Y, along),
                scale: Vec3::new(1.4, FLIGHT, 1.4),
            };
            // And the streak it leaves, from its point back along its flight.
            let eye = camera.single().map(|c| c.translation()).unwrap_or(Vec3::Y);
            let (inner, outer) =
                crate::swing::across(point - along * FLIGHT * 0.3, along, eye, 0.07);
            emits.add(crate::swing::Emit {
                key: crate::swing::key(crate::swing::source::VOLLEY, of.0, i as u8),
                inner,
                outer,
                glow: 0.8,
                tint: crate::swing::linear(Color::srgb(0.92, 0.86, 0.72)),
                window: 4.0,
                style: crate::swing::Style::Streak,
            });
        }
        *visible = Visibility::Inherited;
    }
}

/// How many sets of floor markers there are: one per creature slot, then one
/// per critter slot, then one for an apparition (`World::apparition`).
const SIGN_SLOTS: usize = BRED_FIRST + 2 * world::LIVE + 1;

/// Where the bred creatures' sets of markers begin: two a live slot, after
/// the critters'.
const BRED_FIRST: usize = MAX_MONSTERS + sim::critter::MAX_CRITTERS;

/// Just off the floor, so the marker is not fighting it for the same depth.
const FLOOR: f32 = 0.03;
/// The fill sits a hair above the footprint for the same reason.
const LIFT: f32 = 0.01;
const SPIKES: usize = 12;
const SPIKE_RADIUS: f32 = 0.13;
/// A spike standing on the tail at the top of the windup, and one in flight.
const BRISTLE: f32 = 1.1;
const FLIGHT: f32 = 0.7;

const MOUNTABLE: Color = Color::srgb(0.38, 0.85, 0.62);
const HIT: Color = Color::srgb(1.0, 0.23, 0.31);
const HIT_SPENT: Color = Color::srgb(0.55, 0.16, 0.20);
const WINDUP: Color = Color::srgb(1.0, 0.78, 0.25);
const DOWN: Color = Color::srgb(0.45, 0.62, 1.0);
const CALM: Color = Color::srgb(0.62, 0.66, 0.72);

fn intent_colour(beast: &Monster) -> Color {
    match beast.doing {
        Doing::Startup { .. } => WINDUP,
        Doing::Active { .. } => HIT,
        Doing::Toppled { .. } | Doing::Flinch { .. } | Doing::Stumble { .. } => DOWN,
        _ => CALM,
    }
}

// --- Grown bodies (`crate::grown`) ------------------------------------------

/// One species' grown body, made once: the shape and how it is coloured,
/// the skin's inverse binds, and the brushwork over it.
struct Species {
    grown: crate::grown::Grown,
    binds: Handle<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>,
    strokes: Option<Handle<Mesh>>,
    /// A formed body's own material (`crate::grown::Own`), skinned.
    look: Option<Handle<crate::still::SkinMaterial>>,
}

impl Species {
    /// A body made ready to draw: its binds, the brushwork over it, and a
    /// formed body's material.
    fn made(
        sp: &'static kinds::Species,
        grown: crate::grown::Grown,
        meshes: &mut Assets<Mesh>,
        binds: &mut Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>,
        skins: &mut Assets<crate::still::SkinMaterial>,
    ) -> Species {
        let inverse: Vec<Mat4> = grown.rest.iter().map(|m| m.inverse()).collect();
        let strokes = crate::brushwork::on()
            .then(|| {
                let size = grown_size(&grown.mesh);
                // The brushwork reads a second set of texture coordinates as
                // the cast's paint marker; a grown body's carries its detail.
                let mut plain = grown.mesh.clone();
                plain.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                crate::brushwork::place_skinned(
                    &plain,
                    crate::brushwork::creature_broad(size),
                    sp.id.0 as u32 * 7_919,
                )
            })
            .flatten()
            .map(|m| meshes.add(m));
        let look = grown
            .own
            .as_ref()
            .map(|own| skins.add(crate::still::skin(own.material.clone())));
        Species {
            binds: binds.add(inverse),
            grown,
            strokes,
            look,
        }
    }
}

/// The formed bodies still on their way from disk (`crate::grown::model_of`):
/// a species, its mesh and its material. The grown body stands in for it
/// until both have arrived.
#[derive(Resource, Default)]
pub struct Arriving(Vec<(SpeciesId, Handle<Mesh>, Handle<StandardMaterial>)>);

/// One creature slot's body: its bone entities, its body and strokes, and
/// what it is showing now.
struct SlotBody {
    joints: Vec<Entity>,
    body: Entity,
    strokes: Entity,
    /// The slot's own hide, for a grown body; a formed body brings its own.
    hide: Handle<crate::still::SkinMaterial>,
    /// The species it is dressed as, its own mesh (coloured for it), and the
    /// state that colouring was made for: which parts are broken.
    dressed: Option<(SpeciesId, Handle<Mesh>, u64)>,
}

/// Every grown body: by species, and by slot.
#[derive(Resource)]
pub struct Bodies {
    species: Vec<Option<Species>>,
    slots: Vec<SlotBody>,
}

/// A creature slot's grown body.
#[derive(Component)]
pub struct Body;

/// Give every slot the entities to draw a formed body. The species' own bodies
/// come from their files ([`ask_for_models`], [`install_models`]), or are
/// grown if those do not ([`grow_stand_ins`]).
pub fn setup_bodies(
    mut commands: Commands,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut brushes: ResMut<Assets<crate::brushwork::Brushwork>>,
) {
    let species: Vec<Option<Species>> = (0..kinds::COUNT).map(|_| None).collect();
    commands.insert_resource(Arriving::default());
    if !kinds::all().any(|sp| crate::grown::grows(sp.id)) {
        commands.insert_resource(Bodies {
            species,
            slots: Vec::new(),
        });
        return;
    }
    let brush = brushes.add(crate::brushwork::creature_brush());
    let mut slots = Vec::new();
    for slot in 0..BODIES {
        // A creature the fighters can strike has a slot of the health bars.
        let of = || crate::hitfx::Of::new(crate::hitfx::Who::Monster(slot));
        let joints: Vec<Entity> = (0..sim::beast::MAX_BONES)
            .map(|_| commands.spawn((Transform::default(), of())).id())
            .collect();
        let hide = skins.add(crate::still::skin(StandardMaterial {
            base_color: if slot == 0 {
                Color::WHITE
            } else {
                Color::srgb(0.7, 0.7, 0.7)
            },
            perceptual_roughness: 0.9,
            reflectance: 0.12,
            ..default()
        }));
        let body = commands
            .spawn((
                Mesh3d::default(),
                MeshMaterial3d(hide.clone()),
                Transform::default(),
                Visibility::Hidden,
                Body,
                bevy::render::view::NoFrustumCulling,
                of(),
            ))
            .id();
        let strokes = commands
            .spawn((
                Mesh3d::default(),
                MeshMaterial3d(brush.clone()),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                bevy::render::view::NoFrustumCulling,
            ))
            .id();
        slots.push(SlotBody {
            joints,
            body,
            strokes,
            hide,
            dressed: None,
        });
    }
    commands.insert_resource(Bodies { species, slots });
}

/// **Ask for the creatures' files** (`crate::load` says when): a few tens of
/// megabytes that a start which can show none of them has no use for.
pub fn ask_for_models(server: Res<AssetServer>, mut arriving: ResMut<Arriving>) -> bool {
    for sp in kinds::all() {
        if let Some(file) = crate::grown::model_of(sp.id) {
            let mesh = server.load(
                bevy::gltf::GltfAssetLabel::Primitive {
                    mesh: 0,
                    primitive: 0,
                }
                .from_asset(file),
            );
            let material = server.load(
                bevy::gltf::GltfAssetLabel::Material {
                    index: 0,
                    is_scale_inverted: false,
                }
                .from_asset(file),
            );
            arriving.0.push((sp.id, mesh, material));
        }
    }
    true
}

/// Can this world show a creature whose body is a file? In the valley any of
/// them may wake on any frame; alone, only those it is fighting.
fn shows(w: &sim::World, id: SpeciesId) -> bool {
    crate::grown::model_of(id).is_some()
        && if w.valley.on {
            crate::load::may_wake_any(w.arena)
        } else {
            w.monsters.iter().flatten().any(|m| m.species == id)
        }
}

/// Is there a creature this world can show that has no body yet?
pub fn lacks_bodies(w: &sim::World, bodies: &Bodies) -> bool {
    kinds::all().any(|sp| shows(w, sp.id) && bodies.species[sp.id.0 as usize].is_none())
}

/// **Grow a body for a species whose formed one has not come**, one a call
/// (`crate::load`); true once every species that has a body has one. A file
/// still on its way is waited for while there is patience, under the cover:
/// what is grown in its place is thrown away as soon as it lands. A file's
/// species that the world in hand cannot show is left alone.
#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are what it reads
pub fn grow_stand_ins(
    mut loading: ResMut<crate::load::Loading>,
    server: Res<AssetServer>,
    arriving: Res<Arriving>,
    sim: Res<crate::Sim>,
    mut bodies: ResMut<Bodies>,
    standard: Res<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut binds: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>,
    mut failed: Local<Vec<SpeciesId>>,
) -> bool {
    let mut all = true;
    for sp in kinds::all() {
        if !crate::grown::grows(sp.id)
            || bodies.species[sp.id.0 as usize].is_some()
            || failed.contains(&sp.id)
        {
            continue;
        }
        if crate::grown::model_of(sp.id).is_some() {
            if !shows(&sim.cur, sp.id) {
                continue;
            }
            // Arrived and not yet put in place, or worth waiting for.
            if let Some((_, hide, material)) = arriving.0.iter().find(|a| a.0 == sp.id)
                && !server.load_state(hide).is_failed()
                && ((meshes.contains(hide) && standard.contains(material)) || !loading.given_up())
            {
                all = false;
                continue;
            }
            crate::platform::log(&format!(
                "load: {}'s model has not come; its body is grown",
                sp.name
            ));
        }
        let Some(grown) = crate::grown::grow(&crate::grown::Anatomy::of_species(sp)) else {
            failed.push(sp.id);
            continue;
        };
        // The sinews join every part along the skeleton, so nothing should
        // ever be cut off; a species that loses cells here has a gap worth
        // looking at (`docs/design/exploration/0027_contours.md`).
        if grown.dropped > 0 {
            eprintln!(
                "{}: {} cells of body not joined to the rest were dropped",
                sp.name, grown.dropped
            );
        }
        bodies.species[sp.id.0 as usize] = Some(Species::made(
            sp,
            grown,
            &mut meshes,
            &mut binds,
            &mut skins,
        ));
        loading.grew = true;
        return false;
    }
    all
}

/// **Put a formed body in place once its file has arrived**: the species'
/// grown stand-in is replaced, and every slot dressed as it is dressed again.
pub fn install_models(
    mut arriving: ResMut<Arriving>,
    bodies: Option<ResMut<Bodies>>,
    mut meshes: ResMut<Assets<Mesh>>,
    standard: Res<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut binds: ResMut<Assets<bevy::render::mesh::skinning::SkinnedMeshInverseBindposes>>,
    mut squeeze: Option<ResMut<crate::squeeze::Squeeze>>,
) {
    let Some(mut bodies) = bodies else {
        return;
    };
    if arriving.0.is_empty() {
        return;
    }
    let mut still = Vec::new();
    for (id, hide, material) in std::mem::take(&mut arriving.0) {
        let (Some(h), Some(m)) = (meshes.get(&hide), standard.get(&material)) else {
            still.push((id, hide, material));
            continue;
        };
        let Some(sp) = kinds::all().find(|s| s.id == id) else {
            continue;
        };
        let Some(grown) = crate::grown::modelled(sp, h, m) else {
            eprintln!(
                "{}: its model has no colours or parts; drawn grown",
                sp.name
            );
            continue;
        };
        // Its textures go the way the cast's do: into the GPU's own
        // compressed formats once they have arrived.
        if let Some(sq) = squeeze.as_mut() {
            sq.take(m);
        }
        let made = Species::made(sp, grown, &mut meshes, &mut binds, &mut skins);
        let Bodies { species, slots } = &mut *bodies;
        if let Some(entry) = species.get_mut(id.0 as usize) {
            *entry = Some(made);
        }
        for slot in slots.iter_mut() {
            if slot.dressed.as_ref().is_some_and(|(d, _, _)| *d == id) {
                slot.dressed = None;
            }
        }
    }
    arriving.0 = still;
}

/// The size of the box round a mesh.
fn grown_size(mesh: &Mesh) -> Vec3 {
    let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(p)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec3::ONE;
    };
    let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), q| {
        (lo.min(Vec3::from(*q)), hi.max(Vec3::from(*q)))
    });
    hi - lo
}

/// **Pose every grown body from the simulation's rig**: its bones placed
/// where the rig puts them, its hide recoloured when a part breaks, and
/// shown only while the creature is there whole.
#[allow(clippy::too_many_arguments)] // a Bevy system: its arguments are what it reads
pub fn pose_bodies(
    sim: Res<crate::Sim>,
    sighted: Res<crate::sighted::Sighted>,
    mut bodies: ResMut<Bodies>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut transforms: Query<&mut Transform>,
    mut seen: Query<&mut Visibility>,
    mut commands: Commands,
) {
    let Bodies { species, slots } = &mut *bodies;
    for (slot, place) in slots.iter_mut().enumerate() {
        let hide = |seen: &mut Query<&mut Visibility>| {
            for e in [place.body, place.strokes] {
                if let Ok(mut v) = seen.get_mut(e) {
                    *v = Visibility::Hidden;
                }
            }
        };
        let Some((beast, strength, _)) = body_in(&sim.cur, &sighted, slot) else {
            hide(&mut seen);
            continue;
        };
        let Some(made) = species
            .get(beast.species.0 as usize)
            .and_then(Option::as_ref)
        else {
            hide(&mut seen);
            continue;
        };
        let sp = beast.sp();
        let whole = match strength {
            Some(s) => s.raw() >= sim::Fx::ONE.raw(),
            None => {
                (0..sp.parts.len()).all(|p| shown_of(&sim.cur, slot, p).raw() >= sim::Fx::ONE.raw())
            }
        };
        if !whole {
            hide(&mut seen);
            continue;
        }
        // Dressed for this species, and coloured for what is broken.
        let broken = (0..sp.parts.len().min(64))
            .filter(|&p| beast.broken(p))
            .fold(0u64, |m, p| m | 1 << p);
        // A species' tint (the Galewing's wings cracking and breaking) is
        // part of what its colouring was made for.
        let tint = crate::species::tint(beast.species).filter(|_| slot < MAX_MONSTERS);
        let stage = |p: usize| tint.and_then(|t| (t.stage)(&sim.cur, p));
        let state = (0..sp.parts.len()).fold(broken, |h, p| {
            let s = stage(p).map_or(0u64, |i| i as u64 + 1);
            (h ^ s
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .rotate_left(p as u32 * 5))
            .wrapping_mul(0x0000_0100_0000_01B3)
        });
        let staged = |p: usize| {
            tint.zip(stage(p))
                .and_then(|(t, i)| t.stages.get(i).copied().map(|paint| (i, paint)))
        };
        let fresh = place
            .dressed
            .as_ref()
            .is_none_or(|(id, _, _)| *id != beast.species);
        if fresh {
            let mesh = meshes.add(made.grown.mesh.clone());
            let skin = bevy::render::mesh::skinning::SkinnedMesh {
                inverse_bindposes: made.binds.clone(),
                joints: place.joints[..sp.bones.len()].to_vec(),
            };
            // A grown body's skin works the sculpt's detail out at the pixel,
            // its weak points' fissures glowing their colour.
            if made.look.is_none() {
                if let Some(m) = skins.get_mut(&place.hide) {
                    let w = crate::species::look(beast.species).weak.rgb;
                    let lin = LinearRgba::from(Color::srgb(w[0], w[1], w[2]));
                    m.extension.detail = crate::still::Detail {
                        ember: Vec4::new(lin.red, lin.green, lin.blue, 4.0),
                        // What the skin is: hide, plumage or chitin
                        // (`Build::feathers`, `chitin`; `skin.wgsl`).
                        on: Vec4::new(
                            1.0,
                            {
                                let b = crate::species::build(beast.species);
                                if b.feathers > 0.0 {
                                    1.0
                                } else if b.chitin > 0.0 {
                                    2.0
                                } else {
                                    0.0
                                }
                            },
                            0.0,
                            0.0,
                        ),
                    };
                }
            }
            let look = made.look.clone().unwrap_or_else(|| place.hide.clone());
            commands.entity(place.body).insert((
                Mesh3d(mesh.clone()),
                skin.clone(),
                MeshMaterial3d(look),
            ));
            if let Some(strokes) = &made.strokes {
                commands
                    .entity(place.strokes)
                    .insert((Mesh3d(strokes.clone()), skin));
            }
            place.dressed = Some((beast.species, mesh, u64::MAX));
        }
        if let Some((_, mesh, was)) = place.dressed.as_mut() {
            if *was != state {
                let look = crate::species::look(beast.species);
                let colours = match &made.grown.own {
                    // A formed body is painted whole already: a stage past
                    // the first is laid over it.
                    Some(own) => crate::grown::own_colours(
                        own,
                        look,
                        |p| broken & (1 << p.min(63)) != 0,
                        |p| staged(p).filter(|(i, _)| *i > 0).map(|(_, paint)| paint),
                    ),
                    None => crate::grown::colours(
                        &made.grown,
                        |p| match staged(p) {
                            Some((_, paint)) => paint,
                            None => {
                                crate::grown::paint_of(sp, look, broken & (1 << p.min(63)) != 0, p)
                            }
                        },
                        look.weak.rgb,
                    ),
                };
                if let Some(m) = meshes.get_mut(&*mesh) {
                    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
                }
                *was = state;
            }
        }
        let rig = beast.rig();
        for (b, e) in place.joints.iter().take(sp.bones.len()).enumerate() {
            if let Ok(mut t) = transforms.get_mut(*e) {
                *t = Transform::from_matrix(crate::grown::frame(&rig.bone[b]));
            }
        }
        for (e, show) in [(place.body, true), (place.strokes, made.strokes.is_some())] {
            if let Ok(mut v) = seen.get_mut(e) {
                *v = if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
    }
}

#[cfg(test)]
mod arm_tests {
    use super::*;

    fn boom() -> Boom {
        // From eye 9 m behind to a fighter at the origin, along +x.
        Boom {
            eye: Vec3::new(-9.0, 2.0, 0.0),
            to: Vec3::new(0.0, 0.9, 0.0),
        }
    }

    fn plate(at: Vec3) -> bool {
        boom().cuts(at, Vec3::X, Vec3::Y, Vec3::new(2.0, 1.0, 2.0))
    }

    #[test]
    fn a_part_the_arm_runs_through_is_cut_away() {
        assert!(plate(Vec3::new(-5.0, 1.5, 0.0)));
    }

    #[test]
    fn a_part_two_metres_beside_the_arm_out_in_the_open_is_not() {
        assert!(!plate(Vec3::new(-6.0, 1.5, 4.5)));
    }

    #[test]
    fn a_part_beyond_the_fighter_where_a_blow_lands_is_never_taken() {
        // Ahead of them, at sword reach, and right beside them.
        assert!(!plate(Vec3::new(3.0, 0.9, 0.0)));
        assert!(!plate(Vec3::new(0.0, 0.9, 2.2)));
    }

    #[test]
    fn the_cut_narrows_to_the_fighter() {
        // The same lateral gap: cut a few metres back, kept beside them.
        let a_few_back = Vec3::new(-4.0, 0.9, 2.4);
        let beside = Vec3::new(-0.4, 0.9, 2.4);
        assert!(plate(a_few_back));
        assert!(!plate(beside));
    }
}

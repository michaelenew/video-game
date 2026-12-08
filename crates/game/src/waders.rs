//! **The Lakestilts, drawn as the animal they are** (decision 0106, the
//! families route): a skinned body grown over the family's skeleton
//! (`sim::family`, cut to the boxes the herd is hit in by `view::waders`),
//! posed each frame by `view::waders::pose` from the critter's own snapshot.
//!
//! The small bodies of every other pack are ten boxes (`crate::critters`);
//! this species is the first whose small bodies are an animal. Nothing here
//! decides what the animal does -- that is the simulation's, read through
//! `view::waders::cue` -- and nothing reads a clock of the renderer's own:
//! a body is a function of its critter and the fraction between two frames.
//!
//! What is made once, at start: two grown meshes (adult, young), their inverse
//! binds, one skin material, and a pool of bodies -- 16 joint entities and one
//! entity per kind for each herd slot, spawned and primed (`crate::warm`) then,
//! so nothing is made, and no pipeline compiled, in the middle of a fight.
//! What is done each frame allocates nothing: a pose, a rig and sixteen
//! transforms a body.

use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use sim::critter::is;
use sim::fixed::Fx;
use sim::species::SpeciesId;

use crate::grown;

/// How many herd slots are drawn: every critter slot there is, so no body
/// of the herd is ever drawn as neither animal nor box.
const POOL: usize = sim::critter::MAX_CRITTERS;

/// The grid a wader is grown on, across its longest side: its legs are a
/// few centimetres through, and a herd of ten pays for every vertex ten times.
const CELLS: f32 = 140.0;

/// Is this species' pack drawn as an animal rather than as boxes?
pub fn draws(id: SpeciesId) -> bool {
    id == SpeciesId::LAKESTILTS && !grown::off()
}

/// One kind's grown body.
struct Kind {
    mesh: Handle<Mesh>,
    binds: Handle<SkinnedMeshInverseBindposes>,
}

/// One herd slot's entities.
struct Slot {
    joints: Vec<Entity>,
    /// The adult's body and the young's, one shown at a time.
    bodies: [Entity; 2],
}

#[derive(Resource)]
pub struct Waders {
    slots: Vec<Slot>,
}

/// The anatomy of a kind: the family's species table, boxes made into flesh.
fn anatomy(young: bool) -> grown::Anatomy {
    let (sp, _) = view::waders::of(young);
    let mut a = grown::Anatomy::of_species(sp);
    // Nothing here breaks, and no part is a weak point drawn as itself: the
    // whole animal is its plumage.
    for p in a.parts.iter_mut() {
        p.weak = false;
        p.shape.breakable = false;
        p.shape.mountable = false;
    }
    a.capsules = true;
    // Every box of the family is written long along its own x, but the
    // grown body reads a bone's direction for it: a toe is a flat run along
    // the floor on a bone that points down, and was grown as a spike.
    for (i, p) in a.parts.iter().enumerate() {
        let leg = a.legs.iter().any(|l| l.upper == i || l.foot == i);
        if !leg && !p.shape.hollow && i != sim::family::p::TOES_L && i != sim::family::p::TOES_R {
            a.long[i] = Some(0);
        }
    }
    a.long[sim::family::p::TOES_L] = Some(0);
    a.long[sim::family::p::TOES_R] = Some(0);
    // The grown body gives spines to anything whose bone is called a tail
    // (the Ridgeback's); a bird's is a short fan of feathers, a rump.
    a.bones[sim::family::b::TAIL].name = "rump";
    // A body is an egg, not a crate: the one box becomes three, a deep
    // breast low and forward, a rump high and back, a belly between, and the
    // smooth union of them is what the eye reads as an egg.
    {
        let body = a.parts[look::waders::part::BODY];
        let (lo, hi) = (body.shape.min, body.shape.max);
        let half = hi.sub(lo).scale(Fx::ratio(1, 2));
        let mid = hi.add(lo).scale(Fx::ratio(1, 2));
        let at = |x: f32, y: f32, z: f32| {
            sim::V3::new(
                mid.x.add(half.x.mul(Fx::from_raw((x * 65536.0) as i32))),
                mid.y.add(half.y.mul(Fx::from_raw((y * 65536.0) as i32))),
                mid.z.add(half.z.mul(Fx::from_raw((z * 65536.0) as i32))),
            )
        };
        let mut shrunk = body;
        shrunk.shape.min = at(-0.8, -0.85, -0.9);
        shrunk.shape.max = at(0.8, 0.85, 0.9);
        let mut breast = body;
        breast.shape.min = at(0.05, -0.8, -0.78);
        breast.shape.max = at(1.08, 0.5, 0.78);
        let mut rump = body;
        rump.shape.min = at(-1.05, -0.35, -0.74);
        rump.shape.max = at(0.05, 0.9, 0.74);
        a.parts[look::waders::part::BODY] = shrunk;
        for extra in [breast, rump] {
            let frame = a.frames[look::waders::part::BODY];
            a.parts.push(extra);
            a.frames.push(frame);
            a.long.push(Some(0));
            a.roles.push(None);
            a.shapes.push(None);
        }
    }
    // The barrel, full of flesh.
    a.shapes[look::waders::part::BODY] =
        Some(crate::contour::Contour::of(crate::contour::Kind::Barrel).fat(0.9));
    a.shapes[look::waders::part::TAIL] =
        Some(crate::contour::Contour::of(crate::contour::Kind::Wedge));
    a.build = crate::species::Build {
        girth: 1.0,
        belly: 0.05,
        ..crate::species::Build::DEFAULT
    };
    a.look.head = sim::family::p::HEAD;
    // The Ridgeback's volley of quills is a tail of its own; this is not it.
    a.look.spikes = None;
    a.look.horns = None;
    a.look.stance = None;
    a
}

/// The vertex colours of a grown body: each part's plumage, shaded.
fn plumage(g: &grown::Grown, young: bool) -> Vec<[f32; 4]> {
    g.paints
        .iter()
        .zip(&g.shade)
        .map(|(pick, s)| {
            let mut c = [0.0f32; 3];
            let mut sum = 0.0;
            for &(i, w) in pick {
                if w <= 0.0 {
                    continue;
                }
                let rgb = look::waders::shaded(look::waders::part_rgb(i as usize, young), s[0]);
                for k in 0..3 {
                    c[k] += rgb[k] * w;
                }
                sum += w;
            }
            let sum = sum.max(1e-4);
            // Written as the eye sees it; a vertex colour is linear.
            let lin = LinearRgba::from(Color::srgb(c[0] / sum, c[1] / sum, c[2] / sum));
            [lin.red, lin.green, lin.blue, 1.0]
        })
        .collect()
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
    mut binds: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    if grown::off() {
        return;
    }
    let mut kinds = Vec::new();
    for young in [false, true] {
        let Some(mut g) = grown::grow_at(&anatomy(young), CELLS) else {
            return;
        };
        let colours = plumage(&g, young);
        g.mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        let inverse: Vec<Mat4> = g.rest.iter().map(|m| m.inverse()).collect();
        kinds.push(Kind {
            mesh: meshes.add(g.mesh),
            binds: binds.add(inverse),
        });
    }
    let hide = skins.add(crate::still::skin(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.85,
        reflectance: 0.1,
        // The lake is lit from the fall, behind the herd: the side a fighter
        // sees is in shade. A pale post against the water is the whole sign
        // of the heads (the page), so the plumage keeps a little light of its
        // own, as the creatures' own glow does (`Paint::glow`).
        emissive: LinearRgba::rgb(0.17, 0.18, 0.20),
        ..default()
    }));
    let bones = view::waders::of(false).0.bones.len();
    let mut slots = Vec::new();
    for _ in 0..POOL {
        let joints: Vec<Entity> = (0..bones)
            .map(|_| commands.spawn(Transform::default()).id())
            .collect();
        let mut bodies = [Entity::PLACEHOLDER; 2];
        for (k, kind) in kinds.iter().enumerate() {
            bodies[k] = commands
                .spawn((
                    Mesh3d(kind.mesh.clone()),
                    MeshMaterial3d(hide.clone()),
                    SkinnedMesh {
                        inverse_bindposes: kind.binds.clone(),
                        joints: joints.clone(),
                    },
                    Transform::default(),
                    Visibility::Hidden,
                    bevy::render::view::NoFrustumCulling,
                ))
                .id();
        }
        slots.push(Slot { joints, bodies });
    }
    commands.insert_resource(Waders { slots });
}

/// A critter between the last two snapshots, as `crate::critters` has it.
fn between(prev: &sim::critter::Critter, cur: &sim::critter::Critter, alpha: f32) -> (Vec3, f32) {
    let at = |c: &sim::critter::Critter| {
        Vec3::new(
            c.pos.x.to_f32_for_render(),
            c.pos.y.to_f32_for_render(),
            c.pos.z.to_f32_for_render(),
        )
    };
    let yaw = |c: &sim::critter::Critter| c.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let to = at(cur);
    if !prev.present() || prev.kind != cur.kind || at(prev).distance(to) > 3.0 {
        return (to, yaw(cur));
    }
    let mut turn = yaw(cur) - yaw(prev);
    turn = (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    (at(prev).lerp(to, alpha), yaw(prev) + turn * alpha)
}

/// Pose every herd body from the snapshot.
pub fn place(
    sim: Res<crate::Sim>,
    waders: Option<Res<Waders>>,
    mut transforms: Query<&mut Transform>,
    mut seen: Query<&mut Visibility>,
) {
    let Some(waders) = waders else { return };
    let (Some(pack), true) = (sim.cur.pack, draws(sim.cur.critters.species)) else {
        for slot in &waders.slots {
            for e in slot.bodies {
                if let Ok(mut v) = seen.get_mut(e) {
                    *v = Visibility::Hidden;
                }
            }
        }
        return;
    };
    let alpha = sim.clock.alpha();
    let sp = sim.cur.critters.sp();
    let mood = sim::species::lakestilts::mood(&pack);
    for (i, slot) in waders.slots.iter().enumerate() {
        let c = &sim.cur.critters[i];
        let shown = c.present() && !(c.state == is::DEAD && c.timer == 0);
        for (k, e) in slot.bodies.iter().enumerate() {
            let on = shown && (k == 1) == (c.kind == sim::species::lakestilts::YOUNG);
            if let Ok(mut v) = seen.get_mut(*e) {
                *v = if on {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
        }
        if !shown {
            continue;
        }
        let (at, yaw) = between(&sim.prev.critters[i], c, alpha);
        let cue = view::waders::cue(c, sp, mood, alpha, i);
        let pose = view::waders::pose(&cue);
        let (species, _) = view::waders::of(cue.young);
        let rig = sim::beast::Rig::build(species, sim::V3::ZERO, sim::Fx::ZERO, &pose);
        let world = Mat4::from_translation(at)
            * Mat4::from_rotation_y(-yaw)
            * Mat4::from_scale(Vec3::splat(view::waders::scale(c, sp, i)));
        for (b, e) in slot.joints.iter().enumerate() {
            if let Ok(mut t) = transforms.get_mut(*e) {
                *t = Transform::from_matrix(world * grown::frame(&rig.bone[b]));
            }
        }
    }
}

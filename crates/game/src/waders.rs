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

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::render::primitives::Aabb;
use sim::critter::is;
use sim::fixed::Fx;
use sim::species::SpeciesId;

use crate::grown;

/// How many herd slots are drawn: every critter slot there is, so no body
/// of the herd is ever drawn as neither animal nor box.
const POOL: usize = sim::critter::MAX_CRITTERS;

/// The grids a wader is grown on, across its longest side: its legs are a
/// few centimetres through, and a herd of ten pays for every vertex ten
/// times. Fine, 140 cells (about 6.6k vertices); middle, 70 (about 1.6k);
/// far, 50 (about 0.7k), which at sixty metres is the same bird. A body is
/// skinned in six passes (the prepass, the picture and four cascades), so
/// a vertex costs six.
const CELLS: [f32; LODS] = [140.0, 70.0, 50.0];
const LODS: usize = 3;

/// How far from the camera each grid gives way to the next: the middle grid
/// past fourteen metres (a bird that close is a fight's, and rare), the far
/// one past sixty. Coming back, a body keeps its coarser grid until it is
/// [`HOLD`] of its distance inside the line, so that a bird standing on one
/// does not flicker between the two.
const LOD_AT: [f32; LODS - 1] = [14.0, 60.0];
/// Past this far from the camera a body casts no shadow into the cascades
/// (and back inside it by [`HOLD`] it does): a shadow of a bird that is a few
/// pixels high is not seen, and each cascade skins it again.
const SHADOW_AT: f32 = 40.0;
/// The share of a line's distance a body must come back inside it by.
const HOLD: f32 = 0.12;
/// **On the Underfall, past this far a body is the far shape's**
/// (`crate::far_waders`), not a skinned one: at a hundred metres a leg is a
/// pixel or two, and a skeleton-posed grid the ink line has eaten reads as
/// a stick with a blue outline. The far shape is built for that distance
/// (its limbs are drawn wider, `look::waders::far_width`), and one
/// instanced batch for the whole herd costs less than the skin does.
/// Coming back it keeps the far shape until [`HOLD`] inside the line.
pub const HAND_OVER: f32 = 70.0;

/// A body's culling box, in its own frame (its feet at the origin): every
/// pose a body takes -- a neck thrown forward, a wing out, the sentinel's
/// extra height -- lies well inside it. A skinned mesh's own bounds are of
/// its bind pose, which is why Bevy does not cull one without being given a
/// box; this is given, and generous.
const CULL_MIN: Vec3 = Vec3::new(-3.6, -0.6, -3.6);
const CULL_MAX: Vec3 = Vec3::new(3.6, 4.8, 3.6);

/// Is this species' pack drawn as an animal rather than as boxes?
pub fn draws(id: SpeciesId) -> bool {
    id == SpeciesId::LAKESTILTS && !grown::off()
}

/// One kind's grown body, at each level of detail.
pub struct Kind {
    mesh: [Handle<Mesh>; LODS],
    binds: Handle<SkinnedMeshInverseBindposes>,
}

/// One body: its entity, and whether it is casting shadows now.
#[derive(Clone, Copy)]
struct Body {
    entity: Entity,
    casting: bool,
}

/// One herd slot's entities.
struct Slot {
    joints: Vec<Entity>,
    /// The adult's body and the young's, each at every grid: one shown at a
    /// time. `[kind][grid]`.
    bodies: [[Body; LODS]; 2],
    /// Which grid this slot is drawn from now.
    lod: usize,
    /// Where this slot's animal is, when it is past [`HAND_OVER`] and the
    /// far shape draws it (`crate::far_waders`): its place, its bearing,
    /// whether it is young, and which slot it is.
    pub far: Option<Far>,
}

/// One animal handed to the far shape this frame.
#[derive(Clone, Copy)]
pub struct Far {
    pub at: Vec3,
    pub yaw: f32,
    pub young: bool,
    pub slot: usize,
    /// Which of the far shape's poses it is in (`view::waders::far`), from
    /// the same cue the skinned body would have been posed from.
    pub pose: view::waders::Far,
    /// The skinned body's own uniform scale (`view::waders::scale`).
    pub scale: f32,
}

#[derive(Resource)]
pub struct Waders {
    slots: Vec<Slot>,
}

impl Waders {
    /// The animals the far shape is drawing this frame.
    pub fn far(&self) -> impl Iterator<Item = Far> + '_ {
        self.slots.iter().filter_map(|s| s.far)
    }
}

/// The anatomy of a kind: the family's species table, boxes made into flesh.
pub(crate) fn anatomy(young: bool) -> grown::Anatomy {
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
    if young {
        // Fluffier: a fuller, rounder body (down is a coat of air), a deeper
        // breast, and the head a thick ball.
        for i in [
            look::waders::part::BODY,
            sim::family::p::HEAD,
            a.parts.len() - 1,
            a.parts.len() - 2,
        ] {
            let sh = &mut a.parts[i].shape;
            let mid = sh.max.add(sh.min).scale(Fx::ratio(1, 2));
            let half = sh
                .max
                .sub(sh.min)
                .scale(Fx::ratio(1, 2))
                .scale(Fx::ratio(118, 100));
            sh.min = mid.sub(half);
            sh.max = mid.add(half);
        }
        a.build.belly = 0.2;
        a.build.fat = 1.0;
    }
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
                let mut rgb = look::waders::shaded(look::waders::part_rgb(i as usize, young), s[0]);
                // Down is mottled: dark and pale tufts, where an adult's
                // plumage is smooth.
                if young {
                    let k = 0.86 + 0.28 * s[3].clamp(0.0, 1.0);
                    rgb = [rgb[0] * k, rgb[1] * k, rgb[2] * k];
                }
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
    mut grids: Local<Vec<Handle<Mesh>>>,
    mut kinds: Local<Vec<Kind>>,
) -> bool {
    if grown::off() {
        return true;
    }
    // A grid a call (`crate::load`): the grown's and then the young's.
    if kinds.len() < 2 {
        let young = kinds.len() == 1;
        let Some(mut g) = grown::grow_at(&anatomy(young), CELLS[grids.len()]) else {
            return true;
        };
        let colours = plumage(&g, young);
        g.mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        grids.push(meshes.add(g.mesh));
        if grids.len() == LODS
            && let Ok(mesh) = <[Handle<Mesh>; LODS]>::try_from(std::mem::take(&mut *grids))
        {
            // Every grid is over the same skeleton: one set of bind poses.
            let inverse: Vec<Mat4> = g.rest.iter().map(|m| m.inverse()).collect();
            kinds.push(Kind {
                mesh,
                binds: binds.add(inverse),
            });
        }
        return false;
    }
    let kinds = std::mem::take(&mut *kinds);
    let hide = skins.add(crate::still::skin(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.85,
        reflectance: 0.1,
        // The lake is lit from the fall, behind the herd: the side a fighter
        // sees is in shade. A pale post against the water is the whole sign
        // of the heads (the page), so the plumage keeps a little light of its
        // own, as the creatures' own glow does (`Paint::glow`).
        emissive: {
            let [r, g, b] = look::waders::EMISSIVE;
            LinearRgba::rgb(r, g, b)
        },
        ..default()
    }));
    let bones = view::waders::of(false).0.bones.len();
    let mut slots = Vec::new();
    for i in 0..POOL {
        let of = || crate::hitfx::Of::new(crate::hitfx::Who::Critter(i));
        let joints: Vec<Entity> = (0..bones)
            .map(|_| commands.spawn((Transform::default(), of())).id())
            .collect();
        let mut bodies = [[Body {
            entity: Entity::PLACEHOLDER,
            casting: true,
        }; LODS]; 2];
        for (k, kind) in kinds.iter().enumerate() {
            for (grid, mesh) in kind.mesh.iter().enumerate() {
                bodies[k][grid].entity = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(hide.clone()),
                        SkinnedMesh {
                            inverse_bindposes: kind.binds.clone(),
                            joints: joints.clone(),
                        },
                        Transform::default(),
                        Visibility::Hidden,
                        // Culled by a box of our own (see `CULL_MIN`).
                        Aabb::from_min_max(CULL_MIN, CULL_MAX),
                        of(),
                    ))
                    .id();
            }
        }
        slots.push(Slot {
            joints,
            bodies,
            lod: 0,
            far: None,
        });
    }
    commands.insert_resource(Waders { slots });
    true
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

/// **A body that is dead in the shallows is drawn afloat**: the simulation
/// leaves a killed wader where it fell or was dragged, on the lake bed
/// (`take::carry` puts it at the ground under the hunter's mouth), and the
/// near shallows are ninety centimetres deep, so a young one lying there is
/// under the water's face and not drawn at all -- the take left no body
/// anyone could see. A drowned bird floats: its back breaks the surface.
/// The height is the water's at that point less [`AFLOAT`], never lower than
/// the bed; it is look only, read from the snapshot's position and the
/// land's own surface, and the simulation's body is where it was.
///
/// The water is read from `valley::land::Land`, not `Terrain`, which has no
/// water query (a sim note). The land is the one the signs were set up with
/// (`forms::trail::land`, built when the place loads), so no frame of a take
/// allocates.
fn afloat(at: Vec3) -> f32 {
    let land = crate::forms::trail::land();
    let m = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let surface = land
        .sample(m(at.x), m(at.z))
        .water
        .map(|w| w.to_f32_for_render());
    match surface {
        Some(top) => at.y.max(top - AFLOAT),
        None => at.y,
    }
}

/// How far under the surface a dead body's feet hang. The lying pose is a
/// third of a metre deep from its feet up (`view::waders`, "dead"), so with
/// its feet a tenth under, its back is a quarter of a metre over the water: a
/// body that shows. At four tenths it was still under the face of the lake,
/// and what showed was its outline.
const AFLOAT: f32 = 0.1;

/// Past `at`, with the gap that keeps a body standing on the line from
/// flickering: on past it, and off only inside `at` by [`HOLD`] of it.
fn beyond(was: bool, d: f32, at: f32) -> bool {
    if was { d > at * (1.0 - HOLD) } else { d > at }
}

/// Which grid a body at `d` metres is drawn from, given the one it had.
fn grid(was: usize, d: f32) -> usize {
    let mut g = was;
    while g < LODS - 1 && d > LOD_AT[g] {
        g += 1;
    }
    while g > 0 && !beyond(true, d, LOD_AT[g - 1]) {
        g -= 1;
    }
    g
}

/// Pose every herd body from the snapshot.
///
/// A body is drawn from a grid that coarsens with its distance from the
/// camera ([`LOD_AT`]), and casts into the cascades only inside [`SHADOW_AT`];
/// it is culled by its own box (`CULL_MIN`), which moves with it. Nothing
/// here allocates: the shadow marker is a command only on the frame it
/// flips, and a body past forty metres does not flip.
pub fn place(
    mut commands: Commands,
    sim: Res<crate::Sim>,
    waders: Option<ResMut<Waders>>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut transforms: Query<&mut Transform>,
    mut seen: Query<&mut Visibility>,
    storey: Res<crate::storey::Storey>,
) {
    let Some(mut waders) = waders else { return };
    let show = |seen: &mut Query<&mut Visibility>, e: Entity, on: bool| {
        if let Ok(mut v) = seen.get_mut(e) {
            let want = if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *v != want {
                *v = want;
            }
        }
    };
    let here = draws(sim.cur.critters.species) && !storey.bowl();
    let (Some(pack), true) = (sim.cur.pack, here) else {
        for slot in &mut waders.slots {
            slot.far = None;
            for e in slot.bodies.iter().flatten() {
                show(&mut seen, e.entity, false);
            }
        }
        return;
    };
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::splat(f32::MAX));
    let alpha = sim.clock.alpha();
    let sp = sim.cur.critters.sp();
    let far_shape = crate::far_waders::draws(sim.cur.arena);
    let mood = sim::species::lakestilts::mood(&pack);
    for (i, slot) in waders.slots.iter_mut().enumerate() {
        let c = &sim.cur.critters[i];
        let shown = c.present() && !(c.state == is::DEAD && c.timer == 0);
        let (at, yaw) = if shown {
            let (mut at, yaw) = between(&sim.prev.critters[i], c, alpha);
            if c.state == is::DEAD && sim::underfall::is(sim.cur.arena) {
                at.y = afloat(at);
            }
            (at, yaw)
        } else {
            (Vec3::ZERO, 0.0)
        };
        let d = eye.distance(at);
        let kind = usize::from(c.kind == sim::species::lakestilts::YOUNG);
        // Past the hand-over the far shape has it, and no skin is drawn.
        let far = shown && far_shape && beyond(slot.far.is_some(), d, HAND_OVER);
        slot.far = far.then(|| {
            let cue = view::waders::cue(c, sp, mood, alpha, i);
            Far {
                at,
                yaw,
                young: kind == 1,
                slot: i,
                pose: view::waders::far(&cue),
                scale: view::waders::scale(c, sp, i),
            }
        });
        if shown {
            slot.lod = grid(slot.lod, d);
        }
        let shown = shown && !far;
        for (k, pair) in slot.bodies.iter_mut().enumerate() {
            for (g, body) in pair.iter_mut().enumerate() {
                let on = shown && k == kind && g == slot.lod;
                show(&mut seen, body.entity, on);
                if !on {
                    continue;
                }
                // The body's box rides with it; its vertices come from the
                // joints and ignore this.
                if let Ok(mut t) = transforms.get_mut(body.entity) {
                    t.translation = at;
                }
                let cast = !beyond(!body.casting, d, SHADOW_AT);
                if cast != body.casting {
                    body.casting = cast;
                    if cast {
                        commands.entity(body.entity).remove::<NotShadowCaster>();
                    } else {
                        commands.entity(body.entity).insert(NotShadowCaster);
                    }
                }
            }
        }
        if !shown {
            continue;
        }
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

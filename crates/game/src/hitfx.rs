//! **A blow that lands, shown by the body it lands on** (`--hits body`, on
//! trial; the owner, 2026-12-24: "I can feel the impact of that image without
//! motion", of `docs/world/hits/3_spray.jpg`).
//!
//! For every blow that takes health off a creature, whoever threw it: the
//! struck body goes pale and rocks away from the blow, and where it was met
//! there is drawn, in ink and flat colour, one hard streak along the blow,
//! two rings round the struck part, a fan of shards flung on to the side the
//! blow went and a few lines of wind; all gone within half a second. A miss
//! shows none of it.
//!
//! It is laid in a plane facing the eye, as the picture it was chosen from is
//! drawn: from behind the striker a blow runs straight away and would be a
//! dot.
//!
//! **When** is `view::hits::Hits` (`Coach::hits`): each hit once through any
//! rollback. **Where** is `view::hits::place`. **How heavy** is the sound's
//! own weight of the move (`sound::cue::blow`). **What it looks like** is a
//! row of `look::hit`. Drawn only: nothing is read back, and the boxes it is
//! hit as do not move.
//!
//! A fixed pool made at the start; no frame allocates. With the switch off
//! nothing is made at all.

use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use sim::monster::MAX_MONSTERS;
use view::bars::{BRED_AT, CRITTERS_AT, SLOTS};

use crate::still::SkinMaterial;

/// Bursts at once; the oldest goes first.
const BURSTS: usize = 4;
/// How long the longest part of a burst lasts, frames: half a second.
const LIFE: f32 = 30.0;
/// **The recoil**: out in this many frames and back over the rest, about its
/// feet; the least turn, radians, and what a blow of a third of its health or
/// more adds.
const OUT: f32 = 2.0;
const ROCK: f32 = 14.0;
const ROCKS: [f32; 2] = [0.09, 0.2];
/// The shove along the blow, metres: the least, and what the heaviest adds.
const SHOVE: [f32; 2] = [0.15, 0.2];

#[derive(Clone, Copy, Default)]
struct Burst {
    at: Vec3,
    /// The way the blow went, level.
    dir: Vec3,
    /// Half the struck body's size, metres.
    size: f32,
    weight: f32,
    born: u32,
    /// Who struck, when it was a swing: the drawing is kept off their head.
    swung: Option<usize>,
    /// Its row of `look::hit::ROWS`.
    row: usize,
    /// It took the last of the creature's health: a stronger form of itself.
    killed: bool,
    /// Where the struck creature stands.
    foot: Vec3,
    /// From a thing on the ground, which goes on burning: a small ring and a
    /// few shards going up, and no line, till it has a kind of its own.
    ground: bool,
    live: bool,
    /// Whose trail the line is drawn along, and the path copied from it: the
    /// last of them when it has stopped growing.
    keys: [u32; 3],
    path: [Vec3; view::trail::TRAIL],
    points: usize,
}

/// How long after a blow lands its line still follows the blade on, frames.
const FOLLOWS: f32 = 4.0;
/// How many frames longer a killed body keeps its tint.
const KILL_PALE: f32 = 8.0;
/// How far from where a swing met it toward the middle of the part struck its
/// burst is drawn, and how much it may be raised clear of the striker's head,
/// metres; the head's height, and how near the line of sight hides it.
const INTO: f32 = 0.4;
const RAISE: f32 = 0.3;
const HEAD: f32 = 1.6;
const COVERS: f32 = 0.6;
/// Columns of the drawn line.
const COLUMNS: usize = 32;
/// Lines a burst may draw at once.
const LINES: usize = 3;
/// How often lightning is drawn anew, frames.
const DANCE: f32 = 2.0;

/// The trails a blow's line may be drawn along: the thrown thing's, or the
/// striker's weapon's.
fn trails(by: Option<view::hits::By>) -> [u32; 3] {
    use crate::swing::{key, source};
    match by {
        Some(view::hits::By {
            effect: Some(slot),
            seat,
            ..
        }) => [
            key(source::EFFECT, usize::from(slot), 0),
            key(source::SPELL, usize::from(seat), 0),
            0,
        ],
        Some(by) => {
            let seat = usize::from(by.seat);
            [
                key(source::CHAMPION, seat, 0),
                key(source::SCYTHE, seat, 0),
                key(source::VOLUME, seat, 0),
            ]
        }
        None => [0; 3],
    }
}

/// **What a struck body is to do this picture.**
#[derive(Clone, Copy)]
pub struct Jolt {
    /// 0 as it is, 1 paled, 2 paled hard.
    pub pale: u8,
    /// A light coat, which is turned warm: whitening cannot be seen on it.
    pub light: bool,
    /// A turn about its own foot, away from the blow, and a short shove of
    /// the whole of it the same way.
    pub rock: Quat,
    pub shove: Vec3,
    pub about: Vec3,
    /// Changes whenever the body moves, and is 0 once it is back: a renderer
    /// that poses a body only when something changed reads it.
    pub stamp: u32,
}

impl Jolt {
    pub const NONE: Jolt = Jolt {
        pale: 0,
        light: false,
        rock: Quat::IDENTITY,
        shove: Vec3::ZERO,
        about: Vec3::ZERO,
        stamp: 0,
    };

    pub fn apply(&self, t: &mut Transform) {
        t.translation = self.about + self.rock * (t.translation - self.about) + self.shove;
        t.rotation = self.rock * t.rotation;
    }
}

/// Every creature's, in the slots of the health bars (`view::bars`). Read
/// where the bodies are drawn.
#[derive(Resource)]
pub struct Stricken {
    slots: [Jolt; SLOTS],
}

impl Default for Stricken {
    fn default() -> Stricken {
        Stricken {
            slots: [Jolt::NONE; SLOTS],
        }
    }
}

impl Stricken {
    pub fn slot(&self, slot: usize) -> Jolt {
        self.slots.get(slot).copied().unwrap_or(Jolt::NONE)
    }

    /// A bred creature's by its kind; one resting cannot have been struck.
    pub fn bred(&self, w: &sim::World, kind: usize) -> Jolt {
        w.bred
            .slot_of(kind)
            .map_or(Jolt::NONE, |i| self.slot(BRED_AT + i))
    }
}

/// How near a blow its splash is, metres along the water, and how many frames
/// before and after it the water may be broken.
const SPLASH_NEAR: f32 = 3.5;
const SPLASH_BEFORE: u32 = 12;
const SPLASH_AFTER: u32 = 6;

impl Pool {
    /// **Water broken by a blow that landed on a body** (`at` in the world,
    /// on frame `born`): for how many frames its splash may show, which is as
    /// long as the blow's shards. `None` for water struck alone.
    pub fn over_water(&self, at: Vec3, born: u32) -> Option<f32> {
        let row = &look::hit::CUT;
        self.bursts
            .iter()
            .filter(|b| {
                let off = b.at - at;
                b.born > 0
                    && born + SPLASH_BEFORE >= b.born
                    && born <= b.born + SPLASH_AFTER
                    && off.x * off.x + off.z * off.z < SPLASH_NEAR * SPLASH_NEAR
            })
            .map(|b| {
                let [least, most] = row.shard_frames;
                (least + (most - least) * b.weight) * (0.65 + 0.35 * b.weight)
            })
            .next()
    }
}

/// A part of a body that its renderer's own components do not name: which
/// creature it belongs to, and the material it wore before it was struck.
#[derive(Component)]
pub struct Of {
    who: Who,
    standard: Option<Handle<StandardMaterial>>,
    skin: Option<Handle<SkinMaterial>>,
}

#[derive(Clone, Copy)]
pub enum Who {
    Monster(usize),
    Critter(usize),
}

impl Of {
    pub fn new(who: Who) -> Of {
        Of {
            who,
            standard: None,
            skin: None,
        }
    }
}

/// **A skin struck.** A dark coat takes pale light, never so much that it is
/// a white shape; a light one is turned warm instead.
pub fn struck_look(base: &mut StandardMaterial, light: bool, hard: bool) {
    let hard = f32::from(u8::from(hard));
    if light {
        let k = 0.75 + 0.25 * hard;
        let c = base.base_color.to_linear();
        base.base_color = Color::linear_rgba(
            c.red,
            c.green * (1.0 - 0.55 * k),
            c.blue * (1.0 - 0.8 * k),
            c.alpha,
        );
        base.emissive = LinearRgba::rgb(0.12 * k, 0.02 * k, 0.0);
    } else {
        let by = 0.3 + 0.8 * hard;
        base.emissive = LinearRgba::rgb(by, by * 0.95, by * 0.84);
        base.emissive_texture = None;
    }
}

/// Is a coat of this colour a light one?
pub fn light_coat(c: [f32; 3]) -> bool {
    0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2] > 0.3
}

trait Skinned: Material + Clone {
    fn base(&mut self) -> &mut StandardMaterial;
}

impl Skinned for StandardMaterial {
    fn base(&mut self) -> &mut StandardMaterial {
        self
    }
}

impl Skinned for SkinMaterial {
    fn base(&mut self) -> &mut StandardMaterial {
        &mut self.base
    }
}

/// The struck twins of the materials creatures wear, each made the first time
/// one is struck: (original, light, hard, twin).
struct Twins<M: Material>(Vec<(AssetId<M>, bool, bool, Handle<M>)>);

impl<M: Material> Default for Twins<M> {
    fn default() -> Self {
        Twins(Vec::new())
    }
}

impl<M: Skinned> Twins<M> {
    /// Put the twin on, or the original back.
    fn wear(
        &mut self,
        materials: &mut Assets<M>,
        worn: &mut Mut<MeshMaterial3d<M>>,
        own: Option<&mut Option<Handle<M>>>,
        jolt: Jolt,
    ) {
        let now = worn.0.id();
        let is_twin = self.0.iter().any(|t| t.3.id() == now);
        if jolt.pale == 0 {
            // A renderer that writes its materials again does this itself; one
            // that dresses a body once needs it done for it.
            if is_twin && let Some(was) = own.and_then(Option::take) {
                worn.0 = was;
            }
            return;
        }
        if is_twin {
            return;
        }
        let hard = jolt.pale > 1;
        let made = self
            .0
            .iter()
            .find(|t| t.0 == now && t.1 == jolt.light && t.2 == hard)
            .map(|t| t.3.clone());
        let twin = match made {
            Some(t) => t,
            None => {
                let Some(mut look) = materials.get(&worn.0).cloned() else {
                    return;
                };
                struck_look(look.base(), jolt.light, hard);
                let t = materials.add(look);
                self.0.push((now, jolt.light, hard, t.clone()));
                t
            }
        };
        if let Some(own) = own {
            *own = Some(worn.0.clone());
        }
        worn.0 = twin;
    }
}

/// **Every creature that is not a grown bred animal** (those are posed in
/// `bredskin`): after its own renderer has put it where it is this picture,
/// shove it, rock it and change its skin. Only what was written this picture
/// is moved, so nothing is moved twice.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn jolt(
    sim: Res<crate::Sim>,
    stricken: Res<Stricken>,
    pool: Option<Res<Pool>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut skins: ResMut<Assets<SkinMaterial>>,
    mut plain_twins: Local<Twins<StandardMaterial>>,
    mut skin_twins: Local<Twins<SkinMaterial>>,
    mut parts: Query<
        (
            &mut Transform,
            Option<&crate::beast::Limb>,
            Option<&crate::beast::Knuckle>,
            Option<&crate::critters::Bit>,
            Option<&crate::wild::Piece>,
            Option<&crate::wild::EyePiece>,
            Option<&crate::wild::MitePiece>,
            Option<&mut Of>,
            Option<&mut MeshMaterial3d<StandardMaterial>>,
            Option<&mut MeshMaterial3d<SkinMaterial>>,
        ),
        Or<(
            With<crate::beast::Limb>,
            With<crate::beast::Knuckle>,
            With<crate::critters::Bit>,
            With<crate::wild::Piece>,
            With<crate::wild::EyePiece>,
            With<crate::wild::MitePiece>,
            With<Of>,
        )>,
    >,
) {
    if pool.is_none() {
        return;
    }
    let w = &sim.cur;
    let rows = sim::breed::world::drawn_in(w.arena);
    let monster = |slot: usize| (slot < MAX_MONSTERS).then_some(slot);
    for (mut tf, limb, knuckle, bit, piece, eye, mite, mut of, plain, skin) in &mut parts {
        let slot = if let Some(l) = limb {
            monster(l.0)
        } else if let Some(k) = knuckle {
            monster(k.0)
        } else if let Some(b) = bit {
            (b.0 == 0).then_some(CRITTERS_AT + b.1)
        } else if let Some(of) = &of {
            Some(match of.who {
                Who::Monster(i) if i >= MAX_MONSTERS => continue,
                Who::Monster(i) => i,
                Who::Critter(i) => CRITTERS_AT + i,
            })
        } else {
            let kind = piece
                .map(|p| rows.start + p.0)
                .or(eye.map(|e| rows.start + e.0))
                .or(mite.map(|m| usize::from(m.1)));
            kind.and_then(|k| w.bred.slot_of(k)).map(|i| BRED_AT + i)
        };
        let Some(slot) = slot else {
            continue;
        };
        let j = stricken.slot(slot);
        if j.stamp != 0 && tf.is_changed() {
            j.apply(&mut tf);
        }
        // Eyes move with their head and keep their colour.
        if eye.is_some() {
            continue;
        }
        if let Some(mut worn) = plain {
            let own = of.as_mut().map(|of| &mut of.standard);
            plain_twins.wear(&mut standard, &mut worn, own, j);
        }
        if let Some(mut worn) = skin {
            let own = of.as_mut().map(|of| &mut of.skin);
            skin_twins.wear(&mut skins, &mut worn, own, j);
        }
    }
}

/// The bursts that are out. There is none with the switch off.
#[derive(Resource)]
pub struct Pool {
    hoops: [Handle<Mesh>; 4],
    /// A weight's ring, thicker.
    fat: [Handle<Mesh>; 4],
    /// A kill's wide ring, thinner as it runs out.
    wisps: [Handle<Mesh>; 4],
    lines: [[Handle<Mesh>; LINES]; BURSTS],
    /// Shards by shape: diamond, chunk, spark.
    shapes: [Handle<Mesh>; 3],
    sets: [Set; look::hit::ROWS.len()],
    bursts: [Burst; BURSTS],
    next: usize,
    /// The frame of the last blow shown on each creature.
    shown: [u32; SLOTS],
    /// The way it went and how heavy, for the body's own answer.
    blows: [(Vec3, f32, bool, bool, f32); SLOTS],
}

/// A row's materials.
#[derive(Clone, Default)]
struct Set {
    ring: Handle<StandardMaterial>,
    halo: Handle<StandardMaterial>,
    wind: Handle<StandardMaterial>,
    shards: [Handle<StandardMaterial>; 3],
}

#[derive(Component, Clone, Copy)]
enum Part {
    Line(usize, usize),
    /// A further ring: the one that climbs, or a kill's.
    Third(usize),
    Ring(usize),
    Halo(usize),
    Wind(usize, usize),
    Shard(usize, usize),
}

pub struct HitFxPlugin;

impl Plugin for HitFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stricken>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                // **After the step**, so that a blow's burst and its number are
                // in the same picture.
                watch
                    .after(crate::tick_sim)
                    .before(crate::bredskin::place)
                    .before(crate::wild::place),
            )
            // After every renderer has posed its bodies.
            .add_systems(
                PostUpdate,
                jolt.before(bevy::transform::TransformSystem::TransformPropagate),
            )
            // After the camera has settled: it is drawn facing it.
            .add_systems(
                PostUpdate,
                draw.before(bevy::transform::TransformSystem::TransformPropagate)
                    .before(bevy::render::view::VisibilitySystems::VisibilityPropagate),
            );
    }
}

/// A flat colour with hard edges, the same whatever light it is in; its mesh's
/// own vertex colours (the ink) multiply it.
fn flat(colour: [f32; 3], alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::linear_rgba(colour[0], colour[1], colour[2], alpha),
        unlit: true,
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        alpha_mode: if alpha < 1.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        ..default()
    }
}

/// Flat triangles in the `xy` plane, each with a shade of its own.
fn plane(tris: &[([Vec2; 3], f32)]) -> Mesh {
    let mut at = Vec::with_capacity(tris.len() * 3);
    let mut shade = Vec::with_capacity(tris.len() * 3);
    for (t, v) in tris {
        for q in t {
            at.push([q.x, q.y, 0.0]);
            shade.push([*v, *v, *v, 1.0]);
        }
    }
    let up = vec![[0.0f32, 0.0, 1.0]; at.len()];
    let ids = (0..at.len() as u32).collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shade)
    .with_inserted_indices(Indices::U32(ids))
}

/// A long diamond a unit long along `x` and a unit wide, widest a third of the
/// way from its tail, with an ink edge `edge` of its half width, if any.
fn diamond(edge: f32) -> Mesh {
    let rim = [
        Vec2::new(-0.5, 0.0),
        Vec2::new(-0.15, -0.5),
        Vec2::new(0.5, 0.0),
        Vec2::new(-0.15, 0.5),
    ];
    let middle = Vec2::new(-0.08, 0.0);
    let inner = rim.map(|q| middle + (q - middle) * (1.0 - edge));
    let mut tris = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        tris.push(([middle, inner[i], inner[j]], 1.0));
        if edge > 0.0 {
            tris.push(([inner[i], rim[i], rim[j]], 0.04));
            tris.push(([inner[i], rim[j], inner[j]], 0.04));
        }
    }
    plane(&tris)
}

/// A broken stone a unit across, with an ink edge.
fn chunk() -> Mesh {
    let rim = [
        Vec2::new(0.5, 0.06),
        Vec2::new(0.12, 0.5),
        Vec2::new(-0.42, 0.34),
        Vec2::new(-0.5, -0.24),
        Vec2::new(0.16, -0.5),
    ];
    let inner = rim.map(|q| q * 0.74);
    let mut tris = Vec::new();
    for i in 0..rim.len() {
        let j = (i + 1) % rim.len();
        let shade = if i < 2 { 1.0 } else { 0.7 };
        tris.push(([Vec2::ZERO, inner[i], inner[j]], shade));
        tris.push(([inner[i], rim[i], rim[j]], 0.04));
        tris.push(([inner[i], rim[j], inner[j]], 0.04));
    }
    plane(&tris)
}

/// The line's strip: a hot ribbon and a white core over it,
/// each corner's place written every picture.
fn ribbon() -> Mesh {
    // Its places and colours are written every picture it is out.
    let at = vec![[0.0f32; 3]; COLUMNS * 4];
    let shade = vec![[1.0f32; 4]; COLUMNS * 4];
    let up = vec![[0.0f32, 1.0, 0.0]; at.len()];
    let mut ids = Vec::with_capacity((COLUMNS - 1) * 12);
    for i in 0..COLUMNS as u32 - 1 {
        let n = i * 4;
        for a in [n, n + 2] {
            ids.extend([a, a + 1, a + 5, a, a + 5, a + 4]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shade)
    .with_inserted_indices(Indices::U32(ids))
}

/// A ring of radius one, `wide` thick.
fn hoop(wide: f32) -> Mesh {
    const N: usize = 64;
    let mut tris = Vec::with_capacity(N * 2);
    for i in 0..N {
        let at =
            |k: usize, r: f32| Vec2::from_angle(k as f32 / N as f32 * std::f32::consts::TAU) * r;
        let (a, b) = (at(i, 1.0), at(i + 1, 1.0));
        let (c, d) = (at(i, 1.0 - wide), at(i + 1, 1.0 - wide));
        tris.push(([c, a, b], 1.0));
        tris.push(([c, b, d], 1.0));
    }
    plane(&tris)
}

fn spawn(
    mut commands: Commands,
    trial: Res<crate::hits::Trial>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !trial.0.body() {
        return;
    }
    let shapes = [
        meshes.add(diamond(0.3)),
        meshes.add(chunk()),
        meshes.add(diamond(0.0)),
    ];
    let wind_mesh = shapes[2].clone();
    // A ring thins as it opens: one mesh for each thickness.
    let hoops = [0.072, 0.05, 0.032, 0.02].map(|w| meshes.add(hoop(w)));
    let fat = [0.3, 0.23, 0.15, 0.08].map(|w| meshes.add(hoop(w)));
    let wisps = [0.02, 0.013, 0.008, 0.004].map(|w| meshes.add(hoop(w)));
    let thick = hoops[0].clone();
    let thin = hoops[3].clone();
    let white = materials.add(flat([1.0; 3], 1.0));
    let lines: [[Handle<Mesh>; LINES]; BURSTS] =
        std::array::from_fn(|_| std::array::from_fn(|_| meshes.add(ribbon())));
    let sets: [Set; look::hit::ROWS.len()] = std::array::from_fn(|i| {
        let row = &look::hit::ROWS[i];
        Set {
            ring: materials.add(flat(row.ring, 1.0)),
            halo: materials.add(flat(row.halo, 0.45)),
            wind: materials.add(flat(row.wind_colour, 0.9)),
            shards: row.shards.map(|c| materials.add(flat(c, 1.0))),
        }
    });
    for (b, strips) in lines.iter().enumerate() {
        let set = &sets[0];
        let parts = [
            (Part::Ring(b), thick.clone(), set.ring.clone()),
            (Part::Halo(b), thin.clone(), set.halo.clone()),
            (Part::Third(b), thin.clone(), set.ring.clone()),
        ]
        .into_iter()
        .chain((0..LINES).map(|k| (Part::Line(b, k), strips[k].clone(), white.clone())))
        .chain(
            (0..look::hit::WIND).map(|k| (Part::Wind(b, k), wind_mesh.clone(), set.wind.clone())),
        )
        .chain((0..look::hit::SHARDS).map(|k| {
            (
                Part::Shard(b, k),
                shapes[0].clone(),
                set.shards[k % 3].clone(),
            )
        }));
        for (part, mesh, material) in parts {
            commands.spawn((
                part,
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::Hidden,
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
            ));
        }
    }
    commands.insert_resource(Pool {
        hoops,
        fat,
        wisps,
        lines,
        shapes,
        sets,
        bursts: [Burst::default(); BURSTS],
        next: 0,
        shown: [0; SLOTS],
        blows: [(Vec3::X, 0.0, false, false, 1.0); SLOTS],
    });
}

/// How heavy a blow is, 0 to 1: the sound's own weight of the move, and for
/// what nobody threw, its share of the hardest.
fn weight(w: &sim::World, blow: &view::hits::Blow) -> f32 {
    blow.by
        .and_then(|by| {
            let p = w.players.get(by.seat as usize)?;
            Some(sound::cue::blow(p.class, by.kind).0)
        })
        .unwrap_or(blow.share)
        .clamp(0.1, 1.0)
}

/// Start a burst for each blow not yet shown, and tell the struck bodies what
/// to do.
fn watch(
    sim: Res<crate::Sim>,
    coach: Res<crate::tutorial::Coach>,
    pool: Option<ResMut<Pool>>,
    mut stricken: ResMut<Stricken>,
) {
    let Some(mut pool) = pool else {
        return;
    };
    let w = &sim.cur;
    let now = w.frame;
    *stricken = Stricken::default();
    for slot in 0..SLOTS {
        // A new fight counts its frames from the start again.
        if pool.shown[slot] > now {
            pool.shown[slot] = 0;
        }
        if let Some(blow) = coach.hits.struck(slot) {
            let born = now.saturating_sub(blow.ago);
            if blow.ago < 4 && born > pool.shown[slot] {
                pool.shown[slot] = born;
                let heavy = weight(w, &blow).max(if blow.killed { 0.8 } else { 0.0 });
                let row = look::hit::row_of(blow.by.and_then(|by| {
                    let p = w.players.get(by.seat as usize)?;
                    let bare = p.kit.is_novice() && p.kit.weapon().is_none();
                    Some((p.class, by.kind, bare))
                }));
                if let Some(place) = view::hits::place(w, slot, blow.by) {
                    let dir = Vec3::from(place.dir);
                    let next = pool.next;
                    // A tick nobody is named for takes its colour from what lies
                    // under it.
                    let row = if blow.by.is_none() && place.ground {
                        under(w, Vec3::from(place.at))
                    } else {
                        row
                    };
                    let level = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
                    // **A swing's is drawn into the body** from where it met: the
                    // near flank is right behind the fighter, seen from behind.
                    let met = Vec3::from(place.at);
                    pool.bursts[next] = Burst {
                        at: met.lerp(Vec3::from(place.into), INTO),
                        swung: blow
                            .by
                            .filter(|by| by.effect.is_none() && !place.ground)
                            .map(|by| usize::from(by.seat)),
                        dir,
                        size: place.size.clamp(0.5, 2.2),
                        weight: heavy,
                        born,
                        row,
                        killed: blow.killed,
                        foot: body_of(w, slot).map_or(Vec3::from(place.at), |b| b.0),
                        // With nobody named there is no blade to draw a line along.
                        ground: blow.by.is_none(),
                        live: true,
                        keys: trails(blow.by),
                        path: [Vec3::ZERO; view::trail::TRAIL],
                        points: 0,
                    };
                    pool.next = (next + 1) % BURSTS;
                    let push = look::hit::ROWS[row].push;
                    pool.blows[slot] = (level, heavy, blow.by.is_none(), blow.killed, push);
                }
            }
        }
        // The body's own answer.
        if pool.shown[slot] == 0 {
            continue;
        }
        let ago = now.saturating_sub(pool.shown[slot]) as f32 + sim.clock.alpha();
        let (dir, heavy, ground, killed, push) = pool.blows[slot];
        // A kill's shove stays with the body as it falls: it never snaps back.
        let falling = killed && dead(w, slot);
        if ago >= ROCK && !falling {
            continue;
        }
        let Some((about, light)) = body_of(w, slot) else {
            continue;
        };
        // It starts on the frame of the hit: fast out, slow back.
        let gone = if ago < OUT {
            (ago + 1.0) / (OUT + 1.0)
        } else {
            let back = (1.0 - (ago - OUT) / (ROCK - OUT)).max(0.0);
            back * back
        };
        // Twice as far for a kill, running straight out and held.
        let pushed = if falling {
            2.0 * ((ago + 1.0) / 5.0).min(1.0)
        } else {
            gone
        };
        let axis = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        stricken.slots[slot] = Jolt {
            pale: if ground || ago >= 3.0 + 3.0 * heavy + if killed { KILL_PALE } else { 0.0 } {
                0
            } else if heavy >= 0.45 {
                2
            } else {
                1
            },
            light,
            rock: Quat::from_axis_angle(axis, (ROCKS[0] + ROCKS[1] * heavy) * gone),
            shove: dir * (SHOVE[0] + SHOVE[1] * heavy) * pushed * push,
            about,
            stamp: ((now as f32 + sim.clock.alpha()) * 64.0) as u32 | 1,
        };
    }
}

/// The row of the ground thing nearest a point.
fn under(w: &sim::World, at: Vec3) -> usize {
    use sim::effects::EffectKind as K;
    let off = |p: sim::V3| {
        let (x, z) = (
            p.x.to_f32_for_render() - at.x,
            p.z.to_f32_for_render() - at.z,
        );
        x * x + z * z
    };
    w.effects
        .iter()
        .flatten()
        .filter_map(|e| {
            let row = match e.kind {
                K::FirePillar | K::FireTornado | K::FireRing | K::Fountain | K::JudgementField => {
                    look::hit::FIRE
                }
                K::BlackSpike | K::Pool => look::hit::BLOOD,
                K::Quake | K::Rough => 3,
                _ => return None,
            };
            Some((off(e.pos), row))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(0, |(_, row)| row)
}

/// Is the creature in a bar's slot dead and still lying there?
fn dead(w: &sim::World, slot: usize) -> bool {
    if slot >= BRED_AT {
        w.bred
            .live
            .get(slot - BRED_AT)
            .is_some_and(|l| l.here() && !l.alive())
    } else if slot >= CRITTERS_AT {
        let c = &w.critters[slot - CRITTERS_AT];
        c.present() && !c.alive()
    } else {
        w.monsters
            .get(slot)
            .and_then(Option::as_ref)
            .is_some_and(|m| !m.alive())
    }
}

/// Where the creature in a bar's slot stands, and whether its coat is light.
fn body_of(w: &sim::World, slot: usize) -> Option<(Vec3, bool)> {
    let at = |p: sim::V3| {
        Vec3::new(
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        )
    };
    if slot >= BRED_AT {
        let l = w.bred.live.get(slot - BRED_AT)?;
        let coat = look::brood::coats().get(l.kind as usize)?.flank;
        Some((at(l.pos()), light_coat(coat)))
    } else if slot >= CRITTERS_AT {
        let c = &w.critters[slot - CRITTERS_AT];
        let hide = crate::species::look(w.critters.species)
            .critters
            .get(c.kind as usize)
            .map(|p| p.body.rgb);
        Some((at(c.pos), hide.is_some_and(light_coat)))
    } else {
        let m = w.monsters.get(slot)?.as_ref()?;
        let coat = crate::species::look(m.species).armour.rgb;
        Some((at(m.pos), light_coat(coat)))
    }
}

/// A number from 0 to 1 for shard `k` of a blow, the same every time.
fn hash(seed: u32, k: usize) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ (k as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// The frame a burst is drawn in: facing the eye, in front of what it struck.
struct View {
    eye: Vec3,
    to_eye: Vec3,
    right: Vec3,
    up: Vec3,
    /// Which side of the screen the blow went.
    side: f32,
}

impl View {
    /// A direction on the screen, `turn` radians up from the side the blow
    /// went.
    fn ray(&self, turn: f32) -> Vec3 {
        self.right * (self.side * turn.cos()) + self.up * turn.sin()
    }

    /// Lay a part along `x`, `long` by `wide`, `lift` layers nearer the eye.
    fn lay(&self, tf: &mut Transform, x: Vec3, centre: Vec3, long: f32, wide: f32, lift: f32) {
        let y = self.to_eye.cross(x).normalize_or(self.up);
        tf.translation = centre + self.to_eye * (0.01 * lift);
        tf.rotation = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        tf.scale = Vec3::new(long, wide, 1.0);
    }

    /// Write a ribbon along `here` (0 to 1), from share `from` to share `to`,
    /// `wide` at its middle and pointed at both ends: a hot line `core` wide
    /// of it over `hot`.
    /// With `joints`, `here` is that many straight pieces: a column is put on
    /// every corner, so that each is sharp, and it keeps its width.
    #[allow(clippy::too_many_arguments)]
    fn ribbon(
        &self,
        mesh: &mut Mesh,
        here: impl Fn(f32) -> Vec3,
        from: f32,
        to: f32,
        wide: f32,
        white: [f32; 3],
        hot: [f32; 3],
        joints: usize,
    ) {
        use bevy::render::mesh::VertexAttributeValues::{Float32x3, Float32x4};
        if let Some(Float32x4(cs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
            for (i, c) in cs.iter_mut().enumerate() {
                let rgb = if i % 4 < 2 { hot } else { white };
                *c = [rgb[0], rgb[1], rgb[2], 1.0];
            }
        }
        let Some(Float32x3(ps)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else {
            return;
        };
        for i in 0..COLUMNS {
            let f = i as f32 / (COLUMNS - 1) as f32;
            let mut share = from + (to - from).max(0.0) * f;
            let mut step = 0.03;
            if joints > 0 {
                let x = share * joints as f32;
                if (x - x.round()).abs() <= 0.5 * joints as f32 / (COLUMNS - 1) as f32 {
                    share = x.round() / joints as f32;
                }
                step = 0.004;
            }
            let p = here(share);
            let along = here(share + step) - here(share - step);
            let towards = (self.eye - p).normalize_or(self.to_eye);
            let across = along.cross(towards).normalize_or(self.up);
            let w = wide
                * if joints > 0 {
                    1.0 - 0.85 * (2.0 * f - 1.0).abs().powi(4)
                } else {
                    (std::f32::consts::PI * (0.02 + 0.96 * f)).sin()
                };
            ps[i * 4] = (p + across * w * 0.5).to_array();
            ps[i * 4 + 1] = (p - across * w * 0.5).to_array();
            let core = p + towards * 0.03;
            ps[i * 4 + 2] = (core + across * w * 0.27).to_array();
            ps[i * 4 + 3] = (core - across * w * 0.27).to_array();
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn draw(
    sim: Res<crate::Sim>,
    pool: Option<ResMut<Pool>>,
    slots: Res<crate::swing::Slots>,
    mut meshes: ResMut<Assets<Mesh>>,
    camera: Query<&Transform, (With<crate::MainCamera>, Without<Part>)>,
    mut parts: Query<(
        &Part,
        &mut Transform,
        &mut Visibility,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    use look::hit::{Lines, Rings, Shard};
    let (Some(mut pool), Ok(eye)) = (pool, camera.single()) else {
        return;
    };
    let now = sim.cur.frame;
    let alpha = sim.clock.alpha();
    for b in &mut pool.bursts {
        b.live &= now >= b.born && (now - b.born) as f32 <= LIFE;
        if !b.live || (now - b.born) as f32 > FOLLOWS {
            continue;
        }
        // **The path the blade really took**, copied from its trail while it
        // goes on: the part of it that struck and followed through.
        let Some(path) = b.keys.iter().find_map(|&k| slots.path_of(k)) else {
            continue;
        };
        let mut points = 0;
        for s in path.samples().iter().filter(|s| s.glow > 0.05) {
            b.path[points] = Vec3::from(s.outer);
            points += 1;
        }
        b.points = points;
    }
    for (part, mut tf, mut seen, mut mesh, mut material) in &mut parts {
        let n = match *part {
            Part::Line(n, _)
            | Part::Ring(n)
            | Part::Halo(n)
            | Part::Third(n)
            | Part::Wind(n, _)
            | Part::Shard(n, _) => n,
        };
        let b = pool.bursts[n];
        let row = &look::hit::ROWS[b.row];
        let set = &pool.sets[b.row];
        let w = b.weight;
        // A light blow's is over sooner, so that quick ones do not pile up.
        let real = now.saturating_sub(b.born) as f32 + alpha;
        let age = real / (0.65 + 0.35 * w);
        let by = |pair: [f32; 2]| pair[0] + (pair[1] - pair[0]) * w;
        let mut count = (row.count[0] as f32 + (row.count[1] - row.count[0]) as f32 * w) as usize;
        if b.killed {
            count = (count * 2).min(look::hit::SHARDS);
        }
        // A later tick of a fire: one small ring and a few shards going up.
        if b.ground {
            count = 3;
        }
        let strong = if b.killed { 1.5 } else { 1.0 };
        let rings = row.hoop.is_some() && row.rings != Rings::None;
        let lines = match row.lines {
            Lines::Path | Lines::Through => 1,
            Lines::Cross => 2,
            Lines::Forks => 3,
            Lines::Star | Lines::None => 0,
        };
        let shown = b.live
            && match *part {
                // Lightning is told by its frames, however light the blow.
                Part::Line(_, k) => {
                    let age = if row.lines == Lines::Forks { real } else { age };
                    !b.ground && k < lines && age < row.streak_frames
                }
                Part::Ring(_) => rings && age < row.ring_frames,
                Part::Halo(_) => {
                    !b.ground && rings && row.rings != Rings::Travel && age < row.ring_frames * 0.8
                }
                Part::Third(_) => {
                    !b.ground
                        && rings
                        && (b.killed || row.rings == Rings::Ground)
                        && age < row.ring_frames
                }
                Part::Wind(_, k) => !b.ground && k < row.wind && age < row.streak_frames,
                Part::Shard(_, k) => k < count && age < by(row.shard_frames),
            };
        let want = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
        if !shown {
            continue;
        }
        // Dressed for its row.
        let wear = match *part {
            Part::Line(..) => None,
            Part::Ring(_) | Part::Third(_) => Some(&set.ring),
            Part::Halo(_) => Some(&set.halo),
            Part::Wind(..) => Some(&set.wind),
            Part::Shard(_, k) => Some(&set.shards[k % 3]),
        };
        if let Some(wear) = wear
            && material.0 != *wear
        {
            material.0 = wear.clone();
        }
        let to_eye = (eye.translation - b.at).normalize_or(Vec3::Y);
        let right = eye.up().as_vec3().cross(to_eye).normalize_or(Vec3::X);
        let v = View {
            eye: eye.translation,
            to_eye,
            right,
            up: to_eye.cross(right),
            side: if right.dot(b.dir) < -0.05 { -1.0 } else { 1.0 },
        };
        // Everything is measured against the body, a light blow's smaller.
        let s = b.size * by(row.reach) * if b.ground { 0.5 } else { 1.0 };
        // Raised if the striker's head is in front of it.
        let raise = b
            .swung
            .and_then(|seat| sim.cur.players.get(seat))
            .map_or(0.0, |p| {
                let head = Vec3::new(
                    p.pos.x.to_f32_for_render(),
                    p.pos.y.to_f32_for_render() + HEAD,
                    p.pos.z.to_f32_for_render(),
                );
                let to_head = head - eye.translation;
                let along = to_head.dot(-to_eye);
                let off = (to_head + to_eye * along).length();
                RAISE * (1.0 - off / COVERS).clamp(0.0, 1.0).sqrt()
            });
        let at = b.at + Vec3::Y * raise + to_eye * (b.size * 0.7 + 0.2);
        // Where a point's line runs: through where it met, near level.
        let through = v.ray(0.22);
        match *part {
            Part::Line(n, k) => {
                // It streaks on over three frames the way it went, and then
                // fades from its tail.
                let head = ((age + 2.0) / 3.0).min(1.0);
                let age = if row.lines == Lines::Forks { real } else { age };
                let gone = ((age - 3.0) / (row.streak_frames - 3.0)).clamp(0.0, 1.0);
                let wide = s * row.thick;
                let Some(mesh) = meshes.get_mut(&pool.lines[n][k]) else {
                    continue;
                };
                *tf = Transform::IDENTITY;
                match row.lines {
                    Lines::Through => {
                        // About the body's length out each side, and moving.
                        let long = b.size * 1.5 * strong;
                        let slide = through * b.size * 0.8 * (age / row.streak_frames);
                        let here = |share: f32| at + through * long * (share * 2.0 - 1.0) + slide;
                        v.ribbon(mesh, here, gone, head, wide * 0.8, row.streak, row.core, 0);
                    }
                    Lines::Forks => {
                        // **It dances**: a new zigzag every few frames.
                        let seed =
                            b.born.wrapping_mul(17) ^ ((real / DANCE) as u32) << 3 ^ k as u32;
                        let from = [
                            at + v.up * s * 3.2 + v.right * s * 0.4,
                            at + v.ray(0.1) * s * 2.2,
                            at + v.ray(2.6) * s * 1.6,
                        ][k];
                        // Its free end jumps with each new path.
                        let jump = |i: usize| (hash(seed, i + 20 + k) - 0.5) * s * 1.6;
                        let from = from + v.right * jump(0) + v.up * jump(7);
                        let across = (at - from).cross(to_eye).normalize_or(v.right);
                        let joint = |i: usize| {
                            let f = i as f32 / 6.0;
                            let kick = if i == 0 || i == 6 {
                                0.0
                            } else {
                                // To one side and then the other: corners, not
                                // curves.
                                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                                side * (0.2 + 0.45 * hash(seed, i)) * s
                            };
                            from.lerp(at, f) + across * kick
                        };
                        let here = |share: f32| {
                            let x = share.clamp(0.0, 1.0) * 6.0;
                            let i = (x as usize).min(5);
                            joint(i).lerp(joint(i + 1), x - i as f32)
                        };
                        let thin = wide * [0.7, 0.45, 0.35][k] * (1.0 - 0.6 * gone);
                        v.ribbon(mesh, here, 0.0, 1.0, thin, row.streak, row.core, 6);
                    }
                    _ => {
                        // As long as the inner ring is wide.
                        let long = 2.0 * s * row.hoop.map_or(1.0, |h| h[0]) * strong;
                        // A blow with no drawn blade: a curved cut through
                        // where it met, in the picture's plane. The second of
                        // two crosses the first.
                        let x = v.ray(row.tilt + k as f32 * 1.7);
                        let y = to_eye.cross(x).normalize_or(v.up);
                        let arc: [Vec3; 7] = std::array::from_fn(|i| {
                            let t = i as f32 / 6.0 - 0.5;
                            b.at + x * t * long - y * v.side * (0.25 - t * t) * s
                        });
                        let path: &[Vec3] = if k == 0 && b.points >= 3 {
                            &b.path[..b.points]
                        } else {
                            &arc
                        };
                        let whole: f32 = path.windows(2).map(|p| p[0].distance(p[1])).sum();
                        let point = |along: f32| {
                            let mut left = along.clamp(0.0, whole);
                            for p in path.windows(2) {
                                let d = p[0].distance(p[1]);
                                if left <= d {
                                    return p[0].lerp(p[1], left / d.max(1e-4));
                                }
                                left -= d;
                            }
                            path[path.len() - 1]
                        };
                        // **The blade's own path, through where it met**: the
                        // stretch of it nearest there, moved on to the meeting
                        // point. Where the path is short, it runs on straight
                        // from its ends.
                        let near = (0..=24)
                            .map(|i| i as f32 / 24.0 * whole)
                            .min_by(|a, c| {
                                point(*a)
                                    .distance_squared(b.at)
                                    .total_cmp(&point(*c).distance_squared(b.at))
                            })
                            .unwrap_or(0.0);
                        let moved = at - point(near);
                        let here = |share: f32| {
                            let along = near + (share - 0.5) * long;
                            let run = (point(whole) - point(whole - 0.2)).normalize_or(x);
                            let lead = (point(0.2) - point(0.0)).normalize_or(x);
                            let beyond = run * (along - whole).max(0.0) + lead * along.min(0.0);
                            point(along) + beyond + moved
                        };
                        v.ribbon(mesh, here, gone, head, wide, row.streak, row.core, 0);
                    }
                }
            }
            Part::Ring(_) | Part::Halo(_) | Part::Third(_) => {
                // **Never still** (the owner).
                let t = age / row.ring_frames;
                let out = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
                let [r, over] = row.hoop.unwrap_or_default();
                let thick = matches!(part, Part::Ring(_));
                // It ends about the body's size: the faint one a little past
                // the thick.
                let mut size = if thick {
                    s * r * (0.45 + 0.55 * out)
                } else {
                    s * r * (0.7 + 0.3 * over * out)
                };
                if matches!(part, Part::Third(_)) && row.rings != Rings::Ground {
                    // It never stands: out fast and then on, thinning to
                    // nothing.
                    size = s * r * over * (0.9 + 0.7 * out + 0.9 * t);
                }
                let lift = if thick { 1.0 } else { 0.0 };
                let third = matches!(part, Part::Third(_)) && row.rings != Rings::Ground;
                if thick || third {
                    let steps = if third {
                        &pool.wisps
                    } else if matches!(row.rings, Rings::Squashed | Rings::Travel | Rings::Ground) {
                        &pool.fat
                    } else {
                        &pool.hoops
                    };
                    let step = &steps[((t * 4.0) as usize).min(3)];
                    if mesh.0 != *step {
                        mesh.0 = step.clone();
                    }
                }
                match row.rings {
                    // Square to the blow, seen a little from the side: narrow
                    // along its line.
                    Rings::Open => {
                        v.lay(&mut tf, v.ray(row.tilt), at, size * 0.78, size, lift);
                    }
                    // Out from the struck point, fast.
                    Rings::Squashed => {
                        let size = if third {
                            size
                        } else {
                            s * r
                                * if thick {
                                    0.2 + 0.85 * out
                                } else {
                                    0.35 + 1.0 * out
                                }
                        };
                        v.lay(&mut tf, v.right, at, size * 1.15, size * 0.8, lift);
                    }
                    Rings::Travel => {
                        let along = at + through * b.size * (-0.6 + 2.4 * t);
                        let small = s * 0.95 * (1.0 - 0.3 * t);
                        v.lay(&mut tf, through, along, small * 0.45, small, 3.0);
                    }
                    Rings::Ground => {
                        // Flat on the floor; the further one climbs with what
                        // goes up.
                        let (high, wide) = match part {
                            Part::Third(_) => (b.size * 1.7 * out, b.size * (0.9 - 0.4 * out)),
                            Part::Halo(_) => (0.04, b.size * (0.8 + 1.1 * out)),
                            _ => (0.06, b.size * (0.6 + 0.8 * out)),
                        };
                        let wide = if b.ground { wide * 0.45 } else { wide };
                        tf.translation = b.foot + Vec3::Y * high;
                        tf.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                        tf.scale = Vec3::new(wide * strong, wide * strong, 1.0);
                    }
                    Rings::Gather => {
                        // In on the struck part first, then both burst out.
                        const IN: f32 = 3.0;
                        let size = if age < IN {
                            let k = age / IN;
                            if thick {
                                s * r * (0.5 - 0.15 * k)
                            } else {
                                s * r * over * (1.5 - 1.1 * k)
                            }
                        } else {
                            let t = (age - IN) / (row.ring_frames - IN);
                            let out = 1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t);
                            s * r
                                * if thick {
                                    0.35 + 0.95 * out
                                } else {
                                    0.4 + 1.3 * out
                                }
                        };
                        v.lay(&mut tf, v.ray(row.tilt), at, size * 0.78, size, lift);
                    }
                    Rings::None => {}
                }
            }
            Part::Wind(_, k) => {
                let head = ((age + 1.0) / 4.0).min(1.0);
                let tail = ((age - 2.0) / (row.streak_frames - 2.0)).clamp(0.0, 0.98);
                if row.lines == Lines::Star {
                    // A flat star bursting out all round, wider than tall.
                    let turn = (k as f32 + 0.5) / row.wind as f32 * std::f32::consts::TAU;
                    let way = (v.right * turn.cos() + v.up * turn.sin() * 0.65).normalize();
                    let from = s * (0.3 + 1.0 * head);
                    let long = s * (0.95 - 0.8 * tail) * if k % 2 == 0 { 1.0 } else { 0.7 };
                    let centre = at + way * (from + long * 0.5);
                    v.lay(&mut tf, way, centre, long, s * 0.16 * (1.0 - tail), 4.0);
                    continue;
                }
                // Thin lines of wind among the shards, the way the blow went:
                // longer the harder it was, streaking out and fading from the
                // tail.
                let turn = [0.36, -0.5, 0.52, -0.66][k % 4];
                let way = v.ray(turn * 0.7);
                let long = b.size.max(0.9) * (0.6 + 1.3 * w) * [1.0, 0.8, 0.65, 0.5][k % 4];
                let from = b.size.max(0.9) * [0.8, 1.25, 0.95, 1.1][k % 4];
                let start = from + long * tail;
                let shown = long * (head - tail).max(0.02);
                let centre = at + v.ray(turn) * from + way * (start - from + shown * 0.5);
                v.lay(&mut tf, way, centre, shown, s * 0.055, 2.0);
            }
            Part::Shard(_, k) => {
                let shape = &pool.shapes[match row.shape {
                    Shard::Diamond => 0,
                    Shard::Chunk => 1,
                    Shard::Spark => 2,
                }];
                if mesh.0 != *shape {
                    mesh.0 = shape.clone();
                }
                let mut seed = b.born.wrapping_mul(31) ^ n as u32;
                if row.shape == Shard::Spark {
                    seed ^= ((real / DANCE) as u32) << 8;
                }
                let (u, x, q) = (hash(seed, k), hash(seed, k + 57), hash(seed, k + 131));
                let far = (k as f32 + x) / row.count[1] as f32;
                let gone = 1.0 - (-(age + 1.0) / 6.0).exp();
                let body = b.size.max(0.9);
                let mut fall = v.up * (-0.0016 * age * age * s);
                let mut from = at;
                let mut out = body * (0.25 + (0.3 + 1.7 * far) * (0.5 + 0.8 * gone));
                // Which way each goes, on the screen.
                let turn = if b.ground || row.rings == Rings::Ground {
                    std::f32::consts::FRAC_PI_2 + (u - 0.5) * row.fan
                } else {
                    (u - 0.5) * row.fan + row.drift
                };
                let mut way = v.ray(turn);
                match row.lines {
                    // Along the blow, short, and they drop: every third is
                    // dust, which is broad and goes no distance.
                    Lines::Star => {
                        out = body * (0.3 + 1.3 * far) * (0.5 + 0.8 * gone);
                        fall *= 3.0;
                        if k % 3 == 2 {
                            out *= 0.6;
                            fall = -v.up * body * 0.35;
                        }
                    }
                    // Out of the far end of the line.
                    Lines::Through if !b.ground => {
                        way = v.ray(0.22 + turn);
                        from = at + through * body * 0.6;
                    }
                    // Short and hard, all round.
                    Lines::Forks => {
                        let round = u * std::f32::consts::TAU;
                        way = v.right * round.cos() + v.up * round.sin();
                        out = body * (0.4 + far);
                        fall = Vec3::ZERO;
                    }
                    Lines::None if !b.ground => {
                        from = b.foot + to_eye * (b.size * 0.7 + 0.2) + v.right * (x - 0.5) * body;
                        out = body * (0.2 + 1.9 * far) * (0.4 + 0.9 * gone);
                    }
                    _ => {}
                }
                let long = s
                    * row.shard
                    * (1.3 - 0.95 * far)
                    * (0.7 + 0.6 * q)
                    * (1.0 - (age / by(row.shard_frames)).powi(3)).max(0.1);
                let long = if row.shape == Shard::Chunk && k % 3 == 2 {
                    long * 1.9
                } else {
                    long
                };
                let lie = if row.shape == Shard::Chunk {
                    v.ray(q * std::f32::consts::TAU + age * 0.2)
                } else {
                    (way + v.up * (q - 0.5) * 0.2).normalize_or(way)
                };
                v.lay(
                    &mut tf,
                    lie,
                    from + way * out + fall,
                    long,
                    long * row.slim,
                    5.0 + k as f32 * 0.05,
                );
            }
        }
    }
}

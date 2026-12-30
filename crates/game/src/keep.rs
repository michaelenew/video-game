//! Drawing what you carry: eggs and trophies on the floor, each seat's
//! morph at heel, and a few lines saying what you hold and what your morph
//! just became (`sim::keep`).
//!
//! **Nothing here decides anything.** Where an egg lies, what a morph is
//! and where it stands are the snapshot's; this puts a mesh on each. The
//! morph's body is the builder's own (`sim::breed::build`) -- the same
//! boxes its sheets are drawn from -- posed by its gait when it walks.
//!
//! **Obviously something to pick up.** An egg is big, hot pink and
//! glowing -- every egg, a colour nothing else in the valley is -- it bobs
//! and turns, and a pink column of light stands over it that can be seen
//! across a range; a trophy is the same, smaller, in gold. Nothing else in
//! the valley moves like that.
//!
//! **An unformed morph is a blob**: pink, glossy, floating at shoulder
//! height with two big eyes, a mouth and nothing else -- it is not
//! anything yet. Fed an egg, it melts into that creature's young: the blob
//! shrinks away as the body grows in where it hung. The body is still
//! there underneath, walking (the snapshot's heel), so it melts into a
//! creature already in step.
//!
//! **Moving, the blob leaves a trail of puffs** off its tail, like a
//! cartoon's propulsion: each a quarter of its size, a little lumpy, left
//! where it was made and shrinking to nothing in a second. A creature
//! leaves none -- once fed, it moves as that creature does.
//!
//! **With `--dev`**, a second window beside the bag lists every item in
//! the game under a search box; "Add" puts one in the bag (`Travel::grant`).
//!
//! **The bag** (B) is an egui window of what you carry: click an item, then
//! "Feed to morph". Feeding is a trip on the wire (`Travel::feed`), so it
//! lands on the same frame on both machines.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use look::beacon;
use sim::breed::build::{self, Body};
use sim::breed::morph::{self, Line, Morph};
use sim::breed::{locomotion, posture};
use sim::keep::{Item, LOOSE, Refusal};
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;

use crate::species::Paint;

/// What an egg looks like, whoever laid it: a colour nothing else in the
/// valley is, so it reads as something to pick up from across a range.
const EGG_SHELL: Paint = Paint {
    rgb: [1.0, 0.32, 0.72],
    glow: [0.0; 3],
    roughness: 0.35,
};

/// The most parts a built body has.
const PARTS: usize = sim::beast::MAX_PARTS;

/// One part of a seat's morph.
#[derive(Component)]
pub struct MorphPart(pub usize, pub usize);
/// The rim of a box of the world's morph (`Kit::rim`).
#[derive(Component)]
pub struct MorphRim(pub usize, pub usize);

/// What lies in a slot on the floor, and its column of light.
#[derive(Component)]
pub struct LooseItem(pub usize);

#[derive(Component)]
pub struct LooseBeam(pub usize);

/// One piece of a seat's blob (`BLOB` names them).
#[derive(Component)]
pub struct BlobPiece(pub usize, pub usize);

/// The blob's pieces: where each sits on the body, in the body's frame
/// (`+z` forward, a unit body), how big it is, and what it is drawn in --
/// 0 the body's pink, 1 white, 2 black, 3 the mouth, 4 a blush.
///
/// **Cute, not a blobfish** (2026-10-19). What read as a blobfish was a
/// squat body tipped nose-down, its face slid to the bottom. So it is a
/// little taller than wide and upright, its face high on it: big eyes
/// close together, big pupils each with a highlight, a small smile, pink
/// cheeks, short nubs for arms, and a tail tapering behind it that the
/// puffs come off.
const BLOB: [([f32; 3], [f32; 3], usize); 15] = [
    ([0.0, 0.0, 0.0], [0.92, 1.0, 0.9], 0),
    // The tail, tapering back and a little down.
    ([0.0, -0.1, -0.4], [0.52, 0.48, 0.56], 0),
    ([0.0, -0.18, -0.66], [0.28, 0.26, 0.34], 0),
    // Eyes, pupils, and a highlight in each.
    ([-0.17, 0.1, 0.36], [0.3, 0.36, 0.2], 1),
    ([0.17, 0.1, 0.36], [0.3, 0.36, 0.2], 1),
    ([-0.16, 0.08, 0.44], [0.2, 0.25, 0.1], 2),
    ([0.16, 0.08, 0.44], [0.2, 0.25, 0.1], 2),
    ([-0.2, 0.14, 0.5], [0.07, 0.08, 0.04], 1),
    ([0.12, 0.14, 0.5], [0.07, 0.08, 0.04], 1),
    // A small smile.
    ([0.0, -0.12, 0.45], [0.1, 0.05, 0.04], 3),
    // Cheeks.
    ([-0.31, -0.06, 0.33], [0.13, 0.08, 0.06], 4),
    ([0.31, -0.06, 0.33], [0.13, 0.08, 0.06], 4),
    // Nubs.
    ([-0.44, -0.04, 0.02], [0.18, 0.16, 0.18], 0),
    ([0.44, -0.04, 0.02], [0.18, 0.16, 0.18], 0),
    // Where the puffs leave from: the tail's tip, never drawn.
    ([0.0, -0.22, -0.84], [0.0, 0.0, 0.0], 0),
];

/// The tail's tip, in `BLOB`.
const TAIL_TIP: usize = 14;

/// The puffs a moving blob leaves (2026-10-19, the owner's spec): off its
/// tail, a quarter of its size, a little irregular, fixed where they were
/// left, shrinking evenly to nothing in a second. The renderer's own: a
/// puff decides nothing.
const PUFF_LIFE: f32 = 1.0;
const PUFF_SHARE: f32 = 0.25;
/// One every this many seconds while it moves faster than `PUFF_SPEED`
/// (m/s); a jump further than `PUFF_JUMP` (m) in a frame is a catch-up,
/// not a flight, and leaves nothing between.
const PUFF_EVERY: f32 = 0.06;
const PUFF_SPEED: f32 = 0.4;
const PUFF_JUMP: f32 = 3.0;
/// As many as a second of them, a seat.
const PUFFS: usize = 20;
/// Differently lumpy puff meshes.
const PUFF_SHAPES: usize = 4;

#[derive(Clone, Copy)]
struct Puff {
    at: Vec3,
    born: f32,
    /// Its size at birth, a scale a side, and a turn: the irregularity.
    scale: Vec3,
    turn: Quat,
}

/// The puffs, a seat's ring of them, and where each tail was last frame.
#[derive(Resource, Default)]
pub struct Puffs {
    ring: [[Option<Puff>; PUFFS]; MAX_PLAYERS],
    next: [usize; MAX_PLAYERS],
    last: [Option<(Vec3, f32)>; MAX_PLAYERS],
    left_at: [f32; MAX_PLAYERS],
    origin: Option<Vec3>,
    dice: u32,
}

impl Puffs {
    /// Nought to one, cheaply: the irregularity needs no more.
    fn roll(&mut self) -> f32 {
        self.dice = self
            .dice
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.dice >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// One puff on screen: a seat's, a slot in its ring.
#[derive(Component)]
pub struct PuffPiece(pub usize, pub usize);

/// A ball pushed in and out by a few bumps: a puff, `k` of them.
fn lumpy(k: usize) -> Mesh {
    let mut mesh = Sphere::new(0.5).mesh().ico(2).unwrap();
    let f = k as f32 * 1.91 + 0.37;
    if let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(ps)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in ps.iter_mut() {
            let v = Vec3::from(*p);
            let d = v.normalize_or_zero();
            let bump =
                (d.x * 3.1 + f).sin() * (d.y * 2.7 + f * 1.3).sin() + 0.6 * (d.z * 4.3 - f).sin();
            *p = (v * (1.0 + 0.14 * bump)).to_array();
        }
    }
    mesh.compute_smooth_normals();
    mesh
}

/// How wide the blob is (m) -- a guinea pig's size (2026-10-19; it was
/// 0.85, half a fighter's width, and read as far too big) -- and how high
/// its middle floats.
const BLOB_SIZE: f32 = 0.25;
const BLOB_FLOAT: f32 = 1.5;

/// How long it takes to melt from a blob into a creature (s).
const MELT: f32 = 1.2;

/// How far along each seat's melt is: 1 a blob, 0 the creature. The
/// renderer's own, since it is how a change is shown, not what it is.
#[derive(Resource, Default)]
pub struct Melt {
    blob: [f32; MAX_PLAYERS],
    /// What each seat was of last frame, and when it last changed.
    of: [Option<u8>; MAX_PLAYERS],
    since: [f32; MAX_PLAYERS],
}

/// The bag: whether it is open and which item is picked.
#[derive(Resource, Default)]
pub struct Bag {
    pub open: bool,
    chosen: Option<Item>,
    /// The `--dev` item panel's search.
    search: String,
    /// A feeding chosen while another trip was on the wire, sent next.
    pending: Option<Item>,
}

/// The lines about what you carry.
#[derive(Component)]
pub struct KeepText;

/// Meshes and materials, made once.
#[derive(Resource)]
pub struct Kit {
    part: Handle<Mesh>,
    egg: Handle<Mesh>,
    trophy: Handle<Mesh>,
    beam: Handle<Mesh>,
    /// By species id: a morph's body, its limbs, its head; an egg.
    body: Vec<Handle<StandardMaterial>>,
    limb: Vec<Handle<StandardMaterial>>,
    head: Vec<Handle<StandardMaterial>>,
    egg_of: Vec<Handle<StandardMaterial>>,
    /// **The rim**: a hull a little larger than each box, seen only at its edge,
    /// in magenta (`meal::PET`), so the world's morph stands out at dusk without
    /// being magenta all over.
    rim: Handle<StandardMaterial>,
    /// A morph that has eaten no egg.
    plain: [Handle<StandardMaterial>; 3],
    gold: Handle<StandardMaterial>,
    beam_egg: [Handle<StandardMaterial>; beacon::STEPS],
    beam_trophy: [Handle<StandardMaterial>; beacon::STEPS],
    /// The blob's pink, its eyes' white and black, its mouth, its blush.
    blob: [Handle<StandardMaterial>; 5],
}

fn paint(
    materials: &mut Assets<StandardMaterial>,
    p: Paint,
    lift: f32,
    glow: f32,
) -> Handle<StandardMaterial> {
    let [r, g, b] = p.rgb;
    let up = |c: f32| (c + (1.0 - c) * lift).min(1.0);
    materials.add(StandardMaterial {
        base_color: Color::srgb(up(r), up(g), up(b)),
        emissive: LinearRgba::rgb(up(r) * glow, up(g) * glow, up(b) * glow),
        perceptual_roughness: p.roughness,
        ..default()
    })
}

/// A column of light over a thing on the floor, in one of its strengths
/// (`look::beacon`).
fn beam(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
    step: usize,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], beacon::alpha(step)),
        emissive: LinearRgba::rgb(rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0),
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
    let mut body = Vec::new();
    let mut limb = Vec::new();
    let mut head = Vec::new();
    let mut egg_of = Vec::new();
    for id in 0..sim::species::COUNT {
        let look = crate::species::look(SpeciesId(id as u8));
        // A pack's look has no monster body to paint (`NO_BODY`, a magenta
        // never meant to be seen): its morph wears its first critter's hide.
        let [b, l, h] = match look.critters.first() {
            Some(c) if look.armour.rgb == crate::species::NO_BODY.rgb => [c.body; 3],
            _ => [look.armour, look.breakable, look.weak],
        };
        // Lifted and lit a little from inside (2026-12-28): the little guy
        // at heel was a black shape in the Underfall's dusk.
        body.push(paint(&mut materials, b, 0.3, 0.14));
        limb.push(paint(&mut materials, l, 0.3, 0.14));
        head.push(paint(&mut materials, h, 0.3, 0.14));
        // Every egg the one vivid colour, whatever laid it -- a creature's
        // own colour is often a stone's -- with a band of its creature's
        // beneath (`EGG_SHELL`).
        egg_of.push(paint(&mut materials, EGG_SHELL, 0.0, 1.2));
    }
    let plain = Paint {
        rgb: [0.78, 0.74, 0.66],
        glow: [0.0; 3],
        roughness: 0.7,
    };
    let kit = Kit {
        part: meshes.add(crate::shapes::soft_box(Vec3::ONE, 0.5, 10, None)),
        egg: meshes.add(Sphere::new(0.5).mesh().uv(24, 16)),
        trophy: meshes.add(Sphere::new(0.5).mesh().ico(0).unwrap()),
        beam: meshes.add(Cylinder::new(0.12, 1.0)),
        body,
        limb,
        head,
        rim: {
            let [r, g, b] = crate::meal::PET;
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                emissive: LinearRgba::rgb(r * 4.0, g * 4.0, b * 4.0),
                unlit: true,
                // The inside of a hull a little too big: only its rim shows.
                cull_mode: Some(bevy::render::render_resource::Face::Front),
                ..default()
            })
        },
        egg_of,
        plain: [
            paint(&mut materials, plain, 0.0, 0.0),
            paint(&mut materials, plain, 0.2, 0.0),
            paint(&mut materials, plain, 0.4, 0.05),
        ],
        gold: paint(
            &mut materials,
            Paint {
                rgb: [0.95, 0.72, 0.22],
                glow: [0.0; 3],
                roughness: 0.3,
            },
            0.0,
            0.6,
        ),
        beam_egg: std::array::from_fn(|k| beam(&mut materials, EGG_SHELL.rgb, k)),
        beam_trophy: std::array::from_fn(|k| beam(&mut materials, [1.0, 0.8, 0.3], k)),
        blob: [
            materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.62, 0.82),
                emissive: LinearRgba::rgb(0.2, 0.07, 0.13),
                perceptual_roughness: 0.12,
                reflectance: 0.8,
                clearcoat: 1.0,
                clearcoat_perceptual_roughness: 0.05,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.98, 0.98, 0.98),
                perceptual_roughness: 0.15,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.02, 0.02, 0.03),
                perceptual_roughness: 0.1,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.42, 0.06, 0.16),
                perceptual_roughness: 0.6,
                ..default()
            }),
            materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.36, 0.58),
                emissive: LinearRgba::rgb(0.25, 0.04, 0.1),
                perceptual_roughness: 0.5,
                ..default()
            }),
        ],
    };
    let puff: Vec<Handle<Mesh>> = (0..PUFF_SHAPES).map(|k| meshes.add(lumpy(k))).collect();
    for seat in 0..MAX_PLAYERS {
        for i in 0..PUFFS {
            commands.spawn((
                Mesh3d(puff[i % PUFF_SHAPES].clone()),
                MeshMaterial3d(kit.blob[0].clone()),
                Transform::default(),
                Visibility::Hidden,
                bevy::pbr::NotShadowCaster,
                PuffPiece(seat, i),
            ));
        }
    }
    for seat in 0..MAX_PLAYERS {
        for (piece, (_, _, m)) in BLOB.iter().enumerate().take(TAIL_TIP) {
            commands.spawn((
                Mesh3d(kit.egg.clone()),
                MeshMaterial3d(kit.blob[*m].clone()),
                Transform::default(),
                Visibility::Hidden,
                BlobPiece(seat, piece),
            ));
        }
    }
    for seat in 0..MAX_PLAYERS {
        for part in 0..PARTS {
            commands.spawn((
                Mesh3d(kit.part.clone()),
                MeshMaterial3d(kit.plain[0].clone()),
                Transform::default(),
                Visibility::Hidden,
                MorphPart(seat, part),
            ));
            commands.spawn((
                Mesh3d(kit.part.clone()),
                MeshMaterial3d(kit.rim.clone()),
                Transform::default(),
                Visibility::Hidden,
                bevy::pbr::NotShadowCaster,
                MorphRim(seat, part),
            ));
        }
    }
    for slot in 0..LOOSE {
        commands.spawn((
            Mesh3d(kit.egg.clone()),
            MeshMaterial3d(kit.gold.clone()),
            Transform::default(),
            Visibility::Hidden,
            LooseItem(slot),
        ));
        commands.spawn((
            Mesh3d(kit.beam.clone()),
            MeshMaterial3d(kit.beam_egg[0].clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            LooseBeam(slot),
        ));
    }
    commands.insert_resource(kit);
    commands.spawn((
        Text::new(""),
        crate::typeface::reading(crate::typeface::SMALL),
        TextColor(Color::srgba(0.97, 0.95, 0.88, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            // Above where a morph at heel stands, so that a meal's line is
            // not written over the body it is about.
            bottom: Val::Px(190.0),
            left: Val::Px(18.0),
            max_width: Val::Px(520.0),
            ..default()
        },
        crate::typeface::SHADOW,
        KeepText,
        crate::voice::Hushed,
    ));
}

fn fx3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

/// A rotation from two nearly-orthogonal axes, squared up.
fn orient(x: Vec3, y: Vec3) -> Quat {
    let x = x.normalize_or_zero();
    let y = (y - x * x.dot(y)).normalize_or_zero();
    if x == Vec3::ZERO || y == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// What a part is, for its colour: the body, a limb, or the head.
fn role(name: &str) -> usize {
    if name.starts_with("head") || name == "jaw" || name == "horns" || name == "crest" {
        2
    } else if name.starts_with("fore")
        || name.starts_with("mid")
        || name.starts_with("hind")
        || name.starts_with("wing_")
    {
        1
    } else {
        0
    }
}

/// A built body as it is drawn: each part's centre, turn and size.
struct Drawn {
    parts: [(Vec3, Quat, Vec3); PARTS],
    names: [&'static str; PARTS],
    count: usize,
}

impl Drawn {
    fn of(body: &Body) -> Drawn {
        let mut d = Drawn {
            parts: [(Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO); PARTS],
            names: [""; PARTS],
            count: body.part_count.min(PARTS),
        };
        for i in 0..d.count {
            let shape = body.parts[i].shape;
            let u = body.axes[i];
            let (v, _) = build::frame(u);
            d.parts[i] = (
                fx3(body.centre(i)),
                orient(fx3(u), fx3(v)),
                fx3(shape.max.sub(shape.min)),
            );
            d.names[i] = body.parts[i].name;
        }
        d
    }

    /// `share` of the way from `before` to this: each part from the part
    /// of the same name (the same one of several) in the body before, or
    /// grown in from nothing where that body had none.
    fn blend_from(&mut self, before: &Drawn, share: f32) {
        for i in 0..self.count {
            let name = self.names[i];
            let nth = self.names[..i].iter().filter(|n| **n == name).count();
            let was = (0..before.count)
                .filter(|j| before.names[*j] == name)
                .nth(nth)
                .map(|j| before.parts[j]);
            let (c, q, s) = self.parts[i];
            self.parts[i] = match was {
                Some((wc, wq, ws)) => (wc.lerp(c, share), wq.slerp(q, share), ws.lerp(s, share)),
                None => (c, q, s * share),
            };
        }
    }
}

/// **The morph that is seat `seat`'s**: the world's own when it has one
/// (`--morph`, PLAY), else this game's (`crate::bag`).
pub fn morph_of<'a>(w: &'a sim::World, keeping: &'a crate::bag::Keeping, seat: usize) -> &'a Morph {
    if w.waiting_morph(seat).is_some() {
        return &w.morphs[seat].morph;
    }
    w.morph_of(seat)
        .map_or(&keeping.held().morphs[seat], |m| &m.morph)
}

/// Each seat's morph posed: a body built once per frame per seat, grown
/// in as its blob melts away.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system: its arguments are its resources
pub fn place_morphs(
    sim: Res<crate::Sim>,
    keeping: Res<crate::bag::Keeping>,
    heels: Res<crate::heel::Heels>,
    kit: Res<Kit>,
    time: Res<Time>,
    mut melt: ResMut<Melt>,
    meals: Res<crate::meal::Meals>,
    colours: Res<crate::meal::Colours>,
    mut shown: ResMut<crate::meal::Shown>,
    mut parts: Query<
        (
            &MorphPart,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<MorphRim>,
    >,
    mut rims: Query<(&MorphRim, &mut Transform, &mut Visibility), Without<MorphPart>>,
    mut posed: Local<[Option<(u64, posture::Posture)>; MAX_PLAYERS]>,
) {
    let w = &sim.cur;
    let seats = (w.seats as usize).clamp(1, MAX_PLAYERS);
    let mut bodies: [Option<Drawn>; MAX_PLAYERS] = Default::default();
    let clock = time.elapsed_secs();
    for seat in 0..MAX_PLAYERS {
        let of = morph_of(&sim.cur, &keeping, seat).of;
        // A change of what it is of -- an egg eaten -- melts it again; the
        // first sight of a morph does not.
        match melt.of[seat] {
            Some(was) if was != of => melt.since[seat] = clock,
            None => melt.since[seat] = clock - MELT,
            _ => {}
        }
        melt.of[seat] = Some(of);
        melt.blob[seat] = if of == Morph::UNFORMED {
            1.0
        } else {
            let t = ((clock - melt.since[seat]) / MELT).clamp(0.0, 1.0);
            // Eased: it holds as a blob a moment, then goes.
            1.0 - t * t * (3.0 - 2.0 * t)
        };
    }
    if w.valley.on {
        for seat in 0..seats {
            let m: &Morph = morph_of(w, &keeping, seat);
            let heel = heels.seat[seat];
            if !heel.placed || melt.blob[seat] >= 1.0 {
                continue;
            }
            let g = m.shown();
            let key = g.fingerprint() ^ (m.growth.raw() as u64) << 40;
            let q = match posed[seat] {
                Some((k, q)) if k == key => q,
                _ => {
                    let q = posture::posture(&g);
                    posed[seat] = Some((key, q));
                    q
                }
            };
            let pose = |g: &sim::breed::Genome, q: &posture::Posture| {
                let d = if let Some(c) = heel.climb {
                    // Getting up or down: the creatures' one motion, as its
                    // drive (`sim::breed::climb`).
                    sim::breed::climb::drive(
                        g,
                        q,
                        locomotion::rest(g),
                        c.progress(),
                        crate::heel::fx(c.rise),
                        &sim::breed::climb::Rates::tuned(),
                    )
                } else if heel.going {
                    let gait = locomotion::at(g, q, sim::Fx::ratio(1, 2));
                    locomotion::drive(g, q, &gait, crate::heel::phase(&heel), sim::Fx::ZERO)
                } else {
                    locomotion::rest(g)
                };
                build::body_driven(g, q, &d)
            };
            let body = pose(&g, &q);
            let mut drawn = Drawn::of(&body);
            // A stance coming over: drawn between the body as it stood and
            // as it stands, at the same point of its stride.
            if let Some((was, share)) = m.stance_blend() {
                let before = Drawn::of(&pose(&was, &posture::posture(&was)));
                drawn.blend_from(&before, share.to_f32_for_render());
            }
            bodies[seat] = Some(drawn);
        }
    }
    // Held as a meal or a refusal has it, and written down for the marks.
    shown.seat = [None; MAX_PLAYERS];
    for (seat, body) in bodies.iter_mut().enumerate() {
        let Some(body) = body else { continue };
        let heel = heels.seat[seat];
        let yaw = Quat::from_rotation_y(-heel.facing * std::f32::consts::TAU);
        let pose = meals.pose(seat);
        // The head turns about the neck: the back of its own boxes, away
        // from its player.
        let heads = |b: &Drawn| {
            (0..b.count)
                .filter(|i| role(b.names[*i]) == 2)
                .map(|i| b.parts[i].0)
                .fold((0.0, f32::MAX, Vec3::ZERO), |(n, back, sum), c| {
                    (n + 1.0, back.min(c.x), sum + c)
                })
        };
        let (n, back, sum) = heads(body);
        if pose.turn != 0.0 && n > 0.0 {
            let neck = Vec3::new(back, sum.y / n, sum.z / n);
            let player = fx3(w.players[seat].pos) - heel.at;
            let side = if (yaw.inverse() * player).z > 0.0 {
                1.0
            } else {
                -1.0
            };
            let turn = Quat::from_rotation_y(side * pose.turn);
            for i in 0..body.count {
                if role(body.names[i]) == 2 {
                    let (c, q, s) = body.parts[i];
                    body.parts[i] = (neck + turn * (c - neck), turn * q, s);
                }
            }
        }
        let grown = 1.0 - melt.blob[seat];
        let hung = heel.at + Vec3::Y * BLOB_FLOAT;
        let mut outline = crate::meal::Outline::new(yaw * Vec3::X);
        // **A size floor for the world's morph**: the young one is read at
        // 2 to 6 m in the dusk, so it stands at least knee high (0.6 m),
        // whatever its genome says.
        let floor = if w.morph_of(seat).is_some() {
            let tall = (0..body.count)
                .map(|i| body.parts[i].0.y + body.parts[i].2.y * 0.5)
                .fold(0.0f32, f32::max);
            (crate::meal::KNEE / tall.max(0.05)).clamp(1.0, 6.0)
        } else {
            1.0
        };
        let pose_scale = pose.scale * floor;
        for i in 0..body.count {
            let (centre, turned, size) = body.parts[i];
            let at = heel.at + pose.shake + (yaw * centre) * pose_scale;
            let grow = (pose_scale.x * pose_scale.y * pose_scale.z).cbrt();
            body.parts[i] = (
                hung.lerp(at, grown),
                yaw * turned,
                size.max(Vec3::splat(0.02)) * grown * grow,
            );
            let (at, turn, size) = body.parts[i];
            outline.push(crate::meal::Block {
                at,
                turn,
                size,
                fore: body.names[i].starts_with("fore"),
                back: role(body.names[i]) == 0,
            });
        }
        shown.seat[seat] = Some(outline);
    }
    for (part, mut transform, mut visible, mut material) in parts.iter_mut() {
        let (seat, i) = (part.0, part.1);
        let Some(body) = bodies.get(seat).and_then(|b| b.as_ref()) else {
            *visible = Visibility::Hidden;
            continue;
        };
        if i >= body.count {
            *visible = Visibility::Hidden;
            continue;
        }
        let (at, turned, size) = body.parts[i];
        *transform = Transform {
            translation: at,
            rotation: turned,
            scale: size,
        };
        *visible = Visibility::Inherited;
        let m = morph_of(w, &keeping, seat);
        let r = role(body.names[i]);
        let last = crate::meal::diet(w, &keeping, seat).last;
        let world = w.morph_of(seat).is_some();
        let wanted = match (last, meals.pose(seat).flush) {
            // **The world's morph wears what it ate last, all over** (2026-12-28):
            // body, limbs and head in that creature's hide, so a meal is a new
            // colour as well as a new shape.
            (Some(s), false) if world => &colours.hide[s.0 as usize],
            // Flushed with what it has just eaten.
            (Some(s), true) => &colours.flush[s.0 as usize],
            // Its forelimbs wear what it ate last.
            (Some(s), false) if body.names[i].starts_with("fore") => &colours.hide[s.0 as usize],
            _ if m.of == Morph::UNFORMED => &kit.plain[r],
            _ => {
                let s = m.of as usize;
                match r {
                    0 => &kit.body[s],
                    1 => &kit.limb[s],
                    _ => &kit.head[s],
                }
            }
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
    // The rim of the world's morph: each box again, a little bigger, drawn
    // inside out, so that only its edge shows past the body.
    for (rim, mut transform, mut visible) in rims.iter_mut() {
        let (seat, i) = (rim.0, rim.1);
        let body = if w.morph_of(seat).is_some() {
            bodies
                .get(seat)
                .and_then(|b| b.as_ref())
                .filter(|b| i < b.count)
        } else {
            None
        };
        let Some(body) = body else {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (at, turned, size) = body.parts[i];
        *transform = Transform {
            translation: at,
            rotation: turned,
            scale: size * 1.12 + Vec3::splat(0.05),
        };
        visible.set_if_neq(Visibility::Inherited);
    }
}

fn greeting(sim: &crate::Sim, owner: usize) -> Option<f32> {
    sim.morph
        .as_ref()
        .filter(|k| k.seat == owner)?
        .walker
        .greeting()
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The drawn skeleton is reflected. Its R slot carries the left hand.
pub fn offer_hand(sim: &crate::Sim, owner: usize, pose: view::Pose) -> view::Pose {
    let Some(t) = greeting(sim, owner) else {
        return pose;
    };
    let offered = pose
        .spine(11.0, 0.0, 0.0)
        .head(14.0, 0.0, 24.0)
        .shoulder_r(38.0, 48.0, 0.0)
        .elbow_r(33.0);
    pose.blend(&offered, ease(t / 0.50) * ease((2.12 - t) / 0.55))
}

/// Each seat's blob: floating, bobbing, wobbling, turned the way its heel
/// faces, and shrinking away as it melts into a creature; and, while it is
/// a blob and moving, the puffs off its tail.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn place_blobs(
    hands: Res<crate::Hands>,
    sim: Res<crate::Sim>,
    heels: Res<crate::heel::Heels>,
    time: Res<Time>,
    melt: Res<Melt>,
    mut puffs: ResMut<Puffs>,
    keeping: Res<crate::bag::Keeping>,
    meals: Res<crate::meal::Meals>,
    colours: Res<crate::meal::Colours>,
    kit: Res<Kit>,
    mut shown: ResMut<crate::meal::Shown>,
    mut pieces: Query<
        (
            &BlobPiece,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<PuffPiece>,
    >,
    mut drawn: Query<(&PuffPiece, &mut Transform, &mut Visibility), Without<BlobPiece>>,
) {
    let w = &sim.cur;
    let seats = (w.seats as usize).clamp(1, MAX_PLAYERS);
    let t = time.elapsed_secs();
    // The world moved into the next place's coordinates: the puffs, which
    // stay where they were left, move with it.
    let o = fx3(w.map_origin());
    if let Some(last) = puffs.origin.replace(o)
        && last != o
    {
        let by = last - o;
        for p in puffs.ring.iter_mut().flatten().flatten() {
            p.at += by;
        }
        for l in puffs.last.iter_mut().flatten() {
            l.0 += by;
        }
    }
    // Where each blob is this frame, worked out once a seat.
    let mut frames: [Option<(Vec3, Quat, Vec3, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
    for (seat, frame) in frames.iter_mut().enumerate().take(seats) {
        let heel = heels.seat[seat];
        let left = melt.blob[seat];
        if !w.valley.on || !heel.placed || left <= 0.0 {
            continue;
        }
        let phase = t + seat as f32 * 1.7;
        // A slow bob, a breathing squash and stretch, a little sway, and,
        // going, a tilt back as if it swam -- never nose-down, which was
        // the blobfish.
        let bob = (phase * 1.9).sin() * 0.16 * BLOB_SIZE;
        let squash = (phase * 3.1).sin() * 0.06;
        let sway = (phase * 2.3).cos() * 0.04;
        // Swelled by what it has eaten, as a body is (`Morph::swell`): a
        // blob has no genome to draw, so it is drawn bigger itself.
        let m = morph_of(&sim.cur, &keeping, seat);
        let full = 1.0 + m.swell().to_f32_for_render() * 14.0;
        let pose = meals.pose(seat);
        let story = sim.cur.waiting_morph(seat).is_some() || sim.cur.morphs[seat].has;
        let size = BLOB_SIZE * left * full * if story { 1.65 } else { 1.0 };
        let body = Vec3::new(1.0 + squash, 1.0 - squash, 1.0 + squash * 0.5) * pose.scale * size;
        // A refusal: the whole of it turns away, being mostly head.
        let yaw = heel.facing * std::f32::consts::TAU + pose.turn;
        let tilt = if heel.going { -0.12 } else { 0.0 };
        // Waiting faces along local +Z. The walker measures from +X.
        let offset = if w.morphs[seat].has {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        let mut turn = Quat::from_rotation_y(offset - yaw) * Quat::from_rotation_x(tilt + sway);
        // Hiding, it sinks to the floor and keeps still.
        let lift = if heel.low {
            0.35
        } else if sim.cur.waiting_morph(seat).is_some() {
            0.55
        } else {
            1.0
        };
        let mut centre = heel.at + pose.shake + Vec3::Y * ((BLOB_FLOAT + bob) * lift);
        if let Some(t) = greeting(&sim, seat) {
            // Rise from the waiting height. Rub the cheek along the solved
            // palm, then peel away to the side, still watching the hunter.
            centre.y -= BLOB_FLOAT * 0.45 * ease(1.0 - t / 0.68);
            let touch = ease((t - 0.28) / 0.47) * ease((1.93 - t) / 0.43);
            let rub = ((t - 0.75) * std::f32::consts::TAU / 0.75).sin();
            let palm = hands.0[seat][0];
            let out = (palm - fx3(w.players[seat].pos))
                .with_y(0.0)
                .normalize_or_zero();
            centre = centre.lerp(
                palm + out * (size * 0.53) + Vec3::Y * (0.09 + 0.063 * rub),
                touch,
            );
            let inward = Quat::from_rotation_y((-out.x).atan2(-out.z));
            turn = turn.slerp(inward * Quat::from_rotation_z(rub * 0.29), touch);
        }
        *frame = Some((centre, turn, body, size));
        if left >= 1.0 {
            let mut outline = crate::meal::Outline::new(turn * Vec3::Z);
            for (k, (at, scale, _)) in BLOB.iter().enumerate().take(TAIL_TIP) {
                outline.push(crate::meal::Block {
                    at: centre + turn * (Vec3::from(*at) * body),
                    turn,
                    size: Vec3::from(*scale) * size,
                    fore: k == 12 || k == 13,
                    back: k == 0,
                });
            }
            shown.seat[seat] = Some(outline);
        }
    }
    for (piece, mut transform, mut visible, mut material) in pieces.iter_mut() {
        let (seat, k) = (piece.0, piece.1);
        let Some((centre, turn, body, size)) = frames[seat] else {
            *visible = Visibility::Hidden;
            continue;
        };
        let phase = t + seat as f32 * 1.7;
        let (at, scale, own) = BLOB[k];
        // Its cheeks, nubs and tail take the colour of what it ate, and all
        // of its body flushes with it as it swallows.
        let last = crate::meal::diet(w, &keeping, seat).last;
        let wanted = match last {
            Some(s) if meals.pose(seat).flush && own == 0 => &colours.flush[s.0 as usize],
            Some(s) if matches!(k, 1 | 2 | 10..=13) => &colours.hide[s.0 as usize],
            _ => &kit.blob[own],
        };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
        let mut at = Vec3::from(at) * body;
        let mut scale = Vec3::from(scale) * size;
        if k == 12 || k == 13 {
            // The nubs either side wave, out of step with each other.
            let wave = (phase * 4.0 + k as f32 * 2.1).sin();
            at.y += wave * 0.06 * size;
            scale *= 1.0 + wave * 0.15;
        }
        if (3..=8).contains(&k) {
            // A blink every few seconds.
            let blink = ((phase * 0.45).fract() > 0.97) as u8 as f32;
            scale.y *= 1.0 - blink * 0.85;
        }
        if k == 1 || k == 2 {
            // The tail swishes.
            at.x += (phase * 3.4 - k as f32).sin() * 0.05 * k as f32 * size;
        }
        *transform = Transform {
            translation: centre + turn * at,
            rotation: turn,
            scale: scale.max(Vec3::splat(0.001)),
        };
        *visible = Visibility::Inherited;
    }
    // New puffs: only off a blob that is all blob -- once it has eaten an
    // egg it moves as its creature does, and a creature leaves none.
    for (seat, frame) in frames.iter().enumerate() {
        let frame = frame.filter(|_| melt.blob[seat] >= 1.0);
        let Some((centre, turn, body, size)) = frame else {
            puffs.last[seat] = None;
            continue;
        };
        let tip = centre + turn * (Vec3::from(BLOB[TAIL_TIP].0) * body);
        let moving = puffs.last[seat].is_some_and(|(was, then)| {
            let d = tip.distance(was);
            d < PUFF_JUMP && d > PUFF_SPEED * (t - then).max(1e-3)
        });
        puffs.last[seat] = Some((tip, t));
        if !moving || t - puffs.left_at[seat] < PUFF_EVERY {
            continue;
        }
        puffs.left_at[seat] = t;
        let jitter = Vec3::new(puffs.roll(), puffs.roll(), puffs.roll()) - Vec3::splat(0.5);
        let lump = Vec3::new(puffs.roll(), puffs.roll(), puffs.roll()) * 0.4 + Vec3::splat(0.8);
        let spin = Quat::from_euler(
            EulerRot::YXZ,
            puffs.roll() * std::f32::consts::TAU,
            puffs.roll() * std::f32::consts::TAU,
            0.0,
        );
        let i = puffs.next[seat];
        puffs.next[seat] = (i + 1) % PUFFS;
        puffs.ring[seat][i] = Some(Puff {
            at: tip + jitter * 0.1 * size,
            born: t,
            scale: lump * PUFF_SHARE * size,
            turn: spin,
        });
    }
    for (piece, mut transform, mut visible) in drawn.iter_mut() {
        let (seat, i) = (piece.0, piece.1);
        let live = puffs.ring[seat][i].filter(|p| w.valley.on && t - p.born < PUFF_LIFE);
        let Some(p) = live else {
            puffs.ring[seat][i] = None;
            *visible = Visibility::Hidden;
            continue;
        };
        // Evenly to nothing over its life.
        let share = 1.0 - (t - p.born) / PUFF_LIFE;
        *transform = Transform {
            translation: p.at,
            rotation: p.turn,
            scale: (p.scale * share).max(Vec3::splat(0.001)),
        };
        *visible = Visibility::Inherited;
    }
}

/// Eggs and trophies on the floor: bobbing, turning, under a column of light.
#[allow(clippy::type_complexity)]
pub fn place_loose(
    sim: Res<crate::Sim>,
    kit: Res<Kit>,
    time: Res<Time>,
    mut items: Query<
        (
            &LooseItem,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Mesh3d,
        ),
        Without<LooseBeam>,
    >,
    mut beams: Query<
        (
            &LooseBeam,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<LooseItem>,
    >,
) {
    let t = time.elapsed_secs();
    let w = &sim.cur;
    for (slot, mut transform, mut visible, mut material, mut mesh) in items.iter_mut() {
        let Some(l) = w.loose[slot.0].filter(|_| w.valley.on) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let bob = (t * 2.0 + slot.0 as f32).sin() * 0.12;
        let (scale, want_mesh, want_mat) = match l.item {
            Item::Egg(s) => (
                Vec3::new(0.7, 0.95, 0.7),
                &kit.egg,
                &kit.egg_of[(s.0 as usize).min(kit.egg_of.len() - 1)],
            ),
            Item::Trophy(..) | Item::Gear(_) => (Vec3::splat(0.5), &kit.trophy, &kit.gold),
        };
        *transform = Transform {
            translation: fx3(l.at) + Vec3::new(0.0, scale.y * 0.5 + 0.25 + bob, 0.0),
            rotation: Quat::from_rotation_y(t * 1.2 + slot.0 as f32),
            scale,
        };
        *visible = Visibility::Inherited;
        if mesh.0 != *want_mesh {
            mesh.0 = want_mesh.clone();
        }
        if material.0 != *want_mat {
            material.0 = want_mat.clone();
        }
    }
    for (slot, mut transform, mut visible, mut material) in beams.iter_mut() {
        let Some(l) = w.loose[slot.0].filter(|_| w.valley.on) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let from = fx3(w.players[sim.local_player()].pos) - fx3(l.at);
        let Some(column) = beacon::column(Vec2::new(from.x, from.z).length()) else {
            *visible = Visibility::Hidden;
            continue;
        };
        let (height, want) = match l.item {
            Item::Egg(_) => (14.0, &kit.beam_egg),
            Item::Trophy(..) | Item::Gear(_) => (8.0, &kit.beam_trophy),
        };
        let want = &want[column.step];
        let pulse = column.width * (1.0 + (t * 3.0 + slot.0 as f32).sin() * 0.15);
        *transform = Transform {
            translation: fx3(l.at) + Vec3::new(0.0, height * 0.5, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(pulse, height, pulse),
        };
        *visible = Visibility::Inherited;
        if material.0 != *want {
            material.0 = want.clone();
        }
    }
}

fn species_name(s: SpeciesId) -> &'static str {
    s.get().name
}

fn item_name(it: &Item) -> String {
    match it {
        Item::Egg(s) => format!("{} part", species_name(*s)),
        Item::Trophy(k, s) => format!("{} {}", species_name(*s), k.name()),
        Item::Gear(p) => p.name().to_string(),
    }
}

/// What the morph just became, kept for a few seconds after a feeding.
#[derive(Default)]
pub struct Told {
    last: Option<(u64, u16, u8)>,
    news: String,
    until: f32,
}

/// The lines: what the local seat carries, its morph, what a feeding just
/// did, and the warning that a creature wants its egg back.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn update_text(
    sim: Res<crate::Sim>,
    time: Res<Time>,
    keeping: Res<crate::bag::Keeping>,
    mut text: Query<&mut Text, With<KeepText>>,
    mut told: Local<Told>,
    mut prev: Local<Option<Morph>>,
    mut shown: Local<Option<u64>>,
    meals: Res<crate::meal::Meals>,
) {
    let Ok(mut t) = text.single_mut() else {
        return;
    };
    let w = &sim.cur;
    // **Not on the Underfall**: it is not the valley's hunt, and a morph to
    // feed and a bag to fill have no place in its first frame.
    // Nor in the training yard, where the clock has the screen
    // (`course_hud`).
    if !w.valley.on
        || w.arena == sim::arena::ArenaId::UNDERFALL
        || w.harrow_hunt_laid()
        || w.standing_course().is_some()
    {
        if shown.take().is_some() {
            *t = Text::new("");
        }
        return;
    }
    let me = sim.local_player().min(MAX_PLAYERS - 1);
    let m = keeping.held().morphs[me];
    let carried = carried(w, &keeping, me);
    let now_key = (m.genome.fingerprint(), m.generation, m.of);
    let clock = time.elapsed_secs();
    if told.last != Some(now_key) {
        if let (Some(before), Some(_)) = (*prev, told.last) {
            let item = keeping.held().eaten[me].last().copied();
            told.news = match item {
                Some(item) => {
                    let f = morph::changes(&before.genome, &m.genome, None);
                    let lines: Vec<Line> = f.iter().copied().collect();
                    tend::meal_line(
                        item,
                        &lines,
                        m.tier > before.tier,
                        m.of == Morph::UNFORMED,
                        None,
                    )
                }
                None => String::new(),
            };
            told.until = clock + 6.0;
        }
        told.last = Some(now_key);
        *prev = Some(m);
    }
    // Rewritten only when what it says changes: what is carried, the
    // morph, the chase, and whether the news is still up.
    let carrier = w.egg_carrier();
    let mut key = now_key.0 ^ (now_key.1 as u64) << 48 ^ (now_key.2 as u64) << 40;
    for (k, it) in carried.iter().enumerate() {
        let code = match it {
            Item::Egg(s) => 1 + s.0 as u64,
            Item::Trophy(t, s) => 0x100 + (*t as u64) * 0x40 + s.0 as u64,
            Item::Gear(p) => 0x2000 + p.code() as u64,
        };
        key = key.rotate_left(7) ^ code ^ (k as u64) << 20;
    }
    key ^= carrier.map_or(0, |(i, s)| 0x1000_0000 + i as u64 * 0x100 + s.0 as u64);
    key ^= (clock < told.until) as u64 * 0x8000_0000_0000;
    let balk = meals
        .said
        .as_ref()
        .filter(|(_, until)| meals.now() < *until);
    key ^= balk.map_or(0, |(_, until)| until.to_bits() as u64) << 3;
    if *shown == Some(key) {
        return;
    }
    *shown = Some(key);
    let mut lines = Vec::new();
    if let Some((i, s)) = carrier {
        if i == me {
            lines.push(format!(
                "The {} wants what you carry back. It will not stop until you beat it.",
                species_name(s)
            ));
        }
    }
    let bag: Vec<String> = carried.iter().map(item_name).collect();
    if !bag.is_empty() {
        lines.push(format!("Carrying: {}", bag.join(", ")));
    }
    let what = if m.of == Morph::UNFORMED {
        "an unformed morph".to_string()
    } else {
        format!(
            "a {} morph, generation {}",
            species_name(SpeciesId(m.of)),
            m.generation
        )
    };
    let hint = if bag.is_empty() {
        "beat creatures, collect trophies"
    } else {
        "B: open your bag to feed it"
    };
    lines.push(format!("Your morph: {what} -- {hint}"));
    if clock < told.until {
        lines.push(told.news.clone());
    }
    if let Some((line, _)) = balk {
        lines.push(line.clone());
    }
    *t = Text::new(crate::typeface::set(&lines.join("\n")));
}

/// B opens and shuts the bag, in the valley. Opening it frees the cursor,
/// as the Oven does, so the first click lands on an item.
pub fn toggle_bag(
    keys: Res<ButtonInput<KeyCode>>,
    sim: Res<crate::Sim>,
    mut bag: ResMut<Bag>,
    mut focus: ResMut<crate::palette::UiFocus>,
) {
    if !sim.cur.valley.on {
        bag.open = false;
        return;
    }
    if keys.just_pressed(KeyCode::KeyB) && !focus.keyboard {
        bag.open = !bag.open;
        bag.chosen = None;
        if bag.open {
            focus.just_opened = true;
        }
    }
}

/// Why an item cannot be fed now, in words.
fn refusal(r: Refusal) -> String {
    match r {
        Refusal::Empty => "You do not have it.".into(),
        Refusal::Down => "You are down.".into(),
        Refusal::Eating => "It is still eating.".into(),
        Refusal::Chased(s) => format!("The {} wants it back -- beat it first.", species_name(s)),
    }
}

/// What seat `me` carries: the eggs the world says it has, then the
/// trophies in its own bag.
fn carried(w: &sim::World, keeping: &crate::bag::Keeping, me: usize) -> Vec<Item> {
    w.valley
        .keep
        .eggs_of(me)
        .map(Item::Egg)
        .chain(keeping.held().bag.iter().copied())
        .collect()
}

/// Why seat `me` cannot feed its morph `item` now: what the world says
/// (down, an egg not carried or still hunted for), then what only this
/// game knows (a trophy not in the bag, a morph still eating).
fn why_not(
    w: &sim::World,
    keeping: &crate::bag::Keeping,
    me: usize,
    item: Item,
) -> Option<Refusal> {
    if let Some(r) = w.refusal(me, item) {
        return Some(r);
    }
    let held = keeping.held();
    if matches!(item, Item::Trophy(..)) && !held.bag.contains(&item) {
        return Some(Refusal::Empty);
    }
    let cool = sim::tuning::feed_cool().max(0) as u32;
    if held.fed_at[me].is_some_and(|f| w.frame >= f && w.frame - f < cool) {
        return Some(Refusal::Eating);
    }
    None
}

/// The bag's window: what the local seat carries, one button an item;
/// click one, then feed it to the morph.
pub fn draw_bag(
    mut contexts: EguiContexts,
    mut bag: ResMut<Bag>,
    mut sim: ResMut<crate::Sim>,
    keeping: Res<crate::bag::Keeping>,
    mut meals: ResMut<crate::meal::Meals>,
    mut scape: ResMut<crate::sound::Soundscape>,
    heels: Res<crate::heel::Heels>,
) {
    // A feeding waiting on another trip goes as soon as the wire is free.
    if let Some(item) = bag.pending
        && sim.travel == sim::input::Travel::NONE
    {
        sim.travel = sim::input::Travel::feed(item);
        bag.pending = None;
    }
    if !bag.open {
        return;
    }
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    let me = sim.local_player().min(MAX_PLAYERS - 1);
    let w = &sim.cur;
    let now = w.frame;
    let m = keeping.held().morphs[me];
    let items = carried(w, &keeping, me);
    let mut open = true;
    let mut feed = None;
    let mut refused = None;
    egui::Window::new("Bag")
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_min_width(300.0);
            let what = if m.of == Morph::UNFORMED {
                "Your morph has not taken a shape yet. Feed it a trophy.".to_string()
            } else {
                format!(
                    "Your morph: a {}, generation {}.",
                    species_name(SpeciesId(m.of)),
                    m.generation
                )
            };
            ui.label(what);
            ui.separator();
            if items.is_empty() {
                ui.label("Empty. Trophies drop when you beat a creature.");
            }
            for (k, it) in items.iter().enumerate() {
                // Two of the same are one choice: either feeds the same.
                let picked =
                    bag.chosen == Some(*it) && items.iter().position(|x| x == it) == Some(k);
                if ui.selectable_label(picked, item_name(it)).clicked() {
                    bag.chosen = if picked { None } else { Some(*it) };
                }
                if picked {
                    ui.indent(k, |ui| {
                        let why = match it {
                            Item::Egg(_) => {
                                "It is not a trophy: it starts your morph over as its creature's young."
                            }
                            Item::Trophy(..) => "A trophy grows your morph a generation.",
                            Item::Gear(_) => "A piece of a wreck: it is taken, not fed.",
                        };
                        ui.label(why);
                        // Offered either way: a refusal is the morph's to
                        // give, with its head turned and a line.
                        let why = why_not(w, &keeping, me, *it);
                        ui.horizontal(|ui| {
                            if ui.button("Feed to morph").clicked() {
                                match why {
                                    None => feed = Some(*it),
                                    Some(r) => refused = Some((*it, r)),
                                }
                            }
                            if ui.button("Cancel").clicked() {
                                bag.chosen = None;
                            }
                        });
                        if let Some(r) = why {
                            ui.label(refusal(r));
                        }
                    });
                }
            }
            ui.separator();
            let eaten = &keeping.held().eaten[me];
            if !eaten.is_empty() && ui.button("Copy feeding history").clicked() {
                ui.ctx().copy_text(history(eaten));
            }
            ui.weak("B or Esc to close.");
        });
    if crate::dev_mode()
        && let Some(item) = draw_items(ctx, &mut bag.search)
        && sim.travel == sim::input::Travel::NONE
    {
        sim.travel = sim::input::Travel::grant(item);
    }
    // **Hiding, it is not fed from across the ground**: said, and nothing
    // sent -- a meal out of sight would tell you nothing.
    let pos = sim.cur.players[me].pos;
    let pos = Vec3::new(
        pos.x.to_f32_for_render(),
        pos.y.to_f32_for_render(),
        pos.z.to_f32_for_render(),
    );
    if (feed.is_some() || refused.is_some())
        && let Some(off) = heels.hiding_from(me, pos)
    {
        let line =
            format!("The morph is hiding, {off:.0} m off. Go to it, or wait until it comes out.");
        meals.said = Some((line, meals.now() + 6.0));
        (feed, refused) = (None, None);
        bag.chosen = None;
        open = false;
    }
    // The window shuts either way, so that what the morph does is seen.
    if let Some((item, r)) = refused {
        let fed = keeping.held().fed_at[me].unwrap_or(0);
        let left = (fed + sim::tuning::feed_cool().max(0) as u32).saturating_sub(now);
        let when = match r {
            Refusal::Eating => format!(
                "it is still eating, and will eat again in {} s",
                left.div_ceil(60).max(1)
            ),
            Refusal::Chased(s) => format!(
                "the {} wants that back; it will eat it once you have beaten it",
                species_name(s)
            ),
            Refusal::Down => "you are down; it will eat when you are up".into(),
            Refusal::Empty => "you do not have it".into(),
        };
        let line = format!(
            "The morph turns its head from the {}: {when}.",
            item_name(&item)
        );
        meals.said = Some((line, meals.now() + 6.0));
        let frame = sim.cur.frame;
        meals.balk(me, &mut scape, frame, heels.seat[me].at);
        bag.chosen = None;
        open = false;
    }
    if let Some(item) = feed {
        open = false;
        bag.chosen = None;
        if sim.travel == sim::input::Travel::NONE {
            sim.travel = sim::input::Travel::feed(item);
        } else {
            bag.pending = Some(item);
        }
    }
    if !open {
        bag.open = false;
    }
}

/// Every item there is: each creature's egg and the trophies it drops.
fn every_item() -> impl Iterator<Item = Item> {
    (0..sim::species::COUNT).flat_map(|id| {
        let s = SpeciesId(id as u8);
        let mut drops = sim::breed::archetypes::of_species(s)
            .map(sim::breed::archetypes::drops)
            .unwrap_or_default();
        // A creature outside the bred cast still leaves its part.
        if matches!(s, SpeciesId::LAKESTILTS | SpeciesId::BRACKENMAW) {
            drops[0] = Some(sim::keep::part_of(s));
        }
        std::iter::once(Item::Egg(s))
            .chain(drops.into_iter().flatten().map(move |k| Item::Trophy(k, s)))
    })
}

/// `--dev`: beside the bag, every item in the game under a search box;
/// "Add" puts one in the bag. Which one was asked for, if any.
fn draw_items(ctx: &egui::Context, search: &mut String) -> Option<Item> {
    let mut asked = None;
    egui::Window::new("Items (dev)")
        .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-18.0, 0.0))
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_min_width(260.0);
            ui.add(egui::TextEdit::singleline(search).hint_text("Search items"));
            let wanted = search.to_lowercase();
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .show(ui, |ui| {
                    for item in every_item() {
                        let name = item_name(&item);
                        if !name.to_lowercase().contains(&wanted) {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Add").clicked() {
                                asked = Some(item);
                            }
                            ui.label(name);
                        });
                    }
                });
        });
    asked
}

/// What a morph has eaten, as a line to paste: one item a line, in order,
/// e.g. `Broodmother sac`. With it its morph can be rebuilt exactly.
fn history(eaten: &[Item]) -> String {
    let mut out = String::from("morph feeding history\n");
    for it in eaten {
        out.push_str(&item_name(it));
        out.push('\n');
    }
    out
}

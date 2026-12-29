//! **`--novice`: the Underfall as the Novice, in the real game** (systems cut
//! C, `docs/world/systems/cut-c.md`).
//!
//! The rules and the kit are the world's (`sim::salvage`, `Player::kit`,
//! `World::loose`); `sim::wreck` reads them and queues the words a Novice
//! sends -- `Novice`, `Take`, `Mend` (`Sim::camp`, in `tick_sim`) -- the same
//! copy the play rig uses. Light marks available salvage. When both Story
//! options are on, X can also offer a hand by the wagon and F offers food.
//! The action tiles carry one short cue while in reach.

use bevy::prelude::*;
use look::beacon;

use sim::salvage::{Armour, Broke, Piece, Weapon};
use sim::wreck::{NoSalve, NoTake, Note};

/// Pieces that can lie about at once (the wreck's eight, and what swaps set down).
const SLOTS: usize = 16;
/// How tall a piece's column of light is, so it is seen across the basin (m).
const BEAM: f32 = 16.0;

#[derive(Component)]
pub struct Lying(usize);
#[derive(Component)]
pub struct Beam(usize);
#[derive(Resource)]
pub struct Shapes {
    long: Handle<Mesh>,
    slab: Handle<Mesh>,
    pot: Handle<Mesh>,
    beam: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    leather: Handle<StandardMaterial>,
    clay: Handle<StandardMaterial>,
    beams: [Handle<StandardMaterial>; beacon::STEPS],
}

fn solid(materials: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 0.5, rgb[1] * 0.5, rgb[2] * 0.5),
        perceptual_roughness: 0.7,
        ..default()
    })
}

/// A column of light in each of its strengths (`look::beacon`).
fn light(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
) -> [Handle<StandardMaterial>; beacon::STEPS] {
    std::array::from_fn(|step| beam(materials, rgb, beacon::alpha(step)))
}

fn beam(
    materials: &mut Assets<StandardMaterial>,
    rgb: [f32; 3],
    alpha: f32,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], alpha),
        emissive: LinearRgba::rgb(rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    })
}

/// Whether a game opened with these settings is the Novice's: `--novice`,
/// `?novice`.
pub fn wanted(opts: &crate::platform::Options) -> bool {
    opts.flag("--novice")
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Made whatever this run opened on: a menu may open the recruit's game
    // later (`crate::open`), and nothing here is seen until one is.
    let shapes = Shapes {
        long: meshes.add(Cuboid::new(0.14, 0.14, 1.7)),
        slab: meshes.add(Cuboid::new(0.8, 0.3, 0.6)),
        pot: meshes.add(Sphere::new(0.28).mesh().ico(2).unwrap()),
        beam: meshes.add(Cylinder::new(0.15, 1.0)),
        steel: solid(&mut materials, [0.62, 0.66, 0.72]),
        leather: solid(&mut materials, [0.55, 0.36, 0.18]),
        clay: solid(&mut materials, [0.55, 0.78, 0.45]),
        beams: light(&mut materials, beacon::TAKE),
    };
    for slot in 0..SLOTS {
        commands.spawn((
            Mesh3d(shapes.slab.clone()),
            MeshMaterial3d(shapes.leather.clone()),
            Transform::default(),
            Visibility::Hidden,
            Lying(slot),
        ));
        commands.spawn((
            Mesh3d(shapes.beam.clone()),
            MeshMaterial3d(shapes.beams[0].clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            Beam(slot),
        ));
    }
    commands.insert_resource(shapes);
}

pub(crate) fn fx3(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

/// The wording of what a frame did to the kit.
pub fn say(n: Note) -> String {
    match n {
        Note::Broke(Broke::Weapon(Weapon::Spear)) => "The spear splinters. Bare hands.".into(),
        Note::Broke(Broke::Weapon(Weapon::Maul)) => "The maul comes apart. Bare hands.".into(),
        Note::Broke(Broke::Armour(Armour::Jerkin)) => "The jerkin splits and falls off.".into(),
        Note::Broke(Broke::Armour(Armour::Mail)) => "The mail coat gives; you shrug it off.".into(),
        Note::Cracked => "Your weapon is cracked: about 5 blows left.".into(),
        Note::Turned { back, of } => format!("Your armour turns {back} of {of}."),
    }
}

/// The wording of a take.
pub fn said_take(r: Result<(Piece, Option<Piece>), NoTake>) -> String {
    match r {
        Err(NoTake::Nothing) => "Nothing within reach to take.".into(),
        Err(NoTake::Full) => "Your hands are full of salve; use one first.".into(),
        Err(NoTake::Busy) => "You are already taking one.".into(),
        Ok((p, None)) => format!("Taking the {}.", p.name()),
        Ok((p, Some(old))) => format!("Taking the {}; setting down the {}.", p.name(), old.name()),
    }
}

/// The wording of a refused salve.
pub fn said_no(n: NoSalve) -> &'static str {
    match n {
        NoSalve::None => "You carry no salve.",
        NoSalve::Down => "You are down.",
        NoSalve::Unhurt => "You are not hurt enough for a salve; it keeps.",
        NoSalve::Busy => "You are already taking one.",
    }
}

/// The pieces lying about, drawn as stand-in shapes with a column of light.
#[allow(clippy::type_complexity)]
pub fn place(
    sim: Res<crate::Sim>,
    storey: Res<crate::storey::Storey>,
    time: Res<Time>,
    shapes: Option<Res<Shapes>>,
    mut lying: Query<
        (
            &Lying,
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Beam>,
    >,
    mut beams: Query<
        (
            &Beam,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Lying>,
    >,
) {
    let Some(shapes) = shapes else {
        return;
    };
    let ground = if sim.camp.is_some() && !storey.bowl() {
        sim::wreck::ground(&sim.cur)
    } else {
        Vec::new()
    };
    let t = time.elapsed_secs();
    for (slot, mut tr, mut vis, mut mesh, mut mat) in lying.iter_mut() {
        let Some(&(piece, at)) = ground.get(slot.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let (m, k, lift) = match piece {
            Piece::Weapon(_) => (&shapes.long, &shapes.steel, 0.15),
            Piece::Armour(_) => (&shapes.slab, &shapes.leather, 0.2),
            Piece::Salve => (&shapes.pot, &shapes.clay, 0.3),
        };
        *tr = Transform {
            translation: fx3(at)
                + Vec3::new(0.0, lift + (t * 2.0 + slot.0 as f32).sin() * 0.05, 0.0),
            rotation: Quat::from_rotation_y(t * 0.8 + slot.0 as f32),
            scale: Vec3::ONE,
        };
        *vis = Visibility::Inherited;
        if mesh.0 != *m {
            mesh.0 = m.clone();
        }
        if mat.0 != *k {
            mat.0 = k.clone();
        }
    }
    let player = &sim.cur.players[sim.local_player()];
    let unarmed = player.class == sim::Class::Recruit && player.kit.weapon().is_none();
    for (slot, mut tr, mut vis, mut mat) in beams.iter_mut() {
        let Some(&(piece, at)) = ground.get(slot.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let from = fx3(player.pos) - fx3(at);
        let away = Vec2::new(from.x, from.z).length();
        // The maul is the weapon on the near corner of the wagon. Keep the
        // spear and armour on their usual fade so they don't form a fence.
        let light = if unarmed && piece == Piece::Weapon(Weapon::Maul) {
            beacon::first_weapon(away)
        } else {
            beacon::column(away)
        };
        let Some(column) = light else {
            *vis = Visibility::Hidden;
            continue;
        };
        let want = &shapes.beams[column.step];
        *tr = Transform {
            translation: fx3(at) + Vec3::new(0.0, BEAM * 0.5, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(column.width, BEAM, column.width),
        };
        *vis = Visibility::Inherited;
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

/// A single prompt above the action tiles, while the relevant object is
/// within reach. The waiting animal owns X before any nearby wreck piece.
pub fn prompt(sim: &crate::Sim) -> Option<String> {
    let w = &sim.cur;
    let camp = sim.camp.as_ref()?;
    if w.players[0].class != sim::Class::Recruit {
        return None;
    }
    if w.players[0].health <= 0 {
        return Some(String::new());
    }
    if sim.morph.is_some() && w.can_befriend(0) {
        return Some("[X] Hold out your hand".into());
    }
    if let Some((_, piece)) = w.piece_within_reach(0) {
        return Some(format!("[X] Take {}", piece.name()));
    }
    if camp.salve_check(w).is_ok() {
        return Some("[Z] Use salve".into());
    }
    let Some(k) = sim.morph.as_ref() else {
        return Some(String::new());
    };
    let seat = &w.morphs[0];
    if !seat.has {
        return Some(String::new());
    }
    let me = w.players[0].pos;
    if seat.has_room()
        && k.ground
            .iter()
            .any(|(_, at)| tend::flat(*at, me) <= sim::tuning::morph_reach())
    {
        return Some("[X] Pick up".into());
    }
    if seat.carried() > 0
        && seat.ask().is_ok()
        && tend::flat(k.at, me) <= sim::tuning::morph_reach()
    {
        return Some("[F] Offer food".into());
    }
    Some(String::new())
}

/// `X` with both a wreck and a morph: take whichever of the nearest piece
/// and the nearest part is nearer (a piece when they are level) -- the same
/// reaches as each alone -- and say what happened.
pub fn take_either(c: &mut sim::wreck::Camp, k: &mut tend::Kept, w: &sim::World) -> String {
    let me = w.players[0].pos;
    if !k.free(w) {
        return said_take(c.take_nearest(w));
    }
    let piece = w
        .piece_within_reach(0)
        .and_then(|(i, _)| w.loose[i])
        .map(|l| tend::flat(l.at, me).raw());
    let part = k
        .ground
        .iter()
        .map(|(_, at)| tend::flat(*at, me).raw())
        .filter(|g| *g <= sim::tuning::morph_sense().raw())
        .min();
    match (piece, part) {
        (Some(p), Some(q)) if q < p => crate::tended::take(k, w, me),
        (None, Some(_)) => crate::tended::take(k, w, me),
        (Some(_), _) => said_take(c.take_nearest(w)),
        (None, None) => "Nothing within reach to take.".into(),
    }
}

//! **`--novice`: the Underfall as the Novice, in the real game** (systems cut
//! C, `docs/world/systems/cut-c.md`).
//!
//! The rules and the kit are the world's (`sim::salvage`, `Player::kit`,
//! `World::loose`); `sim::wreck` reads them and queues the words a Novice
//! sends -- `Novice`, `Take`, `Mend` (`Sim::camp`, in `tick_sim`) -- the same
//! copy `play`'s `start underfall novice` uses. This file only draws:
//! one stand-in shape and a column of light per piece lying about, a line of
//! kit, and the wagon's cue. The Look lead's real art replaces the shapes.
//!
//! Keys: `X` takes the nearest piece in reach, `Z` uses a salve. With
//! `--morph` too (the morph's cage and parts, `tended`): `X` takes whichever
//! of a piece or a part is nearer, `Z` is still the salve, and `F` feeds the
//! morph (`Shift+F` the egg's yes) -- a Novice's hands send no `F`, so it is
//! free, where the morph alone has `Z` for feeding.

use bevy::prelude::*;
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
#[derive(Component)]
pub struct KitText;
/// The dying hunter's orders (`sim::underfall::orders`): their own panel, low
/// in the middle, up only while a line is said.
#[derive(Component)]
pub struct OrdersPanel;
#[derive(Component)]
pub struct OrdersText;
/// The rock's offer: its own panel, up only while it is made.
#[derive(Component)]
pub struct OfferText;

#[derive(Resource)]
pub struct Shapes {
    long: Handle<Mesh>,
    slab: Handle<Mesh>,
    pot: Handle<Mesh>,
    beam: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    leather: Handle<StandardMaterial>,
    clay: Handle<StandardMaterial>,
    beams: [Handle<StandardMaterial>; 3],
}

fn solid(materials: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 0.5, rgb[1] * 0.5, rgb[2] * 0.5),
        perceptual_roughness: 0.7,
        ..default()
    })
}

fn light(materials: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.3),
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
        beams: [
            light(&mut materials, [0.55, 0.7, 1.0]),
            light(&mut materials, [1.0, 0.7, 0.25]),
            light(&mut materials, [0.4, 1.0, 0.45]),
        ],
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
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgba(0.97, 0.95, 0.88, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(140.0),
            left: Val::Px(18.0),
            max_width: Val::Px(640.0),
            ..default()
        },
        KitText,
    ));
    // To the right of the fighter, on a dark ground: it stands over the pale
    // sky at the top of the climb, and clear of the kit's line and the bars.
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgba(0.97, 0.95, 0.88, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(110.0),
            right: Val::Px(18.0),
            max_width: Val::Px(420.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.8)),
        Visibility::Hidden,
        OfferText,
    ));
    // Under the fighter's feet, in the middle: clear of the crosshair, of the
    // fall in the first look and of the kit's line.
    commands
        .spawn((Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(26.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },))
        .with_children(|row| {
            row.spawn((
                Node {
                    max_width: Val::Px(760.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.85)),
                Visibility::Hidden,
                OrdersPanel,
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(Color::srgba(1.0, 0.95, 0.82, 1.0)),
                    OrdersText,
                ));
            });
        });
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
    let ground = if sim.camp.is_some() {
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
    for (slot, mut tr, mut vis, mut mat) in beams.iter_mut() {
        let Some(&(piece, at)) = ground.get(slot.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let want = &shapes.beams[match piece {
            Piece::Weapon(_) => 0,
            Piece::Armour(_) => 1,
            Piece::Salve => 2,
        }];
        *tr = Transform {
            translation: fx3(at) + Vec3::new(0.0, BEAM * 0.5, 0.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(1.0, BEAM, 1.0),
        };
        *vis = Visibility::Inherited;
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

/// Which way the wagon lies from where the Novice stands and faces.
pub(crate) fn bearing(to: Vec3, facing: Vec3) -> &'static str {
    let (fwd, right) = (
        Vec2::new(facing.x, facing.z),
        Vec2::new(-facing.z, facing.x),
    );
    let d = Vec2::new(to.x, to.z);
    let (f, r) = (d.dot(fwd), d.dot(right));
    if f.abs() >= r.abs() {
        if f >= 0.0 { "ahead" } else { "behind you" }
    } else if r >= 0.0 {
        "to your right"
    } else {
        "to your left"
    }
}

/// The keys that pick a class off the rock's list, in the order of
/// `sim::class::MOVERS`.
pub(crate) const OFFER_KEYS: [KeyCode; 5] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
];

/// What the rock at the top of the climb offers, a line a class.
fn offer_lines(pick: Option<sim::Class>) -> Vec<String> {
    let mut out = vec![
        "The broken rock offers a first class. Your weapon, armour and salves stay here."
            .to_string(),
    ];
    for (n, class) in sim::class::MOVERS.into_iter().enumerate() {
        out.push(format!(
            "{} {}. {}: {}",
            if pick == Some(class) { ">" } else { " " },
            n + 1,
            class.name(),
            sim::wreck::offer_line(class)
        ));
    }
    out.push(match pick {
        Some(class) => format!("[X] become the {} -- or walk away", class.name()),
        None => "[1-5] choose -- or walk away and stay a recruit".to_string(),
    });
    out
}

/// The dying hunter's words, while a line is said and the rock offers nothing.
pub fn update_orders(
    sim: Res<crate::Sim>,
    mut panel: Query<&mut Visibility, With<OrdersPanel>>,
    mut words: Query<&mut Text, With<OrdersText>>,
) {
    let (Ok(mut shown), Ok(mut text)) = (panel.single_mut(), words.single_mut()) else {
        return;
    };
    let says = sim
        .camp
        .as_ref()
        .filter(|_| !sim.cur.may_step_up(0))
        .and_then(|c| c.saying(&sim.cur));
    let want = if says.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *shown != want {
        *shown = want;
    }
    if let Some(says) = says {
        let s = format!("{}: \"{says}\"", sim::underfall::orders::SPEAKER);
        if text.0 != s {
            *text = Text::new(s);
        }
    }
}

/// The kit line, the wagon's cue and the last thing that happened.
pub fn update_text(
    sim: Res<crate::Sim>,
    mut text: Query<&mut Text, (With<KitText>, Without<OfferText>)>,
    mut offer: Query<(&mut Text, &mut Visibility), With<OfferText>>,
) {
    if let Ok((mut o, mut shown)) = offer.single_mut() {
        let up = sim.camp.is_some() && sim.cur.may_step_up(0);
        let want = if up {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *shown != want {
            *shown = want;
        }
        if up {
            let s = offer_lines(sim.offer_pick).join("\n");
            if o.0 != s {
                *o = Text::new(s);
            }
        }
    }
    let Ok(mut t) = text.single_mut() else {
        return;
    };
    let Some(c) = sim.camp.as_ref() else {
        // Another game is open: nothing of the recruit's is left up.
        if !t.0.is_empty() {
            *t = Text::new("");
        }
        return;
    };
    let kit = sim.cur.players[0].kit;
    // A class taken: the Novice's lines are over, and one says who you are.
    if kit.is_graduated() {
        let class = sim.cur.players[0].class;
        let mut lines = vec![format!(
            "You are the {}: {}.",
            class.name(),
            sim::wreck::offer_line(class)
        )];
        lines.extend(crate::tended::lines(&sim, ""));
        let s = lines.join("\n");
        if t.0 != s {
            *t = Text::new(s);
        }
        return;
    }
    let (w, a) = kit.left();
    let weapon = match (kit.weapon(), w) {
        (Some(Weapon::Spear), Some(l)) => format!("guard's spear, {l} blows left"),
        (Some(Weapon::Maul), Some(l)) => format!("wheelwright's maul, {l} blows left"),
        _ => "bare hands".into(),
    };
    let armour = match (kit.armour(), a) {
        (Some(Armour::Jerkin), Some(l)) => format!("boiled jerkin, turns {l} more"),
        (Some(Armour::Mail), Some(l)) => format!("mail coat, turns {l} more"),
        _ => "no armour".into(),
    };
    let both = sim.morph.is_some();
    let mut lines = vec![format!(
        "Kit: {weapon} | {armour} | salves {}/{}{}",
        kit.salves(),
        sim::tuning::salvage_salve_carry(),
        if both { "" } else { "   [X take  Z salve]" }
    )];
    // With the morph's cage and parts too, its lines follow the kit's, and
    // one hint line says the three keys.
    lines.extend(crate::tended::lines(&sim, ""));
    let me = sim.cur.players[0].pos;
    let gap = fx3(c.wagon) - fx3(me);
    let metres = Vec2::new(gap.x, gap.z).length();
    if !sim::wreck::ground(&sim.cur).is_empty() && c.wagon_heard(me) {
        lines.push(format!(
            "A wheel creaks on the expedition's wagon, {metres:.0} m {}.",
            bearing(gap, fx3(sim.cur.players[0].facing))
        ));
    }
    if let Some((said, until)) = &sim.camp_note
        && sim.cur.frame < *until
    {
        lines.push(said.clone());
    }
    if both {
        lines.push(KEYS_BOTH.to_string());
    }
    let s = lines.join("\n");
    if t.0 != s {
        *t = Text::new(s);
    }
}

/// The hint line when the Novice has the morph too. `Z` stays the salve, as
/// it is with `--novice` alone; feeding takes `F`, which a Novice's hands do
/// not send (`sim::salvage::Carry::press` keeps its four buttons), so it
/// costs it nothing; `X` is the one take, for whichever is nearer.
pub const KEYS_BOTH: &str =
    "[X take nearest, piece or part | Z salve | F feed the morph (Shift+F: yes to an egg)]";

/// `X` with both a wreck and a morph: take whichever of the nearest piece
/// and the nearest part is nearer (a piece when they are level) -- the same
/// reaches as each alone -- and say what happened.
pub fn take_either(c: &mut sim::wreck::Camp, k: &mut tend::Kept, w: &sim::World) -> String {
    let me = w.players[0].pos;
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

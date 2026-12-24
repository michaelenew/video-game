//! **`--morph`: the morph in the Underfall's wreck, in the real game**
//! (systems morph cut N, `docs/world/systems/morph-n.md`).
//!
//! The rules are the world's and `tend`'s: when it eats
//! (`sim::appetite`), what a meal does (`sim::breed::morph`), what lies where,
//! the counting of fighting seconds and the words. This file only draws, as
//! `novice` does: a cage at the hulk with a shape in it, a stand-in shape and
//! a column of light per part lying about, the morph out at heel once the
//! bars give way (a ball sized by how grown it is), and a line of text. The
//! Look lead's real morph (`keep::place_morphs`) replaces the ball.
//!
//! Keys: `X` takes the nearest part in reach, `Z` feeds the morph the first
//! part in the bag (`Shift+Z` is the yes an egg wants to start a grown morph
//! over). Nothing else is bound. **With `--novice` too** the Novice's `Z` is
//! its salve, so feeding moves to `F` (`Shift+F` the yes) and `X` takes
//! whichever of a wreck piece or a part is nearer (`novice::take_either`).

use bevy::prelude::*;
use look::beacon;
use sim::keep::Item;
use tend::{Kept, hunger_word, item_name, species_name};

use crate::novice::{bearing, fx3};

/// Parts that can lie about at once (the wreck's six, and what kills drop
/// are the world's own and drawn by `keep::place_loose`).
const SLOTS: usize = 8;
/// How tall a part's column of light is, so it is seen across the basin (m).
const BEAM: f32 = 12.0;

#[derive(Component)]
pub struct Lying(usize);
#[derive(Component)]
pub struct Beam(usize);
#[derive(Component)]
pub struct Cage;
#[derive(Component)]
pub struct Body;
#[derive(Component)]
pub struct LineText;
/// The ball's head: what it turns away when it will not eat.
#[derive(Component)]
pub struct Snout;

#[derive(Resource)]
pub struct Shapes {
    part: Handle<Mesh>,
    egg: Handle<Mesh>,
    beam: Handle<Mesh>,
    ball: Handle<Mesh>,
    cage: Handle<Mesh>,
    ward: Handle<StandardMaterial>,
    edge: Handle<StandardMaterial>,
    shell: Handle<StandardMaterial>,
    pink: Handle<StandardMaterial>,
    grown: Handle<StandardMaterial>,
    bars: Handle<StandardMaterial>,
    beams: [[Handle<StandardMaterial>; beacon::STEPS]; 3],
}

fn solid(materials: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 0.5, rgb[1] * 0.5, rgb[2] * 0.5),
        perceptual_roughness: 0.55,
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

/// Whether a game opened with these settings has the morph's cage:
/// `--morph`, `?morph`.
pub fn wanted(opts: &crate::platform::Options) -> bool {
    opts.flag("--morph")
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Made whatever this run opened on, as the recruit's are.
    let shapes = Shapes {
        part: meshes.add(Cuboid::new(0.2, 0.2, 0.7)),
        egg: meshes.add(Sphere::new(0.3).mesh().ico(2).unwrap()),
        beam: meshes.add(Cylinder::new(0.12, 1.0)),
        ball: meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap()),
        cage: meshes.add(Cuboid::new(2.2, 1.7, 2.2)),
        ward: solid(&mut materials, [0.45, 0.65, 0.95]),
        edge: solid(&mut materials, [0.95, 0.7, 0.3]),
        shell: solid(&mut materials, [0.92, 0.9, 0.8]),
        pink: solid(&mut materials, [0.95, 0.55, 0.7]),
        grown: solid(&mut materials, [0.5, 0.8, 0.5]),
        bars: materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.45, 0.35, 0.6),
            emissive: LinearRgba::rgb(0.25, 0.2, 0.15),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.8,
            ..default()
        }),
        beams: [
            light(&mut materials, [0.55, 0.7, 1.0]),
            light(&mut materials, [1.0, 0.7, 0.25]),
            light(&mut materials, [0.9, 0.9, 0.7]),
        ],
    };
    for slot in 0..SLOTS {
        commands.spawn((
            Mesh3d(shapes.part.clone()),
            MeshMaterial3d(shapes.edge.clone()),
            Transform::default(),
            Visibility::Hidden,
            Lying(slot),
        ));
        commands.spawn((
            Mesh3d(shapes.beam.clone()),
            MeshMaterial3d(shapes.beams[0][0].clone()),
            Transform::default(),
            Visibility::Hidden,
            bevy::pbr::NotShadowCaster,
            Beam(slot),
        ));
    }
    commands.spawn((
        Mesh3d(shapes.cage.clone()),
        MeshMaterial3d(shapes.bars.clone()),
        Transform::default(),
        Visibility::Hidden,
        bevy::pbr::NotShadowCaster,
        Cage,
    ));
    commands.spawn((
        Mesh3d(shapes.ball.clone()),
        MeshMaterial3d(shapes.pink.clone()),
        Transform::default(),
        Visibility::Hidden,
        Body,
    ));
    commands.spawn((
        Mesh3d(shapes.ball.clone()),
        MeshMaterial3d(shapes.shell.clone()),
        Transform::default(),
        Visibility::Hidden,
        Snout,
    ));
    commands.insert_resource(shapes);
    commands.spawn((
        Text::new(""),
        crate::typeface::reading(crate::typeface::SMALL),
        TextColor(Color::srgba(0.97, 0.95, 0.88, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(220.0),
            left: Val::Px(18.0),
            max_width: Val::Px(620.0),
            ..default()
        },
        crate::typeface::SHADOW,
        LineText,
        crate::voice::Hushed,
    ));
}

/// What a part looks like: (is it an egg, the light it stands in).
fn kind_of(item: Item) -> (bool, usize) {
    match item {
        Item::Egg(_) => (true, 2),
        Item::Trophy(k, _) => (
            false,
            match sim::appetite::virtue_of(k) {
                sim::appetite::Virtue::Ward => 0,
                sim::appetite::Virtue::Edge => 1,
            },
        ),
        Item::Gear(_) => (false, 1),
    }
}

/// The cage, the parts lying about and the morph, drawn.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // a Bevy system
pub fn place(
    sim: Res<crate::Sim>,
    time: Res<Time>,
    shapes: Option<Res<Shapes>>,
    meals: Res<crate::meal::Meals>,
    colours: Res<crate::meal::Colours>,
    mut shown: ResMut<crate::meal::Shown>,
    mut lying: Query<
        (
            &Lying,
            &mut Transform,
            &mut Visibility,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<Beam>, Without<Cage>, Without<Body>),
    >,
    mut beams: Query<
        (
            &Beam,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (Without<Lying>, Without<Cage>, Without<Body>),
    >,
    mut cage: Query<
        (&mut Transform, &mut Visibility),
        (With<Cage>, Without<Lying>, Without<Beam>, Without<Body>),
    >,
    mut body: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (With<Body>, Without<Lying>, Without<Beam>, Without<Cage>),
    >,
    mut snout: Query<
        (&mut Transform, &mut Visibility),
        (
            With<Snout>,
            Without<Body>,
            Without<Lying>,
            Without<Beam>,
            Without<Cage>,
        ),
    >,
) {
    let (Some(shapes), Some(k)) = (shapes, sim.morph.as_ref()) else {
        // Another game is open: nothing of this one is left standing in it.
        for (_, _, mut vis, _, _) in lying.iter_mut() {
            vis.set_if_neq(Visibility::Hidden);
        }
        for (_, _, mut vis, _) in beams.iter_mut() {
            vis.set_if_neq(Visibility::Hidden);
        }
        if let Ok((_, mut vis)) = cage.single_mut() {
            vis.set_if_neq(Visibility::Hidden);
        }
        if let Ok((_, mut vis, ..)) = body.single_mut() {
            vis.set_if_neq(Visibility::Hidden);
        }
        if let Ok((_, mut vis)) = snout.single_mut() {
            vis.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let t = time.elapsed_secs();
    let (w, free) = (&sim.cur, k.free(&sim.cur));
    let seat = k.seat(w);
    for (slot, mut tr, mut vis, mut mesh, mut mat) in lying.iter_mut() {
        let Some(&(item, at)) = k.ground.get(slot.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let (egg, _) = kind_of(item);
        let (m, c) = if egg {
            (&shapes.egg, &shapes.shell)
        } else if kind_of(item).1 == 0 {
            (&shapes.part, &shapes.ward)
        } else {
            (&shapes.part, &shapes.edge)
        };
        *tr = Transform {
            translation: fx3(at)
                + Vec3::new(0.0, 0.3 + (t * 2.0 + slot.0 as f32).sin() * 0.05, 0.0),
            rotation: Quat::from_rotation_y(t * 0.8 + slot.0 as f32),
            scale: Vec3::ONE,
        };
        *vis = Visibility::Inherited;
        if mesh.0 != *m {
            mesh.0 = m.clone();
        }
        if mat.0 != *c {
            mat.0 = c.clone();
        }
    }
    for (slot, mut tr, mut vis, mut mat) in beams.iter_mut() {
        let Some(&(item, at)) = k.ground.get(slot.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let from = fx3(sim.cur.players[sim.local_player()].pos) - fx3(at);
        let Some(column) = beacon::column(Vec2::new(from.x, from.z).length()) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let want = &shapes.beams[kind_of(item).1][column.step];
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
    // The cage, until the bars give way.
    if let Ok((mut tr, mut vis)) = cage.single_mut() {
        if free {
            *vis = Visibility::Hidden;
        } else {
            *tr = Transform::from_translation(fx3(k.home) + Vec3::new(0.0, 0.85, 0.0));
            *vis = Visibility::Inherited;
        }
    }
    // The morph: a small shape in the cage, a larger one at heel as it
    // grows. Pink while it has eaten no egg, green once it is something.
    if let Ok((mut tr, mut vis, mut mat)) = body.single_mut() {
        let at = if free { k.at } else { k.home };
        let size = if free {
            k.size(w).to_f32_for_render()
        } else {
            0.6
        };
        // Swelled by what it has eaten, as a body is (`Morph::swell`): a
        // ball has no genome to draw, so it is drawn bigger itself.
        let size = size * (1.0 + seat.morph.swell().to_f32_for_render() * 6.0);
        let want = if seat.morph.of == sim::breed::morph::Morph::UNFORMED {
            &shapes.pink
        } else {
            &shapes.grown
        };
        let bob = if seat.appetite.hungry() && free {
            (t * 6.0).sin().abs() * 0.12
        } else {
            0.0
        };
        // Hiding, it flattens itself to the floor.
        let squat = if free && k.walker.low() { 0.6 } else { 1.0 };
        let pose = meals.pose(k.seat);
        let up = (size * 0.5 * pose.scale.y + bob) * squat;
        let centre = fx3(at) + pose.shake + Vec3::new(0.0, up, 0.0);
        *tr = Transform {
            translation: centre,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(size, size * squat, size) * pose.scale,
        };
        *vis = Visibility::Inherited;
        // The colour of what it ate last, flushing as it swallows.
        let last = (seat.last != sim::morph_seat::NO_SPECIES).then_some(seat.last as usize);
        let want = match last {
            Some(s) if pose.flush => &colours.flush[s],
            Some(s) => &colours.hide[s],
            None => want,
        };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
        // It faces you, until it will not: then its head goes aside.
        let to = fx3(w.players[k.seat].pos) - fx3(at);
        let to = Vec3::new(to.x, 0.0, to.z)
            .try_normalize()
            .unwrap_or(Vec3::X);
        let face = Quat::from_rotation_y(pose.turn) * to;
        if let Ok((mut tr, mut vis)) = snout.single_mut() {
            *tr = Transform {
                translation: centre + (face * 0.5 + Vec3::Y * 0.2) * size,
                rotation: Quat::IDENTITY,
                scale: Vec3::splat(size * 0.45),
            };
            *vis = Visibility::Inherited;
        }
        // Where its knobs and claws sit (`meal::place_marks`).
        let mut outline = crate::meal::Outline::new(face);
        let whole = Vec3::splat(size) * pose.scale;
        outline.push(crate::meal::Block {
            at: centre,
            turn: Quat::IDENTITY,
            size: whole,
            fore: false,
            back: true,
        });
        let right = face.cross(Vec3::Y);
        for side in [-1.0f32, 1.0] {
            outline.push(crate::meal::Block {
                at: centre + (face * 0.4 + right * 0.3 * side - Vec3::Y * 0.4) * size,
                turn: Quat::IDENTITY,
                size: whole * 0.2,
                fore: true,
                back: false,
            });
        }
        shown.seat[k.seat] = Some(outline);
    }
}

/// The line about the morph and what you carry, the cage's cue, and the
/// last thing that happened. Alone (`--morph`) it has a text of its own; as
/// the Novice's (`--novice --morph`) its lines are told in the Novice's
/// text (`novice::update_text`), because two texts in one corner overlap.
pub fn update_text(sim: Res<crate::Sim>, mut text: Query<&mut Text, With<LineText>>) {
    let Ok(mut t) = text.single_mut() else {
        return;
    };
    // The Novice's text tells the morph too (`lines`).
    if sim.morph.is_none() || sim.camp.is_some() {
        if !t.0.is_empty() {
            *t = Text::new("");
        }
        return;
    }
    let s = crate::typeface::set(&lines(&sim, "[X take  Z feed]").join("\n"));
    if t.0 != s {
        *t = Text::new(s);
    }
}

/// What the morph tells: its headline, the bag (with `keys` after it, or
/// none), the cage's cue and the last thing said of it.
pub fn lines(sim: &crate::Sim, keys: &str) -> Vec<String> {
    let Some(k) = sim.morph.as_ref() else {
        return Vec::new();
    };
    let me = sim.cur.players[0].pos;
    let mut lines = Vec::new();
    lines.push(headline(k, &sim.cur));
    let bag = k.bag_text(&sim.cur);
    lines.push(if keys.is_empty() {
        bag
    } else {
        format!("{bag}   {keys}")
    });
    if !k.free(&sim.cur) {
        let gap = fx3(k.home) - fx3(me);
        let metres = Vec2::new(gap.x, gap.z).length();
        lines.push(format!(
            "A cage at the hulk, {metres:.0} m {}: something inside strains at what you carry.",
            bearing(gap, fx3(sim.cur.players[0].facing))
        ));
    }
    if let Some((said, until)) = &sim.morph_note
        && sim.cur.frame < *until
    {
        // A feeding's reply ends with the bag, which the line above already
        // prints: said once, not twice.
        let said: Vec<&str> = said.lines().filter(|l| !l.starts_with("bag:")).collect();
        lines.push(said.join("\n"));
    }
    lines
}

/// `Morph: young gnawers | hungry (4 of 4) | 2 meals | stage 1 of 3 | leans
/// toward lakestilts`, or what the cage holds.
pub fn headline(k: &Kept, w: &sim::World) -> String {
    if !k.free(w) {
        return "Morph: caged -- feed it a part to let it out".to_string();
    }
    let (frame, seat) = (w.frame, k.seat(w));
    let (step, n) = (seat.appetite.step(), sim::tuning::morph_steps().max(1));
    let kind = if seat.morph.of == sim::breed::morph::Morph::UNFORMED {
        "formless".to_string()
    } else {
        species_name(sim::species::SpeciesId(seat.morph.of))
    };
    let mut out = format!(
        "Morph: {} {kind} | {} ({step} of {n}) | {} meal{} | grown {}%",
        seat.morph.stage(),
        hunger_word(step, n),
        seat.meals,
        if seat.meals == 1 { "" } else { "s" },
        k.grown_percent(w)
    );
    if let Some((s, of)) = k.stage_of(w) {
        out.push_str(&format!(" | stage {s} of {of}"));
    }
    if let Some((s, parts)) = k.leaning(w) {
        out.push_str(&format!(
            " | leans toward {} ({parts} eaten)",
            species_name(s)
        ));
    }
    if let Some(l) = seat.lent.filter(|l| l.holds(frame)) {
        out.push_str(&format!(
            " | {} {}s",
            match l.virtue {
                sim::appetite::Virtue::Ward => "ward",
                sim::appetite::Virtue::Edge => "edge",
            },
            l.left(frame) / 60
        ));
    }
    out
}

/// `X`: take the nearest part in reach, and say so.
pub fn take(k: &mut Kept, w: &sim::World, me: sim::V3) -> String {
    if !k.seat(w).has_room() {
        return "Your pack is full.".to_string();
    }
    match k.take_near(w, me, sim::tuning::morph_sense()) {
        Some(item) => format!("Taking the {}.", item_name(item)),
        None => "Nothing within reach to take.".to_string(),
    }
}

/// `Z`: feed the morph the first part in the bag; the reply is the words of
/// the feeding, or of its refusal, down to the first line of the bag. The
/// feeding itself is an input, sent on the next frame (`Kept::word`).
pub fn feed(k: &mut Kept, w: &sim::World, yes: bool) -> String {
    let Some(i) = k.next_to_feed(w) else {
        return "You carry nothing to feed it.".to_string();
    };
    match k.feed_at(w, i, yes) {
        Ok(said) => said,
        Err(d) if d.hint.is_empty() => format!("{}.", capital(&d.said)),
        Err(d) => format!("{}. {}", capital(&d.said), d.hint),
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

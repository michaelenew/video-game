//! The training yard and the camp's hunters are places to approach. Only the
//! interaction within reach earns a key prompt. Nothing follows the camera.
//! The way to the first hunt is not said: it is a run of lights along the
//! road's own line, out to the saddle's crest (`World::harrow_hunt_way`), in
//! one of three looks chosen by `WAY_LOOK` (default `None`: no way is drawn, the
//! owner, 2027-01-02, since blind players found the hunt without one): lit stakes
//! with lanterns and a crest banner (`--way stakes`), or amber lozenges with a
//! crest diamond (`--way lozenges`), both kept.
//! With the plate held the same lights lead back the other way, to the camp's
//! hunters, ending there in the same banner or diamond.
use bevy::{
    pbr::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        render_asset::RenderAssetUsages,
    },
};
use sim::{World, breed::world::FirstHunt as Hunt, harrow::way::LIGHTS};

const BOARD_OFFSET_CM: i32 = sim::harrow::TEACHER.x - sim::harrow::CAPTAIN.x;

/// The two looks of the lit way to the hunt. Same points, same pool.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum WayLook {
    /// Lit stakes with lanterns, and a banner on the crest.
    Stakes,
    /// Amber lozenges along the way, and a hollow diamond on the crest.
    Lozenges,
    /// No way at all (the default): nothing is spawned and nothing is drawn, out or back
    /// (the owner: no markers if blind players find the hunt without them).
    /// The opening look still faces the road.
    None,
}

/// **The one switch between the looks** (default: none, 2027-01-02, the owner:
/// "If blind playtesters find the hunt without them, then no markers": three of
/// four did, `first-hour/evidence-no-way.md`). The stakes and the lozenges are
/// kept: `--way stakes`, `--way lozenges`, or `?way=stakes`.
pub(crate) const WAY_LOOK: WayLook = WayLook::None;

/// The look in force: the constant, unless a run asked for the other.
pub(crate) fn look() -> WayLook {
    match crate::platform::value("--way") {
        Some(v) if v.eq_ignore_ascii_case("lozenges") => WayLook::Lozenges,
        Some(v) if v.eq_ignore_ascii_case("stakes") => WayLook::Stakes,
        Some(v) if v.eq_ignore_ascii_case("none") => WayLook::None,
        _ => WAY_LOOK,
    }
}

/// The lights, then one more: the banner on the crest (stakes only).
pub(super) const SLOTS: usize = LIGHTS + 1;

pub(super) fn teacher(w: &World) -> Vec3 {
    let t = sim::harrow::TEACHER;
    let mut p = sim::V3::new(
        // Stand beside the board, off the runner's approach through
        // the centre of the teacher's two-metre interaction area.
        sim::arena::cm(t.x - BOARD_OFFSET_CM),
        sim::Fx::from_int(12),
        sim::arena::cm(t.z),
    )
    .sub(w.map_origin());
    p.y = w.terrain().ground_under(p);
    crate::fx3(p)
}

/// The old opening look, for where there is no world to ask: the teacher's
/// board from the road's turn. A defeated hunter already knows the captain, so
/// `retry` gives the road back to the hunt, through the lookout.
pub(crate) fn road_yaw(retry: bool) -> f32 {
    let road = sim::harrow::ROAD;
    let (target, offset) = if retry {
        (sim::harrow::proof::WATCH, 0)
    } else {
        (sim::harrow::TEACHER, BOARD_OFFSET_CM)
    };
    ((target.z - road.z) as f32).atan2((target.x - offset - road.x) as f32)
}

/// How far the opening look is turned off the lit way toward the camp, so the
/// hunters and tents are the first sight beside it (radians).
pub(crate) const CAMP_BIAS: f32 = 0.60;

/// **The way first** (the owner, 2027-01-02: "the mainline path needs to be
/// blindingly obvious"): the bearing from the seat to the third light of the
/// lit way, turned a little toward the camp's hunters. `None` when nothing is lit.
pub(crate) fn way_yaw(w: &World, me: usize) -> Option<f32> {
    let lit = w.harrow_hunt_way(me);
    let at = lit.iter().flatten().take(3).last()?;
    let d = crate::fx3(*at) - crate::fx3(w.players[me].pos);
    let way = d.z.atan2(d.x);
    let c = camp_hunters(w) - crate::fx3(w.players[me].pos);
    let camp = c.z.atan2(c.x);
    // Toward the camp by the shorter way round.
    let off = (camp - way + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    Some(way + off.clamp(-CAMP_BIAS, CAMP_BIAS))
}

/// The middle of the camp's five hunters, on the ground.
fn camp_hunters(w: &World) -> Vec3 {
    let n = sim::harrow::camp::HUNTERS.len() as i32;
    let (x, z) = sim::harrow::camp::HUNTERS
        .iter()
        .fold((0, 0), |(x, z), h| (x + h.mark.x, z + h.mark.z));
    let mut p = sim::V3::new(sim::arena::cm(x / n), sim::Fx::ZERO, sim::arena::cm(z / n))
        .sub(w.map_origin());
    p.y = w.terrain().ground_under(p);
    crate::fx3(p)
}

/// **Where the first view is turned on the east rise**: the middle of what
/// it must hold, the yard, the Span's site, the tents and the wall's foot
/// (map centimetres). The owner, 2027-01-02: "From the east over the ridge,
/// looking down on the camp".
pub(crate) const CAMP_VIEW_CM: (i32, i32) = (-1000, -1200);

/// How far down the first view on the east rise looks (radians): the camp
/// lies 90 to 130 m away and below.
pub(crate) const RISE_PITCH: f32 = -0.22;

/// Is the seat on the east rise, before the through road has taken it into
/// the camp: east of the Span's site?
fn on_the_rise(w: &World) -> bool {
    let at = w.players[0].pos.add(w.map_origin());
    sim::harrow::is(w.arena) && at.x > sim::arena::cm(5200)
}

/// A fresh first crossing opens on the east rise looking west, down over the
/// camp ([`CAMP_VIEW_CM`]); a fresh arrival anywhere else, a loaded camp and
/// direct practice open looking along the lit way to the hunt; with nothing
/// lit, at the captain's board as before.
pub(crate) fn opening_yaw(w: &World) -> f32 {
    if on_the_rise(w) {
        let me = w.players[0].pos.add(w.map_origin());
        let (dx, dz) = (
            CAMP_VIEW_CM.0 as f32 / 100. - me.x.to_f32_for_render(),
            CAMP_VIEW_CM.1 as f32 / 100. - me.z.to_f32_for_render(),
        );
        return dz.atan2(dx);
    }
    way_yaw(w, 0).unwrap_or_else(|| {
        let d = teacher(w) - crate::fx3(w.players[0].pos);
        d.z.atan2(d.x)
    })
}

/// The pitch of that opening look: down over the camp on the rise
/// ([`RISE_PITCH`]), the shallow [`UNDERFALL_PITCH`](crate) elsewhere.
pub(crate) fn opening_pitch(w: &World, elsewhere: f32) -> f32 {
    if on_the_rise(w) {
        RISE_PITCH
    } else {
        elsewhere
    }
}

/// A live graduate sees the way to the hunt, whichever way they faced the
/// hunter at the summit. Recorded looks remain authoritative.
pub(crate) fn graduation_yaw(from: sim::arena::ArenaId, w: &World, playback: bool) -> Option<f32> {
    if playback || !sim::underfall::is(from) || !w.harrow_hunt_laid() {
        return None;
    }
    Some(opening_yaw(w))
}

fn field(w: &World, me: usize) -> bool {
    w.harrow_hunt_laid()
        && w.standing_course().is_none()
        && w.is_present(me)
        && w.players[me].health > 0
}

fn quarry(w: &World) -> Option<&sim::breed::world::Live> {
    if w.bred.first_hunt != Hunt::HarrowLaid {
        return None;
    }
    let slot = w.bred.slot_of(sim::breed::homes::FIRST_HUNT)?;
    let live = &w.bred.live[slot];
    live.alive().then_some(live)
}

pub(crate) fn fighting(w: &World, me: usize) -> bool {
    quarry(w).is_some_and(|live| {
        let pos = sim::breed::world::stands(live);
        pos.sub(w.players[me].pos).flat_len() <= sim::tuning::first_hunt_leash()
    })
}

/// The hand-over at a camp hunter: one input and one verb.
pub(crate) const HAND_OVER: &str = "X  Hand over";

pub(crate) fn prompt(w: &World, me: usize) -> Option<&'static str> {
    if !field(w, me) {
        return None;
    }
    // Every class with a course is offered it, the Recruit's `first_cuts`
    // included: the captain's line is the way in, nothing is chosen from a menu.
    if sim::targets::near_teacher(w, me) && sim::targets::has_lesson(w, me) {
        return Some("X  Train with the captain");
    }
    // The plate held, before one of the camp's hunters: the one press that
    // is the class (`World::at_camp_hunter`). It names no class -- the hunter
    // standing there is the answer -- and is gone out of reach.
    if w.at_camp_hunter(me).is_some() {
        return Some(HAND_OVER);
    }
    (w.bred.first_hunt == Hunt::HarrowWon && w.near_proof(me)).then_some("X  Take the loose plate")
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> ([Option<Entity>; 2], [Option<Entity>; SLOTS]) {
    // A target for practice. A hollow lozenge for the hunter or loose proof.
    let rim = meshes.add(Torus::new(0.21, 0.30));
    let dot = meshes.add(Sphere::new(0.10));
    let bar = meshes.add(Cuboid::new(0.09, 0.46, 0.09));
    let blue = super::glow(materials, [0.43, 0.88, 1.0], 8.0);
    let gold = super::glow(materials, [1.0, 0.72, 0.17], 4.0);
    // The way's own, a little lower so the gold survives the tonemapper.
    let amber = super::glow(materials, [1.0, 0.66, 0.12], 2.6);
    let yard = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|c| {
            c.spawn((
                Mesh3d(rim),
                MeshMaterial3d(blue.clone()),
                Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                NotShadowCaster,
            ));
            c.spawn((Mesh3d(dot), MeshMaterial3d(blue), NotShadowCaster));
        })
        .id();
    let hunt = commands
        .spawn((Transform::default(), Visibility::Hidden))
        .with_children(|c| {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    c.spawn((
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(gold.clone()),
                        Transform::from_xyz(x * 0.12, y * 0.18, 0.)
                            .with_rotation(Quat::from_rotation_z(x * y * 0.59)),
                        NotShadowCaster,
                    ));
                }
            }
        })
        .id();
    let way = match look() {
        WayLook::None => [None; SLOTS],
        WayLook::Stakes => spawn_stakes(commands, meshes, materials, &amber, &gold),
        WayLook::Lozenges => {
            // One pooled lozenge of light, stood on the ground.
            let light = meshes.add(Sphere::new(1.0).mesh().uv(8, 5));
            std::array::from_fn(|i| {
                (i < LIGHTS).then(|| {
                    commands
                        .spawn((
                            Mesh3d(light.clone()),
                            MeshMaterial3d(amber.clone()),
                            Visibility::Hidden,
                            NotShadowCaster,
                        ))
                        .id()
                })
            })
        }
    };
    ([Some(yard), Some(hunt)], way)
}

/// The lit way as stakes: twenty pooled stakes and the crest's banner, each a root
/// on the ground that the way scales, leans and lifts as one. Built in
/// metres at height one: a stake, a lantern, a cap and the pool of light.
fn spawn_stakes(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    amber: &Handle<StandardMaterial>,
    gold: &Handle<StandardMaterial>,
) -> [Option<Entity>; SLOTS] {
    let stake = meshes.add(Cylinder::new(0.028, 1.0));
    let lamp = meshes.add(Cuboid::new(0.24, 0.36, 0.24));
    let cap = meshes.add(Cone {
        radius: 0.17,
        height: 0.13,
    });
    let pool = meshes.add(pool_mesh(1.3));
    let flag = meshes.add(Cuboid::new(0.80, 0.50, 0.012));
    let wood = super::solid(materials, [0.34, 0.22, 0.12], 0.0);
    let iron = super::solid(materials, [0.13, 0.11, 0.10], 0.3);
    let spill = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    std::array::from_fn(|i| {
        let root = commands
            .spawn((Transform::default(), Visibility::Hidden))
            .id();
        let mut part = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, at: Vec3| {
            let e = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(at),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_child(e);
        };
        part(&stake, &wood, Vec3::Y * 0.5);
        part(&lamp, amber, Vec3::Y * 1.10);
        part(&cap, &iron, Vec3::Y * 1.31);
        if i == LIGHTS {
            part(&flag, gold, Vec3::new(0.44, 0.78, 0.0));
        }
        let e = commands
            .spawn((
                Mesh3d(pool.clone()),
                MeshMaterial3d(spill.clone()),
                Transform::from_xyz(0.0, 0.07, 0.0),
                NotShadowCaster,
                NotShadowReceiver,
            ))
            .id();
        commands.entity(root).add_child(e);
        Some(root)
    })
}

pub(super) fn signals(w: &World, me: usize) -> [Option<Transform>; 2] {
    signals_in(look(), w, me)
}

fn signals_in(look: WayLook, w: &World, me: usize) -> [Option<Transform>; 2] {
    if !field(w, me) {
        return [None, None];
    }
    let marker = |at: Vec3, height: f32| {
        let to = (crate::fx3(w.players[me].pos) - at).xz();
        let far = (to.length() - 8.).clamp(0., 45.);
        let lift = height + 0.10 * far + 0.09 * (w.frame as f32 / 22.).sin();
        Transform::from_translation(at + Vec3::Y * lift)
            .with_rotation(Quat::from_rotation_y(super::yaw_of(to)))
            .with_scale(Vec3::splat(0.75 + 0.028 * far))
    };
    let phase = w.bred.first_hunt;
    let engaged = fighting(w, me);
    let yard = (!engaged
        && matches!(phase, Hunt::HarrowLaid | Hunt::HarrowNotched)
        // The blue marker leads to the lessons: a Recruit's own course from
        // the road in, and the new class's after the notch.
        && sim::targets::has_lesson(w, me)
        && !sim::targets::near_teacher(w, me))
    .then(|| {
        // After the notch it is the one thing to do: drawn big enough to
        // pick out of the wall it stands against from the hunters' ring.
        let mut mark = marker(teacher(w), 2.65);
        if phase == Hunt::HarrowNotched {
            mark.scale *= 3.;
        }
        mark
    });
    let hunt = match phase {
        Hunt::HarrowLaid => {
            let player = w.players[me].pos;
            let crest = w.harrow_saddle();
            // Camp offers training first. The way leads out to the crest
            // before the grazing herd comes into view; past it, the diamond
            // is on the herd's big one.
            if let Some(live) = quarry(w)
                && (player.x <= crest.x || engaged)
            {
                // The diamond helps pick out the feeding animal. Once it
                // responds, leave its head and the warning clear even if
                // the charge carries it back out of range.
                if live.act == 3 || live.brain.pursuit.chasing() {
                    return [yard, None];
                }
                let at = sim::breed::world::stands(live);
                let range = at.sub(player).flat_len().to_f32_for_render();
                // Shrink the diamond out before it can cover a close attack.
                (range > 16.).then(|| {
                    let mut mark = marker(crate::fx3(at), 4.5);
                    mark.scale *= 1.5 * ((range - 16.) / 4.).min(1.);
                    mark
                })
            } else if look == WayLook::Lozenges && player.x > crest.x {
                // The lozenge look ends in a gold diamond, far off big enough
                // to stand out of the land at the road's end.
                let mut mark = marker(crate::fx3(crest), 2.65);
                let away = (crate::fx3(crest) - crate::fx3(player)).xz().length();
                mark.scale *= 1. + ((away - 45.) / 40.).clamp(0., 2.5);
                Some(mark)
            } else {
                // The stake look ends on the crest in a banner (`way`).
                None
            }
        }
        // The plate lies: its own light. Held: the way back (`way`) ends at the
        // hunters in the stake look's banner, or here in the lozenge look's
        // diamond; never both, and never the old one on the crest.
        Hunt::HarrowWon => w
            .harrow_return_light(me)
            .map(|(_, at)| marker(crate::fx3(at), 1.35)),
        Hunt::HarrowPlate => (look == WayLook::Lozenges)
            .then(|| w.harrow_way_back(me))
            .flatten()
            .map(|at| {
                let mut mark = marker(crate::fx3(at), 2.65);
                let away = (crate::fx3(at) - crate::fx3(w.players[me].pos))
                    .xz()
                    .length();
                mark.scale *= 1. + ((away - 45.) / 40.).clamp(0., 2.5);
                mark
            }),
        _ => None,
    };
    [yard, hunt]
}

/// A round pool of warm light on the ground: a fan bright in the middle and
/// nothing at the rim, added to what is under it.
fn pool_mesh(radius: f32) -> Mesh {
    const SIDES: u32 = 24;
    let shade = |k: f32| [0.20 * k, 0.11 * k, 0.025 * k, 1.0];
    let mut at = vec![[0.0, 0.0, 0.0]];
    let mut colour = vec![shade(1.0)];
    for (part, k) in [(0.4, 0.45), (1.0, 0.0)] {
        for i in 0..SIDES {
            let t = std::f32::consts::TAU * i as f32 / SIDES as f32;
            at.push([t.cos() * radius * part, 0.0, t.sin() * radius * part]);
            colour.push(shade(k));
        }
    }
    let mut index = Vec::new();
    for i in 0..SIDES {
        let j = (i + 1) % SIDES;
        let (a, b, c, d) = (1 + i, 1 + j, 1 + SIDES + i, 1 + SIDES + j);
        index.extend([0, b, a, a, b, c, c, b, d]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
    .with_inserted_indices(Indices::U32(index))
}

/// One stake, planted at `at` and `tall` times a metre high, leaning a hair
/// one way or the other by where it stands, and breathing a very little with
/// the simulation's frame.
fn planted(at: Vec3, tall: f32, frame: u32, beat: f32) -> Transform {
    let lean = Quat::from_euler(
        EulerRot::XYZ,
        0.05 * (at.x * 0.37 + at.z * 0.11).sin(),
        0.0,
        0.05 * (at.z * 0.29 - at.x * 0.13).sin(),
    );
    let warm = 1. + 0.018 * (frame as f32 / 19. + beat).sin();
    Transform::from_translation(at)
        .with_rotation(lean)
        .with_scale(Vec3::splat(tall * warm))
}

/// **The lit way**: each point of `World::harrow_hunt_way` a hunter's stake
/// planted in the ground with a lit lantern on it, taller the further the
/// seat is (about a metre near, two and a half at 120 m), so the far ones read
/// over the land; then a tall banner on the crest. They are solid things:
/// trees and hills hide them. Quiet: a slow warm flicker and nothing flashes.
/// Not there in a fight or past the crest.
pub(super) fn way(w: &World, me: usize) -> [Option<Transform>; SLOTS] {
    way_in(look(), w, me)
}

fn way_in(look: WayLook, w: &World, me: usize) -> [Option<Transform>; SLOTS] {
    let mut out = [None; SLOTS];
    if !field(w, me) || fighting(w, me) {
        return out;
    }
    match look {
        WayLook::None => return out,
        WayLook::Lozenges => return lozenges(w, me, out),
        WayLook::Stakes => {}
    }
    let player = crate::fx3(w.players[me].pos);
    for (i, (slot, at)) in out.iter_mut().zip(w.harrow_hunt_way(me)).enumerate() {
        let Some(at) = at else {
            continue;
        };
        let at = crate::fx3(at);
        let far = (at - player).xz().length().min(120.);
        *slot = Some(planted(at, 1. + 1.5 * far / 120., w.frame, 1.7 * i as f32));
    }
    // The way ends in the banner, tallest of all and taller again from far
    // off: on the crest going out, at the camp's hunters coming back.
    let end = match w.bred.first_hunt {
        Hunt::HarrowLaid if w.players[me].pos.x > w.harrow_saddle().x => Some(w.harrow_saddle()),
        Hunt::HarrowPlate => w.harrow_way_back(me),
        _ => None,
    };
    if let Some(end) = end {
        let end = crate::fx3(end);
        let away = (end - player).xz().length();
        let tall = 4.0 + 4.0 * ((away - 40.) / 120.).clamp(0., 1.);
        out[LIGHTS] = Some(planted(end, tall, w.frame, 0.));
    }
    out
}

/// **The lit way, as lozenges**: each light of `World::harrow_hunt_way` as a
/// tall amber lozenge on the ground. Bigger the further the seat is from it, so
/// it reads at forty metres and more, and bigger toward the crest. Quiet: a
/// slow swell runs out along it, and nothing flashes.
fn lozenges(
    w: &World,
    me: usize,
    mut out: [Option<Transform>; SLOTS],
) -> [Option<Transform>; SLOTS] {
    let lit = w.harrow_hunt_way(me);
    let count = lit.iter().flatten().count().max(2) as f32;
    let player = crate::fx3(w.players[me].pos);
    for (i, (slot, at)) in out.iter_mut().zip(lit).enumerate() {
        let Some(at) = at else {
            continue;
        };
        let at = crate::fx3(at);
        let far = (at - player).xz().length().min(80.);
        let toward = i as f32 / (count - 1.);
        let swell = 0.5 + 0.5 * (w.frame as f32 / 40. - 0.45 * i as f32).sin();
        let r = (0.13 + 0.011 * far) * (0.7 + 0.45 * toward) * (0.88 + 0.12 * swell);
        *slot = Some(
            Transform::from_translation(at + Vec3::Y * (0.35 + 2.2 * r)).with_scale(Vec3::new(
                r,
                2.2 * r,
                r,
            )),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        Class, Input,
        input::{CourseWord, Travel},
        replay::Camp,
        salvage::Carry,
    };

    fn arrival(phase: Hunt) -> World {
        let mut w = World::yard([Class::Champion; 2], 0).seated(1);
        w.begin_harrow_hunt();
        w.players[0].kit = Carry::GRADUATED;
        w.bred.first_hunt = phase;
        Camp::arrival(&w, &[]).unwrap().world()
    }

    #[test]
    fn the_opening_look_and_live_graduation_face_the_lit_way() {
        let under = sim::arena::ArenaId::UNDERFALL;
        let w = arrival(Hunt::HarrowLaid);
        let yaw = graduation_yaw(under, &w, false).unwrap();
        assert!((opening_yaw(&w) - yaw).abs() < 0.001);
        // The lit way's first lights are on screen at the opening look (the
        // camera rides behind the seat, so from the seat's own feet the near
        // one may stand well off the look), and the third
        // within the camera's half field.
        let look = Vec2::from_angle(yaw);
        let me = crate::fx3(w.players[0].pos);
        let lit: Vec<_> = w.harrow_hunt_way(0).into_iter().flatten().collect();
        assert!(lit.len() >= 3);
        for at in &lit[..3] {
            let to = (crate::fx3(*at) - me).xz().normalize();
            assert!(look.dot(to) > 60f32.to_radians().cos(), "{at:?}");
        }
        let third = (crate::fx3(lit[2]) - me).xz().normalize();
        assert!(look.dot(third) > 38f32.to_radians().cos());
        assert!(w.harrow_hunt_way(0).iter().flatten().count() > 0);
        let back = (crate::fx3(w.harrow_witness()) - crate::fx3(w.players[0].pos))
            .xz()
            .normalize();
        assert!(Vec2::from_angle(road_yaw(true)).dot(back) > 0.999);
        assert_eq!(graduation_yaw(under, &w, true), None);
        assert_eq!(graduation_yaw(w.arena, &w, false), None);
    }

    /// **A first crossing opens on the east rise looking down over the camp**
    /// (the owner, 2027-01-02): due west, turned on the camp's middle, the
    /// pitch down; a reload at the bend keeps the look along the lit way.
    #[test]
    fn the_first_crossing_opens_on_the_rise_facing_the_camp() {
        let w = sim::harrow::start::recruit_arrival_start().world();
        let yaw = opening_yaw(&w);
        let to = Vec2::new(-1000. / 100. - 86., -12. + 17.).normalize();
        assert!(Vec2::from_angle(yaw).dot(to) > 0.999, "{yaw}");
        assert!(Vec2::from_angle(yaw).x < -0.95, "west, down over the camp");
        assert_eq!(opening_pitch(&w, -0.15), RISE_PITCH);
        // The bend is not the rise.
        let bend = sim::harrow::start::recruit_camp_start().world();
        assert_eq!(opening_pitch(&bend, -0.15), -0.15);
    }

    #[test]
    fn the_yard_is_visible_until_close_and_camp_is_quiet_in_lessons() {
        let mut w = arrival(Hunt::HarrowLaid);
        assert!(signals(&w, 0)[0].is_some());
        assert!(
            way_in(WayLook::Stakes, &w, 0)[LIGHTS].is_some(),
            "the crest banner ends the way"
        );
        assert!(signals_in(WayLook::Stakes, &w, 0)[1].is_none());
        assert!(
            way_in(WayLook::Lozenges, &w, 0)[LIGHTS].is_none(),
            "lozenges have no banner"
        );
        assert_eq!(prompt(&w, 0), None);
        let t = sim::harrow::TEACHER;
        w.players[0].pos = sim::V3::new(sim::arena::cm(t.x), sim::Fx::ZERO, sim::arena::cm(t.z))
            .sub(w.map_origin());
        assert_eq!(prompt(&w, 0), Some("X  Train with the captain"));
        assert!(signals(&w, 0)[0].is_none());
        w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
        assert!(w.standing_course().is_some());
        assert_eq!(prompt(&w, 0), None);
        assert_eq!(signals(&w, 0), [None, None]);
    }

    fn stand(w: &mut World, s: sim::harrow::Spot) {
        let p = sim::V3::new(
            sim::arena::cm(s.x),
            sim::Fx::from_int(30),
            sim::arena::cm(s.z),
        )
        .sub(w.map_origin());
        w.players[0].pos = sim::V3::new(p.x, w.terrain().ground_under(p), p.z);
    }

    const LOOKS: [WayLook; 3] = [WayLook::Stakes, WayLook::Lozenges, WayLook::None];

    /// Lights drawn, over both looks: zero only if neither draws any.
    fn lit(w: &World) -> usize {
        LOOKS
            .iter()
            .map(|&look| way_in(look, w, 0).iter().flatten().count())
            .sum()
    }

    #[test]
    fn the_way_is_lit_from_the_arrival_and_the_fire_and_ends_at_the_crest() {
        let mut w = arrival(Hunt::HarrowLaid);
        w.advance([Input::default()]);
        let crest = crate::fx3(w.harrow_saddle()).xz();
        for look in LOOKS {
            for spot in [sim::harrow::ROAD, sim::harrow::BY_FIRE] {
                stand(&mut w, spot);
                let lights = way_in(look, &w, 0);
                if look == WayLook::None {
                    assert!(lights.iter().all(Option::is_none), "none draws no way");
                    assert_eq!(signals_in(look, &w, 0)[1], None);
                    assert!(signals_in(look, &w, 0)[0].is_some());
                    continue;
                }
                let lit = lights.iter().flatten().count();
                assert!(lit >= 12, "{look:?} {spot:?}: {lit}");
                assert!(lights.iter().flatten().all(|t| t.scale.is_finite()));
                let first = lights.iter().flatten().next().unwrap();
                let last = lights[..LIGHTS].iter().flatten().last().unwrap();
                assert!(first.scale.y > 0.0 && last.scale.y > 0.0);
                assert!(
                    signals_in(look, &w, 0)[0].is_some(),
                    "the yard's marker stays"
                );
                match look {
                    WayLook::Stakes => {
                        // Taller the further they are; the banner is the tallest.
                        assert!(first.scale.y < last.scale.y);
                        let banner = lights[LIGHTS].unwrap();
                        assert!((banner.translation.xz() - crest).length() < 0.01);
                        assert!(
                            lights[..LIGHTS]
                                .iter()
                                .flatten()
                                .all(|t| t.scale.y < banner.scale.y)
                        );
                        assert!(signals_in(look, &w, 0)[1].is_none());
                    }
                    WayLook::None => unreachable!(),
                    WayLook::Lozenges => {
                        // The one hunt marker stands at the crest.
                        assert!(lights[LIGHTS].is_none());
                        let mark = signals_in(look, &w, 0)[1].unwrap();
                        assert!((mark.translation.xz() - crest).length() < 0.01);
                    }
                }
            }
        }
    }

    #[test]
    fn the_way_is_gone_past_the_crest_in_a_lesson_and_in_a_fight() {
        let mut w = arrival(Hunt::HarrowLaid);
        w.advance([Input::default()]);
        stand(&mut w, sim::harrow::ROAD);
        assert!(lit(&w) > 0);
        let crest = w.harrow_saddle();
        let mut v = w.clone();
        v.players[0].pos = crest;
        assert_eq!(lit(&v), 0);
        // Past it, the diamond is on the herd, not the crest.
        v.advance([Input::default()]);
        let quarry_at = sim::breed::world::stands(quarry(&v).unwrap());
        v.players[0].pos = quarry_at.add(sim::V3::new(
            sim::Fx::from_int(20),
            sim::Fx::ZERO,
            sim::Fx::ZERO,
        ));
        assert_eq!(lit(&v), 0);
        let mark = signals(&v, 0)[1].map(|m| m.translation.xz());
        assert_eq!(mark, Some(crate::fx3(quarry_at).xz()));
        let mut v = w.clone();
        v.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
        if v.standing_course().is_some() {
            assert_eq!(lit(&v), 0);
        }
        // After the kill the plate's light leads; the way is not lit.
        let mut v = w.clone();
        v.bred.first_hunt = Hunt::HarrowWon;
        assert_eq!(lit(&v), 0);
    }

    #[test]
    fn with_the_plate_held_the_way_leads_back_and_ends_in_one_marker_at_the_hunters() {
        let mut w = arrival(Hunt::HarrowPlate);
        w.advance([Input::default()]);
        stand(
            &mut w,
            sim::harrow::Spot {
                x: -13000,
                z: 5200,
                facing: 0,
                radius: 0,
            },
        );
        let hunters = crate::fx3(w.harrow_camp_hunters()).xz();
        let lit = way_in(WayLook::Stakes, &w, 0);
        assert!(lit[..LIGHTS].iter().flatten().count() > 3);
        let banner = lit[LIGHTS].expect("the banner stands at the hunters");
        assert!((banner.translation.xz() - hunters).length() < 0.01);
        assert!(signals_in(WayLook::Stakes, &w, 0)[1].is_none(), "one thing");
        let lozenges = way_in(WayLook::Lozenges, &w, 0);
        assert!(lozenges[LIGHTS].is_none());
        let mark = signals_in(WayLook::Lozenges, &w, 0)[1].expect("the diamond");
        assert!((mark.translation.xz() - hunters).length() < 0.01);
        assert!(way_in(WayLook::None, &w, 0).iter().all(Option::is_none));
        assert!(signals_in(WayLook::None, &w, 0)[1].is_none());
        // Gone at the hunters: the prompt and their crafts take over.
        w.players[0].pos = w.harrow_camp_hunters();
        assert!(way_in(WayLook::Stakes, &w, 0)[LIGHTS].is_none());
        assert!(signals_in(WayLook::Lozenges, &w, 0)[1].is_none());
    }

    #[test]
    fn a_recruit_is_offered_first_cuts_and_sent_to_the_teacher() {
        let mut w = arrival(Hunt::HarrowLaid);
        w.players[0].class = Class::Recruit;
        assert!(
            signals(&w, 0)[0].is_some(),
            "the yard's marker leads a Recruit"
        );
        let t = sim::harrow::TEACHER;
        w.players[0].pos = sim::V3::new(sim::arena::cm(t.x), sim::Fx::ZERO, sim::arena::cm(t.z))
            .sub(w.map_origin());
        assert!(sim::targets::near_teacher(&w, 0));
        assert_eq!(prompt(&w, 0), Some("X  Train with the captain"));
        assert!(signals(&w, 0)[0].is_none(), "gone at the captain");
        stand(&mut w, sim::harrow::ROAD);
        assert!(
            signals(&w, 0)[0].is_some(),
            "the marker stands until he is reached"
        );
    }

    #[test]
    fn after_the_notch_the_new_class_is_led_to_the_teacher_and_offered_the_lesson() {
        for class in sim::class::MOVERS {
            let mut w = arrival(Hunt::HarrowNotched);
            w.players[0].class = class;
            assert!(signals(&w, 0)[0].is_some(), "{class:?}: the yard's marker");
            let t = sim::harrow::TEACHER;
            w.players[0].pos =
                sim::V3::new(sim::arena::cm(t.x), sim::Fx::ZERO, sim::arena::cm(t.z))
                    .sub(w.map_origin());
            assert_eq!(
                prompt(&w, 0),
                Some("X  Train with the captain"),
                "{class:?}"
            );
            assert!(signals(&w, 0)[0].is_none());
        }
    }

    #[test]
    fn the_plate_leads_to_the_camp_hunters_and_the_prompt_is_in_reach_only() {
        use sim::harrow::camp::HUNTERS;
        let mut w = arrival(Hunt::HarrowWon);
        w.players[0].class = Class::Recruit;
        let plate = w.harrow_plate().unwrap();
        assert_eq!(prompt(&w, 0), None);
        assert!(signals(&w, 0)[1].is_some());
        w.players[0].pos = plate;
        assert_eq!(prompt(&w, 0), Some("X  Take the loose plate"));
        assert!(signals(&w, 0)[1].is_none());
        let take = Input::default().travelling(Travel::TAKE);
        w.advance([take]);
        assert_eq!(w.bred.first_hunt, Hunt::HarrowPlate);
        // Held: the light now leads to the camp's hunters, and nothing is
        // said at the plate's place.
        assert_eq!(prompt(&w, 0), None);
        let (light, at) = w.harrow_return_light(0).unwrap();
        assert_eq!(light, sim::harrow::proof::ReturnLight::Hunter);
        assert_eq!(at, w.harrow_camp_hunters());
        // At each hunter's mark the same short line, naming no class.
        for h in HUNTERS {
            let mut v = w.clone();
            let mark = sim::V3::new(
                sim::arena::cm(h.mark.x),
                sim::Fx::ZERO,
                sim::arena::cm(h.mark.z),
            )
            .sub(v.map_origin());
            v.players[0].pos = sim::V3::new(mark.x, v.terrain().ground_under(mark), mark.z);
            v.advance([Input::default()]);
            assert_eq!(v.at_camp_hunter(0), Some(h.class));
            assert_eq!(prompt(&v, 0), Some(HAND_OVER));
            assert!(!HAND_OVER.contains(h.class.name()));
            v.advance([take]);
            assert_eq!(v.players[0].class, h.class);
            assert!(v.becoming(0).is_some());
            assert_eq!(prompt(&v, 0), None);
        }
        // Out of reach it is gone.
        assert_eq!(prompt(&w, 0), None);
    }
}

//! **`--introfilm`: the intro cutscene's first pass in motion**
//! (`docs/world/intro/script.md`, Scene 2), a developer's flag and nothing a
//! player meets.
//!
//! The whole scene is a function of one number, the film's time in seconds.
//! The fighters are the game's own in a world of the flag's own, pressing real
//! buttons and put on their marks each frame; everything else is plain shapes
//! redrawn from the time. The camera is where the game's camera sits behind
//! the recruit.
//!
//! `INTRO_STILLS=3,10,...` saves one picture at each of those seconds;
//! otherwise `INTRO_FROM=<s> INTRO_TO=<s>` films a stretch at 15 pictures a
//! second. `INTRO_OUT=<prefix>` names the files (`<prefix>_00000.png`).

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use sim::input::Input as SimInput;
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, V3, World};

use super::{
    ArmsMesh, BeamMesh, BoltMesh, DiscMesh, Fighter, MainCamera, Sim, SpellMesh,
    aim_from_radians, platform,
};

const FPS: f32 = 15.0;
const LENGTH: f32 = 55.0;
/// Seats: the recruit, then the crew.
const RECRUIT: usize = 0;
const ELEM: usize = 1;
const DACE: usize = 2;
const REAVER: usize = 3;
const BLOOD: usize = 4;
const MAREN: usize = 5;
const AXE_A: usize = 6;
const AXE_B: usize = 7;
const CREW: [Class; MAX_PLAYERS] = [
    Class::Champion,
    Class::Elementalist,
    Class::Champion,
    Class::ShadowReaver,
    Class::BloodMage,
    Class::DualMage,
    Class::Champion,
    Class::BloodMage,
];
const DECK: f32 = 1.5;

pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        let number = |k: &str| platform::env_parsed::<f32>(k);
        let times: Vec<f32> = match platform::env("INTRO_STILLS") {
            Some(list) => list
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect(),
            None => {
                let from = number("INTRO_FROM").unwrap_or(0.0);
                let to = number("INTRO_TO").unwrap_or(LENGTH);
                let (a, b) = ((from * FPS).round() as u32, (to * FPS).round() as u32);
                (a..b).map(|i| i as f32 / FPS).collect()
            }
        };
        let stills = platform::env("INTRO_STILLS").is_some();
        app.insert_resource(Film {
            first: if stills {
                0
            } else {
                times.first().map_or(0, |t| (t * FPS).round() as u32)
            },
            stills,
            times,
            out: platform::env("INTRO_OUT").unwrap_or_else(|| "target/intro".into()),
            next: 0,
            waited: 0,
            frame: 0,
            t: 0.0,
        })
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(1.0 / FPS),
        ))
        .add_systems(Startup, (setup, frame_window))
        .add_systems(
            Update,
            (drive, draw, caption)
                .chain()
                .before(super::apply_poses)
                .before(super::arenas::dress),
        )
        .add_systems(
            PostUpdate,
            (camera, cast_looks, hide_arena).before(bevy::transform::TransformSystem::TransformPropagate),
        )
        .add_systems(Last, shoot);
    }
}

#[derive(Resource)]
pub struct Film {
    times: Vec<f32>,
    stills: bool,
    out: String,
    first: u32,
    next: usize,
    waited: u32,
    /// Simulation frames stepped so far.
    frame: u32,
    /// The time being drawn.
    t: f32,
}

/// Is the ordinary tick to run? Not while the film drives the world.
pub fn off(film: Option<Res<Film>>) -> bool {
    film.is_none()
}

fn frame_window(mut windows: Query<&mut Window>) {
    for mut w in &mut windows {
        w.resolution.set_scale_factor_override(Some(1.0));
        w.resolution.set(960.0, 540.0);
    }
}

// ---------------------------------------------------------------------------
// Small arithmetic
// ---------------------------------------------------------------------------

/// 0 before `a`, 1 after `b`, smooth between.
fn ramp(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn hash(a: u32, b: u32) -> f32 {
    crate::shapes::hash01(a, b, 7)
}

/// Keyframes of points, eased from one to the next.
fn keys<const N: usize>(t: f32, k: &[(f32, [f32; N])]) -> [f32; N] {
    let mut out = k[0].1;
    for w in k.windows(2) {
        if t >= w[0].0 {
            let x = ramp(t, w[0].0, w[1].0);
            out = std::array::from_fn(|i| w[0].1[i] + (w[1].1[i] - w[0].1[i]) * x);
        }
    }
    out
}

/// The direction `k` of the way round from `a` to `b`.
fn swung(a: Vec3, b: Vec3, k: f32) -> Vec3 {
    let (a, b) = (a.normalize(), b.normalize());
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(a, b), k) * a
}

fn v(a: [f32; 3]) -> Vec3 {
    Vec3::from_array(a)
}

/// How fast the cart is running, m/s.
fn speed(t: f32) -> f32 {
    16.0 * ramp(t, 27.2, 30.0) * (1.0 - ramp(t, 39.0, 46.0))
}

/// How far the country has gone past by `t`.
fn run(t: f32) -> f32 {
    let mut s = 0.0;
    let mut u = 27.0;
    while u < t {
        let d = (t - u).min(0.1);
        s += speed(u) * d;
        u += 0.1;
    }
    s
}

/// Which way the cart is swung after the tail.
fn heading(t: f32) -> f32 {
    let on = ramp(t, 28.0, 30.0) * (1.0 - ramp(t, 38.5, 41.0));
    0.24 * whip(t - 0.35) * on
}

/// The tail's whipping, -1 to 1.
fn whip(t: f32) -> f32 {
    (t * 1.55).sin() * 0.85 + (t * 0.7 + 1.0).sin() * 0.15
}

/// The knocks the deck takes: how much is left of the latest.
fn knock(t: f32) -> f32 {
    [28.3f32, 29.6, 30.4, 31.9, 33.7, 35.2, 36.1, 37.7, 38.6]
        .iter()
        .filter(|&&at| t >= at)
        .map(|&at| (-(t - at) * 7.0).exp() * if at == 33.7 { 2.6 } else { 1.0 })
        .sum::<f32>()
}

/// The running deck: two slow swells, the knocks, one lurch, and the swing.
fn motion(t: f32) -> Transform {
    let go = speed(t) / 16.0;
    // One outrigger leaves the ground and slams down.
    let up = ramp(t, 32.7, 33.4) * (1.0 - ramp(t, 33.55, 33.72));
    let k = knock(t) * go;
    let roll = go * (0.055 * (t * 1.9).sin() + 0.025 * (t * 3.1).sin()) + 0.17 * up + 0.022 * k * (t * 40.0).sin();
    let pitch = go * 0.04 * (t * 1.25 + 1.0).sin() - 0.03 * k;
    let turn = Quat::from_rotation_y(heading(t)) * Quat::from_rotation_x(roll) * Quat::from_rotation_z(pitch);
    let pivot = Vec3::new(0.0, 0.5, 0.0);
    let mut tr = Transform::from_translation(pivot - turn * pivot);
    tr.translation.y += go * 0.05 * ((t * 23.0).sin() + (t * 37.0).sin()) + 0.16 * k + 0.5 * up;
    tr.rotation = turn;
    tr
}

/// Where the whole cart is.
fn cart_at(t: f32) -> Transform {
    cart_fall(t) * motion(t)
}

/// When a seat is up on the deck.
fn aboard_at(seat: usize) -> f32 {
    [25.2, 25.6, 26.0, 26.2, 26.4, 25.8, 26.0, 26.0][seat]
}

/// The cart's going over: how it is moved, at `t`.
fn cart_fall(t: f32) -> Transform {
    let k = ramp(t, 50.6, 54.5);
    let drop = (t - 50.8).max(0.0);
    let pivot = Vec3::new(7.0, 0.0, 0.0);
    let turn = Quat::from_rotation_z(-1.15 * k) * Quat::from_rotation_x(0.35 * k);
    let mut tr = Transform::from_translation(pivot - turn * pivot);
    tr.rotation = turn;
    tr.translation += Vec3::new(3.0 * k, -1.8 * drop * drop, 0.0);
    tr
}

// ---------------------------------------------------------------------------
// The crew's marks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Mark {
    at: Vec3,
    /// What they face.
    to: Vec3,
    bits: u16,
    pitch: i16,
    air: bool,
}

/// The plate the five strike: where it is on the tail.
fn plate_at(t: f32) -> Vec3 {
    tail_point(t.min(25.0), 0.6) + Vec3::Y * tail_radius(0.6)
}

/// A press: held for a quarter second from `at`.
fn press(t: f32, at: f32, bit: u16) -> u16 {
    if t >= at && t < at + 0.25 { bit } else { 0 }
}

fn mark(seat: usize, t: f32) -> Mark {
    let plate = plate_at(t);
    let foot = Vec3::new(plate.x, 0.0, plate.z);
    let tail = tail_point(t, 0.6);
    // Where each waits through beats 1 to 3, and where aboard.
    let (station, aboard, leaves): (Vec3, Vec3, f32) = match seat {
        RECRUIT => (Vec3::new(7.0, 0.0, 9.5), Vec3::new(-2.6, DECK, 0.9), 25.2),
        ELEM => (Vec3::new(10.0, 0.0, 6.5), Vec3::new(0.0, DECK, -2.0), 25.6),
        DACE => (Vec3::new(13.0, 0.0, 7.5), Vec3::new(2.6, DECK, 2.0), 26.0),
        REAVER => (Vec3::new(11.0, 0.0, -7.0), Vec3::new(-4.5, DECK, -2.0), 26.2),
        BLOOD => (Vec3::new(10.5, 0.0, 9.0), Vec3::new(-4.8, DECK, 1.8), 26.4),
        MAREN => (Vec3::new(9.5, 0.0, 4.6), Vec3::new(1.2, DECK, 0.0), 25.8),
        AXE_A => (Vec3::new(-2.0, 0.0, -8.0), Vec3::new(5.6, DECK, 2.2), 26.0),
        _ => (Vec3::new(-4.0, 0.0, 8.0), Vec3::new(5.6, DECK, -2.2), 26.0),
    };
    let start = match seat {
        RECRUIT => Vec3::new(-10.0, 0.0, 8.5),
        _ => Vec3::new(-6.0 + seat as f32 * 0.8, 0.0, if seat % 2 == 0 { 5.0 } else { -5.0 }),
    };
    let mut m = Mark {
        at: station,
        to: tail,
        bits: 0,
        pitch: 0,
        air: false,
    };
    // Beat 1: from where the alarm found them to their stations.
    let go = if seat == RECRUIT { (2.2, 6.6) } else { (1.2 + seat as f32 * 0.15, 5.0 + seat as f32 * 0.2) };
    let mut moving: Option<Vec3> = None;
    if t < go.1 {
        let k = ramp(t, go.0, go.1);
        m.at = start.lerp(station, k);
        if t > go.0 {
            moving = Some(station);
        }
    }
    // Beat 3: in, the one big move, and out.
    let mut walking: Option<Vec3> = None;
    let mut visit = |from: f32, hit: f32, until: f32, spot: Vec3, air: bool, lift: f32| {
        let inn = ramp(t, from, hit);
        let out = ramp(t, until, until + 1.2);
        let k = inn * (1.0 - out);
        if k > 0.0 {
            m.at = station.lerp(spot, k);
            // Up and over rather than through.
            m.at.y += lift * (std::f32::consts::PI * k).sin();
            m.air = air || (lift > 0.0 && k < 0.98);
            if !air && lift == 0.0 && k > 0.03 && k < 0.97 {
                walking = Some(if out > 0.0 { station } else { spot });
            }
        }
    };
    match seat {
        DACE => {
            let spot = plate + Vec3::new(-1.4, 0.5, 1.4);
            visit(15.0, 16.1, 16.9, spot, true, 3.5);
            m.bits |= press(t, 15.9, SimInput::LEFT);
        }
        REAVER => {
            let spot = plate + Vec3::new(1.0, 0.0, -1.0);
            visit(17.1, 17.6, 18.8, spot, false, 2.0);
            m.bits |= press(t, 17.7, SimInput::LEFT) | press(t, 18.3, SimInput::RIGHT);
        }
        ELEM => {
            m.bits |= press(t, 13.3, SimInput::RIGHT);
        }
        BLOOD => {
            visit(18.6, 19.4, 20.8, foot + Vec3::new(3.0, 0.0, -7.0), false, 0.0);
            m.bits |= press(t, 19.4, SimInput::RIGHT);
        }
        MAREN => {
            visit(20.4, 21.4, 24.2, foot + Vec3::new(-6.5, 0.0, 4.0), false, 0.0);
            m.bits |= press(t, 21.8, SimInput::LEFT) | press(t, 22.6, SimInput::RIGHT);
        }
        RECRUIT => {
            visit(12.2, 13.6, 23.4, Vec3::new(11.8, 0.0, 6.2), false, 0.0);
        }
        _ => {}
    }
    moving = moving.or(walking);
    if (13.0..25.0).contains(&t) {
        m.to = plate;
    }
    // Aboard: a run and a jump onto the deck.
    if t >= leaves {
        let k = ramp(t, leaves, leaves + 1.4);
        m.at = station.lerp(aboard, k);
        m.at.y += 1.8 * (std::f32::consts::PI * k).sin();
        m.air = k > 0.05 && k < 0.95;
        if k < 1.0 {
            moving = Some(aboard);
        }
        m.to = Vec3::new(30.0, 2.0, 0.0);
    }
    // Beat 5: the axes go to the lines, and hack.
    if (seat == AXE_A || seat == AXE_B) && t > 44.0 {
        m.to = m.at + Vec3::new(3.0, 0.0, 0.0);
        for n in 0..6 {
            m.bits |= press(t, 45.0 + n as f32 * 0.75 + (seat - AXE_A) as f32 * 0.3, SimInput::LEFT);
        }
    }
    // Dace, at the last, against the falling tail.
    if seat == DACE && t > 49.0 {
        m.to = m.at + Vec3::new(4.0, 6.0, 0.0);
        m.bits |= press(t, 49.8, SimInput::LEFT);
    }
    if let Some(dest) = moving {
        if (dest - m.at).with_y(0.0).length() > 0.3 {
            m.to = dest;
            m.bits |= SimInput::W;
        }
    }
    // One or two are put on a knee by the lurch.
    if (seat == ELEM || seat == AXE_A) && (33.7..35.0).contains(&t) {
        m.bits |= SimInput::CROUCH;
    }
    // Carried with the cart.
    if t >= leaves + 1.4 {
        let f = cart_at(t);
        m.at = f.transform_point(m.at);
        m.air |= t > 50.8;
    }
    m
}

fn fx(x: f32) -> Fx {
    Fx::from_raw((x * 65536.0).round() as i32)
}

/// One simulation frame: the buttons, then everybody on their marks.
fn step(w: &mut World, frame: u32) {
    let t = frame as f32 / 60.0;
    let marks: [Mark; MAX_PLAYERS] = std::array::from_fn(|i| mark(i, t));
    let wire: [SimInput; MAX_PLAYERS] = std::array::from_fn(|i| {
        let m = &marks[i];
        let d = m.to - m.at;
        SimInput::new(m.bits).looking(aim_from_radians(d.z.atan2(d.x)), m.pitch)
    });
    w.advance(wire);
    for (i, m) in marks.iter().enumerate() {
        let p = &mut w.players[i];
        p.pos = V3::new(fx(m.at.x), fx(m.at.y), fx(m.at.z));
        if m.bits & SimInput::W == 0 {
            p.vel = V3::ZERO;
        }
        p.grounded = !m.air;
        p.health = 1000;
    }
}

fn drive(mut film: ResMut<Film>, mut sim: ResMut<Sim>) {
    if film.frame == 0 && sim.cur.frame == 0 {
        sim.cur = World::with_classes(CREW);
        sim.cur.players[RECRUIT].kit = sim::salvage::Carry::novice();
        sim.prev = sim.cur.clone();
    }
    let t = film.times.get(film.next).copied().unwrap_or(LENGTH);
    film.t = t;
    // The world is stepped forward to the time being drawn. A still earlier
    // than the one before is not asked for.
    let want = ((t * 60.0).round() as u32).max(1);
    while film.frame < want {
        sim.prev = sim.cur.clone();
        let f = film.frame;
        step(&mut sim.cur, f);
        film.frame += 1;
    }
    sim.clock.hold(1.0);
}

fn shoot(
    mut film: ResMut<Film>,
    mut commands: Commands,
    mut exit: EventWriter<AppExit>,
) {
    film.waited += 1;
    // Models, pipelines and the arena's dressing first.
    let warm = if film.next == 0 { 45 } else if film.stills { 4 } else { 1 };
    if film.next >= film.times.len() {
        if film.waited > 40 {
            exit.write(AppExit::Success);
        }
        return;
    }
    if film.waited >= warm {
        let path = format!("{}_{:05}.png", film.out, film.first + film.next as u32);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        film.next += 1;
        film.waited = 0;
    }
}

// ---------------------------------------------------------------------------
// The camera, the cast and the hidden arena
// ---------------------------------------------------------------------------

fn camera(film: Res<Film>, mut cam: Query<&mut Transform, With<MainCamera>>) {
    let t = film.t;
    // **On the ground until the cut**, watching the recruit jump up; then
    // behind them on the deck, moving as it moves.
    let cut = 26.7;
    let ride = motion(t);
    let me = if t < cut {
        mark(RECRUIT, t.min(25.2)).at
    } else {
        let rest = Vec3::new(-2.6, DECK, 0.9);
        cart_fall(t).transform_point(rest)
    };
    // Look yaw (turns from +x), pitch, distance back, height over the head.
    let [yaw, pitch, back, up] = keys(
        t,
        &[
            (0.0, [-0.34, 0.08, 4.6, 0.9]),
            (6.5, [-0.45, 0.06, 4.6, 0.9]),
            (8.0, [-1.90, 0.00, 6.5, 1.6]),
            (12.0, [-1.90, 0.00, 6.5, 1.6]),
            (13.6, [-0.66, 0.05, 4.4, 1.0]),
            (26.69, [-0.66, 0.08, 4.4, 1.0]),
            (26.7, [-0.05, -0.16, 5.2, 1.9]),
            (38.8, [-0.05, -0.16, 5.2, 1.9]),
            (40.4, [-0.05, -0.20, 5.2, 1.9]),
            (42.0, [2.90, 0.08, 5.0, 1.8]),
            (43.8, [3.05, 0.16, 5.0, 1.6]),
            (45.6, [3.12, 0.20, 5.0, 1.6]),
            (46.5, [0.00, -0.22, 6.0, 2.6]),
            (48.0, [0.00, -0.10, 5.4, 2.0]),
            (49.2, [0.05, 0.22, 5.4, 1.8]),
            (50.8, [0.00, -0.05, 5.4, 2.0]),
            (51.0, [0.00, -0.25, 5.4, 2.2]),
            (53.5, [0.00, -0.95, 5.0, 2.0]),
        ],
    );
    let ahead = Vec3::new(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos());
    let right = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
    let head = me + Vec3::Y * 1.6;
    let eye = head - ahead * back + Vec3::Y * up + right * 0.7;
    let (eye, turn) = if t < cut {
        (eye, Quat::IDENTITY)
    } else {
        (ride.transform_point(eye), ride.rotation)
    };
    let jolt = |from: f32, to: f32, a: f32| a * ramp(t, from, from + 0.2) * (1.0 - ramp(t, to - 0.4, to));
    let amp = jolt(0.3, 3.5, 0.10)
        + 0.22 * thud(t)
        + jolt(16.0, 16.9, 0.12)
        + jolt(25.3, 26.4, 0.10)
        + 0.06 * speed(t) / 16.0
        + 0.1 * knock(t) * speed(t) / 16.0
        + jolt(39.5, 45.0, 0.07)
        + 0.3 * ramp(t, SNAP - 0.02, SNAP) * (1.0 - ramp(t, SNAP, SNAP + 0.6))
        + jolt(49.6, 55.0, 0.35);
    let shake = Vec3::new(
        (t * 31.0).sin() + (t * 17.3).sin(),
        (t * 41.0).sin() + (t * 23.9).sin(),
        (t * 29.0).sin(),
    ) * amp
        * 0.5;
    for mut tr in &mut cam {
        let mut to = Transform::from_translation(eye + shake).looking_to(turn * ahead, turn * Vec3::Y);
        to.rotate_local_z(-0.45 * ramp(t, 50.8, 54.0));
        *tr = to;
    }
}

/// The recruit carries nothing: the Novice's body is the game's, without the
/// Champion's weapon. And everybody on the cart is tipped with it.
#[allow(clippy::type_complexity)]
fn cast_looks(
    film: Res<Film>,
    mut arms: Query<(&ArmsMesh, &mut Visibility)>,
    mut spells: Query<
        &mut Visibility,
        (
            Or<(With<SpellMesh>, With<DiscMesh>, With<BeamMesh>, With<BoltMesh>)>,
            Without<ArmsMesh>,
        ),
    >,
    mut bodies: Query<(&Fighter, &mut Transform)>,
) {
    for (a, mut seen) in &mut arms {
        if a.owner == RECRUIT {
            *seen = Visibility::Hidden;
        }
    }
    for mut seen in &mut spells {
        *seen = Visibility::Hidden;
    }
    let t = film.t;
    let turning = (heading(t + 0.2) - heading(t - 0.2)) / 0.4;
    let thrown = ramp(t, 33.55, 33.75) * (1.0 - ramp(t, 34.6, 35.3));
    for (f, mut tr) in &mut bodies {
        if t < aboard_at(f.0) + 1.4 {
            continue;
        }
        let mine = 0.7 + 0.6 * hash(f.0 as u32, 130);
        let lean = Quat::from_rotation_x((turning * 1.3 * mine + 0.3 * thrown * (mine - 0.6)).clamp(-0.35, 0.35))
            * Quat::from_rotation_z(-0.12 * speed(t) / 16.0 * mine - 0.3 * thrown);
        tr.rotation = cart_at(t).rotation * lean * tr.rotation;
    }
}

/// The arena the world stands in is not part of the picture, nor the game's
/// screen furniture. Everything standing still is drawn in the one paint
/// (`crate::paint`), which nothing of the film's or the fighters' is.
#[allow(clippy::type_complexity)]
fn hide_arena(
    mut scenery: Query<
        &mut Visibility,
        (
            Or<(
                With<MeshMaterial3d<crate::paint::Paint>>,
                (With<crate::arenas::Scenery>, With<Mesh3d>),
            )>,
            Without<crate::sky::Dome>,
        ),
    >,
    mut screen: Query<
        &mut Node,
        (Without<ChildOf>, Without<Black>, Without<Caption>),
    >,
) {
    for mut seen in &mut scenery {
        *seen = Visibility::Hidden;
    }
    for mut node in &mut screen {
        node.display = Display::None;
    }
}

// ---------------------------------------------------------------------------
// The set
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Form {
    Box,
    Rod,
    Spike,
    Taper,
    Ball,
    Shell,
    WaveLeft,
    WaveRight,
}

#[derive(Clone, Copy)]
#[repr(usize)]
enum Tone {
    Grass,
    Grass2,
    Dirt,
    Earth,
    Stone,
    Wood,
    DarkWood,
    Iron,
    Plate,
    Plate2,
    Belly,
    Red,
    Violet,
    Light,
    Dark,
    Line,
    Bear,
    Turf,
    Far,
    FarTurf,
    FarPlate,
    FarGrey,
    BearRim,
    Murk,
}
const TONES: usize = 24;
const COLOURS: [[f32; 4]; TONES] = [
    [0.34, 0.43, 0.21, 1.0],
    [0.40, 0.46, 0.22, 1.0],
    [0.42, 0.31, 0.20, 1.0],
    [0.24, 0.17, 0.12, 1.0],
    [0.52, 0.52, 0.55, 1.0],
    [0.52, 0.35, 0.19, 1.0],
    [0.32, 0.21, 0.13, 1.0],
    [0.25, 0.27, 0.32, 1.0],
    [0.36, 0.27, 0.40, 1.0],
    [0.47, 0.35, 0.47, 1.0],
    [0.66, 0.48, 0.40, 1.0],
    [0.80, 0.07, 0.10, 1.0],
    [0.62, 0.34, 1.0, 1.0],
    [1.0, 0.94, 0.66, 1.0],
    [0.12, 0.04, 0.22, 1.0],
    [0.82, 0.70, 0.46, 1.0],
    [0.62, 0.84, 1.0, 0.66],
    [0.28, 0.38, 0.17, 1.0],
    [0.36, 0.27, 0.20, 1.0],
    [0.34, 0.44, 0.24, 1.0],
    [0.28, 0.21, 0.33, 1.0],
    [0.27, 0.26, 0.31, 1.0],
    [0.15, 0.45, 1.0, 0.18],
    [0.02, 0.01, 0.06, 0.55],
];

#[derive(Resource)]
struct Kit {
    forms: [Handle<Mesh>; 8],
    tones: Vec<Handle<StandardMaterial>>,
    pool: Vec<Entity>,
}

#[derive(Component)]
struct Piece;

#[derive(Component)]
struct Words;
#[derive(Component)]
struct Black;
#[derive(Component)]
struct Caption;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let forms = [
        meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(10)),
        meshes.add(Cone::new(0.5, 1.0).mesh().resolution(8)),
        meshes.add(ConicalFrustum {
            radius_top: 0.41,
            radius_bottom: 0.5,
            height: 1.0,
        }.mesh().resolution(9)),
        meshes.add(Sphere::new(0.5).mesh().uv(14, 9)),
        meshes.add(shell()),
        meshes.add(wave(-1.0)),
        meshes.add(wave(1.0)),
    ];
    let tones = COLOURS
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let glow = if i == Tone::Light as usize || i == Tone::Violet as usize || i == Tone::Red as usize {
                0.6
            } else if i == Tone::Bear as usize || i == Tone::BearRim as usize {
                1.1
            } else if (Tone::Far as usize..=Tone::FarGrey as usize).contains(&i) {
                0.09
            } else {
                0.0
            };
            let base = Color::srgba(c[0], c[1], c[2], c[3]);
            let lin = base.to_linear();
            materials.add(StandardMaterial {
                base_color: base,
                emissive: LinearRgba::rgb(lin.red * glow, lin.green * glow, lin.blue * glow),
                perceptual_roughness: 0.95,
                // The waves of earth are sheets, seen from both sides.
                double_sided: true,
                cull_mode: None,
                reflectance: 0.15,
                alpha_mode: if c[3] < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
                ..default()
            })
        })
        .collect();
    commands.insert_resource(Kit {
        forms,
        tones,
        pool: Vec::new(),
    });
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(90),
        Black,
    ));
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(26.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(91),
            Caption,
        ))
        .with_child((
            Text::new(""),
            TextFont {
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::WHITE),
            TextShadow::default(),
            Words,
        ));
}

fn caption(
    film: Res<Film>,
    mut words: Query<(&mut Text, &ChildOf), With<Words>>,
    mut black: Query<&mut BackgroundColor, With<Black>>,
    mut seen: Query<&mut Visibility>,
) {
    let t = film.t;
    let line = [
        (2.0, 6.8, "MAREN: There she is. Stations. Recruit, on the cart and hold on to something."),
        (24.4, 26.4, "MAREN: Irons!"),
        (30.0, 34.0, "DACE: First notch, Recruit! Hold on to it!"),
        (44.6, 48.0, "MAREN: Cut the lines. Cut them! Axes, cut us loose!"),
    ]
    .iter()
    .find(|(a, b, _)| t >= *a && t < *b)
    .map_or("", |(_, _, s)| s);
    for (mut text, up) in &mut words {
        **text = line.to_string();
        if let Ok(mut s) = seen.get_mut(up.parent()) {
            *s = Visibility::Visible;
        }
    }
    for mut b in &mut black {
        b.0 = Color::srgba(0.0, 0.0, 0.0, ramp(t, 53.6, 54.9));
    }
}

/// The pieces of one picture.
#[derive(Default)]
struct Scene(Vec<(Form, Tone, Transform)>);

impl Scene {
    fn put(&mut self, form: Form, tone: Tone, at: Transform) {
        self.0.push((form, tone, at));
    }

    fn boxed(&mut self, tone: Tone, at: Vec3, size: Vec3, turn: Quat) {
        self.put(Form::Box, tone, Transform { translation: at, rotation: turn, scale: size });
    }

    /// A shape laid from `a` to `b`, `thick` across.
    fn bar(&mut self, form: Form, tone: Tone, a: Vec3, b: Vec3, thick: f32) {
        let d = b - a;
        let len = d.length().max(0.001);
        self.put(
            form,
            tone,
            Transform {
                translation: (a + b) * 0.5,
                rotation: Quat::from_rotation_arc(Vec3::Y, d / len),
                scale: Vec3::new(thick, len, thick),
            },
        );
    }

    fn ball(&mut self, tone: Tone, at: Vec3, size: Vec3) {
        self.put(Form::Ball, tone, Transform { translation: at, rotation: Quat::IDENTITY, scale: size });
    }
}

fn draw(
    film: Res<Film>,
    mut kit: ResMut<Kit>,
    mut commands: Commands,
    mut pieces: Query<(&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>, &mut Transform, &mut Visibility), With<Piece>>,
) {
    let t = film.t;
    let mut s = Scene::default();
    land(&mut s, t);
    tail(&mut s, t);
    cart(&mut s, t);
    moves(&mut s, t);
    irons(&mut s, t);
    the_back(&mut s, t);
    dark(&mut s, t);
    for (i, (form, tone, at)) in s.0.iter().enumerate() {
        let mesh = kit.forms[*form as usize].clone();
        let paint = kit.tones[*tone as usize].clone();
        if let Some(&e) = kit.pool.get(i) {
            if let Ok((mut m, mut p, mut tr, mut seen)) = pieces.get_mut(e) {
                m.0 = mesh;
                p.0 = paint;
                *tr = *at;
                *seen = Visibility::Visible;
            }
        } else {
            let e = commands
                .spawn((Mesh3d(mesh), MeshMaterial3d(paint), *at, Visibility::Visible, Piece))
                .id();
            kit.pool.push(e);
        }
    }
    for &e in kit.pool.iter().skip(s.0.len()) {
        if let Ok((_, _, _, mut seen)) = pieces.get_mut(e) {
            *seen = Visibility::Hidden;
        }
    }
}

/// The dark under the broken ground, coming up round the falling cart.
fn dark(s: &mut Scene, t: f32) {
    if t < 51.2 {
        return;
    }
    let cart = cart_at(t).translation.y;
    let top = -34.0 + (cart - 1.0 + 34.0) * ramp(t, 51.2, 54.2);
    for n in 0..5u32 {
        let y = top - 2.4 * n as f32 + 0.6 * (t * 2.0 + n as f32).sin();
        s.boxed(Tone::Murk, Vec3::new(26.0, y, 0.0), Vec3::new(62.0, 0.1, 60.0), Quat::IDENTITY);
    }
}

/// The plain, the trail, what grows on it, and what the running throws up.
fn land(s: &mut Scene, t: f32) {
    let gone = run(t);
    let span = 320.0;
    let wrap = |x: f32| (x - gone + 120.0).rem_euclid(span) - 120.0;
    // Ground that falls in at the end: the tiles over the hole give place to
    // a few big slabs, which tip in from its edges.
    let broken = |x: f32, z: f32| x > 5.0 && x < 48.0 && z.abs() < 24.0;
    if t > 50.2 {
        for n in 0..6u32 {
            let side = if n < 3 { -1.0f32 } else { 1.0 };
            let x = 12.0 + 14.0 * (n % 3) as f32;
            let when = 50.3 + 0.3 * hash(n, 3) + 0.25 * (n % 3) as f32;
            let d = (t - when).max(0.0);
            let turn = Quat::from_rotation_x(side * (0.45 * d * d).min(1.35)) * Quat::from_rotation_y((hash(n, 5) - 0.5) * 0.12 * d);
            let edge = Vec3::new(x, -0.9 * d * d, side * 24.0);
            let at = edge + turn * Vec3::new(0.0, -1.0, -side * 12.0);
            s.boxed(Tone::Grass, at, Vec3::new(13.6, 2.0, 23.6), turn);
            s.boxed(Tone::Earth, at - turn * Vec3::Y * 2.2, Vec3::new(12.0, 2.6, 21.0), turn);
        }
    }
    let tile = 8.0;
    for i in 0..40u32 {
        for j in 0..28u32 {
            let x = wrap(i as f32 * tile);
            let z = j as f32 * tile - 108.0;
            let n = i * 97 + j;
            let tone = if hash(i / 2, j / 2) > 0.5 { Tone::Grass } else { Tone::Grass2 };
            if broken(x, z) && t > 50.2 {
                continue;
            }
            s.boxed(tone, Vec3::new(x, -1.0 + hash(n, 1) * 0.02, z), Vec3::new(tile + 0.05, 2.0, tile + 0.05), Quat::IDENTITY);
        }
    }
    // The dark under it.
    if t > 50.0 {
        s.boxed(Tone::Dark, Vec3::new(26.0, -40.0, 0.0), Vec3::new(50.0, 1.0, 56.0), Quat::IDENTITY);
        for side in [-25.0, 25.0] {
            s.boxed(Tone::Earth, Vec3::new(26.0, -21.0, side), Vec3::new(46.0, 38.0, 1.0), Quat::IDENTITY);
        }
        s.boxed(Tone::Earth, Vec3::new(49.0, -21.0, 0.0), Vec3::new(1.0, 38.0, 50.0), Quat::IDENTITY);
        for n in 0..90u32 {
            let y = -3.0 - 34.0 * hash(n, 123);
            let z = if n % 2 == 0 { 24.0 } else { -24.0 };
            let at = Vec3::new(6.0 + 42.0 * hash(n, 124), y, z);
            s.boxed(Tone::Dirt, at, Vec3::new(3.0 + 6.0 * hash(n, 125), 0.8, 2.0), Quat::from_rotation_z(hash(n, 126) - 0.5));
        }
    }
    // A far line of broken wood, so that the plain has an edge.
    for n in 0..260u32 {
        let a = hash(n, 120) * std::f32::consts::TAU;
        let r = 125.0 + 45.0 * hash(n, 121);
        let at = Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let h = 4.0 + 9.0 * hash(n, 122);
        s.bar(Form::Spike, if n % 3 == 0 { Tone::DarkWood } else { Tone::Turf }, at, at + Vec3::Y * h, 5.0);
    }
    // The torn trail the column followed, and what lies about.
    for n in 0..170u32 {
        let x = wrap(hash(n, 10) * span);
        let z = (hash(n, 11) - 0.5) * 16.0 + 1.5;
        if broken(x, z) && t > 50.2 {
            continue;
        }
        let tone = if n % 3 == 0 { Tone::Earth } else { Tone::Dirt };
        let size = Vec3::new(1.0 + 3.0 * hash(n, 12), 0.08 + 0.3 * hash(n, 13) * hash(n, 14), 0.6 + 1.6 * hash(n, 15));
        s.boxed(tone, Vec3::new(x, 0.04, z), size, Quat::from_rotation_y(hash(n, 16) * 6.0));
    }
    // Broken trees and stones, near and far.
    for n in 0..120u32 {
        let x = wrap(hash(n, 20) * span);
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        // Nothing near while the cart stands.
        let z = side * (13.0 + hash(n, 21).powi(2) * 80.0);
        if t < 27.0 && x < 2.0 && x > -34.0 && z.abs() < 24.0 {
            continue;
        }
        let z = if t > 28.0 && n % 4 == 0 { side * (8.0 + hash(n, 22) * 3.0) } else { z };
        let foot = Vec3::new(x, 0.0, z);
        if broken(x, z) && t > 50.2 {
            continue;
        }
        if n % 5 == 4 {
            let r = 0.6 + 1.6 * hash(n, 23);
            s.boxed(Tone::Stone, foot + Vec3::Y * r * 0.25, Vec3::new(r, r * 0.7, r * 0.9), Quat::from_euler(EulerRot::XYZ, 0.3, hash(n, 24) * 6.0, 0.2));
        } else {
            let h = 2.0 + 4.5 * hash(n, 25);
            let lean = Vec3::new(hash(n, 26) - 0.5, 0.0, hash(n, 27) - 0.5) * h * 0.4;
            let top = foot + Vec3::Y * h + lean;
            s.bar(Form::Taper, Tone::DarkWood, foot, top, 0.55);
            for k in 0..3u32 {
                let from = foot.lerp(top, 0.45 + 0.18 * k as f32);
                let out = Vec3::new(hash(n, 30 + k) - 0.5, 0.35, hash(n, 40 + k) - 0.5) * 2.6;
                s.bar(Form::Rod, Tone::Wood, from, from + out, 0.16);
                if n % 3 == 0 {
                    s.ball(Tone::Turf, from + out, Vec3::new(1.5, 1.0, 1.5));
                }
            }
        }
    }
    // Tufts, which are what rush by closest.
    for n in 0..500u32 {
        let x = wrap(hash(n, 50) * span);
        let z = (hash(n, 51) - 0.5) * 70.0;
        if z.abs() < 7.0 || (broken(x, z) && t > 50.2) {
            continue;
        }
        s.put(
            Form::Spike,
            Tone::Turf,
            Transform {
                translation: Vec3::new(x, 0.25, z),
                rotation: Quat::from_rotation_z(hash(n, 52) - 0.5),
                scale: Vec3::new(0.5, 0.4 + 0.4 * hash(n, 53), 0.5),
            },
        );
    }
    // The torn ground the tail comes out of: slabs of turf heaved up round it.
    let heave = ramp(t, 0.0, 1.4);
    if t < 28.0 {
        let root = tail_point(t, 0.0).with_y(0.0);
        for n in 0..9u32 {
            let a = n as f32 / 9.0 * std::f32::consts::TAU + hash(n, 60);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let long = 3.5 + 2.5 * hash(n, 61);
            let tip = heave * (0.35 + 0.5 * hash(n, 62));
            let turn = Quat::from_rotation_arc(Vec3::X, out) * Quat::from_rotation_z(tip);
            let at = root + out * 3.2 + turn * Vec3::X * long * 0.5 - Vec3::Y * 0.4;
            s.boxed(Tone::Earth, at, Vec3::new(long, 0.8, 3.4), turn);
            s.boxed(Tone::Turf, at + turn * Vec3::Y * 0.5, Vec3::new(long, 0.25, 3.4), turn);
        }
        for n in 0..3u32 {
            let k = (t - 0.3 - n as f32 * 0.25) / 2.0;
            if (0.0..1.0).contains(&k) {
                let a = n as f32 * 2.3 + 0.7;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let at = root + out * 11.0 * k + Vec3::Y * 4.0 * k * (1.0 - k) * (6.0 + 2.0 * n as f32);
                let turn = Quat::from_rotation_arc(Vec3::X, out) * Quat::from_rotation_z(k * 4.0);
                s.boxed(Tone::Turf, at, Vec3::new(3.6, 0.35, 2.8), turn);
                s.boxed(Tone::Earth, at - turn * Vec3::Y * 0.35, Vec3::new(3.3, 0.4, 2.5), turn);
            }
        }
        for n in 0..6u32 {
            let k = (t - 0.4 - hash(n, 64)) / 1.4;
            if (0.0..1.0).contains(&k) {
                let a = hash(n, 65) * std::f32::consts::TAU;
                let at = root + Vec3::new(a.cos() * 8.0 * k, 4.0 * k * (1.0 - k) * (3.0 + 5.0 * hash(n, 66)), a.sin() * 8.0 * k);
                s.boxed(Tone::Earth, at, Vec3::splat(0.35), Quat::from_rotation_x(k * 7.0 + a));
            }
        }
    }
    // The furrows the flukes cut, and the earth curling off them.
    if t > 27.0 {
        let long = gone.min(110.0);
        let swing = cart_at(t);
        let flat = Transform::from_rotation(Quat::from_rotation_y(heading(t)));
        for side in [-1.0f32, 1.0] {
            let z = side * 5.6;
            s.put(Form::Box, Tone::Earth, flat * Transform {
                translation: Vec3::new(-4.0 - long * 0.5, 0.05, z),
                rotation: Quat::IDENTITY,
                scale: Vec3::new(long + 0.5, 0.1, 1.6),
            });
            s.put(Form::Box, Tone::Dirt, flat * Transform {
                translation: Vec3::new(-4.0 - long * 0.5, 0.2, z + side * 1.2),
                rotation: Quat::IDENTITY,
                scale: Vec3::new(long + 0.5, 0.45, 0.8),
            });
            let fast = speed(t) / 16.0;
            if fast < 0.05 {
                continue;
            }
            let wave = if side > 0.0 { Form::WaveRight } else { Form::WaveLeft };
            let crest = 1.0 + 0.55 * knock(t).min(1.6);
            for n in 0..6u32 {
                // One roll's life: up off the fluke, back past the cart, down.
                let k = (t * 1.7 + n as f32 / 6.0 + if side > 0.0 { 0.07 } else { 0.0 }).fract();
                let tall = (std::f32::consts::PI * (0.12 + 0.88 * k)).sin().max(0.0);
                let at = Transform {
                    translation: Vec3::new(6.5 - 17.0 * k, -0.9 * k * k, side * (5.0 + 2.6 * k)),
                    rotation: Quat::from_rotation_y(side * (0.1 + 0.2 * k)) * Quat::from_rotation_x(side * 0.5 * k * k),
                    scale: Vec3::new(5.5 + 2.0 * k, 3.4 * tall * fast * crest * (0.85 + 0.3 * hash(n, 72)), 2.4 + 2.2 * k),
                };
                let tone = if n % 2 == 0 { Tone::Dirt } else { Tone::Earth };
                let carried = if k < 0.3 { swing } else { flat };
                s.put(wave, tone, carried * at);
            }
            for n in 0..5u32 {
                let k = (t * (1.3 + hash(n, 72)) + hash(n, 73) + side).fract();
                let at = Vec3::new(-2.0 - 10.0 * k, 0.3 + 3.5 * k * (1.0 - k) * (2.0 + 2.0 * hash(n, 75)), z + side * (1.0 + 4.0 * k));
                s.boxed(Tone::Earth, flat * at, Vec3::splat(0.28), Quat::from_euler(EulerRot::XYZ, k * 9.0, n as f32, k * 5.0));
            }
        }
    }
}

/// When each of the five blows lands.
const BLOWS: [f32; 5] = [14.3, 16.15, 17.75, 19.9, 22.35];

/// The tail's four points at `t`: from the root in the ground to the tip.
fn tail_keys(t: f32) -> [Vec3; 4] {
    let pt = |i: usize| -> Vec3 {
        let under = [40.0, -12.0 - 3.0 * i as f32, -8.0];
        let k: [[f32; 3]; 4] = [
            [[40.0, -4.0, -10.0], [38.0, 12.0, -8.0], [28.0, 17.0, 4.0], [18.0, 9.0, 12.0]],
            [[40.0, -3.0, -10.0], [37.0, 12.0, 0.0], [26.0, 12.0, -13.0], [14.0, 6.0, -11.0]],
            [[40.0, -3.0, -8.0], [34.0, 10.0, 2.0], [23.0, 3.0, 9.0], [13.0, 2.0, -4.0]],
            [[42.0, -3.0, -13.0], [26.0, 4.0, -13.0], [16.0, 1.0, -3.0], [18.0, 1.0, 16.0]],
        ]
        .map(|key| key[i]);
        // Running ahead, the tip trailing at the irons.
        let ahead: [[f32; 3]; 4] = [
            [52.0, -5.0, 0.0],
            [40.0, 9.0, 0.0],
            [28.0, 5.0, 0.0],
            [17.0, 3.2, 0.0],
        ];
        let sunk: [[f32; 3]; 4] = [
            [52.0, -10.0, 0.0],
            [40.0, -1.0, 0.0],
            [30.0, 0.5, 0.0],
            [18.0, 0.3, 0.0],
        ];
        let mut at = v(keys(
            t,
            &[
                (0.0, under),
                (2.8, k[0]),
                (4.8, k[1]),
                (6.8, k[2]),
                (11.0, k[3]),
                (26.4, k[3]),
                (28.4, ahead[i]),
                (39.0, ahead[i]),
                (43.0, sunk[i]),
            ],
        ));
        // Whipping from side to side across the way, as it runs.
        let run = ramp(t, 27.0, 29.0) * (1.0 - ramp(t, 39.0, 43.0));
        at.z += run * [2.0, 9.0, 8.0, 4.0][i] * whip(t - i as f32 * 0.12);
        // Pinned between the columns: it strains, bucks, and jerks at each
        // of the five blows. The tip and the root most, the plate least.
        let held = ramp(t, 13.8, 14.6) * (1.0 - ramp(t, 24.6, 26.0));
        let jerk: f32 = BLOWS
            .iter()
            .filter(|&&b| t >= b)
            .map(|&b| (-(t - b) * 4.0).exp() * ((t - b) * 17.0).sin())
            .sum();
        at.y += held * [0.5, 2.2, 0.5, 4.0][i] * ((t * 3.3 + i as f32 * 1.9).sin() * 0.55 + jerk);
        at.z += held * [0.3, 1.2, 0.3, 3.5][i] * ((t * 2.1 + i as f32).sin() * 0.6 + jerk * 0.7);
        // Sweeping and writhing.
        let live = 1.0 - ramp(t, 10.0, 12.0);
        at.z += live * i as f32 * 1.3 * (t * 2.6 - i as f32 * 1.4).sin();
        at.y += live * i as f32 * 0.4 * (t * 3.7 - i as f32).sin();
        at
    };
    [pt(0), pt(1), pt(2), pt(3)]
}

fn bezier(p: [Vec3; 4], s: f32) -> Vec3 {
    let u = 1.0 - s;
    p[0] * u * u * u + p[1] * 3.0 * u * u * s + p[2] * 3.0 * u * s * s + p[3] * s * s * s
}

fn tail_point(t: f32, s: f32) -> Vec3 {
    bezier(tail_keys(t), s)
}

fn tail_radius(s: f32) -> f32 {
    2.6 - 2.0 * s * s
}

/// Fourteen plated segments along a curve, `n` naming this one's colour.
fn chain(s: &mut Scene, p: [Vec3; 4], fat: f32) {
    for n in 0..14 {
        let (a, b) = (n as f32 / 14.0, (n + 1) as f32 / 14.0);
        let (from, to) = (bezier(p, a), bezier(p, b));
        let r = tail_radius((a + b) * 0.5) * fat;
        let d = (to - from).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, d);
        let mid = (from + to) * 0.5;
        let len = (to - from).length();
        s.put(Form::Taper, Tone::Belly, Transform { translation: mid, rotation: turn, scale: Vec3::new(r * 1.75, len * 1.12, r * 1.75) });
        // The plate over its back, and a spine.
        let up = (Vec3::Y - d * d.y).normalize_or(Vec3::X);
        let side = d.cross(up);
        let face = Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up)));
        let tone = if n % 2 == 0 { Tone::Plate } else { Tone::Plate2 };
        s.boxed(tone, mid + up * r * 0.62, Vec3::new(r * 1.55, r * 0.55, len * 0.92), face);
        for k in [-1.0f32, 1.0] {
            let lean = Quat::from_axis_angle(d, -k * 0.85);
            let out = lean * up;
            s.boxed(tone, mid + out * r * 0.72, Vec3::new(r * 0.95, r * 0.42, len * 0.88), lean * face);
        }
        if n % 2 == 1 {
            s.bar(Form::Spike, Tone::Stone, mid + up * r * 0.7, mid + up * r * 1.45 - d * r * 0.3, r * 0.5);
        }
    }
    let tip = bezier(p, 1.0);
    let d = (tip - bezier(p, 0.95)).normalize_or(Vec3::Y);
    s.bar(Form::Spike, Tone::Plate, tip, tip + d * 3.0, 1.1 * fat);
}

fn tail(s: &mut Scene, t: f32) {
    if t < 48.0 {
        chain(s, tail_keys(t), 1.0 + 0.3 * ramp(t, 27.0, 29.0) * (1.0 - ramp(t, 39.0, 43.0)));
    } else {
        // Up out of the ground to one side, and down across the way.
        let k = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| v(keys(t, &[(48.0, a), (49.2, b), (50.3, c)]));
        let p = [
            k([30.0, -8.0, -34.0], [30.0, -3.0, -32.0], [30.0, -3.0, -30.0]),
            k([30.0, -10.0, -28.0], [28.0, 30.0, -34.0], [27.0, 11.0, -14.0]),
            k([30.0, -12.0, -22.0], [26.0, 38.0, -12.0], [24.0, 2.0, 2.0]),
            k([30.0, -14.0, -16.0], [22.0, 30.0, 6.0], [23.0, 0.0, 24.0]),
        ];
        let sink = -(t - 51.0).max(0.0).powi(2) * 2.0;
        chain(s, p.map(|x| x + Vec3::Y * sink), 1.15);
        // Where it hits.
        let hit = (t - 50.3) / 1.8;
        if (0.0..1.0).contains(&hit) {
            for n in 0..4u32 {
                let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                let at = Vec3::new(
                    24.0 + side * (2.0 + 9.0 * hit) + (hash(n, 80) - 0.5) * 4.0,
                    4.0 * hit * (1.0 - hit) * (5.0 + 6.0 * hash(n, 82)) + 0.5,
                    (n as f32 - 1.5) * 9.0,
                );
                let turn = Quat::from_rotation_z(-side * (0.4 + 2.0 * hit)) * Quat::from_rotation_y(hash(n, 83) - 0.5);
                s.boxed(Tone::Turf, at, Vec3::new(4.5, 0.4, 3.8), turn);
                s.boxed(Tone::Earth, at - turn * Vec3::Y * 0.5, Vec3::new(4.0, 0.7, 3.4), turn);
            }
        }
    }
}

/// When each heavy part of the opening arrives, and how hard.
const LANDINGS: [(f32, f32); 6] = [(8.7, 1.0), (9.15, 1.0), (10.2, 0.7), (11.2, 0.6), (12.3, 0.5), (13.0, 0.25)];

/// What is left of the shake of the landings.
fn thud(t: f32) -> f32 {
    LANDINGS
        .iter()
        .filter(|&&(at, _)| t >= at)
        .map(|&(at, hard)| hard * (-(t - at) * 8.0).exp())
        .sum()
}

/// When the first line parts.
const SNAP: f32 = 46.9;

/// How far the other line has bent its engine.
fn bend(t: f32) -> f32 {
    ramp(t, SNAP, SNAP + 0.5) + 0.06 * ramp(t, SNAP, SNAP + 0.3) * (t * 31.0).sin()
}

/// The turn of the bent engine about its foot.
fn bent(t: f32) -> Transform {
    let foot = Vec3::new(4.6, DECK, 1.3);
    let k = bend(t);
    let turn = Quat::from_rotation_z(-0.55 * k) * Quat::from_rotation_x(0.45 * k);
    let mut tr = Transform::from_translation(foot - turn * foot);
    tr.rotation = turn;
    tr
}

/// The cart, travelling and then opened out.
fn cart(s: &mut Scene, t: f32) {
    let fall = cart_at(t);
    let mut own = Scene::default();
    let c = &mut own;
    let level = Quat::IDENTITY;
    // Skids, hull and deck.
    for side in [-2.0f32, 2.0] {
        c.boxed(Tone::DarkWood, Vec3::new(0.0, 0.18, side), Vec3::new(14.0, 0.36, 0.5), level);
        c.bar(Form::Rod, Tone::DarkWood, Vec3::new(6.9, 0.2, side), Vec3::new(8.2, 1.0, side), 0.45);
        for x in [-5.0f32, -1.5, 2.0, 5.0] {
            c.boxed(Tone::Iron, Vec3::new(x, 0.65, side), Vec3::new(0.3, 0.7, 0.3), level);
        }
    }
    c.boxed(Tone::DarkWood, Vec3::new(0.0, 1.05, 0.0), Vec3::new(13.0, 0.5, 4.6), level);
    for n in 0..13 {
        let x = -6.0 + n as f32;
        c.boxed(Tone::Wood, Vec3::new(x, 1.38, 0.0), Vec3::new(0.93, 0.24, 5.0), level);
    }
    for side in [-2.45f32, 2.45] {
        c.boxed(Tone::Iron, Vec3::new(0.0, 1.32, side), Vec3::new(13.2, 0.3, 0.16), level);
        for x in [-6.0f32, -3.0] {
            c.boxed(Tone::Wood, Vec3::new(x, 1.95, side), Vec3::new(0.18, 1.0, 0.18), level);
        }
        c.boxed(Tone::Wood, Vec3::new(-4.5, 2.45, side), Vec3::new(3.2, 0.14, 0.14), level);
    }
    // The outriggers: stowed upright against the sides, swung out and dropped.
    for side in [-1.0f32, 1.0] {
        // Slow to start, falling at the last, and a bounce.
        let lands = if side < 0.0 { 8.7 } else { 9.15 };
        let fallen = ((t - (lands - 1.3)) / 1.3).clamp(0.0, 1.0);
        let since = (t - lands).max(0.0);
        let bounce = (-since * 5.0).exp() * (since * 11.0).sin().abs();
        let out = fallen * fallen * fallen - 0.09 * bounce;
        let hinge = Vec3::new(0.0, 1.1, side * 2.55);
        for x in [-4.0f32, 3.0] {
            let h = hinge + Vec3::X * x;
            let tip_up = h + Vec3::new(0.0, 2.3, side * 0.3);
            let tip_down = h + Vec3::new(0.0, -0.9, side * 3.2);
            let dir = swung(tip_up - h, tip_down - h, out);
            c.bar(Form::Box, Tone::Iron, h, h + dir * 3.3, 0.32);
        }
        let up = hinge + Vec3::new(-0.5, 2.3, side * 0.3);
        let down = Vec3::new(-0.5, 0.2, side * 5.8);
        let at = up.lerp(down, out) + Vec3::Y * (std::f32::consts::PI * out.clamp(0.0, 1.0)).sin() * 1.2;
        c.boxed(Tone::DarkWood, at, Vec3::new(10.0, 0.4, 0.7), level);
        c.bar(Form::Rod, Tone::DarkWood, at + Vec3::X * 4.9, at + Vec3::new(6.2, 0.8, 0.0), 0.5);
    }
    // The flukes, ploughs folded down from under the hull.
    let fluke = ramp(t, 9.0, 10.2);
    for side in [-1.0f32, 1.0] {
        let hinge = Vec3::new(-2.0, 1.0, side * 2.6);
        let dir = swung(Vec3::new(0.0, 1.0, side * 0.15), Vec3::new(-0.45, -0.55, side * 1.1), fluke);
        c.bar(Form::Box, Tone::Iron, hinge, hinge + dir * 2.0, 0.45);
        let turn = Quat::from_rotation_arc(Vec3::Y, dir);
        c.put(Form::Spike, Tone::Iron, Transform { translation: hinge + dir * 2.6, rotation: turn, scale: Vec3::new(1.9, 1.8, 0.5) });
    }
    // The engines: the first rises, the second unfolds beside it.
    for (side, up, fold) in [
        (-1.3f32, ramp(t, 10.0, 11.2), 1.0),
        (1.3, ramp(t, 11.2, 12.2), ramp(t, 11.2, 12.4)),
    ] {
        let first = c.0.len();
        let base = Vec3::new(4.6, DECK, side * fold);
        let pivot = base + Vec3::Y * (0.35 + 1.15 * up);
        c.bar(Form::Taper, Tone::Iron, base, pivot, 0.8);
        let fwd = Vec3::new(1.0, 0.18 * up, 0.0).normalize();
        c.bar(Form::Box, Tone::DarkWood, pivot - fwd * 1.1, pivot + fwd * 2.0, 0.38);
        let nose = pivot + fwd * 1.7;
        // The bow's arms, folded back until it is up.
        for k in [-1.0f32, 1.0] {
            let end = nose + Vec3::new(-0.6 - 0.9 * (1.0 - up), 0.0, k * (0.25 + 1.15 * up));
            c.bar(Form::Box, Tone::Iron, nose, end, 0.16);
            c.bar(Form::Rod, Tone::Line, end, pivot - fwd * 0.4, 0.07);
        }
        // Loaded until it fires.
        if t < 25.4 {
            c.bar(Form::Rod, Tone::Stone, nose - fwd * 1.0, nose + fwd * 1.1, 0.14);
            c.bar(Form::Spike, Tone::Iron, nose + fwd * 1.1, nose + fwd * 1.8, 0.42);
        }
        if side > 0.0 && t > SNAP {
            for piece in &mut c.0[first..] {
                piece.2 = bent(t) * piece.2;
            }
        }
    }
    // The line drums.
    let free = ramp(t, 12.2, 13.0);
    for side in [-1.4f32, 1.4] {
        let at = Vec3::new(1.6, DECK + 0.75, side);
        let spin = Quat::from_rotation_z(-free * 2.0 - run(t) * 0.3 - ramp(t, 25.4, 26.4) * 20.0);
        let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        c.put(Form::Rod, Tone::Line, Transform { translation: at, rotation: spin * lie, scale: Vec3::new(1.0, 0.9, 1.0) });
        for k in [-0.5f32, 0.5] {
            c.put(Form::Rod, Tone::Iron, Transform { translation: at + Vec3::Z * k, rotation: spin * lie, scale: Vec3::new(1.45, 0.12, 1.45) });
            c.boxed(Tone::Iron, at + Vec3::new(0.0, 0.0, k * 1.15), Vec3::new(1.3, 0.16, 0.1), spin);
        }
    }
    let dip = Vec3::Y * -0.22 * thud(t) * (t * 26.0).cos();
    for (form, tone, mut at) in own.0 {
        at.translation += dip;
        s.put(form, tone, fall * at);
    }
    for (lands, side) in [(8.7f32, -1.0f32), (9.15, 1.0)] {
        let k = (t - lands) / 0.7;
        if (0.0..1.0).contains(&k) {
            for n in 0..6u32 {
                let x = -4.5 + 1.8 * n as f32;
                let at = Vec3::new(x, 0.2 + 2.4 * k * (1.0 - k) * (1.0 + hash(n, 140)), side * (6.2 + 2.0 * k));
                s.boxed(Tone::Dirt, at, Vec3::splat(0.45 * (1.0 - k)), Quat::from_rotation_x(k * 6.0 + n as f32));
            }
        }
    }
}

/// The five moves' own shapes, and the plate they open.
fn moves(s: &mut Scene, t: f32) {
    if !(13.0..27.0).contains(&t) {
        return;
    }
    let plate = plate_at(t);
    let along = (tail_point(t.min(25.0), 0.65) - tail_point(t.min(25.0), 0.55)).with_y(0.0).normalize_or(Vec3::Z);
    let across = Vec3::new(along.z, 0.0, -along.x);
    let face = Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(along), Vec3::Y, along));
    // The columns, up either side and pinning it; gone when it tears free.
    let rise = ramp(t, 13.4, 14.3);
    if t < 26.8 {
        let burst = ramp(t, 26.2, 26.8);
        for k in [-1.0f32, 1.0] {
            // The columns stand where they came up, whatever the tail does.
            let foot = (plate_at(13.0) + across * k * 3.9 - along * 1.2 * k).with_y(0.0);
            let top = foot + Vec3::Y * (-6.0 + 11.0 * rise) * (1.0 - 0.6 * burst);
            let lean = -across * k * 1.1 * rise + across * k * 4.0 * burst;
            s.bar(Form::Taper, Tone::Stone, foot - Vec3::Y * 1.0, top + lean, 2.1);
            s.ball(Tone::Stone, top + lean, Vec3::new(2.0, 1.1, 2.0));
        }
    }
    // The plate: cracked, levered, held, off.
    let lift = ramp(t, 18.2, 18.9) * 0.3 + ramp(t, 20.0, 20.7) * 0.5;
    let off = ramp(t, 23.2, 24.8);
    let at = plate + Vec3::Y * (0.15 + lift + 6.0 * off - 7.0 * off * off) + across * 7.0 * off;
    let turn = Quat::from_axis_angle(along, -0.1 * lift - 4.0 * off) * face;
    s.boxed(Tone::Stone, at, Vec3::new(3.0, 0.5, 3.2), turn);
    s.boxed(Tone::Plate2, at + turn * Vec3::Y * 0.3, Vec3::new(2.3, 0.25, 2.5), turn);
    if t > 16.1 {
        // The crack, and the soft of it showing once the plate is up.
        let mut prev = at + turn * Vec3::new(-1.2, 0.46, -1.6);
        for n in 1..7u32 {
            let next = at + turn * Vec3::new(-1.2 + 0.4 * n as f32 + (hash(n, 90) - 0.5), 0.46, -1.6 + 0.53 * n as f32);
            s.bar(Form::Box, Tone::Dark, prev, next, 0.2);
            prev = next;
        }
    }
    if t > 23.3 {
        s.boxed(Tone::Red, plate - Vec3::Y * 0.1, Vec3::new(2.4, 0.3, 2.6), face);
    }
    // The bear over Dace, swinging with him.
    let bear = ramp(t, 15.2, 15.6) * (1.0 - ramp(t, 16.8, 17.3));
    if bear > 0.0 {
        let dace = mark(DACE, t).at;
        the_bear(s, dace, plate - dace, bear, ramp(t, 15.8, 16.25));
    }
    // The blade's cut.
    if (17.75..18.05).contains(&t) || (18.35..18.65).contains(&t) {
        s.bar(Form::Spike, Tone::Violet, plate + Vec3::new(-1.5, 2.4, 0.8), plate + Vec3::new(0.6, 0.2, -0.4), 0.45);
        s.bar(Form::Spike, Tone::Violet, plate + Vec3::new(1.2, 2.0, 1.0), plate + Vec3::new(-0.2, 0.2, -0.2), 0.3);
    }
    // Red spikes up through the crack.
    let spikes = ramp(t, 19.6, 20.2) * (1.0 - ramp(t, 23.6, 24.4));
    if spikes > 0.0 {
        for n in 0..9u32 {
            let base = plate + along * (hash(n, 91) - 0.5) * 2.8 + across * (hash(n, 92) - 0.5) * 2.0 - Vec3::Y * 0.6;
            let tip = base + Vec3::new(hash(n, 93) - 0.5, 1.4 + 1.6 * hash(n, 94), hash(n, 95) - 0.5) * spikes;
            s.bar(Form::Spike, Tone::Red, base, tip, 0.45);
        }
    }
    // The lance of light and dark, from behind her, into the opening.
    if (22.0..23.6).contains(&t) {
        let from = mark(MAREN, t).at + Vec3::Y * 2.6;
        let reach = ramp(t, 22.0, 22.35);
        let end = from.lerp(plate + Vec3::Y * 0.3, reach);
        let thick = 1.0 * (1.0 - ramp(t, 23.2, 23.6));
        s.bar(Form::Rod, Tone::Light, from, end, thick);
        for n in 0..16u32 {
            let k = n as f32 / 16.0 * reach;
            let a = n as f32 * 1.1 - t * 14.0;
            let p = from.lerp(plate, k) + Vec3::new(0.0, a.cos(), a.sin()) * thick;
            s.ball(Tone::Dark, p, Vec3::splat(0.55 * thick));
        }
        if reach >= 1.0 {
            s.ball(Tone::Light, plate, Vec3::splat(2.6 * thick));
        }
    }
}

/// A bear of pale light standing over somebody.
fn the_bear(s: &mut Scene, at: Vec3, toward: Vec3, size: f32, swing: f32) {
    let f = toward.with_y(0.0).normalize_or(Vec3::X);
    let r = Vec3::new(-f.z, 0.0, f.x);
    let k = size * 1.25;
    let first = s.0.len();
    let p = |x: f32, y: f32, z: f32| at - f * 1.2 + (r * x + Vec3::Y * y + f * z) * k;
    s.ball(Tone::Bear, p(0.0, 2.6, 0.0), Vec3::new(2.8, 3.4, 2.4) * k);
    s.ball(Tone::Bear, p(0.0, 4.8, 0.5), Vec3::splat(1.6) * k);
    s.ball(Tone::Bear, p(0.0, 4.6, 1.3), Vec3::splat(0.8) * k);
    for side in [-1.0f32, 1.0] {
        s.ball(Tone::Bear, p(side * 0.65, 5.6, 0.4), Vec3::splat(0.55) * k);
        let shoulder = p(side * 1.3, 3.5, 0.2);
        let paw = p(side * 1.6, 5.8 - 3.8 * swing, 0.6 + 2.6 * swing);
        s.bar(Form::Taper, Tone::Bear, shoulder, paw, 0.9 * k);
        s.ball(Tone::Bear, paw, Vec3::splat(1.2) * k);
        s.bar(Form::Taper, Tone::Bear, p(side * 0.8, 1.6, 0.0), p(side * 1.0, -0.2, 0.3), 1.0 * k);
    }
    // Its blue edge: the same shapes a little larger.
    for i in first..s.0.len() {
        let (form, _, mut at) = s.0[i];
        at.scale *= 1.16;
        s.put(form, Tone::BearRim, at);
    }
}

/// The two irons and the lines behind them.
fn irons(s: &mut Scene, t: f32) {
    if t > 49.0 {
        // Dace's bear, thrown up against the falling tail.
        let k = ramp(t, 49.6, 50.4) * (1.0 - ramp(t, 52.4, 53.4));
        if k > 0.0 {
            let dace = mark(DACE, t).at;
            the_bear(s, dace + Vec3::new(2.0, 1.0 + 4.0 * ramp(t, 49.8, 50.6), 0.0), Vec3::X, k * 1.6, 0.0);
        }
    }
    if t < 25.4 {
        return;
    }
    let fall = cart_at(t);
    for (n, (side, spot)) in [(-1.3f32, 0.72), (1.3, 0.84)].into_iter().enumerate() {
        let muzzle = Vec3::new(6.4, DECK + 1.75, side);
        let muzzle = if side > 0.0 && t > SNAP { bent(t).transform_point(muzzle) } else { muzzle };
        let socket = tail_point(t, spot) + Vec3::new(0.0, tail_radius(spot) * 0.6, side * 0.7);
        let fly = ramp(t, 25.4 + n as f32 * 0.25, 26.1 + n as f32 * 0.25);
        let head = fall.transform_point(muzzle).lerp(socket, fly) + Vec3::Y * 2.0 * (std::f32::consts::PI * fly).sin();
        let dir = (head - fall.transform_point(muzzle)).normalize_or(Vec3::X);
        s.bar(Form::Rod, Tone::Stone, head - dir * 2.2, head, 0.22);
        for k in [-0.5f32, 0.5] {
            s.bar(Form::Spike, Tone::Iron, head - dir * 0.2, head - dir * 1.1 + Vec3::new(0.0, 0.3, k), 0.3);
        }
        let from = fall.transform_point(muzzle);
        let drum = fall.transform_point(Vec3::new(1.6, DECK + 1.25, side * 1.08));
        s.bar(Form::Rod, Tone::Line, drum, from, 0.22);
        // The first of the two parts under the axes, and whips back over the
        // deck; the other holds, and bends its engine.
        if n == 0 && t >= SNAP {
            let age = t - SNAP;
            let long = 13.0 * (age / 0.35).min(1.0);
            let fallen = ramp(age, 0.45, 1.5);
            let point = |k: f32| {
                let back = long * k;
                let high = (std::f32::consts::PI * k).sin() * 4.2 * (1.0 - fallen) + (k * 11.0 - age * 22.0).sin() * 0.9 * k * (1.0 - fallen);
                let y = (DECK + 1.75) * (1.0 - fallen) + (DECK + 0.25) * fallen + high;
                let z = -1.3 - 3.2 * k + (k * 8.0 - age * 18.0).cos() * 1.1 * k * (1.0 - fallen);
                fall.transform_point(Vec3::new(6.4 - back, y, z))
            };
            for i in 0..18 {
                s.bar(Form::Rod, Tone::Line, point(i as f32 / 18.0), point((i + 1) as f32 / 18.0), 0.36);
            }
            if age < 0.3 {
                s.ball(Tone::Light, from, Vec3::splat(3.0 * (1.0 - age / 0.3)));
            }
            // What is left on the iron drops away.
            let k = ramp(age, 0.0, 0.8);
            s.bar(Form::Rod, Tone::Line, head - dir * 1.8, (head - dir * (1.8 + 9.0 * (1.0 - k))).with_y(0.2 + head.y * (1.0 - k)), 0.26);
        } else {
            let strain = if t > SNAP { 0.48 } else { 0.26 };
            s.bar(Form::Rod, Tone::Line, from, head - dir * 1.8, strain);
        }
    }
}

/// The rest of it: the back, the same beast as the tail, along one long
/// curved ridge, and the ground going up on both sides.
fn the_back(s: &mut Scene, t: f32) {
    if t <= 39.6 {
        return;
    }
    let rise = 0.12 + 0.88 * ((t - 39.6) / 8.4).clamp(0.0, 1.0);
    let spot = |u: f32| Vec3::new(-150.0 + 14.0 * u * u, 0.0, 165.0 * u);
    for n in 0..11u32 {
        let u = (n as f32 - 5.0) / 5.3;
        let h = 108.0 * (1.0 - 0.68 * u * u);
        let along = (spot(u + 0.05) - spot(u - 0.05)).normalize();
        let turn = Quat::from_rotation_arc(Vec3::Z, along) * Quat::from_rotation_x(-0.2);
        // Each slides against its neighbours and heaves.
        let slide = along * 5.0 * (t * 0.9 + n as f32 * 2.3).sin();
        let heave = 3.0 * (t * 1.7 + n as f32 * 1.3).sin();
        let at = spot(u) + slide + Vec3::Y * (-h - 6.0 + (h + 6.0) * rise + heave);
        let tone = if n % 2 == 0 { Tone::FarPlate } else { Tone::FarGrey };
        s.put(Form::Shell, Tone::Dark, Transform { translation: at + turn * Vec3::new(0.0, -1.0, -3.0), rotation: turn, scale: Vec3::new(46.0, h, 46.0) });
        s.put(Form::Shell, tone, Transform { translation: at, rotation: turn, scale: Vec3::new(44.0, h, 46.0) });
        // Rows lower on the near flank, lapping like roof tiles.
        for (row, high) in [(1.0f32, 0.66f32), (2.0, 0.36)] {
            let other = if (n + row as u32) % 2 == 0 { Tone::FarPlate } else { Tone::FarGrey };
            let low = at + turn * Vec3::new(10.0 * row, 0.0, 14.0 * row) - slide * 0.6;
            let tilt = turn * Quat::from_rotation_z(-0.1 * row);
            s.put(Form::Shell, Tone::Dark, Transform { translation: low + tilt * Vec3::new(0.0, -0.8, -2.5), rotation: tilt, scale: Vec3::new(33.0, h * high, 34.0) });
            s.put(Form::Shell, other, Transform { translation: low, rotation: tilt, scale: Vec3::new(31.0, h * high, 34.0) });
        }
        let crest = at + turn * Vec3::new(0.0, h * 0.95, -6.0);
        s.bar(Form::Spike, Tone::Far, crest, crest + turn * Vec3::new(0.0, h * 0.09, -8.0), 6.0);
        // Turf in sheets and whole trees coming off it, small beside it.
        for k in 0..5u32 {
            let seed = n * 5 + k;
            let fall = ((t - 40.0) * (0.16 + 0.1 * hash(seed, 150)) + hash(seed, 151)).fract();
            let z = (hash(seed, 152) - 0.5) * 34.0;
            let high = (h * rise - 6.0).max(4.0);
            let from = Vec3::new(spot(u).x + 30.0 + 18.0 * fall, high * (0.35 + 0.55 * hash(seed, 153)) * (1.0 - fall * fall), spot(u).z + z);
            let turn = Quat::from_euler(EulerRot::XYZ, fall * 2.0 * (hash(seed, 154) - 0.5), hash(seed, 155) * 6.0, fall * 2.5);
            if k < 2 {
                s.boxed(Tone::FarTurf, from, Vec3::new(9.0, 1.0, 7.0), turn);
                s.boxed(Tone::Far, from - turn * Vec3::Y, Vec3::new(8.0, 1.0, 6.0), turn);
            } else {
                let top = from + turn * Vec3::Y * 5.0;
                s.bar(Form::Rod, Tone::DarkWood, from, top, 0.8);
                s.ball(Tone::FarTurf, top, Vec3::splat(3.4));
            }
        }
    }
    // Both sides of the furrow: more of it breaking up through torn turf.
    for side in [-1.0f32, 1.0] {
        for n in 0..12u32 {
            let x = -100.0 + n as f32 * 20.0;
            let z = side * (72.0 + 10.0 * hash(n, 110));
            let h = 22.0 + 18.0 * hash(n, 111);
            let late = ramp(t, 39.8 + 2.0 * hash(n, 112), 48.0);
            let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(-0.16 + 0.1 * (hash(n, 113) - 0.5));
            let at = Vec3::new(x, -h - 2.0 + (h + 1.0) * late, z);
            let tone = if n % 2 == 0 { Tone::FarPlate } else { Tone::FarGrey };
            s.put(Form::Shell, Tone::Dark, Transform { translation: at + turn * Vec3::new(0.0, -0.6, -2.0), rotation: turn, scale: Vec3::new(38.0, h, 27.0) });
            s.put(Form::Shell, tone, Transform { translation: at, rotation: turn, scale: Vec3::new(36.0, h, 27.0) });
            // The turf torn: sheets still lying on the near flank and the foot.
            for k in 0..3u32 {
                let a = 0.25 + 0.5 * k as f32 * hash(n, 160 + k);
                let slid = ramp(t, 43.0 + 2.0 * hash(n, 165 + k), 49.0) * 0.2;
                let a = (a - slid).max(0.08);
                let inward = -side;
                let p = Vec3::new(x + (hash(n, 170 + k) - 0.5) * 16.0, at.y + h * a.sin() * 1.02, z + inward * 18.5 * a.cos());
                let lie = Quat::from_rotation_x(side * (1.35 - a)) * Quat::from_rotation_y(hash(n, 175 + k) - 0.5);
                s.boxed(Tone::FarTurf, p, Vec3::new(8.0, 0.8, 6.0), lie);
                if k == 0 {
                    s.bar(Form::Rod, Tone::DarkWood, p, p + lie * Vec3::Y * 5.0, 0.7);
                }
            }
        }
    }
}

/// A plate of the back, or a swell of ground: an arch over `z` from -0.5 to
/// 0.5, one across and one high, narrower at its far end so that it laps under
/// the next, in flat facets.
fn shell() -> Mesh {
    let across = 8;
    let at = |i: usize, j: usize| {
        let a = std::f32::consts::PI * i as f32 / across as f32;
        let (z, k) = [(-0.5, 0.78), (-0.2, 0.95), (0.2, 1.0), (0.5, 0.72)][j];
        Vec3::new(0.5 * a.cos() * k, a.sin() * k, z)
    };
    let mut points = Vec::new();
    for i in 0..across {
        for j in 0..3 {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            points.extend([a, b, c, a, c, d]);
        }
    }
    // Both ends closed.
    for (j, flip) in [(0, false), (3, true)] {
        let z = if flip { 0.5 } else { -0.5 };
        let mid = Vec3::new(0.0, 0.0, z);
        for i in 0..across {
            let (a, b) = (at(i, j), at(i + 1, j));
            points.extend(if flip { [mid, a, b] } else { [mid, b, a] });
        }
    }
    faceted(points)
}

/// The bow wave of earth off a fluke, `side` -1 or 1: from `x` 0 back to -1,
/// rising off the ground, going out and curling over.
fn wave(side: f32) -> Mesh {
    let long = [(0.0, 0.25, 0.3), (-0.12, 0.9, 0.7), (-0.35, 1.0, 1.0), (-0.65, 0.7, 1.15), (-1.0, 0.08, 1.25)];
    let curl = [(0.0, 0.0), (0.28, 0.55), (0.55, 0.95), (0.85, 1.0), (1.05, 0.72), (1.0, 0.45)];
    let at = |i: usize, j: usize| {
        let (x, tall, wide) = long[i];
        let (z, y): (f32, f32) = curl[j];
        Vec3::new(x, y * tall, side * z * wide)
    };
    let mut points = Vec::new();
    for i in 0..long.len() - 1 {
        for j in 0..curl.len() - 1 {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            if side > 0.0 {
                points.extend([a, b, c, a, c, d]);
            } else {
                points.extend([a, c, b, a, d, c]);
            }
        }
    }
    faceted(points)
}

fn faceted(points: Vec<Vec3>) -> Mesh {
    use bevy::render::mesh::PrimitiveTopology;
    use bevy::render::render_asset::RenderAssetUsages;
    let uvs = vec![[0.0f32, 0.0]; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_computed_flat_normals()
}

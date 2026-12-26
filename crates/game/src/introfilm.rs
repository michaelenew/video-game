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
    ArmsMesh, BeamMesh, BoltMesh, DiscMesh, Fighter, MainCamera, ScytheMesh, Sim, SpellMesh,
    WingSpanMesh, aim_from_radians, platform,
};

const FPS: f32 = 30.0;
const LENGTH: f32 = 36.2;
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

#[path = "introcut.rs"]
mod introcut;

pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        let number = |k: &str| platform::env_parsed::<f32>(k);
        let whole = if introcut::on() {
            introcut::length()
        } else {
            LENGTH
        };
        let sheet = introcut::on() && platform::env("INTRO_SHEET").is_some();
        let times: Vec<f32> = match platform::env("INTRO_STILLS").or_else(|| {
            sheet.then(|| {
                introcut::middles()
                    .iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            })
        }) {
            Some(list) => list
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect(),
            None => {
                let from = number("INTRO_FROM").unwrap_or(0.0);
                let to = number("INTRO_TO").unwrap_or(whole);
                let (a, b) = ((from * FPS).round() as u32, (to * FPS).round() as u32);
                (a..b).map(|i| i as f32 / FPS).collect()
            }
        };
        let stills = platform::env("INTRO_STILLS").is_some() || sheet;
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
            shot: None,
        })
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(1.0 / FPS),
        ))
        .init_non_send_resource::<Play>()
        .add_systems(Startup, (setup, frame_window, introcut::lights))
        .add_systems(Update, introcut::tint)
        .add_systems(
            Update,
            (drive, draw, caption)
                .chain()
                .before(super::apply_poses)
                .before(super::arenas::dress),
        )
        .add_systems(
            PostUpdate,
            (
                (camera, cast_looks, limbs, introcut::eye).chain(),
                hide_arena,
                own_words,
                lantern,
            )
                .before(bevy::transform::TransformSystem::TransformPropagate),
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
    /// The action's time being drawn.
    t: f32,
    /// Which shot of the cut is on, and how far through it.
    shot: Option<(usize, f32)>,
}

/// Is the ordinary tick to run? Not while the film drives the world.
pub fn off(film: Option<Res<Film>>) -> bool {
    film.is_none()
}

fn frame_window(mut windows: Query<&mut Window>) {
    for mut w in &mut windows {
        w.resolution.set_scale_factor_override(Some(1.0));
        if platform::env("INTRO_BIG").is_some() {
            w.resolution.set(960.0, 540.0);
        } else {
            w.resolution.set(640.0, 360.0);
        }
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

/// The cart's going over is written in the first pass's times (48 to 55);
/// these carry the flowing film's time on to them, and likewise the opening
/// and the irons.
fn warp(t: f32) -> f32 {
    piece(
        t,
        &[
            (0.0, 6.0),
            (2.0, 7.2),
            (8.5, 13.0),
            (9.0, 25.4),
            (11.0, 27.4),
            (22.0, 39.0),
            (27.0, 46.9),
            (29.0, 48.0),
            (37.0, 55.0),
        ],
    )
}

/// The same for the five moves' own shapes (first pass: 13 to 27).
fn warp_moves(t: f32) -> f32 {
    piece(
        t,
        &[
            (0.0, 10.0),
            (4.0, 12.5),
            (4.3, 13.4),
            (4.9, 14.3),
            (5.6, 16.15),
            (6.4, 17.75),
            (7.2, 19.8),
            (8.2, 22.3),
            (8.7, 23.2),
            (9.4, 25.0),
            (10.2, 26.4),
            (11.0, 27.0),
            (37.0, 53.0),
        ],
    )
}

/// Straight lines between points of (now, then).
fn piece(t: f32, k: &[(f32, f32)]) -> f32 {
    let mut out = k[0].1;
    for w in k.windows(2) {
        if t >= w[0].0 {
            out = w[0].1 + (w[1].1 - w[0].1) * ((t - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    out
}

/// How fast the cart is running, m/s: hauled in the column, stopped, jerked
/// away, slowing but never standing.
fn speed(t: f32) -> f32 {
    let hauled = 6.0 * (1.0 - ramp(t, 1.6, 2.8));
    let dragged = 20.6
        * ramp(t, 10.0, 11.8)
        * (1.0 - 0.7 * ramp(t, 21.0, 27.0))
        * (1.0 - ramp(t, 29.5, 31.5));
    hauled + dragged
}

/// How far the country has gone past by `t`.
fn run(t: f32) -> f32 {
    let frames = (t * 60.0).round() as u32;
    (0..frames).map(|f| speed(f as f32 / 60.0) / 60.0).sum()
}

/// **Where the country is in the picture at `t`**: a point of the country (the
/// cart sets out from x = 0 along z = 0) goes through this to be drawn. The
/// cart stands still in the picture and the country goes by under it.
#[allow(dead_code)] // For what else is drawn in the country.
pub fn country(t: f32) -> Transform {
    Transform::from_translation(ORIGIN - Vec3::X * run(t))
}

/// The tail's blows on the ground: (time, x, z), x and z in the country's
/// metres. It bursts out at `ROOT` at 1.8 s.
pub const SLAMS: [(f32, f32, f32); 6] = [
    (4.25, 21.0, 12.5),
    (13.2, 77.0, 0.8),
    (15.9, 133.0, -1.3),
    (18.6, 189.0, 0.4),
    (20.7, 232.0, 0.0),
    (31.6, 346.0, 24.0),
];
/// The furrows those blows leave: `SLAMS` has where the tip lands, these the
/// middle of the length that strikes.
const FURROWS: [super::introland::Slam; 6] = {
    const fn on_the_run(at: f32, x: f32, z: f32) -> super::introland::Slam {
        super::introland::Slam {
            at,
            x: x + 9.0,
            z,
            yaw: 0.0,
            long: 20.0,
        }
    }
    [
        super::introland::Slam {
            at: 4.25,
            x: 31.0,
            z: 9.0,
            yaw: 2.75,
            long: 24.0,
        },
        on_the_run(13.2, 77.0, 0.8),
        on_the_run(15.9, 133.0, -1.3),
        on_the_run(18.6, 189.0, 0.4),
        on_the_run(20.7, 232.0, 0.0),
        on_the_run(31.6, 346.0, 24.0),
    ]
};

/// When the rest of it comes up out of the ground, from the tail's root on
/// round the bowl.
const REVEAL: (f32, f32) = (22.5, 30.0);

/// The one long body, that far out of the ground at `t`.
fn reveal(t: f32) -> Option<super::introland::Reveal> {
    let u = (t - REVEAL.0) / (REVEAL.1 - REVEAL.0);
    let root = |t: f32| (tail_point(t, 0.0) + Vec3::X * run(t)).with_y(0.0);
    (u > 0.0).then(|| super::introland::Reveal {
        from: root(t),
        anchor: root(REVEAL.0),
        u: u.min(1.0),
    })
}

/// The tail's root in the country, from the burst until it tears free.
pub const ROOT: (f32, f32) = (54.0, -10.0);

/// Where people run before they board, in the country's metres: nothing torn
/// up by the tail stands within two metres of it.
pub const RUN_LINES: [(f32, f32); 174] = [
    (-12.0, 8.0),
    (-6.0, 8.0),
    (-3.0, 8.2),
    (-8.0, -5.5),
    (-10.0, 5.0),
    (-5.0, -5.0),
    (-14.0, 7.0),
    (-14.0, -6.0),
    (-10.2, 8.1),
    (-4.3, 7.7),
    (-1.3, 7.9),
    (-6.2, -5.5),
    (-8.2, 5.0),
    (-3.2, -5.0),
    (-12.2, 6.8),
    (-12.2, -5.9),
    (-8.5, 8.1),
    (0.5, 7.6),
    (-6.5, 5.0),
    (-1.5, -5.0),
    (-10.5, 6.7),
    (-10.5, -5.8),
    (2.2, 7.4),
    (-4.7, 5.0),
    (0.3, -5.0),
    (-8.7, 6.7),
    (3.9, 7.2),
    (-3.0, 5.0),
    (2.0, -5.0),
    (-7.0, 6.6),
    (5.7, 7.0),
    (-1.2, 5.0),
    (3.8, -5.0),
    (-5.3, 6.5),
    (7.4, 6.8),
    (0.5, 5.0),
    (5.5, -5.0),
    (-3.5, 6.5),
    (9.2, 6.6),
    (2.3, 5.0),
    (7.3, -5.0),
    (-1.7, 6.4),
    (10.9, 6.9),
    (3.9, 5.6),
    (9.0, -5.0),
    (-0.2, -6.2),
    (3.8, 8.4),
    (12.7, 7.2),
    (10.8, -5.0),
    (1.3, -7.2),
    (5.5, 8.7),
    (14.4, 7.4),
    (9.5, -6.1),
    (12.6, -5.0),
    (2.8, 9.1),
    (2.8, -8.1),
    (7.2, 9.2),
    (16.2, 7.7),
    (11.3, -6.4),
    (14.4, -5.0),
    (4.3, 10.0),
    (4.3, -9.0),
    (8.9, 9.6),
    (17.9, 8.0),
    (13.0, -6.7),
    (10.5, 8.1),
    (16.1, -5.0),
    (5.8, 10.9),
    (5.8, -9.9),
    (10.6, 10.0),
    (19.6, 8.1),
    (14.7, -6.9),
    (12.2, 8.6),
    (17.9, -5.0),
    (7.3, 11.8),
    (7.3, -10.8),
    (12.4, 10.3),
    (21.4, 7.9),
    (16.4, -7.2),
    (13.9, 9.0),
    (19.5, -4.7),
    (8.8, 12.7),
    (8.8, -11.7),
    (14.1, 10.6),
    (23.1, 7.7),
    (18.2, -7.4),
    (15.6, 9.0),
    (20.5, -3.3),
    (15.8, 10.5),
    (24.8, 7.4),
    (19.9, -7.6),
    (21.6, -1.8),
    (10.4, 12.8),
    (10.4, -11.5),
    (17.6, 10.3),
    (26.6, 7.2),
    (21.7, -7.8),
    (22.6, -0.4),
    (12.1, 12.8),
    (12.1, -11.2),
    (19.3, 10.2),
    (28.3, 6.9),
    (23.4, -8.0),
    (23.6, 1.0),
    (13.9, 12.9),
    (13.8, -11.0),
    (20.7, 10.7),
    (25.1, -8.2),
    (15.6, 12.9),
    (15.6, -10.8),
    (21.8, 12.1),
    (29.0, 4.7),
    (26.9, -8.4),
    (17.6, 13.0),
    (17.3, -10.5),
    (23.5, 12.3),
    (28.7, 3.0),
    (28.6, -8.5),
    (25.9, 8.8),
    (18.9, 13.0),
    (19.0, -10.3),
    (25.2, 11.9),
    (25.6, 5.0),
    (28.9, 0.9),
    (30.3, -7.9),
    (27.5, 8.3),
    (20.8, -10.1),
    (26.9, 11.6),
    (24.8, 3.4),
    (29.2, -1.3),
    (31.9, -7.4),
    (28.6, 11.3),
    (23.5, 2.3),
    (30.1, -2.6),
    (33.6, -6.9),
    (25.5, 1.7),
    (29.9, 11.1),
    (31.8, -2.7),
    (35.3, -6.3),
    (27.0, 5.1),
    (26.1, 3.3),
    (29.9, 9.7),
    (32.4, -4.2),
    (35.1, -2.2),
    (31.0, -5.1),
    (34.9, -0.2),
    (24.0, -2.5),
    (29.6, -5.8),
    (34.5, 1.2),
    (24.6, -0.9),
    (33.3, 1.9),
    (32.1, 1.2),
    (28.4, -4.2),
    (31.2, -0.3),
    (27.0, 2.1),
    (27.3, 3.4),
    (26.8, -4.7),
    (25.1, -5.3),
    (21.5, 6.6),
    (20.2, -6.3),
    (22.9, 6.0),
    (23.5, -5.9),
    (28.7, -2.8),
    (22.4, 3.8),
    (21.8, -6.1),
    (21.4, 5.0),
    (27.0, -3.3),
    (20.8, 2.0),
    (19.7, 5.0),
    (25.4, -3.8),
    (19.2, 2.8),
    (22.5, -5.0),
    (23.7, -4.3),
    (24.1, 4.9),
];

/// Which way the cart is swung after the tail.
fn heading(t: f32) -> f32 {
    let on = ramp(t, 11.0, 13.0) * (1.0 - ramp(t, 21.0, 24.0));
    0.24 * whip(t - 0.35) * on
}

/// The tail's whipping, -1 to 1.
fn whip(t: f32) -> f32 {
    (t * 1.55).sin() * 0.85 + (t * 0.7 + 1.0).sin() * 0.15
}

/// The knocks the deck takes: how much is left of the latest.
fn knock(t: f32) -> f32 {
    [
        10.2f32, 11.3, 12.4, 13.6, 15.2, 16.5, 17.4, 18.9, 20.1, 21.6, 23.3, 25.0, 27.0, 29.4, 30.6,
    ]
    .iter()
    .filter(|&&at| t >= at)
    .map(|&at| {
        let hard = if at == 15.2 || at == 10.2 { 2.6 } else { 1.0 };
        (-(t - at) * 7.0).exp() * hard
    })
    .sum::<f32>()
}

/// The deck: swells, knocks, one lurch, and the swing.
fn motion(t: f32) -> Transform {
    let on = ramp(t, 9.9, 10.6) * (1.0 - ramp(t, 29.0, 30.0));
    let go = on * (0.55 + 0.45 * speed(t) / 20.6);
    // One outrigger leaves the ground and slams down.
    let up = ramp(t, 14.2, 14.9) * (1.0 - ramp(t, 15.05, 15.22));
    let k = knock(t) * on;
    let roll = 0.6 * go * (0.055 * (t * 1.9).sin() + 0.025 * (t * 3.1).sin())
        + 0.17 * up
        + 0.022 * k * (t * 40.0).sin();
    let pitch = 0.6 * go * 0.045 * (t * 1.25 + 1.0).sin() - 0.03 * k;
    let turn = Quat::from_rotation_y(heading(t))
        * Quat::from_rotation_x(roll)
        * Quat::from_rotation_z(pitch);
    let pivot = Vec3::new(0.0, 0.5, 0.0);
    let mut tr = Transform::from_translation(pivot - turn * pivot);
    tr.translation.y += go * 0.05 * ((t * 23.0).sin() + (t * 37.0).sin()) + 0.16 * k + 0.5 * up;
    // Jerked off its place.
    tr.translation.x += 1.6 * ramp(t, 9.9, 10.15) * (1.0 - ramp(t, 10.15, 11.0));
    tr.rotation = turn;
    tr
}

/// Where the whole cart is.
fn cart_at(t: f32) -> Transform {
    cart_fall(t) * motion(t)
}

/// The blow of the cart catching: full at once, gone in a moment.
fn punch(t: f32) -> f32 {
    ramp(t, 32.72, 32.8) * (-(t - 32.8).max(0.0) * 6.0).exp()
}

/// It drops and catches, then goes.
fn cart_fall(t: f32) -> Transform {
    // It drops a metre and catches; then it goes, nose first.
    let caught = ((t - 32.55) / 0.2).clamp(0.0, 1.0).powi(2);
    let tip = ramp(t, 33.2, 34.7);
    let gone = (t - 33.5).max(0.0);
    let pivot = Vec3::new(-2.0, DECK, 0.0);
    let turn = Quat::from_rotation_z(-0.97 * tip)
        * Quat::from_rotation_x(0.14 * tip + 0.05 * tip * (t * 3.0).sin());
    let mut tr = Transform::from_translation(pivot - turn * pivot);
    tr.rotation = turn;
    tr.translation += Vec3::new(2.5 * tip, -caught - 4.2 * gone * gone, 5.0 * tip);
    tr
}

// ---------------------------------------------------------------------------
// The people: each steers itself by buttons and the simulation moves it
// ---------------------------------------------------------------------------

/// Where in the lab's open floor the scene is played: the simulation's people
/// stand at this point plus their place in the picture, and so does the set.
const ORIGIN: Vec3 = Vec3::new(130.0, 0.0, 0.0);

/// The plate the five strike: where it is on the tail.
fn plate_at(t: f32) -> Vec3 {
    tail_point(t.min(9.4), 0.6) + Vec3::Y * tail_radius(0.6)
}

#[derive(Clone, Copy)]
struct Plan {
    /// Where they are running to: on the ground in the picture's frame, or on
    /// the deck in the cart's.
    goal: Vec2,
    /// What they look at once there.
    face: Vec2,
    bits: u16,
}

/// What a person is after: (from when, x, z).
type Route = &'static [(f32, f32, f32)];

/// Each person's way over the ground, and then about the deck.
const ROUTES: [Route; MAX_PLAYERS] = [
    // The recruit: in the column, for the cart along the side of the fight,
    // round the slam, back past the opening cart, up.
    &[
        (0.0, 12.0, 8.0),
        (2.0, 0.0, 10.0),
        (3.1, 8.0, 9.5),
        (4.0, 10.0, 14.0),
        (5.0, 17.0, 11.0),
        (6.3, 13.0, 6.5),
        (7.2, 3.0, 9.0),
        (8.4, -7.0, 8.0),
        (9.3, -3.0, 8.2),
        (9.8, -2.6, 0.9),
        (11.6, 3.2, 2.3),
        (13.0, -0.6, 2.2),
        (13.9, 4.4, 2.3),
        (15.1, -1.0, 2.4),
        (16.3, 1.8, 2.4),
        (17.4, 0.0, 2.4),
        (18.4, 0.4, 0.3),
        (19.7, -2.2, -0.6),
        (20.6, 0.4, 0.2),
        (21.8, -3.6, 0.6),
        (25.4, -1.4, 0.4),
        (28.0, -3.4, -0.3),
        (31.0, -0.5, 0.8),
        (33.0, 1.5, 0.0),
    ],
    // The Elementalist.
    &[
        (0.0, 14.0, 5.0),
        (1.8, 5.0, 7.5),
        (5.4, 14.0, 4.5),
        (6.6, 13.0, 4.0),
        (8.0, 1.0, 7.8),
        (9.0, 0.0, 1.6),
        (11.5, 0.4, 1.2),
        (13.0, -1.0, 2.0),
        (16.4, 0.6, 1.0),
        (19.0, -0.8, 1.8),
        (22.0, 0.8, 1.4),
        (26.0, -0.4, 2.0),
        (31.0, 3.0, 1.5),
    ],
    // Dace.
    &[
        (0.0, 16.0, 5.0),
        (1.8, 10.0, 8.8),
        (3.2, 16.0, 6.8),
        (4.7, 15.5, 3.0),
        (5.1, 21.0, -2.5),
        (6.2, 16.0, -6.0),
        (7.4, 7.0, -7.0),
        (8.6, 3.0, -7.8),
        (9.1, 2.6, -1.9),
        (11.8, 4.0, -1.0),
        (13.8, 2.0, -2.0),
        (17.0, 3.8, -1.2),
        (20.0, 2.2, -1.8),
        (24.0, 4.2, -1.4),
        (27.5, 2.4, -1.6),
        (31.0, 5.0, -1.5),
    ],
    // The Reaver.
    &[
        (0.0, 10.0, -5.0),
        (1.8, 8.0, -8.0),
        (3.4, 19.0, -9.0),
        (5.2, 23.0, -6.0),
        (6.1, 19.0, 1.0),
        (6.9, 14.0, -7.0),
        (8.2, 2.0, -7.0),
        (9.6, -4.5, -1.8),
        (12.2, -2.4, -1.6),
        (14.6, -5.2, -1.8),
        (17.8, -2.2, -2.0),
        (21.0, -5.0, -1.4),
        (25.5, -3.0, -2.0),
        (31.0, 1.0, -1.8),
    ],
    // The Blood mage.
    &[
        (0.0, 8.0, 5.0),
        (1.8, 6.0, 12.5),
        (3.6, 15.0, 8.0),
        (5.8, 13.0, 3.5),
        (8.6, 6.0, 5.0),
        (9.3, -2.0, 7.8),
        (9.9, -4.8, 1.7),
        (12.6, -2.6, 1.9),
        (15.0, -5.0, 1.5),
        (18.2, -2.0, 1.8),
        (22.5, -5.0, 1.8),
        (27.0, -3.0, 1.6),
        (31.0, 1.0, 1.8),
    ],
    // Maren.
    &[
        (0.0, 12.0, -5.0),
        (1.8, 10.0, -5.0),
        (3.4, 11.0, 2.0),
        (5.8, 13.0, 6.0),
        (7.4, 10.0, 3.0),
        (8.8, 2.0, 7.8),
        (9.9, 1.2, 0.2),
        (12.0, 1.8, -0.6),
        (14.0, -0.6, 0.2),
        (15.3, -0.2, 1.4),
        (17.2, 1.6, -0.2),
        (21.0, -0.8, -0.6),
        (25.0, 1.4, 0.2),
        (31.0, 2.5, 0.0),
    ],
    // The two with axes.
    &[
        (0.0, 4.0, 6.0),
        (1.8, -4.0, 13.0),
        (3.8, 6.0, 13.0),
        (5.6, 1.0, 8.5),
        (7.2, 9.0, 7.0),
        (8.6, 6.0, 7.6),
        (9.3, 5.6, 2.0),
        (12.0, 3.6, 1.8),
        (14.5, 5.8, 2.0),
        (18.0, 3.4, 2.0),
        (22.0, 5.6, 1.8),
        (24.0, 6.0, 1.4),
        (31.0, 6.0, 1.8),
    ],
    &[
        (0.0, 4.0, -5.0),
        (1.8, -4.0, -12.0),
        (3.8, 8.0, -10.0),
        (5.8, 2.0, -7.0),
        (7.6, 9.0, -6.0),
        (8.8, 6.0, -7.6),
        (9.5, 5.6, -2.0),
        (13.0, 3.8, -2.0),
        (15.8, 5.8, -1.8),
        (19.0, 3.6, -1.6),
        (23.0, 6.0, -1.8),
        (24.0, 6.0, -1.2),
        (31.0, 6.0, -1.8),
    ],
];

const STARTS: [(f32, f32); MAX_PLAYERS] = [
    (-12.0, 8.0),
    (-6.0, 8.0),
    (-3.0, 8.2),
    (-8.0, -5.5),
    (-10.0, 5.0),
    (-5.0, -5.0),
    (-14.0, 7.0),
    (-14.0, -6.0),
];

/// The mast's foot on the deck (the cart's frame).
const MAST: Vec3 = Vec3::new(-1.5, DECK, 0.0);
/// When each has the rope hauled tight: Maren first, the recruit last.
const LASH: [f32; MAX_PLAYERS] = [12.4, 12.0, 11.4, 12.2, 11.9, 10.9, 11.5, 11.1];
/// Where round the mast each stands, in degrees from ahead toward +z.
const RING: [f32; MAX_PLAYERS] = [125.0, -40.0, 80.0, -85.0, -130.0, 35.0, 0.0, -175.0];
/// The two still hauling while the others brace.
const HAULERS: [usize; 2] = [ELEM, REAVER];

/// A person's place against the mast, on the deck.
fn spot(seat: usize) -> Vec2 {
    Vec2::new(MAST.x, MAST.z) + Vec2::from_angle(RING[seat].to_radians()) * 1.2
}

/// The deck's knocks: when, and how hard.
const KNOCKS: [(f32, f32); 16] = [
    (31.65, 1.6),
    (32.65, 3.0),
    (33.3, 1.5),
    (10.2, 2.0),
    (11.3, 0.7),
    (12.4, 0.8),
    (13.2, 1.3),
    (15.2, 2.0),
    (15.9, 1.3),
    (17.4, 0.8),
    (18.6, 1.3),
    (20.7, 1.3),
    (23.3, 0.8),
    (25.0, 0.8),
    (27.0, 1.4),
    (30.6, 1.0),
];

/// What a lashed body is being pushed toward: a lean ahead and to +z.
fn pushed(t: f32) -> Vec2 {
    if t < 10.0 {
        return Vec2::ZERO;
    }
    let faster = (speed(t + 0.15) - speed(t - 0.15)) / 0.3;
    let swinging = (heading(t + 0.15) - heading(t - 0.15)) / 0.3;
    let tipped = motion(t).rotation * Vec3::Y;
    Vec2::new(
        (-faster / 40.0).clamp(-0.2, 0.2) + tipped.x * 0.8,
        (speed(t) * swinging / 32.0).clamp(-0.26, 0.26) + tipped.z * 0.8,
    )
}

/// One frame of a heavy thing on a spring: `lean` and its speed.
fn swing(lean: &mut Vec2, rate: &mut Vec2, t: f32, own: u32, stiff: f32) {
    let dt = 1.0 / 60.0;
    for (n, &(at, hard)) in KNOCKS.iter().enumerate() {
        if ((t - at) * 60.0).floor() == 0.0 {
            let side = if (n as u32 + own / 3) % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            *rate += Vec2::new(0.7, 0.6 * side) * hard * (0.5 + 1.0 * hash(own, 131));
        }
    }
    let w = std::f32::consts::TAU / 1.2 * stiff;
    let gain = 0.9 + 0.9 * hash(own, 134);
    let pull = (pushed(t) * gain - *lean) * w * w - *rate * 2.0 * 0.2 * w;
    *rate += pull * dt;
    *lean = (*lean + *rate * dt).clamp(Vec2::splat(-0.44), Vec2::splat(0.44));
}

/// The dip of the knees at a slam.
fn dip(t: f32) -> f32 {
    KNOCKS
        .iter()
        .filter(|&&(at, _)| t >= at)
        .map(|&(at, hard)| hard * 0.5 * (-(t - at) * 7.0).exp())
        .sum::<f32>()
        .min(1.0)
}

/// A lean as a turn about the feet.
fn leaning(lean: Vec2) -> Quat {
    Quat::from_rotation_x(lean.y) * Quat::from_rotation_z(-lean.x)
}

/// The two casters stand to their work: (from, to).
fn casting(seat: usize, t: f32) -> bool {
    match seat {
        ELEM => (3.3..5.4).contains(&t),
        MAREN => (2.2..3.4).contains(&t) || (7.3..8.45).contains(&t),
        BLOOD => (6.45..8.6).contains(&t),
        _ => false,
    }
}

/// When each leaves the ground for the deck.
const BOARD: [f32; MAX_PLAYERS] = [9.55, 9.1, 9.0, 9.5, 9.9, 9.65, 9.2, 9.35];

/// When each jumps: (seat, at, frames held).
const JUMPS: [(usize, f32, f32); 6] = [
    (RECRUIT, 3.95, 0.2),
    (DACE, 5.0, 0.3),
    (REAVER, 6.05, 0.3),
    (RECRUIT, 15.1, 0.06),
    (BLOOD, 4.25, 0.15),
    (AXE_B, 4.2, 0.2),
];

/// The moves thrown: (seat, at, button).
const MOVES: [(usize, f32, u16); 28] = [
    (DACE, 5.35, SimInput::LEFT),
    (REAVER, 6.3, SimInput::LEFT),
    (MAREN, 7.9, SimInput::LEFT),
    (AXE_A, 4.8, SimInput::LEFT),
    (AXE_B, 6.5, SimInput::LEFT),
    (REAVER, 8.0, SimInput::RIGHT),
    (ELEM, 11.6, SimInput::LEFT),
    (DACE, 12.3, SimInput::LEFT),
    (REAVER, 13.1, SimInput::LEFT),
    (DACE, 13.9, SimInput::LEFT),
    (BLOOD, 16.0, SimInput::LEFT),
    (AXE_A, 16.8, SimInput::LEFT),
    (ELEM, 18.0, SimInput::LEFT),
    (DACE, 19.2, SimInput::LEFT),
    (REAVER, 20.4, SimInput::LEFT),
    (AXE_A, 24.0, SimInput::LEFT),
    (AXE_B, 24.3, SimInput::LEFT),
    (AXE_A, 24.8, SimInput::LEFT),
    (AXE_B, 25.1, SimInput::LEFT),
    (AXE_A, 25.6, SimInput::LEFT),
    (AXE_B, 25.9, SimInput::LEFT),
    (AXE_A, 26.4, SimInput::LEFT),
    (AXE_B, 26.7, SimInput::LEFT),
    (AXE_A, 27.4, SimInput::LEFT),
    (AXE_B, 27.9, SimInput::LEFT),
    (AXE_A, 28.6, SimInput::LEFT),
    (DACE, 30.6, SimInput::LEFT),
    (MAREN, 29.6, SimInput::LEFT),
];

fn plan(seat: usize, t: f32) -> Plan {
    let &(_, x, z) = ROUTES[seat]
        .iter()
        .rev()
        .find(|k| t >= k.0)
        .unwrap_or(&ROUTES[seat][0]);
    let face = if t < BOARD[seat] {
        let p = plate_at(t);
        Vec2::new(p.x, p.z)
    } else {
        Vec2::new(30.0, 0.0)
    };
    let mut bits = 0;
    let mut goal = Vec2::new(x, z);
    let mut face = face;
    for &(who, at, hold) in &JUMPS {
        if who == seat && at < BOARD[seat] && t >= at && t < at + hold {
            bits |= SimInput::SPACE;
        }
    }
    if seat == RECRUIT && t >= BOARD[seat] && t < BOARD[seat] + 0.25 {
        bits |= SimInput::SPACE;
    }
    for &(who, at, bit) in &MOVES {
        if who == seat && at < BOARD[seat] && t >= at && t < at + 0.12 {
            bits |= bit;
        }
    }
    if t >= BOARD[seat] {
        goal = spot(seat);
        // Backs to the timber; the recruit's shoulder, looking ahead.
        face = if seat == RECRUIT {
            goal + Vec2::new(20.0, 0.0)
        } else {
            goal + (goal - Vec2::new(MAST.x, MAST.z)) * 10.0
        };
        // One looks back.
        if seat == REAVER && (19.0..21.5).contains(&t) {
            face = goal + Vec2::new(-10.0, -2.0);
        }
    }
    if introcut::on() && seat == DACE && (9.2..10.45).contains(&t) {
        goal = Vec2::new(-2.4, 2.1);
        face = Vec2::new(-2.4, 12.0);
    }
    Plan { goal, face, bits }
}

/// How much of the way onto the deck a person is.
fn aboard(seat: usize, t: f32) -> f32 {
    ramp(t, BOARD[seat], BOARD[seat] + 0.6)
}

/// Height the picture gives over the simulation's jump, to reach the tail.
fn lift(seat: usize, t: f32) -> f32 {
    let bump = |a: f32, b: f32| (std::f32::consts::PI * ((t - a) / (b - a)).clamp(0.0, 1.0)).sin();
    match seat {
        DACE => 2.2 * bump(5.0, 6.0),
        REAVER => 1.9 * bump(6.05, 6.95),
        _ => 0.0,
    }
}

/// A person as drawn on one simulation frame.
#[derive(Clone, Copy, Default)]
struct Shown {
    /// Where they are in the picture, less the origin.
    at: Vec3,
    turn: Quat,
    /// Distance moved over the floor or deck this frame.
    went: f32,
    /// In a move or in the air.
    busy: bool,
    /// Off the ground.
    air: bool,
    /// How far the knees have given.
    dip: f32,
    /// The way they face, and their lean on the spring.
    yaw: f32,
    lean: Vec2,
}

/// The film's own running of the people.
#[derive(Default)]
struct Play {
    yaw: [f32; MAX_PLAYERS],
    running: [bool; MAX_PLAYERS],
    set_off: [u32; MAX_PLAYERS],
    /// Every simulation frame so far.
    past: Vec<[Shown; MAX_PLAYERS]>,
    /// The camera's own memory: where its anchor is and how it is moving,
    /// which way it looks, and how far the recruit has run.
    eye: Vec3,
    eye_speed: Vec3,
    yaw_look: f32,
    yaw_speed: f32,
    stride: f32,
    /// Each frame's (anchor, yaw, bob).
    cams: Vec<(Vec3, f32, f32)>,
    /// Frames somebody on foot stood inside the cart or its outriggers.
    through: u32,
    /// Real distance over `vel` times a frame, for grounded running frames.
    ratios: Vec<(f32, usize, u32, u8)>,
    /// Each body's lean on its spring, and the mast's last.
    lean: [Vec2; MAX_PLAYERS + 1],
    rate: [Vec2; MAX_PLAYERS + 1],
    mast: Vec<Vec2>,
    /// The world after every frame, and how many of them are being shown.
    history: Vec<World>,
    frame: usize,
}

impl Play {
    /// The people as they are on the frame being shown.
    fn now(&self) -> Option<&[Shown; MAX_PLAYERS]> {
        self.past.get(self.frame.checked_sub(1)?)
    }
}

fn fx(x: f32) -> Fx {
    Fx::from_raw((x * 65536.0).round() as i32)
}

fn of(p: V3) -> Vec3 {
    Vec3::new(
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

fn to(p: Vec3) -> V3 {
    V3::new(fx(p.x), fx(p.y), fx(p.z))
}

/// One simulation frame: the buttons, then the floor's own going by.
fn step(w: &mut World, play: &mut Play, frame: u32) {
    let t = frame as f32 / 60.0;
    let proof = platform::env("INTRO_PROOF").is_some();
    if frame == 0 {
        for i in 0..MAX_PLAYERS {
            let (x, z) = if proof { proof_start(i) } else { STARTS[i] };
            let p = &mut w.players[i];
            p.pos = to(ORIGIN + Vec3::new(x, 0.0, z));
            p.vel = V3::ZERO;
            p.grounded = true;
        }
    }
    let before: [Vec3; MAX_PLAYERS] = std::array::from_fn(|i| of(w.players[i].pos));
    let wire: [SimInput; MAX_PLAYERS] = std::array::from_fn(|i| {
        let plan = if proof { proof_plan(i, t) } else { plan(i, t) };
        let here = before[i] - ORIGIN;
        let here = Vec2::new(here.x, here.z);
        let d = plan.goal - here;
        if !proof && t >= LASH[i] - 0.1 {
            let look = plan.face - here;
            let off = (look.y.atan2(look.x) - play.yaw[i] + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            play.yaw[i] += off.clamp(-0.07, 0.07);
            play.running[i] = false;
            return SimInput::new(0).looking(aim_from_radians(play.yaw[i]), 0);
        }
        if !proof && casting(i, t) {
            let look = plan.face - here;
            let off = (look.y.atan2(look.x) - play.yaw[i] + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            play.yaw[i] += off.clamp(-0.1, 0.1);
            play.running[i] = false;
            return SimInput::new(0).looking(aim_from_radians(play.yaw[i]), 0);
        }
        // Set off when the goal is a stride away, and pull up on it.
        let was = play.running[i];
        play.running[i] = if play.running[i] {
            d.length() > 0.45
        } else {
            d.length() > 1.0
        };
        if play.running[i] && !was {
            play.set_off[i] = frame;
        }
        // Whoever is close ahead is given room.
        let mut room = Vec2::ZERO;
        for o in (0..MAX_PLAYERS).filter(|&o| o != i) {
            let there = before[o] - ORIGIN;
            let gap = here - Vec2::new(there.x, there.z);
            let far = gap.length();
            if far < 2.4 && far > 0.01 {
                room += gap / far * (2.4 - far);
            }
        }
        let look = if play.running[i] {
            d.normalize_or_zero() * 2.0 + room * 1.8
        } else {
            plan.face - here
        };
        let want = look.y.atan2(look.x);
        let off = (want - play.yaw[i] + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let most = 6.0f32.to_radians();
        play.yaw[i] += off.clamp(-most, most);
        let mut bits = plan.bits;
        // Close in and facing away, they turn before they go.
        if play.running[i] && !(d.length() < 2.5 && off.abs() > 1.2) {
            // Short steps first, and short steps to arrive: the key is down
            // on the frames that are drawn and only some between.
            let since = frame.saturating_sub(play.set_off[i]);
            let share = if since < 24
                || ((t >= BOARD[i] + 0.6 || casting(i, t + 0.7)) && d.length() < 1.6)
            {
                2
            } else if since < 48
                || ((t >= BOARD[i] + 0.6 || casting(i, t + 0.7)) && d.length() < 3.2)
            {
                1
            } else {
                0
            };
            let held = match share {
                2 => frame % 2 == 1,
                1 => frame % 4 != 0,
                _ => true,
            };
            if held || proof {
                bits |= SimInput::W;
            }
        } else if room.length() > 1.0 {
            // Standing and crowded: a side step, or a step back.
            let ahead = Vec2::new(play.yaw[i].cos(), play.yaw[i].sin());
            let right = Vec2::new(-ahead.y, ahead.x);
            let (f, r) = (room.dot(ahead), room.dot(right));
            bits |= if r.abs() > f.abs() {
                if r > 0.0 { SimInput::D } else { SimInput::A }
            } else if f > 0.0 {
                SimInput::W
            } else {
                SimInput::S
            };
        }
        SimInput::new(bits).looking(aim_from_radians(play.yaw[i]), 0)
    });
    w.advance(wire);
    // The ground goes by under everyone still on it; the deck does not.
    let gone = if proof { 0.0 } else { speed(t) / 60.0 };
    let mut now = [Shown::default(); MAX_PLAYERS];
    for (i, shown) in now.iter_mut().enumerate() {
        let w_on = if proof {
            proof_aboard(i, t)
        } else {
            aboard(i, t)
        };
        let cart = if proof {
            Transform::IDENTITY
        } else {
            cart_at(t)
        };
        let p = &mut w.players[i];
        p.health = 1000;
        let mut pos = of(p.pos);
        let step = (pos - before[i]).with_y(0.0).length();
        let vel = (of(p.vel).with_y(0.0).length()) / 60.0;
        let attacking = p.action.attack_kind().is_some();
        if p.grounded && !attacking && vel > 0.02 {
            let why = if p.frozen > 0
                || matches!(
                    p.action,
                    sim::state::Action::HitStun { .. }
                        | sim::state::Action::Stagger { .. }
                        | sim::state::Action::BlockStun { .. }
                ) {
                1
            } else if (0..MAX_PLAYERS)
                .any(|o| o != i && (before[o] - before[i]).with_y(0.0).length() < 1.1)
            {
                2
            } else if p.crouching {
                3
            } else if play.past.iter().rev().take(8).any(|f| f[i].air) {
                4
            } else {
                0
            };
            play.ratios.push((step / vel, i, frame, why));
        }
        // A crewmate's blow stops nobody: the fight is with the tail.
        if p.frozen > 0
            || matches!(
                p.action,
                sim::state::Action::HitStun { .. }
                    | sim::state::Action::Stagger { .. }
                    | sim::state::Action::BlockStun { .. }
            )
        {
            p.frozen = 0;
            p.frozen_bits = 0;
            p.action = sim::state::Action::Free;
            p.vel = V3::ZERO;
        }
        if w_on == 0.0 {
            pos.x -= gone;
        } else {
            let l = pos - ORIGIN;
            if w_on >= 1.0 {
                // The deck's own edges.
                pos = ORIGIN + Vec3::new(l.x.clamp(-6.3, 6.3), l.y, l.z.clamp(-2.4, 2.4));
            }
        }
        p.pos = to(pos);
        let mut local = pos - ORIGIN;
        if !proof {
            // Hauled in against the timber.
            let held = spot(i);
            local = local.lerp(
                Vec3::new(held.x, local.y, held.y),
                ramp(t, LASH[i] - 0.5, LASH[i] + 0.1),
            );
        }
        if introcut::on() && i == AXE_A && t > 30.2 {
            local = Vec3::new(3.6, local.y, -2.15);
            play.yaw[i] = std::f32::consts::FRAC_PI_2;
        }
        let hauled = introcut::on() && (9.75..10.65).contains(&t) && (i == DACE || i == RECRUIT);
        if hauled {
            let near = if i == DACE { 1.55 } else { 2.75 };
            local = Vec3::new(-2.6, local.y, near);
            play.yaw[i] = if i == DACE {
                std::f32::consts::FRAC_PI_2
            } else {
                -std::f32::consts::FRAC_PI_2
            };
        }
        let lag = 0.05 + 0.22 * hash(i as u32, 132);
        swing(
            &mut play.lean[i],
            &mut play.rate[i],
            t - lag,
            i as u32 + 1,
            0.75 + 0.5 * hash(i as u32, 133),
        );
        let tied = if proof {
            0.0
        } else {
            ramp(t, LASH[i] - 0.2, LASH[i] + 0.4)
        };
        let haul = if !proof && HAULERS.contains(&i) {
            ramp(t, LASH[i] - 1.0, LASH[i] - 0.6) * (1.0 - ramp(t, LASH[i], LASH[i] + 0.3))
        } else {
            0.0
        };
        let tug = Vec3::new(-(t * 8.0).sin().abs() * 0.16, 0.0, 0.0);
        play.lean[i] += Vec2::new(tug.x, 0.0) * haul * 0.12;
        // Aboard, every place is the deck's: nothing is measured from the
        // ground once they are on it.
        let height = if proof { PROOF_DECK } else { DECK };
        let carried = cart.transform_point(local + Vec3::Y * height);
        let mut at = (local + Vec3::Y * height * w_on).lerp(carried, w_on);
        // Hung on the rope as it tips: swung about the waist.
        let hang = ramp(t, 33.3, 34.6) * (0.4 + 0.3 * hash(i as u32, 140))
            + 0.07 * ramp(t, 33.3, 34.0) * (t * 5.0 + i as f32).sin();
        // And thrown down and forward against the rope when it stops.
        let swung =
            Quat::from_rotation_z(hang - 0.5 * punch(t) * (0.7 + 0.6 * hash(i as u32, 141)));
        if !proof {
            let waist = Vec3::Y * 1.02;
            at += cart.rotation * (waist - swung * waist) * w_on;
            at.y += lift(i, t);
        }
        if hauled {
            // Up over the edge.
            at = cart.transform_point(local + Vec3::Y * DECK);
            if i == RECRUIT {
                at.y -= 0.9 * (1.0 - ramp(t, 9.85, 10.55));
            }
        }
        *shown = Shown {
            at,
            turn: Quat::IDENTITY.slerp(cart.rotation, w_on)
                * swung
                * Quat::IDENTITY.slerp(leaning(play.lean[i]), tied),
            dip: dip(t - lag) * tied,
            yaw: play.yaw[i],
            lean: play.lean[i] * tied,
            went: step,
            busy: attacking || !p.grounded,
            air: !p.grounded,
        };
    }
    for (i, p) in now.iter().enumerate() {
        let (x, z) = (p.at.x, p.at.z.abs());
        let hull = z < 2.6 && x.abs() < 6.8;
        let skid = (5.45..6.15).contains(&z) && (-5.5..4.5).contains(&x);
        let on = if proof {
            proof_aboard(i, t)
        } else {
            aboard(i, t)
        };
        if on == 0.0 && p.at.y < 0.4 && ((hull && !proof) || (skid && t > 2.5)) {
            play.through += 1;
            if play.through % 6 == 1 {
                eprintln!("CHECK in: seat {i} at {t:.2} ({x:.1}, {z:.1})");
            }
        }
    }
    play.past.push(now);
    swing(
        &mut play.lean[MAX_PLAYERS],
        &mut play.rate[MAX_PLAYERS],
        t,
        90,
        1.15,
    );
    play.mast.push(play.lean[MAX_PLAYERS]);
    follow(play, t);
}

// The proof: the recruit sprinting with two running beside, one of them
// turning away, one jumping up on the deck.
const PROOF_DECK: f32 = 1.5;

fn proof_start(seat: usize) -> (f32, f32) {
    match seat {
        RECRUIT => (-27.0, 6.5),
        ELEM => (-25.0, 9.0),
        DACE => (-24.0, 4.6),
        _ => (-60.0 - 3.0 * seat as f32, -20.0),
    }
}

fn proof_plan(seat: usize, t: f32) -> Plan {
    let goal = match seat {
        RECRUIT => Vec2::new(20.0, 6.5),
        ELEM if t < 2.0 => Vec2::new(20.0, 9.0),
        ELEM if t < 3.2 => Vec2::new(-4.0, 17.0),
        ELEM => Vec2::new(14.0, 20.0),
        DACE if t < 2.6 => Vec2::new(20.0, 4.6),
        DACE => Vec2::new(5.0, 0.0),
        _ => {
            let (x, z) = proof_start(seat);
            Vec2::new(x, z)
        }
    };
    let bits = if seat == DACE && (2.75..2.87).contains(&t) {
        SimInput::SPACE
    } else {
        0
    };
    Plan {
        goal,
        face: Vec2::new(30.0, goal.y),
        bits,
    }
}

fn proof_aboard(seat: usize, t: f32) -> f32 {
    if seat == DACE {
        ramp(t, 2.75, 3.35)
    } else {
        0.0
    }
}

/// Which way there is to look at `t`: along the run, or at what is going on.
fn regard(play: &Play, t: f32) -> f32 {
    if platform::env("INTRO_PROOF").is_some() {
        return 0.0;
    }
    let p = plate_at(t);
    let r = play.past.last().map_or(Vec3::ZERO, |f| f[RECRUIT].at);
    let at_plate = (p.z - r.z).atan2(p.x - r.x + 6.0).clamp(-1.25, -0.1);
    let fight = ramp(t, 1.6, 3.0) * (1.0 - ramp(t, 9.0, 10.6));
    let x = ((t - 22.3) / 9.0).clamp(0.0, 1.0);
    let round = -std::f32::consts::TAU * (0.7 * x + 0.3 * x * x * (3.0 - 2.0 * x));
    let ride = ramp(t, 10.6, 12.0) * (1.0 - ramp(t, 21.0, 22.5));
    let tail = tail_point(t - 0.25, 0.85);
    let at_tail = ((tail.z - r.z).atan2(tail.x - r.x) * 0.9).clamp(-0.6, 0.6);
    at_plate * fight + at_tail * ride + round
}

/// One frame of the camera's spring: it sets off late, swings late, and looks
/// a little into where the recruit is going.
fn follow(play: &mut Play, t: f32) {
    let n = play.past.len();
    let at = play.past[n - 1][RECRUIT].at;
    let was = play.past[n.saturating_sub(7)][RECRUIT].at;
    let going = (at - was) * (60.0 / 6.0);
    if n == 1 {
        play.eye = at;
    }
    let dt = 1.0 / 60.0;
    let pull = (at + going * 0.06 - play.eye) * 55.0 - play.eye_speed * 11.0;
    play.eye_speed += pull * dt;
    play.eye += play.eye_speed * dt;
    // Never left more than a few strides behind.
    let off = play.eye - at;
    if off.length() > 1.9 {
        play.eye = at + off.normalize() * 1.9;
    }
    let base = regard(play, t);
    let flat = going.with_y(0.0);
    let turned = if t < 10.0 && flat.length() > 2.0 && base.abs() < 2.0 {
        let diff = (flat.z.atan2(flat.x) - base + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        // Running back past the camera is not followed round.
        if diff.abs() < 2.0 {
            (diff * 0.35).clamp(-0.45, 0.45)
        } else {
            0.0
        }
    } else {
        0.0
    };
    let pull = (base + turned - play.yaw_look) * 20.0 - play.yaw_speed * 7.5;
    play.yaw_speed += pull * dt;
    play.yaw_look += play.yaw_speed * dt;
    let on_feet = !play.past[n - 1][RECRUIT].busy;
    let moved = play.past[n - 1][RECRUIT].went;
    play.stride += moved;
    let bob = if on_feet && moved > 0.05 {
        (play.stride / 1.7 * std::f32::consts::PI).sin().abs() * 0.075
    } else {
        0.0
    };
    let soft = play.cams.last().map_or(bob, |c| c.2 + (bob - c.2) * 0.35);
    let cam = (play.eye, play.yaw_look, soft);
    play.cams.push(cam);
}

/// Where the eye is and which way it looks, at `t`, from how the recruit has
/// been going.
fn view(play: &Play, t: f32) -> Transform {
    let proof = platform::env("INTRO_PROOF").is_some();
    let now = ((t * 60.0).round() as usize).clamp(1, play.cams.len()) - 1;
    let (me, yaw, bob) = play.cams[now];
    let [pitch, back, up] = keys(
        t,
        &[
            (0.0, [-0.02, 3.7, 0.55]),
            (2.0, [0.05, 3.3, 0.35]),
            (8.8, [0.02, 3.4, 0.5]),
            (10.6, [-0.12, 4.0, 1.25]),
            (21.6, [-0.12, 4.0, 1.25]),
            (23.2, [0.08, 3.8, 1.2]),
            (25.0, [0.08, 3.8, 1.2]),
            (26.4, [-0.17, 4.6, 1.8]),
            (28.6, [-0.08, 4.2, 1.5]),
            (30.2, [0.24, 4.0, 1.2]),
            (31.8, [-0.20, 4.4, 1.7]),
            (35.0, [-0.60, 4.6, 1.9]),
        ],
    );
    let (pitch, back, up) = if proof {
        (-0.04, 3.3, 0.4)
    } else {
        (pitch, back, up)
    };
    let ahead = Vec3::new(
        yaw.cos() * pitch.cos(),
        pitch.sin(),
        yaw.sin() * pitch.cos(),
    );
    let right = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
    let mut eye = me + Vec3::Y * (1.6 + bob) - ahead * back + Vec3::Y * up + right * 0.65;
    // Lashed too: the eye stays at the recruit's shoulder, swaying a little,
    // and only looks.
    let tied = if proof { 0.0 } else { ramp(t, 11.2, 13.0) };
    let frame = ((t * 60.0).round() as usize).clamp(1, play.past.len()) - 1;
    let self_ = play.past[frame][RECRUIT];
    let head = self_.turn * Vec3::Y * 1.65;
    let held =
        self_.at + Vec3::Y * 1.65 + (head - Vec3::Y * 1.65) * 0.4 + Vec3::new(-2.5, 0.9, 0.45);
    // Out past the mast's other side while it turns, so that the timber is not
    // across the join of tail and body.
    let at_head = cart_at(t).transform_point(MAST + Vec3::new(0.25, 2.75, -1.35));
    let turning = ramp(t, 21.0, 22.7) * (1.0 - ramp(t, 30.4, 31.6));
    eye = eye.lerp(held.lerp(at_head, turning), tied);
    // Coming back round, a step further off the mast.
    let off = (eye - cart_at(t).transform_point(MAST))
        .with_y(0.0)
        .normalize_or(-Vec3::X);
    eye += off * ramp(t, 29.6, 30.6) * (1.0 - ramp(t, 31.8, 32.6)) * if proof { 0.0 } else { 1.0 };
    let turn = if proof {
        Quat::IDENTITY
    } else {
        Quat::IDENTITY.slerp(motion(t).rotation, aboard(RECRUIT, t) * (1.0 - 0.65 * tied))
    };
    let e = warp(t);
    let jolt = |a: f32, b: f32, k: f32| k * ramp(t, a, a + 0.15) * (1.0 - ramp(t, b - 0.4, b));
    let amp = if proof {
        0.0
    } else {
        jolt(1.2, 3.2, 0.12)
            + jolt(4.2, 4.9, 0.22)
            + jolt(5.55, 6.1, 0.12)
            + jolt(9.95, 11.0, 0.16)
            + jolt(1.8, 2.3, 0.14)
            + jolt(31.6, 32.3, 0.3)
            + jolt(4.6, 4.95, 0.16)
            + jolt(6.0, 6.4, 0.14)
            + jolt(8.85, 9.3, 0.14)
            + 0.22 * thud(e)
            + 0.06 * speed(t) / 20.6 * ramp(t, 10.0, 11.0)
            + 0.1 * knock(t)
            + jolt(33.2, 36.0, 0.12)
    };
    let shake = Vec3::new(
        (t * 31.0).sin() + (t * 17.3).sin(),
        (t * 41.0).sin() + (t * 23.9).sin(),
        (t * 29.0).sin(),
    ) * amp
        * 0.5
        * (1.0 - 0.75 * tied)
        + Vec3::new((t * 71.0).sin(), (t * 93.0).cos(), (t * 57.0).sin()) * 0.16 * punch(t)
        - Vec3::Y * 0.35 * punch(t);
    let mut tr =
        Transform::from_translation(ORIGIN + eye + shake).looking_to(turn * ahead, turn * Vec3::Y);
    let going = ramp(t, 31.7, 32.6);
    if going > 0.0 && !proof {
        let cart = cart_at(t);
        let from = cart.transform_point(Vec3::new(-8.6, DECK + 4.6, 2.3));
        // Once, up to the ragged hole they came through.
        let up_there = ramp(t, 34.1, 34.6) * (1.0 - ramp(t, 35.1, 35.55));
        let to = cart
            .transform_point(Vec3::new(4.0, DECK + 0.2, 0.0))
            .lerp(Vec3::new(2.0, 0.0, 6.0), up_there);
        let end = Transform::from_translation(ORIGIN + from + shake)
            .looking_at(ORIGIN + to + shake, cart.rotation * Vec3::Y);
        tr.translation = tr.translation.lerp(end.translation, going);
        tr.rotation = tr.rotation.slerp(end.rotation, going);
    }
    tr
}

/// The two checks of the brief, printed.
fn report(play: &Play, fov: f32) {
    // 1. The feet and the ground.
    let worst = play
        .ratios
        .iter()
        .max_by(|a, b| (a.0 - 1.0).abs().total_cmp(&(b.0 - 1.0).abs()));
    let mut sorted: Vec<f32> = play.ratios.iter().map(|r| r.0).collect();
    sorted.sort_by(f32::total_cmp);
    let off = sorted.iter().filter(|r| (**r - 1.0).abs() > 0.1).count();
    if let Some(w) = worst {
        eprintln!(
            "CHECK feet: {} grounded running frames, median moved/vel {:.3}, worst {:.3} (seat {} at {:.2} s), {} outside 10 %",
            sorted.len(),
            sorted[sorted.len() / 2],
            w.0,
            w.1,
            w.2 as f32 / 60.0,
            off
        );
    }
    let mut groups = std::collections::BTreeMap::new();
    for r in play.ratios.iter().filter(|r| (r.0 - 1.0).abs() > 0.1) {
        let why = [
            "other",
            "hit or frozen",
            "against another body",
            "crouched",
            "just landed",
        ][r.3 as usize];
        *groups.entry((why, r.1, r.2 / 60)).or_insert(0) += 1;
    }
    for why in [
        "other",
        "hit or frozen",
        "against another body",
        "crouched",
        "just landed",
    ] {
        let all: usize = groups.iter().filter(|k| k.0.0 == why).map(|k| *k.1).sum();
        let worst: Vec<String> = groups
            .iter()
            .filter(|k| k.0.0 == why && *k.1 >= 8)
            .map(|k| format!("seat {} s {}: {}", k.0.1, k.0.2, k.1))
            .collect();
        eprintln!("CHECK off: {why}: {all}; {}", worst.join(", "));
    }
    eprintln!(
        "CHECK through: {} person-frames on foot inside the cart or an outrigger",
        play.through
    );
    for &(t, _, _) in &SLAMS {
        let tip = tail_point(t, 1.0);
        eprintln!(
            "CHECK slam: t {t} tip {:.1} {:.1} {:.1}; the country is at {:.1}",
            tip.x + run(t),
            tip.y,
            tip.z,
            run(t)
        );
    }
    eprintln!(
        "CHECK root: run(3) {:.1}, run(31.6) {:.1}",
        run(3.0),
        run(31.6)
    );
    let mut run_at = Vec::new();
    for f in (0..(10 * 60)).step_by(15) {
        for i in 0..MAX_PLAYERS {
            if (f as f32) / 60.0 < BOARD[i] {
                let p = play.past[f][i].at;
                run_at.push(format!("({:.1}, {:.1})", p.x + run(f as f32 / 60.0), p.z));
            }
        }
    }
    eprintln!("CHECK lines: {}", run_at.join(", "));
    for (seat, t) in [(ELEM, 4.0f32), (BLOOD, 7.2)] {
        let p = play.past[(t * 60.0) as usize][seat].at;
        eprintln!(
            "CHECK stands: seat {seat} at {t} s, country ({:.1}, {:.1}), moving {:.3}",
            p.x + run(t),
            p.z,
            play.past[(t * 60.0) as usize][seat].went
        );
    }
    // 2. Is everybody in the picture doing something.
    let tall = (fov * 0.5).tan();
    let wide = tall * 16.0 / 9.0;
    let seconds = play.past.len() / 60;
    let mut low = (2.0f32, 0);
    for s in 0..seconds {
        let eye = view(play, (s * 60 + 30) as f32 / 60.0);
        let mid = &play.past[s * 60 + 29];
        let (mut there, mut doing) = (0, 0);
        for i in 0..MAX_PLAYERS {
            if (s as f32) + 0.5 >= LASH[i] {
                continue;
            }
            let l = eye.rotation.inverse() * (ORIGIN + mid[i].at + Vec3::Y - eye.translation);
            if l.z < -0.5
                && (l.x / l.z).abs() < wide
                && (l.y / l.z).abs() < tall
                && l.length() < 90.0
            {
                there += 1;
                let went: f32 = (s * 60..s * 60 + 60).map(|f| play.past[f][i].went).sum();
                let busy = (s * 60..s * 60 + 60).any(|f| play.past[f][i].busy);
                if went > 0.5 || busy {
                    doing += 1;
                }
            }
        }
        let share = if there == 0 {
            1.0
        } else {
            doing as f32 / there as f32
        };
        if share < low.0 {
            low = (share, s);
        }
        eprintln!("CHECK busy: second {s}: {doing} of {there}");
    }
    eprintln!(
        "CHECK busy: the lowest share {:.2}, second {}",
        low.0, low.1
    );
    // 3. The tail never rests.
    let tip = |t: f32| tail_point(t, 1.0);
    let (mut still, mut longest, mut at) = (0.0f32, 0.0f32, 0.0);
    let mut t = 2.2;
    while t < 29.0 {
        let v = (tip(t + 1.0 / 30.0) - tip(t)).length() * 30.0;
        still = if v < 1.0 { still + 1.0 / 30.0 } else { 0.0 };
        if still > longest {
            (longest, at) = (still, t);
        }
        t += 1.0 / 30.0;
    }
    eprintln!("CHECK tail: longest under 1 m/s {longest:.2} s (ending {at:.2} s)");
}

fn drive(
    film: ResMut<Film>,
    mut sim: ResMut<Sim>,
    settings: Res<crate::settings::Settings>,
    mut exit: EventWriter<AppExit>,
    mut play: NonSendMut<Play>,
) {
    let mut film = film;
    if film.frame == 0 && sim.cur.frame == 0 {
        sim.cur = World::with_classes(CREW);
        sim.cur.arena = sim::arena::ArenaId::LAB;
        sim.cur.players[RECRUIT].kit = sim::salvage::Carry::novice();
        sim.prev = sim.cur.clone();
    }
    if platform::env("INTRO_CHECK").is_some() {
        while film.frame < (LENGTH * 60.0) as u32 {
            let f = film.frame;
            step(&mut sim.cur, &mut play, f);
            film.frame += 1;
        }
        report(&play, settings.fov_radians());
        film.times.clear();
        exit.write(AppExit::Success);
    }
    let mut t = film.times.get(film.next).copied().unwrap_or(LENGTH);
    film.shot = None;
    if introcut::on() {
        let (n, k, action) = introcut::at(t);
        t = action;
        film.shot = Some((n, k));
    }
    film.t = t;
    // The world is stepped as far as the time being drawn, and every frame is
    // kept: a cut may go back over a moment from another side.
    let want = ((t * 60.0).round() as usize).max(1);
    while play.history.len() < want {
        let mut next = play
            .history
            .last()
            .cloned()
            .unwrap_or_else(|| sim.cur.clone());
        let f = film.frame;
        step(&mut next, &mut play, f);
        play.history.push(next);
        film.frame += 1;
    }
    play.frame = want;
    sim.cur = play.history[want - 1].clone();
    sim.prev = play.history[want.saturating_sub(2)].clone();
    sim.clock.hold(1.0);
}

fn shoot(mut film: ResMut<Film>, mut commands: Commands, mut exit: EventWriter<AppExit>) {
    film.waited += 1;
    // Models, pipelines and the arena's dressing first.
    let warm = if film.next == 0 {
        45
    } else if film.stills {
        4
    } else {
        1
    };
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

fn camera(film: Res<Film>, play: NonSend<Play>, mut cam: Query<&mut Transform, With<MainCamera>>) {
    for mut tr in &mut cam {
        *tr = view(&play, film.t);
    }
}

/// The recruit carries nothing. And each person, their weapon with them, is
/// put where the picture has them: up on the running deck, or up the tail.
#[allow(clippy::type_complexity)]
fn cast_looks(
    film: Res<Film>,
    sim: Res<Sim>,
    play: NonSend<Play>,
    mut arms: Query<(&ArmsMesh, &mut Transform, &mut Visibility), Without<Fighter>>,
    mut scythes: Query<
        (&ScytheMesh, &mut Transform, &mut Visibility),
        (Without<Fighter>, Without<ArmsMesh>),
    >,
    mut spells: Query<
        &mut Visibility,
        (
            Or<(
                With<WingSpanMesh>,
                With<SpellMesh>,
                With<DiscMesh>,
                With<BeamMesh>,
                With<BoltMesh>,
            )>,
            Without<ArmsMesh>,
            Without<ScytheMesh>,
        ),
    >,
    mut bodies: Query<(&Fighter, &mut Transform)>,
) {
    for mut seen in &mut spells {
        *seen = Visibility::Hidden;
    }
    let t = film.t;
    let Some(now) = play.now() else {
        return;
    };
    let moved: [(Vec3, Vec3, Quat); MAX_PLAYERS] =
        std::array::from_fn(|i| (of(sim.cur.players[i].pos), ORIGIN + now[i].at, now[i].turn));
    let shift = |tr: &mut Transform, (from, at, turn): (Vec3, Vec3, Quat)| {
        tr.translation = at + turn * (tr.translation - from);
        tr.rotation = turn * tr.rotation;
    };
    let eye = view(&play, t).translation;
    for (a, mut tr, mut seen) in &mut arms {
        if a.owner == RECRUIT
            || (moved[a.owner].1.distance(eye) < 5.0 && t < 10.0)
            || t > LASH[a.owner] - 1.0
        {
            *seen = Visibility::Hidden;
        }
        shift(&mut tr, moved[a.owner]);
    }
    for (a, mut tr, mut seen) in &mut scythes {
        if t > LASH[a.owner] - 1.0 {
            *seen = Visibility::Hidden;
        }
        shift(&mut tr, moved[a.owner]);
    }
    for (f, mut tr) in &mut bodies {
        shift(&mut tr, moved[f.0]);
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
    mut screen: Query<&mut Node, (Without<ChildOf>, Without<Black>, Without<Caption>)>,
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
#[allow(dead_code)]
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
#[allow(dead_code)]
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
    Hemp,
    Glow,
    Water,
}
const TONES: usize = 27;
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
    [0.17, 0.11, 0.06, 1.0],
    [0.35, 0.85, 1.0, 1.0],
    [0.78, 0.9, 1.0, 0.6],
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
/// The light that goes down with the cart.
#[derive(Component)]
struct Lantern;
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
        meshes.add(
            ConicalFrustum {
                radius_top: 0.41,
                radius_bottom: 0.5,
                height: 1.0,
            }
            .mesh()
            .resolution(9),
        ),
        meshes.add(Sphere::new(0.5).mesh().uv(14, 9)),
        meshes.add(shell()),
        meshes.add(wave(-1.0)),
        meshes.add(wave(1.0)),
    ];
    let tones = COLOURS
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let glow = if i == Tone::Light as usize
                || i == Tone::Violet as usize
                || i == Tone::Red as usize
            {
                0.6
            } else if i == Tone::Glow as usize {
                3.0
            } else if i == Tone::Water as usize {
                1.2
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
                alpha_mode: if c[3] < 1.0 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                ..default()
            })
        })
        .collect();
    super::introland::setup(&mut commands, &mut meshes, &mut materials, run(LENGTH)); // introland
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.85, 0.62),
            intensity: 0.0,
            range: 60.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::default(),
        Lantern,
    ));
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
    mut words: Query<&mut Text, With<Words>>,
    mut black: Query<&mut BackgroundColor, With<Black>>,
) {
    let t = film.t;
    for mut text in &mut words {
        **text = String::new();
    }
    for mut b in &mut black {
        b.0 = Color::srgba(0.0, 0.0, 0.0, ramp(t, 35.7, 36.0));
    }
}

fn lantern(film: Res<Film>, mut light: Query<(&mut PointLight, &mut Transform), With<Lantern>>) {
    let t = film.t;
    for (mut l, mut tr) in &mut light {
        l.intensity = 2_500_000.0 * ramp(t, 31.8, 32.8);
        tr.translation = ORIGIN + cart_at(t).transform_point(Vec3::new(-3.0, 7.0, 2.0));
    }
}

#[allow(clippy::type_complexity)]
fn own_words(mut mine: Query<&mut Visibility, Or<(With<Black>, With<Caption>)>>) {
    for mut seen in &mut mine {
        *seen = Visibility::Visible;
    }
}

/// The pieces of one picture.
#[derive(Default)]
struct Scene(Vec<(Form, Tone, Transform)>, Vec<super::introcast::Cast>); // introcast

impl Scene {
    fn put(&mut self, form: Form, tone: Tone, at: Transform) {
        self.0.push((form, tone, at));
    }

    fn boxed(&mut self, tone: Tone, at: Vec3, size: Vec3, turn: Quat) {
        self.put(
            Form::Box,
            tone,
            Transform {
                translation: at,
                rotation: turn,
                scale: size,
            },
        );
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
        self.put(
            Form::Ball,
            tone,
            Transform {
                translation: at,
                rotation: Quat::IDENTITY,
                scale: size,
            },
        );
    }
}

fn draw(
    film: Res<Film>,
    play: NonSend<Play>,
    mut kit: ResMut<Kit>,
    mut commands: Commands,
    mut pieces: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        With<Piece>,
    >,
) {
    let t = film.t;
    let mut s = Scene::default();
    let e = warp(t);
    let at = play
        .now()
        .map_or([Vec3::ZERO; MAX_PLAYERS], |f| f.map(|p| p.at));
    let proof = platform::env("INTRO_PROOF").is_some();
    if proof {
        land(&mut s, 0.0);
        cart(&mut s, 0.0, 14.0, [Vec2::ZERO; 2]);
    } else {
        commands.queue(super::introland::show(super::introland::Show {
            t,
            gone: run(t),
            origin: ORIGIN,
            burst: (1.8, ROOT.into()),
            slams: &FURROWS,
            furrow_from: (t > 10.1).then(|| run(10.0)),
            cave: t - 32.2,
            body: super::introland::body_asked(tail_point(t, 0.0) + Vec3::X * run(t))
                .or_else(|| reveal(t)),
        })); // introland
        tail(&mut s, t);
        let n = play.frame;
        let lean = |back: usize| {
            play.mast
                .get(n.saturating_sub(back))
                .copied()
                .unwrap_or(Vec2::ZERO)
        };
        cart(&mut s, t, e, [lean(1), lean(13)]);
        if let Some(people) = play.now() {
            ropes(&mut s, t, people);
        }
        moves(&mut s, t, warp_moves(t), &at);
        // The Elementalist stands at her spot (country metres) as she casts.
        let stood = Vec3::new(14.9 - run(3.4), 0.0, 7.3); // introcast
        commands.queue(super::introcast::show(
            std::mem::take(&mut s.1),
            ORIGIN,
            stood,
            BLOOD,
        )); // introcast
        irons(&mut s, t, e, &at);
        let shot = film.shot.map_or("", |(n, _)| introcut::SHOTS[n].name);
        if shot == "dace runs" {
            // The stone he runs up.
            let foot = at[DACE] - Vec3::Y * 0.35;
            let back = (foot - plate_at(t)).with_y(0.0).normalize_or(-Vec3::X);
            let base = Vec3::new(foot.x, -0.6, foot.z) + back * 2.2;
            s.bar(Form::Taper, Tone::Stone, base, foot, 1.5);
            s.ball(Tone::Stone, foot, Vec3::new(1.4, 0.6, 1.4));
        }
        if shot == "plate cracks" {
            // The weapon's head coming down.
            let down = ramp(t, 5.45, 5.68).powi(2);
            let head = plate_at(t) + Vec3::new(-0.3, 2.3 - 1.8 * down, 0.2);
            s.boxed(
                Tone::Iron,
                head,
                Vec3::new(1.1, 0.75, 0.75),
                Quat::from_rotation_z(-0.3),
            );
            s.bar(
                Form::Rod,
                Tone::Wood,
                head,
                head + Vec3::new(-1.9, 1.3, 0.3),
                0.16,
            );
        }
        if shot == "reaver" {
            // Her shadow on the tail under her.
            let p = Vec3::new(at[REAVER].x, plate_at(t).y + 0.12, at[REAVER].z);
            s.ball(Tone::Dark, p, Vec3::new(1.8, 0.07, 1.8));
        }
        if shot == "axes" {
            let (grip, head) = axe(t);
            s.bar(
                Form::Rod,
                Tone::Wood,
                grip - (head - grip) * 0.2,
                head,
                0.09,
            );
            s.boxed(
                Tone::Stone,
                head,
                Vec3::new(0.1, 0.34, 0.5),
                cart_at(t).rotation,
            );
        }
        if shot == "maren" {
            // The lance forming over her shoulder.
            let grown = ramp(t, 7.45, 8.15);
            let at = at[MAREN] + Vec3::new(0.0, 2.15, 0.0);
            s.ball(Tone::Light, at, Vec3::splat(0.08 + 0.16 * grown));
            for n in 0..6u32 {
                let a = n as f32 * 1.05 + t * 9.0;
                let out = Vec3::new(a.cos(), a.sin(), (a * 0.7).sin() * 0.4);
                s.bar(
                    Form::Spike,
                    Tone::Dark,
                    at + out * (0.9 - 0.5 * grown),
                    at + out * 0.2,
                    0.09,
                );
            }
        }
        if film
            .shot
            .is_some_and(|(n, _)| matches!(introcut::SHOTS[n].name, "plate cracks" | "dace runs"))
        {
            s.0.retain(|p| !matches!(p.1, Tone::Bear | Tone::BearRim));
        }
        under(&mut s, t);
    }
    for (_, _, piece) in &mut s.0 {
        piece.translation += ORIGIN;
    }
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
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(paint),
                    *at,
                    Visibility::Visible,
                    Piece,
                ))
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

/// Under the ground: the Underfall's crystals far below, and the river going
/// down beside them.
fn under(s: &mut Scene, t: f32) {
    if t < 32.4 {
        return;
    }
    // The dark of the cavern, open only where the ground gave way.
    let rock = |s: &mut Scene, at: Vec3, size: Vec3| s.boxed(Tone::Dark, at, size, Quat::IDENTITY);
    rock(
        s,
        Vec3::new(10.0, -112.0, 2.0),
        Vec3::new(130.0, 1.0, 100.0),
    );
    for x in [-30.0f32, 62.0] {
        rock(s, Vec3::new(x, -59.0, 2.0), Vec3::new(1.0, 108.0, 76.0));
    }
    for z in [-33.0f32, 39.0] {
        rock(s, Vec3::new(16.0, -59.0, z), Vec3::new(92.0, 108.0, 1.0));
    }
    for n in 0..150u32 {
        let at = Vec3::new(
            -24.0 + 80.0 * hash(n, 160),
            -75.0 - 30.0 * hash(n, 161),
            2.0 + (hash(n, 162) - 0.5) * 66.0,
        );
        let high = 3.0 + 9.0 * hash(n, 163).powi(2);
        let lean = Vec3::new(hash(n, 164) - 0.5, 1.0, hash(n, 165) - 0.5).normalize() * high;
        s.bar(Form::Spike, Tone::Glow, at, at + lean, high * 0.22);
    }
}

/// The plain, the trail, what grows on it, and what the running throws up.
fn land(s: &mut Scene, t: f32) {
    // introland: now only the running proof's ground
    let gone = run(t);
    let e = warp(t);
    let span = 320.0;
    let wrap = |x: f32| (x - gone + 120.0).rem_euclid(span) - 120.0;
    // Ground that falls in at the end: the tiles over the hole give place to
    // a few big slabs, which tip in from its edges.
    let broken = |x: f32, z: f32| x > -20.0 && x < 48.0 && z.abs() < 24.0;
    if e > 50.2 {
        for n in 0..10u32 {
            let side = if n < 5 { -1.0f32 } else { 1.0 };
            let x = -13.0 + 13.8 * (n % 5) as f32;
            let when = 50.3 + 0.3 * hash(n, 3) + 0.15 * (4 - n % 5) as f32;
            let d = (e - when).max(0.0);
            let turn = Quat::from_rotation_x(side * (0.45 * d * d).min(1.35))
                * Quat::from_rotation_y((hash(n, 5) - 0.5) * 0.12 * d);
            let edge = Vec3::new(x, -0.9 * d * d, side * 24.0);
            let at = edge + turn * Vec3::new(0.0, -1.0, -side * 12.0);
            s.boxed(Tone::Grass, at, Vec3::new(13.6, 2.0, 23.6), turn);
            s.boxed(
                Tone::Earth,
                at - turn * Vec3::Y * 2.2,
                Vec3::new(12.0, 2.6, 21.0),
                turn,
            );
        }
    }
    let tile = 8.0;
    for i in 0..40u32 {
        for j in 0..28u32 {
            let x = wrap(i as f32 * tile);
            let z = j as f32 * tile - 108.0;
            let n = i * 97 + j;
            let tone = if hash(i / 2, j / 2) > 0.5 {
                Tone::Grass
            } else {
                Tone::Grass2
            };
            if broken(x, z) && e > 50.2 {
                continue;
            }
            s.boxed(
                tone,
                Vec3::new(x, -1.0 + hash(n, 1) * 0.02, z),
                Vec3::new(tile + 0.05, 2.0, tile + 0.05),
                Quat::IDENTITY,
            );
        }
    }
    // The dark under it.
    if e > 50.0 {
        s.boxed(
            Tone::Dark,
            Vec3::new(14.0, -40.0, 0.0),
            Vec3::new(76.0, 1.0, 56.0),
            Quat::IDENTITY,
        );
        for side in [-25.0, 25.0] {
            s.boxed(
                Tone::Earth,
                Vec3::new(14.0, -21.0, side),
                Vec3::new(72.0, 38.0, 1.0),
                Quat::IDENTITY,
            );
        }
        s.boxed(
            Tone::Earth,
            Vec3::new(49.0, -21.0, 0.0),
            Vec3::new(1.0, 38.0, 50.0),
            Quat::IDENTITY,
        );
        for n in 0..90u32 {
            let y = -3.0 - 34.0 * hash(n, 123);
            let z = if n % 2 == 0 { 24.0 } else { -24.0 };
            let at = Vec3::new(6.0 + 42.0 * hash(n, 124), y, z);
            s.boxed(
                Tone::Dirt,
                at,
                Vec3::new(3.0 + 6.0 * hash(n, 125), 0.8, 2.0),
                Quat::from_rotation_z(hash(n, 126) - 0.5),
            );
        }
    }
    // A far line of broken wood, so that the plain has an edge.
    for n in 0..260u32 {
        let a = hash(n, 120) * std::f32::consts::TAU;
        let r = 125.0 + 45.0 * hash(n, 121);
        let at = Vec3::new(a.cos() * r, 0.0, a.sin() * r);
        let h = 4.0 + 9.0 * hash(n, 122);
        s.bar(
            Form::Spike,
            if n % 3 == 0 {
                Tone::DarkWood
            } else {
                Tone::Turf
            },
            at,
            at + Vec3::Y * h,
            5.0,
        );
    }
    // The torn trail the column followed, and what lies about.
    for n in 0..170u32 {
        let x = wrap(hash(n, 10) * span);
        let z = (hash(n, 11) - 0.5) * 16.0 + 1.5;
        if broken(x, z) && e > 50.2 {
            continue;
        }
        let tone = if n % 3 == 0 { Tone::Earth } else { Tone::Dirt };
        let size = Vec3::new(
            1.0 + 3.0 * hash(n, 12),
            0.08 + 0.3 * hash(n, 13) * hash(n, 14),
            0.6 + 1.6 * hash(n, 15),
        );
        s.boxed(
            tone,
            Vec3::new(x, 0.04, z),
            size,
            Quat::from_rotation_y(hash(n, 16) * 6.0),
        );
    }
    // Broken trees and stones, near and far.
    for n in 0..120u32 {
        let x = wrap(hash(n, 20) * span);
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        // Nothing near while the cart stands.
        let z = side * (13.0 + hash(n, 21).powi(2) * 80.0);
        if t < 10.0 && x < 2.0 && x > -34.0 && z.abs() < 24.0 {
            continue;
        }
        let z = if t > 11.0 && n % 4 == 0 {
            side * (8.0 + hash(n, 22) * 3.0)
        } else {
            z
        };
        let foot = Vec3::new(x, 0.0, z);
        if broken(x, z) && e > 50.2 {
            continue;
        }
        if n % 5 == 4 {
            let r = 0.6 + 1.6 * hash(n, 23);
            s.boxed(
                Tone::Stone,
                foot + Vec3::Y * r * 0.25,
                Vec3::new(r, r * 0.7, r * 0.9),
                Quat::from_euler(EulerRot::XYZ, 0.3, hash(n, 24) * 6.0, 0.2),
            );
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
        if z.abs() < 7.0 || (broken(x, z) && e > 50.2) {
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
    // The furrows the flukes cut, and the earth curling off them.
    if t > 10.1 {
        let long = gone.min(110.0);
        let swing = cart_at(t);
        let flat = Transform::from_rotation(Quat::from_rotation_y(heading(t)));
        for side in [-1.0f32, 1.0] {
            let z = side * 5.6;
            s.put(
                Form::Box,
                Tone::Earth,
                flat * Transform {
                    translation: Vec3::new(-4.0 - long * 0.5, 0.05, z),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::new(long + 0.5, 0.1, 1.6),
                },
            );
            s.put(
                Form::Box,
                Tone::Dirt,
                flat * Transform {
                    translation: Vec3::new(-4.0 - long * 0.5, 0.2, z + side * 1.2),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::new(long + 0.5, 0.45, 0.8),
                },
            );
            let fast = speed(t) / 20.6;
            if fast < 0.05 {
                continue;
            }
            let wave = if side > 0.0 {
                Form::WaveRight
            } else {
                Form::WaveLeft
            };
            let crest = 1.0 + 0.55 * knock(t).min(1.6);
            for n in 0..6u32 {
                // One roll's life: up off the fluke, back past the cart, down.
                let k = (t * 1.7 + n as f32 / 6.0 + if side > 0.0 { 0.07 } else { 0.0 }).fract();
                let tall = (std::f32::consts::PI * (0.12 + 0.88 * k)).sin().max(0.0);
                let at = Transform {
                    translation: Vec3::new(6.5 - 17.0 * k, -0.9 * k * k, side * (5.0 + 2.6 * k)),
                    rotation: Quat::from_rotation_y(side * (0.1 + 0.2 * k))
                        * Quat::from_rotation_x(side * 0.5 * k * k),
                    scale: Vec3::new(
                        8.5 + 3.0 * k,
                        3.4 * tall * fast * crest * (0.85 + 0.3 * hash(n, 72)),
                        1.7 + 1.6 * k,
                    ),
                };
                let tone = if n % 2 == 0 { Tone::Dirt } else { Tone::Earth };
                let carried = if k < 0.3 { swing } else { flat };
                s.put(wave, tone, carried * at);
            }
        }
    }
}

/// When it beats the ground on the run.
const RIDE_SLAMS: [f32; 4] = [13.2, 15.9, 18.6, 20.7];

/// When each of the five blows lands.
const BLOWS: [f32; 6] = [4.75, 5.6, 6.4, 7.2, 8.2, 8.8];

/// The tail's four points at `t`: from the root in the ground to the tip.
fn tail_keys(t: f32) -> [Vec3; 4] {
    let pt = |i: usize| -> Vec3 {
        let under = [40.0, -12.0 - 3.0 * i as f32, -8.0];
        // Burst out, sweep, rear over the recruit's way, slam across it, and
        // on into the columns.
        let burst = [
            [40.0, -4.0, -10.0],
            [38.0, 12.0, -8.0],
            [28.0, 17.0, 4.0],
            [16.0, 9.0, 13.0],
        ][i];
        let sweep = [
            [40.0, -4.0, -10.0],
            [37.0, 12.0, 0.0],
            [26.0, 13.0, -13.0],
            [14.0, 6.0, -12.0],
        ][i];
        let rear = [
            [40.0, -4.0, -10.0],
            [28.0, 13.0, 3.0],
            [18.0, 15.0, 11.0],
            [9.0, 10.0, 14.0],
        ][i];
        let slam = [
            [40.0, -4.0, -10.0],
            [27.0, 5.0, 3.0],
            [17.0, 2.0, 10.0],
            [8.0, 0.4, 11.5],
        ][i];
        let held = [
            [40.0, -4.0, -10.0],
            [26.0, 4.0, -13.0],
            [16.0, 1.0, -3.0],
            [18.0, 1.5, 16.0],
        ][i];
        let ahead = [
            [52.0, -5.0, 0.0],
            [40.0, 9.0, 0.0],
            [28.0, 5.0, 0.0],
            [17.0, 3.2, 0.0],
        ][i];
        let sunk = [
            [52.0, -10.0, 0.0],
            [40.0, -1.0, 0.0],
            [30.0, 0.8, 0.0],
            [18.0, 0.6, 0.0],
        ][i];
        let mut at = v(keys(
            t,
            &[
                (1.2, under),
                (2.3, burst),
                (3.2, sweep),
                (3.9, rear),
                (4.25, slam),
                (4.8, held),
                (9.4, held),
                (10.9, ahead),
                (21.0, ahead),
                (25.0, sunk),
            ],
        ));
        // Pinned between the columns: it strains, bucks, and jerks at each
        // blow. The tip and the root most, the plate least.
        let pinned = ramp(t, 4.6, 5.0) * (1.0 - ramp(t, 9.2, 10.0));
        let jerk: f32 = BLOWS
            .iter()
            .filter(|&&b| t >= b)
            .map(|&b| (-(t - b) * 4.0).exp() * ((t - b) * 17.0).sin())
            .sum();
        at.y += pinned * [0.5, 1.6, 0.5, 3.5][i] * ((t * 4.3 + i as f32 * 1.9).sin() * 0.6 + jerk);
        at.z += pinned * [0.3, 1.0, 0.3, 4.0][i] * ((t * 3.1 + i as f32).sin() * 0.7 + jerk * 0.7);
        // Whipping from side to side across the way, as it runs.
        let whipping = ramp(t, 10.4, 12.0) * (1.0 - ramp(t, 21.0, 25.0));
        at.z += whipping * [2.0, 9.0, 8.0, 4.0][i] * whip(t - i as f32 * 0.12);
        // On the run it beats the ground on its way.
        for &b in &RIDE_SLAMS {
            let d = (t - b) / 0.4;
            at.y -= [0.0, 2.0, 5.5, 4.0][i] * (-d * d).exp();
        }
        // The root keeps its place in the country till the tail tears free.
        if i == 0 {
            let free = ramp(t, 9.4, 10.9);
            at.x = (ROOT.0 - run(t)) * (1.0 - free) + at.x * free;
        }
        // Never at rest.
        let live = ramp(t, 1.8, 2.3);
        let i_f = i as f32;
        let live = if i == 0 { 0.0 } else { live };
        at.z += live * i_f * 0.75 * (t * 3.1 - i_f * 1.4).sin();
        at.y += live * i_f * 0.45 * (t * 4.3 - i_f).sin().abs();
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
        s.put(
            Form::Taper,
            Tone::Belly,
            Transform {
                translation: mid,
                rotation: turn,
                scale: Vec3::new(r * 1.75, len * 1.12, r * 1.75),
            },
        );
        // The plate over its back, and a spine.
        let up = (Vec3::Y - d * d.y).normalize_or(Vec3::X);
        let side = d.cross(up);
        let face = Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up)));
        let tone = if n % 2 == 0 {
            Tone::Plate
        } else {
            Tone::Plate2
        };
        s.boxed(
            tone,
            mid + up * r * 0.62,
            Vec3::new(r * 1.55, r * 0.55, len * 0.92),
            face,
        );
        for k in [-1.0f32, 1.0] {
            let lean = Quat::from_axis_angle(d, -k * 0.85);
            let out = lean * up;
            s.boxed(
                tone,
                mid + out * r * 0.72,
                Vec3::new(r * 0.95, r * 0.42, len * 0.88),
                lean * face,
            );
        }
        if n % 2 == 1 {
            s.bar(
                Form::Spike,
                Tone::Stone,
                mid + up * r * 0.7,
                mid + up * r * 1.45 - d * r * 0.3,
                r * 0.5,
            );
        }
    }
    let tip = bezier(p, 1.0);
    let d = (tip - bezier(p, 0.95)).normalize_or(Vec3::Y);
    s.bar(Form::Spike, Tone::Plate, tip, tip + d * 3.0, 1.1 * fat);
}

fn tail(s: &mut Scene, t: f32) {
    let e = warp(t);
    if t < 29.0 {
        chain(
            s,
            tail_keys(t),
            1.0 + 0.3 * ramp(t, 10.4, 12.0) * (1.0 - ramp(t, 21.0, 25.0)),
        );
    } else {
        // Up out of the ground to one side, and down across the way.
        let k =
            |a: [f32; 3], b: [f32; 3], c: [f32; 3]| v(keys(e, &[(48.0, a), (49.2, b), (50.3, c)]));
        let p = [
            k(
                [30.0, -8.0, -34.0],
                [30.0, -3.0, -32.0],
                [30.0, -3.0, -30.0],
            ),
            k(
                [30.0, -10.0, -28.0],
                [28.0, 30.0, -34.0],
                [27.0, 11.0, -14.0],
            ),
            k([30.0, -12.0, -22.0], [26.0, 38.0, -12.0], [24.0, 2.0, 2.0]),
            k([30.0, -14.0, -16.0], [22.0, 30.0, 6.0], [23.0, 0.0, 24.0]),
        ];
        let sink = -(e - 51.0).max(0.0).powi(2) * 2.0;
        chain(s, p.map(|x| x + Vec3::Y * sink), 1.15);
        // Where it hits.
    }
}

/// When each heavy part of the opening arrives, and how hard.
const LANDINGS: [(f32, f32); 6] = [
    (8.7, 1.0),
    (9.15, 1.0),
    (10.2, 0.7),
    (11.2, 0.6),
    (12.3, 0.5),
    (13.0, 0.25),
];

/// What is left of the shake of the landings.
fn thud(t: f32) -> f32 {
    LANDINGS
        .iter()
        .filter(|&&(at, _)| t >= at)
        .map(|&(at, hard)| hard * (-(t - at) * 8.0).exp())
        .sum()
}

/// The axe hand's swing at `t`: where his grip is and where the head, in the
/// picture.
fn axe(t: f32) -> (Vec3, Vec3) {
    let cart = cart_at(t);
    let down = ramp(t, 30.62, 30.9).powi(2);
    let grip = Vec3::new(3.6, DECK + 1.95, -2.2).lerp(Vec3::new(3.6, DECK + 1.3, -1.75), down);
    let angle = -0.7 + 2.45 * down;
    let head = grip + Vec3::new(0.0, angle.cos(), angle.sin()) * 0.75;
    (cart.transform_point(grip), cart.transform_point(head))
}

/// When the first line parts.
const SNAP: f32 = 49.66;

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
fn cart(s: &mut Scene, now: f32, t: f32, lean: [Vec2; 2]) {
    let fall = if platform::env("INTRO_PROOF").is_some() {
        Transform::IDENTITY
    } else {
        cart_at(now)
    };
    let mut own = Scene::default();
    let c = &mut own;
    let level = Quat::IDENTITY;
    // Skids, hull and deck.
    for side in [-2.0f32, 2.0] {
        c.boxed(
            Tone::DarkWood,
            Vec3::new(0.0, 0.18, side),
            Vec3::new(14.0, 0.36, 0.5),
            level,
        );
        c.bar(
            Form::Rod,
            Tone::DarkWood,
            Vec3::new(6.9, 0.2, side),
            Vec3::new(8.2, 1.0, side),
            0.45,
        );
        for x in [-5.0f32, -1.5, 2.0, 5.0] {
            c.boxed(
                Tone::Iron,
                Vec3::new(x, 0.65, side),
                Vec3::new(0.3, 0.7, 0.3),
                level,
            );
        }
    }
    c.boxed(
        Tone::DarkWood,
        Vec3::new(0.0, 1.05, 0.0),
        Vec3::new(13.0, 0.5, 4.6),
        level,
    );
    for n in 0..13 {
        let x = -6.0 + n as f32;
        c.boxed(
            Tone::Wood,
            Vec3::new(x, 1.38, 0.0),
            Vec3::new(0.93, 0.24, 5.0),
            level,
        );
    }
    for side in [-2.45f32, 2.45] {
        c.boxed(
            Tone::Iron,
            Vec3::new(0.0, 1.32, side),
            Vec3::new(13.2, 0.3, 0.16),
            level,
        );
        for x in [-6.0f32, -3.0] {
            c.boxed(
                Tone::Wood,
                Vec3::new(x, 1.95, side),
                Vec3::new(0.18, 1.0, 0.18),
                level,
            );
        }
        c.boxed(
            Tone::Wood,
            Vec3::new(-4.5, 2.45, side),
            Vec3::new(3.2, 0.14, 0.14),
            level,
        );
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
        let at =
            up.lerp(down, out) + Vec3::Y * (std::f32::consts::PI * out.clamp(0.0, 1.0)).sin() * 1.2;
        c.boxed(Tone::DarkWood, at, Vec3::new(10.0, 0.4, 0.7), level);
        c.bar(
            Form::Rod,
            Tone::DarkWood,
            at + Vec3::X * 4.9,
            at + Vec3::new(6.2, 0.8, 0.0),
            0.5,
        );
    }
    // The flukes, ploughs folded down from under the hull.
    let fluke = ramp(t, 9.0, 10.2);
    for side in [-1.0f32, 1.0] {
        let hinge = Vec3::new(-2.0, 1.0, side * 2.6);
        let dir = swung(
            Vec3::new(0.0, 1.0, side * 0.15),
            Vec3::new(-0.45, -0.55, side * 1.1),
            fluke,
        );
        c.bar(Form::Box, Tone::Iron, hinge, hinge + dir * 2.0, 0.45);
        let turn = Quat::from_rotation_arc(Vec3::Y, dir);
        c.put(
            Form::Spike,
            Tone::Iron,
            Transform {
                translation: hinge + dir * 2.6,
                rotation: turn,
                scale: Vec3::new(1.9, 1.8, 0.5),
            },
        );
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
        c.bar(
            Form::Box,
            Tone::DarkWood,
            pivot - fwd * 1.1,
            pivot + fwd * 2.0,
            0.38,
        );
        let nose = pivot + fwd * 1.7;
        // The bow's arms, folded back until it is up.
        for k in [-1.0f32, 1.0] {
            let end = nose + Vec3::new(-0.6 - 0.9 * (1.0 - up), 0.0, k * (0.25 + 1.15 * up));
            c.bar(Form::Box, Tone::Iron, nose, end, 0.16);
            c.bar(Form::Rod, Tone::Line, end, pivot - fwd * 0.4, 0.07);
        }
        // Loaded until it fires.
        if t < 25.4 {
            c.bar(
                Form::Rod,
                Tone::Stone,
                nose - fwd * 1.0,
                nose + fwd * 1.1,
                0.14,
            );
            c.bar(
                Form::Spike,
                Tone::Iron,
                nose + fwd * 1.1,
                nose + fwd * 1.8,
                0.42,
            );
        }
        if side > 0.0 && t > SNAP {
            for piece in &mut c.0[first..] {
                piece.2 = bent(t) * piece.2;
            }
        }
    }
    // The mast, on the cart from the start: it leans and whips, its top late,
    // and cracks when the ground goes.
    {
        let crack = ramp(t, 50.7, 51.6);
        let turns = [
            leaning(lean[0] * 0.07),
            leaning(lean[0] * 0.16),
            leaning(lean[1] * 0.3)
                * Quat::from_rotation_z(
                    -0.3 * (-(now - 32.75).max(0.0) * 4.0).exp()
                        * ((now - 32.75).max(0.0) * 16.0).sin(),
                )
                * Quat::from_rotation_z(-0.95 * crack)
                * Quat::from_rotation_x(0.3 * crack),
        ];
        let mut foot = MAST - Vec3::Y * 0.2;
        for (k, turn) in turns.into_iter().enumerate() {
            let top = foot + turn * Vec3::Y * 3.2;
            c.bar(Form::Rod, Tone::DarkWood, foot, top, 0.6 - 0.07 * k as f32);
            c.bar(
                Form::Rod,
                Tone::Iron,
                foot.lerp(top, 0.82),
                foot.lerp(top, 0.9),
                0.68 - 0.07 * k as f32,
            );
            if k == 2 {
                let yard = foot.lerp(top, 0.3);
                c.bar(
                    Form::Rod,
                    Tone::Wood,
                    yard - Vec3::Z * 1.1,
                    yard + Vec3::Z * 2.4,
                    0.22,
                );
                c.bar(
                    Form::Spike,
                    Tone::Wood,
                    yard - Vec3::Z * 1.1,
                    yard + Vec3::new(0.0, -0.3, -1.6),
                    0.2,
                );
                for corner in [Vec3::new(-6.0, DECK, -2.3), Vec3::new(6.0, DECK, 2.3)] {
                    c.bar(Form::Rod, Tone::DarkWood, yard, corner, 0.06);
                }
            }
            foot = top;
        }
    }
    // The line drums.
    let free = ramp(t, 12.2, 13.0);
    for side in [-1.4f32, 1.4] {
        let at = Vec3::new(1.6, DECK + 0.75, side);
        let spin = Quat::from_rotation_z(-free * 2.0 - run(now) * 0.3 - ramp(t, 25.4, 26.4) * 20.0);
        let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        c.put(
            Form::Rod,
            Tone::Line,
            Transform {
                translation: at,
                rotation: spin * lie,
                scale: Vec3::new(1.0, 0.9, 1.0),
            },
        );
        for k in [-0.5f32, 0.5] {
            c.put(
                Form::Rod,
                Tone::Iron,
                Transform {
                    translation: at + Vec3::Z * k,
                    rotation: spin * lie,
                    scale: Vec3::new(1.45, 0.12, 1.45),
                },
            );
            c.boxed(
                Tone::Iron,
                at + Vec3::new(0.0, 0.0, k * 1.15),
                Vec3::new(1.3, 0.16, 0.1),
                spin,
            );
        }
    }
    let dip = Vec3::Y * -0.22 * thud(t) * (t * 26.0).cos();
    for (form, tone, mut at) in own.0 {
        at.translation += dip;
        s.put(form, tone, fall * at);
    }
}

/// A turn of rope flat about `at`.
fn hoop(s: &mut Scene, at: Vec3, turn: Quat, wide: f32) {
    let p = |i: u32| {
        at + turn * (Quat::from_rotation_y(i as f32 / 8.0 * std::f32::consts::TAU) * Vec3::X * wide)
    };
    for i in 0..8 {
        s.bar(Form::Rod, Tone::Hemp, p(i), p(i + 1), 0.045);
    }
}

/// Where a body's rope goes: the waist, its side and front, and the mast end.
fn roped(p: &Shown, cart: &Transform, seat: usize) -> (Vec3, Vec3, Vec3, Vec3) {
    let waist = p.at + p.turn * Vec3::Y * (1.02 - 0.16 * p.dip);
    let side = p.turn * Vec3::new(-p.yaw.sin(), 0.0, p.yaw.cos());
    let front = p.turn * Vec3::new(p.yaw.cos(), 0.0, p.yaw.sin());
    let toward = (spot(seat) - Vec2::new(MAST.x, MAST.z)).normalize_or(Vec2::X);
    let on = cart.transform_point(MAST + Vec3::new(toward.x * 0.32, 1.15, toward.y * 0.32));
    (waist, side, front, on)
}

/// Two turns of tarred hemp hard round each waist, a knot, and lines to the
/// timber that go taut as the body swings away and sag as it comes back.
fn ropes(s: &mut Scene, t: f32, people: &[Shown; MAX_PLAYERS]) {
    let cart = cart_at(t);
    for (i, p) in people.iter().enumerate() {
        if introcut::on() && i == AXE_A && t > 30.2 {
            continue;
        }
        let thrown = ramp(t, LASH[i] - 0.8, LASH[i]);
        if thrown <= 0.0 {
            continue;
        }
        let (waist, side, front, on) = roped(p, &cart, i);
        for up in [-0.025f32, 0.03] {
            let at = |k: u32| {
                let a = k as f32 / 10.0 * std::f32::consts::TAU;
                waist + Vec3::Y * up + side * a.cos() * 0.195 + front * a.sin() * 0.155
            };
            for k in 0..10 {
                s.bar(Form::Rod, Tone::Hemp, at(k), at(k + 1), 0.035);
            }
        }
        let near = if (on - waist).dot(side) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let knot = waist + side * near * 0.21;
        s.ball(Tone::Hemp, knot, Vec3::splat(0.1));
        let lean = Vec3::new(p.lean.x, 0.0, p.lean.y);
        for edge in [-1.0f32, 1.0] {
            let from = waist + side * edge * 0.19 - front * 0.07;
            // Out round the far side first, then home.
            let toward = (spot(i) - Vec2::new(MAST.x, MAST.z)).normalize_or(Vec2::X);
            let out = Vec3::new(-toward.y, 0.0, toward.x)
                * edge
                * 0.9
                * (std::f32::consts::PI * thrown).sin();
            let end = from.lerp(on + side * edge * 0.12, thrown) + out;
            let slack = (0.1 + lean.dot(side * edge) * 0.8).clamp(0.0, 0.3) * thrown;
            let mid = from.lerp(end, 0.5) - Vec3::Y * slack;
            s.bar(Form::Rod, Tone::Hemp, from, mid, 0.035);
            s.bar(Form::Rod, Tone::Hemp, mid, end, 0.035);
        }
        if thrown >= 1.0 {
            hoop(
                s,
                cart.transform_point(MAST + Vec3::Y * (0.92 + 0.055 * i as f32)),
                cart.rotation,
                0.33,
            );
        }
    }
}

/// The body below the waist and above it, set for a cast: the hips down by
/// `low`, the trunk bent `bend` forward, the head `up`; feet where `feet` says
/// from where they were.
fn stand(
    bones: &mut Query<&mut Transform, Without<Fighter>>,
    rig: [Entity; view::skeleton::JOINT_COUNT],
    low: f32,
    bend: f32,
    up: f32,
    feet: [Vec3; 2],
    w: f32,
) {
    use view::skeleton::Joint;
    let get = |bones: &Query<&mut Transform, Without<Fighter>>, j: Joint| {
        bones
            .get(rig[j as usize])
            .map_or(Vec3::ZERO, |x| x.translation)
    };
    let was = [get(bones, Joint::FootL), get(bones, Joint::FootR)];
    for (k, &e) in rig.iter().enumerate() {
        let is_foot = [Joint::FootL, Joint::ToeL, Joint::FootR, Joint::ToeR]
            .iter()
            .any(|&j| j as usize == k);
        if !is_foot && let Ok(mut x) = bones.get_mut(e) {
            x.translation.y -= low * w;
        }
    }
    for (n, leg) in [
        [Joint::ThighL, Joint::ShinL, Joint::FootL],
        [Joint::ThighR, Joint::ShinR, Joint::FootR],
    ]
    .into_iter()
    .enumerate()
    {
        let goal = was[n].lerp(feet[n], w);
        let moved = goal - was[n];
        // A foot set well back takes its knee to the ground.
        let pole = if feet[n].z < -0.3 {
            Vec3::new(0.0, -1.0, 0.4)
        } else {
            Vec3::Z
        };
        reach(bones, leg.map(|j| rig[j as usize]), goal, pole);
        if let Ok(mut x) =
            bones.get_mut(rig[if n == 0 { Joint::ToeL } else { Joint::ToeR } as usize])
        {
            x.translation += moved;
        }
    }
    let waist = get(bones, Joint::Spine);
    let lean = Quat::from_rotation_x(bend * w);
    for j in [
        Joint::Chest,
        Joint::Neck,
        Joint::Head,
        Joint::ClavicleL,
        Joint::ArmL,
        Joint::ForearmL,
        Joint::HandL,
        Joint::ClavicleR,
        Joint::ArmR,
        Joint::ForearmR,
        Joint::HandR,
    ] {
        if let Ok(mut x) = bones.get_mut(rig[j as usize]) {
            x.translation = waist + lean * (x.translation - waist);
            x.rotation = lean * x.rotation;
        }
    }
    let neck = get(bones, Joint::Neck);
    let tip = Quat::from_rotation_x(-(up + bend * 0.7) * w);
    for j in [Joint::Neck, Joint::Head] {
        if let Ok(mut x) = bones.get_mut(rig[j as usize]) {
            x.translation = neck + tip * (x.translation - neck);
            x.rotation = tip * x.rotation;
        }
    }
}

/// The Elementalist hauling stone out of the ground.
fn raising(
    bones: &mut Query<&mut Transform, Without<Fighter>>,
    rig: [Entity; view::skeleton::JOINT_COUNT],
    t: f32,
) {
    use view::skeleton::Joint;
    let w = ramp(t, 3.25, 3.55) * (1.0 - ramp(t, 5.3, 5.55));
    if w <= 0.0 {
        return;
    }
    let drag = ramp(t, 3.7, 4.3);
    let shut = ramp(t, 4.3, 4.55);
    let strain = ((t * 37.0).sin() * 0.012 + (t * 23.0).sin() * 0.008) * ramp(t, 3.8, 4.2);
    let low = 0.34 - 0.2 * drag;
    let bend = 0.55 * (1.0 - drag) - 0.14 * drag;
    let side = |x: f32| Vec3::new(x, 0.09, 0.0);
    let get = |bones: &Query<&mut Transform, Without<Fighter>>, j: Joint| {
        bones
            .get(rig[j as usize])
            .map_or(Vec3::ZERO, |x| x.translation)
    };
    let l_is = (get(bones, Joint::ThighL).x - get(bones, Joint::ThighR).x).signum();
    stand(
        bones,
        rig,
        low,
        bend,
        0.3 * drag,
        [
            side(0.36 * l_is) + Vec3::Z * 0.16,
            side(-0.36 * l_is) - Vec3::Z * 0.14,
        ],
        w,
    );
    for arm in [
        [Joint::ArmL, Joint::ForearmL, Joint::HandL],
        [Joint::ArmR, Joint::ForearmR, Joint::HandR],
    ] {
        let (shoulder, hand) = (get(bones, arm[0]), get(bones, arm[2]));
        let out = shoulder.x.signum();
        let open = Vec3::new(out * 0.42, 0.55, 0.45);
        let high = Vec3::new(out * 0.36, 1.32, 0.5);
        let fist = Vec3::new(out * 0.07, 1.22, 0.36);
        let goal = open.lerp(high, drag).lerp(fist, shut) + Vec3::Y * strain;
        reach(
            bones,
            arm.map(|j| rig[j as usize]),
            hand.lerp(goal, w),
            Vec3::new(out, -0.6, -0.3),
        );
    }
}

/// The Blood mage: the hand out, the fist, the wrist turned and driven down,
/// held there on one knee.
fn bleeding(
    bones: &mut Query<&mut Transform, Without<Fighter>>,
    rig: [Entity; view::skeleton::JOINT_COUNT],
    t: f32,
) {
    use view::skeleton::Joint;
    let w = ramp(t, 6.45, 6.7) * (1.0 - ramp(t, 8.3, 8.65));
    if w <= 0.0 {
        return;
    }
    let drive = ramp(t, 7.25, 7.38);
    let knee = ramp(t, 7.35, 7.85);
    let shake = ((t * 41.0).sin() * 0.016 + (t * 29.0).cos() * 0.01) * drive;
    let get = |bones: &Query<&mut Transform, Without<Fighter>>, j: Joint| {
        bones
            .get(rig[j as usize])
            .map_or(Vec3::ZERO, |x| x.translation)
    };
    let l_is = (get(bones, Joint::ThighL).x - get(bones, Joint::ThighR).x).signum();
    let front = Vec3::new(0.16 * l_is, 0.09, 0.14 + 0.16 * knee);
    let back = Vec3::new(-0.18 * l_is, 0.09 + 0.05 * knee, -0.12 - 0.42 * knee);
    stand(
        bones,
        rig,
        0.06 + 0.42 * knee,
        0.32 * drive,
        0.05,
        [front, back],
        w,
    );
    for (n, arm) in [
        [Joint::ArmL, Joint::ForearmL, Joint::HandL],
        [Joint::ArmR, Joint::ForearmR, Joint::HandR],
    ]
    .into_iter()
    .enumerate()
    {
        let (shoulder, hand) = (get(bones, arm[0]), get(bones, arm[2]));
        let out = shoulder.x.signum();
        let goal = if n == 1 {
            let held = shoulder + Vec3::new(0.0, -0.04, 0.54);
            let down = Vec3::new(out * 0.12, 0.55 - 0.15 * knee, 0.52);
            held.lerp(down, drive) + Vec3::new(shake, shake, 0.0)
        } else {
            shoulder + Vec3::new(out * 0.14, -0.52, -0.02)
        };
        reach(
            bones,
            arm.map(|j| rig[j as usize]),
            hand.lerp(goal, w),
            Vec3::new(out, -0.5, -0.4),
        );
    }
}

/// Two bones brought so that the hand (or foot) is at `goal`, the joint
/// between them bent toward `pole`. All in the body's own space.
fn reach(
    bones: &mut Query<&mut Transform, Without<Fighter>>,
    chain: [Entity; 3],
    goal: Vec3,
    pole: Vec3,
) {
    let Ok([mut a, mut b, mut c]) = bones.get_many_mut(chain) else {
        return;
    };
    let (root, mid, end) = (a.translation, b.translation, c.translation);
    let (one, two) = ((mid - root).length(), (end - mid).length());
    let to = goal - root;
    let far = to
        .length()
        .clamp((one - two).abs() + 0.01, one + two - 0.005);
    let n = to.normalize_or(Vec3::NEG_Y);
    let along = (one * one - two * two + far * far) / (2.0 * far);
    let off = (pole - n * pole.dot(n)).normalize_or(Vec3::X);
    let joint = root + n * along + off * (one * one - along * along).max(0.0).sqrt();
    let tip = root + n * far;
    let first = Quat::from_rotation_arc((mid - root).normalize(), (joint - root).normalize());
    let second = Quat::from_rotation_arc((end - mid).normalize(), (tip - joint).normalize());
    a.rotation = first * a.rotation;
    b.translation = joint;
    b.rotation = second * b.rotation;
    c.translation = tip;
    c.rotation = second * c.rotation;
}

/// The lashed bodies' limbs: knees giving under level heads, a hand on the
/// line, two hauling, and Maren's one order.
fn limbs(
    film: Res<Film>,
    sim: Res<Sim>,
    play: NonSend<Play>,
    rigs: Res<crate::models::Rigs>,
    bodies: Query<(&Fighter, &Transform)>,
    mut bones: Query<&mut Transform, Without<Fighter>>,
) {
    use view::skeleton::Joint;
    let t = film.t;
    let Some(now) = play.now() else {
        return;
    };
    let cart = cart_at(t);
    for (f, root) in &bodies {
        let i = f.0;
        let tied = ramp(t, LASH[i] - 1.0, LASH[i] - 0.3);
        if let Some(rig) = rigs.her(i, sim.cur.players[i].class) {
            if i == MAREN {
                // The order: her arm out toward the tail.
                let order = ramp(t, 2.2, 2.45) * (1.0 - ramp(t, 3.25, 3.5));
                if order > 0.0 {
                    let arm = [Joint::ArmR, Joint::ForearmR, Joint::HandR].map(|j| rig[j as usize]);
                    if let Ok([a, _, c]) = bones.get_many(arm) {
                        let (shoulder, hand) = (a.translation, c.translation);
                        let to = root.rotation.inverse()
                            * (ORIGIN + tail_point(t, 0.8) - root.translation)
                            - shoulder;
                        reach(
                            &mut bones,
                            arm,
                            hand.lerp(shoulder + to.normalize_or(Vec3::Z) * 0.9, order),
                            Vec3::NEG_Y,
                        );
                    }
                }
                // The lance gathered: both hands up over the right shoulder.
                let gather = ramp(t, 7.4, 7.8) * (1.0 - ramp(t, 8.35, 8.55));
                if gather > 0.0 {
                    for (n, arm) in [
                        [Joint::ArmL, Joint::ForearmL, Joint::HandL],
                        [Joint::ArmR, Joint::ForearmR, Joint::HandR],
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let arm = arm.map(|j| rig[j as usize]);
                        if let Ok([a, _, c]) = bones.get_many(arm) {
                            let (shoulder, hand) = (a.translation, c.translation);
                            let over = bones
                                .get(rig[Joint::ArmR as usize])
                                .map_or(shoulder, |x| x.translation);
                            let goal =
                                over + Vec3::new(if n == 0 { 0.12 } else { -0.12 }, 0.34, 0.12);
                            reach(
                                &mut bones,
                                arm,
                                hand.lerp(goal, gather),
                                Vec3::new(shoulder.x.signum(), -0.5, 0.0),
                            );
                        }
                    }
                }
            }
            // 20: Dace's hand down, the recruit's up.
            let pull = ramp(t, 9.45, 9.75) * (1.0 - ramp(t, 10.35, 10.6));
            if pull > 0.0 && (i == DACE || i == RECRUIT) {
                let other = if i == DACE { RECRUIT } else { DACE };
                let mine = now[i].at + Vec3::Y * 1.45;
                let theirs = now[other].at + Vec3::Y * 1.45;
                let meet = mine.lerp(theirs, 0.5) + Vec3::Y * if i == DACE { -0.1 } else { 0.1 };
                let arm = [Joint::ArmR, Joint::ForearmR, Joint::HandR].map(|j| rig[j as usize]);
                if let Ok([a, _, c]) = bones.get_many(arm) {
                    let (shoulder, hand) = (a.translation, c.translation);
                    let goal = root.rotation.inverse() * (ORIGIN + meet - root.translation);
                    let goal = shoulder + (goal - shoulder).clamp_length_max(0.66);
                    reach(&mut bones, arm, hand.lerp(goal, pull), Vec3::NEG_Y);
                }
            }
            if i == ELEM {
                raising(&mut bones, rig, t);
            }
            if i == BLOOD {
                bleeding(&mut bones, rig, t);
            }
        }
        if introcut::on() && i == AXE_A && t > 30.2 {
            if let Some(rig) = rigs.her(i, sim.cur.players[i].class) {
                let back = root.rotation.inverse();
                for (n, arm) in [
                    [Joint::ArmL, Joint::ForearmL, Joint::HandL],
                    [Joint::ArmR, Joint::ForearmR, Joint::HandR],
                ]
                .into_iter()
                .enumerate()
                {
                    let arm = arm.map(|j| rig[j as usize]);
                    if let Ok([a, _, c]) = bones.get_many(arm) {
                        let (shoulder, hand) = (a.translation, c.translation);
                        let grip = back * (ORIGIN + axe(t).0 - root.translation)
                            + Vec3::X * (n as f32 - 0.5) * 0.1;
                        let goal = shoulder + (grip - shoulder).clamp_length_max(0.66);
                        reach(
                            &mut bones,
                            arm,
                            hand.lerp(goal, 1.0),
                            Vec3::new(shoulder.x.signum(), -0.6, 0.0),
                        );
                    }
                }
            }
            continue;
        }
        if tied <= 0.0 {
            continue;
        }
        let Some(rig) = rigs.her(i, sim.cur.players[i].class) else {
            continue;
        };
        let bone = |j: Joint| rig[j as usize];
        let at = |bones: &Query<&mut Transform, Without<Fighter>>, j: Joint| {
            bones
                .get(rig[j as usize])
                .map_or(Vec3::ZERO, |x| x.translation)
        };
        let p = now[i];
        let back = root.rotation.inverse();
        let local = |w: Vec3| back * (ORIGIN + w - root.translation);
        // Knees: everything above the feet comes down, the feet stay, wide.
        let feet = [at(&bones, Joint::FootL), at(&bones, Joint::FootR)];
        let toes = at(&bones, Joint::ToeL) - feet[0];
        let ahead = toes.with_y(0.0).normalize_or(Vec3::Z);
        let across = (at(&bones, Joint::ThighR) - at(&bones, Joint::ThighL))
            .with_y(0.0)
            .normalize_or(Vec3::X);
        let low = tied * (0.07 + 0.2 * p.dip + 0.3 * punch(t));
        for (k, &e) in rig.iter().enumerate() {
            let is_foot = [Joint::FootL, Joint::ToeL, Joint::FootR, Joint::ToeR]
                .iter()
                .any(|&j| j as usize == k);
            if !is_foot && let Ok(mut x) = bones.get_mut(e) {
                x.translation.y -= low;
            }
        }
        for (n, leg) in [
            [Joint::ThighL, Joint::ShinL, Joint::FootL],
            [Joint::ThighR, Joint::ShinR, Joint::FootR],
        ]
        .into_iter()
        .enumerate()
        {
            let goal = feet[n] + across * (if n == 0 { -0.14 } else { 0.14 }) * tied;
            reach(&mut bones, leg.map(bone), goal, ahead);
            let toe = bone(if n == 0 { Joint::ToeL } else { Joint::ToeR });
            if let Ok(mut x) = bones.get_mut(toe) {
                x.translation += across * (if n == 0 { -0.14 } else { 0.14 }) * tied;
            }
        }
        // Chest and head turn after the body, as far as a roped waist lets them.
        let after = ramp(t, 22.6, 23.8) * (1.0 - ramp(t, 30.2, 31.4));
        if after > 0.0 && i != RECRUIT {
            let x = ((t - 22.7 - 0.12 * i as f32) / 9.0).clamp(0.0, 1.0);
            let want = -std::f32::consts::TAU * (0.7 * x + 0.3 * x * x * (3.0 - 2.0 * x));
            let off = (want - p.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            // Behind the back is as far round as they can, either way.
            let turn = off.clamp(-1.9, 1.9) * (1.0 - ramp(off.abs(), 2.5, 3.1)) * after;
            let waist = at(&bones, Joint::Spine);
            let chest = Quat::from_rotation_y(-turn * 0.45);
            let upper = [
                Joint::Chest,
                Joint::Neck,
                Joint::Head,
                Joint::ClavicleL,
                Joint::ArmL,
                Joint::ForearmL,
                Joint::HandL,
                Joint::ClavicleR,
                Joint::ArmR,
                Joint::ForearmR,
                Joint::HandR,
            ];
            for j in upper {
                if let Ok(mut x) = bones.get_mut(bone(j)) {
                    x.translation = waist + chest * (x.translation - waist);
                    x.rotation = chest * x.rotation;
                }
            }
            let neck = at(&bones, Joint::Neck);
            let head = Quat::from_rotation_y(-turn * 0.4);
            for j in [Joint::Neck, Joint::Head] {
                if let Ok(mut x) = bones.get_mut(bone(j)) {
                    x.translation = neck + head * (x.translation - neck);
                    x.rotation = head * x.rotation;
                }
            }
        }
        // The head stays nearly level while the chest goes.
        let yaw = p.turn.inverse() * root.rotation;
        let lean = leaning(p.lean);
        let level = Quat::IDENTITY.slerp(yaw.inverse() * lean.inverse() * yaw, 0.8);
        let neck = at(&bones, Joint::Neck);
        for j in [Joint::Neck, Joint::Head] {
            if let Ok(mut x) = bones.get_mut(bone(j)) {
                x.translation = neck + level * (x.translation - neck);
                x.rotation = level * x.rotation;
            }
        }
        // Hands: on the line by the hip that is nearer the mast.
        let (waist, side, front, on) = roped(&p, &cart, i);
        let near = if (on - waist).dot(side) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let held =
            local((waist + side * near * 0.2 - front * 0.07).lerp(on, 0.18) - Vec3::Y * 0.03);
        let arms = [
            [Joint::ArmL, Joint::ForearmL, Joint::HandL],
            [Joint::ArmR, Joint::ForearmR, Joint::HandR],
        ];
        let hook = usize::from(
            (at(&bones, Joint::ArmR) - held).length() < (at(&bones, Joint::ArmL) - held).length(),
        );
        let free = 1 - hook;
        let hauling = HAULERS.contains(&i) && t < LASH[i];
        for (n, arm) in arms.iter().enumerate() {
            let shoulder = at(&bones, arm[0]);
            let hand = at(&bones, arm[2]);
            let out = across * if n == 0 { -1.0 } else { 1.0 };
            let goal = if hauling {
                // Hand over hand, the whole back in it.
                let pull = (t * 8.0 + n as f32 * 2.6).sin();
                local(
                    waist
                        + front * (0.4 + 0.22 * pull)
                        + side * (n as f32 - 0.5) * 0.12
                        + Vec3::Y * 0.12,
                )
            } else if n == hook {
                held
            } else {
                // The other on a neighbour's shoulder, if one is near
                // enough; if not, on the knot.
                let mine = p.at + p.turn * Vec3::Y * 1.45;
                let near_one = (0..MAX_PLAYERS)
                    .filter(|&o| o != i && t > LASH[o])
                    .map(|o| {
                        let q = now[o];
                        q.at + q.turn * Vec3::Y * 1.42
                            + (mine - q.at - q.turn * Vec3::Y * 1.42).normalize_or_zero() * 0.16
                    })
                    .min_by(|a, b| a.distance(mine).total_cmp(&b.distance(mine)));
                match near_one {
                    Some(there) if there.distance(mine) < 0.7 => local(there),
                    _ => local(waist + side * near * 0.17 + front * 0.14 + Vec3::Y * 0.05),
                }
            };
            // Never to the arm's full length: the elbow stays bent.
            let long =
                (at(&bones, arm[1]) - shoulder).length() + (hand - at(&bones, arm[1])).length();
            let goal = if hauling {
                goal
            } else {
                shoulder + (goal - shoulder).clamp_length_max(long * 0.88)
            };
            reach(
                &mut bones,
                arm.map(bone),
                hand.lerp(goal, tied),
                out * 1.0 - ahead * 0.4 - Vec3::Y * 0.8,
            );
            // Maren's one order: out toward the tail.
            let order = ramp(t, 14.5, 14.9) * (1.0 - ramp(t, 16.3, 16.8));
            if i == MAREN && n == free && order > 0.0 {
                let tail = tail_point(t, 0.85);
                let to = local(tail) - shoulder;
                let goal = shoulder + to.normalize_or(ahead) * 0.9;
                let from = at(&bones, arm[2]);
                reach(
                    &mut bones,
                    arm.map(bone),
                    from.lerp(goal, order),
                    Vec3::NEG_Y,
                );
            }
        }
    }
}

/// The five moves' own shapes, and the plate they open.
fn moves(s: &mut Scene, now: f32, t: f32, people: &[Vec3; MAX_PLAYERS]) {
    s.1.push(super::introcast::Cast::Stone {
        t: now,
        tail: plate_at(4.8),
        along: (tail_point(4.8, 0.65) - tail_point(4.8, 0.55))
            .with_y(0.0)
            .normalize_or(Vec3::Z),
    }); // introcast
    if !(13.0..27.0).contains(&t) {
        return;
    }
    let plate = plate_at(now);
    let along = (tail_point(now.min(9.4), 0.65) - tail_point(now.min(9.4), 0.55))
        .with_y(0.0)
        .normalize_or(Vec3::Z);
    let across = Vec3::new(along.z, 0.0, -along.x);
    let face = Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(along), Vec3::Y, along));
    // The plate: cracked, levered, held, off.
    let lift = ramp(t, 18.2, 18.9) * 0.3 + ramp(t, 20.0, 20.7) * 0.5;
    let off = ramp(t, 23.2, 24.8);
    let at = plate + Vec3::Y * (0.15 + lift + 6.0 * off - 7.0 * off * off) + across * 7.0 * off;
    let turn = Quat::from_axis_angle(along, -0.1 * lift - 4.0 * off) * face;
    s.boxed(Tone::Stone, at, Vec3::new(3.0, 0.5, 3.2), turn);
    s.boxed(
        Tone::Plate2,
        at + turn * Vec3::Y * 0.3,
        Vec3::new(2.3, 0.25, 2.5),
        turn,
    );
    if t > 16.1 {
        // The crack, and the soft of it showing once the plate is up.
        let mut prev = at + turn * Vec3::new(-1.2, 0.46, -1.6);
        for n in 1..7u32 {
            let next = at
                + turn
                    * Vec3::new(
                        -1.2 + 0.4 * n as f32 + (hash(n, 90) - 0.5),
                        0.46,
                        -1.6 + 0.53 * n as f32,
                    );
            s.bar(Form::Box, Tone::Dark, prev, next, 0.2);
            prev = next;
        }
    }
    if t > 23.3 {
        s.boxed(
            Tone::Red,
            plate - Vec3::Y * 0.1,
            Vec3::new(2.4, 0.3, 2.6),
            face,
        );
    }
    // The bear over Dace, swinging with him.
    let bear = ramp(t, 15.2, 15.6) * (1.0 - ramp(t, 16.8, 17.3));
    if bear > 0.0 {
        let dace = people[DACE];
        the_bear(s, dace, plate - dace, bear, ramp(t, 15.8, 16.25));
    }
    // The blade's cut.
    if (17.75..18.05).contains(&t) || (18.35..18.65).contains(&t) {
        s.bar(
            Form::Spike,
            Tone::Violet,
            plate + Vec3::new(-1.5, 2.4, 0.8),
            plate + Vec3::new(0.6, 0.2, -0.4),
            0.45,
        );
        s.bar(
            Form::Spike,
            Tone::Violet,
            plate + Vec3::new(1.2, 2.0, 1.0),
            plate + Vec3::new(-0.2, 0.2, -0.2),
            0.3,
        );
    }
    s.1.push(super::introcast::Cast::Blood {
        t: now,
        caster: people[BLOOD],
        plate: at,
        along,
    }); // introcast
    // The lance of light and dark, from behind her, into the opening.
    if (22.0..23.6).contains(&t) {
        let from = people[MAREN] + Vec3::Y * 2.6;
        let reach = ramp(t, 22.0, 22.35);
        let end = from.lerp(plate + Vec3::Y * 0.3, reach);
        let thick = 1.0 * (1.0 - ramp(t, 23.2, 23.6));
        s.bar(Form::Rod, Tone::Light, from, end, thick);
        for n in 0..16u32 {
            let k = n as f32 / 16.0 * reach;
            let a = n as f32 * 1.1 - t * 14.0;
            let p = from.lerp(plate, k) + Vec3::new(0.0, a.cos(), a.sin()) * thick;
            let dir = (plate - from).normalize_or(Vec3::X);
            s.bar(
                Form::Spike,
                Tone::Dark,
                p - dir * 2.6,
                p + dir * 0.3,
                0.3 * thick,
            );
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
    let k = size * 0.9;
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
        s.bar(
            Form::Taper,
            Tone::Bear,
            p(side * 0.8, 1.6, 0.0),
            p(side * 1.0, -0.2, 0.3),
            1.0 * k,
        );
    }
    // Its blue edge: the same shapes a little larger.
    for i in first..s.0.len() {
        let (form, _, mut at) = s.0[i];
        at.scale *= 1.16;
        s.put(form, Tone::BearRim, at);
    }
}

/// The two irons and the lines behind them.
fn irons(s: &mut Scene, now: f32, t: f32, _people: &[Vec3; MAX_PLAYERS]) {
    let up = ramp(t, 49.5, 50.3) * (1.0 - ramp(t, 52.0, 53.0));
    if up > 0.0 {
        for (x, z) in [(17.0, 5.0), (21.0, -4.0)] {
            let foot = Vec3::new(x, -1.0, z);
            let top = Vec3::new(x + 2.0, -1.0 + 11.0 * up, z * 0.6);
            s.bar(Form::Taper, Tone::Stone, foot, top, 2.2);
            s.ball(Tone::Stone, top, Vec3::new(2.1, 1.2, 2.1));
        }
    }

    if t < 25.4 {
        return;
    }
    let fall = cart_at(now);
    for (n, (side, spot)) in [(-1.3f32, 0.72), (1.3, 0.84)].into_iter().enumerate() {
        let muzzle = Vec3::new(6.4, DECK + 1.75, side);
        let muzzle = if side > 0.0 && t > SNAP {
            bent(t).transform_point(muzzle)
        } else {
            muzzle
        };
        let socket = tail_point(now, spot) + Vec3::new(0.0, tail_radius(spot) * 0.6, side * 0.7);
        let fly = ramp(t, 25.4 + n as f32 * 0.25, 26.1 + n as f32 * 0.25);
        let head = fall.transform_point(muzzle).lerp(socket, fly)
            + Vec3::Y * 2.0 * (std::f32::consts::PI * fly).sin();
        let dir = (head - fall.transform_point(muzzle)).normalize_or(Vec3::X);
        s.bar(Form::Rod, Tone::Stone, head - dir * 2.2, head, 0.22);
        for k in [-0.5f32, 0.5] {
            s.bar(
                Form::Spike,
                Tone::Iron,
                head - dir * 0.2,
                head - dir * 1.1 + Vec3::new(0.0, 0.3, k),
                0.3,
            );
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
                let high = (std::f32::consts::PI * k).sin() * 4.2 * (1.0 - fallen)
                    + (k * 11.0 - age * 22.0).sin() * 0.9 * k * (1.0 - fallen);
                let y = (DECK + 1.75) * (1.0 - fallen) + (DECK + 0.25) * fallen + high;
                let z = -1.3 - 3.2 * k + (k * 8.0 - age * 18.0).cos() * 1.1 * k * (1.0 - fallen);
                fall.transform_point(Vec3::new(6.4 - back, y, z))
            };
            for i in 0..18 {
                s.bar(
                    Form::Rod,
                    Tone::Line,
                    point(i as f32 / 18.0),
                    point((i + 1) as f32 / 18.0),
                    0.36,
                );
            }

            // What is left on the iron drops away.
            let k = ramp(age, 0.0, 0.8);
            s.bar(
                Form::Rod,
                Tone::Line,
                head - dir * 1.8,
                (head - dir * (1.8 + 9.0 * (1.0 - k))).with_y(0.2 + head.y * (1.0 - k)),
                0.26,
            );
        } else {
            let strain = if t > SNAP { 0.48 } else { 0.26 };
            s.bar(Form::Rod, Tone::Line, from, head - dir * 1.8, strain);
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
    let long = [
        (0.0, 0.25, 0.3),
        (-0.12, 0.9, 0.7),
        (-0.35, 1.0, 1.0),
        (-0.65, 0.7, 1.15),
        (-1.0, 0.08, 1.25),
    ];
    let curl = [
        (0.0, 0.0),
        (0.28, 0.55),
        (0.55, 0.95),
        (0.85, 1.0),
        (1.05, 0.72),
        (1.0, 0.45),
    ];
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
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_computed_flat_normals()
}

//! **The intro as a cut film** (`docs/world/look22/briefs/look22-introcut-brief.md`):
//! a list of shots laid over the action. The action keeps its own clock; each
//! shot says which moment it starts at, how fast that moment runs, how long it
//! is on screen, and where the eye is. The eyes aim at people by their shown
//! bones. `INTRO_CUT=0` gives the single take back; `INTRO_SHEET=1` takes one
//! still from the middle of every shot and prints their names.

use bevy::prelude::*;
use view::skeleton::Joint;

use super::*;

/// A body as it is shown this picture, in the world.
#[derive(Clone, Copy, Default)]
pub struct Body {
    pub head: Vec3,
    pub chest: Vec3,
    pub hips: Vec3,
    pub hand: Vec3,
    pub feet: Vec3,
    /// The way the chest faces, level.
    pub facing: Vec3,
}

/// What a shot's eye is told.
pub struct Look<'a> {
    pub body: [Body; MAX_PLAYERS],
    play: &'a Play,
    /// The vertical field of the game's own camera, in degrees.
    own: f32,
}

impl Look<'_> {
    /// A point of the picture, in the world.
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        ORIGIN + Vec3::new(x, y, z)
    }

    /// A point of the cart's own frame, in the world.
    fn cart(&self, t: f32, x: f32, y: f32, z: f32) -> Vec3 {
        ORIGIN + cart_at(t).transform_point(Vec3::new(x, y, z))
    }

    fn tail(&self, t: f32, s: f32) -> Vec3 {
        ORIGIN + tail_point(t, s)
    }

    fn plate(&self, t: f32) -> Vec3 {
        ORIGIN + plate_at(t)
    }

    /// In front of a face: `far` out, turned `round` radians from where they
    /// face toward the near side (+z), `up` from the head.
    fn before(&self, seat: usize, far: f32, round: f32, up: f32) -> Vec3 {
        let b = self.body[seat];
        let f = b.facing;
        // Turn toward whichever hand brings the eye to the near side.
        let way = if f.x >= 0.0 { -1.0 } else { 1.0 };
        b.head + Quat::from_rotation_y(way * round) * f * far + Vec3::Y * up
    }

    /// The recruit's own view, as the single take has it.
    fn own_view(&self, t: f32) -> (Vec3, Vec3, f32) {
        let tr = view(self.play, t);
        (tr.translation, tr.translation + tr.forward() * 10.0, self.own)
    }
}

type Eye = fn(&Look, f32, f32) -> (Vec3, Vec3, f32);

pub struct Shot {
    pub name: &'static str,
    /// The action's moment it starts at, how fast that runs, and seconds on screen.
    pub from: f32,
    pub rate: f32,
    pub seconds: f32,
    /// Given the action's moment `t` and the way through the shot `k`.
    pub eye: Eye,
}

fn slow_push(eye: Vec3, at: Vec3, k: f32, by: f32) -> Vec3 {
    eye.lerp(at, by * k)
}

fn cast(l: &Look, _t: f32, k: f32) -> (Vec3, Vec3, f32) {
    // Each in turn, the last longest.
    let order = [(REAVER, 0.175), (BLOOD, 0.35), (ELEM, 0.525), (DACE, 0.7), (MAREN, 1.01)];
    let n = order.iter().position(|&(_, until)| k < until).unwrap_or(4);
    let seat = order[n].0;
    let from = if n == 0 { 0.0 } else { order[n - 1].1 };
    let through = (k - from) / (order[n].1 - from);
    let at = l.body[seat].chest + Vec3::Y * 0.2;
    let eye = l.before(seat, 3.3 - 0.4 * through, 0.55, -0.45);
    (eye, at, 30.0)
}

pub const SHOTS: [Shot; 34] = [
    Shot { name: "bowl", from: 0.0, rate: 1.0, seconds: 3.0, eye: |l, _, k| {
        let at = l.at(14.0, 0.0, 0.0);
        (slow_push(l.at(-75.0, 46.0, 40.0), at, k, 0.16), at, 55.0)
    } },
    Shot { name: "cast", from: 0.2, rate: 0.8, seconds: 4.0, eye: cast },
    Shot { name: "recruit", from: 0.9, rate: 1.0, seconds: 1.0, eye: |l, _, k| {
        let head = l.body[RECRUIT].head;
        (slow_push(l.before(RECRUIT, 2.2, 0.5, -0.25), head, k, 0.08), head - Vec3::Y * 0.08, 24.0)
    } },
    Shot { name: "burst", from: 1.5, rate: 0.8, seconds: 2.4, eye: |l, t, k| {
        let root = l.tail(t, 0.3);
        let eye = l.at(25.0, 0.7, 11.0);
        (slow_push(eye, root, k, 0.07), root.lerp(l.at(34.0, 2.0, -6.0), 0.4), 58.0)
    } },
    Shot { name: "order", from: 2.3, rate: 1.0, seconds: 1.0, eye: |l, _, k| {
        let at = l.body[MAREN].chest + Vec3::Y * 0.2;
        (slow_push(l.before(MAREN, 3.2, 0.45, -0.3), at, k, 0.08), at, 27.0)
    } },
    Shot { name: "cart opens", from: 2.4, rate: 1.0, seconds: 1.6, eye: |l, t, k| {
        let at = l.cart(t, 1.5, 0.8, 5.0);
        (slow_push(l.cart(t, 7.6, 0.6, 9.0), at, k, 0.1), at, 46.0)
    } },
    Shot { name: "elementalist", from: 3.4, rate: 0.7, seconds: 1.5, eye: |l, _, k| {
        let at = l.body[ELEM].chest - Vec3::Y * 0.15;
        let eye = l.before(ELEM, 3.6, 0.5, -1.0);
        (slow_push(eye, at, k, 0.08), at, 34.0)
    } },
    Shot { name: "the pin", from: 3.9, rate: 0.6, seconds: 2.0, eye: |l, t, k| {
        let her = l.body[ELEM].head;
        let plate = l.plate(t);
        let to = (plate - her).with_y(0.0).normalize_or(Vec3::X);
        let side = Vec3::new(-to.z, 0.0, to.x);
        let side = if side.z < 0.0 { -side } else { side };
        (her - to * (2.3 - 0.4 * k) + side * 0.9 + Vec3::Y * 0.6, plate.lerp(her, 0.3) - Vec3::Y * 0.6, 50.0)
    } },
    Shot { name: "it is held", from: 4.7, rate: 1.0, seconds: 0.9, eye: |l, t, k| {
        let at = l.plate(t) - Vec3::Y * 0.8;
        (slow_push(at + Vec3::new(-5.0, 4.0, 9.0), at, k, 0.08), at, 40.0)
    } },
    Shot { name: "dace runs", from: 4.7, rate: 0.8, seconds: 1.4, eye: |l, _, _| {
        let at = l.body[DACE].chest + Vec3::Y * 0.2;
        (at + Vec3::new(1.2, -0.1, 4.6), at, 38.0)
    } },
    Shot { name: "dace strikes", from: 5.2, rate: 0.45, seconds: 1.8, eye: |l, t, k| {
        let at = l.plate(t) + Vec3::new(-0.6, 2.8, 0.0);
        let eye = l.at(plate_at(t).x - 3.0, 2.4, plate_at(t).z + 9.5);
        (slow_push(eye, at, k, 0.07), at, 58.0)
    } },
    Shot { name: "plate cracks", from: 5.6, rate: 0.5, seconds: 0.7, eye: |l, t, k| {
        let at = l.plate(t) + Vec3::Y * 0.3;
        (slow_push(at + Vec3::new(-1.4, 1.9, 2.4), at, k, 0.1), at, 46.0)
    } },
    Shot { name: "reaver", from: 5.9, rate: 0.8, seconds: 1.4, eye: |l, _, _| {
        let at = l.body[REAVER].chest;
        (at + Vec3::new(-2.4, 0.3, 2.9), at, 44.0)
    } },
    Shot { name: "reaver levers", from: 6.4, rate: 0.6, seconds: 1.3, eye: |l, _, k| {
        let b = l.body[REAVER];
        let at = b.head.lerp(b.hand, 0.5);
        (slow_push(l.before(REAVER, 2.7, 0.7, 0.35), at, k, 0.08), at, 36.0)
    } },
    Shot { name: "blood mage", from: 6.7, rate: 0.7, seconds: 1.6, eye: |l, _, k| {
        let b = l.body[BLOOD];
        let at = b.head - Vec3::Y * 0.18;
        (slow_push(l.before(BLOOD, 2.6, 0.5, -0.15), at, k, 0.1), at, 25.0)
    } },
    Shot { name: "thorns", from: 7.1, rate: 0.5, seconds: 1.7, eye: |l, t, k| {
        let plate = l.plate(t);
        let her = l.body[BLOOD].head;
        let back = (plate - her).with_y(0.0).normalize_or(Vec3::X);
        let eye = plate + back * 2.6 + Vec3::new(0.0, 3.2, 2.6);
        (slow_push(eye, plate, k, 0.08), plate.lerp(her, 0.2), 48.0)
    } },
    Shot { name: "maren", from: 7.5, rate: 0.6, seconds: 1.6, eye: |l, _, k| {
        let at = l.body[MAREN].head;
        (slow_push(l.before(MAREN, 3.0, 0.55, -0.9), at, k, 0.09), at - Vec3::Y * 0.2, 32.0)
    } },
    Shot { name: "the lance", from: 8.2, rate: 0.5, seconds: 1.7, eye: |l, t, k| {
        let from = l.body[MAREN].head + Vec3::Y * 0.8;
        let plate = l.plate(t);
        let dir = (plate - from).normalize_or(Vec3::X);
        let along = from.lerp(plate, 0.55 * k);
        (along - dir * 3.5 + Vec3::new(0.0, 1.5, 3.4), plate + Vec3::Y * 0.6, 52.0)
    } },
    Shot { name: "irons", from: 8.9, rate: 1.0, seconds: 1.4, eye: |l, t, k| {
        let engine = l.cart(t, 5.4, DECK + 1.6, 1.3);
        let iron = l.tail(t, 0.8);
        let whip = ramp(k, 0.55, 0.9);
        (l.cart(t, 2.0, DECK + 2.6, 5.6), engine.lerp(iron, whip), 46.0)
    } },
    Shot { name: "climb on", from: 9.2, rate: 1.0, seconds: 1.6, eye: |l, _, k| {
        let at = l.body[RECRUIT].chest + Vec3::Y * 0.1;
        (slow_push(l.before(RECRUIT, 3.6, 0.8, 0.2), at, k, 0.08), at, 40.0)
    } },
    Shot { name: "ropes", from: 10.4, rate: 1.0, seconds: 1.5, eye: |l, _, k| {
        let at = l.body[MAREN].hips + Vec3::Y * 0.15;
        (slow_push(l.before(MAREN, 2.4, 0.4, -0.3), at, k, 0.12), at, 32.0)
    } },
    Shot { name: "under way", from: 11.8, rate: 1.0, seconds: 3.0, eye: |l, t, k| {
        let at = l.cart(t, 5.0, 3.0, 0.0);
        (l.cart(t, -5.0 + 3.0 * k, 5.0, 19.0), at, 52.0)
    } },
    Shot { name: "dace laughs", from: 14.6, rate: 1.0, seconds: 1.3, eye: |l, _, k| {
        let at = l.body[DACE].head.lerp(l.body[RECRUIT].head, 0.5);
        (slow_push(at + Vec3::new(2.4, -0.1, 2.6), at, k, 0.08), at, 27.0)
    } },
    Shot { name: "slam", from: 15.4, rate: 0.8, seconds: 1.6, eye: |l, t, k| {
        let tip = l.tail(t, 0.8);
        let at = tip.lerp(l.cart(t, 3.0, 2.5, 0.0), 0.3);
        (slow_push(tip + Vec3::new(7.0, -0.5, 11.0), at, k, 0.05), at, 56.0)
    } },
    Shot { name: "the ride", from: 17.0, rate: 1.0, seconds: 4.0, eye: |l, t, _| l.own_view(t) },
    Shot { name: "clerk", from: 21.2, rate: 1.0, seconds: 1.0, eye: |l, _, k| {
        let seat = if k < 0.5 { REAVER } else { BLOOD };
        let at = l.body[seat].head;
        (l.before(seat, 2.1, 0.45, 0.0), at - Vec3::Y * 0.05, 26.0)
    } },
    Shot { name: "the rest of it", from: 22.2, rate: 1.0, seconds: 6.5, eye: |l, t, _| {
        // The recruit's eyes, round the ring with the timber out to one side,
        // so that the roped ones stay under them whichever way they look.
        let now = ((t * 60.0) as usize).clamp(1, l.play.cams.len()) - 1;
        let yaw = l.play.cams[now].1;
        let ahead = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let beside = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
        let (own, at, fov) = l.own_view(t);
        let mast = ORIGIN + cart_at(t).transform_point(MAST);
        let round = mast + Vec3::Y * 2.7 - ahead * 1.0 + beside * 1.6;
        let w = ramp(t, 22.2, 23.2);
        (own.lerp(round, w), at.lerp(round + ahead * 10.0 - Vec3::Y * 0.9, w), fov)
    } },
    Shot { name: "how big", from: 27.6, rate: 0.8, seconds: 3.0, eye: |l, _, k| {
        let at = l.at(-40.0, 0.0, 10.0);
        (slow_push(l.at(110.0, 170.0, 190.0), at, k, -0.08), at, 66.0)
    } },
    Shot { name: "maren knows", from: 29.8, rate: 1.0, seconds: 1.3, eye: |l, _, k| {
        let at = l.body[MAREN].head;
        (slow_push(l.before(MAREN, 2.4, 0.4, -0.1), at, k, 0.1), at - Vec3::Y * 0.1, 26.0)
    } },
    Shot { name: "axes", from: 30.6, rate: 1.0, seconds: 1.0, eye: |l, t, k| {
        let at = l.cart(t, 6.2, DECK + 1.7, -1.3);
        (slow_push(l.cart(t, 3.4, DECK + 2.9, 1.8), at, k, 0.08), at, 46.0)
    } },
    Shot { name: "it comes down", from: 30.4, rate: 0.6, seconds: 1.4, eye: |l, t, _| {
        let fall = ramp(t, 30.8, 31.6);
        let at = l.at(22.0, 16.0, -10.0).lerp(l.at(24.0, 3.0, 4.0), fall);
        (l.cart(t, -5.0, DECK + 0.9, 2.6), at, 66.0)
    } },
    Shot { name: "the ground goes", from: 31.8, rate: 0.8, seconds: 2.0, eye: |l, _, k| {
        let at = l.at(2.0, 0.0, 6.0);
        (slow_push(l.at(-22.0, 30.0, 30.0), at, k, 0.08), at, 55.0)
    } },
    Shot { name: "the fall", from: 33.0, rate: 1.0, seconds: 2.8, eye: |l, t, _| l.own_view(t) },
    Shot { name: "the hole", from: 35.0, rate: 0.7, seconds: 1.0, eye: |l, t, _| {
        (l.cart(t, -5.0, DECK + 2.6, 1.0), l.at(2.0, 1.0, 6.0), 85.0)
    } },
];

pub fn on() -> bool {
    platform::env("INTRO_CUT").as_deref() != Some("0") && platform::env("INTRO_PROOF").is_none()
}

/// The film's length in its own seconds.
pub fn length() -> f32 {
    SHOTS.iter().map(|s| s.seconds).sum()
}

/// Which shot is on at `film` seconds, how far through it, and the action's
/// moment.
pub fn at(film: f32) -> (usize, f32, f32) {
    let mut start = 0.0;
    for (n, s) in SHOTS.iter().enumerate() {
        if film < start + s.seconds || n + 1 == SHOTS.len() {
            let into = (film - start).clamp(0.0, s.seconds);
            return (n, into / s.seconds, s.from + s.rate * into);
        }
        start += s.seconds;
    }
    unreachable!()
}

/// The middle of every shot, in film seconds; the names are printed.
pub fn middles() -> Vec<f32> {
    let mut start = 0.0;
    SHOTS
        .iter()
        .enumerate()
        .map(|(n, s)| {
            let mid = start + 0.5 * s.seconds;
            start += s.seconds;
            eprintln!("SHEET {}|{}", n + 1, s.name);
            mid
        })
        .collect()
}

/// Put the eye where the shot has it, aimed by the bones as they are shown.
pub fn eye(
    film: Res<Film>,
    sim: Res<Sim>,
    play: NonSend<Play>,
    settings: Res<crate::settings::Settings>,
    rigs: Res<crate::models::Rigs>,
    fighters: Query<(&Fighter, &Transform), Without<MainCamera>>,
    bones: Query<&Transform, (Without<Fighter>, Without<MainCamera>)>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    let Some((n, k)) = film.shot else {
        return;
    };
    let mut body = [Body::default(); MAX_PLAYERS];
    for (f, root) in &fighters {
        let i = f.0;
        let Some(rig) = rigs.her(i, sim.cur.players[i].class) else {
            continue;
        };
        let joint = |j: Joint| {
            bones
                .get(rig[j as usize])
                .map_or(Vec3::ZERO, |b| b.translation)
        };
        let world = |p: Vec3| root.translation + root.rotation * (p * root.scale);
        let across = root.rotation * (joint(Joint::ArmR) - joint(Joint::ArmL));
        let facing = Vec3::Y.cross(across).with_y(0.0).normalize_or(Vec3::Z);
        body[i] = Body {
            head: world(joint(Joint::Head)) + Vec3::Y * 0.08,
            chest: world(joint(Joint::Chest)),
            hips: world(joint(Joint::Root)),
            hand: world(joint(Joint::HandR)),
            feet: world(joint(Joint::FootL).lerp(joint(Joint::FootR), 0.5)),
            facing,
        };
    }
    let look = Look {
        body,
        play: &play,
        own: settings.fov_radians().to_degrees(),
    };
    let t = film.t;
    let (eye, at, fov) = (SHOTS[n].eye)(&look, t, k);
    // A hard blow shakes the eye for a quarter second.
    let blow: f32 = [5.65, 8.75, 15.9, 32.8]
        .iter()
        .filter(|&&b| t >= b)
        .map(|&b| (-(t - b) * 12.0).exp())
        .sum();
    let shake = Vec3::new((t * 71.0).sin(), (t * 93.0).cos(), (t * 57.0).sin()) * 0.012 * blow * eye.distance(at).min(20.0);
    for (mut tr, mut lens) in &mut cam {
        *tr = Transform::from_translation(eye + shake).looking_at(at + shake, Vec3::Y);
        if let Projection::Perspective(p) = &mut *lens {
            p.fov = fov.to_radians();
        }
    }
}

//! **The intro as a cut film** (`docs/world/look22/briefs/look22-introcut-brief.md`):
//! a list of shots laid over the action. The action keeps its own clock; each
//! shot says which moment it starts at, how fast that moment runs, how long it
//! is on screen, and where the eye is. The eyes aim at people by their shown
//! bones. `INTRO_CUT=0` gives the single take back; `INTRO_SHEET=1` takes one
//! still from the middle of every shot and prints their names.

use view::skeleton::Joint;

use super::*;

/// A body as it is shown this picture, in the world.
#[derive(Clone, Copy, Default)]
pub struct Body {
    pub head: Vec3,
    pub chest: Vec3,
    pub hips: Vec3,
    pub hand: Vec3,
    /// The way the chest faces, level.
    pub facing: Vec3,
    pub root: Vec3,
}

impl Body {
    fn feet_at(&self) -> Vec3 {
        self.root
    }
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

    /// The way the tail lies where it is held, toward +z.
    fn along(&self) -> Vec3 {
        let d = (tail_point(4.8, 0.65) - tail_point(4.8, 0.55))
            .with_y(0.0)
            .normalize_or(Vec3::Z);
        if d.z < 0.0 { -d } else { d }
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
        (
            tr.translation,
            tr.translation + tr.forward() * 10.0,
            self.own,
        )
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
    let order = [
        (REAVER, 0.175),
        (BLOOD, 0.35),
        (ELEM, 0.525),
        (DACE, 0.7),
        (MAREN, 1.01),
    ];
    let n = order.iter().position(|&(_, until)| k < until).unwrap_or(4);
    let seat = order[n].0;
    let from = if n == 0 { 0.0 } else { order[n - 1].1 };
    let through = (k - from) / (order[n].1 - from);
    let at = l.body[seat].chest + Vec3::Y * 0.2;
    let eye = l.before(seat, 3.3 - 0.4 * through, 0.55, -0.45);
    (eye, at, 30.0)
}

pub const SHOTS: [Shot; 34] = [
    Shot {
        name: "bowl",
        from: 0.0,
        rate: 1.0,
        seconds: 3.0,
        eye: |l, _, k| {
            let at = l.at(14.0, 0.0, 0.0);
            (slow_push(l.at(-75.0, 46.0, 40.0), at, k, 0.16), at, 55.0)
        },
    },
    Shot {
        name: "cast",
        from: 0.2,
        rate: 0.8,
        seconds: 4.0,
        eye: cast,
    },
    Shot {
        name: "recruit",
        from: 0.9,
        rate: 1.0,
        seconds: 1.0,
        eye: |l, _, k| {
            let head = l.body[RECRUIT].head;
            (
                slow_push(l.before(RECRUIT, 2.2, 0.5, -0.25), head, k, 0.08),
                head - Vec3::Y * 0.08,
                24.0,
            )
        },
    },
    Shot {
        name: "burst",
        from: 1.5,
        rate: 0.8,
        seconds: 2.4,
        eye: |l, t, k| {
            let root = l.tail(t, 0.3);
            let eye = l.at(25.0, 0.7, 11.0);
            (
                slow_push(eye, root, k, 0.07),
                root.lerp(l.at(34.0, 2.0, -6.0), 0.4),
                58.0,
            )
        },
    },
    Shot {
        name: "order",
        from: 2.3,
        rate: 1.0,
        seconds: 1.0,
        eye: |l, t, k| {
            // From the far side of her, where the cart is not in the way.
            let head = l.body[MAREN].head;
            let to = (l.tail(t, 0.8) - head).with_y(0.0).normalize_or(Vec3::X);
            let side = if head.z < ORIGIN.z { -Vec3::Z } else { Vec3::Z };
            let at = l.body[MAREN].chest + Vec3::Y * 0.15;
            (
                slow_push(head + to * 2.6 + side * 2.6 - Vec3::Y * 0.2, at, k, 0.08),
                at,
                30.0,
            )
        },
    },
    Shot {
        name: "cart opens",
        from: 3.0,
        rate: 1.0,
        seconds: 1.6,
        eye: |l, t, k| {
            let at = l.cart(t, 2.2, 0.5, 5.8);
            (slow_push(l.cart(t, 6.8, 2.6, 9.0), at, k, 0.08), at, 40.0)
        },
    },
    Shot {
        name: "elementalist",
        from: 3.4,
        rate: 0.7,
        seconds: 1.5,
        eye: |l, _, k| {
            let at = l.body[ELEM].chest - Vec3::Y * 0.15;
            let eye = l.before(ELEM, 3.4, 0.45, -0.35);
            (slow_push(eye, at, k, 0.08), at, 34.0)
        },
    },
    Shot {
        name: "the pin",
        from: 3.6,
        rate: 0.6,
        seconds: 2.0,
        eye: |l, t, k| {
            let her = l.body[ELEM].feet_at();
            let to = (l.plate(t) - her).with_y(0.0).normalize_or(Vec3::X);
            let right = to.cross(Vec3::Y);
            let eye = her - to * (4.8 - 0.5 * k) + right * 1.7 + Vec3::Y * 3.2;
            (eye, her + to * 7.0 + right * 1.3 + Vec3::Y * 0.2, 50.0)
        },
    },
    Shot {
        name: "it is held",
        from: 4.7,
        rate: 1.0,
        seconds: 0.9,
        eye: |l, t, k| {
            let at = l.plate(t) - Vec3::Y * 0.8;
            (
                slow_push(
                    at + l.along() * 10.0 + Vec3::new(-1.5, 3.0, 0.0),
                    at,
                    k,
                    0.08,
                ),
                at,
                44.0,
            )
        },
    },
    Shot {
        name: "dace runs",
        from: 4.75,
        rate: 0.8,
        seconds: 1.4,
        eye: |l, t, k| {
            let b = l.body[DACE];
            let to = (l.plate(t) - b.chest).with_y(0.0).normalize_or(Vec3::X);
            let right = to.cross(Vec3::Y);
            let eye = b.chest - to * (3.4 - 0.4 * k) + right * 1.0 + Vec3::Y * 0.1;
            (eye, b.chest.lerp(l.plate(t), 0.45) + Vec3::Y * 0.3, 50.0)
        },
    },
    Shot {
        name: "dace strikes",
        from: 5.2,
        rate: 0.45,
        seconds: 1.8,
        eye: |l, _, k| {
            let dace = l.body[DACE].chest;
            let at = dace + Vec3::new(0.2, 0.7, 0.0);
            (
                slow_push(Vec3::new(dace.x - 2.5, 1.6, dace.z + 9.0), at, k, 0.05),
                at,
                52.0,
            )
        },
    },
    Shot {
        name: "plate cracks",
        from: 5.6,
        rate: 0.5,
        seconds: 0.7,
        eye: |l, t, k| {
            let at = l.plate(t) + Vec3::Y * 0.3;
            (
                slow_push(at + l.along() * 1.5 + Vec3::new(-0.2, 0.9, 0.0), at, k, 0.1),
                at,
                62.0,
            )
        },
    },
    Shot {
        name: "reaver",
        from: 5.7,
        rate: 0.7,
        seconds: 1.4,
        eye: |l, _, k| {
            let b = l.body[REAVER].chest;
            let at = b - Vec3::Y * 0.4;
            (
                slow_push(b + Vec3::new(-2.8, 1.3, 3.8), at, k, 0.08),
                at,
                40.0,
            )
        },
    },
    Shot {
        name: "reaver levers",
        from: 6.4,
        rate: 0.6,
        seconds: 1.3,
        eye: |l, _, k| {
            let b = l.body[REAVER];
            let at = b.head.lerp(b.hand, 0.5);
            (
                slow_push(l.before(REAVER, 2.2, 0.45, 0.8), at, k, 0.08),
                at,
                36.0,
            )
        },
    },
    Shot {
        name: "blood mage",
        from: 6.7,
        rate: 0.7,
        seconds: 1.6,
        eye: |l, _, k| {
            let b = l.body[BLOOD];
            let at = b.head - Vec3::Y * 0.18;
            (
                slow_push(l.before(BLOOD, 2.6, 0.5, -0.15), at, k, 0.1),
                at,
                25.0,
            )
        },
    },
    Shot {
        name: "thorns",
        from: 7.1,
        rate: 0.5,
        seconds: 1.7,
        eye: |l, t, k| {
            // In along the tail, from the end nearer her.
            let at = l.plate(t) + Vec3::Y * 0.3;
            let way = if (l.body[BLOOD].head - at).dot(l.along()) < 0.0 {
                -l.along()
            } else {
                l.along()
            };
            (
                slow_push(at + way * 6.0 + Vec3::new(-1.0, 3.4, 0.0), at, k, 0.08),
                at,
                46.0,
            )
        },
    },
    Shot {
        name: "maren",
        from: 7.5,
        rate: 0.6,
        seconds: 1.6,
        eye: |l, _, k| {
            let at = l.body[MAREN].head;
            (
                slow_push(l.before(MAREN, 2.4, 0.7, -0.6), at, k, 0.09),
                at + Vec3::Y * 0.05,
                34.0,
            )
        },
    },
    Shot {
        name: "the lance",
        from: 8.2,
        rate: 0.5,
        seconds: 1.7,
        eye: |l, t, k| {
            let from = l.body[MAREN].head + Vec3::Y * 0.8;
            let plate = l.plate(t);
            let dir = (plate - from).normalize_or(Vec3::X);
            let along = from.lerp(plate, 0.55 * k);
            (
                along - dir * 3.5 + Vec3::new(0.0, 1.5, 3.4),
                plate + Vec3::Y * 0.6,
                52.0,
            )
        },
    },
    Shot {
        name: "irons",
        from: 8.9,
        rate: 1.0,
        seconds: 1.4,
        eye: |l, t, k| {
            let engine = l.cart(t, 5.4, DECK + 1.6, 1.3);
            let iron = l.tail(t, 0.8);
            let whip = ramp(k, 0.55, 0.9);
            (
                l.cart(t, 2.0, DECK + 2.6, 5.6),
                engine.lerp(iron, whip),
                46.0,
            )
        },
    },
    Shot {
        name: "climb on",
        from: 9.85,
        rate: 0.5,
        seconds: 1.6,
        eye: |l, _, k| {
            // Side on to the two arms.
            let (dace, recruit) = (l.body[DACE], l.body[RECRUIT]);
            let mid = dace.chest.lerp(recruit.chest, 0.5);
            (
                slow_push(mid + Vec3::new(-3.6, 0.5, 0.6), mid, k, 0.08),
                mid,
                40.0,
            )
        },
    },
    Shot {
        name: "ropes",
        from: 10.4,
        rate: 1.0,
        seconds: 1.5,
        eye: |l, _, k| {
            let at = l.body[MAREN].hips + Vec3::Y * 0.15;
            (
                slow_push(l.before(MAREN, 2.4, 0.4, -0.3), at, k, 0.12),
                at,
                32.0,
            )
        },
    },
    Shot {
        name: "under way",
        from: 11.8,
        rate: 1.0,
        seconds: 3.0,
        eye: |l, t, k| {
            let at = l.cart(t, 5.0, 3.0, 0.0);
            (l.cart(t, -5.0 + 3.0 * k, 5.0, 19.0), at, 52.0)
        },
    },
    Shot {
        name: "dace laughs",
        from: 14.6,
        rate: 1.0,
        seconds: 1.3,
        eye: |l, _, k| {
            let at = l.body[DACE].head.lerp(l.body[RECRUIT].head, 0.5);
            (
                slow_push(at + Vec3::new(2.4, -0.1, 2.6), at, k, 0.08),
                at,
                27.0,
            )
        },
    },
    Shot {
        name: "slam",
        from: 15.4,
        rate: 0.8,
        seconds: 1.6,
        eye: |l, t, k| {
            let tip = l.tail(t, 0.8);
            let at = tip.lerp(l.cart(t, 0.0, 2.6, 0.0), 0.55);
            (
                slow_push(tip + Vec3::new(4.5, 3.0, 6.5), at, k, 0.05),
                at,
                50.0,
            )
        },
    },
    Shot {
        name: "the ride",
        from: 17.0,
        rate: 1.0,
        seconds: 4.0,
        eye: |l, t, _| l.own_view(t),
    },
    Shot {
        name: "clerk",
        from: 21.2,
        rate: 1.0,
        seconds: 1.0,
        eye: |l, _, k| {
            let seat = if k < 0.5 { REAVER } else { BLOOD };
            let at = l.body[seat].head;
            (l.before(seat, 2.1, 0.45, 0.0), at - Vec3::Y * 0.05, 26.0)
        },
    },
    Shot {
        name: "the rest of it",
        from: 22.2,
        rate: 1.0,
        seconds: 6.5,
        eye: |l, t, _| {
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
            (
                own.lerp(round, w),
                at.lerp(round + ahead * 10.0 - Vec3::Y * 0.9, w),
                fov,
            )
        },
    },
    Shot {
        name: "how big",
        from: 27.6,
        rate: 0.8,
        seconds: 3.0,
        eye: |l, _, k| {
            let at = l.at(-40.0, 0.0, 10.0);
            (slow_push(l.at(110.0, 170.0, 190.0), at, k, -0.08), at, 66.0)
        },
    },
    Shot {
        name: "maren knows",
        from: 29.8,
        rate: 1.0,
        seconds: 1.3,
        eye: |l, _, k| {
            let at = l.body[MAREN].head;
            (
                slow_push(l.before(MAREN, 2.4, 0.4, -0.1), at, k, 0.1),
                at - Vec3::Y * 0.1,
                26.0,
            )
        },
    },
    Shot {
        name: "axes",
        from: 30.45,
        rate: 1.0,
        seconds: 1.0,
        eye: |l, t, k| {
            let at = l.cart(t, 3.6, DECK + 1.3, -1.9);
            (
                slow_push(l.cart(t, 4.8, DECK + 3.0, 1.0), at, k, 0.08),
                at,
                46.0,
            )
        },
    },
    Shot {
        name: "it comes down",
        from: 30.4,
        rate: 0.6,
        seconds: 1.4,
        eye: |l, t, _| {
            let fall = ramp(t, 30.8, 31.6);
            let at = l.at(22.0, 16.0, -10.0).lerp(l.at(24.0, 3.0, 4.0), fall);
            (l.cart(t, -3.2, DECK + 2.3, 3.8), at, 66.0)
        },
    },
    Shot {
        name: "the ground goes",
        from: 31.8,
        rate: 0.8,
        seconds: 2.0,
        eye: |l, _, k| {
            let at = l.at(2.0, 0.0, 6.0);
            (slow_push(l.at(-22.0, 30.0, 30.0), at, k, 0.08), at, 55.0)
        },
    },
    Shot {
        name: "the fall",
        from: 33.0,
        rate: 1.0,
        seconds: 2.8,
        eye: |l, t, _| l.own_view(t),
    },
    Shot {
        name: "the hole",
        from: 34.9,
        rate: 0.8,
        seconds: 1.4,
        eye: |l, t, _| {
            // From under the mast, up the deck and out of the hole.
            let eye = l.cart(t, 2.2, DECK + 0.5, 3.0);
            (
                eye,
                l.cart(t, -2.5, DECK + 3.5, -0.5) + Vec3::Y * 2.0,
                100.0,
            )
        },
    },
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
/// The soft film-only lights of the close shots.
#[derive(Component)]
pub struct Key(u8);

pub fn lights(mut commands: Commands) {
    for n in 0..2u8 {
        commands.spawn((
            PointLight {
                intensity: 0.0,
                range: 14.0,
                radius: 0.4,
                shadows_enabled: false,
                ..default()
            },
            Transform::default(),
            Key(n),
        ));
    }
}

/// For the film only: the recruit in undyed cloth and brown, Dace pale blue
/// all over, the two axe hands dark grey.
pub fn tint(
    mut commands: Commands,
    models: Query<(Entity, &crate::models::Model)>,
    children: Query<&Children>,
    meshes: Query<
        (
            &MeshMaterial3d<crate::still::SkinMaterial>,
            &bevy::gltf::GltfMaterialName,
        ),
        Without<Tinted>,
    >,
    mut skins: ResMut<Assets<crate::still::SkinMaterial>>,
) {
    if !on() {
        return;
    }
    for (root, model) in &models {
        let (team, costume) = match model.owner {
            RECRUIT => ([0.72, 0.66, 0.53], [0.36, 0.23, 0.12]),
            DACE => ([0.62, 0.82, 0.96], [0.42, 0.62, 0.82]),
            AXE_A | AXE_B => ([0.2, 0.2, 0.21], [0.13, 0.13, 0.14]),
            _ => continue,
        };
        for e in children.iter_descendants(root) {
            let Ok((handle, name)) = meshes.get(e) else {
                continue;
            };
            let c = match name.0.as_str() {
                "team" => team,
                "costume" => costume,
                _ => continue,
            };
            let Some(mut own) = skins.get(&handle.0).cloned() else {
                continue;
            };
            own.base.base_color = Color::srgb(c[0], c[1], c[2]);
            own.base.base_color_texture = None;
            commands
                .entity(e)
                .insert((MeshMaterial3d(skins.add(own)), Tinted));
        }
    }
}

#[derive(Component)]
pub struct Tinted;

#[allow(clippy::too_many_arguments, clippy::type_complexity)] // a Bevy system: its arguments are what it reads
pub fn eye(
    film: Res<Film>,
    sim: Res<Sim>,
    play: NonSend<Play>,
    settings: Res<crate::settings::Settings>,
    rigs: Res<crate::models::Rigs>,
    fighters: Query<(&Fighter, &Transform), Without<MainCamera>>,
    bones: Query<&Transform, (Without<Fighter>, Without<MainCamera>, Without<Key>)>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut keys: Query<
        (&Key, &mut PointLight, &mut Transform),
        (Without<MainCamera>, Without<Fighter>),
    >,
    mut shown: Query<(&Fighter, &mut Visibility)>,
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
        let facing = across.cross(Vec3::Y).with_y(0.0).normalize_or(Vec3::Z);
        body[i] = Body {
            head: world(joint(Joint::Head)) + Vec3::Y * 0.08,
            chest: world(joint(Joint::Chest)),
            hips: world(joint(Joint::Root)),
            hand: world(joint(Joint::HandR)),
            facing,
            root: root.translation,
        };
    }
    let look = Look {
        body,
        play: &play,
        own: settings.fov_radians().to_degrees(),
    };
    let t = film.t;
    let (eye, at, fov) = (SHOTS[n].eye)(&look, t, k);
    let name = SHOTS[n].name;
    // Nobody between the eye and the skid.
    for (_, mut seen) in &mut shown {
        *seen = if name == "cart opens" {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    // A face close to is given light: warm, by the eye, a little up and aside.
    // Maren gathering her lance is gold on one side and dim violet on the
    // other.
    let far = eye.distance(at);
    let right = (at - eye).cross(Vec3::Y).normalize_or(Vec3::X);
    for (key, mut light, mut tr) in &mut keys {
        let (place, colour, power) = match (name, key.0) {
            ("maren", 0) => (
                at - right * 1.3 + Vec3::Y * 0.3,
                Color::srgb(1.0, 0.72, 0.22),
                90_000.0,
            ),
            ("maren", _) => (at + right * 1.4, Color::srgb(0.4, 0.2, 0.8), 25_000.0),
            (_, 0) if far < 6.5 => (
                eye.lerp(at, 0.25) + right * 0.9 + Vec3::Y * 0.8,
                Color::srgb(1.0, 0.86, 0.66),
                26_000.0 * (far * 0.75).max(1.5).powi(2),
            ),
            _ => (eye, Color::WHITE, 0.0),
        };
        light.color = colour;
        light.intensity = power;
        tr.translation = place;
    }
    // A hard blow shakes the eye for a quarter second.
    let blow: f32 = [5.65, 8.75, 15.9, 32.8]
        .iter()
        .filter(|&&b| t >= b)
        .map(|&b| (-(t - b) * 12.0).exp())
        .sum();
    let shake = Vec3::new((t * 71.0).sin(), (t * 93.0).cos(), (t * 57.0).sin())
        * 0.012
        * blow
        * eye.distance(at).min(20.0);
    for (mut tr, mut lens) in &mut cam {
        *tr = Transform::from_translation(eye + shake).looking_at(at + shake, Vec3::Y);
        if let Projection::Perspective(p) = &mut *lens {
            p.fov = fov.to_radians();
        }
    }
}

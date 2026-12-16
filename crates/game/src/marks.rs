//! **The Reaver's marks, drawn** (2026-12-16, the art pass of
//! [exploration 0040](../../../docs/design/exploration/0040_reaver_setups_and_cash_ins.md)).
//!
//! Everything the Reaver puts on a body that is *his to read*: the count of
//! her marks, the ring of five and its hold running down, the burst when the
//! five go, the Sentence standing on him and its echo, and what a cash-in and
//! a Plunge do to him. Every piece is a pure function of the snapshot (the
//! frame counter, `marks`, `mark_clock`, `mark_broke`, `sentence`,
//! `sentence_pop`, `echo_share`, `cashed`, `plunged`), so a rollback redraws
//! exactly the same picture; the camera is read only to turn a row of marks to
//! face it and to size them against how far away they are, which is the
//! viewer's business and not the simulation's.
//!
//! **What each is for** (the promise card, A1-A12):
//!
//! - **The count** is a row of glowing, dark-rimmed pips over the head, turned
//!   to face the camera, and drawn as large as it needs to be to read at the
//!   distance the body is (`look::marks::apparent`). One to four are a row you
//!   can count; the fifth *thrown into a ring* is a different picture.
//! - **Five is an event**: the row snaps into a turning ring with a flare and
//!   a shock ring, and the ring is crimson.
//! - **The hold is a clock**: in its last 72 frames the ring closes and the
//!   pulse quickens, smoothly, and goes hot red.
//! - **The break is a burst**: the five go out in all directions, streaked.
//! - **The Sentence** is a column of light with a cage and a ring that falls
//!   down it as the four seconds run out, standing on the victim.
//! - **The echo** is rings and streaks round him sized by what it dealt, and the
//!   marks it lays are thrown in from his chest.
//! - **A cash-in** is two rings, one on the floor, and a spray of streaks round
//!   him sized by the marks it spent. Neither is ever a ball over him, nor
//!   white (A13, A14).
//! - **The lotus thrown** (A10) is one figure: a path from her heel to where
//!   the shadow is, a spoke from the flower's hub to every blade and a ring on
//!   the floor at the flower's reach, so twelve blades and a shadow read as one
//!   throw.
//! - **A Plunge** is a shock that spreads over the floor from under him, and
//!   dust thrown out along it (the reel of his body is `view::play::reel_over`).
//!
//! Colours and curves are in `look::marks`. Nothing here casts a shadow: they
//! are light and not matter (A11). Every material is a `StandardMaterial`
//! made at startup, so `game::warm` has them all (A12).

use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::view::NoFrustumCulling;
use look::marks as hue;
use sim::World;
use sim::state::MAX_PLAYERS;

/// Every body that can carry the Reaver's marks: the fighters, and the
/// creature.
const BODIES: usize = MAX_PLAYERS + 1;
const QUARRY: usize = MAX_PLAYERS;
/// Enough pips for the largest cap the Oven allows.
const MAX_PIPS: usize = 12;
/// Shards a cash-in throws, and dust a Plunge does.
const SPRAY: usize = 24;
const DUST: usize = 14;
/// Streaks an echo, a break or a landing throws.
const STREAKS: usize = 16;
/// The lotus's blades, which a spoke runs to each of.
const SPOKES: usize = sim::effects::LOTUS_BLADES;
/// Bars in the cage round a sentenced body.
const BARS: usize = 4;

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(
            PostUpdate,
            place.after(bevy::transform::TransformSystem::TransformPropagate),
        );
    }
}

/// What a piece is, and so which of a body's materials it wears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mat {
    Pip,
    Fresh,
    Rim,
    Crown,
    EvFlash,
    EvRing,
    CashFlash,
    CashRing,
    /// The second hue of the spray, and of the event's: a burst is two
    /// colours, never one white.
    CashStreak,
    EvStreak,
    /// The lotus thrown: the path and the ring (crimson), and the spokes
    /// (violet).
    Path,
    Spoke,
    Shock,
    Sent,
    Column,
}

#[derive(Clone, Copy)]
enum What {
    Pip(u8),
    Rim(u8),
    Crown,
    /// 0 a tight ring and 1 a wide one facing the camera, 2 a ring flat on
    /// the floor, then the streaks from 3. No ball: it hid him (2026-12-16).
    Event(u8),
    /// The same, then the streaks from 3.
    Cash(u8),
    /// 0 a dome, 1 and 2 rings on the floor, then the dust from 3.
    Shock(u8),
    Column,
    Bar(u8),
    Top,
    FloorOuter,
    FloorInner,
    /// The lotus thrown: 0 the path, 1 the ring on the floor, then a spoke
    /// to each blade from 2. Placed by the fighter who threw it.
    Throw(u8),
}

#[derive(Component, Clone, Copy)]
struct Piece {
    body: usize,
    what: What,
}

/// The materials, made once. One set a body, because a fade is a colour and a
/// colour is per material.
#[derive(Resource)]
struct Looks {
    rim: Handle<StandardMaterial>,
    of: Vec<[Handle<StandardMaterial>; 14]>,
}

impl Looks {
    fn get(&self, body: usize, mat: Mat) -> Handle<StandardMaterial> {
        match mat {
            Mat::Rim => self.rim.clone(),
            Mat::Pip => self.of[body][0].clone(),
            Mat::Fresh => self.of[body][1].clone(),
            Mat::Crown => self.of[body][2].clone(),
            Mat::EvFlash => self.of[body][3].clone(),
            Mat::EvRing => self.of[body][4].clone(),
            Mat::CashFlash => self.of[body][5].clone(),
            Mat::CashRing => self.of[body][6].clone(),
            Mat::Shock => self.of[body][7].clone(),
            Mat::Sent => self.of[body][8].clone(),
            Mat::Column => self.of[body][9].clone(),
            Mat::CashStreak => self.of[body][10].clone(),
            Mat::EvStreak => self.of[body][11].clone(),
            Mat::Path => self.of[body][12].clone(),
            Mat::Spoke => self.of[body][13].clone(),
        }
    }
}

fn glow(add: bool) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        unlit: true,
        alpha_mode: if add {
            AlphaMode::Add
        } else {
            AlphaMode::Opaque
        },
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ball = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
    let hoop = meshes.add(Torus::new(0.45, 0.5));
    // A burst's ring: a finer line than the crown's, so a ring of six metres
    // is a hoop and not a road.
    let band = meshes.add(Torus::new(0.475, 0.5));
    let cylinder = meshes.add(Cylinder::new(0.5, 1.0));
    let shard = meshes.add(crate::blades::shard());
    // A burst's streak: a plain cone, no vertex colour, so it wears exactly
    // the hue it is given (the shard is steel-dark).
    let spike = meshes.add(Cone::new(0.5, 1.0));
    let rim = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(hue::RIM[0], hue::RIM[1], hue::RIM[2]),
        unlit: true,
        cull_mode: Some(bevy::render::render_resource::Face::Front),
        ..default()
    });
    let mut of = Vec::new();
    for _ in 0..BODIES {
        // Pips, fresh, crown, event flash and ring, cash flash and ring,
        // shock, sentence, column.
        of.push([
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(true)),
            // The bursts (event flash and ring, cash flash and ring) are
            // solid colour, not light added to the picture: added to a pale
            // floor a crimson comes out salmon (A14).
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(true)),
            materials.add(glow(true)),
            materials.add(glow(true)),
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(false)),
            materials.add(glow(false)),
        ]);
    }
    let looks = Looks { rim, of };
    let hidden = || {
        (
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
        )
    };
    let put = |commands: &mut Commands, body: usize, what: What, mesh: &Handle<Mesh>, mat: Mat| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(looks.get(body, mat)),
            hidden(),
            Piece { body, what },
        ));
    };
    for body in 0..BODIES {
        for i in 0..MAX_PIPS as u8 {
            put(&mut commands, body, What::Pip(i), &ball, Mat::Pip);
            put(&mut commands, body, What::Rim(i), &ball, Mat::Rim);
        }
        put(&mut commands, body, What::Crown, &hoop, Mat::Crown);
        put(&mut commands, body, What::Event(0), &band, Mat::EvFlash);
        put(&mut commands, body, What::Event(1), &band, Mat::EvRing);
        put(&mut commands, body, What::Event(2), &band, Mat::EvRing);
        for k in 0..STREAKS as u8 {
            put(
                &mut commands,
                body,
                What::Event(3 + k),
                &spike,
                Mat::EvStreak,
            );
        }
        put(&mut commands, body, What::Cash(0), &band, Mat::CashFlash);
        put(&mut commands, body, What::Cash(1), &band, Mat::CashRing);
        put(&mut commands, body, What::Cash(2), &band, Mat::CashRing);
        for k in 0..SPRAY as u8 {
            put(
                &mut commands,
                body,
                What::Cash(3 + k),
                &spike,
                Mat::CashFlash,
            );
        }
        put(&mut commands, body, What::Shock(0), &ball, Mat::Shock);
        put(&mut commands, body, What::Shock(1), &hoop, Mat::Shock);
        put(&mut commands, body, What::Shock(2), &hoop, Mat::Shock);
        for k in 0..DUST as u8 {
            put(&mut commands, body, What::Shock(3 + k), &shard, Mat::Shock);
        }
        if body < MAX_PLAYERS {
            put(&mut commands, body, What::Throw(0), &cylinder, Mat::Path);
            put(&mut commands, body, What::Throw(1), &hoop, Mat::Path);
            for k in 0..SPOKES as u8 {
                put(
                    &mut commands,
                    body,
                    What::Throw(2 + k),
                    &cylinder,
                    Mat::Spoke,
                );
            }
        }
        put(&mut commands, body, What::Column, &cylinder, Mat::Column);
        for k in 0..BARS as u8 {
            put(&mut commands, body, What::Bar(k), &cylinder, Mat::Sent);
        }
        put(&mut commands, body, What::Top, &hoop, Mat::Sent);
        put(&mut commands, body, What::FloorOuter, &hoop, Mat::Sent);
        put(&mut commands, body, What::FloorInner, &hoop, Mat::Sent);
    }
    commands.insert_resource(looks);
}

/// What a body carries of the Reaver's, with where it is and how the camera
/// sees it.
struct Body {
    marks: u8,
    clock: u16,
    broke: u8,
    sentence: u16,
    pop: u8,
    echo_share: u8,
    cashed: u8,
    cashed_for: u8,
    plunged: u8,
    plunged_for: u8,
    /// The top of the head, the middle of the chest and the feet.
    top: Vec3,
    chest: Vec3,
    feet: Vec3,
    height: f32,
    /// The camera's right, flat on the floor, and the unit way to the camera.
    right: Vec3,
    to_cam: Vec3,
    dist: f32,
    frame: u32,
}

impl Body {
    fn busy(&self) -> bool {
        self.marks > 0
            || self.broke > 0
            || self.sentence > 0
            || self.pop > 0
            || self.cashed_for > 0
            || self.plunged_for > 0
    }

    /// How big a mark is drawn here against its size at melee range.
    fn k(&self) -> f32 {
        hue::apparent(self.dist)
    }

    /// Frames since a mark landed on the tally, when that is readable off the
    /// clock; a long time when the clock was set high for a picture.
    fn since_mark(&self) -> f32 {
        let whole = sim::shadow::clock_for(self.marks.max(1)) as i32;
        let gone = whole - self.clock as i32;
        if gone < 0 { 99.0 } else { gone as f32 }
    }
}

fn body_of(w: &World, body: usize, eye: Vec3) -> Option<Body> {
    let (
        marks,
        clock,
        broke,
        sentence,
        pop,
        echo,
        cashed,
        cashed_for,
        plunged,
        plunged_for,
        top,
        feet,
        height,
    ) = if body == QUARRY {
        let beast = w.monster()?;
        let head = beast.world_of(crate::species::look(beast.species).head, sim::V3::ZERO);
        let head = crate::fx3(head);
        (
            beast.marks,
            beast.mark_clock,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            head + Vec3::Y * 1.5,
            head,
            3.0,
        )
    } else {
        let p = &w.players[body];
        let height = sim::tuning::body_height().to_f32_for_render();
        let feet = crate::fx3(p.pos);
        (
            p.marks,
            p.mark_clock,
            p.mark_broke,
            p.sentence,
            p.sentence_pop,
            p.echo_share,
            p.cashed,
            p.cashed_for,
            p.plunged,
            p.plunged_for,
            feet + Vec3::Y * (height + 0.35),
            feet,
            height,
        )
    };
    let chest = feet + (top - feet) * 0.55;
    let away = eye - chest;
    let dist = away.length().max(0.5);
    let flat = Vec3::new(away.x, 0.0, away.z);
    let toward = flat.try_normalize().unwrap_or(Vec3::Z);
    Some(Body {
        marks,
        clock,
        broke,
        sentence,
        pop,
        echo_share: echo,
        cashed,
        cashed_for,
        plunged,
        plunged_for,
        top,
        chest,
        feet,
        height,
        // Right of the way the camera looks, which is away from it.
        right: Vec3::Y.cross(toward).normalize_or(Vec3::X),
        to_cam: away / dist,
        dist,
        frame: w.frame,
    })
}

/// A number from 0 to 1 for `k` of a kind, the same every time.
fn hash(seed: u32, k: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One piece placed: where, how big and turned, and the colour it wears, or
/// nothing if it is not there.
type Placed = Option<(Transform, Mat, hue::Rgb)>;

fn at(translation: Vec3, scale: Vec3, rotation: Quat) -> Transform {
    Transform {
        translation,
        rotation,
        scale,
    }
}

/// A transform that lays a unit sphere or a ring facing the camera.
fn facing(b: &Body) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, b.to_cam)
}

fn lay_pip(b: &Body, i: u8, rim: bool) -> Placed {
    let k = b.k();
    let tau = std::f32::consts::TAU;
    let cap = sim::tuning::mark_cap();
    let i_f = i as f32;
    let outline = if rim { 1.38 } else { 1.0 };
    let place = |pos: Vec3, size: f32, stretch: Vec3, mat: Mat, colour: hue::Rgb| {
        let rot = if stretch.length_squared() > 0.0 {
            Quat::from_rotation_arc(Vec3::Y, stretch.normalize())
        } else {
            Quat::IDENTITY
        };
        let long = 1.0 + stretch.length();
        let mat = if rim { Mat::Rim } else { mat };
        Some((
            at(pos, Vec3::new(size, size * long, size) * outline, rot),
            mat,
            colour,
        ))
    };
    let head_up = Vec3::Y;
    // The five, gone all at once: out in every direction, streaked, and gone.
    if b.broke > 0 && b.marks == 0 {
        if i >= cap {
            return None;
        }
        let age = (sim::shadow::BROKEN_FOR - b.broke) as f32;
        let t = (age / sim::shadow::BROKEN_FOR as f32).clamp(0.0, 1.0);
        let out = hue::ease_out(t);
        let spin = (b.frame as f32 - age) * 0.07;
        let theta = i_f / cap as f32 * tau + spin;
        let flat = b.right * theta.cos() + head_up * theta.sin();
        // Not all in the plane of the camera: some thrown at it, some away.
        let depth = (hash(7, i as u32) - 0.35) * 1.4;
        let dir = (flat + b.to_cam * depth).normalize();
        let centre = b.top + head_up * 0.35 * k;
        let reach = 4.2 * k.powf(0.75);
        let r0 = 0.5 * k * hue::closing(1.0);
        let fall = Vec3::NEG_Y * 1.6 * t * t * k.sqrt();
        let pos = centre + dir * (r0 + reach * out) + fall;
        let shrink = 1.0 - ((t - 0.45) / 0.55).clamp(0.0, 1.0).powi(2);
        let size = 0.24 * k * shrink.max(0.02);
        let streak = dir * (1.6 * (1.0 - t) * (1.0 - t));
        return place(
            pos,
            size,
            streak,
            Mat::Pip,
            hue::mix(hue::HOT, hue::FIVE, t),
        );
    }
    if i >= b.marks || i as usize >= MAX_PIPS {
        return None;
    }
    let n = b.marks;
    let bob = (b.frame as f32 * 0.11 + i_f * 1.7).sin() * 0.025 * k;
    // The row: left to right as the camera sees it, so it is counted by eye.
    let spacing = 0.42 * k;
    let row_of = |count: u8, idx: u8| {
        b.top + head_up * 0.2 * k + b.right * ((idx as f32 - (count as f32 - 1.0) * 0.5) * spacing)
    };
    if sim::shadow::full_tally(n) {
        let age = b.since_mark();
        let u = hue::urgency(b.clock);
        let beat = hue::pulse(b.clock);
        let t = (age / 11.0).clamp(0.0, 1.0);
        let snap = hue::ease_out_back(t);
        let spin = b.frame as f32 * 0.07;
        let radius = 0.55 * k * hue::closing(u);
        let theta = i_f / n as f32 * tau + spin;
        let centre = b.top + head_up * 0.4 * k;
        let ring = centre + (b.right * theta.cos() + head_up * theta.sin()) * radius;
        let row = row_of(n, i);
        let pos = row + (ring - row) * snap + Vec3::Y * bob;
        // Bigger than a pip of four, and throbbing as the hold runs down.
        let ramp = ((u - 0.1) / 0.6).clamp(0.0, 1.0);
        let size = 0.34 * k * (1.0 + 0.5 * (1.0 - t) + 0.4 * beat * ramp);
        let hot = ((1.0 - t) * (1.0 - t))
            .max(beat * ramp)
            .max(u * u * u)
            .min(1.0);
        return place(
            pos,
            size,
            Vec3::ZERO,
            Mat::Pip,
            hue::mix(hue::FIVE, hue::HOT, hot),
        );
    }
    // One to four: the newest is thrown in from his chest, white-hot.
    let echo_marks = sim::tuning::sentence_marks().min(n);
    let arriving = if b.pop > 0 && i >= n - echo_marks {
        (sim::tuning::sentence_pop() - b.pop) as f32 - (i - (n - echo_marks)) as f32 * 2.0
    } else if i == n - 1 && b.clock <= sim::tuning::mark_fade() {
        b.since_mark()
    } else {
        99.0
    };
    let t = (arriving / 10.0).clamp(0.0, 1.0);
    let fly = hue::ease_out_back(t);
    let row = row_of(n, i);
    let arc = Vec3::Y * (1.0 - t) * t * 2.2 * k;
    let pos = b.chest + (row - b.chest) * fly + arc + Vec3::Y * bob;
    let size = 0.26 * k * (1.0 + 0.9 * (1.0 - t));
    let fresh = t < 1.0;
    let mat = if fresh { Mat::Fresh } else { Mat::Pip };
    let colour = if fresh {
        hue::mix(hue::HOT, hue::PIP, t)
    } else {
        hue::PIP
    };
    place(pos, size, Vec3::ZERO, mat, colour)
}

fn lay_crown(b: &Body) -> Placed {
    if !sim::shadow::full_tally(b.marks) {
        return None;
    }
    let k = b.k();
    let u = hue::urgency(b.clock);
    let beat = hue::pulse(b.clock);
    let t = (b.since_mark() / 11.0).clamp(0.0, 1.0);
    let radius = 0.55 * k * hue::closing(u) * (1.0 + 0.9 * (1.0 - hue::ease_out(t)));
    let centre = b.top + Vec3::Y * 0.4 * k;
    let glow = 0.5 + 0.9 * (1.0 - t) + 0.5 * beat * u;
    Some((
        at(
            centre,
            Vec3::new(radius, radius * 0.5, radius) * 2.0,
            facing(b),
        ),
        Mat::Crown,
        hue::dim(hue::mix(hue::FIVE, hue::HOT, u * beat), glow),
    ))
}

/// A streak thrown out from a body, radiating in the plane of the picture
/// round him (a little toward and away from the camera), starting clear of
/// his silhouette and flying out: `j` of `n`, `t` through its life. The shard
/// mesh points up from its foot, so the foot is placed and the tip leads.
#[allow(clippy::too_many_arguments)]
fn streak(
    b: &Body,
    centre: Vec3,
    seed: u32,
    j: u32,
    n: u32,
    t: f32,
    clear: f32,
    reach: f32,
    width: f32,
    long: f32,
    mat: Mat,
    colour: hue::Rgb,
) -> Placed {
    let theta = (j as f32 + hash(seed, j) * 0.8) / n.max(1) as f32 * std::f32::consts::TAU;
    let depth = (hash(seed + 1, j) - 0.5) * 0.7;
    let dir = (b.right * theta.cos() + Vec3::Y * theta.sin() + b.to_cam * depth).normalize();
    let out = clear + reach * (0.35 + 0.65 * hue::ease_out(t)) * (0.7 + 0.5 * hash(seed + 2, j));
    let len = long * (1.0 - t * t) * (0.7 + 0.6 * hash(seed + 3, j));
    if len < 0.02 {
        return None;
    }
    Some((
        at(
            centre + dir * (out + len * 0.5),
            Vec3::new(width, len, width),
            Quat::from_rotation_arc(Vec3::Y, dir),
        ),
        mat,
        colour,
    ))
}

/// The mark-side bursts: the echo, the break, the fifth landing, the Sentence
/// landing -- the first of them that is going on.
///
/// **Rings and streaks round him, never a ball over him** (the art pass's
/// second round, A13/A14): a solid flash hid the victim and, hot, the
/// tonemapper washed it white. Each is two saturated hues at a brightness the
/// tonemapper keeps coloured (`look::marks::VIOLET`, `CRIMSON`), a tight ring and
/// a wide one facing the camera, one flat on the floor, and streaks flying
/// out from clear of his body, all sized by what it is.
fn lay_event(b: &Body, part: u8) -> Placed {
    let k = b.k();
    let m = hue::moment(b.dist);
    let pop_for = sim::tuning::sentence_pop().max(1) as f32;
    let whole = sim::tuning::sentence_for() as f32;
    // (centre, age in frames, size, hues, floor level, life, streaks)
    let (centre, age, size, hues, flat_at, life, count) = if b.pop > 0 {
        (
            b.chest,
            pop_for - b.pop as f32,
            hue::echo_flash(b.echo_share),
            (hue::VIOLET, hue::CRIMSON),
            b.feet + Vec3::Y * 0.15,
            pop_for.min(26.0),
            8 + (b.echo_share.min(24) as u32) / 2,
        )
    } else if b.broke > 0 && b.marks == 0 {
        (
            b.top + Vec3::Y * 0.4 * k,
            (sim::shadow::BROKEN_FOR - b.broke) as f32,
            1.5 * m,
            (hue::CRIMSON, hue::VIOLET),
            b.feet + Vec3::Y * 0.15,
            16.0,
            10,
        )
    } else if sim::shadow::full_tally(b.marks) && b.since_mark() < 16.0 {
        (
            b.top + Vec3::Y * 0.4 * k,
            b.since_mark(),
            1.2 * m,
            (hue::CRIMSON, hue::VIOLET),
            b.feet + Vec3::Y * 0.15,
            16.0,
            6,
        )
    } else if b.sentence > 0 && (whole - b.sentence as f32) < 16.0 {
        (
            b.chest,
            whole - b.sentence as f32,
            2.2,
            (hue::CRIMSON, hue::VIOLET),
            b.feet + Vec3::Y * 0.12,
            16.0,
            8,
        )
    } else {
        return None;
    };
    let t = (age / life).clamp(0.0, 1.0);
    if t >= 1.0 {
        return None;
    }
    let (core, accent) = hues;
    match part {
        0 => {
            let r = size * (0.3 + 0.6 * hue::ease_out((age / 6.0).min(1.0)));
            if age > 8.0 {
                return None;
            }
            Some((
                at(
                    b.chest + (centre - b.chest),
                    Vec3::new(r, r * 0.12, r),
                    facing(b),
                ),
                Mat::EvFlash,
                core,
            ))
        }
        1 => {
            let r = size * (0.35 + 1.0 * hue::ease_out(t));
            Some((
                at(centre, Vec3::new(r, r * 0.12, r), facing(b)),
                Mat::EvRing,
                accent,
            ))
        }
        2 => {
            let r = size * (0.25 + 1.5 * hue::ease_out(t));
            Some((
                at(flat_at, Vec3::new(r, r * 0.06, r), Quat::IDENTITY),
                Mat::EvRing,
                accent,
            ))
        }
        s => {
            let j = (s - 3) as u32;
            if j >= count.min(STREAKS as u32) {
                return None;
            }
            let (mat, colour) = if j % 2 == 0 {
                (Mat::EvFlash, core)
            } else {
                (Mat::EvStreak, accent)
            };
            streak(
                b,
                centre,
                21,
                j,
                count,
                t,
                0.55,
                size * 0.9,
                0.07 + 0.015 * size.min(4.0),
                0.5 + 0.28 * size,
                mat,
                colour,
            )
        }
    }
}

/// A cash-in on him: two rings facing the camera, one on the floor and a
/// spray of streaks flung out from clear of his body, sized by what it spent.
/// No ball (A13) and no white (A14): violet and crimson, held through the
/// blow's freeze and gone.
fn lay_cash(b: &Body, part: u8) -> Placed {
    if b.cashed_for == 0 || b.cashed == 0 {
        return None;
    }
    let spent = b.cashed;
    let age = (sim::shadow::PICTURE_FOR - b.cashed_for) as f32;
    // It holds through the blow's freeze (six to nine frames), then goes.
    let hold = 4.0 + spent as f32;
    let life = hold + 14.0;
    if age >= life {
        return None;
    }
    let size = hue::cash_flash(spent);
    let centre = b.chest;
    let t = (age / life).clamp(0.0, 1.0);
    let (core, accent) = (hue::VIOLET, hue::CRIMSON);
    match part {
        0 => {
            let r = size * (0.45 + 0.9 * hue::ease_out((age / 6.0).min(1.0)));
            if age > hold {
                return None;
            }
            Some((
                at(centre, Vec3::new(r, r * 0.1, r), facing(b)),
                Mat::CashFlash,
                core,
            ))
        }
        1 => {
            let r = size * (0.4 + 1.0 * hue::ease_out(t));
            Some((
                at(centre, Vec3::new(r, r * 0.1, r), facing(b)),
                Mat::CashRing,
                accent,
            ))
        }
        2 => {
            let r = size * (0.35 + 1.2 * hue::ease_out(t));
            Some((
                at(
                    b.feet + Vec3::Y * 0.12,
                    Vec3::new(r, r * 0.07, r),
                    Quat::IDENTITY,
                ),
                Mat::CashRing,
                accent,
            ))
        }
        s => {
            let j = (s - 3) as u32;
            let n = (4 + 4 * spent as usize).min(SPRAY) as u32;
            if j >= n {
                return None;
            }
            let (mat, colour) = if j % 2 == 0 {
                (Mat::CashFlash, core)
            } else {
                (Mat::CashStreak, accent)
            };
            streak(
                b,
                centre,
                11 + spent as u32,
                j,
                n,
                t,
                0.6,
                size * 1.0,
                0.05 + 0.007 * spent as f32,
                0.7 + 0.35 * spent as f32,
                mat,
                colour,
            )
        }
    }
}

/// A Plunge on him: a dome and two rings spreading over the floor from under
/// him, and dust thrown out along it.
fn lay_shock(b: &Body, part: u8) -> Placed {
    if b.plunged_for == 0 || b.plunged == 0 {
        return None;
    }
    let big = if b.plunged >= 2 { 1.3 } else { 1.0 };
    let age = (sim::shadow::PICTURE_FOR - b.plunged_for) as f32;
    let floor = b.feet + Vec3::Y * 0.08;
    let colour = hue::SHOCK;
    match part {
        0 => {
            let swell = hue::ease_out((age / 4.0).min(1.0));
            let fade = 1.0 - (age / 12.0).min(1.0);
            if fade <= 0.0 {
                return None;
            }
            let r = 1.5 * big * swell;
            Some((
                at(floor, Vec3::new(r, r * 0.35, r), Quat::IDENTITY),
                Mat::Shock,
                hue::dim(hue::mix(colour, hue::HOT, 0.3), 0.3 * fade),
            ))
        }
        1 | 2 => {
            let delay = if part == 1 { 0.0 } else { 3.0 };
            let t = ((age - delay) / 18.0).clamp(0.0, 1.0);
            if age < delay || t >= 1.0 {
                return None;
            }
            let reach = if part == 1 { 6.5 } else { 4.4 } * big;
            let r = 0.5 + reach * hue::ease_out(t);
            Some((
                at(
                    floor + Vec3::Y * 0.03 * part as f32,
                    Vec3::new(r, r * 0.09, r),
                    Quat::IDENTITY,
                ),
                Mat::Shock,
                hue::dim(colour, (1.0 - t).powi(2) * 1.6),
            ))
        }
        s => {
            let j = (s - 3) as u32;
            if j >= DUST as u32 {
                return None;
            }
            let t = (age / 22.0).clamp(0.0, 1.0);
            if t >= 1.0 {
                return None;
            }
            let theta = (j as f32 + hash(3, j) * 0.8) / DUST as f32 * std::f32::consts::TAU;
            let out = Vec3::new(theta.cos(), 0.0, theta.sin());
            let speed = (7.0 + 5.0 * hash(5, j)) * big;
            let secs = age / 60.0;
            let up = (3.0 + 2.5 * hash(9, j)) * secs - 7.0 * secs * secs;
            let pos = floor + out * speed * secs * (1.0 - 0.3 * t) + Vec3::Y * up.max(0.0);
            let dir = (out + Vec3::Y * 0.35).normalize();
            let width = 0.1 * (1.0 - t * 0.6);
            Some((
                at(
                    pos,
                    Vec3::new(width, width * 5.0, width),
                    Quat::from_rotation_arc(Vec3::Y, dir),
                ),
                Mat::Shock,
                hue::dim(colour, 1.4 * (1.0 - t)),
            ))
        }
    }
}

/// The Sentence standing on him.
fn lay_sentence(b: &Body, what: What) -> Placed {
    if b.sentence == 0 {
        return None;
    }
    let whole = sim::tuning::sentence_for().max(1) as f32;
    let left = b.sentence as f32 / whole;
    let age = whole - b.sentence as f32;
    let rise = hue::ease_out((age / 9.0).min(1.0));
    let tall = (b.height + 0.55) * rise;
    let u = hue::urgency(b.sentence);
    let beat = hue::pulse(b.sentence);
    // The ring that rides the top of the column down it as the time runs out.
    let top_at = (0.12 + (tall - 0.12) * left).max(0.12);
    let glow = 0.8 + 0.5 * beat * u + 0.9 * (1.0 - hue::ease_out((age / 16.0).min(1.0)));
    let colour = hue::mix(hue::SENTENCE, hue::HOT, u * u * beat);
    let spin = b.frame as f32 * 0.035 * (1.0 + 2.0 * u);
    let radius = 0.78;
    match what {
        What::Column => {
            let h = top_at.max(0.01);
            Some((
                at(
                    b.feet + Vec3::Y * h * 0.5,
                    Vec3::new(radius * 2.0, h, radius * 2.0),
                    Quat::IDENTITY,
                ),
                Mat::Column,
                hue::dim(colour, 0.13 + 0.1 * beat * u),
            ))
        }
        What::Bar(i) => {
            let a = i as f32 / BARS as f32 * std::f32::consts::TAU + spin;
            let h = top_at;
            Some((
                at(
                    b.feet + Vec3::new(a.cos() * radius, h * 0.5, a.sin() * radius),
                    Vec3::new(0.06, h, 0.06),
                    Quat::IDENTITY,
                ),
                Mat::Sent,
                hue::dim(colour, glow),
            ))
        }
        What::Top => {
            let r = radius * 1.25;
            Some((
                at(
                    b.feet + Vec3::Y * top_at,
                    Vec3::new(r * 2.0, r * 0.5, r * 2.0),
                    Quat::from_rotation_y(spin),
                ),
                Mat::Sent,
                hue::dim(colour, glow * 1.2),
            ))
        }
        What::FloorOuter => {
            let r = (0.9 + 0.9 * left) * (1.0 + 0.3 * (1.0 - hue::ease_out((age / 10.0).min(1.0))));
            Some((
                at(
                    b.feet + Vec3::Y * 0.06,
                    Vec3::new(r * 2.0, 0.1, r * 2.0),
                    Quat::IDENTITY,
                ),
                Mat::Sent,
                hue::dim(colour, glow),
            ))
        }
        _ => {
            let r = 0.5 + 0.35 * left;
            Some((
                at(
                    b.feet + Vec3::Y * 0.07,
                    Vec3::new(r * 2.0, 0.1, r * 2.0),
                    Quat::IDENTITY,
                ),
                Mat::Sent,
                hue::dim(colour, glow * 0.8),
            ))
        }
    }
}

/// A lotus out on the field, as the picture needs it.
struct Throw {
    /// Where the shadow was thrown from, at the flower's height.
    from: Vec3,
    /// The flower's hub, live.
    hub: Vec3,
    /// The floor under the hub.
    floor: Vec3,
    /// Each blade's head.
    heads: [Vec3; SPOKES],
    age: u16,
    /// Frames the blades take to go out, hold and come home.
    life: u16,
    /// Was it thrown (the shadow sent with it), so there is a path to draw.
    thrown: bool,
}

/// Every Reaver's lotus in the snapshot, by owner.
fn throws_of(w: &World) -> [Option<Throw>; MAX_PLAYERS] {
    let mut out = [const { None }; MAX_PLAYERS];
    for e in w.effects.iter().flatten() {
        if e.kind != sim::effects::EffectKind::GuillotineLotus || e.owner as usize >= MAX_PLAYERS {
            continue;
        }
        let up = Vec3::Y * sim::tuning::lotus_height().to_f32_for_render();
        let hub = crate::fx3(e.lotus_hub(e.pos));
        let mut heads = [Vec3::ZERO; SPOKES];
        for (blade, head) in heads.iter_mut().enumerate() {
            *head = crate::fx3(e.lotus_at(blade, e.pos));
        }
        let from = crate::fx3(e.home) + up;
        let apart = Vec3::new(from.x - hub.x, 0.0, from.z - hub.z).length();
        out[e.owner as usize] = Some(Throw {
            from,
            hub,
            floor: hub - up,
            heads,
            age: e.age,
            life: e.life,
            thrown: apart > 1.5,
        });
    }
    out
}

/// A cylinder laid between two points, `width` across.
fn rod(a: Vec3, b: Vec3, width: f32) -> Transform {
    let d = b - a;
    let len = d.length().max(0.001);
    at(
        (a + b) * 0.5,
        Vec3::new(width, len, width),
        Quat::from_rotation_arc(Vec3::Y, d / len),
    )
}

/// **The lotus thrown, as one figure** (the art pass's second round, A10).
///
/// What was drawn was a shadow flying ten frames and twelve small blades
/// scattered round it: nothing joined them, so it read as thirteen things. A
/// crimson path from where she threw it to where it is -- thick on the throw,
/// thinning over the next half second -- a violet spoke from the hub to every
/// blade, and a crimson ring on the floor at the reach the blades are at, so
/// the flower is one shape that travels. All of it is the simulation's own
/// numbers (`lotus_at`, `lotus_hub`, the throw's `home`), so what is drawn is
/// what cuts.
fn lay_throw(t: &Throw, part: u8) -> Placed {
    let age = t.age as f32;
    match part {
        0 => {
            if !t.thrown || age > 28.0 {
                return None;
            }
            let w = 0.34 * (1.0 - age / 28.0).powi(2) + 0.03;
            Some((rod(t.from, t.hub, w), Mat::Path, hue::CRIMSON))
        }
        1 => {
            let reach = Vec3::new(t.heads[0].x - t.hub.x, 0.0, t.heads[0].z - t.hub.z).length();
            if reach < 0.3 {
                return None;
            }
            let r = reach * 2.0;
            Some((
                at(
                    t.floor + Vec3::Y * 0.1,
                    Vec3::new(r, r * 0.05, r),
                    Quat::IDENTITY,
                ),
                Mat::Path,
                hue::CRIMSON,
            ))
        }
        s => {
            let k = (s - 2) as usize;
            if k >= SPOKES || t.age >= t.life {
                return None;
            }
            Some((rod(t.hub, t.heads[k], 0.035), Mat::Spoke, hue::VIOLET))
        }
    }
}

fn lay(b: &Body, what: What) -> Placed {
    match what {
        What::Pip(i) => lay_pip(b, i, false),
        What::Rim(i) => lay_pip(b, i, true),
        What::Crown => lay_crown(b),
        What::Event(k) => lay_event(b, k),
        What::Cash(k) => lay_cash(b, k),
        What::Shock(k) => lay_shock(b, k),
        w => lay_sentence(b, w),
    }
}

fn place(
    sim: Res<crate::Sim>,
    looks: Option<Res<Looks>>,
    mut last: Local<[[u32; 8]; BODIES]>,
    logging: Local<Logging>,
    camera: Query<&GlobalTransform, With<crate::MainCamera>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(
        &Piece,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let Some(looks) = looks else {
        return;
    };
    let eye = camera.single().map(|c| c.translation()).unwrap_or(Vec3::Y);
    if logging.0 {
        log_changes(&sim.cur, &mut last);
        if logging.1 == Some(sim.cur.frame) {
            eprintln!("SHOT_LOG at f{}", sim.cur.frame);
        }
    }
    let bodies: Vec<Option<Body>> = (0..BODIES)
        .map(|body| body_of(&sim.cur, body, eye).filter(|b| b.busy()))
        .collect();
    let throws = throws_of(&sim.cur);
    for (piece, mut tf, mut vis, mut mat) in parts.iter_mut() {
        let placed = match piece.what {
            What::Throw(k) => throws
                .get(piece.body)
                .and_then(|t| t.as_ref())
                .and_then(|t| lay_throw(t, k)),
            _ => bodies[piece.body].as_ref().and_then(|b| lay(b, piece.what)),
        };
        let Some((to, which, colour)) = placed else {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
            continue;
        };
        if *vis != Visibility::Inherited {
            *vis = Visibility::Inherited;
        }
        *tf = to;
        let handle = looks.get(piece.body, which);
        if mat.0 != handle {
            mat.0 = handle.clone();
        }
        if which != Mat::Rim {
            let want = Color::linear_rgb(colour[0], colour[1], colour[2]);
            if materials.get(&handle).is_some_and(|m| m.base_color != want) {
                if let Some(m) = materials.get_mut(&handle) {
                    m.base_color = want;
                }
            }
        }
    }
}

/// `SHOT_LOG=1` prints a line on the frame anything a body carries of the
/// Reaver's changes, so a capture can be asked for by the frame it is wanted
/// on (2026-12-16): the dev's twin of `cargo run -p sim --example shotplan`,
/// which cannot know a renderer's clock.
struct Logging(bool, Option<u32>);

impl Default for Logging {
    fn default() -> Logging {
        Logging(
            crate::platform::env("SHOT_LOG").is_some(),
            crate::platform::env_parsed("SHOT_FRAME"),
        )
    }
}

fn log_changes(w: &World, last: &mut [[u32; 8]; BODIES]) {
    for body in 0..MAX_PLAYERS {
        let p = &w.players[body];
        let now = [
            p.marks as u32,
            (p.mark_broke > 0) as u32,
            (p.sentence > 0) as u32,
            (p.sentence_pop > 0) as u32,
            p.cashed_for.saturating_sub(sim::shadow::PICTURE_FOR - 1) as u32,
            p.plunged_for.saturating_sub(sim::shadow::PICTURE_FOR - 1) as u32,
            p.health.max(0) as u32 / 100,
            p.mark_clock as u32 / 120,
        ];
        if now[..6] != last[body][..6] {
            eprintln!(
                "SHOT_LOG f{} body{} marks {} clock {} broke {} sentence {} pop {} cashed {} plunged {} hp {}",
                w.frame,
                body,
                p.marks,
                p.mark_clock,
                p.mark_broke,
                p.sentence,
                p.sentence_pop,
                p.cashed_for,
                p.plunged_for,
                p.health
            );
        }
        last[body] = now;
    }
}

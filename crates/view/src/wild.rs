//! **The Underfall's swarms, as the renderer draws them** (bred creatures,
//! round 4; `sim::breed::swarm`, `sim::breed::world`).
//!
//! A swarm is one record -- the creature's own `Live`, in the snapshot while
//! it is awake and the table's while it rests (`Pool::body_of`), whose count
//! and spread are its genome's -- and **many bodies on the screen**:
//! every member's place is a pure function of that record, the frame and the
//! floor, so nothing about them is stored and a rollback re-derives them. This
//! is the one place that turns the records into the members a frame draws:
//! the game spawns a fixed pool of [`MAX_MITES`] boxes at startup and moves
//! them to what [`mites`] writes.
//!
//! Nothing here allocates, and its cost is what `tests/swarm.rs` measures:
//! the pool's most, with all four of the Underfall's swarms awake at once
//! (430 members), is a small share of the eighth of a frame `view` is given.
//!
//! **A swarm is hit anywhere it is, with one health**, and thins as it loses
//! it: a blow is tested against balls over the whole of the ground its members
//! are spread on ([`sim::breed::world::balls`]), and as many members as the
//! health lost asks are drawn lying where they were ([`struck_off`],
//! [`Lain`]). A swarm that dies lies, all of it. A herd of the Shelf is not
//! thinned.

use sim::Fx;
use sim::beast::MAX_PARTS;
use sim::breed::Fear;
use sim::breed::mind::MAX_SWARM;
use sim::breed::place::Place;
use sim::breed::world::{self, ALL, SWARM_TOTAL};
use sim::state::World;

/// The most members drawn at once: every swarm of a place, awake or resting.
pub const MAX_MITES: usize = SWARM_TOTAL;

/// One member of a swarm, as it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mite {
    /// Where it hovers, the world's coordinates, metres.
    pub at: [f32; 3],
    /// Which way it faces, in turns from `+x` toward `+z`: the swarm's own
    /// heading, turned a little by which member it is, so a cloud is not a
    /// grid of boxes all pointing one way.
    pub yaw: f32,
    /// Which kind's swarm it belongs to (its colour, its size).
    pub kind: u8,
    /// It is an animal of a herd (`sim::breed::herd`): drawn whole
    /// (`world::herd_animal`), standing on the ground at `at`.
    pub whole: bool,
    /// How far over on its side a dead one of a herd is, nought to one; a
    /// struck-off member of a swarm goes to two, onto its back ([`Lain`]).
    pub over: f32,
    /// Which member of its swarm it is.
    pub member: u8,
    /// It has been struck off: the swarm's health no longer counts it
    /// ([`struck_off`]).
    pub down: bool,
}

/// How long a struck-off member takes to be down and on its back, frames.
const DOWN_IN: f32 = 8.0;

/// **Which members of a swarm of `kind` are struck off at this health**: a
/// function of the kind and the health alone, so every machine and every
/// replayed frame agrees, and one already down stays down as it falls further.
/// As many stay up as its share of health asks, rounded up. They go from the
/// side it shows whoever struck it -- its front if it stands and fights, its
/// back if it runs -- with a ragged edge.
pub fn struck_off(kind: usize, health: i32, down: &mut [bool; MAX_SWARM]) {
    let g = world::genome_of(kind);
    let count = (g.mind.swarm.count as usize).min(MAX_SWARM);
    let full = world::health_of(kind).max(1);
    let up = (count * health.clamp(0, full) as usize).div_ceil(full as usize);
    let side = if g.mind.fear == Fear::Fight {
        1.0
    } else {
        -1.0
    };
    let mut order = [(0.0f32, 0u8); MAX_SWARM];
    for (i, o) in order[..count].iter_mut().enumerate() {
        // The member's own place in the spiral (`SwarmRecord::member`):
        // the golden angle round, and out as the root of its rank.
        let turns = (i as f32 * 0.381_966).fract();
        let out = ((2 * i + 1) as f32 / (2 * count) as f32).sqrt();
        let ragged = ((i as u32).wrapping_mul(2_246_822_519) >> 20) as f32 / 4096.0 - 0.5;
        let ahead = out * (turns * std::f32::consts::TAU).cos();
        *o = (side * ahead + 0.35 * ragged, i as u8);
    }
    order[..count].sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    *down = [false; MAX_SWARM];
    for &(_, i) in &order[..count - up] {
        down[i as usize] = true;
    }
}

/// Where one struck-off member lies: in the valley map's metres, so a change
/// of frame does not move it.
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    z: f32,
    /// How high it was as it was struck, and the floor under it.
    from: f32,
    floor: f32,
    yaw: f32,
    /// The frame it was first seen down.
    since: u32,
}

/// **Where the struck-off members of the swarms lie.** Which are down is the
/// record's to say ([`struck_off`]); *where* each was as it went is not in the
/// snapshot, which has no byte for it, so the picture keeps it. Nothing strikes
/// or reads it. Somebody who comes upon a wounded swarm sees them down where
/// it stands then.
pub struct Lain(Vec<Option<Spot>>);

impl Default for Lain {
    fn default() -> Lain {
        Lain(vec![None; ALL * MAX_SWARM])
    }
}

impl Lain {
    /// Put each of `mites` that is down where it lies, and forget those that
    /// are up again (a new world, a frame taken back).
    pub fn lay(&mut self, w: &World, ground: &dyn Place, mites: &mut [Mite]) {
        let origin = three(w.map_origin());
        for m in mites.iter_mut() {
            let key = m.kind as usize * MAX_SWARM + m.member as usize;
            let Some(spot) = self.0.get_mut(key) else {
                continue;
            };
            if !m.down {
                *spot = None;
                continue;
            }
            let s = spot.get_or_insert_with(|| {
                let at = back(m.at);
                Spot {
                    x: m.at[0] + origin[0],
                    z: m.at[2] + origin[2],
                    from: m.at[1] + origin[1],
                    floor: ground.top(at.x, at.z, at.y).raw() as f32 / 65536.0 + origin[1],
                    yaw: m.yaw,
                    since: w.frame,
                }
            });
            s.since = s.since.min(w.frame);
            let t = ((w.frame - s.since) as f32 / DOWN_IN).min(1.0);
            m.at = [
                s.x - origin[0],
                s.from + (s.floor - s.from) * t * t - origin[1],
                s.z - origin[2],
            ];
            m.yaw = s.yaw;
            m.over = 2.0 * t;
        }
    }
}

/// Every member of every swarm in `w`, awake or resting, written into `out`: as many as
/// there are (at most `out.len()`). Returns how many. The creature of a swarm
/// that is dead has none, and is drawn as the one body it is.
pub fn mites(w: &World, ground: &dyn Place, out: &mut [Mite]) -> usize {
    if !w.bred.on {
        return 0;
    }
    let now = w.frame as i32;
    let mut at = [sim::V3::ZERO; sim::breed::mind::MAX_SWARM];
    let mut n = 0;
    let origin = w.map_origin();
    let high = world::on_the_lid(w);
    for kind in world::drawn_in(w.arena).filter(|&k| world::is_swarm(k)) {
        let Some(l) = w.bred.body_of(kind, now, origin, ground, high) else {
            continue;
        };
        // One at rest out of sight of everybody costs nothing.
        let near = |p: &sim::state::Player| {
            sim::math::wide_len(p.pos.sub(l.pos())).raw() < world::SEEN_FROM.raw()
        };
        if w.bred.slot_of(kind).is_none() && !w.players[..w.present()].iter().any(near) {
            continue;
        }
        // Through the sim's own, which knows a creature of the lid from one
        // of the basin under it, and where a swarm is in the middle of a rush
        // (`world::swarm_in`). The dead lie where they were, dropped out of
        // the air.
        let count = match l.died() {
            Some(_) => world::swarm_fallen(&l, ground, &mut at),
            None => world::swarm_members(&l, now, ground, &mut at),
        };
        let dropped = l.died().map(|d| drop_of(d as f32));
        let heading = l.facing().raw() as f32 / 65536.0;
        let herd = world::is_herd(&l);
        let over = match l.died() {
            Some(d) if herd => toppled(d as f32, 1.0),
            _ => 0.0,
        };
        let mut down = [false; MAX_SWARM];
        if !herd {
            // A sleeper stands with the wounds it went to rest with, which
            // its record was born with.
            struck_off(kind, l.health as i32, &mut down);
        }
        for (i, p) in at[..count].iter().enumerate() {
            let Some(m) = out.get_mut(n) else {
                return n;
            };
            let mut p = *p;
            if let Some(d) = dropped {
                let floor = ground.top(p.x, p.z, p.y);
                p.y = p.y.sub(Fx::from_raw((d * 65536.0) as i32)).max(floor);
            }
            // A twist of up to an eighth of a turn either way, from the index.
            let twist = ((i as u32).wrapping_mul(2_654_435_761) >> 20) as f32 / 4096.0 - 0.5;
            let mut yaw = heading + twist * 0.25;
            let mut step = 0.0;
            if herd && l.alive() {
                if let Some((away, much)) = sim::breed::herd::startled(p, l.pos(), l.dist) {
                    let turns = |v: Fx| v.raw() as f32 / 65536.0;
                    let round = turns(away) - yaw;
                    yaw += (round - round.round()) * turns(much);
                } else if l.act == 1 {
                    // It walks: a rise and fall at the legs' own beat.
                    let beat = l.act_a as u16 as f32 / 65536.0 + twist;
                    step = 0.06 * (1.0 - (beat * 2.0 * std::f32::consts::TAU).cos());
                }
            }
            *m = Mite {
                at: [
                    p.x.raw() as f32 / 65536.0,
                    p.y.raw() as f32 / 65536.0 + step,
                    p.z.raw() as f32 / 65536.0,
                ],
                yaw,
                kind: kind as u8,
                whole: herd,
                over,
                member: i as u8,
                down: down[i],
            };
            n += 1;
        }
    }
    n
}

/// How far a body has dropped, metres, so many frames after it was let go.
fn drop_of(frames: f32) -> f32 {
    let t = frames / 60.0;
    0.5 * 22.0 * t * t
}

/// **How far over a body `tall` metres high is, `died` frames after it died**:
/// nought standing, one on its side. It goes slowly and then all at once, a
/// tall one slower than a short one, and rocks once as it lands.
pub fn toppled(died: f32, tall: f32) -> f32 {
    let span = 16.0 + 18.0 * tall.max(0.1).sqrt();
    let t = died / span;
    if t < 1.0 {
        return t * t * (3.0 - t) * 0.5;
    }
    let after = (t - 1.0) * 3.0;
    1.0 - 0.07 * (after * std::f32::consts::PI).sin().abs() * (-2.5 * after).exp()
}

/// Nought to one, eased at both ends.
fn eased(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

type P = [f32; 3];

/// A vector of the simulation's as the drawing's.
fn three(v: sim::V3) -> P {
    let f = |x: Fx| x.raw() as f32 / 65536.0;
    [f(v.x), f(v.y), f(v.z)]
}

fn back(v: P) -> sim::V3 {
    let x = |k: f32| Fx::from_raw((k * 65536.0) as i32);
    sim::V3::new(x(v[0]), x(v[1]), x(v[2]))
}

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn times(a: P, k: f32) -> P {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: P) -> P {
    times(v, 1.0 / dot(v, v).sqrt().max(1e-6))
}

/// The lowest and highest a box reaches.
fn ends(b: &world::PartBox) -> (f32, f32) {
    let (x, y, z) = (three(b.axes[0]), three(b.axes[1]), three(b.axes[2]));
    let half = three(b.half);
    let reach = x[1].abs() * half[0] + y[1].abs() * half[1] + z[1].abs() * half[2];
    let at = three(b.centre)[1];
    (at - reach, at + reach)
}

/// How far a box reaches up or down from its middle.
fn reach(b: &world::PartBox) -> f32 {
    let (lo, hi) = ends(b);
    (hi - lo) * 0.5
}

fn span(boxes: &[world::PartBox]) -> (f32, f32) {
    boxes
        .iter()
        .map(ends)
        .fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// How far a box reaches below its centre during a roll of at most 90°.
/// Opposite corners give the same absolute height. A corner reaches its
/// greatest height at one end or as it crosses the vertical through the axis.
fn roll_reach(b: &world::PartBox, across: P, angle: f32) -> f32 {
    let (s, c) = angle.sin_cos();
    let half = three(b.half);
    let [x, y, z] = std::array::from_fn(|i| times(three(b.axes[i]), half[i]));
    let mut reach = 0.0f32;
    for xy in [add(x, y), sub(x, y)] {
        for corner in [add(xy, z), sub(xy, z)] {
            let up = corner[1];
            let out = dot(corner, across);
            let end = up * c - out * s;
            let end_out = up * s + out * c;
            let peak = if out * end_out < 0.0 {
                (up * up + out * out).sqrt()
            } else {
                up.abs().max(end.abs())
            };
            reach = reach.max(peak);
        }
    }
    reach
}

/// A box of a limb: a leg, an arm or a claw. The mass at its hip is the
/// trunk's to carry.
fn limb(name: &str) -> bool {
    let station = ["fore.", "midfore.", "midhind.", "hind."]
        .iter()
        .any(|p| name.starts_with(p));
    // A long trunk's own pairs: `t0.l`, `t3.r.foot`.
    let along = name
        .strip_prefix('t')
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()));
    (station || along) && !name.ends_with(".root")
}

/// A box of the head and what it wears.
fn headed(name: &str) -> bool {
    ["head", "horn", "tusk", "jaw", "frill", "crest"]
        .iter()
        .any(|h| name.starts_with(h))
}

/// **A box of the trunk**: what a falling body is, as against what hangs from
/// it (limbs, the masses at their roots, neck and head, tail, wings, and
/// what it wears for show). A limbless body's `neck1` on are its trunk.
pub fn trunk_box(name: &str) -> bool {
    !(limb(name)
        || headed(name)
        || name == "neck"
        || name.ends_with(".root")
        || name.starts_with("tail")
        || name.starts_with("wing")
        || name.starts_with("look."))
}

/// **A body going down**: the line it rolls about, how far over it goes and
/// how far along each of its parts is.
#[derive(Clone, Copy)]
struct Going {
    /// A point of the line, and the two level ways along and across it.
    on: P,
    along: P,
    across: P,
    /// The angle it is at, and the one it ends at, signed.
    now: f32,
    last: f32,
    /// How far the trunk is along its way down.
    down: f32,
    /// What brings the trunk, rolled over, to rest on the floor.
    settle: f32,
}

impl Going {
    /// A direction, rolled by `angle`: up goes toward the side it is knocked.
    fn roll(&self, v: P, angle: f32) -> P {
        let (s, c) = angle.sin_cos();
        let (a, o, u) = (dot(v, self.along), dot(v, self.across), v[1]);
        let (o, u) = (o * c + u * s, u * c - o * s);
        add(
            add(times(self.along, a), times(self.across, o)),
            [0.0, u, 0.0],
        )
    }

    /// Where a point of the standing body carried by the trunk is now. Its
    /// height goes straight from where it stood to where it will lie, so it
    /// only ever comes down, and never ends above where it stood.
    fn carried(&self, p: P) -> P {
        let rel = sub(p, self.on);
        let mut at = add(self.on, self.roll(rel, self.now));
        let lies = self.on[1] + self.roll(rel, self.last)[1] + self.settle;
        at[1] = p[1] + (lies.min(p[1]) - p[1]) * self.down;
        at
    }
}

/// `v` turned the way that takes the unit `from` to the unit `to`.
fn swung(v: P, from: P, to: P) -> P {
    let axis = cross(from, to);
    let (s, c) = (dot(axis, axis).sqrt(), dot(from, to));
    if s < 1e-5 {
        return v;
    }
    let k = times(axis, 1.0 / s);
    add(
        add(times(v, c), times(cross(k, v), s)),
        times(k, dot(k, v) * (1.0 - c)),
    )
}

/// The way a limp limb would hang: it does not stick up into the air for
/// having been rolled there.
fn slack(way: P) -> P {
    if way[1] <= 0.0 {
        return way;
    }
    unit([way[0], way[1] * 0.15, way[2]])
}

/// A limp segment from `joint`, `length` long, that would go the way `way`:
/// laid along the floor where it would go under it. `spare` is the way it
/// goes where `way` is straight down.
fn laid(joint: P, way: P, length: f32, least: f32, spare: P) -> P {
    let lowest = ((least - joint[1]) / length.max(1e-3)).min(0.9);
    if way[1] >= lowest {
        return way;
    }
    // Toward the spare way by as much as it is lifted, so it turns there
    // smoothly and never flips.
    let lift = lowest - way[1];
    let level = add(
        [way[0], 0.0, way[2]],
        times([spare[0], 0.0, spare[2]], lift * 0.6),
    );
    let level = times(unit(level), (1.0 - lowest * lowest).max(0.0).sqrt());
    [level[0], lowest, level[2]]
}

/// Put a box of a limb where its segment went: from `was` going `old`, to
/// `now` going `new`.
fn moved(b: &mut world::PartBox, was: P, old: P, now: P, new: P) {
    let c = add(now, swung(sub(three(b.centre), was), old, new));
    b.centre = back(c);
    for a in b.axes.iter_mut() {
        *a = back(swung(three(*a), old, new));
    }
}

/// How far a knee folds as a leg gives, radians.
const FOLD: f32 = 1.1;

/// How long a fall takes, frames, for a body `tall` metres high.
fn fall_of(tall: f32) -> f32 {
    (16.0 + 18.0 * tall.max(0.1).sqrt()) * 2.0 / 3.0
}

/// How far on to its side a body lies at most, radians (50 degrees, not 90).
const LIES_AT: f32 = 0.87;
/// The steps it is tried in, from `LIES_AT` down.
const LIE_STEPS: usize = 13;

/// How much of the way the trunk is gone, the head with it, by the end of the
/// blow itself: the knees give at once, and then the weight goes.
const BUCKLE: f32 = 0.24;

/// **The fall on dry ground**, `t` frames in (a heavy body's frames are
/// longer). The knees go at once and the trunk comes down on to its side,
/// the neck and head after it; the limbs are limp, and lie along the floor
/// where they would go under it, so that nothing holds the body up. A body
/// too wide to go on to its side without rising lists as far as it can and
/// lies on its belly. Nothing is squashed.
fn lay_down(
    boxes: &mut [world::PartBox],
    t: f32,
    buckled: f32,
    floor: f32,
    along: P,
    side: f32,
    rebound: bool,
) {
    let n = boxes.len().min(MAX_PARTS);
    let (low, high) = span(boxes);
    let whole = fall_of(high - low);
    let x = t / whole;
    // Down faster and faster, but moving from the first frame.
    let mut down = BUCKLE * buckled + (1.0 - BUCKLE) * (0.35 * x + 0.65 * x * x).min(1.0);
    if x > 1.0 && rebound {
        // A short bounce as it lands.
        let after = ((x - 1.0) * 3.0 * 1.2).max(0.0);
        let rebound = (after * std::f32::consts::PI).sin().abs() * (-2.5 * after).exp();
        down = 1.0 - 0.06 * rebound;
    }
    let head_down = 0.5 * buckled + 0.5 * eased((x - 0.4) / 0.8);
    let give = 0.5 * buckled + 0.5 * eased(x);

    let mut on = [0.0f32; 3];
    let mut count = 0.0f32;
    for b in boxes[..n].iter().filter(|b| trunk_box(b.name)) {
        on = add(on, three(b.centre));
        count += 1.0;
    }
    if count == 0.0 {
        return;
    }
    let on = times(on, 1.0 / count);
    let across = [-along[2], 0.0, along[0]];
    let mut going = Going {
        on,
        along,
        across,
        now: 0.0,
        last: 0.0,
        down: 0.0,
        settle: 0.0,
    };
    // As far on to its side as it can go with no part of the trunk ending
    // higher than it stood, and no further than `LIES_AT`: a body rolled the
    // whole quarter turn shows the camera nothing but its edge (a thin
    // sliver), so it lies tilted, flank and back both in view.
    // A trunk too square to lie tilted without a corner rising goes the whole
    // quarter turn, which is the same body on its side, and only then flat.
    let tilts = (1..=LIE_STEPS)
        .rev()
        .map(|s| s as f32 * LIES_AT / LIE_STEPS as f32);
    for angle in tilts.chain([std::f32::consts::FRAC_PI_2, 0.0]) {
        let angle = side * angle;
        let mut bottom = f32::MAX;
        for b in boxes[..n].iter().filter(|b| trunk_box(b.name)) {
            let mut turned = *b;
            for a in turned.axes.iter_mut() {
                *a = back(going.roll(three(*a), angle));
            }
            let at = going.roll(sub(three(b.centre), on), angle)[1];
            bottom = bottom.min(on[1] + at - reach(&turned));
        }
        let settle = floor - bottom;
        let rises = boxes[..n].iter().filter(|b| trunk_box(b.name)).any(|b| {
            let p = three(b.centre);
            on[1] + going.roll(sub(p, on), angle)[1] + settle > p[1] + 0.01
        });
        going.last = angle;
        going.settle = settle;
        if !rises {
            break;
        }
    }
    going.down = down;
    going.now = going.last * down;

    let standing: [world::PartBox; MAX_PARTS] =
        std::array::from_fn(|i| if i < n { boxes[i] } else { boxes[0] });
    // The head's own drop to the floor, the same for all of it, so it stays
    // one head.
    let mut head_room = f32::MAX;
    for b in standing[..n].iter().filter(|b| headed(b.name)) {
        let p = three(b.centre);
        let lies = on[1] + going.roll(sub(p, on), going.last)[1] + going.settle;
        let mut turned = *b;
        for a in turned.axes.iter_mut() {
            *a = back(going.roll(three(*a), going.last));
        }
        head_room = head_room.min(lies.min(p[1]) - reach(&turned) - floor);
    }
    let head_room = if head_room == f32::MAX {
        0.0
    } else {
        head_room.max(0.0)
    };
    let from_trunk = |b: &world::PartBox| {
        let d = sub(three(b.centre), on);
        dot(d, d)
    };
    // What shows on the head goes with it.
    let worn_on_head = |b: &world::PartBox| {
        let near = standing[..n]
            .iter()
            .filter(|o| !o.name.starts_with("look.") && !limb(o.name))
            .min_by(|p, q| {
                let d = |o: &world::PartBox| {
                    let v = sub(three(o.centre), three(b.centre));
                    dot(v, v)
                };
                d(p).total_cmp(&d(q))
            });
        near.is_some_and(|o| headed(o.name))
    };
    let necks = standing[..n].iter().filter(|b| b.name == "neck").count();

    for (i, b) in boxes[..n].iter_mut().enumerate() {
        if limb(standing[i].name) {
            continue;
        }
        let p = three(b.centre);
        let mut at = going.carried(p);
        // Both end poses can clear the floor while the corner between them
        // cannot. Leave that section flat and let the rest fold over it.
        let trunk = trunk_box(b.name);
        let grounded = trunk && floor + roll_reach(b, across, going.last) > p[1];
        if !grounded {
            for a in b.axes.iter_mut() {
                *a = back(going.roll(three(*a), going.now));
            }
        }
        let share = if headed(b.name) || (b.name.starts_with("look.") && worn_on_head(&standing[i]))
        {
            1.0
        } else if b.name == "neck" {
            let nearer = standing[..n]
                .iter()
                .filter(|o| o.name == "neck" && from_trunk(o) < from_trunk(&standing[i]))
                .count();
            (nearer + 1) as f32 / (necks + 1) as f32
        } else {
            0.0
        };
        at[1] -= head_room * share * head_down;
        // The trunk never dips under as it turns: no lower than the most it
        // will yet reach down, which only shrinks as it goes.
        if trunk {
            let yet = if grounded {
                reach(b)
            } else {
                roll_reach(b, across, going.last - going.now)
            };
            at[1] = at[1].max((floor + yet).min(p[1]));
        }
        b.centre = back(at);
        // Nothing goes under the floor. The trunk is left to its own way
        // down: it is what everything else hangs from.
        if !trunk {
            let under = floor.min(ends(&standing[i]).0) - ends(b).0;
            if under > 0.0 {
                b.centre = back(add(three(b.centre), [0.0, under, 0.0]));
            }
        }
    }

    // The limbs: from where each hip has been carried, segment by segment,
    // each swinging from how it stood to how it will lie.
    let done = Going {
        now: going.last,
        down: 1.0,
        ..going
    };
    let swing = give;
    // No limb swings more than a quarter turn: past that the straight way
    // between the two passes through nothing, and it snapped across.
    let toward = |old: P, end: P| {
        let back = dot(old, end).min(0.0);
        let end = unit(sub(end, times(old, back)));
        unit(add(times(old, 1.0 - swing), times(end, swing)))
    };
    for i in 0..n {
        let upper = standing[i];
        if !limb(upper.name) || upper.name.ends_with(".lower") || upper.name.ends_with(".foot") {
            continue;
        }
        let part = |end: &str| {
            standing[..n]
                .iter()
                .position(|o| o.name.strip_prefix(upper.name) == Some(end))
        };
        // Its two ends: the hip is the one nearer the trunk.
        let tips = |b: &world::PartBox| {
            let (c, a) = (three(b.centre), times(three(b.axes[0]), three(b.half)[0]));
            [add(c, a), sub(c, a)]
        };
        let near = |to: P, [a, b]: [P; 2]| {
            let d = |p: P| dot(sub(p, to), sub(p, to));
            if d(a) <= d(b) { (a, b) } else { (b, a) }
        };
        let (hip, knee) = near(on, tips(&upper));
        let knee_way = if upper.name.contains("hind") {
            1.0
        } else {
            -1.0
        };
        let fold = |v: P, angle: f32| {
            let (s, c) = angle.sin_cos();
            let a = dot(v, along);
            let (a2, u2) = (a * c - v[1] * s, a * s + v[1] * c);
            add(add(v, times(along, a2 - a)), [0.0, u2 - v[1], 0.0])
        };
        let spare = times(along, knee_way);
        let old = unit(sub(knee, hip));
        let length = dot(sub(knee, hip), sub(knee, hip)).sqrt();
        let thick = three(upper.half)[1].min(three(upper.half)[2]);
        let least = (floor + thick).min(knee[1]);
        let raise = (floor + thick).min(hip[1]);
        let mut hip_now = going.carried(hip);
        hip_now[1] = hip_now[1].max(raise);
        let mut hip_end = done.carried(hip);
        hip_end[1] = hip_end[1].max(raise);
        let want = slack(going.roll(fold(old, knee_way * FOLD), going.last));
        let end = unit(laid(hip_end, want, length, least, spare));
        // No higher than it stood: dying lifts no leg that stands low.
        // Swung there; what would be under the floor is raised below.
        let new = toward(old, end);
        moved(&mut boxes[i], hip, old, hip_now, new);
        let Some(l) = part(".lower") else {
            continue;
        };
        let (top, ankle) = near(knee, tips(&standing[l]));
        // The shin's top rides on the thigh: their boxes need not meet end
        // to end.
        let upper_old = unit(sub(knee, hip));
        let knee_now = add(hip_now, swung(sub(top, hip), upper_old, new));
        let knee_end = add(hip_end, swung(sub(top, hip), upper_old, end));
        let old = unit(sub(ankle, top));
        let length = dot(sub(ankle, top), sub(ankle, top)).sqrt();
        let thick = three(standing[l].half)[1].min(three(standing[l].half)[2]);
        let least = (floor + thick).min(ankle[1]);
        let want = slack(going.roll(fold(old, -knee_way * FOLD), going.last));
        let end = unit(laid(knee_end, want, length, least, times(spare, -1.0)));
        let new = toward(old, end);
        moved(&mut boxes[l], top, old, knee_now, new);
        if let Some(f) = part(".foot") {
            let ankle_now = add(knee_now, times(new, length));
            moved(&mut boxes[f], ankle, old, ankle_now, new);
            let under = floor.min(ends(&standing[f]).0) - ends(&boxes[f]).0;
            if under > 0.0 {
                let c = add(three(boxes[f].centre), [0.0, under, 0.0]);
                boxes[f].centre = back(c);
            }
        }
    }
    // Nor does any of a limb.
    for (b, stood) in boxes[..n].iter_mut().zip(&standing) {
        let under = floor.min(ends(stood).0) - ends(b).0;
        if limb(stood.name) && under > 0.0 {
            b.centre = back(add(three(b.centre), [0.0, under, 0.0]));
        }
    }
}

/// Lighting follows the actual pose and contact clock.
pub fn slackness(s: world::Spent) -> (f32, f32) {
    let (body, head) = world::contact::slackness(s);
    (body.to_f32_for_render(), head.to_f32_for_render())
}

/// **A dead creature's fall**, laid over the standing body the simulation
/// gives (`world::boxes`). On dry ground its knees go at once and it comes
/// down on to its side, the way it was knocked, the neck and head last
/// ([`lay_down`]); a heavy one is slower. One that held a wall or a roof
/// drops to the floor as it goes; a swimmer rolls belly up, and floats if it
/// is small or sinks to the bed if it is big. Nothing strikes a carcass, so
/// the fall is the drawing's alone. A pure function of the record.
pub fn fall(l: &world::Live, ground: &dyn Place, boxes: &mut [world::PartBox]) {
    if let Some(phase) = l.tumble() {
        thrown(l, phase, ground, boxes);
        return;
    }
    let Some(died) = l.died() else { return };
    if boxes.is_empty() {
        return;
    }
    let f = |x: Fx| x.raw() as f32 / 65536.0;
    let (low, high) = span(boxes);
    let tall = high - low;
    let mass = f(world::genome_of(l.kind as usize).sliders.mass);
    let t = died as f32 / (0.8 + 0.5 * mass);
    let floor = f(ground.top(l.pos().x, l.pos().z, l.pos().y));
    let water = ground
        .water_column(l.pos())
        .map(|(top, bed)| (f(top), f(bed)));
    let face = f(l.facing()) * std::f32::consts::TAU;
    let way = f(l.knocked()) * std::f32::consts::TAU;
    let along = [face.cos(), 0.0, face.sin()];
    let side = if (way - face).sin() >= 0.0 { 1.0 } else { -1.0 };
    if let Some((surface, bed)) = water.filter(|&(s, _)| s > low + tall * 0.5) {
        afloat(boxes, t, surface, bed.min(low), along, side, false);
        return;
    }
    // Let go of a wall or a roof, it drops as it goes.
    let aloft = low - floor > 0.5;
    if aloft {
        let fallen = drop_of(died as f32).min(low - floor);
        for b in boxes.iter_mut() {
            b.centre = back(add(three(b.centre), [0.0, -fallen, 0.0]));
        }
    }
    // Sharp: over in an eighth of a second.
    let left = 1.0 - (died as f32 / 8.0).min(1.0);
    let buckled = eased(1.0 - left);
    lay_down(
        boxes,
        t,
        buckled,
        if aloft { floor } else { low },
        along,
        side,
        true,
    );
}

/// Frames a thrown animal lies for: the fighter's prone window and half the
/// air lock of the strength it was thrown with (`state::impact::thrown_lying`,
/// which the view cannot call; `tests/thrown.rs` holds the two together).
pub fn lying_frames(strength: u8) -> f32 {
    use sim::oven::{self, Scalar};
    let lock = (oven::scalar(Scalar::ImpactLock)
        + i32::from(strength) * oven::scalar(Scalar::ImpactOctave) / 8)
        .clamp(1, sim::TICK_HZ as i32);
    (oven::scalar(Scalar::ImpactProne).max(1) + lock / 2) as f32
}

/// Frames a thrown animal takes to stand (`ImpactRise`).
pub fn rising_frames() -> f32 {
    use sim::oven::{self, Scalar};
    oven::scalar(Scalar::ImpactRise).max(1) as f32
}

/// `v` turned about the unit `axis` by `angle` (Rodrigues).
fn spun(v: P, axis: P, angle: f32) -> P {
    let (s, c) = angle.sin_cos();
    add(
        add(times(v, c), times(cross(axis, v), s)),
        times(axis, dot(axis, v) * (1.0 - c)),
    )
}

/// **A small animal a blow has thrown** (`Live::tumble`), laid over the
/// standing body the simulation gives: the fighter's fall, in three phases,
/// and a pure function of the record, so a rollback cannot pop it. It is not
/// the death pose: its eyes stay open, nothing fades or sinks, and it gets up.
///
/// - **Air**: the body pitches about its own across axis by its vertical
///   speed (nose up rising, nose down falling) and turns over the more, the
///   harder it was thrown, capped; the pitch is eased in over the body's own
///   height off the floor, so it leaves the floor and lands level.
/// - **Floor**: the death's lay-down, in the death's mass-scaled time, on to
///   its side and lying there; afloat in water, on its side.
/// - **Rise**: that lay-down run back over `ImpactRise`, to exactly standing.
fn thrown(l: &world::Live, phase: world::Tumble, ground: &dyn Place, boxes: &mut [world::PartBox]) {
    if boxes.is_empty() {
        return;
    }
    let f = |x: Fx| x.raw() as f32 / 65536.0;
    let (low, high) = span(boxes);
    let tall = high - low;
    let mass = f(world::genome_of(l.kind as usize).sliders.mass);
    let per = 0.8 + 0.5 * mass;
    let strength = l.tumble_strength();
    let floor = f(ground.top(l.pos().x, l.pos().z, l.pos().y));
    let face = f(l.facing()) * std::f32::consts::TAU;
    let way = f(l.knocked()) * std::f32::consts::TAU;
    let along = [face.cos(), 0.0, face.sin()];
    let across = [-along[2], 0.0, along[0]];
    let side = if (way - face).sin() >= 0.0 { 1.0 } else { -1.0 };
    let water = ground
        .water_column(l.pos())
        .map(|(top, bed)| (f(top), f(bed)))
        .filter(|&(s, _)| s > low + tall * 0.5);
    let total_rise = rising_frames();
    let total_lie = lying_frames(strength);
    match phase {
        world::Tumble::Air(frames) => {
            let vy = (l.wall as i16) as f32 / 512.0;
            // Level on the floor, whole by a little over its own height.
            let off = (low - floor).max(0.0);
            let ease = eased(off / (0.6 * tall + 0.2));
            let hard = strength as f32 / 63.0;
            let pitch = (vy * 0.14).clamp(-0.9, 0.9);
            let over = (frames as f32 * (0.02 + 0.05 * hard)).min(0.3 + 0.9 * hard);
            // Thrown along the way it faces, it dives; against it, it rears.
            let with = if dot(along, [way.cos(), 0.0, way.sin()]) >= 0.0 {
                -1.0
            } else {
                1.0
            };
            let angle = ease * (pitch + with * over * ease);
            let mut on = [0.0f32; 3];
            for b in boxes.iter() {
                on = add(on, three(b.centre));
            }
            let on = times(on, 1.0 / boxes.len() as f32);
            for b in boxes.iter_mut() {
                b.centre = back(add(on, spun(sub(three(b.centre), on), across, angle)));
                for a in b.axes.iter_mut() {
                    *a = back(spun(three(*a), across, angle));
                }
            }
            // Never into the floor.
            let under = floor - span(boxes).0;
            if under > 0.0 {
                for b in boxes.iter_mut() {
                    b.centre = back(add(three(b.centre), [0.0, under, 0.0]));
                }
            }
        }
        world::Tumble::Floor(left) => {
            let since = (total_lie - left as f32).max(0.0);
            let t = since / per;
            if let Some((surface, bed)) = water {
                afloat(boxes, t, surface, bed.min(low), along, side, true);
            } else {
                let buckled = eased(since / 8.0);
                lay_down(boxes, t, buckled, low, along, side, true);
            }
        }
        world::Tumble::Rise(left) => {
            let s = (left as f32 / total_rise).clamp(0.0, 1.0);
            if let Some((surface, bed)) = water {
                let t = total_lie / per * s;
                afloat(boxes, t, surface, bed.min(low), along, side, true);
            } else {
                // The lay-down run back, from where the floor left it.
                let whole = fall_of(tall);
                lay_down(boxes, 1.2 * whole * s, eased(s), low, along, side, false);
            }
        }
    }
}

/// A swimmer's death: belly up, then up to the surface if it is small and
/// down to the bed if it is big.
fn afloat(
    boxes: &mut [world::PartBox],
    t: f32,
    surface: f32,
    bed: f32,
    along: P,
    side: f32,
    thrown: bool,
) {
    let (low, high) = span(boxes);
    let tall = high - low;
    let whole = fall_of(tall);
    let over = toppled(t * 1.5, tall);
    let mut on = [0.0f32; 3];
    for b in boxes.iter() {
        on = add(on, three(b.centre));
    }
    let on = times(on, 1.0 / boxes.len() as f32);
    let going = Going {
        on,
        along,
        across: [-along[2], 0.0, along[0]],
        // Dead, it rolls belly up; thrown, only on to its side.
        now: side * over * std::f32::consts::PI * if thrown { 0.5 } else { 1.0 },
        last: 0.0,
        down: 0.0,
        settle: 0.0,
    };
    for b in boxes.iter_mut() {
        b.centre = back(add(on, going.roll(sub(three(b.centre), on), going.now)));
        for a in b.axes.iter_mut() {
            *a = back(going.roll(three(*a), going.now));
        }
    }
    let now = span(boxes);
    // A small one floats with its back out.
    let to = if tall < 1.2 || thrown {
        surface - (now.1 - now.0) * 0.6
    } else {
        bed
    };
    let rest = low + (to - low) * eased((t - 6.0) / (whole + 60.0 * tall));
    for b in boxes.iter_mut() {
        b.centre = back(add(three(b.centre), [0.0, rest - now.0, 0.0]));
    }
}

/// **A stone creature's attack, as the floor markers draw it**
/// (`sim::breed::stone`, `game::beast::signs`): up to two [`Telegraph`]s,
/// the same shape a species' windup is drawn from, so the markers that tell a
/// bite tell a stamp, a crack and a hurl.
///
/// - **Stamp**: the disc that shivers (a fighter moving on it staggers), and
///   inside it the centre the slab comes up at, which turns red when it does.
/// - **Crack**: the line, from the body outward, filling along its length.
/// - **Hurl**: the landing mark, and the lane the slab crosses to it.
///
/// What is drawn is what is tested: the sizes are the cue's, which are the
/// hit's (`stone::hit`, `strike::hit_on`).
pub fn stone_marks(cue: &sim::breed::stone::Cue) -> [Option<sim::monster::Telegraph>; 2] {
    use sim::breed::stone::Attack;
    use sim::fixed::Fx;
    use sim::math::V3;
    use sim::monster::Telegraph;
    let tell = |anchor: V3, radius: Fx, along: V3, sweep: Fx, live: bool| Telegraph {
        kind: u8::MAX,
        anchor,
        radius,
        low: Fx::ZERO,
        high: Fx::ZERO,
        along,
        sweep,
        progress: cue.progress,
        live,
    };
    let east = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    match cue.attack {
        Attack::Stamp => {
            let field = cue
                .field
                .filter(|_| !cue.live)
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, false));
            let core = cue
                .core
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, cue.live));
            [field, core]
        }
        Attack::Crack => [
            cue.line
                .map(|l| tell(l.from, l.half, l.dir, l.length, cue.live)),
            None,
        ],
        Attack::Hurl => [
            cue.field
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, cue.live)),
            cue.line
                .map(|l| tell(l.from, l.half, l.dir, l.length, cue.live)),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::breed::stone::{Attack, Cue, Line};
    use sim::fixed::Fx;
    use sim::math::V3;

    #[test]
    fn a_grounded_segment_stays_flat_while_its_sail_falls() {
        let base = world::PartBox {
            centre: back([0.0, 0.25, 0.0]),
            axes: [
                back([1.0, 0.0, 0.0]),
                back([0.0, 1.0, 0.0]),
                back([0.0, 0.0, 1.0]),
            ],
            half: back([0.5, 0.25, 0.25]),
            name: "segment",
        };
        let sail = world::PartBox {
            centre: back([0.0, 0.75, 0.0]),
            half: back([0.5, 0.25, 0.0625]),
            name: "sail",
            ..base
        };
        for side in [-1.0, 1.0] {
            for frame in 0..=60 {
                let mut body = [base, sail];
                let t = frame as f32;
                lay_down(
                    &mut body,
                    t,
                    eased(t / 8.0),
                    0.0,
                    [1.0, 0.0, 0.0],
                    side,
                    true,
                );
                assert!(span(&body).0 >= -0.0001);
                assert_eq!(body[0].centre.y, base.centre.y);
                if frame == 60 {
                    assert!(three(body[1].centre)[2] * side > 0.24);
                    assert!(three(body[1].centre)[1] < 0.26);
                }
            }
        }
    }

    fn cue(attack: Attack) -> Cue {
        let p = V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO);
        Cue {
            attack,
            frame: 10,
            progress: Fx::ratio(1, 2),
            live: false,
            field: (attack != Attack::Crack).then_some((p, Fx::from_int(2))),
            core: (attack == Attack::Stamp).then_some((p, Fx::ONE)),
            line: (attack != Attack::Stamp).then_some(Line {
                from: V3::ZERO,
                dir: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                length: Fx::from_int(6),
                half: Fx::ratio(1, 2),
            }),
            slab: None,
        }
    }

    #[test]
    fn each_attack_marks_the_floor_in_its_own_shape() {
        let stamp = stone_marks(&cue(Attack::Stamp));
        assert!(stamp[0].is_some() && stamp[1].is_some());
        assert_eq!(stamp[0].unwrap().sweep, Fx::ZERO);
        let crack = stone_marks(&cue(Attack::Crack));
        assert!(crack[0].unwrap().sweep > Fx::ZERO && crack[1].is_none());
        let hurl = stone_marks(&cue(Attack::Hurl));
        assert!(hurl[0].unwrap().sweep == Fx::ZERO && hurl[1].unwrap().sweep > Fx::ZERO);
        // When the blow is out the stamp's disc is gone and its centre is red.
        let mut live = cue(Attack::Stamp);
        live.live = true;
        let m = stone_marks(&live);
        assert!(m[0].is_none() && m[1].unwrap().live);
    }
}

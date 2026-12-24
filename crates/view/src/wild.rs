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
//! **A swarm is hit anywhere it is, with one health.** The members are drawn;
//! a blow is tested against balls over the whole of the ground they are spread
//! on ([`sim::breed::world::balls`]), so a member is never killed alone and a swarm that dies stops being
//! drawn as many ([`sim::breed::world::swarm_of`]).

use sim::Fx;
use sim::beast::MAX_PARTS;
use sim::breed::place::Place;
use sim::breed::world::{self, SWARM_TOTAL};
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
            *m = Mite {
                at: [
                    p.x.raw() as f32 / 65536.0,
                    p.y.raw() as f32 / 65536.0,
                    p.z.raw() as f32 / 65536.0,
                ],
                yaw: heading + twist * 0.25,
                kind: kind as u8,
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

/// A vector of the simulation's as the drawing's.
fn three(v: sim::V3) -> [f32; 3] {
    let f = |x: Fx| x.raw() as f32 / 65536.0;
    [f(v.x), f(v.y), f(v.z)]
}

fn back(v: [f32; 3]) -> sim::V3 {
    let x = |k: f32| Fx::from_raw((k * 65536.0) as i32);
    sim::V3::new(x(v[0]), x(v[1]), x(v[2]))
}

/// The lowest and highest a box reaches.
fn ends(b: &world::PartBox) -> (f32, f32) {
    let (x, y, z) = (three(b.axes[0]), three(b.axes[1]), three(b.axes[2]));
    let half = three(b.half);
    let reach = x[1].abs() * half[0] + y[1].abs() * half[1] + z[1].abs() * half[2];
    let at = three(b.centre)[1];
    (at - reach, at + reach)
}

fn span(boxes: &[world::PartBox]) -> (f32, f32) {
    boxes
        .iter()
        .map(ends)
        .fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// How much of its hips' height a body loses as its legs give.
const GIVE: f32 = 0.55;

/// A leg that stands: its boxes, and where its hip is.
#[derive(Clone, Copy, Default)]
struct Leg {
    upper: usize,
    lower: usize,
    foot: Option<usize>,
    hip: [f32; 3],
    /// Which way its knee goes: a hind leg's forward, a fore leg's back.
    knee: f32,
}

/// **The legs give and fold**, `gone` of the way, and the body comes down
/// on them: each standing leg's thigh swings one way about its hip and its
/// shin the other about the knee, so the foot stays under it; the neck and
/// head come down after (`late` of the way), and nothing goes under the
/// floor it stood on. `along` is the way it faced.
fn give_way(boxes: &mut [world::PartBox], along: [f32; 3], gone: f32, late: f32) {
    let (low, high) = span(boxes);
    let tall = (high - low).max(0.1);
    let mut legs = [Leg::default(); 8];
    let mut n = 0;
    let named = |boxes: &[world::PartBox], stem: &str, end: &str| {
        boxes
            .iter()
            .position(|b| b.name.strip_prefix(stem) == Some(end))
    };
    for (i, b) in boxes.iter().enumerate() {
        let stem = b.name;
        let Some(lower) = named(boxes, stem, ".lower") else {
            continue;
        };
        let foot = named(boxes, stem, ".foot");
        let tip = foot.unwrap_or(lower);
        if ends(&boxes[tip]).0 - low > tall * 0.12 || n == legs.len() {
            continue;
        }
        // The hip is the upper end of the thigh.
        let (c, a) = (three(b.centre), three(b.axes[0]));
        let half = three(b.half)[0];
        let up = if a[1] >= 0.0 { half } else { -half };
        legs[n] = Leg {
            upper: i,
            lower,
            foot,
            hip: [c[0] + a[0] * up, c[1] + a[1] * up, c[2] + a[2] * up],
            knee: if stem.contains("hind") { 1.0 } else { -1.0 },
        };
        n += 1;
    }
    if n == 0 {
        return;
    }
    let legs = &legs[..n];
    let stood = legs.iter().map(|l| l.hip[1] - low).sum::<f32>() / n as f32;
    let drop = stood.max(0.0) * GIVE * gone;
    let late = stood.max(0.0) * GIVE * late;
    // Everything but the standing legs comes down, the head last.
    let mut held = [false; MAX_PARTS];
    for l in legs {
        held[l.upper] = true;
        held[l.lower] = true;
        if let Some(f) = l.foot {
            held[f] = true;
        }
    }
    for (i, b) in boxes.iter_mut().enumerate() {
        if i < MAX_PARTS && held[i] {
            continue;
        }
        let name = b.name;
        let by = if ["head", "horns", "jaw", "frill"]
            .iter()
            .any(|h| name.starts_with(h))
            || name.ends_with("crest")
        {
            late
        } else if name.starts_with("neck") {
            (drop + late) * 0.5
        } else {
            drop
        };
        let mut c = three(b.centre);
        let room = (ends(b).0 - low).max(0.0);
        c[1] -= by.min(room);
        b.centre = back(c);
    }
    // About the line across the body: a positive turn swings what hangs
    // forward.
    let turned = |v: [f32; 3], angle: f32| {
        let (s, c) = angle.sin_cos();
        let a = v[0] * along[0] + v[2] * along[2];
        let (a2, u2) = (a * c - v[1] * s, a * s + v[1] * c);
        [
            v[0] + along[0] * (a2 - a),
            u2,
            v[2] + along[2] * (a2 - a),
        ]
    };
    let swung = |b: &mut world::PartBox, pivot: [f32; 3], to: [f32; 3], angle: f32| {
        let c = three(b.centre);
        let r = turned([c[0] - pivot[0], c[1] - pivot[1], c[2] - pivot[2]], angle);
        b.centre = back([to[0] + r[0], to[1] + r[1], to[2] + r[2]]);
        for a in b.axes.iter_mut() {
            *a = back(turned(three(*a), angle));
        }
    };
    for l in legs {
        let height = (l.hip[1] - low).max(0.05);
        let left = ((height - drop) / height).clamp(0.3, 1.0);
        let fold = left.acos() * l.knee;
        // The knee: the thigh's other end.
        let c = three(boxes[l.upper].centre);
        let knee = [0, 1, 2].map(|k| 2.0 * c[k] - l.hip[k]);
        let hip = [l.hip[0], l.hip[1] - drop, l.hip[2]];
        swung(&mut boxes[l.upper], l.hip, hip, fold);
        let r = turned([0, 1, 2].map(|k| knee[k] - l.hip[k]), fold);
        let knee_now = [0, 1, 2].map(|k| hip[k] + r[k]);
        // The ankle: the shin's far end from the knee.
        let c = three(boxes[l.lower].centre);
        let ankle = [0, 1, 2].map(|k| 2.0 * c[k] - knee[k]);
        swung(&mut boxes[l.lower], knee, knee_now, -fold);
        if let Some(f) = l.foot {
            let r = turned([0, 1, 2].map(|k| ankle[k] - knee[k]), -fold);
            let c = three(boxes[f].centre);
            let mut to = [0, 1, 2].map(|k| c[k] + knee_now[k] + r[k] - ankle[k]);
            to[1] = to[1].max(low + c[1] - ends(&boxes[f]).0);
            boxes[f].centre = back(to);
        }
    }
}

/// **A dead creature's fall**, laid over the standing body the simulation
/// gives (`world::boxes`). Its legs give and fold and the body comes down on
/// them, the neck and head last; then it rolls on to its side about the line
/// it faced along, the way it was knocked, or, a wide one, spreads where it
/// sank. A heavy one is slower. One that held a wall or a roof drops to the
/// floor; a swimmer rolls belly up, and floats if it is small or sinks to the
/// bed if it is big. Nothing strikes a carcass, so the fall is the drawing's
/// alone. A pure function of the record.
pub fn fall(l: &world::Live, ground: &dyn Place, boxes: &mut [world::PartBox]) {
    let Some(died) = l.died() else { return };
    if boxes.is_empty() {
        return;
    }
    let f = |x: Fx| x.raw() as f32 / 65536.0;
    let (low, high) = span(boxes);
    let tall = high - low;
    let mass = f(world::genome_of(l.kind as usize).sliders.mass);
    let t = died as f32 / (0.8 + 0.5 * mass);
    let whole = 16.0 + 18.0 * tall.max(0.1).sqrt();
    let floor = f(ground.top(l.pos().x, l.pos().z, l.pos().y));
    let surface = ground.water(l.pos().x, l.pos().z).map(f);
    let swims = surface.is_some_and(|s| s > low + tall * 0.5);
    let aloft = !swims && low - floor > 0.5 && surface.is_none();
    let face = f(l.facing()) * std::f32::consts::TAU;
    if !swims && !aloft {
        give_way(
            boxes,
            [face.cos(), 0.0, face.sin()],
            eased(t / (whole * 0.6)),
            eased((t - whole * 0.3) / (whole * 0.8)),
        );
    }
    // Over once the legs have gone; a swimmer or a falling one at once.
    let t = if swims || aloft {
        t
    } else {
        (t - whole * 0.35).max(0.0)
    };
    let over = toppled(t, tall);
    // Which side: the one it was knocked toward.
    let way = f(l.knocked()) * std::f32::consts::TAU;
    let along = [face.cos(), 0.0, face.sin()];
    let side = if (way - face).sin() >= 0.0 { 1.0 } else { -1.0 };
    // A swimmer goes belly up.
    let turns = if swims { 2.0 } else { 1.0 };
    let (s, c) = (side * over * turns * std::f32::consts::FRAC_PI_2).sin_cos();
    // About `along`: up goes toward the side it is knocked to.
    let across = [-along[2], 0.0, along[0]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let roll = |v: [f32; 3]| {
        let (a, o, u) = (dot(v, along), dot(v, across), v[1]);
        let (o, u) = (o * c + u * s, u * c - o * s);
        [
            along[0] * a + across[0] * o,
            u,
            along[2] * a + across[2] * o,
        ]
    };
    let mut foot = three(l.pos());
    if swims {
        // About its own middle, not its feet.
        foot[1] = (low + high) * 0.5;
    }
    // How high it would lie on its side, each box turned a quarter over: the
    // width of it. One wider than nine tenths of its height does not go over,
    // it would lie propped on the ends of its legs: they give way under it.
    let wide = {
        let ends = |b: &world::PartBox| {
            let at = dot(three(b.centre), across);
            let reach = (0..3)
                .zip([b.half.x, b.half.y, b.half.z])
                .map(|(k, h)| dot(three(b.axes[k]), across).abs() * f(h))
                .sum::<f32>();
            (at - reach, at + reach)
        };
        let (a, b) = boxes
            .iter()
            .map(ends)
            .fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        b - a
    };
    if wide > tall * 0.9 && !swims {
        let flat = 1.0 - 0.75 * over;
        let unit = |v: [f32; 3]| {
            let n = dot(v, v).sqrt().max(1e-4);
            [v[0] / n, v[1] / n, v[2] / n]
        };
        for b in boxes.iter_mut() {
            let a = three(b.axes[0]);
            let up = three(b.axes[2]);
            let a = unit([a[0], a[1] * flat, a[2]]);
            let d = dot(up, a);
            let up = unit([up[0] - a[0] * d, up[1] - a[1] * d, up[2] - a[2] * d]);
            // Across, on the side it was.
            let turned = [
                up[1] * a[2] - up[2] * a[1],
                up[2] * a[0] - up[0] * a[2],
                up[0] * a[1] - up[1] * a[0],
            ];
            let k = dot(turned, three(b.axes[1])).signum();
            b.axes = [
                back(a),
                back([turned[0] * k, turned[1] * k, turned[2] * k]),
                back(up),
            ];
            let reach = f(b.axes[0].y).abs() * f(b.half.x)
                + f(b.axes[1].y).abs() * f(b.half.y)
                + f(b.axes[2].y).abs() * f(b.half.z);
            let mut c = three(b.centre);
            c[1] = low + ((c[1] - low) * flat).max(reach * over);
            b.centre = back(c);
        }
    } else {
        for b in boxes.iter_mut() {
            let p = three(b.centre);
            let r = roll([p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]]);
            b.centre = back([r[0] + foot[0], r[1] + foot[1], r[2] + foot[2]]);
            for a in b.axes.iter_mut() {
                *a = back(roll(three(*a)));
            }
        }
    }
    // On the ground: as low as it stood, or down on to what is under it.
    let now = span(boxes);
    let rest = if let (true, Some(surface)) = (swims, surface) {
        // A small one floats with its back out, a big one goes down.
        let to = if tall < 1.2 {
            surface - (now.1 - now.0) * 0.6
        } else {
            floor
        };
        low + (to - low) * eased((t - whole * 0.5) / (60.0 + 60.0 * tall))
    } else if aloft {
        (low - drop_of(died as f32)).max(floor)
    } else {
        low
    };
    let lift = Fx::from_raw(((rest - now.0) * 65536.0) as i32);
    for b in boxes.iter_mut() {
        b.centre.y = b.centre.y.add(lift);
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

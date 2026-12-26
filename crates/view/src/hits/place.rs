//! **Where a blow met a body, and which way it went**: what the struck body's
//! reaction starts from (`game::hitfx`), and the numbers may.
//!
//! Read off the snapshot. **A swing by one standing** meets the part nearest
//! where the blade goes, never higher than just over their head. **A thing
//! standing or lying on the ground** meets the body low, where it is. **A
//! thing in flight, or a blow from the air**, meets the first part on a line
//! to the creature's middle. Drawing only; nothing is decided by it.

use crate::bars::{self, BRED_AT};
use crate::hits::{By, FIGHTERS_AT, fighter};
use sim::World;
use sim::beast::MAX_PARTS;
use sim::breed::world::{self, PartBox};
use sim::effects::EffectKind;

/// A blow's meeting with a body, in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    /// The way the blow went, a unit vector: level, but up and away from
    /// what rose from the ground.
    pub dir: [f32; 3],
    /// It came from a thing on the ground.
    pub ground: bool,
    /// The middle of the part a swing struck, for drawing further into the
    /// body than where it was met; `at` itself for anything else.
    pub into: [f32; 3],
    /// Half the body's size: half its height, or a third of its length if
    /// that is more, metres.
    pub size: f32,
}

const BLANK: PartBox = PartBox {
    centre: sim::V3::ZERO,
    axes: [sim::V3::ZERO; 3],
    half: sim::V3::ZERO,
    name: "",
};

/// How far behind the striker the line to the body is begun, metres.
const BACK: f32 = 6.0;
/// The nearest a blow is met, ahead of where it left, metres.
const AHEAD: f32 = 0.5;
/// How far ahead of a standing fighter's chest the blade goes, and the
/// lowest and highest a swing is met over their feet, metres: knee, and half a
/// metre over the head.
const BLADE: f32 = 1.2;
const LOW: f32 = 0.5;
const HIGH: f32 = 2.3;
/// How far to the side of a body's middle a fire is still under it, metres.
const UNDER: f32 = 6.0;
/// The size a swarm is taken for.
const SWARM_SIZE: f32 = 0.6;
/// How high a fighter's blow leaves the ground from, metres.
const CHEST: f32 = 1.2;

type V = [f32; 3];

fn v3(v: sim::V3) -> V {
    [
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    ]
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: V) -> Option<V> {
    let l = dot(a, a).sqrt();
    (l > 1e-4).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

/// How far along `from + way * t` the box is entered.
fn enters(from: V, way: V, b: &Bx) -> Option<f32> {
    let off = sub(from, b.c);
    let half = b.half;
    let (mut near, mut far) = (0.0f32, f32::MAX);
    for k in 0..3 {
        let axis = b.axes[k];
        let (o, d) = (dot(off, axis), dot(way, axis));
        if d.abs() < 1e-5 {
            if o.abs() > half[k] {
                return None;
            }
            continue;
        }
        let (a, c) = ((-half[k] - o) / d, (half[k] - o) / d);
        near = near.max(a.min(c));
        far = far.min(a.max(c));
    }
    (near <= far).then_some(near)
}

/// A part of a body as a box: its middle, its axes and half its sides.
#[derive(Clone, Copy)]
struct Bx {
    c: V,
    axes: [V; 3],
    half: V,
}

const NO_BOX: Bx = Bx {
    c: [0.0; 3],
    axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    half: [0.0; 3],
};

/// More parts than any body has.
const MOST: usize = 2 * MAX_PARTS;

impl Bx {
    fn of(b: &PartBox) -> Option<Bx> {
        Some(Bx {
            c: v3(b.centre),
            axes: [
                unit(v3(b.axes[0]))?,
                unit(v3(b.axes[1]))?,
                unit(v3(b.axes[2]))?,
            ],
            half: v3(b.half),
        })
    }

    /// The point of it closest to `p`.
    fn closest(&self, p: V) -> V {
        let off = sub(p, self.c);
        let mut at = self.c;
        for k in 0..3 {
            let d = dot(off, self.axes[k]).clamp(-self.half[k], self.half[k]);
            at = [0, 1, 2].map(|i| at[i] + self.axes[k][i] * d);
        }
        at
    }
}

/// The parts of the creature in `slot`, if it is one made of parts.
fn parts_of(w: &World, slot: usize, into: &mut [Bx; MOST]) -> usize {
    let mut n = 0;
    if let Some(m) = w.monsters.get(slot).and_then(Option::as_ref) {
        let rig = m.rig();
        let sp = m.sp();
        for part in 0..sp.parts.len().min(MOST) {
            if rig.buried & (1u64 << (part as u64 & 63)) != 0 {
                continue;
            }
            let shape = sp.shape(part);
            let mid = shape.min.add(shape.max).scale(sim::Fx::ratio(1, 2));
            let size = shape.max.sub(shape.min);
            let to = |local: sim::V3| v3(rig.part_to_world(part, local));
            let c = to(mid);
            let (o, z) = (sim::Fx::ONE, sim::Fx::ZERO);
            let axis = |x, y, z| unit(sub(to(mid.add(sim::V3::new(x, y, z))), c));
            let (Some(x), Some(y), Some(zed)) = (axis(o, z, z), axis(z, o, z), axis(z, z, o))
            else {
                continue;
            };
            into[n] = Bx {
                c,
                axes: [x, y, zed],
                half: v3(size).map(|v| v * 0.5),
            };
            n += 1;
        }
    } else if let Some(l) = slot.checked_sub(BRED_AT).and_then(|i| w.bred.live.get(i)) {
        let mut parts = [BLANK; MAX_PARTS];
        let found = world::boxes(l, w.frame as i32, w.map_origin(), &mut parts);
        for b in parts[..found].iter().filter_map(Bx::of) {
            into[n] = b;
            n += 1;
        }
    }
    n
}

/// Does this stand or lie on the ground, rather than fly?
pub(super) fn on_the_ground(kind: EffectKind) -> bool {
    use EffectKind as K;
    matches!(
        kind,
        K::FirePillar
            | K::FireTornado
            | K::BlackSpike
            | K::JudgementField
            | K::Pool
            | K::Rough
            | K::Quake
            | K::FireRing
            | K::AirRing
            | K::Fountain
    )
}

/// **Where the last blow on the creature in `slot` (`bars`' slots) met it.**
/// `by` is who struck it (`hits::Hits::struck`); with nobody, its top. `None`
/// if there is no such creature to be seen.
pub fn place(w: &World, slot: usize, by: Option<By>) -> Option<Place> {
    if let Some(seat) = slot.checked_sub(FIGHTERS_AT) {
        return on_a_fighter(w, seat, by);
    }
    let creature = bars::collect(w, w, 1.0).get(slot).copied().flatten();
    // A killed one has no bar: its parts still say where it lies.
    let mut parts = [NO_BOX; MOST];
    let n = parts_of(w, slot, &mut parts);
    let parts = &parts[..n];
    let (mut lo, mut hi) = match creature {
        Some(c) => (c.lo, c.hi),
        None if n > 0 => ([f32::MAX; 3], [f32::MIN; 3]),
        None => return None,
    };
    if creature.is_none() {
        for b in parts {
            for k in 0..3 {
                lo[k] = lo[k].min(b.c[k]);
                hi[k] = hi[k].max(b.c[k]);
            }
        }
    }
    let middle = [0, 1, 2].map(|k| (lo[k] + hi[k]) * 0.5);
    // A swarm is struck as one and drawn as many: what is round it is the
    // ground it covers, not an animal's size.
    let swarm = slot
        .checked_sub(BRED_AT)
        .and_then(|i| w.bred.live.get(i))
        .is_some_and(|l| world::is_swarm(l.kind as usize));
    let size = if swarm {
        SWARM_SIZE
    } else {
        ((hi[1] - lo[1]) * 0.5).max((hi[0] - lo[0]).max(hi[2] - lo[2]) * 0.33)
    };
    let level = |a: V| unit([a[0], 0.0, a[2]]);
    // **From the ground**: where the thing's area meets the body, which is its
    // part lowest and nearest to where the thing stands.
    let from_ground = |foot: V| {
        let low = |b: &Bx| {
            let p = b.closest(foot);
            let off = sub(p, foot);
            dot(off, off)
        };
        let mut at = parts
            .iter()
            .min_by(|a, b| low(a).total_cmp(&low(b)))
            .map_or([middle[0], lo[1], middle[2]], |b| b.closest(foot));
        at[1] = at[1].min(middle[1]);
        let away = level(sub(at, foot)).unwrap_or([0.0; 3]);
        let dir = unit([away[0] * 0.5, 1.0, away[2] * 0.5]).unwrap_or([0.0, 1.0, 0.0]);
        Place {
            at,
            into: at,
            dir,
            ground: true,
            size,
        }
    };
    let Some(by) = by else {
        // Nobody is named for the later ticks of a fire: it is whatever burns
        // nearest under the body.
        let near = |foot: &V| {
            let off = sub(*foot, middle);
            off[0] * off[0] + off[2] * off[2]
        };
        let burning = w
            .effects
            .iter()
            .flatten()
            .filter(|e| on_the_ground(e.kind))
            .map(|e| v3(e.pos))
            .filter(|p| near(p) < UNDER * UNDER)
            .min_by(|a, b| near(a).total_cmp(&near(b)));
        return Some(burning.map_or(
            Place {
                at: [middle[0], hi[1], middle[2]],
                into: [middle[0], hi[1], middle[2]],
                dir: [0.0, 1.0, 0.0],
                ground: false,
                size,
            },
            from_ground,
        ));
    };
    let striker = w.players.get(by.seat as usize)?;
    let chest = {
        let p = v3(striker.pos);
        [p[0], p[1] + CHEST, p[2]]
    };
    let thrown = by
        .effect
        .and_then(|i| w.effects.get(i as usize).copied().flatten());
    let from = thrown.map_or(chest, |e| {
        let p = v3(e.pos);
        [p[0], p[1].max(chest[1] - 0.4), p[2]]
    });
    if let Some(e) = thrown.filter(|e| on_the_ground(e.kind)) {
        return Some(from_ground(v3(e.pos)));
    }
    // The first hit of a move that leaves something burning is named for the
    // arm that cast it: what that move left is what met the body.
    let left = w.effects.iter().flatten().find(|e| {
        let off = sub(v3(e.pos), middle);
        by.effect.is_none()
            && e.owner == by.seat
            && e.slot == by.kind
            && on_the_ground(e.kind)
            && off[0] * off[0] + off[2] * off[2] < UNDER * UNDER
    });
    if let Some(e) = left {
        return Some(from_ground(v3(e.pos)));
    }
    let dir = level(sub(middle, from))
        .or_else(|| level(sub(middle, chest)))
        .unwrap_or([1.0, 0.0, 0.0]);
    let way = unit(sub(middle, from)).unwrap_or(dir);
    let off = sub(middle, from);
    let reach = dot(off, off).sqrt();
    // **A swing by one standing** meets the part nearest where the blade
    // goes, and no higher than a little over their head: a line to a tall
    // body's middle would climb to its shoulder.
    if thrown.is_none() && striker.grounded && !swarm {
        let feet = striker.pos.y.to_f32_for_render();
        let ahead = v3(striker.facing);
        let blade = [0, 1, 2].map(|k| chest[k] + ahead[k] * BLADE);
        let off = |b: &Bx| {
            let d = sub(b.closest(blade), blade);
            dot(d, d)
        };
        if let Some(b) = parts.iter().min_by(|a, b| off(a).total_cmp(&off(b))) {
            let mut at = b.closest(blade);
            at[1] = at[1].clamp(feet + LOW, feet + HIGH);
            return Some(Place {
                at,
                into: b.c,
                dir,
                ground: false,
                size,
            });
        }
    }
    // The line is begun well behind the striker: one standing within a part's
    // box still meets its near face, and not the middle of himself.
    let from = [0, 1, 2].map(|k| from[k] - way[k] * BACK);
    let met = parts
        .iter()
        .filter_map(|b| enters(from, way, b))
        .min_by(f32::total_cmp);
    let t = met.unwrap_or_else(|| {
        // No parts to ask: the box round it.
        let mut near = 0.0f32;
        for k in 0..3 {
            if way[k].abs() > 1e-5 {
                let a = (lo[k] - from[k]) / way[k];
                let c = (hi[k] - from[k]) / way[k];
                near = near.max(a.min(c));
            }
        }
        near
    });
    // Never behind the striker, and never past the middle: a body so long, or
    // a swarm so wide, that he stands inside it is met just ahead of him.
    let t = t.clamp(BACK + reach.min(AHEAD), BACK + reach);
    Some(Place {
        at: [0, 1, 2].map(|k| from[k] + way[k] * t),
        into: [0, 1, 2].map(|k| from[k] + way[k] * t),
        dir,
        ground: false,
        size,
    })
}

/// **On a fighter**: his own column, the side of it toward who struck, at the
/// height of the swing or of the thing thrown.
fn on_a_fighter(w: &World, seat: usize, by: Option<By>) -> Option<Place> {
    let (feet, r, high) = column_of(w, seat)?;
    let thrown = by
        .and_then(|by| by.effect)
        .and_then(|i| w.effects.get(usize::from(i)).copied().flatten());
    if let Some(e) = thrown.filter(|e| on_the_ground(e.kind)) {
        let foot = v3(e.pos);
        let away = unit([feet[0] - foot[0], 0.0, feet[2] - foot[2]]).unwrap_or([0.0; 3]);
        let at = [
            feet[0] - away[0] * r,
            feet[1] + LOW.min(high * 0.5),
            feet[2] - away[2] * r,
        ];
        let dir = unit([away[0] * 0.5, 1.0, away[2] * 0.5]).unwrap_or([0.0, 1.0, 0.0]);
        return Some(Place {
            at,
            into: at,
            dir,
            ground: true,
            size: size_of(r, high),
        });
    }
    // Nobody named: the top of him, as a creature's.
    let Some(by) = by else {
        let at = [feet[0], feet[1] + high, feet[2]];
        return Some(Place {
            at,
            into: at,
            dir: [0.0, 1.0, 0.0],
            ground: false,
            size: size_of(r, high),
        });
    };
    let p = w.players.get(usize::from(by.seat))?;
    let chest = {
        let p = v3(p.pos);
        [p[0], p[1] + CHEST, p[2]]
    };
    let from = thrown.map_or(chest, |e| v3(e.pos));
    Some(facing(feet, r, high, from, v3(p.facing)))
}

/// Where a blow from `from` met a column, `ahead` being the way the striker
/// faces, for one standing inside it.
fn facing(feet: V, r: f32, high: f32, from: V, ahead: V) -> Place {
    let dir = unit([feet[0] - from[0], 0.0, feet[2] - from[2]])
        .or_else(|| unit([ahead[0], 0.0, ahead[2]]))
        .unwrap_or([1.0, 0.0, 0.0]);
    let y = from[1].clamp(feet[1] + high * 0.25, feet[1] + high * 0.9);
    let at = [feet[0] - dir[0] * r, y, feet[2] - dir[2] * r];
    Place {
        at,
        into: [feet[0], y, feet[2]],
        dir,
        ground: false,
        size: size_of(r, high),
    }
}

/// The size a creature of a fighter's build would be taken for.
fn size_of(r: f32, high: f32) -> f32 {
    (high * 0.5).max(2.0 * r * 0.33)
}

fn column_of(w: &World, seat: usize) -> Option<(V, f32, f32)> {
    w.is_present(seat).then(|| fighter::column(w, seat))
}

/// **Where a creature's blow met the fighter in `slot`**: `beast` is the
/// creature's slot (`bars`').
pub fn place_from(w: &World, slot: usize, beast: usize) -> Option<Place> {
    let (feet, r, high) = column_of(w, slot.checked_sub(FIGHTERS_AT)?)?;
    let mut from = fighter::beast_at(w, beast).unwrap_or(feet);
    // A great one's middle is far over his head: its blow comes at his chest.
    from[1] = from[1].min(feet[1] + high * 0.66);
    Some(facing(feet, r, high, from, [1.0, 0.0, 0.0]))
}

//! **`climb course` on the one-minute climb** (`sim::underfall::seam`): the
//! way is stone to stone and four slabs that rise when stood on, which the
//! stepping planner knows nothing of, so it is walked leg by leg from the
//! climb's own table: hop to each stone, stand on each slab and wait, go on.
//! Where a run begins is read off where the body is, so a run cut short, or
//! a fall drawn back to a rest, is gone on with by asking again.

use sim::underfall::seam::{self, OUT, SLABS, STONES};
use sim::{Fx, Input, V3, World};

#[derive(Clone, Copy)]
enum Leg {
    /// The old foot's west boulder, the first step.
    First,
    /// On to a stone of [`STONES`].
    Stone(usize),
    /// On to slab `k`, and up.
    Ride(usize),
    /// Off the last slab on to the lid.
    Out,
}

const WAY: [Leg; 24] = {
    use Leg::{First, Out, Ride, Stone};
    [
        First,
        Stone(0),
        Stone(1),
        Stone(3),
        Ride(0),
        Stone(4),
        Stone(5),
        Stone(6),
        Stone(7),
        Stone(8),
        Ride(1),
        Stone(9),
        Stone(11),
        Stone(12),
        Stone(13),
        Stone(14),
        Ride(2),
        Stone(15),
        Stone(16),
        Stone(17),
        Stone(18),
        Stone(19),
        Ride(3),
        Out,
    ]
};

/// The first step's middle and top, map centimetres.
const FIRST: (i32, i32, i32) = (-785, 245, 53721);
/// Within this of the first step, metres, and dry, the climb is taken up
/// from the ground; from further off the planner walks, as for any place.
const NEAR: i32 = 14;

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A point of the map (centimetres) in the world's coordinates.
fn at(w: &World, x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z)).sub(w.map_origin())
}

fn flat(a: V3, b: V3) -> Fx {
    V3::new(b.x.sub(a.x), Fx::ZERO, b.z.sub(a.z)).len()
}

/// The frames slab `k` takes to the top.
fn whole(k: usize) -> u16 {
    seam::slabs()[k].ride_frames()
}

fn target(w: &World, leg: Leg) -> V3 {
    match leg {
        Leg::First => at(w, FIRST.0, FIRST.1, FIRST.2),
        Leg::Stone(k) => at(w, STONES[k].at.0, STONES[k].top, STONES[k].at.1),
        Leg::Ride(k) => {
            let s = w.drift_box(&seam::slabs()[k].moved(V3::ZERO.sub(w.map_origin())));
            let half = Fx::ratio(1, 2);
            V3::new(
                s.min.x.add(s.max.x).mul(half),
                s.max.y,
                s.min.z.add(s.max.z).mul(half),
            )
        }
        Leg::Out => at(w, OUT.0.0, 19000, OUT.0.1),
    }
}

fn level(a: V3, b: V3) -> bool {
    a.y.sub(b.y).abs().raw() < Fx::ratio(1, 5).raw()
}

pub(crate) struct Pilot {
    leg: usize,
    jump: u8,
    /// Steps taken on to a stone, for the reply.
    pub(crate) steps: u32,
}

/// What the pilot would do this frame.
pub(crate) enum Step {
    Walk(Input),
    /// Out on the lid.
    Done,
}

impl Pilot {
    /// Take the climb up from where the body stands, if it stands on it or
    /// on dry ground by its foot.
    pub(crate) fn new(w: &World) -> Option<Pilot> {
        let p = w.players[0];
        let on = |leg: Leg| {
            let to = target(w, leg);
            let near = match leg {
                Leg::Stone(k) => cm(STONES[k].half),
                Leg::Ride(k) => cm(SLABS[k].half),
                Leg::First | Leg::Out => Fx::from_int(3),
            };
            level(p.pos, to) && flat(p.pos, to).raw() <= near.raw()
        };
        // From the last rest lit: its slab, or the burst after it.
        let after_rest = (p.lit as usize).checked_sub(1).and_then(|r| {
            let ride = WAY
                .iter()
                .position(|l| matches!(l, Leg::Ride(k) if *k == r / 2))?;
            Some(if r % 2 == 0 { ride } else { ride + 1 })
        });
        let found = (0..WAY.len())
            .rev()
            .find(|&i| on(WAY[i]))
            .map(|i| match WAY[i] {
                // Standing on a slab on its way: it is being ridden.
                Leg::Ride(k) if w.lifts[k] < whole(k) => i,
                _ => i + 1,
            })
            .or(after_rest);
        // Else from the dry land by the first step.
        let dry = p.grounded && p.pos.y.add(w.map_origin().y) > Fx::ratio(9, 10);
        let by = flat(p.pos, target(w, Leg::First)).raw() <= Fx::from_int(NEAR).raw();
        let leg = found.or((dry && by).then_some(0))?;
        Some(Pilot {
            leg,
            jump: 0,
            steps: 0,
        })
    }

    /// Is it on its way to a slab, or waiting on one?
    pub(crate) fn riding(&self) -> bool {
        matches!(WAY.get(self.leg), Some(Leg::Ride(_)))
    }

    pub(crate) fn step(&mut self, w: &World) -> Step {
        let p = w.players[0];
        loop {
            let Some(&leg) = WAY.get(self.leg) else {
                return Step::Done;
            };
            let to = target(w, leg);
            let there = match leg {
                Leg::Ride(k) => w.lifts[k] == whole(k),
                Leg::Out => p.grounded && level(p.pos, to) && flat(p.pos, to) < Fx::ONE,
                _ => p.grounded && level(p.pos, to) && flat(p.pos, to) < Fx::ratio(3, 2),
            };
            if !there {
                break;
            }
            self.leg += 1;
            self.jump = 0;
            self.steps += 1;
        }
        let leg = WAY[self.leg];
        let to = target(w, leg);
        let d = to.sub(p.pos);
        let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let far = flat(p.pos, to);
        let mut bits = if far > Fx::ratio(1, 2) { Input::W } else { 0 };
        if let Leg::Ride(k) = leg {
            let on = p.grounded && level(p.pos, to) && far < Fx::ONE;
            // On it: stand still. Gone up without her: wait for it.
            if on || (!level(p.pos, to) && w.lifts[k] > 0) {
                bits = 0;
            }
        } else if p.grounded && !(level(p.pos, to) && far < Fx::from_int(2)) {
            // Jump where the footing ends, or where a step up stands close.
            let way = V3::new(d.x, Fx::ZERO, d.z).normalized();
            let under = |along: Fx, over: Fx| {
                let q = p.pos.add(way.scale(along));
                w.terrain()
                    .ground_under(V3::new(q.x, p.pos.y.add(over), q.z))
            };
            let drop = under(Fx::ratio(1, 2), Fx::ONE) < p.pos.y.sub(Fx::ratio(3, 10));
            let step = under(Fx::ratio(9, 10), Fx::from_int(2)) > p.pos.y.add(Fx::ratio(3, 10));
            if drop || step {
                self.jump = 40;
            }
        }
        if self.jump > 0 {
            self.jump -= 1;
            bits |= Input::SPACE;
        }
        Step::Walk(Input::looking_at(bits, yaw, 0))
    }
}

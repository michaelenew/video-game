//! **The Shadow Reaver's**: send the shadow to the thing and cut, so that its
//! copy of the cut lands there.

use sim::class::{Ghost, Mechanic};
use sim::input::Input;
use sim::state::World;
use sim::targets::{Click, Mark};
use sim::{Fx, V3};

use super::{Trip, gap, looking};
use crate::course::{Gesture, Then};

pub fn gestures(mark: Mark) -> Vec<Gesture> {
    if mark.click != Some(Click::Left) {
        return Vec::new();
    }
    [18, 30]
        .into_iter()
        .map(|at| Gesture {
            lead: false,
            jump: false,
            rush: false,
            button: Input::RIGHT,
            at: 0,
            hold: 2,
            walk: false,
            floor: true,
            through: false,
            then: Some(Then {
                at,
                button: Input::LEFT,
            }),
        })
        .collect()
}

/// How far ahead the shadow is sent for a crossing, inside its reach.
const SEND_AHEAD: i32 = 9;

/// **The shadow is the way across**: send it toward the thing, dash to it,
/// and over a long gap jump out of the dash to keep its speed.
pub(super) fn travel(trip: &mut Trip, w: &World, who: usize) -> Option<Input> {
    let p = &w.players[who];
    let Mechanic::Shadow(shadow) = p.mechanic else {
        return None;
    };
    let target = w.critters[trip.target].pos;
    let to = target.sub(p.pos);
    let flat = V3::new(to.x, Fx::ZERO, to.z);
    let far = gap(w, who, trip.target);
    let ahead = V3::new(target.x, target.y.add(Fx::ONE), target.z);
    let f = trip.frame;
    if trip.mark == 0 {
        // Not yet dashed. A shadow already out that way is dashed to at once.
        let chest = V3::new(shadow.pos.x, shadow.pos.y.add(Fx::ONE), shadow.pos.z);
        if matches!(shadow.doing, Ghost::Waiting) && on_the_way(w, who, trip.target) {
            if matches!(p.action, sim::state::Action::Free) {
                trip.mark = f.max(1);
                return Some(looking(w, who, Input::SHIFT | Input::W, chest));
            }
            return (f < 90).then(|| looking(w, who, 0, chest));
        }
        if matches!(shadow.doing, Ghost::Attending) {
            let step = flat.normalized().scale(Fx::from_int(SEND_AHEAD).min(far));
            let spot = V3::new(p.pos.x.add(step.x), Fx::ZERO, p.pos.z.add(step.z));
            // Pressed again if it did not go: it rests after being collected.
            let bits = if f % 16 < 2 { Input::RIGHT } else { 0 };
            // Meanwhile on foot, if it is resting.
            let walk = if f >= 16 { Input::W } else { 0 };
            return (f < 90).then(|| looking(w, who, bits | walk, spot));
        }
        return (f < 90).then(|| looking(w, who, 0, chest));
    }
    let since = f - trip.mark;
    let mut bits = Input::W;
    // Pressed in the dash's last frames: only where there is room to fly.
    if (6..9).contains(&since) && far.raw() > Fx::from_int(14).raw() {
        bits |= Input::SPACE;
    }
    let over = since > 20 && p.grounded;
    (!over && since < 90).then(|| looking(w, who, bits, ahead))
}

/// Is her shadow out, well away from her and toward target `i`?
pub(super) fn on_the_way(w: &World, who: usize, i: usize) -> bool {
    let p = &w.players[who];
    let Mechanic::Shadow(shadow) = p.mechanic else {
        return false;
    };
    let flat = |v: V3| V3::new(v.x, Fx::ZERO, v.z);
    let to = flat(w.critters[i].pos.sub(p.pos));
    let out = flat(shadow.pos.sub(p.pos));
    matches!(shadow.doing, Ghost::Waiting)
        && out.flat_len().raw() > Fx::from_int(5).raw()
        && out.normalized().dot(to.normalized()).raw() > Fx::ratio(7, 10).raw()
}

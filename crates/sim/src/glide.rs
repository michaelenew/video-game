//! **A pod is a glide** (`docs/world/trunks23/README.md`, part 3): a seed pod
//! hung at the end of a high limb, taken by jumping into it, that carries whoever holds
//! it a long way out and slowly down.
//!
//! - **Taken** by a body in the air that touches it with its hands free: no
//!   button.
//! - **Flown** toward where the player looks, along the floor only, turning a
//!   little a frame, at one speed forward and one down. No moves while holding.
//! - **Left** by a jump, which keeps the speed along the floor; by touching the ground, the
//!   water or falling water; by a blow. **A wall is not an end**: a body held
//!   into one scrapes on down it, never raised by what she scrapes, so that
//!   staying on is free whatever the look (2026-12-24). It starts the fall afresh, so
//!   letting go is billed from where she let go, and a landing from it is free.
//! - It grows back.
//!
//! The state is [`Player::glide`], frames held, and [`World::pods`], frames
//! until each is back; neither is a position. They hang off the great trunk's
//! limbs ([`LAID`]; false, and a world starts with every pod [`NEVER`]).

use crate::arena::{Terrain, cm};
use crate::fixed::Fx;
use crate::input::Input;
use crate::math::{V3, atan2_turns};
use crate::state::{Player, World};
use crate::tuning as t;
use crate::{DT, water};

/// Where the hands take each pod, centimetres of the map `(x, height, z)`: A
/// off the end of the crown limb's fork (`underfall::root::LIMBS`), the view;
/// B off the end of the low limb, past where the way up leaves it; C low over
/// the nose of the long root, where the way up starts (3.5 m over its floor):
/// the first jump into one costs nothing, and its glide comes down on the
/// root's ramp.
pub const PODS: [(i32, i32, i32); 3] = [
    (-11810, 6620, 59850),
    (-12644, 4590, 54900),
    (-10450, 420, 63560),
];
/// Frames until each pod is back: nought is ripe.
pub type Pods = [u16; PODS.len()];
/// The clock of a pod that is not there and does not grow.
pub const NEVER: u16 = u16::MAX;
/// **Are the pods on the map**: the one place that hangs them.
pub const LAID: bool = true;

/// What a world of the Underfall starts with.
pub const fn hung() -> Pods {
    [if LAID { 0 } else { NEVER }; PODS.len()]
}

/// Where a pod is, in the world's coordinates.
pub fn at(pod: usize, map_origin: V3) -> V3 {
    let (x, y, z) = PODS[pod];
    V3::new(cm(x), cm(y), cm(z)).sub(map_origin)
}

/// Do these hands touch a pod there? Hands reach from the chest to a little
/// over the head.
fn touches(p: &Player, pod: V3) -> bool {
    let reach = t::glide_reach();
    let up = pod.y.sub(p.pos.y);
    pod.sub(p.pos).flat_len() <= reach
        && up >= t::cast_height()
        && up <= t::body_height().add(reach)
}

/// **A frame of holding one.** `jumped` is a fresh press of the jump button.
pub(crate) fn fly(p: &mut Player, input: Input, jumped: bool, ground: &Terrain) {
    // Toward the look, by at most the turn of a frame: the short way round.
    let most = Fx::ratio(t::glide_turn(), 360).mul(DT);
    let now = atan2_turns(p.facing.z, p.facing.x);
    let asked = Fx::from_raw(input.aim_turns().raw() & 0xFFFF);
    let mut by = Fx::from_raw(asked.sub(now).raw() & 0xFFFF);
    if by > Fx::ratio(1, 2) {
        by = by.sub(Fx::ONE);
    }
    p.facing = V3::from_turns(now.add(by.clamp(most.neg(), most)));

    // Into its two speeds over the first frames: taken from a fall, it
    // draws up rather than stops dead.
    let share = Fx::ONE.div(Fx::from_int(t::glide_ease().max(1) as i32));
    let want = V3::new(
        p.facing.x.mul(t::glide_speed()),
        t::glide_sink().neg(),
        p.facing.z.mul(t::glide_speed()),
    );
    p.vel = if p.glide as i32 >= t::glide_ease() as i32 * 3 {
        want
    } else {
        p.vel.add(want.sub(p.vel).scale(share))
    };
    p.glide = p.glide.saturating_add(1);
    p.grounded = false;
    p.crouching = false;
    p.jump_hold = 0;
    p.air_stall = 0;

    p.pos = p.pos.add(p.vel.scale(DT));
    let was = p.pos.y;
    let r = ground.resolve(p.pos, p.vel, false);
    (p.pos, p.vel, p.grounded) = (r.pos, r.vel, r.grounded);
    // Never raised by what it scrapes: two slopes that lean together would
    // carry her up between them and hold her there for good.
    if !p.grounded {
        p.pos.y = p.pos.y.min(was);
    }
    p.fall_over = p.pos.y.sub(t::fall_free()).max(ground.lowest());
    if jumped || r.grounded || water::afloat(p, ground) || crate::valley::sheet_on(ground, p.pos) {
        p.glide = 0;
        // The fall starts here, and is drawn from here.
        p.air_frames = 0;
    }
}

impl World {
    /// **A frame of the pods**: each grows, and a ripe one is taken by the
    /// first body in the air, in seat order, whose hands touch it.
    pub(crate) fn tend_the_pods(&mut self) {
        let there = self.valley.on && crate::underfall::is(self.arena);
        if !there || self.pods == [NEVER; PODS.len()] {
            return;
        }
        let origin = self.map_origin();
        let seats = self.present();
        for k in 0..PODS.len() {
            match self.pods[k] {
                NEVER => continue,
                0 => {}
                left => {
                    self.pods[k] = left - 1;
                    continue;
                }
            }
            let pod = at(k, origin);
            let taker = self.players[..seats].iter_mut().find(|p| {
                p.glide == 0
                    && p.health > 0
                    && p.action.actionable()
                    && !p.grounded
                    && !p.aboard()
                    && !p.ledge.is_some()
                    && !p.swimming()
                    && p.haul == 0
                    && p.drawn == 0
                    && touches(p, pod)
            });
            if let Some(p) = taker {
                p.glide = 1;
                p.sliding = false;
                self.pods[k] = t::glide_regrow().max(1);
            }
        }
    }
}

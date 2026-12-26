//! **The Vise** (the Elementalist's ability, `moves::elementalist::VISE`): a
//! ridge of broken stone tears along the ground to the crosshair's place, and
//! there stone columns rear up either side and close on it like fingers,
//! holding what is inside.
//!
//! One effect (`effects::EffectKind::Vise`) with the whole shape worked out
//! from its age. `pos` is where it starts, `home` the place it closes on and
//! `reach` the length between them; `banked` holds how big the fingers came up
//! and what they caught, and `life` is when they are gone -- pushed back for
//! as long as something is held. The hit test (`state`), the overlay and the
//! renderer all read the functions here.
//!
//! The columns are not solid and are not her stones (`crate::stones`): nothing
//! collides with them and they count toward nothing.

use crate::arena::Terrain;
use crate::effects::{Effect, EffectKind};
use crate::fixed::Fx;
use crate::math::V3;
use crate::tuning as t;

/// The part of the hit mask the ridge marks, the jaws, and who the jaws hold.
pub const RIDGE: usize = 0;
pub const JAWS: usize = 1;
pub const HELD: usize = 2;

/// Bits of `banked`: the size the fingers came up at, and what was caught.
pub const SMALL: i32 = 1;
pub const PERSON: i32 = 2;
pub const BIG: i32 = 3;
const SIZE: i32 = 3;
/// A small animal is held, for the full time.
pub const CRITTER: i32 = 1 << 2;
/// Creature `slot` of the herd is held, while it is rooted.
pub const fn beast_bit(slot: usize) -> i32 {
    1 << (3 + slot)
}
/// Bred creature `slot` is held: while it flinches, or the quarry while its
/// tail is fast.
pub const fn bred_bit(slot: usize) -> i32 {
    1 << (8 + slot)
}

impl Effect {
    /// Frames the ridge runs for: the same however far it is going, so that
    /// the closing is always the same beat after her hands go up -- her move
    /// lasts until it, and wrenches them shut on that frame.
    pub fn vise_run(&self) -> u16 {
        t::vise_run().max(1)
    }

    /// The age on which the fingers close: the hit, and the hard stop.
    pub fn vise_slam(&self) -> u16 {
        self.vise_run().saturating_add(t::vise_close().max(2))
    }

    /// The age on which they let go and begin to crumble.
    pub fn vise_release(&self) -> u16 {
        self.life.saturating_sub(t::vise_crumble())
    }

    /// **How far along the ridge's front is** at `age`: slow off her feet and
    /// quicker and quicker.
    pub fn vise_front(&self, age: u16) -> Fx {
        let run = self.vise_run().max(1);
        let u = Fx::ratio(age.min(run) as i32, run as i32);
        let even = t::vise_starts_at();
        self.reach.mul(u.mul(even.add(Fx::ONE.sub(even).mul(u))))
    }

    /// The point `dist` along the line, on the ground under it.
    pub fn vise_on_ground(&self, dist: Fx, terrain: &Terrain) -> V3 {
        let u = if self.reach.raw() > 0 {
            dist.div(self.reach).clamp(Fx::ZERO, Fx::ONE)
        } else {
            Fx::ZERO
        };
        let at = crate::math::lerp3(self.pos, self.home, u);
        let above = self.pos.y.max(self.home.y).add(t::vise_climbs());
        let y = terrain.floor_below(V3::new(at.x, above, at.z));
        V3::new(at.x, y, at.z)
    }

    /// **The stretch the ridge covered this frame**, as far as the jaws'
    /// near edge: what is under the jaws is theirs. `None` once it is there.
    pub fn vise_ridge(&self, terrain: &Terrain) -> Option<(V3, V3, Fx)> {
        if self.age == 0 || self.age > self.vise_run() {
            return None;
        }
        let stop = self.reach.sub(self.source().radius).max(Fx::ZERO);
        let from = self.vise_front(self.age - 1);
        let to = self.vise_front(self.age).min(stop);
        if to.raw() <= from.raw() {
            return None;
        }
        let up = t::vise_ridge_up();
        let lift = |d: Fx| {
            let p = self.vise_on_ground(d, terrain);
            V3::new(p.x, p.y.add(up), p.z)
        };
        Some((lift(from), lift(to), t::vise_ridge_half()))
    }

    /// The size the fingers came up at ([`SMALL`], [`PERSON`], [`BIG`]); a
    /// person's before they have.
    pub fn vise_size(&self) -> i32 {
        match self.banked & SIZE {
            0 => PERSON,
            n => n,
        }
    }

    /// **How high the fingers stand**: about the height of what is held.
    pub fn vise_tall(&self) -> Fx {
        match self.vise_size() {
            SMALL => t::vise_tall_small(),
            BIG => t::vise_tall_big(),
            _ => t::vise_tall(),
        }
    }

    /// Is `feet`, a body `height` tall and `wide` across its half, inside
    /// where the fingers close?
    pub fn vise_holds_at(&self, feet: V3, height: Fx, wide: Fx) -> bool {
        let apart = V3::new(feet.x.sub(self.home.x), Fx::ZERO, feet.z.sub(self.home.z));
        apart.flat_len().raw() <= self.source().radius.add(wide).raw()
            && feet.y.raw() <= self.home.y.add(t::vise_tall()).raw()
            && feet.y.add(height).raw() >= self.home.y.sub(Fx::ONE).raw()
    }
}

/// **Is this fighter fast in somebody's Vise?** The floor's own root
/// (`hazard::Underfoot`): no dodge and no jump, and the walk all but gone
/// through the ordinary slow. They may still guard and swing. It lets go when
/// its time is up, or if something has carried them out of it.
pub fn pins(effects: &[Option<Effect>], who: usize, feet: V3) -> bool {
    effects.iter().flatten().any(|e| {
        e.kind == EffectKind::Vise
            && e.already_hit(HELD, who)
            && e.age < e.vise_slam().saturating_add(t::vise_pin())
            && V3::new(feet.x.sub(e.home.x), Fx::ZERO, feet.z.sub(e.home.z))
                .flat_len()
                .raw()
                <= e.source().radius.add(Fx::ONE).raw()
    })
}

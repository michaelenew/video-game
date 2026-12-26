//! **What an effect's shape touches, and one heavy blow on all of it.**
//!
//! An attack is a shape; it asks who the shape touches and gets each body
//! once. [`EffectReach`] is the shape. [`World::takes`] is the question for a
//! fighter, [`World::bred_reached`] for a bred animal and
//! [`World::gore_critters_by`] the blow on everything small. A creature is
//! still asked by an upright column at a point (`gore_for_a_share`), whatever
//! the shape: see the callers.

use super::*;

/// The shape an effect reaches a body with.
#[derive(Clone, Copy)]
pub(super) enum EffectReach {
    /// An upright column on the floor, a fighter tall: a field, a burst, a
    /// blade's bubble.
    Column(V3, Fx),
    /// A line this thick: a thrown lance, a tether looking for something.
    Line(V3, V3, Fx),
    /// A level blade's slab: from, to, how wide, half how thick.
    Slab(V3, V3, Fx, Fx),
}

/// The shape an effect reaches a *fighter* with.
#[derive(Clone, Copy)]
pub(super) enum FighterReach {
    /// Everything this near a point ([`World::inside`]).
    Ball(V3, Fx),
    /// A line this thick ([`World::on_the_line`]).
    Line(V3, V3, Fx),
}

impl World {
    /// Is fighter `i` touched by `reach`, and fair game to whoever threw it?
    fn touches(&self, i: usize, owner: u8, reach: FighterReach) -> bool {
        self.effects_reach(i, owner)
            && match reach {
                FighterReach::Ball(at, radius) => self.inside(i, at, radius),
                FighterReach::Line(from, to, radius) => self.on_the_line(i, from, to, radius),
            }
    }

    /// **Does this `part` of the effect hit fighter `i` now?** Once each: a
    /// yes is remembered, and the next answer is no.
    pub(super) fn takes(
        &self,
        i: usize,
        effect: &mut Effect,
        part: usize,
        reach: FighterReach,
    ) -> bool {
        !effect.already_hit(part, i)
            && self.touches(i, effect.owner, reach)
            && effect.take_hit(part, i)
    }

    /// The fighters `reach` touches.
    pub(super) fn fighters_in(&self, owner: u8, reach: FighterReach) -> [bool; MAX_PLAYERS] {
        std::array::from_fn(|i| self.touches(i, owner, reach))
    }

    /// **A heavy blow on every fighter in `within`**, once each by this
    /// `part` of the effect: its damage from `from`, and both held `hold`
    /// frames. What each lost, `Some(0)` for one who blocked it and `None`
    /// for one it did not land on.
    pub(super) fn strike_hard(
        &mut self,
        effect: &mut Effect,
        part: usize,
        within: [bool; MAX_PLAYERS],
        from: V3,
        hold: u16,
    ) -> [Option<i32>; MAX_PLAYERS] {
        std::array::from_fn(|i| {
            if !within[i] || !effect.take_hit(part, i) {
                return None;
            }
            let (guarding, parried) =
                guard_against(&self.players[i], from, effect.source().unblockable);
            let dealt = self.cut(i, effect, from, effect.damage());
            self.feed_the_thrower(effect, dealt);
            if dealt <= 0 && !guarding && !parried {
                return None;
            }
            freeze(
                &mut self.players[i],
                impact_freeze(hold, guarding && !parried),
            );
            Some(dealt)
        })
    }

    /// The creature in `slot` held `hold` frames by a heavy blow that landed.
    pub(super) fn hold_the_creature(&mut self, slot: usize, hold: u16) {
        if let Some(beast) = self.monsters[slot].as_mut() {
            beast.frozen = beast.frozen.max(hold.min(u8::MAX as u16) as u8);
        }
    }
}

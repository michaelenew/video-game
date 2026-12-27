//! **What the Champion leaves in the world does, frame by frame**: one method
//! for each kind of effect, called from `World::apply_effect`.

use super::super::*;

impl World {
    /// **The Champion's full charges** (exploration 0015, C5).
    ///
    /// The crescent: one wide blade on its line, each body once.
    pub(in crate::state) fn run_the_crescent(&mut self, effect: &mut Effect) {
        let at = effect.head(&self.terrain());
        let radius = effect.field_radius();
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, 0, FighterReach::Ball(at, radius)) {
                continue;
            }
            let dealt = self.cut(i, effect, at, effect.damage());
            self.feed_the_thrower(effect, dealt);
        }
        let dealt = self.gore_the_creature(effect, 0, at, radius);
        self.feed_the_thrower(effect, dealt);
    }

    /// The ring: the front of it, on the floor, each body once, and
    /// the move's own launch throws them up.
    pub(in crate::state) fn run_the_shockwave(&mut self, effect: &mut Effect) {
        let r = effect.ring_radius();
        let band = t::body_radius().add(t::disc_thickness());
        for i in 0..MAX_PLAYERS {
            let q = self.players[i];
            let across = V3::new(
                q.pos.x.sub(effect.pos.x),
                Fx::ZERO,
                q.pos.z.sub(effect.pos.z),
            )
            .flat_len();
            let low = q.pos.y.sub(effect.pos.y).raw() < t::body_height().raw();
            if !self.effects_reach(i, effect.owner)
                || effect.already_hit(0, i)
                || !low
                || across.sub(r).abs().raw() > band.raw()
                || q.action.invulnerable()
            {
                continue;
            }
            effect.take_hit(0, i);
            let dealt = self.cut(i, effect, effect.pos, effect.damage());
            self.feed_the_thrower(effect, dealt);
        }
        // The creature and the small bodies inside its live radius,
        // once each: the Plunge's ring's rule.
        let reach = r.add(band);
        for slot in 0..MAX_MONSTERS {
            self.gore_for_a_share(slot, effect, 0, effect.pos, reach, Fx::ONE);
        }
        self.gore_critters_by(effect, EffectReach::Column(effect.pos, reach), Fx::ONE);
    }

    /// The cuts: nothing for the beat, then each lands along the whole
    /// line in turn, and the last throws up whoever is still in it.
    pub(in crate::state) fn run_the_cuts(&mut self, effect: &mut Effect) {
        if let Some(n) = effect.cut_now() {
            let (from, to) = (effect.pos, effect.cuts_end());
            let radius = effect.field_radius();
            let damage = effect.cut_damage(n);
            let last = Effect::last_cut(n);
            for i in 0..MAX_PLAYERS {
                if !self.takes(i, effect, n, FighterReach::Line(from, to, radius)) {
                    continue;
                }
                let dealt = self.cut(i, effect, from, damage);
                self.feed_the_thrower(effect, dealt);
                if last && dealt > 0 {
                    let q = &mut self.players[i];
                    q.vel.y = t::cuts_launch();
                    q.grounded = false;
                }
            }
            let share = Fx::ratio(damage, effect.damage().max(1));
            for k in 0..=4 {
                let at = crate::math::lerp3(from, to, Fx::ratio(k, 4));
                for slot in 0..MAX_MONSTERS {
                    self.gore_for_a_share(slot, effect, n, at, radius, share);
                }
                self.gore_critters(effect, at, radius, share);
            }
        }
    }

    /// The javelin: in flight it pierces and pins, each body once;
    /// at rest it waits for him, and he tears it out.
    pub(in crate::state) fn run_the_javelin(&mut self, effect: &mut Effect) {
        let ground = self.terrain();
        let at = effect.head(&ground);
        let radius = effect.field_radius();
        if !effect.at_rest(&ground) {
            for i in 0..MAX_PLAYERS {
                if !self.takes(i, effect, 0, FighterReach::Ball(at, radius)) {
                    continue;
                }
                let dealt = self.cut(i, effect, at, effect.damage());
                self.feed_the_thrower(effect, dealt);
                if dealt > 0 {
                    // It stops in them: pinned where it struck, and
                    // that is where he is coming to.
                    self.players[i].seized(NOBODY, effect.source().grabs, 0);
                    effect.reach = effect.flown(&ground);
                }
            }
            if !effect.at_rest(&ground) && self.gore_the_creature(effect, 0, at, radius) > 0 {
                // Stuck in the animal.
                effect.reach = effect.flown(&ground);
            }
        } else {
            self.tear_out(effect, at);
        }
    }
}

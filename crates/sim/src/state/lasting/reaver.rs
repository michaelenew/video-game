//! **What the Reaver leaves in the world does, frame by frame**: one method
//! for each kind of effect, called from `World::apply_effect`.

use super::super::*;

impl World {
    /// Six blades out of the shadow and six back into it. Each is its
    /// own part, so a blade catches a given victim once per pass and the
    /// mask is cleared at the turn -- the same bookkeeping the blade
    /// uses, widened.
    ///
    /// What the return is *worth* is a share of the way out, because the
    /// two are not the same event: the eruption is the execute and the
    /// drag home is the reason to recall a shadow through a crowd. It
    /// also slows, which is what makes a lotus dragged across somebody
    /// a setup rather than a parting shot.
    pub(in crate::state) fn spin_the_lotus(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        let coming_back = effect.lotus_coming_back();
        let half_thick = t::lotus_blade_thickness();
        let ground = self.terrain();
        for blade in 0..LOTUS_BLADES {
            let (was, at) = effect.lotus_span(blade, effect.pos, &ground);
            // Coming home, a blade is worth a share of what it was
            // going out -- to a fighter and to the creature alike.
            let share = if coming_back {
                t::lotus_return_damage()
            } else {
                Fx::ONE
            };
            for i in 0..MAX_PLAYERS {
                // Only the first few blades of a pass to reach a body
                // cut it; the rest go through. See
                // `tuning::lotus_blades_a_pass`.
                let landed = (0..LOTUS_BLADES)
                    .filter(|&b| effect.already_hit(b, i))
                    .count();
                if !self.effects_reach(i, effect.owner)
                    || effect.already_hit(blade, i)
                    || landed >= t::lotus_blades_a_pass()
                    || !self.sliced(i, was, at, radius, half_thick)
                {
                    continue;
                }
                // The first blade of this pass to reach somebody
                // marks them, and the others do not: once per pass,
                // so a flower out and home is two marks rather than a
                // full tally on its own. The mask is cleared at the
                // turn, which is what makes it once per *pass*.
                let first_this_pass = landed == 0;
                effect.take_hit(blade, i);
                let blow = Fx::from_int(effect.source().damage).mul(share).to_int();
                let dealt = self.cut(i, effect, at, blow);
                self.players[i].slow(t::slow_frames(), t::lotus_slow());
                if first_this_pass && dealt > 0 {
                    shadow::mark(&mut self.players[i]);
                }
            }
            // The same count for each creature, which is wide enough
            // that every blade reaches it: without it, twelve hits a
            // pass.
            for slot in 0..MAX_MONSTERS {
                let landed = (0..LOTUS_BLADES)
                    .filter(|&b| effect.already_hit(b, quarry_victim(slot)))
                    .count();
                if landed >= t::lotus_blades_a_pass() {
                    continue;
                }
                let first_this_pass = landed == 0;
                if self.gore_for_a_share(slot, effect, blade, at, radius, share) > 0
                    && first_this_pass
                {
                    if let Some(beast) = self.monsters[slot].as_mut() {
                        beast.mark();
                    }
                }
            }
            // The small bodies: each blade's own slab, and a critter is
            // cut once by the whole flower (`Critter::seared`), so
            // twelve blades are not twelve cuts.
            self.gore_critters_by(
                effect,
                EffectReach::Slab(was, at, radius, half_thick),
                share,
            );
        }
    }

    /// The Reaver's shadow spinning (the Whirl): a ball round its
    /// middle, live, taking a fresh pass at everybody on its beat. Its
    /// first cut on a body marks it, once a spin.
    pub(in crate::state) fn spin_the_whirl(&mut self, effect: &mut Effect) {
        let every = t::whirl_every().max(1);
        let beat = effect.age > 1 && (effect.age - 1) % every == 0;
        if beat {
            // Another cut, but a single mark for the spin. Keep the
            // pack's marks ledger (drank) along with banked.
            effect.struck.clear();
        }
        let radius = effect.field_radius();
        let mid = effect.pos.add(V3::new(
            Fx::ZERO,
            t::body_height().mul(Fx::ratio(1, 2)),
            Fx::ZERO,
        ));
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, 0, FighterReach::Ball(mid, radius)) {
                continue;
            }
            let dealt = self.cut(i, effect, mid, effect.damage());
            if dealt > 0 && marks_once(effect, i) {
                shadow::mark(&mut self.players[i]);
            }
        }
        // The creature and the small bodies are asked about an upright
        // column, a fighter tall, centred on the ball's middle: the
        // crosshair's point is in it, and so is a knee-high body under
        // a whirl on the floor.
        let low = V3::new(
            mid.x,
            mid.y.sub(t::body_height().mul(Fx::ratio(1, 2))),
            mid.z,
        );
        self.shadow_blades_on_the_creatures(effect, 0, low, radius);
        // The small bodies on the beat (and the first frame) -- they
        // remember a cut themselves.
        if beat || effect.age == 1 {
            self.gore_critters(effect, low, radius, Fx::ONE);
        }
    }

    /// **The burst** as she collects her shadow: a thin disc round her
    /// waist, each body once, and marked.
    pub(in crate::state) fn burst_the_shadow(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        let band = t::disc_thickness();
        let mid = effect.pos.add(V3::new(
            Fx::ZERO,
            t::body_height().mul(Fx::ratio(1, 2)),
            Fx::ZERO,
        ));
        for i in 0..MAX_PLAYERS {
            let q = self.players[i];
            let across = V3::new(q.pos.x.sub(mid.x), Fx::ZERO, q.pos.z.sub(mid.z)).flat_len();
            let level = mid.y.raw() >= q.pos.y.sub(band).raw()
                && mid.y.raw() <= q.pos.y.add(q.hurt_height()).add(band).raw();
            if !self.effects_reach(i, effect.owner)
                || effect.already_hit(0, i)
                || !level
                || across.raw() > radius.add(t::body_radius()).raw()
            {
                continue;
            }
            effect.take_hit(0, i);
            let dealt = self.cut(i, effect, mid, effect.damage());
            if dealt > 0 && marks_once(effect, i) {
                shadow::mark(&mut self.players[i]);
            }
        }
        let low = V3::new(mid.x, mid.y.sub(band), mid.z);
        self.shadow_blades_on_the_creatures(effect, 0, low, radius);
        if effect.age == 1 {
            self.gore_critters(effect, low, radius, Fx::ONE);
        }
    }

    /// Thrown blades, each its own part: a body is cut once by each
    /// blade that reaches it, and marked once by the throw.
    pub(in crate::state) fn throw_the_fan(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        let ground = self.terrain();
        for blade in 0..moves::reaver::blades(effect.slot) {
            let at = effect.fan_blade_at(blade, &ground);
            for i in 0..MAX_PLAYERS {
                if !self.takes(i, effect, blade, FighterReach::Ball(at, radius)) {
                    continue;
                }
                let dealt = self.cut(i, effect, at, effect.damage());
                if dealt > 0 && marks_once(effect, i) {
                    shadow::mark(&mut self.players[i]);
                }
            }
            self.shadow_blades_on_the_creatures(effect, blade, at, radius);
            self.gore_critters(effect, at, radius, Fx::ONE);
        }
    }
}

//! **What the Dual mage leaves in the world does, frame by frame**: one method
//! for each kind of effect, called from `World::apply_effect`.

use super::super::*;

impl World {
    /// The light Lance's burst, where the line ran out. One pass: it
    /// catches each body once and then hangs there for a few frames
    /// being looked at, which is the whole of what a detonation is.
    pub(in crate::state) fn burst_the_lance(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, 0, FighterReach::Ball(effect.pos, radius)) {
                continue;
            }
            let dealt = self.cut(i, effect, effect.pos, effect.kind.damage(&effect.source()));
            let owed = effect.leeched(dealt);
            self.players[effect.owner as usize].heal(owed);
        }
        // And the creature, once. A burst is not a field: it is marked
        // spent the moment it actually connects, rather than every
        // frame it exists, so that walking a Ridgeback into one late
        // still costs it something.
        let each = self.gore_each(effect, 0, effect.pos, radius, Fx::ONE);
        for (slot, dealt) in each.into_iter().enumerate() {
            if dealt > 0 {
                let owed = effect.leeched(dealt);
                self.players[effect.owner as usize].heal(owed);
                effect.take_hit(0, quarry_victim(slot));
            }
        }
        // And the small bodies in it, on the burst's first frame only:
        // a burst is one pass, and they have no bit in its memory.
        if effect.age == 1 {
            let dealt = self.gore_critters(effect, effect.pos, radius, Fx::ONE);
            let owed = effect.leeched(dealt);
            self.players[effect.owner as usize].heal(owed);
        }
    }

    /// The dark Lance. Two effects in one lifetime: a line looking for
    /// something, and then a leash.
    ///
    /// The catch window is the **move's own active frames**, read off
    /// its row rather than written down here, so the line is live for
    /// exactly as long as the hitbox of any other move would be. Caught
    /// nothing by the end of it and the effect is spent -- the line is
    /// still thrown and still drawn for those frames, because a whiff
    /// you cannot see is a whiff you cannot learn from, but a tether
    /// with nothing on the end of it is a thing the overlay would draw
    /// and the player would believe.
    pub(in crate::state) fn hold_the_tether(&mut self, effect: &mut Effect) {
        let thrown_for = effect.source().active.max(1);
        if effect.caught().is_none() {
            let radius = effect.field_radius();
            let far = effect.pos.add(effect.dir.scale(effect.reach));
            for i in 0..MAX_PLAYERS {
                if !self.effects_reach(i, effect.owner)
                    || !self.on_the_line(i, effect.pos, far, radius)
                {
                    continue;
                }
                effect.take_hit(0, i);
                // **Guard denies the hold.** The line still lands as an
                // ordinary blow -- blockstun, the shove, all of it --
                // and then goes slack, which is the counterplay a drain
                // that lasts two seconds has to have. Asked before
                // `cut`, because `cut` answers the same question
                // internally and only gives back damage, and a tether
                // whose attach condition was "dealt more than nought"
                // would also refuse to take hold of somebody at one
                // health.
                let (guarding, _) =
                    guard_against(&self.players[i], effect.pos, effect.source().unblockable);
                self.cut(i, effect, effect.pos, effect.source().damage);
                if guarding {
                    effect.forget_hits();
                    effect.life = effect.age;
                }
                break;
            }
            // The one pass it gets at the creature, on the same frames.
            self.feed_the_caster(effect, 0, far, radius);
            // And at a small body anywhere along the line -- the same
            // line `on_the_line` holds a fighter to. It cuts; it does
            // not hold one (`docs/design/critters.md`).
            let dealt =
                self.gore_critters_by(effect, EffectReach::Line(effect.pos, far, radius), Fx::ONE);
            let owed = effect.leeched(dealt);
            self.players[effect.owner as usize].heal(owed);
            if effect.caught().is_none() && effect.age >= thrown_for {
                effect.life = effect.age;
            }
        }
        if let Some(victim) = effect.caught() {
            let owner = effect.owner as usize;
            let apart = V3::new(
                self.players[victim].pos.x.sub(self.players[owner].pos.x),
                Fx::ZERO,
                self.players[victim].pos.z.sub(self.players[owner].pos.z),
            )
            .flat_len();
            // **The leash is the cost of the ability, and it is the one
            // number on this class the depth curve does not touch.**
            // Depth buys her a harder drain and a longer hold, which is
            // power; how far she may stray from what she caught is a
            // *rule*, and the rule is the whole ability -- a fragile
            // melee mage has to stand next to the thing she is draining.
            // A leash that grew with the bar would hand the deep version
            // of the cast the one thing it is supposed to have to pay
            // for, and at the edge it would reach most of the arena.
            let leash = t::tether_leash();
            if apart.raw() > leash.raw() || self.players[victim].health <= 0 {
                effect.life = effect.age;
            } else if effect.ticks_now() {
                self.drain(victim, effect);
            }
        }
    }

    /// Judgement's field. The strike already happened; this is the
    /// ground it left, and it points two ways at once -- it burns
    /// anybody standing in it and it makes her fast while she is in it.
    pub(in crate::state) fn burn_the_judgement(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        if effect.ticks_now() {
            for i in 0..MAX_PLAYERS {
                if self.effects_reach(i, effect.owner) && self.inside(i, effect.pos, radius) {
                    self.drain(i, effect);
                }
            }
            self.feed_the_caster(effect, 0, effect.pos, radius);
        }
        let owner = effect.owner as usize;
        if self.inside(owner, effect.pos, radius) {
            // Refreshed every frame she is in it and given the same
            // tail a slow has, so walking out of it runs down rather
            // than snapping off at the edge.
            self.players[owner].hasten(t::slow_frames());
        }
    }

    /// **Binary's twin stars** (2026-10-12): round her, live. Each
    /// strikes a body it passes through once a window -- the dark star
    /// (part 0) curses, the light star (part 1) purges at the power the
    /// stars were raised with, her lower bar.
    pub(in crate::state) fn turn_the_stars(&mut self, effect: &mut Effect) {
        let owner = effect.owner as usize;
        let o = self.players[owner];
        if o.health <= 0 {
            effect.age = effect.life;
            return;
        }
        effect.home = V3::new(
            o.pos.x,
            o.pos.y.add(t::body_height().mul(Fx::ratio(1, 2))),
            o.pos.z,
        );
        if effect.age % t::binary_every().max(1) == 0 {
            effect.forget_hits();
        }
        let radius = effect.field_radius();
        for star in 0..2 {
            let at = effect.star_at(star);
            for i in 0..MAX_PLAYERS {
                if !self.takes(i, effect, star, FighterReach::Ball(at, radius)) {
                    continue;
                }
                let dealt = self.cut(i, effect, at, effect.damage());
                if dealt > 0 {
                    dual::landed_a_hit(&mut self.players[owner]);
                    if star == 0 {
                        let v = &mut self.players[i];
                        dual::lay_curse(&mut v.curse, &mut v.curse_clock, owner, 1);
                    } else {
                        purge_the_fighter(&mut self.players, owner, i, effect.power);
                    }
                }
            }
            let cut = self.gore_each(effect, star, at, radius, Fx::ONE);
            for (slot, dealt) in cut.iter().enumerate() {
                if *dealt > 0 {
                    if let Some(mut beast) = self.monsters[slot] {
                        dual::landed_a_hit(&mut self.players[owner]);
                        if star == 0 {
                            dual::lay_curse(&mut beast.curse, &mut beast.curse_clock, owner, 1);
                        } else {
                            purge_the_creature(&mut beast, &mut self.players[owner], effect.power);
                        }
                        self.monsters[slot] = Some(beast);
                    }
                }
            }
            // A critter is knee-high: the star passes over it at her
            // waist, so for the small bodies its strike is a column
            // up from the floor through it (bestiary A1).
            let floor = effect.home.y.sub(t::body_height().mul(Fx::ratio(1, 2)));
            self.gore_critters(effect, V3::new(at.x, floor, at.z), radius, Fx::ONE);
        }
    }

    /// **The Abyss** (2026-10-12): a black sun. Whoever is under it is
    /// pinned where they stand, ticks, drains back to her, and gains a
    /// curse stack every `abyss, curses every`; on its last frame it
    /// collapses in one more blow. It drags nobody anywhere.
    pub(in crate::state) fn open_the_abyss(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        let owner = effect.owner as usize;
        let cursing = effect.age % t::abyss_curse_every().max(1) == 0;
        // The last frame the effect is applied on: it is gone before
        // `apply_effect` is asked on the next.
        let collapsing = effect.age.saturating_add(1) >= effect.life;
        for i in 0..MAX_PLAYERS {
            if !self.effects_reach(i, effect.owner) || !self.inside(i, effect.pos, radius) {
                continue;
            }
            if !self.players[i].untouchable() {
                self.players[i].slow(2, t::root_slow());
            }
            if effect.ticks_now() {
                let dealt = self.cut(i, effect, effect.pos, effect.damage());
                if dealt > 0 {
                    self.players[owner].heal(effect.leeched(dealt));
                    dual::landed_a_hit(&mut self.players[owner]);
                }
            }
            if cursing && !self.players[i].untouchable() {
                let v = &mut self.players[i];
                dual::lay_curse(&mut v.curse, &mut v.curse_clock, owner, 1);
            }
            if collapsing {
                let dealt = self.cut(i, effect, effect.pos, t::abyss_collapse());
                if dealt > 0 {
                    dual::landed_a_hit(&mut self.players[owner]);
                }
            }
        }
        for slot in 0..crate::monster::MAX_MONSTERS {
            let Some(mut beast) = self.monsters[slot] else {
                continue;
            };
            if !beast.alive()
                || beast
                    .part_struck(effect.pos, radius, t::body_height())
                    .is_none()
            {
                continue;
            }
            root_the_creature(&mut beast, 2);
            if cursing {
                dual::lay_curse(&mut beast.curse, &mut beast.curse_clock, owner, 1);
            }
            self.monsters[slot] = Some(beast);
        }
        if effect.ticks_now() {
            let cut = self.gore_each(effect, 0, effect.pos, radius, Fx::ONE);
            for dealt in cut.iter() {
                if *dealt > 0 {
                    self.players[owner].heal(effect.leeched(*dealt));
                    dual::landed_a_hit(&mut self.players[owner]);
                }
            }
            // A tick is a fresh pass at the animal.
            effect.forget_hits();
            self.gore_critters(effect, effect.pos, radius, Fx::ONE);
        }
        if collapsing {
            effect.forget_hits();
            let share = Fx::ratio(t::abyss_collapse(), effect.damage().max(1));
            self.gore_each(effect, 0, effect.pos, radius, share);
        }
    }

    /// **A burst** (2026-10-12): one frame of hitting in a disc, at
    /// whoever is inside it, once; the rest of its life is the picture.
    /// Which burst it is is its slot. The Shadowstep's arrival lays its
    /// curse; Phase's flash is only light; Judgement's outer columns
    /// -- `banked` of them round `pos`, `judgement, columns stand
    /// apart` out -- purge like the middle one; Apotheosis purges every
    /// curse in it at the top of her power.
    pub(in crate::state) fn run_the_burst(&mut self, effect: &mut Effect) {
        if effect.age != 1 {
            return;
        }
        let owner = effect.owner as usize;
        let radius = effect.field_radius();
        let apotheosis = effect.slot == crate::effects::APOTHEOSIS;
        let damage = if apotheosis {
            t::apotheosis_damage()
        } else {
            effect.damage()
        };
        let centres: [Option<V3>; crate::effects::BURST_CENTRES] =
            std::array::from_fn(|k| effect.burst_at(k));
        for at in centres.into_iter().flatten() {
            for i in 0..MAX_PLAYERS {
                // Judgement's middle column is the move's own blow: a
                // fighter it already reaches is not struck again by
                // the ring round it.
                let in_the_middle =
                    effect.slot == moves::dual::JUDGEMENT && self.inside(i, effect.pos, radius);
                if !self.effects_reach(i, effect.owner)
                    || effect.already_hit(0, i)
                    || in_the_middle
                    || !self.inside(i, at, radius)
                {
                    continue;
                }
                effect.take_hit(0, i);
                let dealt = self.cut(i, effect, at, damage);
                if dealt > 0 {
                    dual::landed_a_hit(&mut self.players[owner]);
                }
                if apotheosis {
                    purge_the_fighter(&mut self.players, owner, i, t::depth_ceiling());
                } else if dealt > 0 {
                    spell_lands_on_fighter(&mut self.players, owner, i, effect.slot);
                }
            }
            let share = Fx::ratio(damage, effect.damage().max(1));
            let cut = self.gore_each(effect, 0, at, radius, share);
            for (slot, dealt) in cut.into_iter().enumerate() {
                let Some(mut beast) = self.monsters[slot] else {
                    continue;
                };
                let inside =
                    beast.alive() && beast.part_struck(at, radius, t::body_height()).is_some();
                if apotheosis && inside {
                    purge_the_creature(&mut beast, &mut self.players[owner], t::depth_ceiling());
                } else if dealt > 0 {
                    dual::landed_a_hit(&mut self.players[owner]);
                    spell_lands_on_creature(&mut beast, &mut self.players, owner, effect.slot);
                }
                self.monsters[slot] = Some(beast);
            }
            let reach = EffectReach::Column(at, radius);
            if self.gore_bred_by(effect, reach, share) > 0 {
                dual::landed_a_hit(&mut self.players[owner]);
                if !apotheosis {
                    landed_by_the_mage(&mut self.players[owner], effect.slot);
                }
            }
            self.gore_the_pack_by(effect, reach, share);
        }
    }

    /// **A sigil** (2026-10-12): consecrated ground. Anybody else
    /// standing in it burns on the tick; her own ward is the world's
    /// business once a frame (`step_spellbook`), not the sigil's.
    pub(in crate::state) fn light_the_sigil(&mut self, effect: &mut Effect) {
        if !effect.ticks_now() {
            return;
        }
        // A burn, not a blow: Judgement's field's `drain`, which hurts
        // and does not stun.
        let radius = effect.field_radius();
        for i in 0..MAX_PLAYERS {
            if self.effects_reach(i, effect.owner) && self.inside(i, effect.pos, radius) {
                self.drain(i, effect);
            }
        }
        effect.forget_hits();
        self.feed_the_caster(effect, 0, effect.pos, radius);
    }
}

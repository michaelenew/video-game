//! **What the Blood mage leaves in the world does, frame by frame**: one method
//! for each kind of effect, called from `World::apply_effect`.

use super::super::*;

impl World {
    /// Drain *and* slow. The slow is the part that matters: damage alone
    /// makes a puddle you step out of, and the slow is what makes leaving
    /// cost time -- which is what turns it into something you put
    /// *between* yourself and someone else.
    /// The spike standing out of the floor. On bare ground it has
    /// already done its work -- the move's own disc hit on the frame
    /// it appeared -- and this is the thing you can see from across
    /// the arena. Erupted from a pool it is the hit: everything
    /// standing in the pool's disc, on its first frame, launched and
    /// slowed at the move's damage. Nothing ticks and nothing drains;
    /// the spike either seeds a pool or cashes one in, and both are
    /// one event the other player can watch happen.
    pub(in crate::state) fn raise_the_spike(&mut self, effect: &mut Effect) {
        // A field of spikes (the third tier) comes up again every
        // `tuning::spike_wave_every`, and each wave can catch anybody
        // the last one did.
        let every = t::spike_wave_every().max(1);
        let wave = effect.banked == SPIKE_FIELD && effect.age > 1 && (effect.age - 1) % every == 0;
        if wave {
            effect.forget_hits();
        }
        let spreading = effect.spreads() && effect.age <= t::erupt_spread();
        if effect.erupted() && (effect.age == 1 || wave || spreading) {
            let volume = effect.spike_volume();
            let m = effect.source();
            // **An eruption sets off what its edge reaches**, as it
            // spreads (2026-10-19): each stain it touches lights.
            if spreading && (effect.owner as usize) < MAX_PLAYERS {
                // What it sets off past its edge grows with it, so
                // each blast reaches the next as it spreads rather
                // than on its first frame.
                let spread = t::erupt_spread().max(1) as i32;
                let grown = Fx::ratio((effect.age as i32).clamp(1, spread), spread);
                let past = t::erupt_chain().mul(grown).sub(t::erupt_chain());
                self.light_round(effect.owner as usize, effect.pos, volume.radius.add(past));
            }
            let mut landed = 0;
            for i in 0..MAX_PLAYERS {
                let p = self.players[i];
                if !self.effects_reach(i, effect.owner)
                    || effect.already_hit(0, i)
                    || !volume.contains(effect.pos, p.pos, t::body_radius(), p.hurt_height())
                {
                    continue;
                }
                effect.take_hit(0, i);
                let blow = Fx::from_int(m.damage).mul(spike_share(effect)).to_int();
                let dealt = self.cut(i, effect, effect.pos, blow);
                self.players[i].slow(t::slow_frames(), t::spike_slow());
                let owed = effect.leeched(dealt);
                self.players[effect.owner as usize].heal(owed);
                landed += dealt;
            }
            let share = spike_share(effect);
            let each = self.gore_each(effect, 0, effect.pos, volume.radius, share);
            // **A spreading eruption hits a creature once** (2026-10-19):
            // a spike is not a pass the creature path keeps books on,
            // which did not matter while it hit only on its first
            // frame. A spread asks on every frame of it, and without
            // this a Ridgeback took the eruption on each of them.
            for (slot, &got) in each.iter().enumerate() {
                if got > 0 {
                    effect.take_hit(0, quarry_victim(slot));
                }
            }
            // The small bodies have no such book on an effect but
            // their own searing, so a spread meets them once, at its
            // full size.
            let critters_now = if effect.spreads() {
                effect.age == t::erupt_spread()
            } else {
                effect.age == 1 || wave
            };
            let dealt = each.iter().sum::<i32>()
                + if critters_now {
                    self.gore_critters(effect, effect.pos, volume.radius, share)
                } else {
                    0
                };
            let owed = effect.leeched(dealt);
            self.players[effect.owner as usize].heal(owed);
            landed += dealt;
            if effect.age == 1 && landed > 0 {
                self.erupt_from_a_hit(effect, landed);
            }
        }
    }

    /// The blade. One pass out, one back, and it cuts each victim once
    /// per pass. What it takes is banked rather than paid, and arrives
    /// when the blade does -- see `pay_out`.
    pub(in crate::state) fn run_the_bloodletter(&mut self, effect: &mut Effect) {
        let at = effect.blade_at();
        let radius = effect.field_radius();
        let pass = effect.pass();
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, pass, FighterReach::Ball(at, radius)) {
                continue;
            }
            effect.banked += self.cut(i, effect, at, effect.source().damage);
        }
        effect.banked += self.gore_the_creature(effect, pass, at, radius);
        // The return leg crossing pools on the floor is a small drink
        // on the way back -- each pool once per blade. Only on the way
        // home: the throw is a cut, and the health is where the cut
        // lands.
        if effect.returning() {
            let m = effect.source();
            for slot in 0..MAX_EFFECTS {
                if effect.drank_from(slot) {
                    continue;
                }
                let over = self.effects[slot].is_some_and(|pool| {
                    pool.is_a_pool()
                        && pool.owner == effect.owner
                        && pool.covers(V3::new(at.x, pool.pos.y, at.z))
                });
                if over {
                    effect.mark_drank(slot);
                    self.drink_from(slot, effect.owner as usize, &m);
                }
            }
        }
    }

    /// The bolt. Straight out along the line and spent on the first
    /// body it reaches: the cut lands and the bleed opens, and from
    /// then on the victim's own feet make the pools. A guarded bolt is
    /// still spent -- it hit something -- and opens nothing.
    pub(in crate::state) fn run_the_haemorrhage(&mut self, effect: &mut Effect) {
        let at = effect.bolt_at();
        let radius = effect.field_radius();
        let mut spent = false;
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, 0, FighterReach::Ball(at, radius)) {
                continue;
            }
            let dealt = self.cut(i, effect, at, effect.source().damage);
            if dealt > 0 {
                self.players[i].bleed(effect.owner, t::bleed_lasts());
            }
            spent = true;
        }
        // **The creature bleeds** (2026-10-09): what the bolt cuts on
        // it opens a bleed, ticking and spilling under it as a
        // fighter's does. See `World::bleed_the_creatures`.
        let cut = self.gore_each(effect, 0, at, radius, Fx::ONE);
        for (slot, dealt) in cut.iter().enumerate() {
            if *dealt > 0 {
                spent = true;
                if t::bleed_on_creatures() {
                    if let Some(beast) = self.monsters[slot].as_mut() {
                        beast.bleeding = beast.bleeding.max(t::bleed_lasts());
                        beast.bled_by = effect.owner;
                    }
                }
            }
        }
        if self.gore_critters(effect, at, radius, Fx::ONE) > 0 {
            spent = true;
        }
        if spent {
            effect.age = effect.life;
        }
    }

    /// The Blood nova: on its first frame, everyone inside is hurt and
    /// thrown outward from where she stood; the creature is hurt.
    pub(in crate::state) fn burst_the_nova(&mut self, effect: &mut Effect) {
        if effect.age != 1 {
            return;
        }
        let radius = effect.field_radius();
        let centre = V3::new(
            effect.pos.x,
            effect.pos.y.add(t::body_height().mul(Fx::ratio(1, 2))),
            effect.pos.z,
        );
        // What it is worth: the Tides' tier, a burst's own number
        // when it carries one (an exploding stain), or the row's.
        let blow = nova_blow(effect);
        for i in 0..MAX_PLAYERS {
            if self.effects_reach(i, effect.owner) && self.inside(i, centre, radius) {
                self.cut(i, effect, effect.pos, blow);
            }
        }
        let share = Fx::ratio(blow, effect.damage().max(1));
        self.gore_each(effect, 0, effect.pos, radius, share);
        self.gore_critters(effect, effect.pos, radius, share);
    }

    /// The Nail: the Haemorrhage's flight, spent on the first body it
    /// reaches. In the air, that body is pinned; on the floor, hit.
    pub(in crate::state) fn drive_the_nail(&mut self, effect: &mut Effect) {
        let at = effect.bolt_at();
        let radius = effect.field_radius();
        let mut spent = false;
        for i in 0..MAX_PLAYERS {
            if !self.takes(i, effect, 0, FighterReach::Ball(at, radius)) {
                continue;
            }
            let aloft = !self.players[i].grounded;
            let dealt = self.cut(i, effect, at, effect.source().damage);
            if dealt > 0 && aloft && t::nail_pin() > 0 {
                let q = &mut self.players[i];
                q.seized(NAILED, t::nail_pin(), 0);
                q.vel = V3::ZERO;
                q.grounded = false;
            }
            spent = true;
        }
        if self.gore_the_creature(effect, 0, at, radius) > 0 {
            spent = true;
        }
        if spent {
            effect.age = effect.life;
        }
    }

    /// Four arms, each its own skillshot, and all four of them the price
    /// of the root. Every arm is tested separately and remembers who it
    /// has already caught, because "hit by all four" is a question about
    /// *different* arms and one shared mask could not tell them apart.
    pub(in crate::state) fn close_the_grasp(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius();
        for arm in 0..GRASP_ARMS {
            let at = effect.arm_at(arm);
            for i in 0..MAX_PLAYERS {
                if !self.takes(i, effect, arm, FighterReach::Ball(at, radius)) {
                    continue;
                }
                let dealt = self.cut(i, effect, at, effect.source().damage);
                let owed = effect.leeched(dealt);
                self.players[effect.owner as usize].heal(owed);
                // Caught by every one of them. The arms close, hold you
                // where they closed, and then drag you back to the
                // caster -- see `drag_the_held`.
                //
                // **The grab waits for all four**, and that is not a
                // choice about flavour. A grab hauls its victim toward
                // the caster, so one applied by the first arm to connect
                // would pull them out from under the other three -- the
                // bottom pair land a frame before the top pair -- and
                // the catch would cancel itself.
                if effect.parts_landed(i, GRASP_ARMS) == GRASP_ARMS {
                    let caught = effect.source().grabs;
                    if caught > 0 {
                        self.players[i].seized(effect.owner, caught, t::grasp_bind());
                    }
                    // Somebody is in the arms, so they are not free to
                    // pull on anything else.
                    self.players[effect.owner as usize].haul = 0;
                }
            }
            let dealt = self.gore_the_creature(effect, arm, at, radius);
            let owed = effect.leeched(dealt);
            self.players[effect.owner as usize].heal(owed);
        }
    }
}

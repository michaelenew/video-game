//! **What the Elementalist leaves in the world does, frame by frame**: one method
//! for each kind of effect, called from `World::apply_effect`.

use super::super::*;

impl World {
    /// A fire pillar burning everything that stands in it, on its tick.
    pub(in crate::state) fn burn_in_the_pillar(&mut self, effect: &mut Effect) {
        if effect.ticks_now() {
            self.burn_the_pillar(effect, effect.pos);
        }
    }

    /// The exact same burn a standing pillar gives -- same two
    /// volumes, same tick, same number -- centred on the tornado's own
    /// live position instead of the spot it was cast on. What is new
    /// is the catch: the first frame it reaches somebody, the same
    /// eruption a fire pillar already throws the instant it is cast
    /// (see `hitbox`, reused via `effect.source()`) lands on them once
    /// more, as a real hitstun -- not extra damage, the burn already
    /// has that. That stagger is not a flourish: `Player`'s own
    /// grounded movement *sets* velocity from the stick every frame a
    /// fighter is free to act, which would erase the pull and the
    /// carry below before either ever moved anyone. Stunned, movement
    /// instead decays whatever velocity is already there (see
    /// `step_player`'s `stunned()` branch), which is the one state
    /// they can actually win inside. Once the stagger runs out a
    /// fighter is free again and can walk or jump clear -- the pull
    /// and the carry keep trying regardless, but their own legs win
    /// the moment they are allowed to use them.
    pub(in crate::state) fn run_the_tornado(&mut self, effect: &mut Effect) {
        let at = effect.tornado_pos();
        if effect.ticks_now() {
            self.burn_the_pillar(effect, at);
        }
        let (base, column) = effect.pillar_volumes();
        let radius = t::body_radius();
        let height = t::body_height();
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            if !self.effects_reach(i, effect.owner)
                || (!base.contains(at, p.pos, radius, height)
                    && !column.contains(at, p.pos, radius, height))
            {
                continue;
            }
            if effect.take_hit(0, i) {
                let m = effect.source();
                let (guarding, parried) = guard_against(&self.players[i], at, m.unblockable);
                apply_hit(
                    &mut self.players[i],
                    Hit {
                        damage: 0,
                        hitstun: m.hitstun,
                        blockstun: m.blockstun,
                        knockback: Fx::ZERO,
                        launch: Fx::ZERO,
                        grabs: 0,
                        by: effect.owner,
                        dir: V3::ZERO,
                        blocked: guarding,
                        parried,
                        interrupts: true,
                        floors: true,
                    },
                );
                if parried {
                    self.players[i].parried = PARRY_FLOURISH;
                }
            }
            // Carried first: moved by exactly as far as the tornado's
            // own centre moves this frame, the same way a rising
            // stone carries whoever is standing on it (see
            // `stones::resolve_body`) -- not by accelerating his
            // velocity toward the tornado's, which can never actually
            // catch up: `step_player`'s `stunned` branch decays
            // whatever velocity a stunned fighter already has every
            // single frame, so a steering force has to first cancel
            // that decay before it can add anything, and it never
            // fully does. Moving him with it directly cannot fall
            // behind at all.
            let step = effect.dir.scale(t::tornado_speed().mul(DT));
            self.players[i].pos.x = self.players[i].pos.x.add(step.x);
            self.players[i].pos.z = self.players[i].pos.z.add(step.z);
            // The suck, against where the carry just put him rather
            // than where he stood at the top of the frame -- `at` is
            // already this frame's centre, and the carry just moved
            // him to keep pace with it, so measuring against his
            // stale, pre-carry position would read the tornado's own
            // stride as if it were distance to close, and pull him
            // forward on top of a ride that already keeps up on its
            // own. What is left once the carry is accounted for is
            // genuine radial drift -- off to one side of the axis,
            // say -- and that is what the pull is actually for.
            let apart = V3::new(
                self.players[i].pos.x.sub(at.x),
                Fx::ZERO,
                self.players[i].pos.z.sub(at.z),
            );
            let dist = apart.flat_len();
            if dist.raw() > 0 {
                let inward = apart.normalized();
                let pull = t::tornado_pull().mul(DT);
                self.players[i].vel.x = self.players[i].vel.x.sub(inward.x.mul(pull));
                self.players[i].vel.z = self.players[i].vel.z.sub(inward.z.mul(pull));
            }
        }
    }

    /// A column of rising air. Everybody in it goes up once -- no
    /// stun; the move's own disc gave the first ones theirs -- and on
    /// its first frame every stone in it is lofted.
    pub(in crate::state) fn blow_the_updraft(&mut self, effect: &mut Effect) {
        let slab = effect.draft_volume();
        let (radius, height) = (t::body_radius(), t::body_height());
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            if self.effects_reach(i, effect.owner)
                && !effect.already_hit(0, i)
                && slab.contains(effect.pos, p.pos, radius, height)
            {
                effect.take_hit(0, i);
                self.players[i].vel.y = self.players[i].vel.y.max(t::updraft_lift());
                self.players[i].grounded = false;
                lifted_out_of_a_slam(&mut self.players[i]);
            }
        }
        self.ride_the_thermal(effect);
        self.burn_in_the_draft(effect);
        if effect.age == 1 {
            let inside = stones::within(&self.players, effect.pos, effect.reach);
            for (index, hit) in inside.into_iter().enumerate() {
                if hit {
                    stones::loft(&mut self.players, index, t::updraft_stone_lift());
                }
            }
        }
    }

    /// A column of falling air, under her. Airborne bodies in it are
    /// held at the drive -- the disc spiked them on the first frame,
    /// this keeps them coming -- and stones in it come down: a lofted
    /// one driven to the floor, a standing one pressed into it, leaving
    /// broken ground where it stood. Once per stone, on the bits
    /// `banked` lends for it.
    pub(in crate::state) fn blow_the_downdraft(&mut self, effect: &mut Effect) {
        self.burn_in_the_draft(effect);
        let slab = effect.draft_volume();
        let (radius, height) = (t::body_radius(), t::body_height());
        let drive = Fx::ZERO.sub(t::downdraft_drive());
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            if self.effects_reach(i, effect.owner)
                && !p.grounded
                && slab.contains(effect.pos, p.pos, radius, height)
            {
                self.players[i].vel.y = self.players[i].vel.y.min(drive);
            }
        }
        let inside = stones::within(&self.players, effect.pos, effect.reach);
        for (index, hit) in inside.into_iter().enumerate() {
            let bit = 1i32 << index;
            if !hit || effect.banked & bit != 0 {
                continue;
            }
            if stones::resting(&self.players, index) {
                effect.banked |= bit;
                if let Some(middle) = stones::destroy(&mut self.players, index) {
                    let across = t::structure_radius().mul(Fx::from_int(2));
                    let owner = self.players[effect.owner as usize];
                    let from = V3::new(
                        middle.x.sub(owner.facing.x.mul(t::structure_radius())),
                        self.terrain().ground_under(middle),
                        middle.z.sub(owner.facing.z.mul(t::structure_radius())),
                    );
                    spawn_effect(
                        &mut self.effects,
                        Effect::cast(
                            EffectKind::Rough,
                            effect.owner,
                            effect.class,
                            SLOT_COMMITTED,
                            from,
                            owner.facing,
                            across,
                        ),
                    );
                }
            } else {
                stones::press(&mut self.players, index, t::downdraft_drive());
            }
        }
    }

    /// The air breaking outward from her feet: one shove, on the first
    /// frame, and then only the picture. A brief stagger goes with it,
    /// because a fighter free to act sets his own velocity from the
    /// stick and would erase the shove before it moved him.
    pub(in crate::state) fn spread_the_air_ring(&mut self, effect: &mut Effect) {
        if effect.age != 1 {
            return;
        }
        let radius = t::air_ring_radius();
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            let apart = V3::new(
                p.pos.x.sub(effect.pos.x),
                Fx::ZERO,
                p.pos.z.sub(effect.pos.z),
            );
            if !self.effects_reach(i, effect.owner)
                || apart.flat_len().raw() > radius.add(t::body_radius()).raw()
            {
                continue;
            }
            let away = if apart.flat_len().raw() > 0 {
                apart.normalized()
            } else {
                self.players[effect.owner as usize].facing
            };
            let (guarding, parried) = guard_against(&p, effect.pos, true);
            apply_hit(
                &mut self.players[i],
                Hit {
                    damage: 0,
                    hitstun: t::air_ring_stagger(),
                    blockstun: t::air_ring_stagger(),
                    knockback: t::air_ring_push(),
                    launch: Fx::ZERO,
                    grabs: 0,
                    by: effect.owner,
                    dir: away,
                    blocked: guarding,
                    parried,
                    interrupts: true,
                    floors: true,
                },
            );
        }
    }

    /// A ring of fire racing outward: each body it passes takes one
    /// hit and is shoved along with it.
    pub(in crate::state) fn spread_the_ring(&mut self, effect: &mut Effect) {
        let shadow = effect.kind == EffectKind::ShadowRing;
        let (width, stagger, push) = if shadow {
            (
                t::shadow_ring_width(),
                t::shadow_ring_stagger(),
                t::shadow_ring_push(),
            )
        } else {
            (
                t::fire_ring_width(),
                t::fire_ring_stagger(),
                t::fire_ring_push(),
            )
        };
        let r = effect.ring_radius();
        let band = width.add(t::body_radius());
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            let apart = V3::new(
                p.pos.x.sub(effect.pos.x),
                Fx::ZERO,
                p.pos.z.sub(effect.pos.z),
            );
            let dist = apart.flat_len();
            if !self.effects_reach(i, effect.owner)
                || effect.already_hit(0, i)
                || dist.sub(r).abs().raw() > band.raw()
                || !p.grounded && p.pos.y.raw() > effect.pos.y.add(t::body_height()).raw()
            {
                continue;
            }
            effect.take_hit(0, i);
            let away = if dist.raw() > 0 {
                apart.normalized()
            } else {
                self.players[effect.owner as usize].facing
            };
            let (guarding, parried) = guard_against(&p, effect.pos, false);
            apply_hit(
                &mut self.players[i],
                Hit {
                    damage: effect.damage(),
                    hitstun: stagger,
                    blockstun: stagger,
                    knockback: push,
                    launch: Fx::ZERO,
                    grabs: 0,
                    by: effect.owner,
                    dir: away,
                    blocked: guarding,
                    parried,
                    interrupts: true,
                    floors: true,
                },
            );
            if parried {
                self.players[i].parried = PARRY_FLOURISH;
            }
        }
        // The Plunge's ring reaches the creature and the small bodies
        // too, once each, inside its live radius: what it is for is
        // the feeling of the blow landing, and a hunt is most of the
        // game.
        if shadow {
            let reach = r.add(width);
            for slot in 0..MAX_MONSTERS {
                self.gore_for_a_share(slot, effect, 0, effect.pos, reach, Fx::ONE);
            }
            self.gore_critters_by(effect, EffectReach::Column(effect.pos, reach), Fx::ONE);
        }
    }

    /// The shake: anybody **moving** through it, on the floor, is
    /// staggered once. Standing still is the answer, and it is the
    /// whole read. The eruption is `pay_out`'s, when the shake ends.
    pub(in crate::state) fn shake_the_quake(&mut self, effect: &mut Effect) {
        let radius = effect.field_radius().add(t::body_radius());
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            let apart = V3::new(
                p.pos.x.sub(effect.pos.x),
                Fx::ZERO,
                p.pos.z.sub(effect.pos.z),
            );
            if !self.effects_reach(i, effect.owner)
                || effect.already_hit(0, i)
                || !p.grounded
                || apart.flat_len().raw() > radius.raw()
                || p.vel.flat_len().raw() <= t::quake_still_speed().raw()
            {
                continue;
            }
            effect.take_hit(0, i);
            apply_hit(
                &mut self.players[i],
                Hit {
                    damage: 0,
                    hitstun: t::quake_stagger(),
                    blockstun: t::quake_stagger(),
                    knockback: Fx::ZERO,
                    launch: Fx::ZERO,
                    grabs: 0,
                    by: effect.owner,
                    dir: V3::ZERO,
                    blocked: false,
                    parried: false,
                    interrupts: true,
                    floors: true,
                },
            );
        }
    }

    /// Broken ground: felt through the feet, every frame, by anybody
    /// crossing it. Never the one who broke it -- her own scar slowing
    /// her would make the crack a thing thrown at herself.
    pub(in crate::state) fn drag_on_the_rough(&mut self, effect: &mut Effect) {
        let radius = t::body_radius();
        for i in 0..MAX_PLAYERS {
            let p = self.players[i];
            if self.effects_reach(i, effect.owner) && effect.roughens(p.pos, p.grounded, radius) {
                self.players[i].slow(t::slow_frames(), t::rough_slow());
            }
        }
    }

    /// A cloud of embers burns like a pillar does, on the same tick,
    /// inside the ball it occupies -- gently, because what it is for is
    /// lighting the shots that fly through it, and the burn is only
    /// what makes standing in one a mistake.
    pub(in crate::state) fn burn_in_the_embers(&mut self, effect: &mut Effect) {
        if effect.ticks_now() {
            let slab = effect.ember_volume();
            let radius = t::body_radius();
            let height = t::body_height();
            for i in 0..MAX_PLAYERS {
                let p = self.players[i];
                if self.effects_reach(i, effect.owner)
                    && slab.contains(effect.pos, p.pos, radius, height)
                {
                    self.drain(i, effect);
                }
            }
            self.feed_the_caster(effect, 0, effect.pos, slab.radius);
        }
    }

    /// The Fire carpet burns whoever touches the strip, on the tick.
    /// What it is *for* is the shot flown down it and the Thermal
    /// thrown along it; the burn is what makes it a thing in the way.
    pub(in crate::state) fn burn_on_the_carpet(&mut self, effect: &mut Effect) {
        self.sink_the_carpet(effect);
        if effect.ticks_now() {
            let (a, b) = effect.carpet_line();
            let radius = effect.field_radius();
            for i in 0..MAX_PLAYERS {
                if self.effects_reach(i, effect.owner) && self.on_the_line(i, a, b, radius) {
                    self.drain(i, effect);
                }
            }
            // The small bodies along the same line a fighter is held
            // to, and each creature where the strip passes nearest
            // its middle -- one burn a tick, wherever it is touched.
            self.gore_critters_by(effect, EffectReach::Line(a, b, radius), Fx::ONE);
            for slot in 0..MAX_MONSTERS {
                let Some(beast) = self.monsters[slot] else {
                    continue;
                };
                let (along, _, _) = crate::math::segment_closest(a, b, beast.pos, beast.pos);
                let nearest = crate::math::lerp3(a, b, along);
                let dealt = self.gore_for_a_share(slot, effect, 0, nearest, radius, Fx::ONE);
                let owed = effect.leeched(dealt);
                self.players[effect.owner as usize].heal(owed);
            }
        }
    }

    /// The Fire fountain: its first frames are the burst at her feet,
    /// the move's own hit once per body; after that a wash of fire
    /// standing where she took off, burning on the tick.
    pub(in crate::state) fn run_the_fountain(&mut self, effect: &mut Effect) {
        let wash = effect.fountain_volume();
        let (radius, height) = (t::body_radius(), t::body_height());
        if effect.age <= t::fountain_burst() {
            let burst = effect.source().radius;
            for i in 0..MAX_PLAYERS {
                if self.effects_reach(i, effect.owner)
                    && !effect.already_hit(0, i)
                    && self.inside(i, effect.pos, burst)
                {
                    effect.take_hit(0, i);
                    self.cut(i, effect, effect.pos, effect.source().damage);
                }
            }
            self.gore_the_creature(effect, 0, effect.pos, burst);
        } else if effect.ticks_now() {
            for i in 0..MAX_PLAYERS {
                let p = self.players[i];
                if self.effects_reach(i, effect.owner)
                    && wash.contains(effect.pos, p.pos, radius, height)
                {
                    self.drain(i, effect);
                }
            }
        }
    }
}

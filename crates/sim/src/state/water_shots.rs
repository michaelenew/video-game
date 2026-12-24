//! **What water leaves of a hurt** (`crate::water`, "a shot through water"):
//! the world's side of it, one question for each way something lands --
//! an effect, a fighter's volume, a creature's. A child of `state` so it
//! reaches the fighters' volumes; every damage path asks here rather than
//! working water out beside itself.

use super::*;
use crate::water::{self, Soak};

/// The middle of a body standing at `p`: where a hit is measured to.
pub(super) fn middle(p: &Player) -> V3 {
    V3::new(p.pos.x, p.pos.y.add(p.hurt_height().mul(HALF)), p.pos.z)
}

const HALF: Fx = Fx::ratio(1, 2);

impl World {
    /// Water's share of what `effect` deals at `at`: all of it for anything
    /// water does not touch, and everywhere there is no water.
    pub(super) fn soak_effect(&self, effect: &Effect, at: V3) -> Fx {
        let soak = effect.water();
        if soak == Soak::No || !self.valley.on {
            return Fx::ONE;
        }
        let ground = self.terrain();
        match soak {
            Soak::No => Fx::ONE,
            Soak::Shot => {
                // Along its own path: from where it was thrown, and the
                // whirl's from the hand that threw it.
                let from = match self.players.get(effect.owner as usize) {
                    Some(owner) if effect.kind == EffectKind::ShadowWhirl => middle(owner),
                    _ => effect.pos,
                };
                water::shot_from(&ground, from, at)
            }
            Soak::Strike => water::from_above(&ground, at),
            Soak::Fire => water::fire_at(&ground, at),
        }
    }

    /// Water's share of what the volume `attacker` has out deals at `at`.
    pub(super) fn soak_swing(&self, attacker: &Player, at: V3) -> Fx {
        if !self.valley.on {
            return Fx::ONE;
        }
        let Some(kind) = attacker.action.attack_kind() else {
            return Fx::ONE;
        };
        let soak = water::of_move(attacker.class, kind);
        if soak == Soak::No {
            return Fx::ONE;
        }
        let Some(out) = hitbox(attacker) else {
            return Fx::ONE;
        };
        let ground = self.terrain();
        match soak {
            Soak::No => Fx::ONE,
            Soak::Shot => water::shot_from(&ground, out.from, at),
            Soak::Strike => water::from_above(&ground, at),
            Soak::Fire => water::fire_at(&ground, out.from),
        }
    }

    /// What a bred creature's blow deals at `at`: a thrown one fades along
    /// its path from where it was thrown, and its fire burns less over deep
    /// water.
    pub(super) fn soak_bred(&self, blow: &crate::breed::world::Blow, at: V3) -> i32 {
        let Some(thrown) = blow.hit.thrown else {
            return blow.damage;
        };
        if !self.valley.on {
            return blow.damage;
        }
        let ground = self.terrain();
        let mut damage = water::worth(blow.damage, water::shot_from(&ground, thrown.from, at));
        if thrown.fire {
            damage = water::worth(damage, water::fire_at(&ground, at));
        }
        damage
    }

    /// Water's share of what a creature's move `kind` deals at `at`.
    pub(super) fn soak_creature(&self, beast: &Monster, kind: u8, at: V3) -> Fx {
        let soak = water::of_creature(beast.species, kind);
        if soak == Soak::No || !self.valley.on {
            return Fx::ONE;
        }
        let ground = self.terrain();
        match soak {
            Soak::Shot => water::shot_from(&ground, water::mouth_of(beast), at),
            Soak::Strike => water::from_above(&ground, at),
            _ => Fx::ONE,
        }
    }

    /// **Where shots crossed the water's surface this frame**, for a splash
    /// to be drawn and sounded: every flying thing's leg from `before` to
    /// now, and every line delivered at once on the frame it came out, asked
    /// `water::crossing`; and, thrown by a swimmer, where it broke the surface
    /// over the hand it left. And a fighter's swing, where it meets the water.
    /// A query on two snapshots; nothing is kept and
    /// nothing in the simulation reads it. A creature's blow is
    /// [`World::blows_in_water`]; its quills and thrown stones are in neither.
    pub fn splashes(&self, before: &World, mut found: impl FnMut(V3)) {
        if !self.valley.on || before.map_origin() != self.map_origin() {
            return;
        }
        let ground = self.terrain();
        // **A swing through the surface** (the owner, 2026-12-23: "make melee
        // hits splash too"): on the frame its volume meets the water, not on
        // each one it is in it.
        for (i, (was, now)) in before.players.iter().zip(self.players.iter()).enumerate() {
            if self.is_present(i)
                && let Some(at) = swing_in_water(now, &ground)
                && swing_in_water(was, &ground).is_none()
            {
                found(at);
            }
        }
        // `new`: this is the leg it left the hand on.
        let mut leg = |a: V3, b: V3, new: bool| {
            if let Some(at) = water::crossing(&ground, a, b) {
                found(at);
            } else if new
                && let Some(surface) = ground.water_surface_at(a.x, a.z)
                && a.y < surface
                && surface.sub(a.y) < t::body_radius()
            {
                // Out of a hand held at the surface (a swimmer's is five
                // centimetres under it): what it breaks is over the hand.
                found(V3::new(a.x, surface, a.z));
            }
        };
        // Bolts, gusts and shards: from where they were, or, new this frame,
        // from where they left.
        macro_rules! flights {
            ($field:ident) => {
                for (was, now) in before.$field.iter().zip(self.$field.iter()) {
                    let Some(now) = now else { continue };
                    let was = was.filter(|w| w.owner == now.owner && w.travelled < now.travelled);
                    let from =
                        was.map_or_else(|| now.pos.sub(now.dir.scale(now.travelled)), |w| w.pos);
                    leg(from, now.pos, was.is_none());
                }
            };
        }
        flights!(bolts);
        flights!(gusts);
        flights!(debris);
        for (was, now) in before.effects.iter().zip(self.effects.iter()) {
            let Some(now) = now else { continue };
            let same =
                was.filter(|w| w.kind == now.kind && w.owner == now.owner && w.age < now.age);
            match now.kind {
                EffectKind::Crescent | EffectKind::Javelin => {
                    let from = same.map_or(now.pos, |w| w.head(&ground));
                    leg(from, now.head(&ground), same.is_none());
                }
                EffectKind::ShadowFan => {
                    for blade in 0..moves::reaver::blades(now.slot) {
                        let from = same.map_or(now.pos, |w| w.fan_blade_at(blade, &ground));
                        leg(from, now.fan_blade_at(blade, &ground), same.is_none());
                    }
                }
                EffectKind::ScytheHead => {
                    leg(same.map_or(now.pos, |w| w.home), now.home, same.is_none());
                }
                EffectKind::Haemorrhage | EffectKind::Nail => {
                    leg(
                        same.map_or(now.pos, |w| w.bolt_at()),
                        now.bolt_at(),
                        same.is_none(),
                    );
                }
                // Laid along its line at once.
                EffectKind::FireCarpet | EffectKind::Tether if same.is_none() => {
                    leg(now.pos, now.pos.add(now.dir.scale(now.reach)), true);
                }
                _ => {}
            }
        }
        for (was, now) in before.players.iter().zip(self.players.iter()) {
            if let Some(Shield::Flying { pos, .. }) = now.shield() {
                let from = was.shield().and_then(|s| s.world_pos());
                leg(from.unwrap_or(pos), pos, from.is_none());
            }
            let Action::Active { kind, .. } = now.action else {
                continue;
            };
            if matches!(was.action, Action::Active { .. })
                || water::of_move(now.class, kind) != Soak::Shot
            {
                continue;
            }
            if let Some(out) = hitbox(now).filter(Hitbox::is_a_beam) {
                leg(out.from, out.to, true);
            }
        }
    }

    /// **Where a creature's blow broke the water this frame**, and how wide the
    /// blow is there, metres (2026-12-24, the owner: "a projectile into water
    /// makes a splash but a melee hit doesn't"): the volume its hit is tested
    /// with, on the frame it first meets the surface. The great ones' and the
    /// bred kinds'. Not a move whose species tests its own hit
    /// (`MoveDecl::own_hit`). A query on two snapshots, as
    /// [`World::splashes`] is.
    pub fn blows_in_water(&self, before: &World, mut found: impl FnMut(V3, Fx)) {
        if !self.valley.on || before.map_origin() != self.map_origin() {
            return;
        }
        let ground = self.terrain();
        for (was, now) in before.monsters.iter().zip(self.monsters.iter()) {
            let out = |m: &Option<Monster>| {
                let (at, wide, low, high) = m.as_ref().filter(|m| m.alive())?.hit_volume()?;
                Some((column_in_water(at, wide, low, high, &ground)?, wide))
            };
            if let Some((at, wide)) = out(now)
                && out(was).is_none()
            {
                found(at, wide);
            }
        }
        if !self.bred_here() {
            return;
        }
        for (was, now) in before.bred.live.iter().zip(self.bred.live.iter()) {
            let out = |l: &crate::breed::world::Live, w: &World| {
                let hit = crate::breed::world::blow_out(l, w.frame as i32, w.map_origin(), &ground);
                hit.spheres[..hit.count]
                    .iter()
                    .filter_map(|s| {
                        // As a fighter's blade: half as thick as the room a
                        // blow is given to land in.
                        let half = s.radius.mul(HALF);
                        let (low, high) = (s.at.y.sub(half), s.at.y.add(s.height).add(half));
                        let surface = ground.water_surface_at(s.at.x, s.at.z)?;
                        (low <= surface && surface <= high)
                            .then_some((V3::new(s.at.x, surface, s.at.z), s.radius))
                    })
                    .max_by_key(|(_, r)| r.raw())
            };
            if let Some((at, wide)) = out(now, self)
                && (was.kind != now.kind || out(was, before).is_none())
            {
                found(at, wide);
            }
        }
    }

    /// **Where shots ran out under the water this frame**, for the picture and
    /// the sound to mark: a shot that ends in open water with nothing there
    /// looks like one that failed. Bolts, gusts, shards and thrown effects at
    /// the point they were last at, and every line delivered at once at its
    /// far end on the frame it came out. Only what ran out of reach: one that
    /// met a body or a wall has its own mark. A query on two snapshots, as
    /// [`World::splashes`] is; nothing in the simulation reads it.
    pub fn spent_in_water(&self, before: &World, mut found: impl FnMut(V3)) {
        if !self.valley.on || before.map_origin() != self.map_origin() {
            return;
        }
        let ground = self.terrain();
        let mut end = |at: V3| {
            if ground
                .water_surface_at(at.x, at.z)
                .is_some_and(|surface| at.y.raw() < surface.raw())
            {
                found(at);
            }
        };
        // Gone, or its place taken by a newer one, within a frame's flight of
        // its range.
        macro_rules! flights {
            ($field:ident, $range:expr, $speed:expr) => {
                for (was, now) in before.$field.iter().zip(self.$field.iter()) {
                    let Some(was) = was else { continue };
                    let flying = now.is_some_and(|n| n.travelled.raw() > was.travelled.raw());
                    let step = $speed(was).mul(DT);
                    if !flying && was.travelled.add(step).raw() >= $range(was).raw() {
                        end(water::leg(&ground, was.pos, was.dir.scale(step)));
                    }
                }
            };
        }
        flights!(
            bolts,
            |_: &crate::bolt::FireBolt| t::fire_bolt_range(),
            |_: &crate::bolt::FireBolt| t::fire_bolt_speed()
        );
        flights!(
            gusts,
            |g: &crate::gust::Gust| g.gale.source().reach,
            |g: &crate::gust::Gust| g.gale.speed()
        );
        flights!(
            debris,
            |_: &crate::debris::Shard| t::debris_range(),
            |_: &crate::debris::Shard| t::debris_speed()
        );
        for (was, now) in before.effects.iter().zip(self.effects.iter()) {
            let Some(was) = was else { continue };
            let going = now.is_some_and(|n| n.kind == was.kind && n.age > was.age);
            if going || was.age.saturating_add(1) < was.life {
                continue;
            }
            match was.kind {
                EffectKind::Crescent => end(was.head(&ground)),
                EffectKind::ShadowFan => {
                    for blade in 0..moves::reaver::blades(was.slot) {
                        end(was.fan_blade_at(blade, &ground));
                    }
                }
                _ => {}
            }
        }
        for (was, now) in before.players.iter().zip(self.players.iter()) {
            let Action::Active { kind, .. } = now.action else {
                continue;
            };
            if matches!(was.action, Action::Active { .. })
                || water::of_move(now.class, kind) != Soak::Shot
            {
                continue;
            }
            if let Some(out) = hitbox(now).filter(Hitbox::is_a_beam) {
                end(out.to);
            }
        }
    }
}

/// Where a standing column of a creature's blow meets the water's surface: at
/// its middle, or, that over land, at the first of eight points most of the
/// way out that is not.
fn column_in_water(at: V3, wide: Fx, low: Fx, high: Fx, ground: &Terrain) -> Option<V3> {
    let out = wide.mul(Fx::ratio(7, 10));
    let round = (0..8).map(|i| at.add(V3::from_turns(Fx::ratio(i, 8)).scale(out)));
    std::iter::once(at).chain(round).find_map(|p| {
        let surface = ground.water_surface_at(p.x, p.z)?;
        (low <= surface && surface <= high).then_some(V3::new(p.x, surface, p.z))
    })
}

/// Where a fighter's swing breaks the water this frame, if it does: the point
/// of its volume ([`hitbox`]) nearest the surface, on it. Only a body moving
/// (`aim::Kind::Swing`) -- what is thrown is found on its own way.
fn swing_in_water(p: &Player, ground: &Terrain) -> Option<V3> {
    let Action::Active { kind, .. } = p.action else {
        return None;
    };
    if moves::get(p.class, kind).aim() != aim::Kind::Swing {
        return None;
    }
    let h = hitbox(p)?;
    // Points along it no further apart than it is thick.
    let along = h.to.sub(h.from);
    let n = along.len().div(h.radius).to_int().clamp(0, 8) + 1;
    let mut best: Option<(Fx, V3)> = None;
    for k in 0..=n {
        let at = h.from.add(along.scale(Fx::ratio(k, n)));
        let Some(surface) = ground.water_surface_at(at.x, at.z) else {
            continue;
        };
        let off = at.y.sub(surface);
        // A flat volume has no height of its own: its line, not its width.
        let dips = if h.flat {
            off.raw() <= 0
        } else {
            // The blade, not all the room a blow is given to land in.
            off.abs().raw() < h.radius.mul(HALF).raw()
        };
        if dips && best.is_none_or(|(b, _)| off.abs().raw() < b.raw()) {
            best = Some((off.abs(), V3::new(at.x, surface, at.z)));
        }
    }
    best.map(|(_, at)| at)
}

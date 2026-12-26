//! **The Thorns on the world** (`crate::thorns`, where its shape is): choosing
//! the body, carrying the wound with it, the stop, and the blow.

use super::*;
use crate::thorns::{BROKEN, Body, Mark};

/// Where a wound is this frame.
struct Seat {
    at: V3,
    /// Unit, the way the thorns come out.
    out: V3,
    /// How big the body is there.
    size: Fx,
}

/// How far up a fighter the wound is, and how far up out of its middle a
/// plate of the tail is: places on a body.
const CHEST: Fx = Fx::ratio(3, 5);
const UNDER_PLATE: Fx = Fx::ratio(3, 5);
/// How far in from where her line met a creature the roots are, of the way to
/// the middle of the part.
const DEEP: Fx = Fx::ratio(1, 3);
/// A bred animal's size at the wound, of the ball that holds all of it.
const OF_THE_WHOLE: Fx = Fx::ratio(1, 3);

const UP: V3 = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);

impl World {
    /// **She reaches for it** (the Blood mage's ability), on the move's first
    /// active frame: the first body on the crosshair's line
    /// (`aim::thorns_mark`). With nobody there her hand closes on nothing and
    /// she is left to a short recovery.
    pub(super) fn raise_the_thorns(&mut self, who: usize) {
        let p = self.players[who];
        let kind = moves::blood::OF_THORNS;
        let m = moves::get(p.class, kind);
        let path = aim::Path {
            from: p.aim_path.from,
            to: p.aim_at(),
        };
        let found = {
            let stones = stones::gather(&self.players);
            let seen = self.players;
            let effects = self.effects;
            let scene = aim::Scene {
                stones: &stones,
                players: &seen,
                effects: &effects,
                quarry: &self.monsters,
                critters: &self.critters,
                bred: self.bred_view(),
                arena: &self.terrain(),
            };
            aim::thorns_mark(
                path,
                m.radius,
                who as u8,
                &scene,
                self.pvp(),
                self.allies(who),
            )
        };
        let Some((mark, local)) = found.and_then(|c| self.thorns_wound(path, c)) else {
            self.players[who].action = Action::Recovery {
                kind,
                left: t::thorns_empty().max(1),
            };
            return;
        };
        let Some(seat) = self.thorns_seat(mark, local) else {
            return;
        };
        let mut born = Effect::cast(
            EffectKind::Thorns,
            who as u8,
            p.class,
            kind,
            seat.at,
            local,
            seat.size,
        );
        born.home = seat.at.add(seat.out);
        born.banked = mark.code();
        spawn_effect(&mut self.effects, born);
    }

    /// Whose body a contact is, and where on it the wound goes, in the body's
    /// own frame.
    fn thorns_wound(&self, path: aim::Path, contact: aim::Contact) -> Option<(Mark, V3)> {
        use aim::Contact as C;
        let met = path.at(contact.dist());
        let mark = |body, slot, part| Mark { body, slot, part };
        match contact {
            C::Fighter { index, .. } => Some((mark(Body::Fighter, index, 0), V3::ZERO)),
            C::Critter { index, .. } => Some((mark(Body::Critter, index, 0), V3::ZERO)),
            C::Quarry { slot, part, .. } => {
                let beast = self.monsters[slot]?;
                let frame = beast.rig().of(part);
                let shape = beast.sp().shape(part);
                let inside = frame.world_to_local(met);
                let middle = shape.min.add(shape.max).scale(Fx::ratio(1, 2));
                let inside = V3::new(
                    inside.x.clamp(shape.min.x, shape.max.x),
                    inside.y.clamp(shape.min.y, shape.max.y),
                    inside.z.clamp(shape.min.z, shape.max.z),
                );
                // A third of the way in from where her line met it, so that
                // the roots are out of sight inside it.
                let local = inside.add(middle.sub(inside).scale(DEEP));
                Some((mark(Body::Creature, slot, part), local))
            }
            C::Bred { slot, .. } => {
                let l = self.bred.live[slot];
                if crate::breed::quarry::is(&l) {
                    let plate = crate::breed::quarry::piece_at(&l, met);
                    Some((mark(Body::Tail, slot, plate), V3::ZERO))
                } else {
                    let mut balls = [(V3::ZERO, Fx::ZERO); crate::breed::world::MAX_BALLS];
                    let n = crate::breed::world::balls(
                        &l,
                        self.frame as i32,
                        self.map_origin(),
                        &mut balls,
                    );
                    let stands = crate::breed::world::stands(&l);
                    let near = balls[..n]
                        .iter()
                        .min_by_key(|(c, r)| crate::math::wide_len(c.sub(met)).sub(*r).raw())
                        .map_or(stands, |(c, _)| *c);
                    Some((mark(Body::Bred, slot, 0), near.sub(stands)))
                }
            }
            C::Stone { .. } | C::Fire { .. } | C::Terrain { .. } => None,
        }
    }

    /// Where `mark`'s wound is this frame; `None` once the body is gone.
    fn thorns_seat(&self, mark: Mark, local: V3) -> Option<Seat> {
        match mark.body {
            Body::Fighter => {
                let p = self.players.get(mark.slot).filter(|p| p.health > 0)?;
                Some(Seat {
                    at: p.pos.add(UP.scale(p.hurt_height().mul(CHEST))),
                    out: V3::new(p.facing.x, Fx::ZERO, p.facing.z).normalized(),
                    size: t::body_radius(),
                })
            }
            Body::Critter => {
                let sp = self.critters.sp();
                let c = self.critters.get(mark.slot).filter(|c| c.alive())?;
                let body = c.body(sp);
                let half = body.height.mul(Fx::ratio(1, 2));
                Some(Seat {
                    at: c.pos.add(UP.scale(half)),
                    out: V3::new(body.cos, Fx::ZERO, body.sin),
                    size: body.half_wid.max(half),
                })
            }
            Body::Creature => {
                let beast = self.monsters.get(mark.slot)?.filter(|b| b.alive())?;
                let frame = beast.rig().of(mark.part);
                let shape = beast.sp().shape(mark.part);
                let at = frame.local_to_world(local);
                let middle = shape.min.add(shape.max).scale(Fx::ratio(1, 2));
                let out = at.sub(frame.local_to_world(middle)).add(UP).normalized();
                let across = shape.max.sub(shape.min);
                let size = across.x.min(across.y).min(across.z).mul(Fx::ratio(1, 2));
                Some(Seat {
                    at,
                    out,
                    size: size.clamp(Fx::ratio(1, 2), Fx::from_int(2)),
                })
            }
            Body::Bred => {
                let l = self.bred.live.get(mark.slot).filter(|l| l.alive())?;
                let stands = crate::breed::world::stands(l);
                Some(Seat {
                    at: stands.add(local),
                    out: {
                        let turns = Fx::from_raw(l.facing as i32);
                        V3::new(
                            crate::fixed::cos_turns(turns),
                            Fx::ZERO,
                            crate::fixed::sin_turns(turns),
                        )
                    },
                    size: crate::breed::world::bound_at(l)
                        .mul(OF_THE_WHOLE)
                        .clamp(Fx::ratio(1, 4), Fx::ONE),
                })
            }
            Body::Tail => {
                let l = self.bred.live.get(mark.slot)?;
                if !crate::breed::quarry::is(l) {
                    return None;
                }
                let piece = crate::breed::quarry::pieces(l)[mark.part];
                let out = if piece.up == V3::ZERO { UP } else { piece.up };
                Some(Seat {
                    at: piece.at.add(out.scale(piece.girth.mul(UNDER_PLATE))),
                    out,
                    size: piece.girth,
                })
            }
        }
    }

    /// **The Thorns on this frame**: the wound goes where its body goes; until
    /// her fist closes she can lose it; on the clench everything stops; on the
    /// burst it is struck, once.
    pub(super) fn run_the_thorns(&mut self, effect: &mut Effect) {
        if effect.thorns_broken() {
            return;
        }
        let Some(mark) = effect.thorn_mark() else {
            return;
        };
        let owner = (effect.owner as usize).min(MAX_PLAYERS - 1);
        let clench = effect.thorns_clench();
        let seat = self.thorns_seat(mark, effect.dir);
        if let Some(seat) = &seat {
            effect.pos = seat.at;
            effect.home = seat.at.add(seat.out);
            effect.reach = seat.size;
        }
        if effect.age <= clench {
            let holding = self.players[owner].action.attack_kind() == Some(effect.slot);
            let slipped = mark.body == Body::Fighter
                && effect.age == clench
                && self.players[mark.slot].untouchable();
            if !holding || slipped || seat.is_none() {
                effect.banked |= BROKEN;
                effect.life = effect.age.saturating_add(t::thorns_crumble());
                return;
            }
        }
        if effect.age == clench {
            self.thorns_stop(mark, effect.thorns_burst() - clench);
        }
        if effect.age == effect.thorns_burst() && seat.is_some() {
            self.thorns_strike(effect, mark);
        }
    }

    /// **The fist closes**: the body stops where it is until the thorns are
    /// out of it. A bred animal and the tail have nothing that stops them.
    fn thorns_stop(&mut self, mark: Mark, frames: u16) {
        match mark.body {
            Body::Fighter => freeze(&mut self.players[mark.slot], frames),
            Body::Creature => {
                if let Some(beast) = self.monsters[mark.slot].as_mut() {
                    beast.frozen = beast.frozen.max(frames.min(u8::MAX as u16) as u8);
                }
            }
            Body::Critter => {
                pack::clutch(&mut self.pack, &mut self.critters, mark.slot, frames + 1)
            }
            Body::Bred | Body::Tail => {}
        }
    }

    fn thorns_strike(&mut self, effect: &mut Effect, mark: Mark) {
        let at = effect.pos;
        let owner = (effect.owner as usize).min(MAX_PLAYERS - 1);
        let hold = effect.source().hitstop;
        // Blows come from her side of the body.
        let from = self.players[owner].pos;
        let raw = Fx::from_int(effect.damage())
            .mul(preying(effect.class, false))
            .to_int();
        // Her own move runs on: the knee and the burst are one frame.
        match mark.body {
            Body::Fighter => {
                let dealt = self.cut(mark.slot, effect, from, effect.damage());
                if dealt > 0 {
                    freeze(&mut self.players[mark.slot], hold);
                }
            }
            Body::Critter => {
                let raw = crate::water::worth(raw, self.soak_effect(effect, at));
                self.hurt_a_critter(effect, mark.slot, raw, from);
            }
            Body::Creature => {
                let dealt = self.gore_the_part(mark.slot, effect, 0, mark.part, from, Fx::ONE);
                if let Some(beast) = self.monsters[mark.slot].as_mut() {
                    if dealt > 0 {
                        beast.frozen = beast.frozen.max(hold.min(u8::MAX as u16) as u8);
                    }
                }
            }
            Body::Bred => {
                let raw = crate::water::worth(raw, self.soak_effect(effect, at));
                self.thorns_into_bred(effect, mark.slot, raw, from);
            }
            Body::Tail => {
                use crate::breed::quarry::{Plate, Tail, pieces};
                let raw = crate::water::worth(raw, self.soak_effect(effect, at));
                let l = self.bred.live[mark.slot];
                let was = Tail::of(&l).plate(mark.part);
                // Met at the plate's own middle, so that it is that plate.
                self.thorns_into_bred(effect, mark.slot, raw, pieces(&l)[mark.part].at);
                // **Prised open**: a plate already cracked is forced up.
                if was == Plate::Cracked {
                    let l = &mut self.bred.live[mark.slot];
                    let mut tail = Tail::of(l);
                    if tail.open_plate(mark.part, t::thorns_opens()) {
                        tail.keep(l);
                    }
                }
            }
        }
    }

    /// The blow on one bred animal, and no other beside it.
    fn thorns_into_bred(&mut self, effect: &mut Effect, slot: usize, raw: i32, point: V3) -> i32 {
        let l = self.bred.live[slot];
        if !l.alive() {
            return 0;
        }
        let dealt = crate::credit::seen(owner, self.bred.hurt_at(slot, raw, point));
        if dealt > 0 {
            let m = effect.source();
            let at = effect.pos;
            self.drink_over(effect.owner as usize, &m, at, at, None, effect.age);
            self.spill(
                effect.owner,
                effect.class,
                effect.slot,
                floor_under(&self.terrain(), at),
                dealt.max(raw),
            );
        }
        dealt
    }
}

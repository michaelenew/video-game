//! **The Underfall's bred creatures in the exchange** (`crate::breed::world`):
//! what the world hands the pool each frame, and how a creature's blow and a
//! fighter's meet. A child of `state` so it reaches `apply_hit`, `hitbox` and
//! the rest of the fighters' machinery rather than growing a second copy.

use super::*;
use crate::breed::homes;
use crate::breed::senses::Subject;
use crate::breed::world::{self, MAX_BALLS, Stepped};

use world::contact;

pub(super) fn target(player: &Player) -> contact::Target {
    contact::Target {
        feet: player.pos,
        height: player.hurt_height(),
        radius: t::body_radius(),
        untouchable: player.untouchable(),
    }
}

/// Push against the actual chest and pelvis, never a warning, foot, head or tail.
/// The broad part of a ribcage is a short horizontal capsule. Stand under it
/// if it is high enough, or leap over it. Small bodies below a step stay clear.
fn rib_push(parts: &[world::PartBox], victim: contact::Target, previous: V3) -> Option<V3> {
    let feet = victim.feet;
    let rib = |part: &&world::PartBox| {
        let half = part.half;
        matches!(
            part.name,
            "haunch" | "barrel" | "shoulders" | "abdomen" | "thorax" | "seg0"
        ) && half.z.add(half.z) > t::step_over()
            && feet.y < part.centre.y.add(half.z)
            && feet.y.add(victim.height) > part.centre.y.sub(half.z)
    };
    // One spine. Adjacent per-joint push vectors can cancel, leaving
    // somebody trapped in the seam between the hips and ribs.
    let ribs = parts.iter().filter(rib);
    let chest = ribs.clone().max_by_key(|b| b.half.y)?;
    let flat = |d: V3| V3::new(d.x, Fx::ZERO, d.z);
    let axis = flat(chest.axes[0]).normalized();
    let width = chest.half.y.mul(Fx::ratio(4, 5));
    let mut lo = Fx::ZERO;
    let mut hi = Fx::ZERO;
    for b in ribs {
        let mid = b.centre.sub(chest.centre).dot(axis);
        let span = b
            .half
            .x
            .sub(width)
            .max(Fx::ZERO)
            .mul(b.axes[0].dot(axis).abs());
        lo = lo.min(mid.sub(span));
        hi = hi.max(mid.add(span));
    }
    let offset = |point: V3| {
        let d = flat(point.sub(chest.centre));
        d.sub(axis.scale(d.dot(axis).clamp(lo, hi)))
    };
    let d = offset(feet);
    let limit = victim.radius.add(width);
    if d.flat_len() >= limit {
        return None;
    }
    let was = offset(previous);
    let mut out = if d.dot(was) < Fx::ZERO || d.flat_len() < Fx::ratio(1, 100) {
        was.normalized()
    } else {
        d.normalized()
    };
    if out == V3::ZERO {
        out = V3::new(axis.z.neg(), Fx::ZERO, axis.x);
    }
    if out == V3::ZERO {
        out = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    }
    // Stop the fighter's own advance fully. Cap an animal's correction
    // to keep a turning joint from catapulting a player across the arena.
    let inward = previous.sub(feet).dot(out);
    let depth = limit.sub(d.dot(out));
    Some(out.scale(depth.min(inward.max(victim.radius.mul(Fx::ratio(4, 5))))))
}

impl World {
    /// Keep a conventional approach outside the animal before checking
    /// weapons. A dodge or move designed to go through still can. Never
    /// teleport a wedged fighter over a wall or off a ledge to make room.
    pub(super) fn keep_out_of_ribs(&mut self, previous: &[contact::Target; MAX_PLAYERS]) {
        if !self.bred.on || !self.bred.stirring() {
            return;
        }
        let count = self.present();
        let mut pushes = [V3::ZERO; MAX_PLAYERS];
        let origin = self.map_origin();
        for l in &self.bred.live {
            if !l.alive()
                || crate::breed::quarry::is(l)
                || world::is_herd(l)
                || world::swarm_of(l).is_some()
            {
                continue;
            }
            let bound = world::bound_at(l).add(t::body_height());
            let at = world::stands(l);
            let mut parts = [world::PartBox {
                centre: V3::ZERO,
                axes: [V3::ZERO; 3],
                half: V3::ZERO,
                name: "",
            }; crate::beast::MAX_PARTS];
            let mut n = 0;
            for (i, p) in self.players[..count].iter().enumerate() {
                if p.health <= 0
                    || p.untouchable()
                    || dual::slips_past(p)
                    || p.haul > 0
                    || shadow::dash_drive(p).is_some()
                    || passes_through(p)
                    || crate::math::far_on_an_axis(p.pos.sub(at), bound)
                {
                    continue;
                }
                if n == 0 {
                    n = world::boxes(l, self.frame as i32, origin, &mut parts);
                }
                if let Some(push) = rib_push(&parts[..n], target(p), previous[i].feet)
                    && push.dot(push) > pushes[i].dot(pushes[i])
                {
                    pushes[i] = push;
                }
            }
        }
        if pushes.iter().all(|v| *v == V3::ZERO) {
            return;
        }
        let terrain = self.terrain();
        let field = stones::gather(&self.players);
        for (p, push) in self.players.iter_mut().zip(pushes) {
            if push == V3::ZERO {
                continue;
            }
            // Resolve a shallow downhill step on the lower surface. At the
            // old height even a centimetre of slope looked like a cliff,
            // leaving the hunter inside the animal until the slope ended.
            let mut intended = p.pos.add(push);
            if p.grounded {
                let floor = terrain.floor_below(intended);
                if floor < p.pos.y && p.pos.y.sub(floor) <= t::step_over() {
                    intended.y = floor;
                }
            }
            let resolved = terrain.resolve(intended, push, p.grounded);
            let r = stones::resolve_against(&field, &terrain, resolved, p.grounded);
            let d = r.pos.sub(p.pos);
            if (p.grounded && !r.grounded)
                || d.y.abs() > t::step_over()
                || d.dot(push) <= Fx::ZERO
                || d.flat_len() > push.flat_len().add(Fx::ratio(1, 100))
            {
                continue;
            }
            p.pos = r.pos;
            p.grounded = r.grounded;
        }
    }
}

/// **Where a runner's blow throws whoever it meets**: `forward` of the way it
/// runs and the rest to the side of its centre line the body was struck on
/// (`rel` is from the runner's middle; a body dead on the line goes to the
/// side its seat says). `None` for a blow that is not a runner's.
fn aside_of_lane(run: V3, rel: V3, seat: usize) -> Option<V3> {
    if run == V3::ZERO {
        return None;
    }
    let cross = run.x.mul(rel.z).sub(run.z.mul(rel.x));
    let sign = match cross.raw() {
        0 => {
            if seat % 2 == 0 {
                Fx::ONE
            } else {
                Fx::ONE.neg()
            }
        }
        c if c > 0 => Fx::ONE,
        _ => Fx::ONE.neg(),
    };
    let side = V3::new(run.z.neg(), Fx::ZERO, run.x).scale(sign);
    let f = t::bred_lane_forward();
    let s = Fx::ONE.sub(f.mul(f)).max(Fx::ZERO).sqrt();
    Some(run.scale(f).add(side.scale(s)).normalized())
}

impl World {
    /// The same creature damage band for all generated bodies. Breaking
    /// the burrower's plate is structural damage, outside the HP band.
    pub(super) fn strike_bred(&mut self, slot: usize, class: Class, damage: i32, at: V3) -> i32 {
        let value = if crate::breed::quarry::is(&self.bred.live[slot]) {
            damage
        } else {
            t::creature_worth(class, damage)
        };
        self.bred.hurt_at(slot, value, at)
    }

    /// **The dozen's frame**: the fighters as the creatures sense them, and the
    /// pool stepped on them. Returns the blows the creatures have out.
    /// `looks` is where each is looking, as the frame will have it.
    pub(super) fn step_the_bred(
        &mut self,
        here: &Terrain,
        looks: &[Input; MAX_PLAYERS],
    ) -> Stepped {
        if !self.bred.on {
            return Stepped::NONE;
        }
        let mut fighters = [Subject::standing(V3::ZERO, V3::ZERO); MAX_PLAYERS];
        let mut n = 0;
        for (i, p) in self.players.iter().take(self.present()).enumerate() {
            if p.health <= 0 {
                continue;
            }
            let mut s =
                Subject::standing(p.pos, V3::new(p.vel.x, Fx::ZERO, p.vel.z).scale(crate::DT));
            s.seat = i as u8;
            s.crouched = p.crouching;
            s.grounded = p.grounded;
            // **A stub, honestly**: the simulation has no scent of its own, so a
            // fighter's trail is the one point it stands on. A nose finds it
            // within its range, wherever the fighter is facing.
            s.trail[0] = p.pos;
            s.trail_len = 1;
            fighters[n] = s;
            n += 1;
        }
        // What the irons' lines are pulling, for whatever they are fast in.
        let pull = self.cart_pull();
        let origin = self.map_origin();
        let (now, arena) = (self.frame as i32, self.arena);
        // Everybody in the fight, a fallen one too: they are still looking.
        let here_is: [bool; MAX_PLAYERS] = std::array::from_fn(|i| self.is_present(i));
        let World {
            bred,
            players,
            effects,
            monsters,
            critters,
            ..
        } = self;
        let scene = Scene {
            // The screen's cone asks nothing of what stands in it.
            stones: &[None; stones::MAX_STONES],
            players,
            effects,
            quarry: monsters,
            critters,
            bred: aim::BredView::NONE,
            arena: here,
        };
        // **Is a body that wide, there, on anybody's screen?** The cone of the
        // screen, opened by as much as the body reaches either side of its
        // middle.
        // A fighter's eye is found the first time it is asked of, and once.
        let screens: [std::cell::OnceCell<_>; MAX_PLAYERS] =
            std::array::from_fn(|_| std::cell::OnceCell::new());
        let seen = |at: V3, wide: Fx| {
            (0..MAX_PLAYERS).filter(|&i| here_is[i]).any(|i| {
                let away = crate::math::wide_len(at.sub(players[i].pos));
                if away.sub(wide) > world::SEEN_FROM {
                    return false;
                }
                let quarter = Fx::ratio(1, 4);
                let half = t::SCREEN_HALF_VIEW.add(if away > wide {
                    wide.div(away).mul(quarter)
                } else {
                    quarter
                });
                screens[i].get_or_init(|| aim::on_screen_all(i, looks[i], &scene))(at, half)
            })
        };
        // **The place's own creatures** wake: the Underfall's rows in the
        // Underfall, the Wood's in the Wood (`world::kinds_of`); anywhere
        // else none do, and the ones already up rest as the fighters leave.
        bred.step(
            now,
            &fighters[..n],
            here,
            origin,
            world::kinds_of(arena),
            &seen,
            &pull,
        )
    }

    /// **Keep the Wood's creatures in a world of the valley**: the pool is on
    /// and their bodies are built now, because a fighter may walk into the
    /// Wood on any frame and no frame builds one. Called as a world of the
    /// valley is built, and costs nothing once a thread is warm.
    pub(super) fn keep_the_wood(&mut self) {
        // Nothing of the Wood's lives at the hunters' camp.
        if !crate::underfall::is(self.arena) && !crate::harrow::is(self.arena) {
            self.bred.on = true;
            world::warm_wood();
        }
    }

    /// **Both directions of the exchange with the dozen**, once everybody has
    /// moved: what the creatures have out lands on the fighters it reaches, once
    /// each a swing, through `apply_hit` as a creature's does; and what the
    /// fighters have out lands on the creatures, melee only -- the volume
    /// `hitbox` describes, against the moving rig or a flat footprint.
    pub(super) fn trade_with_the_bred(
        &mut self,
        blows: &Stepped,
        previous: &[world::Live; world::LIVE],
        hunters: &[contact::Target; MAX_PLAYERS],
    ) {
        if !self.bred.on || !self.bred.stirring() {
            return;
        }

        // An effect that cuts once a pass has been through them once: that
        // lasts while its fighter has one out.
        for i in 0..MAX_PLAYERS {
            let out = self
                .effects
                .iter()
                .flatten()
                .any(|e| e.owner as usize == i && e.kind.once_a_pass());
            if !out {
                for l in self.bred.live.iter_mut() {
                    l.seared &= !(1 << i);
                }
            }
        }

        // **A stamp's shiver** (`breed::stone`): the Elementalist's Quake in an
        // animal's body. Anybody *moving* on the ground it is shivering is
        // staggered, once, and does no harm; standing still is the answer.
        // The slab comes up at the centre alone, below.
        for shiver in blows.shivers.iter().flatten() {
            let slot = shiver.slot;
            for i in 0..MAX_PLAYERS {
                let victim = self.players[i];
                if self.bred.live[slot].struck >> i & 1 != 0
                    || victim.health <= 0
                    || victim.untouchable()
                    || !victim.grounded
                    || crate::math::wide_flat_dist(victim.pos, shiver.at).raw()
                        > shiver.radius.add(t::body_radius()).raw()
                    || victim.vel.flat_len().raw() <= t::quake_still_speed().raw()
                {
                    continue;
                }
                apply_hit(
                    &mut self.players[i],
                    Hit {
                        damage: 0,
                        hitstun: t::quake_stagger(),
                        blockstun: t::quake_stagger(),
                        knockback: Fx::ZERO,
                        launch: Fx::ZERO,
                        grabs: 0,
                        by: QUARRY,
                        dir: V3::ZERO,
                        blocked: false,
                        parried: false,
                        interrupts: true,
                        floors: true,
                    },
                );
                self.bred.live[slot].struck |= 1 << i;
            }
        }

        // What the creatures have out.
        for blow in blows.blows.iter().flatten() {
            let slot = blow.slot;
            let live = self.bred.live[slot];
            let strikers = contact::strikers(&live);
            for (i, &was) in hunters.iter().enumerate() {
                if self.bred.live[slot].struck >> i & 1 != 0 {
                    continue;
                }
                let victim = self.players[i];
                if victim.health <= 0 || victim.untouchable() {
                    continue;
                }
                // **The lake's beast strikes a swimmer and nobody else**
                // (the owner: danger is what comes back for the swimmer): a
                // fighter on a bridge, a bank or in the shallows is out of
                // its reach however near, a companion in the water is not.
                if world::is_beast(&live) && !crate::water::afloat(&victim, &self.terrain()) {
                    continue;
                }
                let touched = match &strikers {
                    Some(active) => contact::limb(
                        &live,
                        self.frame as i32,
                        self.map_origin(),
                        active,
                        target(&victim),
                        (&previous[slot], was),
                    )
                    .is_some(),
                    None => blow.hit.iter().any(|s| {
                        world::reaches(s, victim.pos, victim.hurt_height(), t::body_radius())
                    }),
                };
                if !touched {
                    continue;
                }
                let at = self.bred.live[slot].pos();
                let away =
                    V3::new(victim.pos.x.sub(at.x), Fx::ZERO, victim.pos.z.sub(at.z)).normalized();
                let facing_it =
                    victim.facing.dot(away.scale(Fx::ONE.neg())).raw() >= t::guard_arc_cos().raw();
                let guarding = victim.action.guarding() && facing_it;
                let parried = matches!(victim.action, Action::Guard { held } if held < t::parry_window())
                    && facing_it;
                let stun = t::bred_stun() as u16;
                // A body met by something running its lane is thrown aside,
                // to the side of the lane's centre line it was struck on.
                let aside = crate::breed::quarry::pass_aside(&live, victim.pos, i);
                let pass = aside.is_some();
                let thrown = aside
                    .or_else(|| aside_of_lane(blow.run, victim.pos.sub(at), i))
                    .unwrap_or(away);
                let damage = self.soak_bred(blow, water_shots::middle(&victim));
                apply_hit(
                    &mut self.players[i],
                    Hit {
                        damage,
                        hitstun: stun,
                        blockstun: stun / 2,
                        knockback: blow.shove,
                        launch: if pass {
                            crate::breed::quarry::pass_launch()
                        } else {
                            Fx::ZERO
                        },
                        grabs: 0,
                        by: QUARRY,
                        dir: thrown,
                        blocked: guarding,
                        parried,
                        interrupts: true,
                        // The size rule: shorter than a fighter wounds and
                        // flinches, and cannot floor.
                        floors: world::size_of(blow.kind as usize).1.raw()
                            >= t::body_height().raw(),
                    },
                );
                freeze(
                    &mut self.players[i],
                    impact_freeze(t::creature_freeze(), guarding && !parried),
                );
                // **A pass's back lifts whoever it meets out of its way**: a
                // fall's own drag carries nobody more than a few metres, and
                // the back is 24 m thick, so they are set down on its flank
                // first ([`crate::breed::quarry::pass_carry`]), as far as the
                // floor there is a floor they can stand on.
                if let Some(by) = crate::breed::quarry::pass_carry(&live, victim.pos, i) {
                    let here = self.terrain();
                    let from = self.players[i].pos;
                    for k in (1..=4).rev() {
                        let to = from.add(by.scale(Fx::ratio(k, 4)));
                        let up = V3::new(to.x, from.y, to.z);
                        let floor = here.still_at(up);
                        if !here.on_upper(up) && floor.sub(from.y).abs() <= Fx::from_int(3) {
                            self.players[i].pos = V3::new(to.x, floor.max(from.y), to.z);
                            break;
                        }
                    }
                }
                self.bred.live[slot].struck |= 1 << i;
                // A missed swing spends stamina. Only contact buys more
                // time, once per fighter, just like a hand-built animal.
                self.bred.live[slot].brain.pursuit.landed();
                // The global hit rule already settled the Champion's
                // side. Stop this particular tail's sweep at the contact.
                if clashing(&victim)
                    && matches!(self.players[i].mechanic, Mechanic::Forms { fury, .. } if fury.clash_by == QUARRY)
                    && crate::breed::quarry::Tail::repel_sweep(&mut self.bred.live[slot])
                {
                    break;
                }
            }
        }

        // What the fighters have out.
        for i in 0..MAX_PLAYERS {
            let attacker = self.players[i];
            let swing = hitbox(&attacker).filter(|_| attacker.health > 0);
            if swing.is_none() || !attacker.hit_used {
                for l in self.bred.live.iter_mut() {
                    l.swung &= !(1 << i);
                }
            }
            let Some(box_out) = swing else { continue };
            let Some(kind) = attacker.action.attack_kind() else {
                continue;
            };
            if bolt::throws_a_beam(&attacker, kind) || throws_a_cataclysm(&attacker, kind) {
                continue;
            }
            let m = moves::get(attacker.class, kind);
            let worth = Fx::from_int(
                bulwark::slam_damage(&attacker, kind, m.damage) + strike_bonus(&attacker, kind),
            )
            .mul(preying(attacker.class, false))
            .mul(grey_power(&attacker, &m))
            .mul(blood_blow(&attacker, kind))
            .mul(depth(&attacker))
            .mul(if box_out.sweet {
                t::orb_sweet()
            } else {
                Fx::ONE
            })
            .to_int();
            let mut any = false;
            for slot in 0..world::LIVE {
                let l = self.bred.live[slot];
                if !l.alive() || l.swung >> i & 1 != 0 {
                    continue;
                }
                let touched = self.bred_swung_at(slot, &box_out);
                if !touched {
                    continue;
                }
                self.bred.live[slot].swung |= 1 << i;
                let share = self.soak_swing(&attacker, box_out.flat_nearest(l.pos()));
                let worth = crate::water::worth(worth, share);
                let met = self.bred_met(slot, &box_out);
                let dealt = self.strike_bred(slot, attacker.class, worth, met);
                // **A heavy blow throws a small animal**, as it floors a
                // fighter (`Pool::throw`): impulse times hitstun over its
                // threshold. The swell and the armour are between fighters.
                if dealt > 0 && m.grabs == 0 {
                    self.bred
                        .throw(slot, attacker.pos, m.knockback, m.launch, m.hitstun);
                }
                // The raised plates catch a blade while the quarry
                // commits. A clean interrupt or a hit in recovery still
                // earns the normal follow-up. Marks and chip survive
                // either way. Floor spells cannot bounce off the collar.
                let turned = l.kind as usize == homes::FIRST_HUNT
                    && l.act == 3
                    && !world::open(&l)
                    && !box_out.flat
                    && self.bred.live[slot].stun == 0
                    && self.bred.live[slot].alive();
                confirm_chain(&mut self.players[i], dealt <= 0 || turned);
                if turned {
                    freeze(&mut self.players[i], impact_freeze(m.hitstop, true));
                }
                if dealt > 0 {
                    self.bred.live[slot].tally.struck(i, attacker.class, kind);
                    // Her double duty: spill under what the blade struck.
                    self.spill(
                        i as u8,
                        attacker.class,
                        kind,
                        floor_under(&self.terrain(), l.pos()),
                        dealt,
                    );
                    feed_the_momentum(&mut self.players[i], Some(kind));
                    self.players[i].kit.landed_blow();
                    self.players[i].heal(m.leeched(dealt));
                    dual::landed_a_hit(&mut self.players[i]);
                    // And it builds her bars and readies her next hold, as on
                    // a fighter or a creature (2026-12-26).
                    landed_by_the_mage(&mut self.players[i], kind);
                }
                any = true;
            }
            if any {
                self.players[i].hit_used = true;
            }
        }
    }
}

impl World {
    /// Whether any of the dozen is out of its bed: the one question every
    /// ability asks before it looks for a body that is not a monster's.
    pub(super) fn bred_here(&self) -> bool {
        self.bred.on && self.bred.stirring()
    }

    /// Only the Shelf herds need a terrain query, after the coarse
    /// rejection. Ordinary blades and effects just ask for the pose.
    pub(super) fn bred_balls(&self, l: &world::Live, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
        if world::is_herd(l) {
            world::balls_in(
                l,
                self.frame as i32,
                self.map_origin(),
                &self.terrain(),
                out,
            )
        } else {
            world::balls(l, self.frame as i32, self.map_origin(), out)
        }
    }

    /// **Whether a fighter's swing volume touches the creature in `slot`**:
    /// the volume `hitbox` describes against the posed body -- the one
    /// rule a blow, a shadow's copy and a stone shield's strike all use.
    pub(super) fn bred_swung_at(&self, slot: usize, box_out: &Hitbox) -> bool {
        let l = self.bred.live[slot];
        if !l.alive() {
            return false;
        }
        // The coarse sphere first: a creature's balls all lie inside it, so
        // a volume that misses it misses every ball and the body is not posed.
        let bound = world::bound_at(&l);
        let at = world::stands(&l);
        let reach = box_out.radius.add(bound);
        let near = if box_out.flat {
            crate::math::wide_flat_dist(box_out.flat_nearest(at), at)
        } else {
            crate::math::segment_gap(box_out.from, box_out.to, at, at)
        };
        if near.raw() > reach.raw() {
            return false;
        }
        if !box_out.flat && !crate::breed::quarry::is(&l) && world::swarm_of(&l).is_none() {
            return contact::blade(
                &l,
                self.frame as i32,
                self.map_origin(),
                box_out.from,
                box_out.to,
                box_out.radius,
            )
            .is_some();
        }
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        let n = self.bred_balls(&l, &mut balls);
        balls[..n].iter().any(|(c, r)| {
            if box_out.flat {
                let near = box_out.flat_nearest(*c);
                crate::math::wide_flat_dist(near, *c).raw() <= box_out.radius.add(*r).raw()
            } else {
                crate::math::segment_gap(box_out.from, box_out.to, *c, *c).raw()
                    <= box_out.radius.add(*r).raw()
            }
        })
    }

    /// **Where on it a swing meets the creature in `slot`**: the ball of its body
    /// nearest the volume's line. Asked only of the one it matters for, the
    /// quarry's tail, whose plates are struck one at a time.
    pub(super) fn bred_met(&self, slot: usize, box_out: &Hitbox) -> V3 {
        let l = self.bred.live[slot];
        if !crate::breed::quarry::is(&l) {
            return l.pos();
        }
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        let n = self.bred_balls(&l, &mut balls);
        balls[..n]
            .iter()
            .min_by_key(|(c, r)| {
                crate::math::segment_gap(box_out.from, box_out.to, *c, *c)
                    .sub(*r)
                    .raw()
            })
            .map_or(l.pos(), |b| b.0)
    }

    /// **Whether a shape an effect (or a body) reaches with touches the
    /// creature in `slot`**, against its balls at the pose it has.
    pub(super) fn bred_reached(&self, slot: usize, reach: EffectReach) -> bool {
        let l = self.bred.live[slot];
        if !l.alive() {
            return false;
        }
        // The coarse sphere first (see `bred_swung_at`).
        let bound = world::bound_at(&l);
        let at = world::stands(&l);
        let near = match reach {
            EffectReach::Column(a, radius) => {
                let flat = crate::math::wide_flat_dist(a, at).raw() <= radius.add(bound).raw();
                let high = a.y.add(t::body_height()).raw() >= at.y.sub(bound).raw()
                    && a.y.raw() <= at.y.add(bound).raw();
                flat && high
            }
            EffectReach::Line(a, b, radius) => {
                crate::math::segment_gap(a, b, at, at).raw() <= radius.add(bound).raw()
            }
            EffectReach::Slab(a, b, radius, half) => {
                let level = |v: V3| V3::new(v.x, at.y, v.z);
                crate::math::segment_gap(level(a), level(b), at, at).raw()
                    <= radius.add(bound).raw()
                    && at.y.sub(b.y).abs().raw() <= half.add(bound).raw()
            }
        };
        if !near {
            return false;
        }
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        let n = self.bred_balls(&l, &mut balls);
        balls[..n].iter().any(|(c, r)| match reach {
            EffectReach::Column(at, radius) => {
                crate::math::wide_flat_dist(at, *c).raw() <= radius.add(*r).raw()
                    && at.y.add(t::body_height()).raw() >= c.y.sub(*r).raw()
                    && at.y.raw() <= c.y.add(*r).raw()
            }
            EffectReach::Line(a, b, radius) => {
                crate::math::segment_gap(a, b, *c, *c).raw() <= radius.add(*r).raw()
            }
            EffectReach::Slab(a, b, radius, half) => {
                let level = |v: V3| V3::new(v.x, c.y, v.z);
                crate::math::segment_gap(level(a), level(b), *c, *c).raw() <= radius.add(*r).raw()
                    && c.y.sub(b.y).abs().raw() <= half.add(*r).raw()
            }
        })
    }

    /// **A fight with the quarry's tail** (`breed::quarry`) on open level
    /// ground, nothing else about: the first fighter `standoff` metres from
    /// where it lies under the ground, the rest beside them, all facing it.
    /// `seed` is its luck.
    pub fn quarry_hunt<const N: usize>(classes: [Class; N], standoff: i32, seed: u32) -> World {
        let mut w = World::hunt_in(classes, [None; MAX_MONSTERS], ArenaId::HIGH_PLANE);
        w.monsters = [None; MAX_MONSTERS];
        w.meadow = crate::meadow::Link::OFF;
        w.bred = world::Pool::NONE;
        w.bred.on = true;
        // No animal of any row is on the plain, awake or resting.
        w.bred.slain = u64::MAX;
        w.lay_the_quarry(standoff, seed, N);
        w.phase = Phase::Fighting;
        w
    }

    /// A live hunt on the upper bowl's unbroken turf. No crew inputs, cart
    /// or scripted reveal. The hunter decides whether to take the bait.
    pub fn quarry_ambush<const N: usize>(classes: [Class; N], standoff: i32, seed: u32) -> World {
        World::ambush_with_seats(World::seats_of(classes), N as u8, standoff, seed)
    }

    pub(crate) fn ambush_with_seats(
        classes: [Class; MAX_PLAYERS],
        seats: u8,
        standoff: i32,
        seed: u32,
    ) -> World {
        let metres = standoff.clamp(1, crate::underfall::bowl::TAIL_CLEAR / 100);
        let mut w = World::quarry_hunt(classes, metres, seed).seated(seats);
        w.arena = crate::underfall::START;
        w.lay_ambush(metres as u8, seed);
        w.park_absent();
        w
    }

    fn lay_ambush(&mut self, standoff: u8, seed: u32) {
        use crate::breed::quarry;
        let (x, z) = crate::underfall::bowl::TAIL;
        // Placing it selects the intact upper land before querying heights.
        self.bred.live[0] = quarry::baited(V3::ZERO, seed, self.seats as usize, standoff);
        let ground = self.terrain();
        let on =
            |x: Fx, z: Fx| V3::new(x, ground.floor_below(V3::new(x, Fx::from_int(1000), z)), z);
        let root = on(Fx::ratio(x, 100), Fx::ratio(z, 100));
        let l = &mut self.bred.live[0];
        (l.x, l.y, l.z) = (root.x.raw(), root.y.raw(), root.z.raw());
        let z = root.z.sub(Fx::from_int(standoff as i32));
        for (i, p) in self
            .players
            .iter_mut()
            .take(self.seats as usize)
            .enumerate()
        {
            // Alternate sides so even the last seat stays in the clearing.
            let file = if i % 2 == 0 {
                -(i as i32 / 2)
            } else {
                (i as i32 + 1) / 2
            };
            p.pos = on(root.x.add(Fx::from_int(3 * file)), z);
            p.vel = V3::ZERO;
            p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
            if let Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = Mechanic::Shadow(class::Shadow::attending(p.pos, p.facing));
            }
        }
    }

    /// The tail under the ground, and `seats` fighters `standoff` metres off.
    fn lay_the_quarry(&mut self, standoff: i32, seed: u32, seats: usize) {
        use crate::breed::quarry;
        let ground = self.terrain();
        let on =
            |x: Fx, z: Fx| V3::new(x, ground.floor_below(V3::new(x, Fx::from_int(1000), z)), z);
        // Eighty metres of it are dead level, round here.
        let middle = Fx::from_int(-60);
        self.bred.live[0] = quarry::born(on(Fx::ZERO, middle), seed, seats);
        for (i, p) in self
            .players
            .iter_mut()
            .enumerate()
            .take(seats.min(MAX_PLAYERS))
        {
            p.pos = on(
                Fx::from_int(3 * i as i32),
                middle.sub(Fx::from_int(standoff)),
            );
            p.vel = V3::ZERO;
            p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
            if let Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = Mechanic::Shadow(crate::class::Shadow::attending(p.pos, p.facing));
            }
        }
    }

    /// **The ride, about to begin**, for a film and a test: the tail stood on
    /// its lane with two plates off, the cart open behind it with an iron
    /// fast in each socket, and everybody lashed to the mast.
    pub fn quarry_ride<const N: usize>(classes: [Class; N], seed: u32) -> World {
        let mut w = World::quarry_hunt(classes, 30, seed);
        // At the head of the lane's near straight, and the cart where its
        // end is.
        let z = t::quarry_ring().neg();
        let ground = w.terrain();
        let root = V3::new(Fx::from_int(-30), Fx::from_int(1000), z);
        let l = &mut w.bred.live[0];
        l.x = root.x.raw();
        l.y = ground.floor_below(root).raw();
        l.z = root.z.raw();
        w.fasten_the_ride(V3::new(Fx::from_int(-78), Fx::ZERO, z), Fx::ZERO, N);
        w
    }

    /// **The same along the trial line** ([`World::quarry_on_the_line`]): up
    /// some way along it, where it came to a while ago, and about to drag the
    /// cart on from there, and the hole it stands in after it.
    pub fn quarry_ride_on_the_line<const N: usize>(classes: [Class; N]) -> World {
        let mut w = World::quarry_on_the_line(classes);
        let line = crate::heave::RANGE_LINE;
        let origin = w.map_origin();
        let (at, tow) = (Fx::from_int(76), Fx::from_int(44));
        w.heave = crate::heave::Heave::long_come(line, at, w.frame);
        // Dragged here already, so the cart stands in the slot.
        let ago = w.frame.wrapping_sub(1 << 11);
        w.heave.open(Fx::ONE, ago);
        w.heave.open(at, ago);
        let ground = w.terrain();
        let seats = w.seats as usize;
        w.bred.live[0] = crate::breed::quarry::born_on(line, at, 1, seats, origin, |p| {
            ground.still_at(ground.over_the_lower(p.x, p.z))
        });
        let (behind, way) = crate::heave::along(line, at.sub(tow));
        let heading = crate::math::atan2_turns(way.z, way.x);
        w.fasten_the_ride(behind.sub(origin), heading, N);
        w
    }

    /// The tail stood up where it is with two plates off, the cart open at
    /// `cart` (its x and z) with an iron fast in each socket, and `seats`
    /// lashed to its mast.
    fn fasten_the_ride(&mut self, cart: V3, heading: Fx, seats: usize) {
        use crate::breed::quarry;
        use crate::cart::{FarEnd, Iron, IronState};
        let w = self;
        let ground = w.terrain();
        let l = &mut w.bred.live[0];
        let mut tail = quarry::Tail::of(l);
        tail.stand_toward(Fx::ratio(1, 2));
        let sockets = [6, 8];
        for n in sockets {
            tail.strip(n);
        }
        tail.keep(l);
        let l = *l;
        let floor = ground.floor_below(ground.over_the_lower(cart.x, cart.z));
        w.put_cart(V3::new(cart.x, floor, cart.z), heading);
        w.cart.opening = true;
        w.cart.open = t::cart_open_frames() as u16;
        for (k, n) in sockets.into_iter().enumerate() {
            let Some(at) = quarry::socket(&l, n) else {
                continue;
            };
            let from = w.cart.at(crate::cart_shape::PIVOTS[k]);
            let d = V3::new(at.x.sub(from.x), Fx::ZERO, at.z.sub(from.z));
            w.cart.irons[k] = Iron {
                state: IronState::Fast,
                far: FarEnd::Bred,
                slot: 0,
                part: n as u8,
                at,
                paid: crate::math::wide_flat_len(d)
                    .add(t::cart_line_slack())
                    .max(t::cart_line_out()),
                ..Iron::default()
            };
        }
        w.cart.lashed = ((1u32 << seats.min(MAX_PLAYERS)) - 1) as u8;
    }

    /// Is this a hunt of the quarry's tail?
    pub(super) fn quarry_here(&self) -> bool {
        self.bred.on && !self.pit_clock() && self.bred.live.iter().any(crate::breed::quarry::is)
    }

    pub(super) fn quarry_alive(&self) -> bool {
        let up = |l: &world::Live| crate::breed::quarry::is(l) && l.health > 0;
        self.bred.on && !self.pit_clock() && self.bred.live.iter().any(up)
    }

    /// **Is the quarry here the pit's clock** (`underfall::clock`), not a hunt
    /// of it? The Recruit's pit is on its own line and nobody baited it. It is
    /// the place's threat, not a round: a death there is the pit's, never the
    /// plain's fight started again, and a kill wins no hunt.
    fn pit_clock(&self) -> bool {
        self.heave.line == crate::heave::PIT_LINE
            && !self
                .bred
                .live
                .iter()
                .any(|l| crate::breed::quarry::ambush(l).is_some())
    }

    /// **The fight over, it starts again**: fresh fighters, a fresh tail.
    pub(super) fn quarry_again(&mut self) {
        let ambush = crate::breed::quarry::ambush(&self.bred.live[0]);
        self.begin_round();
        if let Some(standoff) = ambush {
            self.lay_ambush(standoff, self.frame);
        } else {
            self.lay_the_quarry(24, self.frame, self.seats as usize);
        }
    }

    /// **A fight with one of the Underfall's dozen**: the basin as it is, with
    /// the Brackenmaw and the herd taken out of it, fighter one standing
    /// `standoff` metres from where creature `kind` sleeps (on the open side of
    /// it, facing it) and every other seat a little further round. What the
    /// hunter fights (`crates/hunt/src/bred.rs`, which calls this). The play
    /// tool does not start one: it starts the Underfall, and a creature wakes
    /// when a fighter comes within reach of its home.
    pub fn bred_hunt<const N: usize>(classes: [Class; N], kind: usize, standoff: i32) -> World {
        if kind == homes::FIRST_HUNT {
            return World::first_hunt_from(classes, standoff);
        }
        assert!(
            kind < world::KINDS,
            "bred_hunt fights the Underfall's rows; row {kind} is the Wood's"
        );
        let mut w = World::hunt_in(classes, [None; MAX_MONSTERS], ArenaId::UNDERFALL);
        w.monsters = [None; MAX_MONSTERS];
        w.meadow = crate::meadow::Link::OFF;
        w.bred.on = true;
        // The others are not here: only this one wakes.
        w.bred.slain = !(1u64 << kind) & ((1u64 << world::KINDS) - 1);
        let ground = w.terrain();
        let origin = w.map_origin();
        let home = world::home_in(kind, origin, &ground);
        // Out into the basin from it, toward the middle of the plain.
        let middle = V3::new(
            Fx::ZERO.sub(origin.x),
            Fx::ZERO,
            Fx::from_int(96).sub(origin.z),
        );
        let mut out = V3::new(middle.x.sub(home.x), Fx::ZERO, middle.z.sub(home.z)).normalized();
        if out.flat_len().raw() == 0 {
            out = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
        }
        for (i, p) in w.players.iter_mut().enumerate().take(N.min(MAX_PLAYERS)) {
            let back = Fx::from_int(standoff + 2 * i as i32);
            let side = V3::new(out.z.neg(), Fx::ZERO, out.x).scale(Fx::from_int(3 * i as i32));
            let x = home.x.add(out.x.mul(back)).add(side.x);
            let z = home.z.add(out.z.mul(back)).add(side.z);
            let y = ground.floor_below(ground.over_the_lower(x, z));
            p.pos = V3::new(x, y, z);
            p.vel = V3::ZERO;
            p.facing = V3::new(out.x.neg(), Fx::ZERO, out.z.neg());
        }
        w
    }
}

impl World {
    /// **Everything a ray can meet, as the world stands.** The stones are
    /// `stones::gather`'s and the ground is `World::terrain`'s, which the
    /// caller holds. The one place a kind of thing is put on the ray's list:
    /// a scene built by hand is one that means to leave something out.
    pub fn scene<'a>(&'a self, stones: &'a Field, ground: &'a Terrain) -> Scene<'a> {
        Scene {
            stones,
            players: &self.players,
            effects: &self.effects,
            quarry: &self.monsters,
            critters: &self.critters,
            bred: self.bred_view(),
            arena: ground,
        }
    }

    /// **The first small hunt** (`docs/world/creatures/first-hunt.md`): the
    /// valley, stood just out of Hearth's gate, with the animal lying on the
    /// South Bank ([`homes::FIRST_HUNT_MARK`]). What `--first-hunt` starts.
    pub fn first_hunt<const N: usize>(classes: [Class; N]) -> World {
        let mut w = World::arrive(
            classes,
            crate::valley::Journey::default(),
            ArenaId::MOUTH,
            Some(0),
            N as u8,
        );
        w.begin_first_hunt();
        w
    }

    /// **Lay the first small hunt in a valley already under way**: its animal
    /// lies on its mark, whole and not dead whatever happened to it before,
    /// and the South Bank's gnawers are away (their hunt ended, if it was
    /// on). Nothing happens outside the valley. A world built afresh
    /// (`arrive`, a restart) has to be asked again.
    pub fn begin_first_hunt(&mut self) {
        if !self.valley.on || crate::underfall::is(self.arena) {
            return;
        }
        self.keep_the_wood();
        self.bred.first_hunt = world::FirstHunt::Laid;
        self.bred.first_small = 0;
        for kind in homes::FIRST_HUNT..=homes::FIRST_SMALL[2] {
            self.bred.forget(kind, self.map_origin());
        }
        if self.hunting() && self.den_id() == crate::valley::ranges::SOUTH_BANK {
            self.calm();
        }
    }

    /// Lay the first quarry on Harrowgate's open field. The call is safe on
    /// every frame and only succeeds in the camp's yard map.
    pub fn begin_harrow_hunt(&mut self) -> bool {
        if !crate::harrow::is(self.arena) {
            return false;
        }
        self.keep_the_wood();
        self.bred.on = true;
        self.bred.first_hunt = world::FirstHunt::HarrowLaid;
        self.bred.first_small = 0;
        self.bred.forget(homes::FIRST_HUNT, self.map_origin());
        for kind in homes::FIRST_SMALL {
            self.bred.forget(kind, self.map_origin());
        }
        true
    }

    /// Whether this is the Harrowgate hunt, including its return to camp.
    pub fn harrow_hunt_laid(&self) -> bool {
        self.bred.first_hunt.at_harrowgate()
    }

    /// **Is the first hunt's animal dead?** For whoever ends the hunt: false
    /// until the frame it dies and true from then on, so it changes once.
    /// False in a world where the hunt is not laid, and
    /// [`World::begin_first_hunt`] makes it false again.
    pub fn first_hunt_won(&self) -> bool {
        self.bred.is_slain(homes::FIRST_HUNT)
    }

    /// The first hunt with fighter one `standoff` metres from the mark, on the
    /// gate's side of it, facing it, and every other seat beside: what the
    /// scripted hunter fights.
    fn first_hunt_from<const N: usize>(classes: [Class; N], standoff: i32) -> World {
        let mut w = World::first_hunt(classes);
        let ground = w.terrain();
        let home = world::home_in(homes::FIRST_HUNT, w.map_origin(), &ground);
        let (mx, mz) = homes::FIRST_HUNT_MARK;
        let (gx, gz) = homes::FIRST_HUNT_GATE;
        let out = V3::new(Fx::from_int(gx - mx), Fx::ZERO, Fx::from_int(gz - mz)).normalized();
        for (i, p) in w.players.iter_mut().enumerate().take(N.min(MAX_PLAYERS)) {
            let back = Fx::from_int(standoff);
            let side = V3::new(out.z.neg(), Fx::ZERO, out.x).scale(Fx::from_int(3 * i as i32));
            let x = home.x.add(out.x.mul(back)).add(side.x);
            let z = home.z.add(out.z.mul(back)).add(side.z);
            let y = ground.floor_below(ground.over_the_lower(x, z));
            p.pos = V3::new(x, y, z);
            p.vel = V3::ZERO;
            p.facing = V3::new(out.x.neg(), Fx::ZERO, out.z.neg());
            if let Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = Mechanic::Shadow(crate::class::Shadow::attending(p.pos, p.facing));
            }
        }
        w
    }

    /// **The live dozen as a path meets them** (`aim::Scene::bred`): empty
    /// when nothing of them stirs, so a scene built in any other place costs
    /// what it did.
    pub fn bred_view(&self) -> aim::BredView<'_> {
        if !self.bred.on || !self.bred.stirring() {
            return aim::BredView::NONE;
        }
        aim::BredView {
            pool: Some(&self.bred),
            now: self.frame as i32,
            origin: self.map_origin(),
        }
    }
}

impl World {
    /// The dozen as a scene wants them where `self` is borrowed mutably while
    /// the scene is alive: a copy of the pool (empty when nothing stirs, so
    /// nothing is copied), the frame and the map's origin.
    pub(super) fn bred_copy(&self) -> (world::Pool, i32, V3) {
        let pool = if self.bred.on && self.bred.stirring() {
            self.bred
        } else {
            world::Pool::NONE
        };
        (pool, self.frame as i32, self.map_origin())
    }
}

impl World {
    /// **An effect landing on the dozen**: the shape it reaches with against
    /// each live creature's body at the pose it has -- the balls a fighter's
    /// blow is tested against (`world::balls`) -- once a creature for the
    /// effects that cut once a pass, through the same door as a fighter's
    /// (`Pool::hurt`). Returns what went in.
    pub(super) fn gore_bred_by(
        &mut self,
        effect: &mut Effect,
        reach: EffectReach,
        share: Fx,
    ) -> i32 {
        if !self.bred.on || !self.bred.stirring() {
            return 0;
        }
        let once = effect.kind.once_a_pass();
        let owner = (effect.owner as usize).min(MAX_PLAYERS - 1);
        let raw = Fx::from_int(effect.damage())
            .mul(share)
            .mul(preying(effect.class, false))
            .to_int();
        let mut total = 0;
        for slot in 0..world::LIVE {
            let l = self.bred.live[slot];
            if !l.alive() || (once && l.seared >> owner & 1 != 0) {
                continue;
            }
            let inside = self.bred_reached(slot, reach);
            if !inside {
                continue;
            }
            if once {
                self.bred.live[slot].seared |= 1 << owner;
            }
            let from = match reach {
                EffectReach::Column(at, _) => at,
                EffectReach::Line(a, _, _) => a,
                EffectReach::Slab(..) => effect.pos,
            };
            let raw = crate::water::worth(raw, self.soak_effect(effect, l.pos()));
            let dealt = self.strike_bred(slot, effect.class, raw, from);
            if dealt > 0 && small_body_mark(effect, BRED_VICTIM + slot) {
                self.bred.live[slot].tally.mark();
            }
            self.pay_for_a_blow(
                effect,
                Owes {
                    dealt,
                    raw,
                    from,
                    at: l.pos(),
                    drinks: true,
                    opens: dealt > 0,
                },
            );
            total += dealt;
        }
        total
    }
}

#[cfg(test)]
mod body_contact {
    use super::*;

    #[test]
    fn a_lunge_stops_at_the_ribs_but_a_dodge_and_a_high_jump_pass() {
        let mut w = World::versus_in([Class::Champion], crate::arena::ArenaId::PROVING_GROUND);
        w.bred.on = true;
        w.bred.live[0] = world::Live {
            kind: homes::FIRST_HUNT as u8,
            health: 100,
            ..world::Live::EMPTY
        };
        let at = |y, z| V3::new(Fx::ZERO, Fx::from_int(y), Fx::ratio(z, 10));
        w.players[0].pos = at(0, 12);
        let before = std::array::from_fn(|i| target(&w.players[i]));
        w.players[0].pos = at(0, 4);
        w.players[0].grounded = true;
        w.keep_out_of_ribs(&before);
        assert!(
            w.players[0].pos.z > Fx::ratio(8, 10),
            "{:?}",
            w.players[0].pos
        );
        w.players[0].action = Action::Dodge {
            left: t::dodge_frames(),
        };
        w.players[0].pos = at(0, 4);
        w.keep_out_of_ribs(&before);
        assert_eq!(w.players[0].pos, at(0, 4));
        w.players[0].action = Action::Free;
        w.players[0].pos = at(5, 4);
        w.keep_out_of_ribs(&before);
        assert_eq!(w.players[0].pos, at(5, 4));
    }
}

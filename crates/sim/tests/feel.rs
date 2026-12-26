//! The feel harness.
//!
//! "Feels good" cannot be a test. The *properties that must hold for the design
//! to work* can be, and those are what live here.
//!
//! These pin relationships, not values. Every number in `tuning.rs` and
//! `moves.rs` should move freely during tuning; if one of these fails, either
//! it is a bug or a design decision changed — and then `docs/design/feel-log.md`
//! and the relevant design document need updating too, not just the assertion.
//!
//! Record what you tried in the feel log, including the things you reverted.

use sim::class::ALL_CLASSES;
use sim::fixed::Fx;
use sim::moves::{self, Move};
use sim::state::{SLOT_COMMITTED, SLOT_POKE};
use sim::tuning as t;

fn every_move() -> impl Iterator<Item = (&'static str, Move)> {
    // By value: move data is live now, so there is no `'static` table to borrow.
    //
    // Moves with no hit volume are left out. There is one -- the Champion's
    // pole vault -- and it is not an attack that happens to miss, it is a way
    // into the air on the attack grammar's button. Every assertion below is
    // about what connecting with somebody is worth, and it never connects.
    ALL_CLASSES.iter().flat_map(|c| {
        moves::table(*c)
            .into_iter()
            .filter(|m| m.strikes())
            .map(move |m| (c.name(), m))
    })
}

// ---------------------------------------------------------------------------
// Attacks
// ---------------------------------------------------------------------------

#[test]
fn every_attack_is_punishable_on_block() {
    // If a move were plus on block, the correct play would be to throw it out
    // forever and blocking would be pointless. This is the single property
    // that keeps offence honest.
    for (class, m) in every_move() {
        assert!(
            m.on_block() < 0,
            "{class} {}: {:+} on block. A move that is plus on block has no counterplay.",
            m.name,
            m.on_block()
        );
    }
}

#[test]
fn committed_moves_are_more_punishable_than_pokes() {
    // Risk has to scale with reward, per class.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        let poke = &table[0];
        // A button's moves: the Blood mage's rows that no button throws --
        // a plant's lash, the reaped thorns, the rip and the impaling -- are
        // what a thing she made, or a grab she already landed, does.
        let committed = table
            .iter()
            .enumerate()
            .filter(|(k, _)| {
                class != sim::class::Class::BloodMage || moves::blood::thrown(*k as u8)
            })
            .map(|(_, m)| m)
            .max_by_key(|m| m.damage)
            .unwrap();
        assert!(
            committed.on_block() < poke.on_block(),
            "{}: {} ({:+} on block) is not more punishable than the poke {} ({:+})",
            class.name(),
            committed.name,
            committed.on_block(),
            poke.name,
            poke.on_block()
        );
        assert!(
            committed.damage > poke.damage * 2,
            "{}: the committed move does not pay enough for its risk",
            class.name()
        );
    }
}

#[test]
fn landing_a_hit_keeps_the_initiative_or_resets_neutral() {
    // On hit you should be no worse off than the defender, or hitting someone
    // would be a mistake.
    //
    // Two exemptions, both real rather than convenient.
    //
    // A move that hands out **no stun at all** is not buying the initiative and
    // cannot be measured as though it were. The Elementalist's auto is the one
    // of those: a beam that takes whatever the opponent was charging and gives
    // them their frames straight back. What keeps that honest is the first test
    // below, not this one.
    //
    // A move that **re-hits** breaks the arithmetic itself. `on_hit` is hitstun
    // minus the frames you are still busy for, and it assumes the exchange is
    // over once you connect. The Champion's Rush slash is still swinging when
    // the next cut lands, so what it costs is the whole active window and what
    // it pays is every cut inside it. The second test below is its guard.
    for (class, m) in every_move().filter(|(_, m)| m.hitstun > 0 && m.rehit == 0) {
        assert!(
            m.on_hit() >= 0,
            "{class} {}: {:+} on hit — connecting leaves you at a disadvantage",
            m.name,
            m.on_hit()
        );
    }
}

#[test]
fn a_move_that_keeps_hitting_lands_more_than_once_inside_its_own_swing() {
    // The guard on the second exemption. A re-hit interval longer than the
    // active window would be a normal move with a misleading field on it, and
    // the exemption above would be hiding a move that is simply minus on hit.
    for class in ALL_CLASSES {
        for m in moves::table(class).iter().filter(|m| m.rehit > 0) {
            assert!(
                m.active > m.rehit,
                "{}: {} re-hits every {} frames and is only active for {}",
                class.name(),
                m.name,
                m.rehit,
                m.active
            );
        }
    }
}

#[test]
fn a_move_that_never_stuns_is_the_cheapest_thing_its_class_throws() {
    // The price of the exception above, and the reason it is not a loophole.
    //
    // A move that lands without stunning gives the defender their turn back
    // immediately, so the attacker must not also come out of it ahead -- it has
    // to be minus on hit, or it would be a button you could simply hold down.
    // And it has to be the smallest hit in the class: what it buys is an
    // interrupt, not damage, and a no-stun move that also hit hard would beat
    // the moves that pay stun for their damage at their own game.
    //
    // **Only moves that actually swing something.** A move with no hitbox --
    // `radius` zero, a gesture that puts something into the world and lets the
    // thing it placed do the hitting -- has no frame advantage to be wrong
    // about: `on_hit` is derived from the attacker's own active and recovery
    // frames against a victim the move never touches, which is why the frame
    // table prints `--` for it rather than a number. The rule above is about
    // hitboxes that trade stun for an interrupt, and a gesture trades nothing.
    // Asked of one anyway it reads a `damage` field that belongs to whatever
    // the gesture placed, which is how it came to have an opinion about the
    // Reaver's Send shadow -- a move whose damage is carried by the second body
    // on its way home, and which by design cannot interrupt anybody at all.
    // See `Hit::interrupts`.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        // The cheapest *hit*. A move that deals nothing at all -- the
        // Elementalist's drafts move things and hurt nobody -- is not a hit
        // an interrupt could be cheaper than.
        let softest = table
            .iter()
            .filter(|m| m.damage > 0)
            .map(|m| m.damage)
            .min()
            .unwrap();
        for m in table.iter().filter(|m| m.hitstun == 0 && m.strikes()) {
            assert!(
                m.on_hit() < 0,
                "{} {}: {:+} on hit with no stun at all -- free pressure",
                class.name(),
                m.name,
                m.on_hit()
            );
            assert_eq!(
                m.damage,
                softest,
                "{} {}: hits for {} without stunning, and something in the class hits \
                 for less. A move that buys an interrupt should not also buy damage.",
                class.name(),
                m.name,
                m.damage
            );
        }
    }
}

#[test]
fn each_class_has_something_fast_and_something_slow() {
    // A class whose moves all have the same startup has no rhythm.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        let fastest = table.iter().map(|m| m.startup).min().unwrap();
        let slowest = table.iter().map(|m| m.startup).max().unwrap();
        assert!(
            fastest < t::HUMAN_REACTION_FRAMES,
            "{}: nothing is faster than reaction time; neutral will feel sluggish",
            class.name()
        );
        assert!(
            slowest >= t::HUMAN_REACTION_FRAMES,
            "{}: everything is unreactable; nothing can be punished on sight",
            class.name()
        );
    }
}

#[test]
fn every_class_can_beat_a_turtle() {
    // Guard is a frontal arc with no chip damage, so without an answer to it
    // blocking would be a solved strategy. Either an unblockable, or an
    // overhead that beats crouch-blocking.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        assert!(
            table.iter().any(|m| m.unblockable || !m.hits_crouching),
            "{}: no answer to a blocking opponent",
            class.name()
        );
    }
}

// ---------------------------------------------------------------------------
// Defence
// ---------------------------------------------------------------------------

// These compare constants, so clippy flags them. That is exactly what they are
// for: pinning a relationship between two tunables that must not invert.
#[allow(clippy::assertions_on_constants)]
#[test]
fn the_parry_window_is_a_read_not_a_reaction() {
    // Parry has to be anticipated. If the window were wider than reaction time
    // it would beat everything on sight and offence would stop existing.
    assert!(
        t::parry_window() < t::HUMAN_REACTION_FRAMES,
        "parry is reactable, which makes it strictly better than blocking"
    );
}

#[test]
fn a_parry_actually_pays_for_itself() {
    // The stagger has to be long enough to land the slowest punish, or nobody
    // would risk the tight window.
    let slowest_startup = every_move().map(|(_, m)| m.startup).max().unwrap();
    assert!(
        t::parry_stagger() > slowest_startup,
        "parry stagger ({}) is shorter than the slowest move's startup ({slowest_startup}); \
         a correct read cannot be cashed in",
        t::parry_stagger()
    );
}

#[allow(clippy::assertions_on_constants)]
#[test]
fn a_dodge_has_a_vulnerable_tail() {
    // Invulnerable for its whole duration would make dodge beat everything and
    // never be punished.
    assert!(
        t::dodge_iframes() < t::dodge_frames(),
        "dodge is invulnerable for its entire duration"
    );
    let tail = t::dodge_frames() - t::dodge_iframes();
    let fastest = every_move().map(|(_, m)| m.startup).min().unwrap();
    assert!(
        tail > fastest,
        "the dodge tail ({tail}f) is shorter than the fastest startup ({fastest}f), \
         so a whiffed dodge cannot be punished"
    );
}

#[test]
fn guard_is_an_arc_not_a_bubble() {
    // A full-circle guard cannot be walked around, which removes the whole
    // reason to reposition.
    assert!(
        t::guard_arc_cos().raw() > 0,
        "guard covers 180 degrees or more; flanking a turtle is impossible"
    );
}

#[test]
fn blocking_and_crouching_both_cost_mobility() {
    assert!(t::guard_move_speed().raw() < t::move_speed().raw());
    assert!(t::crouch_move_speed().raw() < t::move_speed().raw());
    assert!(
        t::guard_turn_rate().raw() < t::turn_rate().raw(),
        "guarding does not slow your turn, so the facing arc costs nothing"
    );
}

// ---------------------------------------------------------------------------
// Match shape
// ---------------------------------------------------------------------------

#[test]
fn time_to_kill_is_in_the_right_neighbourhood() {
    // Target is roughly 60 seconds in versus. This assumes a generous hit rate,
    // so it is a sanity bound rather than a prediction: it catches damage
    // numbers that are wrong by an order of magnitude, not by 20%.
    //
    // Against every class's bar, because health is per class now: the Reaver's
    // is the shortest on the roster and the bound has to hold for her too.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        let best = table.iter().max_by_key(|m| m.damage).unwrap();
        for victim in ALL_CLASSES {
            let hits_to_kill = t::health_of(victim) / best.damage;
            assert!(
                (3..=30).contains(&hits_to_kill),
                "{}: {} kills a {} in {hits_to_kill} hits",
                class.name(),
                best.name,
                victim.name()
            );
        }
    }
}

#[test]
fn the_dodge_outruns_a_walk() {
    assert!(
        t::dodge_speed().raw() > t::move_speed().raw(),
        "dodging is slower than walking, so it is never worth the commitment"
    );
}

/// The most damage one cast of a move can do to one target.
///
/// Every ability the Blood mage has is a *several* rather than a one: the blade
/// cuts on the way out and again on the way back, the Grasp is four arms, and
/// any move at all can be given a re-hit interval. A cost weighed against a
/// single connection would say all four are a losing trade, and the class would
/// be unplayable by its own numbers.
fn best_case(m: &Move) -> i32 {
    use sim::effects::{EffectKind, GRASP_ARMS};
    // A move that keeps hitting connects once per interval across its active
    // window. Zero is the normal rule -- one connection.
    let swings = m.active.checked_div(m.rehit).map_or(1, |n| n.max(1) as i32);
    match EffectKind::from_code(m.effect) {
        // The ridge is not for whoever the fingers close on, so it is one or the
        // other: the closing is the best of it.
        Some(EffectKind::Vise) => EffectKind::Vise.damage(m),
        Some(EffectKind::Thorns) => EffectKind::Thorns.damage(m),
        Some(EffectKind::Bloodletter) => EffectKind::Bloodletter.damage(m) * 2,
        Some(EffectKind::Grasp) => EffectKind::Grasp.damage(m) * GRASP_ARMS as i32,
        // The bolt cuts once, and then the bleed it opened runs its length;
        // the Cast's head bites once and opens the same bleed.
        Some(EffectKind::Haemorrhage | EffectKind::ScytheHead) => {
            EffectKind::Haemorrhage.damage(m)
                + t::bleed_damage() * (t::bleed_lasts() / t::bleed_tick()) as i32
        }
        // The Hemoplague ticks for as long as the cloud stands, on whoever
        // stays in it.
        Some(EffectKind::Plague) => {
            m.damage * (t::plague_lasts() / t::plague_tick().max(1)) as i32
        }
        // A field, for as long as it stands. The move's own hit lands too.
        //
        // `FireTornado` never actually reaches this match: nothing casts one
        // by code, Cataclysm only ever turns an existing fire pillar into
        // one at runtime. It is grouped here anyway, for the day something
        // does ask a Move for its best case against a tornado's own numbers.
        // The spike is one event now: on bare floor the move's own disc is
        // the whole hit, and the thing standing in the floor afterwards is
        // only to look at.
        Some(EffectKind::BlackSpike) => m.damage * swings,
        Some(
            kind @ (EffectKind::FirePillar
            | EffectKind::FireTornado
            | EffectKind::GuillotineLotus
            // The Dual mage's two fields answer the same way: the strike
            // lands and then the ground it left burns for as long as
            // somebody stands in it. Her tether is the same sum with the
            // move's own hit set to a catch rather than a blow.
            | EffectKind::JudgementField
            | EffectKind::Tether
            // And the Abyss, a black sun that ticks for as long as it stands;
            // Binary's stars and a sigil, which strike and burn on a clock
            // for as long as they last.
            | EffectKind::Abyss
            | EffectKind::Stars
            | EffectKind::Sigil),
        ) => {
            let ticks = kind.life() / t::effect_tick_frames().max(1);
            m.damage * swings + kind.damage(m) * ticks as i32
        }
        // The burst is a single detonation at the far end of the line, so it
        // is the line's own hit plus one of it rather than a number per tick.
        // A Quake is the same shape: a shake that only staggers, and then one
        // eruption.
        Some(kind @ (EffectKind::LanceBurst | EffectKind::Quake)) => {
            m.damage * swings + kind.damage(m)
        }
        // The Champion's full charges leave theirs through `moves::puts_out`
        // rather than this column, so no row names them here; listed so the
        // match is complete, at the move's hit and one of the effect's.
        Some(
            kind @ (EffectKind::Crescent
            | EffectKind::Shockwave
            | EffectKind::Cuts
            | EffectKind::Javelin
            // And his ability's Bear, the same way.
            | EffectKind::Bear),
        ) => m.damage * swings + kind.damage(m),
        // Her ability's lance is the whole of the move's blow, struck once: the
        // move itself has no volume.
        Some(EffectKind::TwinLance) => m.damage,
        // The Lever's two blows are all of the move's: the blade going in,
        // which is the move's number, and the wrench.
        Some(EffectKind::Lever) => m.damage + sim::tuning::lever_wrench_damage(),
        // A pool is what a hit leaves, not what a cast places, and it deals
        // nothing on its own. No move's row says it; listed so the match is
        // complete.
        // A cloud of embers is what a burst leaves, not what a cast places,
        // and its burn is the cloud's own row rather than the shot's.
        // Rough terrain slows and deals nothing; the crack that left it is
        // the move's own hit.
        // The drafts and the air ring move things and deal nothing; a ring
        // of fire is what a landing leaves, not what a cast places.
        Some(
            EffectKind::Pool
            | EffectKind::Embers
            | EffectKind::Rough
            | EffectKind::Updraft
            | EffectKind::Downdraft
            | EffectKind::AirRing
            | EffectKind::FireRing
            // The three of 2026-10-09 are placed by the world from the move
            // that makes them, never by a row's code: a ball that hurts
            // nobody, a carpet and a wash whose burns are fields of their own.
            | EffectKind::AirBall
            | EffectKind::FireCarpet
            | EffectKind::Fountain
            // The Blood mage's nova and nail are placed by the world from the
            // move, and are the move's own one hit.
            | EffectKind::Nova
            | EffectKind::Nail
            // Hers of 2026-10-13 and 2026-10-18 are placed by the world too,
            // never by a row's code: the vines are a field the world ticks, a
            // thrall bites with what it holds, a heart hits nobody, and the
            // cone is the picture of a blow already landed.
            | EffectKind::Heart
            | EffectKind::Thrall
            | EffectKind::Vines
            | EffectKind::Cascade
            // The Dual mage's bursts are placed by the world from the move --
            // a Shadowstep's arrival, Judgement's ring of columns, Apotheosis
            // -- never by a row's code; what a purge adds is the curse's, not
            // the move's.
            | EffectKind::Burst
            // The Reaver's, 2026-10-10: placed by the world from the move
            // (`moves::puts_out`), never by a row's code. Each is the move's
            // own cut; the Whirl's repeats are the shadow's, not the move's.
            | EffectKind::ShadowWhirl
            | EffectKind::ShadowBurst
            | EffectKind::ShadowFan
            | EffectKind::ShadowRing
            // Fissure's surge, 2026-10-18: placed by the world on the move's
            // first active frame, never by a row's code. Its blow is the
            // move's own, at a tap.
            | EffectKind::Surge
            // The Reaping, 2026-10-19: the picture of a full tally cashed,
            // placed by the world on the blow that cashed it. It hits
            // nobody; the blow is the move's own.
            | EffectKind::Reaping
            // The Red claw's marks, 2026-11-07: the claw struck once as it
            // landed, for its row (`World::claw_lands`); the marks hit
            // nobody.
            | EffectKind::Claw,
        )
        | None => m.damage * swings,
    }
}

#[test]
fn the_blood_mage_pays_to_grow_and_nobody_else_pays_for_anything() {
    // The class is its economy: health out on the press, health back on the
    // hit. Both halves on every one of her abilities, and on nobody else's --
    // a second class quietly acquiring a health cost would mean the mechanic
    // had stopped being an identity and become a tax.
    //
    // Restored after a merge dropped it. It is the assertion that stops a
    // tuning pass from quietly making an ability cost more than landing it
    // perfectly can ever return, which is the one way this class breaks that
    // looks like a balance choice rather than a bug.
    //
    // **What she throws** (2026-11-04): the four rows no button throws --
    // her plants' lash and reaped thorns, the rip and the impaling -- are what a
    // thing she made does, never pressed and never paid for.
    for class in ALL_CLASSES {
        let blood = class == sim::class::Class::BloodMage;
        for (kind, m) in moves::table(class).iter().enumerate() {
            if blood && !moves::blood::thrown(kind as u8) {
                continue;
            }
            // **What she pays for is what she grows** (2026-11-06, from
            // play: "everything still costs health even though we said it
            // shouldn't"): the spike's plant holds what it cost, and `Q` and
            // `E` keep theirs until they are redesigned. The scythe and the
            // Red Hand are free.
            let pays = blood
                && matches!(
                    kind as u8,
                    moves::blood::BLACK_SPIKE
                        | moves::blood::RISING_SPIKE
                        | moves::blood::COAGULATE
                        | moves::blood::HEART
                );
            assert_eq!(
                m.cost > 0,
                pays,
                "{} {}: health cost {} does not match the class mechanic",
                class.name(),
                m.name,
                m.cost
            );
            if blood {
                // The return is a place on the floor now, not a share of the
                // hit: `tests/essence.rs` pins that an ability landed over a
                // pool of its own making returns more than it cost, and one
                // landed on bare floor returns nothing. What is pinned here is
                // that nothing of hers pays out on the hit itself any more --
                // a leech that survived on one move would be a heal she never
                // has to go anywhere for.
                assert_eq!(
                    m.leech, 0,
                    "{}: returns {}% of its damage wherever it lands, which is a heal \
                     with nowhere to go to",
                    m.name, m.leech
                );
            }
        }
    }
}

#[test]
fn the_blood_mage_does_not_kill_in_two_buttons() {
    // The other side of the same tuning pass. Her placed abilities are worth
    // several connections each, so the per-hit damage in the table says very
    // little about what one cast is actually worth -- which is how the spike
    // ended up at nearly two thirds of a health bar without any single number
    // in the table looking wrong.
    use sim::class::Class;
    for m in moves::table(Class::BloodMage) {
        let cast = best_case(&m);
        assert!(
            cast * 3 < t::max_health(),
            "{}: one cast is {cast} against a {} bar, so three of them is the match",
            m.name,
            t::max_health()
        );
    }
}

#[test]
fn preying_on_the_disabled_is_worth_feeling_and_is_not_an_execution() {
    // Both ends. Below about a fifth extra it is a number nobody notices and
    // the Grasp goes back to being a root with no payoff; far above it and
    // landing one disable is the match, which is the opposite of a game built
    // on reads and whiff punishment.
    let mul = t::disabled_damage_mul();
    assert!(
        mul.raw() > Fx::ratio(6, 5).raw(),
        "the bonus is {}x, which nobody will feel",
        mul.to_f32_for_render()
    );
    assert!(
        mul.raw() < Fx::from_int(2).raw(),
        "the bonus is {}x, so one read ends the round",
        mul.to_f32_for_render()
    );

    // And the disable it is built around is deliberately **too short to react
    // to**. The Grasp is a way to drag somebody into something that is already
    // happening, not a free window to start one in: a mage who waits to see the
    // arms close and then presses her expensive button has already missed it.
    // That is what makes the ability high risk -- the commitment is made before
    // it is known to have landed. See `docs/design/kits/blood-mage.md`.
    use sim::state::SLOT_SPECIAL;
    let hold = moves::get(sim::class::Class::BloodMage, SLOT_SPECIAL).grabs;
    let kit = moves::table(sim::class::Class::BloodMage);
    let dearest = kit
        .iter()
        .max_by_key(|m| m.cost)
        .expect("the class has moves");
    assert!(
        hold < dearest.startup,
        "the catch lasts {hold} frames and {} comes out in {}, so it can be \
         thrown on reaction to the grab landing",
        dearest.name,
        dearest.startup
    );
}

#[test]
fn every_class_has_the_three_shared_slots_and_no_more_than_it_means_to() {
    // Not a design law, just a guard against a class shipping with a gap in it
    // -- or with a table somebody appended to by accident.
    //
    // The three shared slots -- poke, committed, special -- mean the same thing
    // on every class, which is what lets one control scheme drive six kits, so
    // every class has to fill all three. What a class has **past** them is a
    // decision about that class: the Blood mage's fourth is on `E`, because her
    // mechanic is health and there is nothing to toggle, the Reaver's fourth is
    // on `E` because throwing a second body across the arena and dashing it
    // home through somebody is not an instant, the Elementalist's seven are
    // those three plus Cataclysm on right click -- otherwise dead weight on a
    // class with no shield -- and then a whole row of three more for the same
    // buttons with her feet off the floor, which is the aerials question
    // `docs/design/README.md` leaves open answered for a second class --
    // the Champion's nineteen are three weapons by six situations
    // plus the vault, three of those six being the three hits of one ground
    // chain, and the Dual mage's five are those three plus Sweep on `E` -- her
    // mechanic is a meter steered by which button attacks, so `E` is free the
    // same way -- plus a second auto on right click, because her two forces
    // are two different moves rather than one move with a modifier.
    use sim::Class;
    use sim::state::{SLOT_COMMITTED, SLOT_POKE, SLOT_SPECIAL};
    for class in ALL_CLASSES {
        for slot in [SLOT_POKE, SLOT_COMMITTED, SLOT_SPECIAL] {
            assert!(
                moves::bound(class, slot as usize),
                "{} has nothing on {}",
                class.name(),
                moves::binding(class, slot as usize)
            );
        }
        let n = moves::table(class).len();
        let expected = match class {
            // Twenty-five: the nineteen of the grid, and the six full
            // charges a link held to full becomes -- 2026-10-12, see
            // `docs/design/exploration/0015_champion_momentum_and_the_charge.md`.
            // And the Bear, his ability, begun by a word rather than a button
            // (`moves::ability`, `docs/design/kits/champion.md`).
            Class::Champion => 26,
            // Sixteen: the twelve of v2 (the seven, the Cinder spray, the two
            // drafts, Quake and Tremor) and the four of 2026-10-09 -- the Air
            // ball, the Fire carpet, the Fire fountain and the earth jump. See
            // `docs/design/exploration/0008_elementalist_on_three_clicks.md`.
            // And the Vise, her ability, begun by a word rather than a button
            // (`docs/design/kits/elementalist-v2.md`).
            Class::Elementalist => 17,
            // Eleven: the blade, the execution and the shadow on the floor,
            // in the air and leaving it, the lotus, and Deadly mistake on
            // `E` -- 2026-10-09, see
            // `docs/design/exploration/0011_shadow_reaver_on_three_clicks.md`.
            // And the Lever, her ability, on no button (`moves::ability`,
            // `docs/design/kits/shadow-reaver.md`).
            Class::ShadowReaver => 12,
            // Seven: Bash, Slam and the Grapple, then Rebound in the air and
            // the three takeoffs -- 2026-10-10, see
            // `docs/design/exploration/0012_bulwark_on_three_clicks.md`.
            Class::Bulwark => 7,
            // Fourteen: the two taps and their two fields (the Haemorrhage
            // and the Carpet, Command and the Summon), the spike and the
            // Stake, the three takeoffs, Coagulate on `Q`, the Hemoplague on
            // `E`, and the three finishers -- 2026-10-13. See
            // `docs/design/exploration/0016_blood_mage_thralls_and_the_well.md`.
            // And the Thorns, her ability, begun by a word rather than a
            // button (`docs/design/kits/blood-mage.md`).
            Class::BloodMage => 15,
            // Eighteen: her spellbook, 2026-10-12, and its second pass the
            // same day -- the wing autos, the takeoffs, twilight, `F` and
            // `R`, the majors, four with no button, and the three long holds;
            // and her ability, the Twin lance.
            // See `docs/design/exploration/0016_dual_mage_controls.md`.
            Class::DualMage => 19,
        };
        assert_eq!(
            n,
            expected,
            "{} has {n} moves and should have {expected}",
            class.name()
        );
    }
    assert!(
        ALL_CLASSES.iter().any(|c| moves::on_e(*c).is_some()),
        "nothing binds an ability to the mechanic key, so the slot is dead weight"
    );
}

#[test]
fn hindrance_is_proportional_to_commitment() {
    // The rule, stated once: the more a move commits you, the more it takes
    // your feet away. A poke that rooted you as hard as a slam would make the
    // two feel the same to throw, which is the opposite of what the frame data
    // is trying to say.
    for class in ALL_CLASSES {
        let poke = moves::get(class, SLOT_POKE);
        let committed = moves::get(class, SLOT_COMMITTED);
        assert!(
            poke.mobility > committed.mobility,
            "{class:?}: the poke '{}' hinders you no less than '{}'",
            poke.name,
            committed.name
        );
        assert!(
            committed.mobility as i32 * 100 <= poke.mobility as i32 * COMMITTED_SHARE_OF_A_POKE,
            "{class:?}: '{}' hinders you barely more than the poke '{}' does ({}% against {}%)",
            committed.name,
            poke.name,
            committed.mobility,
            poke.mobility
        );
    }
}

/// How much of a poke's mobility a committed move is allowed to keep, as a
/// percentage. Half: the two have to be *obviously* different to throw, or the
/// frame data is saying one thing and the feet another.
const COMMITTED_SHARE_OF_A_POKE: i32 = 50;

#[test]
fn a_committed_move_is_a_crawl_and_never_a_stop() {
    // The other half of `a_poke_is_a_slow_not_a_stop_and_not_free`, and the same
    // two failure modes one rung down.
    //
    // Zero is the one the design gave up on 2026-09-14: a character who ignores
    // the stick reads as the game taking the controls away, and a forty-frame
    // heavy is the worst place in the game to do that. What commitment means is
    // pinned by `a_committed_move_takes_the_jump_and_the_dodge_away` below --
    // that is where the spatial cost actually lives, and it is untouched.
    //
    // The ceiling is the other failure: a committed move you can walk out of at
    // guard speed has stopped costing you the ground, and spacing is most of
    // neutral.
    for class in ALL_CLASSES {
        let committed = moves::get(class, SLOT_COMMITTED);
        let speed = t::move_speed().mul(Fx::ratio(committed.mobility as i32, 100));
        assert!(
            committed.mobility > 0,
            "{class:?}: '{}' roots you outright",
            committed.name
        );
        assert!(
            speed.raw() < t::guard_move_speed().raw(),
            "{class:?}: '{}' leaves you faster than guarding does, so committing to it \
             costs you no ground",
            committed.name
        );
    }
}

/// The button that throws a class's basic attack on the floor: left click,
/// except on the Elementalist, whose left click raises a stone (an instant,
/// not a move) and whose Bolt is the weak push on `Q` since 2026-10-09. See
/// `sim::moves::elementalist::keys`.
fn attack_button(class: sim::class::Class) -> u16 {
    match class {
        sim::class::Class::Elementalist => sim::moves::elementalist::keys::WEAK_PUSH,
        _ => sim::Input::LEFT,
    }
}

/// Aim angle for a fighter looking the way they spawn. Movement and attacks are
/// camera-relative, so a fixture that does not say where it is looking is not
/// saying what its buttons mean.
const LOOKING: u16 = 0;

/// Where player one is, and what they are doing, four frames into a move thrown
/// with `throw` while holding `then`.
fn four_frames_into(class: sim::class::Class, throw: u16, then: u16) -> (u32, i32, i32) {
    use sim::{Input, World};
    let mut w = World::with_classes([class, class]);
    w.advance([Input::aimed(throw, LOOKING), Input::default()]);
    assert!(
        w.players[0].action.attack_kind().is_some(),
        "{}: the fixture threw nothing",
        class.name()
    );
    for _ in 0..4 {
        w.advance([Input::aimed(then, LOOKING), Input::default()]);
    }
    let p = &w.players[0];
    (p.action.tag(), p.pos.y.raw(), p.vel.y.raw())
}

#[test]
fn no_attack_lets_you_jump_or_dodge_out_of_it() {
    // **What commitment means, now that nothing roots.** The spatial cost of a
    // move is not that you stand still -- it is that for its whole length the
    // only thing you can do is finish it. If jump or dodge leaked out of one,
    // the crawl above would be all that was left of the commitment, and the
    // crawl is a feel decision rather than a cost.
    //
    // Measured against the same move with no second press rather than against
    // an absolute, because a move with `self_lift` takes you off the ground on
    // its own and an assertion that you are still standing would read that as a
    // jump.
    //
    // Both attack buttons, because shift plus left click is the committed move
    // on four of the six and the Champion and the Dual mage spend the modifier
    // differently -- whatever comes out is still an attack, which is the claim.
    use sim::Input;
    for class in ALL_CLASSES {
        let attack = attack_button(class);
        for throw in [attack, Input::SHIFT | attack] {
            let quiet = four_frames_into(class, throw, 0);
            assert_eq!(
                four_frames_into(class, throw, Input::SPACE),
                quiet,
                "{}: jumped out of an attack",
                class.name()
            );
            assert_eq!(
                four_frames_into(class, throw, Input::SHIFT | Input::W),
                quiet,
                "{}: dodged out of an attack",
                class.name()
            );
        }
    }
}

#[test]
fn a_move_never_snaps_you_to_its_speed() {
    // The half of the 2026-09-14 change that does the work, and the half that
    // is easiest to lose: **the hindered speed is arrived at, not assigned.**
    //
    // Setting it outright is a one-frame drop of 5.6 m/s into a committed
    // move's crawl, which is the same lurch the old dead stop was with a
    // different number at the bottom of it. Both were reported as jarring and
    // both are this assertion. A regression here would not fail any other test
    // in the file: the speeds either side of the ramp would still be right.
    use sim::{Input, World};
    for class in ALL_CLASSES {
        let mut w = World::with_classes([class, class]);
        // Up to a full walk first: there is nothing to ramp down from
        // otherwise.
        for _ in 0..30 {
            w.advance([Input::aimed(Input::W, LOOKING), Input::default()]);
        }
        let walking = flat_speed(&w);

        // Throw the heaviest thing left click will give this class, and keep
        // holding the direction. Which move that is differs -- shift plus left
        // is the committed move on four of the six, and the Champion's left
        // click is the sword whatever the modifier says -- so the speed to ramp
        // to is read off whatever actually came out rather than assumed.
        let held = Input::SHIFT | attack_button(class) | Input::W;
        w.advance([Input::aimed(held, LOOKING), Input::default()]);
        // The Dual mage's click is undecided while it is down (2026-10-13):
        // let go, and what comes out is the tap.
        if let sim::state::Action::Channel { kind, .. } = w.players[0].action
            && moves::charge(class, kind) == Some(moves::Charge::TapOrHold)
        {
            w.advance([Input::aimed(Input::W, LOOKING), Input::default()]);
        }
        let kind = w.players[0]
            .action
            .attack_kind()
            .unwrap_or_else(|| panic!("{}: the fixture threw nothing", class.name()));
        let m = moves::get(class, kind);
        let target = t::move_speed().mul(Fx::ratio(m.mobility as i32, 100)).raw();
        assert!(
            target < walking,
            "{}: '{}' does not hinder you at all, so there is no ramp to test",
            class.name(),
            m.name
        );

        let first = flat_speed(&w);
        assert!(
            first > target,
            "{}: '{}' snapped you straight to {} on its first frame",
            class.name(),
            m.name,
            target
        );

        // And it gets there, rather than gliding for the length of the move.
        //
        // **Except while the move is driving you**, which is a different thing
        // and has to be excused rather than tolerated: a move with a `step` is
        // carrying the body forward on purpose, so the speed climbs for the
        // frames of its window and then has to come back down. What the ramp is
        // about is the frames where nothing is driving you -- see
        // `state::attack_step`.
        let mut speed = first;
        let mut settled = None;
        let window = m.step.raw().signum().unsigned_abs() as usize * (t::step_lead() as usize + 1);
        for _ in 0..8 + window {
            let was_grounded = w.players[0].grounded;
            w.advance([Input::aimed(Input::W, LOOKING), Input::default()]);
            // Read *after* the advance: the countdown runs before the movement
            // does, so the action standing at the end of a frame is the one that
            // chose that frame's velocity.
            // A haul drives the body too, and so does the Dual mage's hop,
            // which she takes as her strike passes her, inside it -- a push
            // off the floor since 2026-11-08, on the frame she leaves it.
            let hopped =
                class == sim::class::Class::DualMage && was_grounded && !w.players[0].grounded;
            let driving = stepping(&w, &m) || w.players[0].haul > 0 || hopped;
            let next = flat_speed(&w);
            if !driving {
                assert!(
                    next <= speed,
                    "{}: the ramp into '{}' went back up on a frame it was not \
                     driving the body",
                    class.name(),
                    m.name
                );
                if (next - target).abs() <= SETTLED {
                    settled = Some(next);
                }
            }
            speed = next;
        }
        assert!(
            settled.is_some(),
            "{}: '{}' is over and the walk never came back down to its own speed \
             ({speed} against {target})",
            class.name(),
            m.name
        );
    }
}

/// Is this move carrying the body forward on this frame?
///
/// The same window `state::attack_step` uses, read from the outside: `step_lead`
/// frames of the startup, and then the frame the hitbox appears on.
fn stepping(w: &sim::World, m: &Move) -> bool {
    use sim::state::Action;
    m.step.raw() != 0
        && match w.players[0].action {
            Action::Startup { left, .. } => left < t::step_lead(),
            Action::Active { left, .. } => left == m.active,
            _ => false,
        }
}

/// How close to a move's own speed counts as having arrived, in raw 16.16 bits.
///
/// Not a tolerance on the design: the ramp lands exactly on the floor, and then
/// the floor is multiplied by a *unit* direction whose components were rounded
/// to fixed point, which is worth a raw unit or two either way. Sixteen of them
/// is four ten-thousandths of a metre per second.
const SETTLED: i32 = 16;

/// Player one's horizontal speed, in raw fixed point.
fn flat_speed(w: &sim::World) -> i32 {
    let v = w.players[0].vel;
    sim::math::V3::new(v.x, Fx::ZERO, v.z).flat_len().raw()
}

#[test]
fn a_poke_is_a_slow_not_a_stop_and_not_free() {
    // Both failure modes are real. Rooted reads as the game snatching the
    // controls; unhindered removes the spacing cost of throwing it at all, and
    // spacing is most of neutral.
    for class in ALL_CLASSES {
        let poke = moves::get(class, SLOT_POKE);
        assert!(
            poke.mobility >= 30 && poke.mobility <= 80,
            "{class:?}: '{}' keeps {}% of walking speed",
            poke.name,
            poke.mobility
        );
    }
}

// ---------------------------------------------------------------------------
// Air
// ---------------------------------------------------------------------------

#[test]
fn classes_are_not_the_same_in_the_air() {
    // Weight is the most legible difference a character can have -- you can
    // read it across the arena in the first second of a match, before you know
    // a single one of their moves. If every class shared one jump arc, that
    // whole channel would be unused.
    let jumps: Vec<f32> = ALL_CLASSES
        .iter()
        .map(|c| c.mobility().jump.to_f32_for_render())
        .collect();
    let gravities: Vec<f32> = ALL_CLASSES
        .iter()
        .map(|c| c.mobility().gravity.to_f32_for_render())
        .collect();
    let spread = |v: &[f32]| {
        let (lo, hi) = v
            .iter()
            .fold((f32::MAX, 0.0f32), |(l, h), x| (l.min(*x), h.max(*x)));
        hi / lo
    };
    assert!(
        spread(&jumps) > 1.15,
        "every class jumps the same height: {jumps:?}"
    );
    assert!(
        spread(&gravities) > 1.25,
        "every class falls at the same rate: {gravities:?}"
    );
}

#[test]
fn air_control_is_weaker_than_walking_for_everyone() {
    // The air is a commitment. A class that steers in the air as well as it
    // walks on the ground has not committed to anything by jumping.
    for class in ALL_CLASSES {
        let air = class.mobility().air_speed;
        assert!(
            air.raw() < t::move_speed().raw(),
            "{}: air control ({}) is not weaker than walking",
            class.name(),
            air.to_f32_for_render()
        );
        assert!(
            air.raw() > 0,
            "{}: cannot steer in the air at all",
            class.name()
        );
    }
}

#[test]
fn nobody_hovers() {
    // Gravity and terminal velocity must both stay positive multiples, or a
    // class stops coming down and the whole positioning game with it.
    for class in ALL_CLASSES {
        let m = class.mobility();
        assert!(m.gravity.raw() > 0, "{}: no gravity", class.name());
        assert!(
            m.fall_cap.raw() > 0,
            "{}: no terminal velocity",
            class.name()
        );
        assert!(m.jump.raw() > 0, "{}: cannot jump", class.name());
    }
}

#[test]
fn an_aerial_hang_is_shorter_than_the_move_that_carries_it() {
    // A hang longer than the move is a float with an attack attached, not an
    // attack with a float attached -- and it would let a whiffed aerial stay
    // safe by simply remaining out of reach.
    for (class, m) in every_move() {
        assert!(
            m.air_stall < m.whiff_cost(),
            "{class} {}: hangs for {} frames but only lasts {}",
            m.name,
            m.air_stall,
            m.whiff_cost()
        );
    }
}

// ---------------------------------------------------------------------------
// The repeat lockout
// ---------------------------------------------------------------------------
//
// The behaviour is pinned in `tests/lockout.rs`. What belongs here is the pair
// of relationships that decide whether the rule is still the one the design
// argued for after somebody has finished dragging the knob around -- because
// the same mechanism tuned twice as far stops being a charge for repetition
// and becomes a cooldown, which `docs/design/combat-kernel.md` rules out.

#[test]
fn the_lockout_always_leaves_something_faster_to_do_than_wait() {
    // **The line between this and a cooldown, as a number.**
    //
    // Being locked out of a move is only interesting while the answer is to
    // throw something else. The moment the idle frames outlast the cheapest
    // other thing in the kit, the answer becomes *stand still until it comes
    // back* -- and standing still waiting for an ability is exactly the
    // question the combat kernel refuses to ask.
    for class in ALL_CLASSES {
        let table = moves::table(class);
        for (i, m) in table.iter().enumerate() {
            let idle = m.repeat_idle();
            if idle == 0 {
                continue;
            }
            // Something she can throw: not one of the Blood mage's rows no
            // button throws (`moves::blood::thrown`).
            let cheapest_other = table
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .filter(|(j, _)| {
                    class != sim::class::Class::BloodMage || moves::blood::thrown(*j as u8)
                })
                .map(|(_, n)| n.whiff_cost())
                .min()
                .expect("every class has more than one move");
            assert!(
                idle <= cheapest_other,
                "{} {}: locked out for {idle} frames after it finishes, and the \
                 cheapest other move in the kit takes {cheapest_other}. Past that \
                 point the correct play is to wait rather than to use the kit, \
                 which is a cooldown wearing a different name.",
                class.name(),
                m.name,
            );
        }
    }
}

#[test]
fn one_press_can_never_lock_more_than_one_move() {
    // The structural half of the same claim, and the one that would catch
    // somebody making the lockout global in a hurry. A press costs you *that*
    // ability and nothing else, so the worst case is always a kit with one
    // fewer option in it -- never a kit with nothing in it.
    use sim::state::SLOT_POKE;
    for class in ALL_CLASSES {
        let mut p = sim::state::Player::new(class);
        let out = [false; moves::MAX_SLOTS];
        // The Blood mage's heart is earned, not locked: earned here, so the
        // count is about the lockout alone.
        p.heart_meter = sim::tuning::heart_meter_full() as u16;
        // The Dual mage's majors vent a full bar (2026-11-06): full here,
        // for the same reason.
        if let sim::class::Mechanic::Meter { dark, light, .. } = &mut p.mechanic {
            *dark = sim::Fx::from_int(100);
            *light = sim::Fx::from_int(100);
        }
        p.repeat_lock[SLOT_POKE as usize] = 240;
        let available = (0..moves::table(class).len())
            .filter(|slot| p.can_throw(*slot as u8, &out))
            .count();
        assert_eq!(
            available,
            moves::table(class).len() - 1,
            "{}: locking the poke left {available} of {} moves available",
            class.name(),
            moves::table(class).len(),
        );
    }
}

// ---------------------------------------------------------------------------
// The Champion's chain
// ---------------------------------------------------------------------------
//
// Three hits deep on the ground, and every hit is a free choice of all three
// weapons -- one haft, three heads, chosen a hit at a time. The numbers move
// freely; what must not move is that a string **escalates**, that it stays
// connected long enough to finish, and that each weapon still reads as itself
// all the way through.

/// How far a knockback of `speed` actually carries somebody, in metres.
///
/// The speed is applied once and decays by `stun_decay` a frame, so what
/// they travel is `speed * dt * (1 + d + d^2 + ...)` -- a geometric series, and
/// nowhere near the speed itself. Worked out rather than measured because the
/// thing being pinned is the relationship, and a simulated hit would drag in
/// hitstun, the floor and whoever is standing where.
fn shoved(speed: Fx) -> f32 {
    let decay = t::stun_decay().to_f32_for_render();
    speed.to_f32_for_render() * sim::DT.to_f32_for_render() / (1.0 - decay).max(1e-3)
}

/// The Champion's ground chain, as a weapon at a time: opener, connector,
/// finisher.
fn chains() -> impl Iterator<Item = (&'static str, [Move; 3])> {
    use sim::Class;
    use sim::moves::champion as c;
    [
        ("sword", c::SWORD),
        ("hammer", c::HAMMER),
        ("spear", c::SPEAR),
    ]
    .into_iter()
    .map(|(name, weapon)| {
        (
            name,
            [0u8, 1, 2].map(|link| moves::get(Class::Champion, c::link(link, weapon))),
        )
    })
}

#[test]
fn a_string_escalates() {
    // Three hits that all hit the same is three presses, not a decision. Each
    // hit has to be worth more than the one before it, and the last one has to
    // be worth the whole string -- which is what makes being interrupted on the
    // second hit a real loss rather than a rounding error.
    for (weapon, links) in chains() {
        for pair in links.windows(2) {
            assert!(
                pair[1].damage > pair[0].damage,
                "the {weapon} chain goes {} ({}) then {} ({}), which is not an escalation",
                pair[0].name,
                pair[0].damage,
                pair[1].name,
                pair[1].damage
            );
        }
    }
}

#[test]
fn a_string_is_riskier_the_deeper_you_are_in_it() {
    // Risk scales with reward, stated for the chain rather than for the kit:
    // the finisher is the move you can be punished hardest for throwing, which
    // is what stops the third hit being free once the first two landed.
    for (weapon, links) in chains() {
        assert!(
            links[2].on_block() < links[0].on_block(),
            "the {weapon} finisher {} is {:+} on block and its opener {} is {:+}",
            links[2].name,
            links[2].on_block(),
            links[0].name,
            links[0].on_block()
        );
        assert!(
            links[2].whiff_cost() > links[0].whiff_cost(),
            "the {weapon} finisher {} commits you for no longer than its opener",
            links[2].name
        );
    }
}

#[test]
fn the_first_two_hits_leave_somebody_standing_where_the_third_can_reach_them() {
    // **The rule that makes a chain a chain.** A hit that shoves them out of
    // range of the next one has ended the string whether or not the game says
    // so, which is why the openers and connectors are the softest things the
    // class throws and the finishers carry the knockback.
    for (weapon, links) in chains() {
        for early in &links[..2] {
            assert!(
                early.knockback.raw() < links[2].knockback.raw(),
                "the {weapon} chain's {} knocks them further than its own finisher {} does",
                early.name,
                links[2].name
            );
            // And the shove has to be short enough in **metres** that they are
            // still inside the next hit's reach when it arrives. Knockback is a
            // speed that decays every frame, so the distance it actually
            // carries somebody is the sum of a geometric series -- which is the
            // number this rule is about, and it is nothing like the speed.
            let travel = shoved(early.knockback);
            assert!(
                travel < links[2].reach.to_f32_for_render(),
                "the {weapon} chain's {} carries them {travel:.2} m and the finisher {} \
                 only reaches {:.2} m",
                early.name,
                links[2].name,
                links[2].reach.to_f32_for_render()
            );
        }
    }
}

#[test]
fn a_heavy_hit_moves_somebody_a_distance_you_can_see() {
    // **Knockback is a positioning tool only if somebody can see it happen.**
    // Every hit worth a hundred or more, that neither lifts them nor holds on
    // to them, has to put a metre and a half of floor between the two of you --
    // about three body widths, which is the difference between "still in
    // reach" and "somewhere else". Before 2026-09-26 the biggest shove in the
    // Champion's kit was under a metre and a sword cut moved people fifteen
    // centimetres, which is why the complaint was that knockback could not be
    // seen at all.
    //
    // Measured as the distance, not the speed: see `Move::shove`.
    for (class, m) in every_move().filter(|(_, m)| {
        m.damage >= 100 && m.knockback.raw() > 0 && m.launch.raw() == 0 && m.grabs == 0
    }) {
        let travel = m.shove().to_f32_for_render();
        assert!(
            travel >= 1.5,
            "{class} {}: deals {} and moves them {travel:.2} m. A heavy hit that leaves \
             them standing where they were reads as a light one",
            m.name,
            m.damage
        );
    }
}

#[test]
fn the_heavier_the_weapon_the_longer_it_sticks() {
    // **Weight is the impact freeze, not the damage.** The three weapons are
    // told apart by how long a blow holds both bodies still when it lands, and
    // the order is the order of their mass: the hammer sticks, the spear
    // catches, the sword barely stops. Link by link, so a string of one weapon
    // feels like that weapon all the way through.
    //
    // And the sword is the fastest thing on every link, which is the other
    // half of the same sentence: what the sword gives up in weight it takes
    // back in time.
    let [sword, hammer, spear] = [0, 1, 2].map(|w| {
        chains()
            .nth(w)
            .map(|(_, links)| links)
            .expect("three weapons")
    });
    for link in 0..3 {
        let (s, h, p) = (&sword[link], &hammer[link], &spear[link]);
        assert!(
            h.hitstop > p.hitstop && p.hitstop > s.hitstop,
            "link {}: the hammer's {} freezes {}f, the spear's {} {}f and the sword's {} {}f \
             -- the heaviest weapon has to stick the longest",
            link + 1,
            h.name,
            h.hitstop,
            p.name,
            p.hitstop,
            s.name,
            s.hitstop
        );
        assert!(
            s.startup < h.startup && s.startup < p.startup,
            "link {}: the sword's {} is not the fastest thing on it",
            link + 1,
            s.name
        );
    }
    assert!(
        hammer[0].startup > spear[0].startup,
        "the hammer opens faster than the spear, so nothing about swinging it is heavy"
    );
}

#[test]
fn no_two_weapons_ever_put_out_the_same_volume() {
    // **The identity half, and the version of it that is actually a design
    // decision.** What the player reads off the screen is a shape, and the shape
    // has to name the weapon -- so the volumes one weapon uses across its chain
    // are its own, and no other weapon touches them. A player who has learnt
    // that the hammer owns the ground under it has learnt something true of
    // every hammer move there is.
    //
    // It used to say something stricter: that a weapon's three links were all
    // the *same* volume. That stopped being true on 2026-09-15 and for good
    // reasons in both directions -- the sword's cuts mirror each other, which is
    // the whole of why the string flows, and the spear's finisher spends its
    // length swept flat instead of thrust, which is the only thing a
    // three-metre pole can do that nothing else in the game can. Neither of
    // those blurs which weapon is out; a sword cut and a hammer swing reading
    // alike would. See `docs/design/feel-log.md`.
    use sim::moves::Shape;
    let sets: Vec<(&str, Vec<Shape>)> = chains()
        .map(|(weapon, links)| {
            let mut shapes: Vec<Shape> = links.iter().map(|m| m.shape).collect();
            shapes.dedup();
            (weapon, shapes)
        })
        .collect();
    for (i, (weapon, mine)) in sets.iter().enumerate() {
        for (other, theirs) in &sets[i + 1..] {
            for shape in mine {
                assert!(
                    !theirs.contains(shape),
                    "the {weapon} and the {other} both swing {shape:?}, so the \
                     volume on the screen does not say which weapon it was"
                );
            }
        }
        // And a weapon may not spend more than two of its three links on
        // different volumes: three would not be a weapon, it would be three.
        assert!(
            mine.len() <= 2,
            "the {weapon} chain is three different volumes: {mine:?}"
        );
    }
}

#[allow(clippy::assertions_on_constants)]
#[test]
fn a_cancel_is_always_a_saving_and_a_swap_is_always_the_better_one() {
    // The two knobs that decide the chain's rhythm, and the only relationship
    // between them that is a design decision rather than a taste: swapping
    // weapons flows faster than repeating one, because the weapon re-forms out
    // of the follow-through. Setting them equal turns the incentive off, which
    // is a decision somebody can make -- setting them the other way round is
    // the class arguing against its own fantasy.
    assert!(
        t::chain_cancel_swapped() < t::chain_cancel_repeated(),
        "repeating a weapon ({}%) flows no slower than swapping one ({}%)",
        t::chain_cancel_repeated(),
        t::chain_cancel_swapped()
    );
    assert!(
        t::chain_cancel_repeated() < 100,
        "a connected link pays its whole recovery, so the chain buys nothing at all"
    );
    assert!(t::chain_grace() > 0, "a chain dies the frame it is born");
}

#[test]
fn every_weapon_has_its_own_way_off_the_ground_and_they_are_three_decisions() {
    // The takeoff row. Three of them, one per weapon, and they have to differ
    // in what they are *for* rather than in how much: the sword's is the one
    // that hurts, the hammer's is the one that takes them with you, and the
    // spear's is the one that goes furthest.
    use sim::Class;
    use sim::moves::champion as c;
    let takeoffs =
        [c::RISING_CUT, c::UPPERCUT, c::POLE_DRIVE].map(|kind| moves::get(Class::Champion, kind));
    for m in &takeoffs {
        assert!(
            m.self_lift.raw() > 0,
            "{}: a takeoff that does not leave the ground",
            m.name
        );
    }
    let hardest = takeoffs.iter().max_by_key(|m| m.damage).unwrap();
    assert_eq!(
        hardest.name, "Rising cut",
        "the sword's takeoff is not the hardest-hitting of the three"
    );
    let highest = takeoffs.iter().max_by_key(|m| m.self_lift.raw()).unwrap();
    assert_eq!(
        highest.name, "Pole drive",
        "the spear's takeoff is not the highest of the three"
    );
    let holder = takeoffs.iter().max_by_key(|m| m.grabs).unwrap();
    assert_eq!(
        holder.name, "Uppercut",
        "the hammer's takeoff does not hold on to anybody"
    );
}

// ---------------------------------------------------------------------------
// The body
// ---------------------------------------------------------------------------

#[test]
fn every_class_has_a_move_that_carries_the_body() {
    // The roster-wide relationship the Blood mage's rebuild argued for: a
    // class's mechanic pays movement as well as damage and utility, and it
    // pays it out of the thing already on the field rather than out of a move
    // added to fill the slot. The Champion's step, the Reaver's dash to her
    // shadow, the Elementalist's Landfall, the Bulwark's leap to her shield
    // and the Blood mage's blink to a pool all pass; **the Dual mage does not
    // today**, and her row is marked pending rather than asserted -- the v2
    // rebuild in `docs/design/dual-mage-v2.md` is what answers it.
    //
    // Per class rather than one sweep, so that a class failing names itself.
    use sim::Class;
    use sim::state::Player;
    let walks_in = |frames: u16| t::move_speed().mul(Fx::ratio(frames as i32, 60));
    for class in ALL_CLASSES {
        match class {
            Class::Champion => assert!(
                moves::table(class).iter().any(|m| m.step.raw() > 0),
                "the Champion has no move that steps"
            ),
            Class::ShadowReaver => assert!(
                t::shadow_dash_speed().raw() > t::dodge_speed().raw(),
                "the Reaver's dash is no faster than a dodge"
            ),
            Class::Elementalist => assert!(
                t::landfall_dive().raw() > t::fall_cap().abs().raw(),
                "Landfall falls no faster than falling"
            ),
            Class::Bulwark => assert!(
                t::leap_speed().raw() > t::move_speed().raw(),
                "the leap to the shield is no faster than a walk"
            ),
            Class::BloodMage => {
                // **The zip** (2026-11-04; the blink to a pool before it):
                // the scythe's head cast into the floor, and right click
                // again hauls her to it. Measured against what a dodge
                // covers, over the zip's own frames.
                let fresh = || {
                    let mut w = sim::World::with_classes([Class::BloodMage, Class::Bulwark]);
                    w.players[1].pos =
                        w.players[0]
                            .pos
                            .add(sim::V3::new(Fx::from_int(-30), Fx::ZERO, Fx::ZERO));
                    w
                };
                let scythe = moves::blood::keys::SCYTHE;
                let step = |w: &mut sim::World, bits: u16, pitch: i16| {
                    w.advance([
                        sim::Input::looking_at(bits, 0, pitch),
                        sim::Input::default(),
                    ])
                };
                let mut bitten = None;
                for pitch in [-3000, -2500, -3500, -2000, -4000] {
                    let mut w = fresh();
                    for _ in 0..t::hold_from() as u32 + 2 {
                        step(&mut w, scythe, pitch);
                    }
                    for _ in 0..60 {
                        step(&mut w, 0, pitch);
                        let holds = w.effects.iter().flatten().find(|e| {
                            e.kind == sim::effects::EffectKind::ScytheHead && e.is_a_head_holding()
                        });
                        if let Some(head) = holds {
                            if head.home.sub(w.players[0].pos).flat_len().raw()
                                > Fx::from_int(8).raw()
                            {
                                bitten = Some(w);
                            }
                            break;
                        }
                    }
                    if bitten.is_some() {
                        break;
                    }
                }
                let mut w = bitten.expect("the head bit the floor eight metres out");
                let start = w.players[0].pos;
                // The zip is a tap of left since 2026-11-07, thrown as it
                // comes up.
                step(&mut w, sim::moves::blood::keys::HAND, 0);
                for _ in 0..t::dodge_frames() as u32 {
                    step(&mut w, 0, 0);
                }
                let crossed = w.players[0].pos.sub(start).flat_len();
                let dodge = sim::dual::dodge_travel(true);
                assert!(
                    crossed.raw() > dodge.raw()
                        && crossed.raw() > walks_in(t::dodge_frames()).raw(),
                    "the zip covered {} m, which a dodge ({} m) could have",
                    crossed.to_f32_for_render(),
                    dodge.to_f32_for_render()
                );
            }
            // Pending: the meter has no movement in it yet. See the Dual mage
            // thread, which owns this row.
            Class::DualMage => {
                let _ = Player::new(class);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The Reaver's cash-in -- `docs/design/shadow-reaver-v2.md`
// ---------------------------------------------------------------------------

/// Her biggest swing, cashed at a full tally: the largest hit she can land.
fn reaver_cash_at_the_cap() -> (&'static str, i32) {
    let kit = moves::table(sim::class::Class::ShadowReaver);
    let biggest = kit
        .iter()
        .filter(|m| m.aim() == sim::aim::Kind::Swing)
        .max_by_key(|m| m.damage)
        .expect("she has swings");
    let cashed = Fx::from_int(biggest.damage)
        .mul(sim::shadow::cash_multiple(t::mark_cap()))
        .to_int();
    (biggest.name, cashed)
}

#[test]
fn a_classs_largest_hit_is_gated_behind_something_the_opponent_could_see_coming() {
    // Pinned for the Reaver, whose largest hit is the cash-in and whose gate is
    // the marks drawn on the victim's own body. Whether the relationship holds
    // for the whole roster is open: the Champion's largest hit is Rush stab, a
    // nine-frame startup behind a charge, and what counts as "could see it
    // coming" for him is his thread's call, not this one's. See the feel log,
    // 2026-09-23.
    let (name, cashed) = reaver_cash_at_the_cap();
    let plain = moves::table(sim::class::Class::ShadowReaver)
        .iter()
        .map(|m| m.damage)
        .max()
        .unwrap();
    assert!(
        cashed > plain,
        "a full tally makes {name} worth {cashed}, no more than her plain best of {plain}"
    );
    // The gate: with nothing on the body, the cash-in is the plain swing. A
    // burst that paid out without marks would have nothing to be seen coming.
    assert_eq!(
        sim::shadow::cash_multiple(0),
        Fx::ONE,
        "a cash-in on an unmarked body is worth more than the swing"
    );
    // And the full tally takes more than one event to build: at least two
    // separate hits from the field, each of which draws a pip on the victim.
    assert!(
        t::mark_cap() >= 2,
        "a single shadow hit fills the tally, so there is nothing to watch climb"
    );
}

#[test]
fn a_full_cash_in_is_the_biggest_hit_in_the_game_and_still_not_a_round() {
    // The sibling of the preying test below it, for the Reaver's burst: at the
    // cap, with Executioner, it should be the largest single hit anybody can
    // land -- that is the assassin's strike -- and still not take a full bar
    // in one press, the most fragile bar on the roster included. A round that
    // ends on one connection is not a game built on reads.
    let (name, cashed) = reaver_cash_at_the_cap();
    for class in ALL_CLASSES {
        // One connection, not a field over its life: this is about the
        // single blow. The Dual mage's deepest cast is her listed damage times
        // the top of her depth curve, so that is what she is measured at.
        let most = if class == sim::class::Class::DualMage {
            t::depth_ceiling()
        } else {
            Fx::ONE
        };
        for m in moves::table(class).iter() {
            if class == sim::class::Class::ShadowReaver {
                continue;
            }
            let blow = Fx::from_int(m.damage).mul(most).to_int();
            assert!(
                cashed > blow,
                "{}'s {} ({blow}) out-hits a full cash-in with {name} ({cashed})",
                class.name(),
                m.name,
            );
        }
        assert!(
            cashed < t::health_of(class),
            "a full cash-in with {name} deals {cashed}, a {}'s whole bar of {}",
            class.name(),
            t::health_of(class)
        );
    }
}

/// **No knob may take a Veilstalker decloak under the floor**
/// (`veilstalker.md` §2, "the decloak is the tell, and it is a floor").
/// Every strike begins with a decloak of at least `DecloakFloor` frames --
/// three over a human reaction -- and the floor itself cannot be set under
/// eighteen in the Oven. A move faster than the floor is not a tuning
/// question; it is a different creature.
#[test]
fn no_decloak_knob_may_go_below_the_floor() {
    use sim::species::veilstalker::{self as vs, Knob, fight};
    let decl = Knob::DECLS[Knob::DecloakFloor as usize];
    assert!(
        decl.lo >= 18,
        "the floor's own knob can be set to {}",
        decl.lo
    );
    let floor = Knob::DecloakFloor.raw();
    assert!(floor >= 18, "the floor is {floor}");
    for kind in vs::STRIKES {
        assert!(
            fight::decloak(kind) >= floor,
            "{} decloaks for {} frames, under the floor of {floor}",
            vs::MOVES[kind as usize].name,
            fight::decloak(kind),
        );
    }
}

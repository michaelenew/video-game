//! **A bred animal that runs off an edge falls** (`Actor::fell`, `world::fall_from`,
//! the layout in `world::THROWN`): a body whose floor drops away under it by
//! more than a step it can climb (`tuning::step_up`) is thrown in its Air
//! phase at the speed it was going, lands, lies, rises and stands; and a land
//! body that lands in water deeper than it can stand in is swept out of the
//! fight: **beaten** if a fighter is by (`Pool::beaten`: the slain bit, as any
//! kill, but no carcass, the water has it), **gone** if nobody is
//! (`Pool::swept`: not slain, not credited, back when the fighters return).
//! A body goes over an edge only when something carries it: its own lunge, a
//! throw or a shove. One that walks is stopped as it always was.
//!
//! The ground here is a place of a few lines (`Ledge`): a flat box ten metres
//! across, and what is below it, and the pool is driven on its own with the
//! fighter a plain `Subject`, so what the fight does is the animal's alone.

#[path = "support/ledge.rs"]
mod ledge;

use ledge::{CHARGER, Fight, Landing, LedgeCase, RUSH, falling, m, run_ledge};
use sim::breed::world::{self, NONE, Pool, THROWN, Tumble, swept_bit};
use sim::fixed::Fx;

fn case(drop_m: i32, water_m: f32) -> LedgeCase {
    LedgeCase {
        drop_m,
        water_m,
        ..LedgeCase::lake()
    }
}

#[test]
fn the_sweep_costs_no_byte_and_every_kind_that_can_be_swept_has_its_own_bit() {
    use sim::breed::Medium;
    assert_eq!(
        std::mem::size_of::<Pool>(),
        world::LIVE * std::mem::size_of::<world::Live>() + 48
    );
    assert_eq!(THROWN, 4);
    // A land body that is not a swarm can be swept. In one place, each its own.
    for places in [0..world::KINDS, world::KINDS..world::ALL] {
        let mut taken = [None; 32];
        for kind in places {
            let g = world::genome_of(kind);
            let swims = sim::breed::plan::assess(g).caps.swims;
            if swims || g.form.medium != Medium::Land || g.mind.swarm.count > 0 {
                continue;
            }
            let bit = swept_bit(kind).trailing_zeros() as usize;
            assert_eq!(
                taken[bit], None,
                "kinds {kind} and {:?} share a bit",
                taken[bit]
            );
            taken[bit] = Some(kind);
        }
    }
}

#[test]
fn a_charge_dodged_at_the_lip_goes_over_falls_and_is_swept_out_of_the_fight() {
    let mut f = Fight::new(&LedgeCase::lake());
    assert!(f.until(900, falling), "it never went over the edge");
    let start = f.live().unwrap();
    assert_eq!(start.tumble(), Some(Tumble::Air(0)));
    assert_eq!(start.health as i32, world::health_of(CHARGER));
    // It goes over from the height it was standing at, at its run.
    assert_eq!(start.pos().y, m(15), "it was put down a floor first");
    assert!(start.roll != [0, 0], "no speed carried over");

    // Aloft for many frames, falling smoothly: no step of more than a
    // fraction of a metre and never up.
    let mut y = start.pos().y;
    let mut air = 0;
    let mut most = Fx::ZERO;
    loop {
        f.step();
        let Some(l) = f.live() else { break };
        assert_eq!(l.act, THROWN);
        assert!(
            matches!(l.tumble(), Some(Tumble::Air(_))),
            "{:?}",
            l.tumble()
        );
        let dy = y.sub(l.pos().y);
        assert!(dy >= Fx::ZERO, "it rose");
        most = most.max(dy);
        assert!(dy < Fx::ratio(1, 2), "a teleport of {dy:?} m");
        y = l.pos().y;
        air += 1;
        assert!(air < 300, "it never landed");
    }
    assert!(air >= 20, "{air} frames aloft over fifteen metres");
    assert!(most > Fx::ratio(1, 10));
    // The fighter sent it over: it is beaten, as by any kill, and the water
    // has the carcass.
    assert!(f.live().is_none());
    assert!(f.pool.live.iter().all(|l| l.kind == NONE));
    assert!(f.pool.is_slain(CHARGER));
    assert_eq!(f.pool.slain, 1u64 << CHARGER);
    assert!(f.pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    assert_eq!(f.pool.swept, 0, "a beaten animal is not merely swept");
    // It does not come back, by the fighter's home or after they leave and
    // return: a kill is a kill until the pool is forgotten.
    assert!(!f.until(600, |f| f.live().is_some()), "it woke again");
    f.gone = true;
    f.step();
    f.gone = false;
    f.aside = false;
    assert!(!f.until(60, |f| f.live().is_some()), "a beaten one woke");
    assert!(f.pool.is_slain(CHARGER));
}

#[test]
fn one_that_goes_over_with_nobody_by_is_gone_without_credit_and_is_back_with_the_fighters() {
    let mut f = Fight::new(&LedgeCase::lake());
    assert!(f.until(900, falling));
    // The fighter leaves the whole place as it falls.
    f.gone = true;
    assert!(f.until(300, |f| f.live().is_none()));
    assert!(!f.pool.is_slain(CHARGER));
    assert_eq!(f.pool.slain, 0);
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    assert!(f.pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    // Gone from the pool the frame nobody is near: it is put back, and is at
    // home again when the fighter returns.
    f.step();
    assert_eq!(f.pool.swept, 0, "still swept with nobody near");
    f.gone = false;
    f.aside = false;
    assert!(f.until(5, |f| f.live().is_some()), "it never woke again");
    assert!(f.live().unwrap().alive());
    assert!(!f.pool.is_slain(CHARGER));
}

#[test]
fn a_body_that_only_walks_stops_at_the_lip_over_deep_water_and_is_never_carried_off() {
    use sim::breed::actor::{Act, Actor};
    let case = LedgeCase::lake();
    let place = ledge::Ledge::of(&case);
    let top = place.top;
    for facing in [Fx::ZERO, Fx::ratio(1, 2)] {
        let mut a = Actor::new(
            world::genome_of(CHARGER),
            sim::V3::new(m(3), top, Fx::ZERO),
            facing,
        );
        a.may_fall = true;
        let gait = a.gait_for(Fx::ONE);
        a.act = Act::Go {
            gait,
            phase: Fx::ZERO,
            turn: Fx::ZERO,
        };
        for _ in 0..600 {
            a.step_in(&place);
            assert!(a.fell.is_none(), "walking fell");
            assert!(!a.lunging());
            assert!(
                a.at.x >= Fx::ZERO && a.at.x <= place.length,
                "walked off: {:?}",
                a.at
            );
            assert_eq!(a.at.y, top, "it went down a drop");
            if !matches!(a.act, Act::Go { .. }) {
                a.act = Act::Go {
                    gait,
                    phase: Fx::ZERO,
                    turn: Fx::ZERO,
                };
            }
        }
    }
}

#[test]
fn a_charge_over_a_drop_onto_dry_ground_lands_lies_and_stands() {
    let mut f = Fight::new(&case(15, 0.0));
    assert!(f.until(900, falling));
    let health = f.live().unwrap().health;
    let (mut air, mut floor, mut rise) = (0, 0, 0);
    while f.until(1, |_| true) {
        let l = f.live().expect("it left the pool on dry ground");
        assert_eq!(l.health, health, "the fall cost health");
        match l.tumble() {
            Some(Tumble::Air(_)) => air += 1,
            Some(Tumble::Floor(_)) => {
                assert_eq!(rise, 0);
                floor += 1;
                assert_eq!(l.pos().y, Fx::ZERO, "it lies on the ground below");
            }
            Some(Tumble::Rise(_)) => rise += 1,
            None => break,
        }
        assert!(air + floor + rise < 900);
    }
    assert!(air >= 20 && floor > 0 && rise > 0, "{air} {floor} {rise}");
    let l = f.live().unwrap();
    assert!(l.alive() && l.act != THROWN);
    assert_eq!(l.pos().y, Fx::ZERO);
    assert_eq!(f.pool.swept, 0);
}

#[test]
fn shallow_water_is_landed_in_and_got_up_from() {
    let mut f = Fight::new(&case(12, 0.3));
    assert!(f.until(900, falling));
    assert!(f.until(900, |f| f.live().is_some_and(|l| l.act != THROWN)));
    assert!(f.live().unwrap().alive());
    assert_eq!(f.pool.swept, 0, "swept from water it could stand in");
}

#[test]
fn the_same_charge_on_flat_ground_or_over_a_small_step_does_not_fall() {
    // Flat, and over a step of half a metre, and of a step's whole height.
    for top in [Fx::ZERO, Fx::ratio(1, 2), sim::tuning::step_up()] {
        let mut f = Fight::new(&case(0, 0.0));
        f.place.top = top;
        let mut rushed = false;
        for _ in 0..900 {
            f.step();
            if let Some(l) = f.live() {
                assert_ne!(l.act, THROWN, "fell over a drop of {top:?} m");
                rushed |= l.act == 3 && l.index == RUSH;
            }
        }
        assert!(rushed, "it never charged, top {top:?}");
        assert_eq!(f.pool.swept, 0);
    }
}

#[test]
fn a_fall_is_the_same_after_a_rollback_and_so_is_its_sweeping() {
    let mut f = Fight::new(&LedgeCase::lake());
    assert!(f.until(900, falling));
    for _ in 0..10 {
        f.step();
    }
    assert!(falling(&f), "mid-air");
    // A snapshot, and the frames after it, twice over.
    let (pool, now, aside, gone) = (f.pool, f.now, f.aside, f.gone);
    let mut first = Vec::new();
    for _ in 0..200 {
        f.step();
        first.push(f.hash());
    }
    f.pool = pool;
    f.now = now;
    f.aside = aside;
    f.gone = gone;
    assert!(falling(&f));
    let mut second = Vec::new();
    for _ in 0..200 {
        f.step();
        second.push(f.hash());
    }
    assert_eq!(first, second);
    // It was beaten in them, and the kill moves the hash.
    assert_eq!(f.pool.slain, 1u64 << CHARGER);
    assert_eq!(f.pool.swept, 0);
    assert!(first.windows(2).any(|w| w[0] != w[1]));
}

#[test]
fn run_ledge_gives_the_right_outcome_for_a_few_lookouts() {
    let step = sim::tuning::step_up();
    for kind in [23, 20] {
        // A kind's swept depth: over its head, at most the swim depth.
        let draught = {
            let a = sim::breed::actor::Actor::new(world::genome_of(kind), sim::V3::ZERO, Fx::ZERO);
            world::swept_depth(a.height())
        };
        for box_m in [6, 14] {
            for drop_m in [0, 2, 3, 15, 24] {
                for water_m in [0.0f32, 1.5, 3.0] {
                    let c = LedgeCase {
                        box_m,
                        drop_m,
                        water_m,
                        kind,
                        ..LedgeCase::lake()
                    };
                    let o = run_ledge(&c);
                    let why = format!("{c:?} -> {o:?}");
                    if kind != CHARGER {
                        // Kind 20 never rushes from where it is woken here (it
                        // stays idle), so it never goes over: a kind falls
                        // only by what it does.
                        assert!(!o.charged && !o.fell, "{why}");
                        continue;
                    }
                    assert!(o.charged, "never charged: {why}");
                    assert!(!o.rose && o.max_step_m < 0.5, "{why}");
                    if c.top() <= step {
                        assert!(!o.fell && !o.record_freed && !o.swept_bit_set, "{why}");
                        continue;
                    }
                    assert!(o.fell, "{why}");
                    if c.top() >= m(6) {
                        assert!(o.frames_in_air >= 5 && o.max_step_m > 0.05, "{why}");
                    }
                    let deep = water_m > 0.0 && Fx::ratio((water_m * 100.0) as i32, 100) >= draught;
                    if deep {
                        assert_eq!(o.landed, Landing::Swept, "{why}");
                        // A fighter is by: beaten, and stays beaten.
                        assert!(o.record_freed && o.beaten && !o.swept_bit_set, "{why}");
                        assert!(!o.woke_again_after_return, "{why}");
                        // Nobody by: gone, and back with the fighters.
                        let u = run_ledge(&LedgeCase {
                            watched: false,
                            ..c
                        });
                        assert!(u.record_freed && u.swept_bit_set && !u.beaten, "{u:?}");
                        assert!(u.woke_again_after_return, "{u:?}");
                        continue;
                    } else {
                        let want = if water_m > 0.0 {
                            Landing::Shallow
                        } else {
                            Landing::Dry
                        };
                        assert_eq!(o.landed, want, "{why}");
                        assert!(!o.record_freed && !o.swept_bit_set && !o.beaten, "{why}");
                    }
                    assert!(o.woke_again_after_return, "{why}");
                }
            }
        }
    }
}

/// A land kind, not a swimmer or a swarm, that the Champion's hammer throws.
fn thrown_kind() -> usize {
    use sim::breed::Medium;
    let hammer = sim::moves::get(sim::Class::Champion, sim::moves::champion::HAMMER_GROUND);
    (0..world::KINDS)
        .find(|&kind| {
            let g = world::genome_of(kind);
            if g.form.medium != Medium::Land
                || g.mind.swarm.count > 0
                || sim::breed::plan::assess(g).caps.swims
            {
                return false;
            }
            let mut pool = Pool::NONE;
            pool.on = true;
            let mut l = world::Live::EMPTY;
            l.kind = kind as u8;
            l.health = 1;
            pool.live[0] = l;
            pool.throw(
                0,
                sim::V3::new(m(1), Fx::ZERO, Fx::ZERO),
                hammer.knockback,
                hammer.launch,
                hammer.hitstun,
            )
        })
        .expect("no land kind is thrown")
}

/// A small kind thrown by a blow toward the lip of the ledge (from the
/// east, so away from the fighter's side and west over the edge): the pool
/// stepped with `fighters` by it, or nobody.
fn thrown_over(fighters: &[sim::breed::senses::Subject], water_m: f32) -> Pool {
    let kind = thrown_kind();
    use sim::breed::world::Live;
    let case = LedgeCase {
        drop_m: 12,
        water_m,
        ..LedgeCase::lake()
    };
    let place = ledge::Ledge::of(&case);
    let mut pool = Pool::NONE;
    pool.on = true;
    let mut l = Live::EMPTY;
    l.kind = kind as u8;
    l.health = 1;
    l.x = m(1).raw();
    l.y = place.top.raw();
    pool.live[0] = l;
    let hammer = sim::moves::get(sim::Class::Champion, sim::moves::champion::HAMMER_GROUND);
    let from = sim::V3::new(m(3), place.top, Fx::ZERO);
    assert!(pool.throw(0, from, hammer.knockback, hammer.launch, hammer.hitstun));
    let seen = |_: sim::V3, _: Fx| false;
    let pull = sim::irons::CartPull::default();
    for now in 0..900 {
        pool.step(now, fighters, &place, sim::V3::ZERO, 0..0, &seen, &pull);
        if pool.live[0].act != THROWN {
            break;
        }
    }
    pool
}

#[test]
fn a_thrown_animal_is_carried_over_the_lip_and_beaten_in_deep_water_or_gets_up_in_shallow() {
    use sim::breed::senses::Subject;
    let by = [Subject::standing(
        sim::V3::new(m(3), ledge::Ledge::of(&LedgeCase::lake()).top, Fx::ZERO),
        sim::V3::ZERO,
    )];
    // Deep: beaten with a fighter by (no carcass), gone without credit with none.
    let pool = thrown_over(&by, 3.0);
    assert!(
        pool.is_slain(thrown_kind()) && pool.swept == 0,
        "{:?} {:?}",
        pool.slain,
        pool.swept
    );
    assert!(pool.live.iter().all(|l| l.kind == NONE));
    assert!(pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    let pool = thrown_over(&[], 3.0);
    assert!(!pool.is_slain(thrown_kind()) && pool.swept == swept_bit(thrown_kind()));
    assert!(pool.live.iter().all(|l| l.kind == NONE));
    // Shallow: it landed, lay and stood up alive.
    let pool = thrown_over(&by, 0.2);
    assert_eq!((pool.slain, pool.swept), (0, 0));
    let l = pool.live[0];
    assert!(l.alive() && l.act != THROWN, "{l:?}");
}

#[test]
fn an_unseen_sweep_does_not_strand_the_fight_it_wakes_afresh_within_its_return() {
    let mut f = Fight::new(&LedgeCase::lake());
    assert!(f.until(900, falling));
    f.gone = true;
    assert!(f.until(300, |f| f.live().is_none()));
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    // The fighter is back at once, by its home: it is still gone, but only
    // for the return's length.
    f.gone = false;
    f.aside = false;
    let most = sim::tuning::bred_swept_return();
    assert!(most >= 60);
    assert!(f.until(most + 5, |f| f.live().is_some()), "stranded");
    assert_eq!(f.pool.swept, 0);
    assert!(!f.pool.is_slain(CHARGER));
}

#[test]
fn only_water_over_its_head_sweeps_a_land_body_and_shallower_it_lands_and_wades_back() {
    let tall = world::swept_depth(Fx::ratio(217, 100));
    assert_eq!(tall, sim::tuning::water_swim_from());
    assert_eq!(world::swept_depth(Fx::ratio(3, 5)), Fx::ratio(3, 5));
    // The charger into 0.55 m of water (the far shore): lands, lies, rises.
    let o = run_ledge(&LedgeCase {
        drop_m: 2,
        water_m: 0.55,
        ..LedgeCase::lake()
    });
    assert!(
        o.fell && o.landed == Landing::Shallow && !o.record_freed,
        "{o:?}"
    );
}

// ---------------------------------------------------------------------------
// A lunge that hit somebody stops at the lip (coordinator's ruling,
// 2027-01-02): the dodge decides the fall.

fn standing(case: LedgeCase) -> LedgeCase {
    LedgeCase {
        dodge: false,
        ..case
    }
}

/// Step a fight on, and record the animal's posed root each frame it is in its Rush.
fn stand_and_take_it(f: &mut Fight, frames: i32) -> Vec<(Fx, Fx, u8, i16)> {
    let mut seen = Vec::new();
    for _ in 0..frames {
        f.step();
        if let Some(l) = f.live() {
            let root = world::root_of(&l, f.now, f.origin);
            seen.push((root.x, root.y, l.act, l.act_a));
            assert_ne!(l.act, THROWN, "it went over after it hit");
        }
    }
    seen
}

#[test]
fn a_fighter_who_stands_and_takes_the_rush_stops_it_at_the_lip() {
    let c = standing(LedgeCase::lake());
    let mut f = Fight::new(&c);
    let lip = f.place.length;
    let top = f.place.top;
    let seen = stand_and_take_it(&mut f, 700);
    assert!(f.hurt, "the fighter was never hit");
    // Its body is never past the lip, never lower than the top, and it does
    // stop near it.
    let mut most = Fx::ZERO;
    for (x, y, ..) in &seen {
        assert!(*x <= lip, "the body went past the lip: {x:?}");
        assert_eq!(*y, top, "the body dropped");
        most = most.max(*x);
    }
    assert!(
        most > lip.sub(Fx::from_int(2)),
        "it stopped well short: {most:?}"
    );
    // Not beaten, not swept, and there.
    assert!(f.live().is_some_and(|l| l.alive()));
    assert_eq!(f.pool.slain, 0);
    assert_eq!(f.pool.swept, 0);
    // It went into its recovery there: its root holds still for several
    // frames while it is in its move.
    let holds = seen
        .windows(2)
        .filter(|w| {
            w[0].2 == 3 && w[1].2 == 3 && w[0].0 == w[1].0 && w[0].0 > lip.sub(Fx::from_int(2))
        })
        .count();
    assert!(holds >= 5, "{holds} frames held at the lip");
}

#[test]
fn a_fighter_who_dodges_still_sends_it_over_and_it_is_beaten() {
    let mut f = Fight::new(&LedgeCase::lake());
    assert!(f.until(900, falling));
    assert!(!f.hurt);
    assert!(f.until(300, |f| f.live().is_none()));
    assert!(f.pool.is_slain(CHARGER));
}

#[test]
fn a_connected_lunge_on_flat_ground_is_not_cut() {
    // Nothing below the top: the same fight, flat. The Rush runs its length.
    let c = standing(LedgeCase {
        box_m: 40,
        drop_m: 0,
        water_m: 0.0,
        ..LedgeCase::lake()
    });
    let mut f = Fight::new(&c);
    let seen = stand_and_take_it(&mut f, 700);
    assert!(f.hurt);
    let far = seen.iter().map(|s| s.0).fold(Fx::ZERO, Fx::max);
    assert!(far > m(10), "the Rush was cut on flat ground: {far:?}");
    // It never left the floor (and nothing was written to stop it).
    assert!(seen.iter().all(|s| s.1 == Fx::ZERO));
}

#[test]
fn a_stop_at_the_lip_is_the_same_after_a_rollback() {
    let mut f = Fight::new(&standing(LedgeCase::lake()));
    let lip = f.place.length;
    // Up to the lunge at the lip, held still in its recovery.
    assert!(f.until(900, |f| {
        f.hurt
            && f.live().is_some_and(|l| {
                l.act == 3 && l.dist < 0 && world::root_of(&l, f.now, f.origin).x > lip.sub(m(2))
            })
    }));
    let (pool, now, aside, gone, hurt) = (f.pool, f.now, f.aside, f.gone, f.hurt);
    let mut first = Vec::new();
    for _ in 0..200 {
        f.step();
        first.push(f.hash());
    }
    f.pool = pool;
    f.now = now;
    f.aside = aside;
    f.gone = gone;
    f.hurt = hurt;
    let mut second = Vec::new();
    for _ in 0..200 {
        f.step();
        second.push(f.hash());
    }
    assert_eq!(first, second);
}

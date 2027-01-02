//! **A bred animal that runs off an edge falls** (`Actor::fell`, `world::fall_from`,
//! the layout in `world::THROWN`): a body whose floor drops away under it by
//! more than a step it can climb (`tuning::step_up`) is thrown in its Air
//! phase at the speed it was going, lands, lies, rises and stands; and a land
//! body that lands in water deeper than it can stand in is swept out of the
//! fight (`Pool::swept`) and **beaten** (the coordinator, 2027-01-02: an animal
//! the fighter sends over an edge counts as beaten, kill credited, carcass lost:
//! `Pool::slain`, no carcass).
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
    // Gone: not in the pool, beaten (slain, credited), no carcass.
    assert!(f.live().is_none());
    assert!(f.pool.live.iter().all(|l| l.kind == NONE));
    assert!(f.pool.is_slain(CHARGER));
    assert_eq!(f.pool.slain, 1u64 << CHARGER);
    assert!(f.pool.carcasses.iter().all(|c| *c == world::Carcass::NONE));
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    // It does not come back while the fighter stays by its home.
    assert!(!f.until(600, |f| f.live().is_some()), "it woke again");
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    // The fighter leaves the whole place and comes back: it stays beaten.
    f.gone = true;
    f.step();
    assert_eq!(f.pool.swept, 0, "still swept with nobody near");
    f.gone = false;
    f.aside = false;
    assert!(!f.until(60, |f| f.live().is_some()), "a beaten animal woke");
    assert!(f.pool.is_slain(CHARGER));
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
    // It was swept in them, and the sweeping moves the hash.
    assert_eq!(f.pool.swept, swept_bit(CHARGER));
    assert!(first.windows(2).any(|w| w[0] != w[1]));
}

#[test]
fn run_ledge_gives_the_right_outcome_for_a_few_lookouts() {
    let step = sim::tuning::step_up();
    for kind in [23, 20] {
        // A kind's draught: all of its height, up to the wading knee.
        let draught = {
            let a = sim::breed::actor::Actor::new(world::genome_of(kind), sim::V3::ZERO, Fx::ZERO);
            sim::water::draught(a.height())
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
                        assert!(o.record_freed && o.swept_bit_set, "{why}");
                    } else {
                        let want = if water_m > 0.0 {
                            Landing::Shallow
                        } else {
                            Landing::Dry
                        };
                        assert_eq!(o.landed, want, "{why}");
                        assert!(!o.record_freed && !o.swept_bit_set, "{why}");
                    }
                    // Swept is beaten: it does not come back. Landed, it stood.
                    assert_eq!(o.woke_again_after_return, !deep, "{why}");
                }
            }
        }
    }
}

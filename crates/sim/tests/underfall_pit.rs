//! Both passes under the bank come from the simulation's ordinary Recruit
//! wake. Exercise the plate clock alone, then stand on the second pass.
use sim::heave::{self, Heave, PIT_LINE};
use sim::{Class, Fx, Input, V3, World, arena::ArenaId, input::Travel};

fn wake() -> World {
    let mut w = World::versus_in([Class::Champion; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::NOVICE)]);
    w.advance([Input::default()]);
    assert_eq!(w.heave.line, PIT_LINE);
    w
}

#[test]
fn passing_swell_then_split_and_last_earth() {
    let mut h = wake().heave;
    let sample = heave::along(PIT_LINE, Fx::from_int(42)).0;
    let lift = |h: &Heave, f| h.lift(f, sample.x, sample.z).to_f32_for_render();
    let mut warnings = 0;
    let mut first = 0f32;
    let mut second = 0f32;
    let mut show = 0;
    for f in 3..=390 * 60 {
        let before = h.pit_rumble();
        h.advance(f, None);
        if before == Fx::ZERO && h.pit_rumble() > Fx::ZERO {
            warnings += 1;
        }
        if f < 119 * 60 {
            assert_eq!(lift(&h, f), 0.);
        }
        if f < 150 * 60 {
            first = first.max(lift(&h, f));
        }
        if (150 * 60..360 * 60).contains(&f) {
            assert_eq!(lift(&h, f), 0.);
        }
        if f >= 360 * 60 {
            second = second.max(lift(&h, f));
        }
        if h.pit_back(Fx::from_int(42)) > Fx::ratio(1, 2) {
            show += 1;
        }
    }
    let left = lift(&h, 390 * 60);
    println!(
        "peak swell {first:.2} m, peak ridge {second:.2} m, back visible {show} frames, settled {left:.2} m"
    );
    assert_eq!(warnings, 2);
    assert!(first > 0.5 && second > first * 2. && left > 0.4);
    assert!(show > 120);
    assert_eq!(h.pit_rumble(), Fx::ZERO);
    for i in 0..=heave::length(PIT_LINE).raw() / 65536 {
        assert_eq!(h.pit_back(Fx::from_int(i)), Fx::ZERO);
    }
    assert_eq!(left, lift(&h, 900 * 60));
}

#[test]
fn a_rider_travels_with_the_plate_and_the_restart_stays_in_the_pit() {
    let mut w = wake();
    // Skip only the quiet wait, using the same clock. The rider and all
    // of the creatures advance under their own laws from here.
    for f in 3..=359 * 60 {
        w.heave.advance(f, None);
    }
    w.frame = 359 * 60;
    let sample = heave::along(PIT_LINE, Fx::from_int(42)).0;
    let mut feet = V3::new(sample.x, Fx::from_int(20), sample.z).sub(w.map_origin());
    feet.y = w.terrain().ground_under(feet);
    w.players[0].pos = feet;
    w.players[0].vel = V3::ZERO;
    w.players[0].grounded = true;
    let mut peak = 0f32;
    let mut flew = false;
    for _ in 0..840 {
        w.advance([Input::looking_at(0, 16384, 0)]);
        let p = w.players[0];
        let lift = p.pos.y.sub(feet.y).to_f32_for_render();
        if lift > 1. && !p.grounded {
            flew = true;
        }
        peak = peak.max(lift);
        assert!(p.health > 0 && p.pos.sub(feet).flat_len() < Fx::from_int(24));
    }
    println!("rider reached {peak:.2} m above their initial footing, launched {flew}");
    assert!(peak > 1.);
    w.advance([Input::default().travelling(Travel::RESTART)]);
    assert_eq!(w.arena, ArenaId::UNDERFALL);
    assert_ne!(w.heave.line, heave::RANGE_LINE);
}

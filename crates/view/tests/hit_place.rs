//! Where a blow meets a big body (`view::hits::place`): low for what stands
//! on the ground under it, and within reach for a swing.

use sim::effects::{Effect, EffectKind};
use sim::species::SpeciesId;
use sim::{Class, Fx, V3, World};
use view::hits::{By, place};

/// A Ridgeback in front of player one, who stands two metres from its middle.
fn beside_a_ridgeback() -> World {
    let mut w = World::hunt_of([Class::Champion; 2], SpeciesId::RIDGEBACK);
    let at = w.monsters[0].as_ref().unwrap().pos;
    let p = &mut w.players[0];
    p.pos = V3::new(at.x.sub(Fx::from_int(2)), at.y, at.z);
    p.facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    p.grounded = true;
    w
}

#[test]
fn a_ground_effect_under_a_tall_body_meets_it_below_its_middle() {
    let mut w = beside_a_ridgeback();
    let under = w.monsters[0].as_ref().unwrap().pos;
    w.effects[0] = Some(Effect::cast(
        EffectKind::FirePillar,
        0,
        Class::Elementalist,
        0,
        under,
        V3::ZERO,
        Fx::ONE,
    ));
    let by = By {
        seat: 0,
        kind: 0,
        effect: Some(0),
    };
    let p = place(&w, 0, Some(by)).unwrap();
    let fire = w.effects[0].take();
    let crown = place(&w, 0, None).unwrap().at[1];
    w.effects[0] = fire;
    let feet = under.y.to_f32_for_render();
    assert!(p.ground, "{p:?}");
    assert!(p.at[1] - feet < (crown - feet) * 0.5, "{p:?} under {crown}");
    assert!(p.dir[1] > 0.5, "it goes up: {p:?}");
}

#[test]
fn a_standing_swing_meets_it_no_higher_than_half_a_metre_over_the_head() {
    let w = beside_a_ridgeback();
    let by = By {
        seat: 0,
        kind: 0,
        effect: None,
    };
    let p = place(&w, 0, Some(by)).unwrap();
    let feet = w.players[0].pos.y.to_f32_for_render();
    assert!(!p.ground, "{p:?}");
    assert!((0.4..=2.3).contains(&(p.at[1] - feet)), "{p:?}");
}

#[test]
fn a_tick_nobody_is_named_for_is_met_over_the_fire_under_it() {
    let mut w = beside_a_ridgeback();
    let under = w.monsters[0].as_ref().unwrap().pos;
    w.effects[0] = Some(Effect::cast(
        EffectKind::FirePillar,
        0,
        Class::Elementalist,
        0,
        under,
        V3::ZERO,
        Fx::ONE,
    ));
    assert!(place(&w, 0, None).unwrap().ground);
}

#[test]
fn a_fire_named_for_the_arm_that_cast_it_is_still_met_over_the_fire() {
    let mut w = beside_a_ridgeback();
    let under = w.monsters[0].as_ref().unwrap().pos;
    w.effects[0] = Some(Effect::cast(
        EffectKind::FirePillar,
        0,
        Class::Elementalist,
        2,
        under,
        V3::ZERO,
        Fx::ONE,
    ));
    let by = By {
        seat: 0,
        kind: 2,
        effect: None,
    };
    assert!(place(&w, 0, Some(by)).unwrap().ground);
}

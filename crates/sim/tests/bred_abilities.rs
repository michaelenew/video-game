//! **Every ability reaches the dozen** (`sim::breed::world`): the shoulder, a
//! thrall's bite, the Dual mage's storm and chain, the Reaver's shadow --
//! its blades, its copy, its way home -- and the Bulwark's thrown shield.
//! Each walked only `World::monsters` and missed a bred creature until
//! round five; each now goes through the one door (`Pool::hurt`) by the
//! volumes a blow is tested against (`breed::world::balls`).
//!
//! A creature is held still for each (`stun` kept up), so what is measured is
//! the ability and not a fight.

use sim::aim;
use sim::breed::world;
use sim::class::{Class, Ghost, Mechanic, Met, Shield};
use sim::effects::{Effect, EffectKind};
use sim::fixed::Fx;
use sim::{Input, V3, World};

/// A huge hunter of the Underfall's floor (row 14 of the magic round's table:
/// huge/hunt/charge, sees in the dark, a frill; it was row 20 before the
/// rebake and a body of the same size). The abilities are tried against a
/// large body whose middle is where a fighter at its feet can reach it.
const HUNTER: usize = 14;

/// The kind these fight is the huge body the comment above says it is.
#[test]
fn the_hunter_is_the_body_these_tests_say() {
    let g = &sim::breed::bred::TABLE[HUNTER].genome;
    assert!(g.mind.hunts());
    assert_eq!(
        sim::breed::habitat::Band::of(g),
        sim::breed::habitat::Band::Huge
    );
    assert_eq!(g.organ.primary(), sim::breed::School::None);
}

fn rig(class: Class, kind: usize) -> World {
    let mut w = World::bred_hunt([class; 2], kind, 12);
    // The den can move when the basin changes. Hold from wake-up, not
    // only from the first button. A charge during setup used to put the
    // fighter in hitstun just as the one-frame input arrived.
    for _ in 0..90 {
        step(&mut w, kind, 0, 0);
    }
    let slot = w.bred.slot_of(kind).expect("the test animal woke up");
    assert!(w.bred.live[slot].alive());
    let p = &w.players[0];
    assert_eq!(p.health, p.full_health(), "the animal struck during setup");
    assert_eq!(
        p.action,
        sim::state::Action::Free,
        "the first press must be possible"
    );
    w.players[1].health = 0;
    w
}

fn mid(w: &World, kind: usize) -> V3 {
    let slot = w.bred.slot_of(kind).expect("live");
    let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
    let n = world::balls(
        &w.bred.live[slot],
        w.frame as i32,
        w.map_origin(),
        &mut balls,
    );
    assert!(n > 0);
    balls[0].0
}

fn hp(w: &World, kind: usize) -> i32 {
    let s = w
        .bred
        .slot_of(kind)
        .expect("it has gone to rest: nothing is being measured");
    w.bred.live[s].health as i32
}

/// Hold the creature where it is.
fn hold(w: &mut World, kind: usize) {
    if let Some(s) = w.bred.slot_of(kind) {
        w.bred.live[s].stun = 200;
        w.bred.live[s].grace = 200;
    }
}

/// Stand fighter one `gap` metres west of the creature's middle, facing east,
/// on the floor.
fn stand(w: &mut World, kind: usize, gap: i32) -> V3 {
    let m = mid(w, kind);
    let t = w.terrain();
    let x = m.x.sub(Fx::from_int(gap));
    // The floor under the creature's own middle: from the sky it is the bowl's grass.
    let y = t.floor_below(V3::new(x, m.y, m.z));
    w.players[0].pos = V3::new(x, y, m.z);
    w.players[0].vel = V3::ZERO;
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    m
}

fn pitch_onto(w: &World, at: V3) -> i16 {
    aim::look_onto_closely(
        w.players[0].pos,
        0,
        w.players[0].aloft,
        w.players[0].clear,
        at,
    )
}

fn step(w: &mut World, kind: usize, bits: u16, pitch: i16) {
    hold(w, kind);
    w.advance([Input::looking_at(bits, 0, pitch), Input::default()]);
}

fn no_one_else(w: &mut World) {
    w.players[1].pos = V3::new(Fx::from_int(-300), Fx::ZERO, Fx::from_int(-300));
}

#[test]
fn the_champions_shoulder_hurts_a_bred_creature() {
    for kind in [HUNTER] {
        let mut w = rig(Class::Champion, kind);
        no_one_else(&mut w);
        let m = stand(&mut w, kind, 7);
        let before = hp(&w, kind);
        let pitch = pitch_onto(&w, m);
        let mut hurt = false;
        for f in 0..50 {
            step(
                &mut w,
                kind,
                if f < 40 {
                    Input::W | Input::MECHANIC
                } else {
                    0
                },
                pitch,
            );
            hurt |= hp(&w, kind) < before;
        }
        assert!(hurt, "kind {kind}: a Rush into it did nothing ({before})");
    }
}

#[test]
fn a_thralls_bite_hurts_a_bred_creature() {
    let mut w = rig(Class::BloodMage, HUNTER);
    no_one_else(&mut w);
    let m = stand(&mut w, HUNTER, 25);
    let before = hp(&w, HUNTER);
    let feet = V3::new(m.x, w.terrain().floor_below(V3::new(m.x, m.y, m.z)), m.z);
    let mut th = Effect::pool(
        0,
        Class::BloodMage,
        sim::moves::blood::HEART,
        feet.add(V3::new(Fx::ratio(-1, 2), Fx::ZERO, Fx::ZERO)),
        400,
    );
    th.kind = EffectKind::Thrall;
    let slot = w.effects.iter().position(|e| e.is_none()).unwrap();
    w.effects[slot] = Some(th);
    sim::ground::lay(&mut w.ground, 0, feet, Fx::from_int(4), 900);
    let mut bit = false;
    for _ in 0..120 {
        step(&mut w, HUNTER, 0, 0);
        bit |= hp(&w, HUNTER) < before;
    }
    assert!(bit, "a thrall at its feet never bit it");
}

#[test]
fn chain_lightning_finds_a_bred_creature_and_the_storm_strikes_it() {
    let mut w = rig(Class::DualMage, HUNTER);
    no_one_else(&mut w);
    let m = stand(&mut w, HUNTER, 9);
    // The question the chain asks, of the body nearest the crosshair's point.
    {
        let t = w.terrain();
        let stones = sim::stones::gather(&w.players);
        let scene = w.scene(&stones, &t);
        let cloud = aim::overhead(m);
        let met = aim::chain_next(cloud, m, Fx::from_int(8), 0, 0, false, &scene);
        let slot = w.bred.slot_of(HUNTER).unwrap();
        let bit = (sim::state::MAX_PLAYERS
            + sim::monster::MAX_MONSTERS
            + sim::critter::MAX_CRITTERS
            + slot) as u32;
        assert_eq!(met.map(|(b, _)| b), Some(bit), "chain_next passed it by");
        // Spent, it is not met again.
        assert!(aim::chain_next(cloud, m, Fx::from_int(8), 0, 1 << bit, false, &scene).is_none());
    }
    // And the storm she throws strikes it.
    let before = hp(&w, HUNTER);
    let pitch = pitch_onto(&w, m);
    let mut hurt = false;
    for _ in 0..100 {
        step(&mut w, HUNTER, sim::moves::dual::keys::DARK, pitch);
        hurt |= hp(&w, HUNTER) < before;
    }
    assert!(
        hurt,
        "the storm's lightning missed a creature in front of her"
    );
}

/// **Her hits on the dozen build her bars** (2026-12-26), as they do on a
/// fighter and on a creature: each hand its own, and a strike readies the next
/// hold. They gave her nothing, so against these animals she never had a storm,
/// a lance or a major.
#[test]
fn the_dual_mages_strikes_on_a_bred_creature_fill_her_bars() {
    use sim::moves::dual::keys;
    for (bits, dark_hand) in [(keys::DARK, true), (keys::LIGHT, false)] {
        let mut w = rig(Class::DualMage, HUNTER);
        no_one_else(&mut w);
        let m = stand(&mut w, HUNTER, 4);
        let pitch = pitch_onto(&w, m);
        let bars = |w: &World| sim::dual::bars(&w.players[0]).expect("she has bars");
        let was = bars(&w);
        let before = hp(&w, HUNTER);
        let mut frames = 0;
        while hp(&w, HUNTER) == before && frames < 60 {
            step(&mut w, HUNTER, if frames == 0 { bits } else { 0 }, pitch);
            frames += 1;
        }
        assert!(
            hp(&w, HUNTER) < before,
            "the strike missed, dark hand = {dark_hand}"
        );
        let now = bars(&w);
        let (own, other) = if dark_hand {
            ((was.0, now.0), (was.1, now.1))
        } else {
            ((was.1, now.1), (was.0, now.0))
        };
        assert_eq!(
            own.1.sub(own.0),
            Fx::from_int(sim::tuning::meter_auto_push()),
            "its own bar"
        );
        assert_eq!(other.0, other.1, "the other bar moved");
        assert!(
            sim::dual::take_prime(&mut w.players[0]),
            "the strike readied nothing"
        );
    }
}

/// And a burst of hers -- the Halo's kind of blow, one frame in a disc --
/// fills by the move it came from.
#[test]
fn the_dual_mages_burst_on_a_bred_creature_fills_her_bars() {
    let mut w = rig(Class::DualMage, HUNTER);
    no_one_else(&mut w);
    let m = stand(&mut w, HUNTER, 9);
    let was = sim::dual::bars(&w.players[0]).expect("she has bars");
    let before = hp(&w, HUNTER);
    let mut e = Effect::pool(0, Class::DualMage, sim::moves::dual::SMITE, m, 30);
    e.kind = EffectKind::Burst;
    spawn(&mut w, e);
    for _ in 0..4 {
        step(&mut w, HUNTER, 0, 0);
    }
    assert!(hp(&w, HUNTER) < before, "the burst missed");
    let now = sim::dual::bars(&w.players[0]).expect("she has bars");
    assert_eq!(
        now.1.sub(was.1),
        Fx::from_int(sim::tuning::meter_auto_push())
    );
    assert_eq!(now.0, was.0);
}

fn spawn(w: &mut World, e: Effect) {
    let slot = w.effects.iter().position(|e| e.is_none()).unwrap();
    w.effects[slot] = Some(e);
}

#[test]
fn the_shadows_blades_hurt_and_mark_a_bred_creature() {
    for kind in [
        EffectKind::ShadowWhirl,
        EffectKind::ShadowBurst,
        EffectKind::ShadowFan,
    ] {
        let mut w = rig(Class::ShadowReaver, HUNTER);
        no_one_else(&mut w);
        let m = stand(&mut w, HUNTER, 30);
        let before = hp(&w, HUNTER);
        let slot = match kind {
            EffectKind::ShadowFan => sim::moves::reaver::FAN,
            EffectKind::ShadowWhirl => sim::moves::reaver::WHIRL,
            _ => sim::moves::reaver::PLUNGE,
        };
        // The blades follow the shadow: stand it where the creature is.
        let feet = V3::new(
            m.x,
            m.y.sub(sim::tuning::body_height().div(Fx::from_int(2))),
            m.z,
        );
        put_the_shadow_at(&mut w, feet, Ghost::Waiting);
        // The burst is the caster's: she is where it goes off.
        w.players[0].pos = feet;
        let e = Effect::cast(
            kind,
            0,
            Class::ShadowReaver,
            slot,
            feet,
            V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO),
            Fx::from_int(2),
        );
        spawn(&mut w, e);
        let mut hurt = false;
        for _ in 0..60 {
            step(&mut w, HUNTER, 0, 0);
            w.players[0].pos = feet;
            hurt |= hp(&w, HUNTER) < before;
        }
        let body = &w.bred.live[w.bred.slot_of(HUNTER).unwrap()];
        assert!(body.tally.marks() > 0, "{kind:?} left no mark");
        assert!(hurt, "{kind:?} went through a bred creature");
    }
}

fn put_the_shadow_at(w: &mut World, at: V3, doing: Ghost) {
    let Mechanic::Shadow(mut s) = w.players[0].mechanic else {
        panic!("not the Reaver");
    };
    s.pos = at;
    s.doing = doing;
    w.players[0].mechanic = Mechanic::Shadow(s);
}

#[test]
fn the_shadows_way_home_cuts_a_bred_creature_once() {
    let mut w = rig(Class::ShadowReaver, HUNTER);
    no_one_else(&mut w);
    let m = stand(&mut w, HUNTER, 30);
    let before = hp(&w, HUNTER);
    let at = V3::new(m.x, w.terrain().floor_below(V3::new(m.x, m.y, m.z)), m.z);
    put_the_shadow_at(
        &mut w,
        at,
        Ghost::Returning {
            struck: sim::bits::Bits::EMPTY,
        },
    );
    let mut cuts = 0;
    let mut last = before;
    for _ in 0..30 {
        step(&mut w, HUNTER, 0, 0);
        let now = hp(&w, HUNTER);
        if now < last {
            cuts += 1;
        }
        last = now;
    }
    assert!(cuts >= 1, "the recall went through it");
    assert_eq!(cuts, 1, "and cut it once, not every frame");
    assert_eq!(
        w.bred.live[w.bred.slot_of(HUNTER).unwrap()].tally.marks(),
        1
    );
}

#[test]
fn the_shadows_copy_of_her_swing_hurts_a_bred_creature() {
    let mut w = rig(Class::ShadowReaver, HUNTER);
    no_one_else(&mut w);
    // She is far off; the shadow stands beside the creature, and what she
    // swings, it swings there.
    let m = stand(&mut w, HUNTER, 40);
    let before = hp(&w, HUNTER);
    let at = V3::new(
        m.x.sub(Fx::from_int(2)),
        w.terrain().floor_below(V3::new(m.x, m.y, m.z)),
        m.z,
    );
    put_the_shadow_at(&mut w, at, Ghost::Waiting);
    let mut hurt = false;
    for f in 0..80 {
        step(
            &mut w,
            HUNTER,
            if f % 40 < 3 { Input::MECHANIC } else { 0 },
            0,
        );
        hurt |= hp(&w, HUNTER) < before;
        // Where she is, keep her out of the creature's reach.
        w.players[0].pos = V3::new(
            m.x.sub(Fx::from_int(40)),
            w.players[0].pos.y,
            w.players[0].pos.z,
        );
    }
    assert!(hurt, "her shadow's copy swung through it");
    assert!(w.bred.live[w.bred.slot_of(HUNTER).unwrap()].tally.marks() > 0);
}

#[test]
fn a_thrown_shield_hurts_a_bred_creature_once() {
    let mut w = rig(Class::Bulwark, HUNTER);
    no_one_else(&mut w);
    let m = stand(&mut w, HUNTER, 6);
    let before = hp(&w, HUNTER);
    let at = V3::new(m.x.sub(Fx::from_int(4)), m.y, m.z);
    w.players[0].mechanic = Mechanic::Shield(Shield::Flying {
        pos: at,
        vel: V3::new(Fx::from_int(12), Fx::ZERO, Fx::ZERO),
        outbound: true,
        travelled: Fx::ZERO,
        weight: Fx::ratio(1, 2),
        struck: false,
        met: Met::NONE,
    });
    let mut hurt = false;
    for _ in 0..60 {
        step(&mut w, HUNTER, 0, 0);
        hurt |= hp(&w, HUNTER) < before;
    }
    assert!(hurt, "a shield flew through a bred creature");
    assert!(
        matches!(w.players[0].shield(), Some(Shield::Planted { .. })),
        "and was not stopped by it"
    );
}

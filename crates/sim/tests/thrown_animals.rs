//! **A small animal is thrown by a heavy blow** (`Pool::throw`, the layout in
//! `world::THROWN`): the fighter's fall for a body shorter than a fighter. Air
//! until it lands, a lying window, the fighter's rise, then a creature again;
//! a tall one, the quarry, a swarm, a herd and a light blow never throw it; it
//! is not thrown twice before it is standing; and a rollback, warm or cold,
//! cannot tell it happened.

use sim::breed::world::{self, Live, Pool, THROWN, Tumble};
use sim::fixed::Fx;
use sim::oven::{self, Scalar};
use sim::state::World;
use sim::{Class, Input, V3, tuning};

/// A small kind of the Underfall that wakes on its own and has a body of its
/// own to be thrown (0.60 m tall: a tenth of a fighter's weight is floored,
/// a third of it is not).
const SMALL: usize = 22;
/// Another, taller and with a longer body.
const OTHER: usize = 17;
/// The deep-pool ambusher: 2.7 m tall.
const TALL: usize = 4;

const IDLE: [Input; 2] = [Input::looking_at(0, 0, 0), Input::looking_at(0, 0, 0)];

/// The Champion's hammer, as the move table has it: knockback, hitstun.
fn hammer() -> (Fx, Fx, u16) {
    let m = sim::moves::get(Class::Champion, sim::moves::champion::HAMMER_GROUND);
    (m.knockback, m.launch, m.hitstun)
}

/// The Recruit's bare hands.
fn hands() -> (Fx, Fx, u16) {
    let m = sim::moves::get(Class::Recruit, sim::moves::champion::SWORD_GROUND);
    (m.knockback, m.launch, m.hitstun)
}

fn awake(kind: usize) -> (World, usize) {
    let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
    for _ in 0..90 {
        w.advance(IDLE);
    }
    let slot = w.bred.slot_of(kind).expect("it did not wake");
    assert!(w.bred.live[slot].alive());
    (w, slot)
}

/// Throw it with the Champion's hammer from a fighter's side of it.
fn hit(w: &mut World, slot: usize, blow: (Fx, Fx, u16)) -> bool {
    let from = w.bred.live[slot]
        .pos()
        .sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
    w.bred.throw(slot, from, blow.0, blow.1, blow.2)
}

fn lying_and_rising(strength: u8) -> (u16, u16) {
    let air_lock = (oven::scalar(Scalar::ImpactLock)
        + i32::from(strength) * oven::scalar(Scalar::ImpactOctave) / 8)
        .clamp(1, sim::TICK_HZ as i32) as u16;
    (
        oven::scalar(Scalar::ImpactProne).max(1) as u16 + air_lock / 2,
        oven::scalar(Scalar::ImpactRise).max(1) as u16,
    )
}

#[test]
fn the_pool_holds_its_ceiling_and_the_layout_costs_no_byte() {
    assert!(std::mem::size_of::<Pool>() <= 1024);
    assert_eq!(THROWN, 4);
}

#[test]
fn a_heavy_blow_throws_a_small_animal_through_air_floor_and_rise_and_it_is_itself_again() {
    for kind in [SMALL, OTHER] {
        let (mut w, slot) = awake(kind);
        let health = w.bred.live[slot].health;
        let floor_before = w.bred.live[slot].y;
        assert!(hit(&mut w, slot, hammer()), "kind {kind}: not thrown");
        let l = w.bred.live[slot];
        assert_eq!(l.act, THROWN);
        assert_eq!(l.tumble(), Some(Tumble::Air(0)));
        let strength = l.tumble_strength();
        assert!(strength > 0 || kind == SMALL);
        let (lying, rising) = lying_and_rising(strength);

        // Air: up, then down, for at least a few frames.
        let (mut air, mut floor, mut rise) = (0u32, 0u32, 0u32);
        let mut highest = l.y;
        let mut seen_floor_at = None;
        for _ in 0..600 {
            w.advance(IDLE);
            let l = w.bred.live[slot];
            assert!(l.alive() && l.kind as usize == kind, "it left the pool");
            assert_eq!(l.health, health, "the fall cost health");
            match l.tumble() {
                Some(Tumble::Air(_)) => {
                    assert_eq!((floor, rise), (0, 0), "the phases went out of order");
                    air += 1;
                    highest = highest.max(l.y);
                }
                Some(Tumble::Floor(_)) => {
                    assert_eq!(rise, 0, "the phases went out of order");
                    floor += 1;
                    seen_floor_at.get_or_insert(l.y);
                    assert_eq!(Some(l.y), seen_floor_at, "it slid lying");
                }
                Some(Tumble::Rise(_)) => rise += 1,
                None => break,
            }
            assert_eq!(l.stun, 0, "a flinch held a thrown creature");
        }
        assert!(air >= 3, "kind {kind}: {air} frames aloft");
        assert!(
            highest > floor_before,
            "kind {kind}: it never left the floor"
        );
        assert_eq!(floor, u32::from(lying), "kind {kind}: lay {floor}");
        assert_eq!(rise, u32::from(rising), "kind {kind}: rose in {rise}");
        let l = w.bred.live[slot];
        assert_eq!(
            (l.act == THROWN, l.index, l.roll, l.wall),
            (false, 0, [0, 0], 0)
        );
        assert_eq!(
            i32::from(l.grace),
            tuning::bred_flinch_grace().clamp(0, 255),
            "a creature again, and not to be flinched at once"
        );
        // And it thinks again: a few frames on, it is doing what it does.
        for _ in 0..30 {
            w.advance(IDLE);
        }
        assert!(w.bred.live[slot].alive());
        assert_ne!(w.bred.live[slot].act, THROWN);
    }
}

#[test]
fn a_tall_animal_the_quarry_a_swarm_and_a_herd_are_never_thrown() {
    // Tall: as tall as a fighter or taller.
    let (mut w, slot) = awake(TALL);
    assert!(world::size_of(TALL).1 >= tuning::body_height());
    assert!(!hit(&mut w, slot, hammer()), "a tall one was thrown");
    assert_eq!(w.bred.live[slot].act, w.bred.live[slot].act.min(3));

    // The first quarry: no blow throws it.
    let mut q = World::quarry_hunt([Class::Champion; 2], 20, 7);
    let l = q.bred.live[0];
    assert!(sim::breed::quarry::is(&l));
    let big = (Fx::from_int(100), Fx::from_int(100), 200);
    assert!(!q.bred.throw(0, V3::ZERO, big.0, big.1, big.2));
    q.advance(IDLE);

    // Asleep (not in the pool) is not a slot: a slot with nobody is not thrown.
    let (mut w, _) = awake(SMALL);
    let empty = (0..world::LIVE)
        .find(|&s| !w.bred.live[s].here())
        .expect("a free slot");
    assert!(!w.bred.throw(empty, V3::ZERO, big.0, big.1, big.2));

    // A swarm (0 the mites) and a scavenging swarm: one record drawn as many.
    for kind in
        (0..world::KINDS).filter(|&k| sim::breed::bred::TABLE[k].genome.mind.swarm.count > 0)
    {
        let mut l = Live::EMPTY;
        l.kind = kind as u8;
        l.health = 1;
        let mut p = Pool::NONE;
        p.live[0] = l;
        assert!(!p.throw(0, V3::ZERO, big.0, big.1, big.2), "swarm {kind}");
    }

    // Dead, under the floor, on a wall or in the water: not thrown.
    let (mut w, slot) = awake(SMALL);
    let saved = w.bred.live[slot];
    w.bred.live[slot].surface |= 0x80;
    assert!(!hit(&mut w, slot, hammer()), "in the water");
    w.bred.live[slot] = saved;
    w.bred.live[slot].surface |= 1;
    assert!(!hit(&mut w, slot, hammer()), "on a wall");
    w.bred.live[slot] = saved;
    w.bred.live[slot].act = 2;
    assert!(!hit(&mut w, slot, hammer()), "under the floor");
    w.bred.live[slot] = saved;
    w.bred.live[slot].health = 0;
    assert!(!hit(&mut w, slot, hammer()), "dead");
    // Pulls and spikes are not blows that lift anything.
    w.bred.live[slot] = saved;
    assert!(!w.bred.throw(slot, V3::ZERO, Fx::from_int(-9), Fx::ZERO, 40));
    assert!(!w.bred.throw(slot, V3::ZERO, Fx::ZERO, Fx::from_int(-9), 40));
    assert_eq!(w.bred.live[slot], saved, "a refused throw changed it");
}

#[test]
fn a_light_blow_does_not_throw_it_and_a_heavy_one_does() {
    let (mut w, slot) = awake(SMALL);
    let before = w.bred.live[slot];
    let (kb, lift, stun) = hands();
    assert!(!hit(&mut w, slot, hands()), "bare hands threw it");
    assert!(!w.bred.throw(slot, V3::ZERO, kb, lift, stun));
    assert_eq!(w.bred.live[slot], before);
    // The spear's thrust, which floors a mite, does not floor a fighting animal.
    let spear = sim::moves::get(Class::Champion, sim::moves::champion::SPEAR_GROUND);
    assert!(!hit(
        &mut w,
        slot,
        (spear.knockback, spear.launch, spear.hitstun)
    ));
    // The same hand at five times the force does.
    assert!(hit(&mut w, slot, (kb.mul(Fx::from_int(5)), lift, stun)));
    let (mut w, slot) = awake(SMALL);
    assert!(hit(&mut w, slot, hammer()));
}

/// One blow of a class: its move table's knockback, launch and hitstun.
fn blow(class: Class, kind: u8) -> (Fx, Fx, u16) {
    let m = sim::moves::get(class, kind);
    (m.knockback, m.launch, m.hitstun)
}

/// A record of `kind`, alone, for `Pool::throw` to be asked of.
fn thrown_by(kind: usize, b: (Fx, Fx, u16)) -> bool {
    let mut l = Live::EMPTY;
    l.kind = kind as u8;
    l.health = 50;
    let mut p = Pool::NONE;
    p.live[0] = l;
    p.throw(
        0,
        V3::new(Fx::from_int(-2), Fx::ZERO, Fx::ZERO),
        b.0,
        b.1,
        b.2,
    )
}

/// **A knockdown is the answer to a heavy blow** (`BredThrownToughness`): the
/// fighting small kinds are never thrown by any class's ordinary blow, its
/// air variant or the Recruit's thrust; the heavy ones throw them; the vermin
/// at the weight floor are thrown by anything that scores two.
/// The full table is `docs/context/creatures/thrown-blows.md`.
#[test]
fn no_ordinary_blow_throws_a_fighting_small_kind_and_a_heavy_one_does() {
    use sim::moves::{blood, champion as c, reaver};
    const FIGHTING: [usize; 8] = [18, 21, 22, 13, 17, 6, 20, 30];
    const VERMIN: [usize; 7] = [1, 9, 10, 11, 12, 16, 27];
    let light = [
        // The Recruit's hands, spear, and their air strokes; the Champion's.
        blow(Class::Recruit, c::SWORD_GROUND),
        blow(Class::Recruit, c::SPEAR_GROUND),
        blow(Class::Recruit, c::AIR_SWORD),
        blow(Class::Recruit, c::AIR_SPEAR),
        blow(Class::Champion, c::SWORD_GROUND),
        blow(Class::Champion, c::SPEAR_GROUND),
        blow(Class::Champion, c::BACKCUT),
        blow(Class::Champion, c::AIR_SWORD),
        blow(Class::Champion, c::AIR_SPEAR),
        blow(Class::Champion, c::RUSH_SLASH),
        // The Reaver's and the Blood mage's first clicks, and the air ones.
        blow(Class::ShadowReaver, reaver::REAVE),
        blow(Class::BloodMage, blood::REND),
        blow(Class::BloodMage, blood::SWEEP),
        blow(Class::BloodMage, blood::RISING_REND),
        blow(Class::BloodMage, blood::RISING_REAP),
        blow(Class::DualMage, sim::moves::dual::DARK_AUTO),
        blow(Class::DualMage, sim::moves::dual::LIGHT_AUTO),
        blow(Class::Bulwark, sim::moves::bulwark::BASH),
    ];
    for (n, b) in light.into_iter().enumerate() {
        for kind in FIGHTING {
            assert!(!thrown_by(kind, b), "light blow {n} threw kind {kind}");
        }
    }
    let heavy = [
        blow(Class::Champion, c::HAMMER_GROUND),
        blow(Class::Recruit, c::HAMMER_GROUND),
        blow(Class::BloodMage, blood::BLACK_SPIKE),
        blow(Class::Elementalist, 2),
    ];
    for (n, b) in heavy.into_iter().enumerate() {
        for kind in [22, 17, 21, 13, 18] {
            assert!(
                thrown_by(kind, b),
                "heavy blow {n} did not throw kind {kind}"
            );
        }
    }
    // The vermin, at the weight floor, go to anything that scores two.
    let spear = blow(Class::Champion, c::SPEAR_GROUND);
    for kind in VERMIN {
        assert!(
            thrown_by(kind, spear),
            "the spear did not throw vermin {kind}"
        );
        assert!(!thrown_by(kind, blow(Class::Champion, c::SWORD_GROUND)));
    }
}

#[test]
fn a_mite_is_not_thrown_by_a_breath_the_weight_is_floored() {
    // Kind 27 is 0.13 m tall: its own weight would be a fourteenth of a
    // fighter's, a threshold of 1 m/s. It weighs at least the knob.
    let kind = 27;
    let least = tuning::bred_thrown_weight_min();
    assert!(world::size_of(kind).1.div(tuning::body_height()) < least);
    let threshold = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold)).mul(least);
    let mut l = Live::EMPTY;
    l.kind = kind as u8;
    l.health = 1;
    let mut pool = Pool::NONE;
    pool.live[0] = l;
    // A blow worth 1.5 m/s of a half second clears the unfloored weight and
    // not the floored one.
    let (stun, kb) = (30u16, Fx::ratio(3, 2));
    assert!(kb < threshold);
    assert!(
        !pool.throw(0, V3::ZERO, kb, Fx::ZERO, stun),
        "thrown by a breath"
    );
    assert!(pool.throw(0, V3::ZERO, threshold.add(Fx::ratio(1, 10)), Fx::ZERO, stun));
    assert_eq!(pool.live[0].act, THROWN);
}

#[test]
fn it_is_not_thrown_twice_before_it_is_standing_and_a_flinch_cannot_touch_it() {
    let (mut w, slot) = awake(SMALL);
    assert!(hit(&mut w, slot, hammer()));
    let mut was = w.bred.live[slot];
    let mut standing = false;
    for _ in 0..600 {
        // Every frame of the fall, a heavier blow and a wound.
        assert!(!hit(&mut w, slot, hammer()), "thrown again in the fall");
        assert_eq!(w.bred.live[slot].act, THROWN);
        w.advance(IDLE);
        let l = w.bred.live[slot];
        if l.act != THROWN {
            standing = true;
            break;
        }
        assert_eq!(l.stun, 0);
        was = l;
    }
    assert!(standing, "it never stood");
    let _ = was;
    // Standing, it can be thrown again.
    w.advance(IDLE);
    // (It came down in the water, as it happens: there it is not thrown, and
    // recovered all the same. Out of it, it is.)
    if w.bred.live[slot].surface & 0x80 != 0 {
        assert!(!hit(&mut w, slot, hammer()), "thrown in the water");
        w.bred.live[slot].surface &= !0x80;
    }
    assert!(hit(&mut w, slot, hammer()), "not thrown once standing");
}

#[test]
fn a_wound_in_the_air_is_taken_and_does_not_flinch_it_or_end_the_fall() {
    let (mut w, slot) = awake(OTHER);
    assert!(hit(&mut w, slot, hammer()));
    w.advance(IDLE);
    let full = world::health_of(OTHER);
    let dealt = w.bred.hurt(slot, (full / 4).max(1));
    assert!(dealt > 0 || full <= 1);
    let l = w.bred.live[slot];
    if l.alive() {
        assert_eq!(l.act, THROWN);
        assert_eq!(l.stun, 0);
    }
}

#[test]
fn nobody_puts_a_thrown_creature_back_to_rest_and_a_change_of_frame_carries_it() {
    let (mut w, slot) = awake(SMALL);
    assert!(hit(&mut w, slot, hammer()));
    // Every fighter a long way off: a sleeper that was left would rest now.
    for p in w.players.iter_mut() {
        p.pos = p.pos.add(V3::new(Fx::from_int(400), Fx::ZERO, Fx::ZERO));
    }
    w.advance(IDLE);
    let l = w.bred.live[slot];
    assert!(
        l.here() && l.kind as usize == SMALL,
        "it was sent to rest in the air"
    );
    assert_eq!(l.act, THROWN);
    // A change of frame moves the position and not the velocity.
    let mut pool = w.bred;
    let (was, v) = (
        pool.live[slot],
        (pool.live[slot].roll, pool.live[slot].wall),
    );
    pool.shift(V3::new(Fx::from_int(7), Fx::ZERO, Fx::from_int(-3)));
    let now = pool.live[slot];
    assert_eq!(now.x, was.x + Fx::from_int(7).raw());
    assert_eq!(now.z, was.z - Fx::from_int(3).raw());
    assert_eq!((now.roll, now.wall), v);
}

/// A scripted fight in which the small animal is thrown at frame 120 and
/// again once it is standing.
fn thrown_fight(frames: u32) -> World {
    let mut w = World::bred_hunt([Class::Champion; 2], SMALL, 6);
    for f in 0..frames {
        if f == 120 || f == 330 {
            if let Some(slot) = w.bred.slot_of(SMALL) {
                let from = w.players[0].pos;
                let (k, l, s) = hammer();
                let _ = w.bred.throw(slot, from, k, l, s);
            }
        }
        w.advance([
            Input::looking_at(if f % 90 < 40 { Input::W } else { Input::S }, 100, -300),
            Input::default(),
        ]);
    }
    w
}

#[test]
fn a_rollback_from_mid_throw_is_the_same_frame_for_frame_and_warm_or_cold() {
    // The throw is in the snapshot: stop in each of its phases, copy, and the
    // copy steps exactly as the original does.
    let mut w = World::bred_hunt([Class::Champion; 2], SMALL, 6);
    let mut stops = Vec::new();
    let mut last = None;
    for f in 0..700u32 {
        if f == 100 || f == 330 {
            if let Some(slot) = w.bred.slot_of(SMALL) {
                let (k, l, s) = hammer();
                let _ = w.bred.throw(slot, w.players[0].pos, k, l, s);
            }
        }
        w.advance(IDLE);
        let phase = w
            .bred
            .slot_of(SMALL)
            .and_then(|s| w.bred.live[s].tumble())
            .map(|t| std::mem::discriminant(&t));
        if phase.is_some() && phase != last {
            stops.push((f, w.clone()));
        }
        last = phase;
    }
    assert!(
        stops.len() >= 3,
        "the fight threw nobody ({} stops)",
        stops.len()
    );
    for (f, snap) in stops {
        let mut a = snap.clone();
        let mut b = snap;
        for _ in 0..200 {
            a.advance(IDLE);
            b.advance(IDLE);
            assert_eq!(a.checksum(), b.checksum(), "diverged after frame {f}");
        }
        assert_eq!(a, b);
    }

    // Cold (a thread that has built nothing) and warm agree on a fight with a
    // throw in it, and a replay of the second half of it from a snapshot.
    let cold = std::thread::spawn(|| thrown_fight(500)).join().unwrap();
    world::warm();
    let warm = thrown_fight(500);
    assert_eq!(cold, warm);
    assert_eq!(cold.checksum(), warm.checksum());
    let mut w = World::bred_hunt([Class::Champion; 2], SMALL, 6);
    let mut snapshot = None;
    for f in 0..500u32 {
        if f == 120 {
            let slot = w.bred.slot_of(SMALL).expect("awake");
            let (k, l, s) = hammer();
            let _ = w.bred.throw(slot, w.players[0].pos, k, l, s);
        }
        if f == 130 {
            snapshot = Some(w.clone());
        }
        w.advance(IDLE);
    }
    let mut again = snapshot.unwrap();
    for _ in 130..500 {
        again.advance(IDLE);
    }
    assert_eq!(w, again);
}

#[test]
fn a_fighters_blow_in_the_world_throws_it_and_the_pool_sees_the_same_fight_twice() {
    // The Champion's hammer, swung at it from beside it.
    let run = || {
        let mut w = World::bred_hunt([Class::Champion; 2], SMALL, 6);
        for _ in 0..90 {
            w.advance(IDLE);
        }
        let mut thrown = None;
        for f in 0..900u32 {
            let slot = w.bred.slot_of(SMALL);
            let input = match slot.map(|s| w.bred.live[s]).filter(Live::alive) {
                Some(l) => {
                    let p = &w.players[0];
                    let d = V3::new(l.pos().x.sub(p.pos.x), Fx::ZERO, l.pos().z.sub(p.pos.z));
                    let aim = sim::math::atan2_turns(d.z, d.x);
                    let aim = (aim.sub(p.carry_yaw).raw() as u32 & 0xFFFF) as u16;
                    let bits = if d.flat_len() > Fx::from_int(2) {
                        Input::W
                    } else {
                        Input::MIDDLE
                    };
                    Input::looking_at(bits, aim, -20)
                }
                None => Input::default(),
            };
            w.advance([input, Input::default()]);
            if let Some(s) = w.bred.slot_of(SMALL)
                && w.bred.live[s].tumble().is_some()
                && thrown.is_none()
            {
                thrown = Some(f);
            }
        }
        (w, thrown)
    };
    let (a, ta) = run();
    let (b, tb) = run();
    assert_eq!(a, b);
    assert_eq!(ta, tb);
    assert!(ta.is_some(), "the hammer never threw it");
}

/// A floor that drops six metres at `x = 4`, and a pool beyond it.
struct Cliff;

impl sim::breed::place::Place for Cliff {
    fn floor(&self, at: V3) -> Fx {
        if at.x < Fx::from_int(4) {
            Fx::ZERO
        } else {
            Fx::from_int(-6)
        }
    }
    fn water(&self, _at: V3) -> Option<Fx> {
        None
    }
    fn roof(&self, _at: V3) -> Option<Fx> {
        None
    }
    fn wall(&self, _at: V3, _normal: V3, _height: Fx) -> Fx {
        Fx::ZERO
    }
}

#[test]
fn thrown_over_an_edge_it_falls_to_the_floor_below_and_gets_up_there() {
    let mut pool = Pool::NONE;
    pool.on = true;
    let mut l = Live::EMPTY;
    l.kind = SMALL as u8;
    l.health = 1;
    l.x = Fx::from_int(2).raw();
    pool.live[0] = l;
    let (k, lift, stun) = hammer();
    assert!(pool.throw(0, V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO), k, lift, stun));
    let seen = |_: V3, _: Fx| false;
    let pull = sim::irons::CartPull::default();
    let mut lowest = Fx::ZERO;
    let mut lay_at = None;
    for now in 0..900 {
        pool.step(now, &[], &Cliff, V3::ZERO, 0..0, &seen, &pull);
        let l = pool.live[0];
        lowest = lowest.min(Fx::from_raw(l.y));
        if matches!(l.tumble(), Some(Tumble::Floor(_))) {
            lay_at.get_or_insert((l.x, l.y));
        }
        if l.act != THROWN {
            break;
        }
    }
    let (x, y) = lay_at.expect("it never landed");
    assert!(x >= Fx::from_int(4).raw(), "it did not clear the edge");
    assert_eq!(y, Fx::from_int(-6).raw(), "it landed in the air");
    assert_eq!(lowest, Fx::from_int(-6));
    assert_ne!(pool.live[0].act, THROWN, "it never got up");
    assert_eq!(pool.live[0].y, Fx::from_int(-6).raw());
}

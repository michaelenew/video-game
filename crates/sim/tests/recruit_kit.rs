//! The Recruit's kit (`docs/world/first-hour/class-advancement.md`, commit 1):
//! a class of its own that nothing uses yet, and is exactly what a Novice has
//! today -- the stick, a jump, a dodge and one click, the Champion's first cut.

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, KITTED, MOVERS, ROTATION};
use sim::input::Travel;
use sim::moves::{self, champion, recruit};
use sim::replay::Start;
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::MAX_PLAYERS;
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World};

fn at(x: i32, z: i32) -> V3 {
    V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z))
}

/// A fighter of `class` alone in the open, facing +X, with a far-off partner.
fn seat(class: Class) -> World {
    let mut w = World::with_classes([class, Class::Champion]);
    w.players[0].pos = at(-6, 8);
    w.players[0].facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    w.players[1].pos = at(11, -10);
    w
}

fn run(w: &mut World, frames: u32, bits: u16) {
    for _ in 0..frames {
        w.advance([Input::looking_at(bits, 0, 0), Input::default()]);
    }
}

#[test]
fn the_recruit_is_the_seventh_number_and_no_other_moved() {
    assert_eq!(Class::Bulwark as u8, 0);
    assert_eq!(Class::Champion as u8, 1);
    assert_eq!(Class::ShadowReaver as u8, 2);
    assert_eq!(Class::Elementalist as u8, 3);
    assert_eq!(Class::BloodMage as u8, 4);
    assert_eq!(Class::DualMage as u8, 5);
    assert_eq!(Class::Recruit as u8, 6);
}

#[test]
fn the_recruit_is_on_no_list_a_player_chooses_from() {
    // The wire carries a class in three bits and seven is "ready".
    assert_eq!(ALL_CLASSES.len(), 6);
    assert!(!ALL_CLASSES.contains(&Class::Recruit));
    assert!(!ROTATION.contains(&Class::Recruit));
    assert!(!MOVERS.contains(&Class::Recruit));
    // The tables with a row per class walk the six and the Recruit.
    assert_eq!(KITTED.len(), 7);
    assert_eq!(KITTED[6], Class::Recruit);
    assert_eq!(Class::Recruit.name(), "Recruit");
}

#[test]
fn the_recruits_table_is_the_champions_grid_under_its_own_rows() {
    assert_eq!(moves::slots(Class::Recruit), recruit::COUNT);
    assert_eq!(recruit::COUNT, champion::COUNT);
    assert_eq!(moves::table(Class::Recruit).len(), champion::COUNT);
    for kind in 0..champion::COUNT as u8 {
        let (r, c) = (
            moves::get(Class::Recruit, kind),
            moves::get(Class::Champion, kind),
        );
        assert_eq!(
            (r.startup, r.active, r.recovery, r.damage),
            (c.startup, c.active, c.recovery, c.damage),
            "slot {kind}"
        );
        assert_eq!(
            (r.reach, r.radius, r.hitstun, r.blockstun, r.knockback),
            (c.reach, c.radius, c.hitstun, c.blockstun, c.knockback),
            "slot {kind}"
        );
        assert_eq!(
            moves::shape(Class::Recruit, kind),
            moves::shape(Class::Champion, kind),
            "slot {kind}"
        );
        assert_eq!(
            moves::binding(Class::Recruit, kind as usize),
            moves::binding(Class::Champion, kind as usize)
        );
    }
    // Left is the sword; the other two buttons are nothing, and so are the
    // key and the ability.
    let clicks = moves::clicks(Class::Recruit);
    assert_eq!(clicks[0].kind, Some(champion::SWORD_GROUND));
    assert_eq!((clicks[1].kind, clicks[2].kind), (None, None));
    assert_eq!(moves::ability(Class::Recruit), None);
    assert_eq!(moves::on_e(Class::Recruit), None);
    assert!(moves::key_click(Class::Recruit).is_none());
}

/// A Novice's hands: the kit that makes a seat press as one.
fn novice(class: Class) -> World {
    carrying(class, None)
}

/// A Novice's hands with a weapon taken up (bare when `None`).
fn carrying(class: Class, weapon: Option<Weapon>) -> World {
    let mut w = seat(class);
    let mut kit = Carry::novice();
    if let Some(weapon) = weapon {
        kit.take(Piece::Weapon(weapon)).unwrap();
    }
    w.players[0].kit = kit;
    w
}

#[test]
fn the_recruit_throws_the_sword_on_left_and_nothing_on_the_others() {
    let mut w = novice(Class::Recruit);
    run(&mut w, 3, 0);
    run(&mut w, 1, Input::LEFT);
    assert_eq!(
        w.players[0].action.attack_kind(),
        Some(champion::SWORD_GROUND)
    );
    for button in [Input::MIDDLE, Input::RIGHT] {
        let mut w = novice(Class::Recruit);
        run(&mut w, 6, button);
        assert_eq!(w.players[0].action.attack_kind(), None);
    }
}

/// **The recorded hands**: walking, a jump, a dodge, left tapped and chained,
/// left in the air, Space with left, and left held; one input a frame.
fn tape() -> Vec<u16> {
    let mut t = Vec::new();
    let mut hold = |bits: u16, n: usize| t.extend(std::iter::repeat_n(bits, n));
    hold(Input::W, 40);
    hold(0, 10);
    hold(Input::SPACE, 3);
    hold(0, 50);
    hold(Input::SHIFT | Input::W, 4);
    hold(0, 40);
    hold(Input::SHIFT | Input::A, 4);
    hold(0, 40);
    // Tapped and chained: a tap a few frames after the last.
    for _ in 0..8 {
        hold(Input::LEFT, 1);
        hold(0, 17);
    }
    hold(0, 60);
    // In the air: jump, then left at the top.
    hold(Input::SPACE, 3);
    hold(0, 12);
    hold(Input::LEFT, 1);
    hold(0, 90);
    // Space and left together: the takeoff.
    hold(Input::SPACE | Input::LEFT, 2);
    hold(0, 90);
    hold(Input::SPACE, 6);
    hold(Input::LEFT, 1);
    hold(0, 90);
    // A held left, walking, and left again.
    hold(Input::LEFT, 120);
    hold(Input::W | Input::LEFT, 60);
    hold(Input::A, 30);
    hold(0, 30);
    t
}

/// Both worlds on the same hands, a frame at a time: every position, velocity,
/// health and action the same. `begin` makes the world of a class.
fn played_alike(begin: impl Fn(Class) -> World) -> Vec<Option<u8>> {
    let (mut old, mut new) = (begin(Class::Champion), begin(Class::Recruit));
    assert!(old.players[0].kit.is_novice() && new.players[0].kit.is_novice());
    let mut kinds = Vec::new();
    for (frame, bits) in tape().into_iter().enumerate() {
        let hands = [Input::looking_at(bits, 0, 0), Input::default()];
        old.advance(hands);
        new.advance(hands);
        let (a, b) = (&old.players[0], &new.players[0]);
        assert_eq!(a.pos, b.pos, "position, frame {frame}");
        assert_eq!(a.vel, b.vel, "velocity, frame {frame}");
        assert_eq!(a.health, b.health, "health, frame {frame}");
        assert_eq!(a.grounded, b.grounded, "footing, frame {frame}");
        assert_eq!(a.kit, b.kit, "kit, frame {frame}");
        assert_eq!(
            format!("{:?}", a.action),
            format!("{:?}", b.action),
            "action, frame {frame}"
        );
        kinds.push(a.action.attack_kind());
    }
    kinds
}

fn threw(kinds: &[Option<u8>], kind: u8) -> bool {
    kinds.contains(&Some(kind))
}

#[test]
fn a_recruit_plays_as_todays_novice_in_the_open() {
    // Bare hands: the sword, one swing in a rest, in the air, and the takeoff.
    let kinds = played_alike(novice);
    assert!(threw(&kinds, champion::SWORD_GROUND));
    assert!(threw(&kinds, champion::AIR_SWORD));
    assert!(threw(&kinds, champion::RISING_CUT));
    // A spear in hand: left is the spear's, with no rest, so the string runs.
    let kinds = played_alike(|class| carrying(class, Some(Weapon::Spear)));
    assert!(threw(&kinds, champion::link(0, champion::SPEAR)));
    assert!(threw(&kinds, champion::link(1, champion::SPEAR)));
    assert!(threw(&kinds, champion::AIR_SPEAR));
    // And a maul.
    let kinds = played_alike(|class| carrying(class, Some(Weapon::Maul)));
    assert!(threw(&kinds, champion::link(0, champion::HAMMER)));
}

#[test]
fn a_recruit_plays_as_todays_novice_at_the_foot_of_the_underfall() {
    played_alike(|class| {
        let mut classes = [Class::Champion; MAX_PLAYERS];
        classes[0] = class;
        let mut w = Start {
            classes,
            hunt: None,
            arena: Some(ArenaId::UNDERFALL),
            temper: 0,
            seats: 1,
            draft: false,
            dev: false,
            scene: None,
        }
        .tidied()
        .world();
        w.advance([
            Input::default().travelling(Travel::NOVICE),
            Input::default(),
        ]);
        w
    });
}

#[test]
fn the_recruits_jump_dodge_body_and_weight_are_the_champions() {
    assert_eq!(t::health_of(Class::Recruit), t::health_of(Class::Champion));
    assert_eq!(
        t::weight_of(Class::Recruit).raw(),
        t::weight_of(Class::Champion).raw()
    );
    let (m, n) = (Class::Recruit.mobility(), Class::Champion.mobility());
    assert_eq!(
        (
            m.jump.raw(),
            m.gravity.raw(),
            m.fall_cap.raw(),
            m.air_speed.raw()
        ),
        (
            n.jump.raw(),
            n.gravity.raw(),
            n.fall_cap.raw(),
            n.air_speed.raw()
        )
    );
    // The same inputs from the same place carry both over the same path.
    for bits in [
        Input::SPACE,
        Input::SHIFT | Input::A,
        Input::SHIFT | Input::W,
    ] {
        let (mut r, mut c) = (seat(Class::Recruit), seat(Class::Champion));
        for _ in 0..40 {
            run(&mut r, 1, bits);
            run(&mut c, 1, bits);
            assert_eq!(r.players[0].pos, c.players[0].pos, "bits {bits:#x}");
        }
        assert!(
            r.players[0].pos != at(-6, 8),
            "the Recruit did not move on {bits:#x}"
        );
    }
}

//! The Recruit (`docs/world/first-hour/class-advancement.md`): a class of its
//! own, and exactly what a Champion with a Novice's kit was -- the stick, a
//! jump, a dodge and one click, the Champion's grid with the sword forced.

use sim::arena::ArenaId;
use sim::class::{ALL_CLASSES, KITTED, MOVERS, ROTATION};
use sim::input::Travel;
use sim::moves::{self, champion, recruit};
use sim::replay::Start;
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::MAX_PLAYERS;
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

/// A seat of `class` in bare hands.
fn bare(class: Class) -> World {
    carrying(class, None)
}

/// A seat of `class` with a weapon taken up (bare when `None`).
fn carrying(class: Class, weapon: Option<Weapon>) -> World {
    let mut w = seat(class);
    let mut kit = Carry::NONE;
    if let Some(weapon) = weapon {
        kit.take(Piece::Weapon(weapon)).unwrap();
    }
    w.players[0].kit = kit;
    w
}

#[test]
fn the_recruit_throws_the_sword_on_left_and_nothing_on_the_others() {
    let mut w = bare(Class::Recruit);
    run(&mut w, 3, 0);
    run(&mut w, 1, Input::LEFT);
    assert_eq!(
        w.players[0].action.attack_kind(),
        Some(champion::SWORD_GROUND)
    );
    for button in [Input::MIDDLE, Input::RIGHT] {
        let mut w = bare(Class::Recruit);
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

/// What a world did, a frame at a time, as one number: every position,
/// velocity, health, footing and action of seat 0 folded together.
fn fingerprint(w: &World, into: &mut u64) {
    let p = &w.players[0];
    let mut fold = |n: u64| *into = (*into ^ n).wrapping_mul(0x0000_0100_0000_01B3);
    for v in [p.pos, p.vel] {
        for c in [v.x, v.y, v.z] {
            fold(c.raw() as u32 as u64);
        }
    }
    fold(p.health as u32 as u64);
    fold(p.grounded as u64);
    for b in format!("{:?}", p.action).bytes() {
        fold(b as u64);
    }
}

/// The tape, played by a world a frame at a time; its fingerprint, and the
/// attacks it threw.
fn played(mut w: World) -> (u64, Vec<Option<u8>>) {
    let (mut print, mut kinds) = (0xCBF2_9CE4_8422_2325u64, Vec::new());
    for bits in tape() {
        w.advance([Input::looking_at(bits, 0, 0), Input::default()]);
        fingerprint(&w, &mut print);
        kinds.push(w.players[0].action.attack_kind());
    }
    (print, kinds)
}

fn threw(kinds: &[Option<u8>], kind: u8) -> bool {
    kinds.contains(&Some(kind))
}

/// **What the first hour played like before the Recruit was a class**: the
/// fingerprints of this tape, recorded from the line at ed449c023 -- where a
/// Novice was a Champion seat with a flag -- by playing the same tape in the
/// same worlds. A Recruit seat has to land on them to the last bit.
const BEFORE: [u64; 4] = [
    14747498719888210363,
    9220181355961110673,
    2426985049978982380,
    4337362923612611182,
];

#[test]
fn a_recruit_plays_as_the_novice_it_replaced_in_the_open() {
    // Bare hands: the sword, one swing in a rest, in the air, and the takeoff.
    let (print, kinds) = played(bare(Class::Recruit));
    assert!(threw(&kinds, champion::SWORD_GROUND));
    assert!(threw(&kinds, champion::AIR_SWORD));
    assert!(threw(&kinds, champion::RISING_CUT));
    assert_eq!(print, BEFORE[0], "bare hands");
    // A spear in hand: left is the spear's, with no rest, so the string runs.
    let (print, kinds) = played(carrying(Class::Recruit, Some(Weapon::Spear)));
    assert!(threw(&kinds, champion::link(0, champion::SPEAR)));
    assert!(threw(&kinds, champion::link(1, champion::SPEAR)));
    assert!(threw(&kinds, champion::AIR_SPEAR));
    assert_eq!(print, BEFORE[1], "a spear");
    // And a maul.
    let (print, kinds) = played(carrying(Class::Recruit, Some(Weapon::Maul)));
    assert!(threw(&kinds, champion::link(0, champion::HAMMER)));
    assert_eq!(print, BEFORE[2], "a maul");
}

/// The Underfall's start, as the game makes it: a seat that wakes with the
/// word, from either class it might have been started as.
fn underfall(class: Class) -> World {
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
}

#[test]
fn a_recruit_plays_as_the_novice_it_replaced_at_the_foot_of_the_underfall() {
    // Woken as the class it started as, or cast by the word, it is the same.
    for from in [Class::Champion, Class::Recruit] {
        let w = underfall(from);
        assert_eq!(w.players[0].class, Class::Recruit);
        let (print, _) = played(w);
        assert_eq!(print, BEFORE[3], "woken from a {}", from.name());
    }
}

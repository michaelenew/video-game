//! **A class with only some of its clicks** (`sim::salvage`,
//! `sim::moves::click_order`): the sieve, the order, what keeps the set, and
//! who is whole.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::input::Travel;
use sim::moves::{ALL_CLICKS, CLICK_LEFT, CLICK_MIDDLE, CLICK_RIGHT, click_order, first_clicks};
use sim::salvage::Carry;
use sim::state::World;
use sim::{Class, Fx, Input, V3};

const ONE_AND_TWO: [u8; 6] = [
    CLICK_LEFT,
    CLICK_MIDDLE,
    CLICK_RIGHT,
    CLICK_LEFT | CLICK_MIDDLE,
    CLICK_LEFT | CLICK_RIGHT,
    CLICK_MIDDLE | CLICK_RIGHT,
];

const EVERY_BUTTON: u16 = u16::MAX;

/// What a fighter with these clicks may send, written out here rather than
/// asked of the sim.
fn allowed(set: u8) -> u16 {
    let mut bits =
        Input::W | Input::A | Input::S | Input::D | Input::SPACE | Input::CROUCH | Input::SHIFT;
    for (click, button) in [
        (CLICK_LEFT, Input::LEFT),
        (CLICK_MIDDLE, Input::MIDDLE),
        (CLICK_RIGHT, Input::RIGHT),
    ] {
        if set & click != 0 {
            bits |= button;
        }
    }
    bits
}

struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

/// Every button, mashed and held, with a look that wanders about the dummy.
struct Masher {
    dice: Dice,
    bits: u16,
    pitch: i16,
    left: u32,
}

impl Masher {
    fn new(seed: u32) -> Masher {
        Masher {
            dice: Dice(seed | 1),
            bits: 0,
            pitch: 0,
            left: 0,
        }
    }

    fn next(&mut self, w: &World) -> (u16, u16, i16) {
        if self.left == 0 {
            // Short taps, and now and then a long hold.
            self.left = 1 + self.dice.next() % if self.dice.next() % 6 == 0 { 120 } else { 14 };
            let mut bits = (self.dice.next() & self.dice.next()) as u16;
            if self.dice.next() % 4 == 0 {
                bits |= (self.dice.next() as u16)
                    & (Input::LEFT | Input::RIGHT | Input::MIDDLE | Input::SPACE);
            }
            self.bits = bits & EVERY_BUTTON;
            self.pitch = (self.dice.next() % 5000) as i16 - 4000;
        }
        self.left -= 1;
        let d = w.players[1].pos.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        (self.bits, aim, self.pitch)
    }
}

/// A fighter of `class` and a dummy four metres off.
fn pair(class: Class, kit: Carry) -> World {
    let mut w = World::with_classes([class, Class::Champion]);
    w.players[0].kit = kit;
    w.players[1].pos = w.players[0]
        .pos
        .add(V3::new(Fx::from_int(4), Fx::ZERO, Fx::ZERO));
    w
}

fn keep_up(w: &mut World) {
    for p in w.players.iter_mut() {
        p.health = p.full_health();
    }
}

/// The world as it would hash if player one's kit were nobody's.
fn but_for_the_kit(w: &World) -> u64 {
    let mut w = w.clone();
    w.players[0].kit = Carry::NONE;
    w.state_checksum()
}

/// **Exactly the given clicks, and nothing else.** A fighter with a set,
/// pressing everything there is (and the ability's word), is bit for bit the
/// whole class pressing only the body's buttons and the given clicks. So no
/// other key, no other click and no pair of them does anything at all.
#[test]
fn a_set_with_everything_pressed_is_the_class_pressing_only_its_clicks() {
    for class in MOVERS {
        for set in ONE_AND_TWO {
            let mut some = pair(class, Carry::graduate(set));
            // (A one-handed Dual mage's bars are held short of the burn,
            // which a whole one's are not: she is compared with herself
            // pressing only her clicks.)
            let kit = if class == Class::DualMage && Carry::graduate(set).has_one_hand() {
                Carry::graduate(set)
            } else {
                Carry::NONE
            };
            let mut whole = pair(class, kit);
            let mut hands = Masher::new(0x51ed + set as u32 * 97 + class as u32 * 7);
            let mut began = 0;
            for frame in 0..6000u32 {
                let (bits, aim, pitch) = hands.next(&some);
                let mut mine = Input::looking_at(bits, aim, pitch);
                if frame % 211 == 0 {
                    mine = mine.travelling(Travel::ABILITY);
                }
                let theirs = Input::looking_at(bits & allowed(set), aim, pitch);
                let was = some.players[0].action.attack_kind();
                some.advance([mine, Input::default()]);
                whole.advance([theirs, Input::default()]);
                began += (was.is_none() && some.players[0].action.attack_kind().is_some()) as u32;
                keep_up(&mut some);
                keep_up(&mut whole);
                assert_eq!(
                    but_for_the_kit(&some),
                    but_for_the_kit(&whole),
                    "{} with set {set} at frame {frame}: {:?} against {:?}",
                    class.name(),
                    some.players[0].action,
                    whole.players[0].action,
                );
            }
            // A Reaver with only her send, say, begins few; none begins none.
            assert!(began > 0, "{} with set {set} never moved", class.name());
        }
    }
}

#[test]
fn a_fighter_with_no_click_given_begins_nothing() {
    for class in MOVERS {
        let mut w = pair(class, Carry::graduate(0));
        let mut hands = Masher::new(7 + class as u32);
        for _ in 0..3000 {
            let (bits, aim, pitch) = hands.next(&w);
            w.advance([Input::looking_at(bits, aim, pitch), Input::default()]);
            keep_up(&mut w);
            let p = &w.players[0];
            assert_eq!(p.action.attack_kind(), None, "{}", class.name());
        }
    }
}

#[test]
fn the_order_is_first_then_second_then_all() {
    for class in MOVERS {
        let [first, second] = click_order(class);
        // Each gift is a set, and no click is given twice.
        assert!(first != 0 && second != 0);
        assert_eq!(first & second, 0);
        let mut w = pair(class, Carry::graduate(0));
        w.give_click(0, 1);
        assert_eq!(w.players[0].kit.clicks(), first_clicks(class, 1));
        for _ in 0..3 {
            w.give_click(0, 2);
            assert_eq!(w.players[0].kit.clicks(), first | second);
        }
        // Giving an earlier one again takes nothing back.
        w.give_click(0, 1);
        assert_eq!(w.players[0].kit.clicks(), first | second);
        w.give_click(0, 3);
        assert_eq!(w.players[0].kit, Carry::GRADUATED);
        assert!(w.players[0].kit.is_whole());
        // A whole class and a Novice are given nothing.
        for kit in [Carry::NONE, Carry::novice()] {
            w.players[0].kit = kit;
            w.give_click(0, 2);
            assert_eq!(w.players[0].kit, kit);
        }
    }
}

#[test]
fn the_set_is_in_the_checksum_and_is_no_salve() {
    let sums: Vec<u64> = (0..=ALL_CLICKS)
        .map(|set| pair(Class::Champion, Carry::graduate(set)).state_checksum())
        .collect();
    for (i, a) in sums.iter().enumerate() {
        for b in &sums[i + 1..] {
            assert_ne!(a, b);
        }
    }
    for set in 0..=ALL_CLICKS {
        let k = Carry::graduate(set);
        assert_eq!((k.clicks(), k.salves()), (set, 0));
        assert!(k.is_graduated() && !k.is_novice());
        assert_eq!(k.kept_through_death(), k);
        // No mending from a pot that is a click.
        let mut w = pair(Class::Champion, k);
        w.players[0].health = 10;
        w.advance([Input::default().travelling(Travel::MEND), Input::default()]);
        assert_eq!((w.players[0].health, w.players[0].kit), (10, k));
    }
    assert_eq!(Carry::graduate(ALL_CLICKS), Carry::GRADUATED);
}

fn word(w: &mut World, travel: Travel) {
    w.advance([Input::default().travelling(travel), Input::default()]);
}

fn run(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::default(); 2]);
    }
}

const SET: Carry = Carry::graduate(CLICK_MIDDLE);

fn solo(arena: ArenaId) -> World {
    let mut w = World::arrive(
        [Class::Elementalist; 2],
        sim::valley::Journey::default(),
        arena,
        None,
        1,
    );
    w.players[1].health = 0;
    w.players[0].kit = SET;
    run(&mut w, 30);
    w
}

fn held(w: &World, when: &str) {
    assert_eq!(w.players[0].kit, SET, "{when}");
    assert_eq!(w.players[0].class, Class::Elementalist, "{when}");
}

#[test]
fn the_set_is_kept_through_death_restart_and_trips() {
    for arena in [sim::valley::START, sim::underfall::START] {
        let mut w = solo(arena);
        w.players[0].health = 0;
        run(&mut w, 600);
        assert!(w.players[0].health > 0, "woke again");
        held(&w, "death");
        word(&mut w, Travel::RESTART);
        held(&w, "restart");
        word(&mut w, Travel::VALLEY);
        held(&w, "the valley");
        let hall = sim::tutorial::for_class(Class::Elementalist)
            .expect("a hall")
            .arena;
        word(&mut w, Travel::arena(hall));
        run(&mut w, 30);
        held(&w, "a hall");
        word(&mut w, Travel::hunt(sim::species::SpeciesId::GNAWERS));
        held(&w, "a hunt");
    }
}

#[test]
fn the_set_is_kept_through_a_won_hunt() {
    let mut w = World::hunt_of([Class::Elementalist; 2], sim::species::SpeciesId::GNAWERS);
    w.players[1].health = 0;
    w.players[0].kit = SET;
    run(&mut w, 30);
    for i in 0..w.critters.len() {
        if w.critters[i].alive() {
            let hp = w.critters[i].health as i32;
            let (pack, critters) = (&mut w.pack, &mut w.critters);
            sim::pack::hurt(
                pack,
                critters,
                i,
                hp + 1,
                V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                Fx::ZERO,
                Fx::ZERO,
            );
        }
    }
    let mut won = false;
    for _ in 0..900 {
        run(&mut w, 1);
        won |= !matches!(w.phase, sim::state::Phase::Fighting);
        held(&w, "after the kill");
    }
    assert!(won, "the hunt was never won");
}

#[test]
fn the_set_is_kept_through_a_course_fall() {
    let course = sim::course::all().next().expect("a course");
    let mut w = World::versus_in([Class::Elementalist; 2], course.arena);
    w.players[0].kit = SET;
    run(&mut w, 30);
    w.players[0].pos.y = Fx::from_int(-200);
    run(&mut w, 120);
    assert!(w.players[0].pos.y > Fx::from_int(-100), "stood up again");
    held(&w, "a fall");
}

#[test]
fn the_set_is_kept_through_a_change_of_frame() {
    let mut w = solo(sim::valley::START);
    let was = w.map_origin();
    // Far down the road: the world moves into that place's coordinates.
    for (x, z) in [(400, 0), (0, 400), (-400, 0), (0, -400)] {
        if w.map_origin() != was {
            break;
        }
        let p = &mut w.players[0];
        p.pos = p
            .pos
            .add(V3::new(Fx::from_int(x), Fx::from_int(5), Fx::from_int(z)));
        run(&mut w, 120);
        held(&w, "a step away");
    }
    assert_ne!(w.map_origin(), was, "the frame never moved");
    held(&w, "a change of frame");
}

#[test]
fn a_class_taken_any_other_way_is_whole() {
    let mut w = solo(sim::valley::START);
    word(&mut w, Travel::class(0, Class::Champion));
    assert_eq!(w.players[0].kit, Carry::NONE, "a class change");
    for travel in [Travel::VERSUS] {
        let mut w = solo(sim::valley::START);
        word(&mut w, travel);
        assert_eq!(w.players[0].kit, Carry::NONE, "a match");
    }
    let mut w = pair(Class::DualMage, SET);
    w.seat_join(0, Class::DualMage);
    assert_eq!(w.players[0].kit, Carry::NONE, "a newcomer");
}

#[test]
fn the_developers_word_is_heard_only_by_a_developer() {
    for set in 0..=ALL_CLICKS {
        assert_eq!(
            Travel::clicks(set).destination(),
            Some(sim::input::Destination::Clicks(set))
        );
    }
    let mut play = pair(Class::BloodMage, Carry::NONE);
    word(&mut play, Travel::clicks(CLICK_LEFT));
    assert_eq!(play.players[0].kit, Carry::NONE);
    let mut dev = pair(Class::BloodMage, Carry::NONE).developer(true);
    word(&mut dev, Travel::clicks(CLICK_LEFT));
    assert_eq!(dev.players[0].kit, Carry::graduate(CLICK_LEFT));
    word(&mut dev, Travel::clicks(ALL_CLICKS));
    assert_eq!(dev.players[0].kit, Carry::GRADUATED);
}

/// The dark bar, the light bar and the health of player one.
fn meter(w: &World) -> (i32, i32, i32) {
    let p = &w.players[0];
    let (dark, light) = sim::dual::bars(p).expect("a Dual mage");
    (dark.to_int(), light.to_int(), p.health)
}

/// Tap `button` at nothing and at the dummy for `frames`, and hold it now and
/// then; the worst the bars were apart.
fn swing(w: &mut World, button: u16, frames: u32) -> i32 {
    let mut worst = 0;
    for f in 0..frames {
        let pressing = if (f / 600) % 2 == 0 {
            f % 30 < 2
        } else {
            f % 150 < 90
        };
        let d = w.players[1].pos.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let bits = if pressing { button } else { 0 };
        w.advance([Input::looking_at(bits, aim, -600), Input::default()]);
        w.players[1].health = w.players[1].full_health();
        // Within reach, wherever her hops took her.
        w.players[1].pos = w.players[0]
            .pos
            .add(V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO));
        worst = worst.max(sim::dual::gap(&w.players[0]).to_int());
    }
    worst
}

#[test]
fn a_dual_mage_with_one_hand_never_burns_herself() {
    let band = sim::tuning::meter_band();
    for (set, button) in [(CLICK_LEFT, Input::LEFT), (CLICK_RIGHT, Input::RIGHT)] {
        let mut w = pair(Class::DualMage, Carry::graduate(set));
        let full = w.players[0].health;
        let worst = swing(&mut w, button, 3600);
        assert_eq!(worst, band, "the bar rises, to the band and no further");
        assert_eq!(w.players[0].health, full);
    }
}

#[test]
fn the_second_hand_starts_no_fire_and_brings_the_whole_rules() {
    let band = sim::tuning::meter_band();
    // At whatever the bar stands at when the light hand arrives.
    for frames in [0, 40, 90, 200, 1800] {
        let mut w = pair(Class::DualMage, Carry::graduate(CLICK_LEFT));
        let full = w.players[0].health;
        swing(&mut w, Input::LEFT, frames);
        w.give_click(0, 2);
        for _ in 0..600 {
            run(&mut w, 1);
            assert_eq!(w.players[0].health, full, "after {frames}");
        }
    }
    // And with both she burns as ever, the dark hand alone.
    let mut w = pair(Class::DualMage, Carry::graduate(CLICK_LEFT | CLICK_RIGHT));
    let full = w.players[0].health;
    assert!(swing(&mut w, Input::LEFT, 3600) > band);
    assert!(meter(&w).2 < full);
}

/// **A whole Dual mage is as she was**: everything the one-handed rule could
/// touch, against the numbers the same hands made before it (bars apart past
/// the band, and burning).
#[test]
fn a_whole_dual_mage_is_as_before() {
    for kit in [Carry::NONE, Carry::GRADUATED] {
        let mut w = pair(Class::DualMage, kit);
        let full = w.players[0].health;
        let worst = swing(&mut w, Input::LEFT, 3600);
        let (dark, light, health) = meter(&w);
        assert_eq!(worst, sim::tuning::meter_max(), "{kit:?}");
        assert!(dark > light + sim::tuning::meter_band() || health < full);
        assert!(health < full);
    }
}

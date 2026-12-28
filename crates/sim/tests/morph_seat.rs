//! **The morph in the snapshot** (`sim::morph_seat`, systems lead,
//! `docs/world/systems/bytes-plan-morph.md`): what is hashed, what `advance`
//! does with a feed, a pickup, a set-down and the fighting seconds, and that
//! every value read back is held to the Oven's bounds.

use sim::appetite::{Lent, Virtue};
use sim::breed::cross::TrophyKind;
use sim::class::Class;
use sim::fixed::Fx;
use sim::input::{Input, Travel};
use sim::keep::{Item, LOOSE};
use sim::morph_seat::{BAG, MorphSeat};
use sim::species::SpeciesId;
use sim::state::World;
use sim::tuning as t;
use sim::valley::{self, ranges};

const TOOTH: Item = Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS);
const HORN: Item = Item::Trophy(TrophyKind::Horn, SpeciesId::HORNBACK);
const FEATHER: Item = Item::Trophy(TrophyKind::Feather, SpeciesId::GALEWING);

/// A valley place with a creature in it, one seat, a morph woken in seat 0.
/// **These tests are of the hunt rule** (it eats again after `MorphFight`
/// seconds fought), which ships at 0 -- every feeding counts: each pins the
/// knob to its old 30, the same in every test, as the process's.
fn range_of(s: SpeciesId) -> World {
    sim::oven::set_scalar(sim::oven::Scalar::MorphFight, 30);
    let r = ranges::RANGES.iter().find(|r| r.species == s).unwrap();
    let mut w = World::arrive(
        [Class::Champion],
        valley::Journey::default(),
        r.arena,
        Some(0),
        1,
    );
    w.loose = [None; LOOSE];
    w.wake_morph(0);
    w
}

fn idle() -> [Input; 1] {
    [Input::new(0)]
}

fn say(travel: Travel) -> [Input; 1] {
    [Input::new(0).travelling(travel)]
}

#[test]
fn a_world_with_no_morph_hashes_as_it_did_and_one_with_a_morph_does_not() {
    let mut w = World::new();
    let plain = w.checksum();
    // Anything in a seat that has no morph is not read.
    w.morphs[3].meals = 9;
    w.morphs[3].bag[0] = Some(TOOTH);
    assert_eq!(w.checksum(), plain);
    w.wake_morph(3);
    let woken = w.checksum();
    assert_ne!(woken, plain, "a morph is in the checksum");
    w.morphs[3].meals = 1;
    assert_ne!(w.checksum(), woken, "and what it has eaten");
    // What is only told, not decided, is not.
    let before = w.checksum();
    w.morphs[3].turned = 40;
    assert_eq!(w.checksum(), before);
}

#[test]
fn a_tie_in_what_it_has_eaten_goes_to_the_species_eaten_last() {
    let mut m = MorphSeat::wake(0);
    assert_eq!(m.leaning(), None);
    let eat = |m: &mut MorphSeat, item: Item| {
        assert!(m.put(item));
        m.appetite.fed = false; // hungry: the first meal is free
        m.feed(item, 0).expect("it eats");
    };
    eat(&mut m, TOOTH);
    eat(&mut m, HORN);
    // One of each: the horn was eaten last, so it leans toward the hornback
    // (the gnawers' lower id would have won a tie with no last).
    assert_eq!(m.leaning(), Some((SpeciesId::HORNBACK, 1)));
    eat(&mut m, TOOTH);
    assert_eq!(m.leaning(), Some((SpeciesId::GNAWERS, 2)), "ahead outright");
    eat(&mut m, HORN);
    assert_eq!(
        m.leaning(),
        Some((SpeciesId::HORNBACK, 2)),
        "level again: the one eaten last"
    );
    eat(&mut m, TOOTH);
    eat(&mut m, FEATHER);
    assert_eq!(
        m.leaning(),
        Some((SpeciesId::GNAWERS, 3)),
        "the last eaten is not tied for most, so it does not lead"
    );
}

#[test]
fn a_feed_names_an_item_and_the_bag_it_is_read_against_is_the_worlds() {
    let mut w = range_of(SpeciesId::MANTIS);
    assert!(w.put_in_bag(0, TOOTH));
    assert!(w.put_in_bag(0, HORN));
    // A part the seat does not carry: nothing happens, whatever was sent.
    w.advance(say(Travel::feed(FEATHER)));
    assert_eq!(w.morphs[0].meals, 0);
    assert_eq!(w.morphs[0].carried(), 2);
    assert!(w.morphs[0].lent.is_none());
    // One it carries: eaten, out of the bag, the virtue lent from this frame.
    w.advance(say(Travel::feed(HORN)));
    let m = w.morphs[0];
    assert_eq!(m.meals, 1);
    assert_eq!(m.items().collect::<Vec<_>>(), vec![TOOTH]);
    assert_eq!(m.lent.map(|l| l.virtue), Some(Virtue::Edge));
    assert!(m.appetite.fed && m.appetite.fought == 0);
    assert_eq!(m.morph.generation, 1);
    // Not hungry: asked again, it keeps the part.
    w.advance(say(Travel::feed(TOOTH)));
    assert_eq!(w.morphs[0].meals, 1);
    assert_eq!(w.morphs[0].carried(), 1);
}

#[test]
fn a_seat_with_no_morph_ignores_a_feed_and_a_set_down() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.morphs[0] = MorphSeat::NONE;
    w.advance(say(Travel::feed(TOOTH)));
    w.advance(say(Travel::set_down(TOOTH)));
    assert_eq!(w.morphs[0], MorphSeat::NONE);
    assert!(w.loose.iter().all(|l| l.is_none()));
}

#[test]
fn a_part_walked_onto_goes_into_the_bag_and_a_full_bag_leaves_it_lying() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.advance(idle());
    let here = w.players[0].pos;
    assert!(w.lay(TOOTH, here));
    w.advance(idle());
    assert_eq!(w.morphs[0].items().collect::<Vec<_>>(), vec![TOOTH]);
    assert!(w.loose.iter().all(|l| l.is_none()), "off the floor");
    assert_eq!(w.picked[0], Some(TOOTH), "and the game is told, as ever");
    // Fill it: the next part stays where it lies.
    while w.morphs[0].has_room() {
        assert!(w.put_in_bag(0, HORN));
    }
    assert_eq!(w.morphs[0].carried(), BAG);
    let here = w.players[0].pos;
    assert!(w.lay(FEATHER, here));
    w.advance(idle());
    assert_eq!(w.morphs[0].carried(), BAG);
    assert_eq!(w.loose.iter().flatten().count(), 1, "still on the floor");
    assert_eq!(w.picked[0], None);
}

#[test]
fn a_part_set_down_is_out_of_the_bag_and_not_picked_straight_up_again() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.advance(idle());
    assert!(w.put_in_bag(0, TOOTH));
    // Not carried: nothing.
    w.advance(say(Travel::set_down(HORN)));
    assert_eq!(w.morphs[0].carried(), 1);
    assert!(w.loose.iter().all(|l| l.is_none()));
    // Carried: on the floor ahead of the seat.
    w.advance(say(Travel::set_down(TOOTH)));
    assert_eq!(w.morphs[0].carried(), 0);
    let lying: Vec<_> = w.loose.iter().flatten().collect();
    assert_eq!(lying.len(), 1);
    assert_eq!(lying[0].item, TOOTH);
    for _ in 0..30 {
        w.advance(idle());
    }
    assert_eq!(w.morphs[0].carried(), 0, "it lies, and is not walked into");
    assert_eq!(w.loose.iter().flatten().count(), 1);
}

#[test]
fn fighting_seconds_are_counted_inside_advance_once_a_second() {
    let mut w = range_of(SpeciesId::MANTIS);
    // The morph has eaten once, so it waits on the hunt.
    w.morphs[0].appetite.ate();
    w.advance(idle());
    // A bleed the seat opened, bleeding the creature: its own at work in the
    // world while the creature loses health.
    {
        let m = w.monsters[0].as_mut().unwrap();
        m.bleeding = 600;
        m.bled_by = 0;
    }
    let start = w.frame;
    for _ in 0..240 {
        w.advance(idle());
    }
    let secs = w.morphs[0].appetite.fought;
    let elapsed = (w.frame - start) as i32;
    assert!(secs >= 2, "seconds were counted: {secs}");
    assert!(
        secs <= elapsed / 60 + 1,
        "one count a second at most: {secs} in {elapsed} frames"
    );
    // The same fight with somebody else's bleed is not this seat's blood.
    let mut w = range_of(SpeciesId::MANTIS);
    w.morphs[0].appetite.ate();
    w.advance(idle());
    {
        let m = w.monsters[0].as_mut().unwrap();
        m.bleeding = 600;
        m.bled_by = 1;
    }
    for _ in 0..240 {
        w.advance(idle());
    }
    assert_eq!(w.morphs[0].appetite.fought, 0);
}

#[test]
fn every_value_read_back_is_held_to_the_ovens_bounds() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.morphs[0].morph.growth = Fx::from_int(5);
    w.morphs[0].morph.tier = 200;
    w.morphs[0].appetite.fought = i32::MAX;
    w.morphs[0].lent = Some(Lent {
        virtue: Virtue::Ward,
        until: u32::MAX,
    });
    w.morphs[0].bag[2] = Some(TOOTH);
    w.advance(idle());
    let m = w.morphs[0];
    assert!(m.morph.growth <= Fx::ONE);
    assert!(m.morph.tier as i32 <= t::morph_stages());
    assert!(m.appetite.fought <= t::morph_fight());
    assert!(m.lent.unwrap().until <= w.frame + t::morph_virtue() as u32);
    assert_eq!(m.bag[0], Some(TOOTH), "a bag is packed to the front");
    assert_eq!(m.bag[2], None);
}

#[test]
fn a_ward_gives_back_a_share_of_a_hit_taken_inside_the_frame() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.advance(idle());
    w.morphs[0].lent = Some(Lent::of(TrophyKind::Plate, w.frame));
    // The frame the lend ends: the seat's health is whatever the world gave.
    let full = w.players[0].full_health();
    w.players[0].health = full;
    w.advance(idle());
    assert_eq!(w.morphs[0].turned, 0, "nothing hit it: nothing turned");
    // An old lend lapses.
    w.morphs[0].lent = Some(Lent {
        virtue: Virtue::Ward,
        until: w.frame,
    });
    w.advance(idle());
    assert!(w.morphs[0].lent.is_none(), "a lent virtue runs out");
}

#[test]
fn a_morph_replays_bit_for_bit() {
    let run = || {
        let mut w = range_of(SpeciesId::MANTIS);
        w.put_in_bag(0, TOOTH);
        w.put_in_bag(0, FEATHER);
        for f in 0..300u32 {
            let travel = match f {
                10 => Travel::feed(TOOTH),
                200 => Travel::set_down(FEATHER),
                _ => Travel::NONE,
            };
            w.advance(say(travel));
        }
        (w.checksum(), w.morphs[0])
    };
    assert_eq!(run(), run());
}

#[test]
fn a_word_wakes_the_morph_on_the_frame_it_arrives_and_only_once() {
    let r = ranges::RANGES
        .iter()
        .find(|r| r.species == SpeciesId::MANTIS)
        .unwrap();
    let mut w = World::arrive(
        [Class::Champion],
        valley::Journey::default(),
        r.arena,
        Some(0),
        1,
    );
    assert!(!w.morphs[0].has);
    w.advance(say(Travel::MORPH));
    assert!(w.morphs[0].has);
    assert!(w.put_in_bag(0, TOOTH));
    // A second word does not start it over.
    w.advance(say(Travel::MORPH));
    assert_eq!(w.morphs[0].carried(), 1);
}

/// **A morph is the seat's progress, kept through a restart and a trip**: the
/// journey's way (`restarted`, the valley word), with its stage, hunger, what
/// it ate, its bag and a lent Edge's clock; and through a change of frame.
#[test]
fn a_morph_survives_a_restart_a_valley_trip_and_a_change_of_frame() {
    let mut w = range_of(SpeciesId::MANTIS);
    w.put_in_bag(0, TOOTH);
    w.put_in_bag(0, HORN);
    w.advance(say(Travel::feed(HORN)));
    w.morphs[0].appetite.fought = 3;
    let m = w.morphs[0];
    assert!(m.lent.is_some() && m.meals == 1 && m.carried() == 1);
    for travel in [Travel::RESTART, Travel::VALLEY] {
        let mut t = w.clone();
        t.advance(say(travel));
        assert!(t.morphs[0].has, "{travel:?}");
        assert_eq!(t.morphs[0].meals, 1);
        assert_eq!(t.morphs[0].eaten, m.eaten);
        assert_eq!(t.morphs[0].bag, m.bag);
        assert_eq!(t.morphs[0].lent, m.lent);
        assert_eq!(t.morphs[0].morph.generation, m.morph.generation);
        assert_eq!(t.morphs[0].appetite, m.appetite);
    }
    // A change of frame moves positions; a morph holds none.
    let mut moved = w.clone();
    moved.shift(sim::math::V3::new(
        Fx::from_int(40),
        Fx::ZERO,
        Fx::from_int(-25),
    ));
    assert_eq!(moved.morphs, w.morphs);
}

/// **The wreck's parts are taken, never granted**: the word names nothing,
/// and the world finds the nearest part within reach, once each, only for a
/// seat with a morph and room, in the Underfall.
#[test]
fn a_take_word_finds_the_wreck_part_itself_and_a_forged_one_gets_nothing() {
    use sim::arena::ArenaId;
    use sim::morph_seat::WRECK;
    use sim::replay::Start;
    use sim::state::MAX_PLAYERS;
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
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
    let two = |travel: Travel| [Input::new(0).travelling(travel), Input::new(0)];
    // No morph: a take takes nothing, even beside a part.
    let origin = w.map_origin();
    let spots = sim::underfall::wreck::parts();
    w.players[0].pos = spots[4].sub(origin);
    let mut none = w.clone();
    none.advance(two(Travel::TAKE));
    assert_eq!(none.morphs[0].carried(), 0);
    w.wake_morph(0);
    // Far from every part: nothing.
    let mut far = w.clone();
    far.players[0].pos =
        spots[4]
            .sub(origin)
            .add(sim::math::V3::new(Fx::from_int(30), Fx::ZERO, Fx::ZERO));
    far.advance(two(Travel::TAKE));
    assert_eq!(far.morphs[0].carried(), 0);
    assert_eq!(far.morphs[0].taken, 0);
    // Beside the feather: the world puts the feather in the bag, once.
    w.advance(two(Travel::TAKE));
    assert_eq!(w.morphs[0].items().collect::<Vec<_>>(), vec![WRECK[4]]);
    assert_eq!(w.morphs[0].taken, 1 << 4);
    w.advance(two(Travel::TAKE));
    assert_eq!(w.morphs[0].carried(), 1, "a part is taken only once");
    // And it is in the checksum.
    let mut other = w.clone();
    other.morphs[0].taken = 0;
    assert_ne!(other.checksum(), w.checksum());
}

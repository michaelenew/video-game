//! Systems cut C, in the `World` (the bytes plan,
//! `docs/world/systems/bytes-plan-novice-kit.md`): the Novice's kit is six
//! bytes a seat that the sim itself keeps. It refuses a mend with no salve
//! and a take with nothing near, turns the armour's share of every wound in
//! whole numbers, presses the seat's buttons, and a seat with no kit is a
//! seat as it always was.

use sim::arena::ArenaId;
use sim::input::{Destination, Travel};
use sim::keep::Item;
use sim::replay::{Start, Tape, Unfed};
use sim::salvage::{Armour, Broke, Carry, Piece, Refused, WRECK, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::tuning as t;
use sim::{Class, Input, V3};

// ---------------------------------------------------------------------------
// The kit: pure
// ---------------------------------------------------------------------------

#[test]
fn a_kit_is_six_bytes() {
    assert_eq!(std::mem::size_of::<Carry>(), 6);
    assert!(!Carry::NONE.is_graduated());
    assert!(Carry::GRADUATED.is_graduated());
    assert_eq!(Carry::default(), Carry::NONE);
}

#[test]
fn a_seat_that_is_not_a_recruit_is_not_pressed() {
    // The class decides whose hands are pressed: a Champion's buttons all work
    // and its kit is untouched.
    let mut w = World::new();
    for _ in 0..8 {
        w.advance([
            Input::aimed(Input::MIDDLE | Input::SHIFT, 0),
            Input::default(),
        ]);
    }
    assert_eq!(w.players[0].kit, Carry::NONE);
    assert_eq!(
        w.players[0].action.attack_kind(),
        Some(sim::moves::champion::HAMMER_GROUND)
    );
}

#[test]
fn a_novice_has_one_click_and_nothing_else() {
    let mut c = Carry::NONE;
    let bits = c.press(0xFFFF);
    for gone in [Input::RIGHT, Input::MIDDLE, Input::SPECIAL, Input::MECHANIC] {
        assert_eq!(bits & gone, 0);
    }
    assert_ne!(bits & Input::LEFT, 0);
    assert_ne!(bits & Input::SPACE, 0);
}

#[test]
fn bare_hands_are_slow_and_a_weapon_is_not() {
    let mut c = Carry::NONE;
    let rest = t::salvage_hand_rest();
    let sent = (0..rest * 3)
        .filter(|_| c.press(Input::LEFT) & Input::LEFT != 0)
        .count();
    assert_eq!(sent, 3, "one swing in {rest} frames");
    let mut c = Carry::NONE;
    c.take(Piece::Weapon(Weapon::Spear)).unwrap();
    assert_eq!(c.press(Input::LEFT), Input::RIGHT);
    assert_eq!(c.press(Input::LEFT), Input::RIGHT);
    let mut c = Carry::NONE;
    c.take(Piece::Weapon(Weapon::Maul)).unwrap();
    assert_eq!(c.press(Input::LEFT), Input::MIDDLE);
}

#[test]
fn a_weapon_wears_by_blows_that_land_not_by_swings() {
    let mut c = Carry::NONE;
    c.take(Piece::Weapon(Weapon::Maul)).unwrap();
    for _ in 0..1000 {
        assert_eq!(c.press(Input::LEFT), Input::MIDDLE);
    }
    assert_eq!(c.weapon(), Some(Weapon::Maul), "whiffs cost nothing");
    let mut broke = None;
    for _ in 0..t::salvage_maul_blows() {
        broke = broke.or(c.landed_blow());
    }
    assert_eq!(broke, Some(Broke::Weapon(Weapon::Maul)));
    assert_eq!(c.weapon(), None);
    assert_eq!(c, Carry::NONE.kept_through_death(), "bare hands again");
}

#[test]
fn a_full_slot_is_set_down_and_the_kit_says_what_it_would_set_down() {
    let mut c = Carry::NONE;
    let spear = Piece::Weapon(Weapon::Spear);
    let maul = Piece::Weapon(Weapon::Maul);
    assert_eq!(c.would_set_down(maul), None);
    assert_eq!(c.take(spear), Ok(None));
    assert_eq!(c.would_set_down(maul), Some(spear));
    assert_eq!(c.take(maul), Ok(Some(spear)));
    assert_eq!(c.would_set_down(Piece::Salve), None);
}

#[test]
fn nobody_who_has_stepped_up_takes_anything() {
    let mut up = Carry::GRADUATED;
    assert_eq!(up.take(Piece::Salve), Err(Refused::NoKit));
    assert_eq!(up, Carry::GRADUATED);
    assert_eq!(Carry::NONE, Carry::default());
}

#[test]
fn mail_keeps_the_dodge_away_and_a_jerkin_does_not() {
    let mut c = Carry::NONE;
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    assert_ne!(c.press(Input::SHIFT) & Input::SHIFT, 0);
    c.press(0);
    assert_eq!(c.press(Input::SHIFT) & Input::SHIFT, 0);
    let mut c = Carry::NONE;
    c.take(Piece::Armour(Armour::Jerkin)).unwrap();
    c.press(Input::SHIFT);
    c.press(0);
    assert_ne!(c.press(Input::SHIFT) & Input::SHIFT, 0);
}

#[test]
fn salves_are_carried_up_to_a_number_and_do_not_lapse() {
    let mut c = Carry::NONE;
    for _ in 0..t::salvage_salve_carry() {
        assert_eq!(c.take(Piece::Salve), Ok(None));
    }
    assert_eq!(c.take(Piece::Salve), Err(Refused::Full));
    for _ in 0..100_000 {
        c.press(0);
    }
    assert_eq!(c.salves(), t::salvage_salve_carry());
    assert!(c.drink());
}

#[test]
fn the_words_are_words_and_not_a_credit() {
    assert_eq!(Travel::MEND.destination(), Some(Destination::Mend));
    assert_eq!(Travel::TAKE.destination(), Some(Destination::Take));
    assert_eq!(Travel::ABILITY.destination(), Some(Destination::Ability));
    assert!(
        ![Travel::MEND, Travel::TAKE, Travel::NOVICE, Travel::MORPH].contains(&Travel::ABILITY)
    );
    assert_eq!(Travel::NOVICE.destination(), Some(Destination::Novice));
    assert_ne!(Travel::MEND, Travel::TAKE);
    for s in sim::species::all() {
        let w = Travel::credit(s.id);
        assert_eq!(w.destination(), Some(Destination::Credit(s.id)));
        assert!(![Travel::MEND, Travel::TAKE, Travel::NOVICE].contains(&w));
    }
    // A high byte nobody knows is no word.
    assert_eq!(Travel(Travel::MEND.0 | 9 << 8).destination(), None);
}

// ---------------------------------------------------------------------------
// Armour: whole numbers, and gone when it is spent
// ---------------------------------------------------------------------------

#[test]
fn armour_turns_its_share_in_whole_numbers_rounded_down() {
    let mut c = Carry::NONE;
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    let share = c.worn() as i32;
    assert_eq!(share, t::salvage_mail_soak());
    for damage in [1, 3, 7, 33, 99, 100, 150] {
        let mut k = c;
        let (through, broke) = k.turn(damage);
        let turned = damage * share / 100;
        assert_eq!((through, broke), (damage - turned, None), "{damage}");
        assert_eq!(k.turned(), turned, "turned is counted from what was turned");
    }
    // Nothing, and less than nothing, turns nothing.
    let mut k = c;
    assert_eq!(k.turn(0), (0, None));
    assert_eq!(k.turn(-5), (-5, None));
    assert_eq!(k.turned(), 0);
    // No armour, nothing turned.
    let mut k = Carry::NONE;
    assert_eq!(k.turn(77), (77, None));
}

#[test]
fn armour_stops_when_it_is_spent_and_is_gone() {
    for (a, worth) in [
        (Armour::Jerkin, t::salvage_jerkin_worth()),
        (Armour::Mail, t::salvage_mail_worth()),
    ] {
        let mut c = Carry::NONE;
        c.take(Piece::Armour(a)).unwrap();
        let (mut turned, mut gone) = (0, None);
        let mut hits = 0;
        while c.armour().is_some() {
            let (through, broke) = c.turn(100);
            turned += 100 - through;
            gone = gone.or(broke);
            hits += 1;
            assert!(hits < 10_000);
        }
        assert_eq!(gone, Some(Broke::Armour(a)));
        assert_eq!(
            turned, worth,
            "it turned exactly what it was worth, no more"
        );
        // Spent: the next hit is whole.
        assert_eq!(c.turn(100), (100, None));
        assert_eq!(c.turned(), 0);
    }
}

/// Seat 0 swings at seat 1, which stands facing it. `armoured` gives seat 1
/// the kit before the swinging starts (a Novice's seat, by the word the tape
/// would carry, is a world the test builds both runs the same way).
fn swung_at(kit: Option<Carry>, hp: Option<i32>, frames: u32) -> World {
    let mut w = World::new();
    let wire = |a: u16, b: u16| [Input::aimed(a, 0), Input::aimed(b, 1 << 15)];
    for _ in 0..90 {
        w.advance(wire(Input::W, 0));
    }
    if let Some(k) = kit {
        w.players[1].kit = k;
    }
    if let Some(hp) = hp {
        w.players[1].health = hp;
    }
    for _ in 0..frames {
        w.advance(wire(Input::LEFT, 0));
    }
    w
}

fn mailed() -> Carry {
    let mut c = Carry::NONE;
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    c
}

#[test]
fn a_seat_with_no_kit_takes_exactly_the_damage_it_did_before() {
    // The same fight as the one before the kit was in the world: no kit is
    // `NONE`, and the damage through `wound` is the damage given.
    let full = World::new().players[1].full_health();
    let bare = swung_at(None, None, 40);
    assert!(bare.players[1].health < full, "the fixture lands no blow");
    assert_eq!(bare.players[1].kit, Carry::NONE);
    // A Novice with nothing on is a seat as bare as one with no kit, as far
    // as damage goes (its press differs, so it is not swinging back).
    let recruit = swung_at(Some(Carry::NONE), None, 40);
    assert_eq!(recruit.players[1].health, bare.players[1].health);
    // And a wound is what it is, a hit at a time.
    let mut p = World::new().players[1];
    let before = p.health;
    assert_eq!(p.wound(37), 37);
    assert_eq!(p.health, before - 37);
    assert_eq!(p.kit, Carry::NONE);
}

#[test]
fn a_self_cost_is_never_turned() {
    let mut p = World::new().players[1];
    p.kit = mailed();
    let before = p.health;
    p.spend_health(10);
    assert_eq!(p.kit.turned(), 0, "paying yourself is not a wound");
    assert!(p.health < before);
}

#[test]
fn armour_turns_its_share_of_a_hit_in_the_world() {
    let full = World::new().players[1].full_health();
    let bare = full - swung_at(None, None, 40).players[1].health;
    let w = swung_at(Some(mailed()), None, 40);
    let mail = full - w.players[1].health;
    assert!(bare > 0, "the fixture lands no blow");
    assert!(mail > 0 && mail < bare, "bare {bare}, in mail {mail}");
    // What it turned plus what got through is what the blows were.
    assert_eq!(mail + w.players[1].kit.turned(), bare);
}

#[test]
fn armour_turns_a_blow_that_would_have_killed() {
    let bare = swung_at(None, Some(40), 40).players[1].health;
    assert_eq!(bare, 0, "a blow should kill a fighter on 40");
    let mut c = Carry::NONE;
    c.take(Piece::Armour(Armour::Mail)).unwrap();
    let mail = swung_at(Some(c), Some(40), 40).players[1].health;
    assert!(mail > 0, "the armour turned none of it");
}

#[test]
fn armour_spent_in_the_world_is_gone_and_the_blows_then_land_whole() {
    let mut w = World::new();
    w.players[1].kit = mailed();
    let worth = t::salvage_mail_worth();
    let hit = worth / 3;
    let mut gone_at = None;
    let mut taken = 0;
    for n in 0..20 {
        w.players[1].health = w.players[1].full_health();
        let before = w.players[1].health;
        w.players[1].wound(hit);
        taken += before - w.players[1].health;
        if w.players[1].kit.armour().is_none() && gone_at.is_none() {
            gone_at = Some(n);
        }
    }
    assert!(gone_at.is_some(), "the mail never gave");
    // Every hit but the spent ones was cut; the last ones were whole.
    let all = hit * 20;
    assert_eq!(all - taken, worth, "turned exactly what it was worth");
}

// ---------------------------------------------------------------------------
// The word of the mend, and the salve in the pot
// ---------------------------------------------------------------------------

fn mended_world(hurt_to: i32, kit: Carry) -> World {
    let mut w = World::new();
    w.players[0].health = hurt_to;
    w.players[0].kit = kit;
    w
}

fn with_salves(n: i32) -> Carry {
    let mut c = Carry::NONE;
    for _ in 0..n {
        c.take(Piece::Salve).unwrap();
    }
    c
}

fn ask(travel: Travel) -> [Input; 2] {
    [Input::default().travelling(travel), Input::default()]
}

fn idle() -> [Input; 2] {
    [Input::default(); 2]
}

#[test]
fn a_forged_mend_with_no_salve_changes_nothing() {
    let full = World::new().players[0].full_health();
    // No kit at all, hurt: the word mends nothing and nothing else moves.
    let mut a = mended_world(full / 4, Carry::NONE);
    let mut b = a.clone();
    a.advance(ask(Travel::MEND));
    b.advance(idle());
    assert_eq!(a, b, "a seat with no kit was mended by a forged word");
    // A Novice with no salve, hurt: the same.
    let mut a = mended_world(full / 4, Carry::NONE);
    let mut b = a.clone();
    a.advance(ask(Travel::MEND));
    b.advance(idle());
    assert_eq!(a, b);
    // And the other seat cannot mend this one.
    let mut a = mended_world(full / 4, with_salves(2));
    let mut b = a.clone();
    a.advance([Input::default(), Input::default().travelling(Travel::MEND)]);
    b.advance(idle());
    assert_eq!(a, b);
}

#[test]
fn the_sim_spends_the_pot_and_mends_by_the_oven_and_no_further() {
    let heals = t::salvage_salve_heals();
    let full = World::new().players[0].full_health();
    // Missing more than a salve mends: it mends by that, and the pot goes.
    let mut w = mended_world(full - heals - 100, with_salves(2));
    w.advance(ask(Travel::MEND));
    assert_eq!(w.players[0].health, full - 100);
    assert_eq!(w.players[0].kit.salves(), 1);
    // Missing exactly half of it: taken, and capped at full.
    let half = heals * t::salvage_salve_floor() / 100;
    let mut w = mended_world(full - half, with_salves(1));
    w.advance(ask(Travel::MEND));
    assert_eq!(w.players[0].health, (full - half + heals).min(full));
    assert_eq!(w.players[0].kit.salves(), 0);
    // Missing a little less than half: refused, and the pot keeps.
    let mut w = mended_world(full - half + 1, with_salves(1));
    let b = w.clone();
    w.advance(ask(Travel::MEND));
    let mut b = b;
    b.advance(idle());
    assert_eq!(w, b);
    assert_eq!(w.players[0].kit.salves(), 1);
    // Whole: refused. Down: not stood up by a pot.
    let mut w = mended_world(full, with_salves(1));
    w.advance(ask(Travel::MEND));
    assert_eq!(w.players[0].kit.salves(), 1);
    let mut w = mended_world(0, with_salves(1));
    w.advance(ask(Travel::MEND));
    assert_eq!(w.players[0].health, 0);
    assert_eq!(w.players[0].kit.salves(), 1);
}

// ---------------------------------------------------------------------------
// The wreck, and Take
// ---------------------------------------------------------------------------

fn underfall() -> World {
    Start {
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
    .world()
}

fn woken() -> World {
    let mut w = underfall();
    w.advance(ask(Travel::NOVICE));
    w
}

fn gear(w: &World) -> Vec<Piece> {
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Gear(p) => Some(p),
            _ => None,
        })
        .collect()
}

#[test]
fn the_novice_wakes_in_the_wreck_once() {
    let w = woken();
    assert_eq!(w.players[0].class, Class::Recruit);
    assert_eq!(gear(&w).len(), WRECK.len());
    for piece in WRECK {
        assert!(gear(&w).contains(&piece), "{}", piece.name());
    }
    // A second word wakes nothing and lays nothing.
    let mut again = w.clone();
    again.advance(ask(Travel::NOVICE));
    let mut still = w.clone();
    still.advance(idle());
    assert_eq!(again, still);
    // Nobody else is a Recruit by it.
    assert_ne!(w.players[1].class, Class::Recruit);
    // Walking over a piece picks nothing up: it is taken with a word.
    let mut w = woken();
    let (_, at) = (0, w.loose.iter().flatten().next().unwrap().at);
    w.players[0].pos = at;
    for _ in 0..5 {
        w.advance(idle());
    }
    assert!(w.picked.iter().all(|p| p.is_none()));
    assert_eq!(gear(&w).len(), WRECK.len());
}

#[test]
fn a_recruit_is_given_no_wreck_by_a_word_elsewhere() {
    let mut w = World::new();
    w.advance(ask(Travel::NOVICE));
    assert_eq!(w.players[0].class, Class::Recruit);
    assert!(gear(&w).is_empty(), "a wreck lies only in the Underfall");
}

#[test]
fn a_take_with_nothing_near_is_refused() {
    // The spawn is far from every piece.
    let mut a = woken();
    assert!(a.piece_within_reach(0).is_none());
    let mut b = a.clone();
    a.advance(ask(Travel::TAKE));
    b.advance(idle());
    assert_eq!(a, b);
    // And a seat that is not a Recruit takes nothing even beside one.
    let mut c = woken();
    c.players[0].class = Class::Champion;
    let at = c.loose.iter().flatten().next().unwrap().at;
    c.players[0].pos = at;
    let mut d = c.clone();
    c.advance(ask(Travel::TAKE));
    d.advance(idle());
    assert_eq!(c.loose, d.loose);
    assert_eq!(c.players[0].kit, Carry::NONE);
}

#[test]
fn a_take_takes_the_nearest_and_a_full_slot_sets_the_old_piece_down() {
    let mut w = woken();
    let spot = |w: &World, p: Piece| {
        w.loose
            .iter()
            .flatten()
            .find(|l| l.item == Item::Gear(p))
            .unwrap()
            .at
    };
    let spear = Piece::Weapon(Weapon::Spear);
    let maul = Piece::Weapon(Weapon::Maul);
    w.players[0].pos = spot(&w, spear);
    assert_eq!(w.piece_within_reach(0).map(|(_, p)| p), Some(spear));
    w.advance(ask(Travel::TAKE));
    assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Spear));
    assert!(!gear(&w).contains(&spear));
    assert_eq!(gear(&w).len(), WRECK.len() - 1);
    // The maul, from where the spear was: the spear is set down underfoot.
    let feet = w.players[0].pos;
    w.players[0].pos = spot(&w, maul);
    let there = w.players[0].pos;
    w.advance(ask(Travel::TAKE));
    assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Maul));
    let set = w
        .loose
        .iter()
        .flatten()
        .find(|l| l.item == Item::Gear(spear))
        .expect("the spear is set down");
    assert_eq!(
        gear(&w).len(),
        WRECK.len() - 1,
        "a swap leaves as many lying"
    );
    assert!(set.at.x.sub(there.x).abs().raw() < 1 << 16);
    assert_ne!(set.at, feet);
}

#[test]
fn salves_are_taken_to_the_cap_and_then_left_lying() {
    let mut w = woken();
    let salve = w
        .loose
        .iter()
        .flatten()
        .find(|l| l.item == Item::Gear(Piece::Salve))
        .unwrap()
        .at;
    let cap = t::salvage_salve_carry();
    for _ in 0..cap + 1 {
        // Each stood beside a salve still lying.
        let at = w
            .loose
            .iter()
            .flatten()
            .find(|l| l.item == Item::Gear(Piece::Salve))
            .map_or(salve, |l| l.at);
        w.players[0].pos = at;
        w.advance(ask(Travel::TAKE));
    }
    assert_eq!(w.players[0].kit.salves(), cap);
    let left = gear(&w).iter().filter(|p| **p == Piece::Salve).count() as i32;
    assert_eq!(
        left,
        4 - cap,
        "the third was refused and stayed on the floor"
    );
}

// ---------------------------------------------------------------------------
// A walk: take, armour, mend; replayed bit for bit and from a rollback
// ---------------------------------------------------------------------------

fn turns_to(w: &World, at: V3) -> u16 {
    let p = w.players[0].pos;
    (sim::math::atan2_turns(at.z.sub(p.z), at.x.sub(p.x)).raw() & 0xFFFF) as u16
}

/// Walk seat 0 toward `at` until a piece is in reach, recording the wire.
fn walk_to(w: &mut World, tape: &mut Tape, at: V3) -> u32 {
    let mut n = 0;
    while w.piece_within_reach(0).is_none() && n < 900 {
        let aim = turns_to(w, at);
        let wire = [Input::aimed(Input::W, aim), Input::default()];
        tape.record(w.frame, wire);
        w.advance(wire);
        n += 1;
    }
    n
}

fn press(w: &mut World, tape: &mut Tape, travel: Travel) {
    let wire = [Input::default().travelling(travel), Input::default()];
    tape.record(w.frame, wire);
    w.advance(wire);
}

/// The scripted walk: wake, walk to the jerkin and take it, wait, ask for a
/// mend (refused: nothing held), and walk on to the salve beside it and take
/// it; ask again hurt, and get it.
fn the_walk(w: &mut World, tape: &mut Tape) {
    press(w, tape, Travel::NOVICE);
    let jerkin = w
        .loose
        .iter()
        .flatten()
        .find(|l| l.item == Item::Gear(Piece::Armour(Armour::Jerkin)))
        .unwrap()
        .at;
    let walked = walk_to(w, tape, jerkin);
    assert!(walked < 900, "never reached the jerkin");
    // Hold on the nearest piece: it may be a salve that is in reach first.
    press(w, tape, Travel::TAKE);
    press(w, tape, Travel::MEND);
    let salve = w
        .loose
        .iter()
        .flatten()
        .filter(|l| l.item == Item::Gear(Piece::Salve))
        .map(|l| l.at)
        .next()
        .unwrap();
    walk_to(w, tape, salve);
    press(w, tape, Travel::TAKE);
    for _ in 0..30 {
        let wire = [Input::default(), Input::default()];
        tape.record(w.frame, wire);
        w.advance(wire);
    }
}

#[test]
fn a_walk_with_take_and_mend_replays_bit_for_bit() {
    let mut w = underfall();
    let mut tape = Tape::begin(&w, "test");
    the_walk(&mut w, &mut tape);
    tape.finish(&w);
    assert_eq!(w.players[0].class, Class::Recruit);
    assert!(
        w.players[0].kit.armour().is_some() || w.players[0].kit.salves() > 0,
        "the walk took nothing"
    );
    // From the tape, through its text, as the replay binary does.
    let tape = Tape::from_text(&tape.to_text()).unwrap();
    let again = tape.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(tape.matched(&again), Some(true));
    assert_eq!(again.state_checksum(), w.state_checksum());
    assert_eq!(again, w);
    // And from a rolled-back snapshot, as the netcode does.
    let mut run = tape.world().unwrap();
    let mut snap = None;
    for (i, f) in tape.frames.iter().enumerate() {
        if i == 40 {
            snap = Some(run.clone());
        }
        run.advance(*f);
    }
    let mut v = snap.expect("the walk is longer than 40 frames");
    for g in &tape.frames[40..] {
        v.advance(*g);
    }
    assert_eq!(v, run);
    assert_eq!(v.state_checksum(), w.state_checksum());
}

/// Hurt seat 0 by blows from the world's own `wound`, at set frames, while
/// the same words are sent: armour turns each, a salve mends, a second is
/// refused, the mail is spent.
fn the_fight(w: &mut World) {
    w.advance(ask(Travel::NOVICE));
    w.players[0].kit.take(Piece::Armour(Armour::Mail)).unwrap();
    w.players[0].kit.take(Piece::Salve).unwrap();
    w.players[0].kit.take(Piece::Salve).unwrap();
    w.players[0].health = w.players[0].full_health();
    for n in 0..400u32 {
        if n % 11 == 3 {
            w.players[0].wound(40 + (n as i32 % 7));
        }
        let word = match n % 50 {
            20 | 21 => Travel::MEND,
            _ => Travel::NONE,
        };
        w.advance([
            Input::aimed(
                if n % 3 == 0 { Input::LEFT } else { Input::W },
                (n * 97) as u16,
            )
            .travelling(word),
            Input::default(),
        ]);
    }
}

#[test]
fn a_fight_in_armour_with_mends_replays_and_rolls_back() {
    let mut a = underfall();
    the_fight(&mut a);
    let mut b = underfall();
    the_fight(&mut b);
    assert_eq!(a, b);
    assert_eq!(a.state_checksum(), b.state_checksum());
    assert!(a.players[0].kit.turned() > 0 || a.players[0].kit.armour().is_none());
    // Rolled back: the snapshot taken partway, run on again.
    let mut c = underfall();
    c.advance(ask(Travel::NOVICE));
    c.players[0].kit.take(Piece::Armour(Armour::Mail)).unwrap();
    c.players[0].kit.take(Piece::Salve).unwrap();
    let snap = c.clone();
    let mut d = snap.clone();
    for n in 0..200u32 {
        let wire = [
            Input::aimed(Input::LEFT | Input::SHIFT, (n * 31) as u16).travelling(if n == 50 {
                Travel::MEND
            } else {
                Travel::NONE
            }),
            Input::default(),
        ];
        c.players[0].wound(((n % 5) * 20) as i32);
        c.advance(wire);
        if n == 100 {
            d = c.clone();
        }
    }
    // d is c as it was at frame 100; replay the rest from it.
    let mut e = d.clone();
    for n in 101..200u32 {
        let wire = [
            Input::aimed(Input::LEFT | Input::SHIFT, (n * 31) as u16).travelling(if n == 50 {
                Travel::MEND
            } else {
                Travel::NONE
            }),
            Input::default(),
        ];
        e.players[0].wound(((n % 5) * 20) as i32);
        e.advance(wire);
    }
    assert_eq!(e, c);
}

/// **Does the spear's wear go with the Recruit to Harrowgate?** (the fights
/// lead's question, 2027-01-02.) The road to the camp and a wake after defeat
/// both keep the kit through `kept_through_death` (`World::stand_on_camp_road`),
/// so: yes. Blows landed at the Underfall are still counted at the first
/// hunt, a spear that broke there is still gone, and a Recruit who never took
/// one arrives with bare hands (the poke).
#[test]
fn the_spears_wear_goes_to_the_first_hunt_and_an_empty_hand_stays_empty() {
    let mut c = Carry::NONE;
    c.take(Piece::Weapon(Weapon::Spear)).unwrap();
    let blows = t::salvage_spear_blows();
    for _ in 0..blows - 5 {
        assert_eq!(c.landed_blow(), None);
    }
    let there = c.kept_through_death();
    assert_eq!(there.weapon(), Some(Weapon::Spear), "it is carried");
    assert_eq!(there, c, "and so is its wear: {} of {blows}", blows - 5);
    let mut broke = None;
    let mut left = 0;
    let mut there = there;
    while broke.is_none() {
        broke = there.landed_blow();
        left += 1;
    }
    assert_eq!(left, 5, "five blows are all it has left at Harrowgate");
    assert_eq!(there.weapon(), None);
    assert_eq!(
        Carry::NONE.kept_through_death().weapon(),
        None,
        "nothing is given"
    );
}

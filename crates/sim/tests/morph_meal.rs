//! **A meal is something you can see** (the owner, 2026-12-19: "I also fed it
//! the brackenmaw trophy and nothing happened"): every part a creature
//! leaves, fed to a young morph and to a grown one, makes its drawn body
//! longer by a measured amount, is tallied (the knob and the colour the game
//! draws), and lends something; a bigger creature's part does more.

use sim::breed::build;
use sim::breed::cross::TrophyKind;
use sim::breed::morph::Morph;
use sim::breed::{Genome, archetypes};
use sim::fixed::Fx;
use sim::keep::{Item, part_of};
use sim::morph_seat::{MorphSeat, bulk_of};
use sim::species::{self, SpeciesId};

/// Every part there is: what each creature's kill leaves, and, for one in
/// the bred cast, what a won hunt drops. The dev packs leave nothing anybody
/// hunts.
fn every_part() -> Vec<(TrophyKind, SpeciesId)> {
    let mut out = Vec::new();
    for id in 0..species::COUNT as u8 {
        let s = SpeciesId(id);
        if species::lookup(s).is_none() || s == SpeciesId::GNATS || s == SpeciesId::SENTINEL {
            continue;
        }
        out.push((part_of(s), s));
        if let Some(g) = archetypes::of_species(s) {
            out.extend(archetypes::drops(g).into_iter().flatten().map(|k| (k, s)));
        }
    }
    out
}

/// Nose to rump as it is drawn, metres.
fn drawn(m: &Morph) -> f64 {
    build::body(&m.shown()).length.raw() as f64 / 65536.0
}

/// What it would be drawn as without the last meal's swelling.
fn unswelled(m: &Morph, heft: u8) -> f64 {
    drawn(&Morph { heft, ..*m })
}

fn young(egg: &Genome) -> MorphSeat {
    let mut s = MorphSeat::wake(0);
    s.morph.eat_egg(egg, 0);
    s
}

fn grown(egg: &Genome) -> MorphSeat {
    let mut s = young(egg);
    s.morph.growth = Fx::ONE;
    s
}

/// Eggs to start from: a small one, a middling one and the biggest there is.
fn starts() -> Vec<(&'static str, MorphSeat)> {
    let mut out = vec![("formless", MorphSeat::wake(0))];
    for s in [SpeciesId::GNAWERS, SpeciesId::MANTIS, SpeciesId::SIEGESHELL] {
        let g = archetypes::of_species(s).unwrap();
        out.push(("young", young(g)));
        out.push(("grown", grown(g)));
    }
    out
}

#[test]
fn every_part_fed_to_a_young_and_a_grown_morph_changes_its_body_and_lends() {
    for (k, s) in every_part() {
        for (what, mut seat) in starts() {
            let item = Item::Trophy(k, s);
            assert!(seat.put(item));
            let before = seat.morph;
            let meal = seat.feed(item, 100).expect("a hungry morph eats it");
            let after = seat.morph;
            let name = species::lookup(s).unwrap().slug();
            let gain = drawn(&after) / unswelled(&after, before.heft) - 1.0;
            assert!(
                gain >= 0.02,
                "{name} {k:?} on a {what} morph swells it by {gain}"
            );
            assert_ne!(
                before.shown(),
                after.shown(),
                "{name} {k:?} on a {what} morph changes its body"
            );
            assert_eq!(seat.eaten[s.0 as usize], 1, "its knob and colour");
            assert_eq!(seat.last, s.0);
            assert!(meal.virtue.is_some() && seat.lent.is_some(), "it lends");
        }
    }
}

#[test]
fn a_bigger_creatures_part_does_more_than_a_small_ones() {
    let ascending = [
        SpeciesId::GNAWERS,
        SpeciesId::BRACKENMAW,
        SpeciesId::SIEGESHELL,
    ];
    assert!(bulk_of(ascending[0]) < bulk_of(ascending[1]));
    assert!(bulk_of(ascending[1]) < bulk_of(ascending[2]));
    for (what, start) in starts() {
        let fed: Vec<Morph> = ascending
            .iter()
            .map(|&s| {
                let mut m = start.morph;
                m.eat_part(part_of(s), s, s);
                m
            })
            .collect();
        let swell: Vec<Fx> = fed.iter().map(|m| m.swell()).collect();
        assert!(
            swell[0] < swell[1] && swell[1] < swell[2],
            "{what}: {swell:?}"
        );
        // And on the body: the brackenmaw's claw, off a 5.5 m hunter, swells
        // the same drawn body further than a gnawer's tooth does. (Compared
        // as swelling: which limb or stance a part moves differs by part.)
        let gain: Vec<f64> = fed
            .iter()
            .map(|m| drawn(m) / unswelled(m, start.morph.heft))
            .collect();
        assert!(
            gain[0] + 0.02 < gain[1] && gain[1] + 0.02 < gain[2],
            "{what}: {gain:?}"
        );
    }
}

/// The case the owner found: the brackenmaw has no entry in the bred cast,
/// and its claw used to be eaten as nothing by a game's own morph.
#[test]
fn the_brackenmaws_claw_is_eaten_as_the_brackenmaws() {
    let (genome, own) = sim::morph_seat::donor_genome(SpeciesId::BRACKENMAW);
    assert!(own);
    assert_eq!(genome, &archetypes::BRACKENMAW);
    let mut m = Morph::hatch(&archetypes::GNAWER, 0);
    let before = m;
    let feeding = m.eat_part(
        TrophyKind::Claw,
        SpeciesId::BRACKENMAW,
        SpeciesId::BRACKENMAW,
    );
    assert!(!feeding.is_empty(), "its genome moves");
    assert_ne!(before.shown(), m.shown());
}

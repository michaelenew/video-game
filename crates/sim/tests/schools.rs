//! **The magic round's genes** (`docs/world/creatures/magic/design.md`):
//! a primary school, an accent, and the look each wears. The look is chosen
//! by one pure rule from the parts the body has; every look adds one
//! indicator part, and at most three a body; and the guard holds at every
//! extreme. Off, the genes add nothing.

use sim::breed::archetypes::{CAST, EXAMPLES, GNAWER};
use sim::breed::build;
use sim::breed::organ::{
    MAX_INDICATORS, Parts, Region, Regions, choose_look, indicator_count, indicators, look_fits,
};
use sim::breed::plan::{self, Fix};
use sim::breed::posture::posture;
use sim::breed::{Genome, MAX_TRUNK, Magic, Organ, School, Schools, bred};
use sim::fixed::Fx;

fn bases() -> Vec<(&'static str, Genome)> {
    CAST.iter()
        .map(|(_, n, g, _)| (*n, **g))
        .chain(EXAMPLES.iter().map(|(n, g)| (*n, **g)))
        .collect()
}

fn room() -> Parts {
    Parts::default()
}

// ---------------------------------------------------------------------------
// The one rule
// ---------------------------------------------------------------------------

#[test]
fn the_look_is_the_first_in_the_schools_order_the_body_has() {
    // Stone: a club tail, then digging limbs, strike limbs, a ridge, plates.
    let all = Parts {
        tail: true,
        club: true,
        dig: true,
        strike: true,
        plates: true,
        ..room()
    };
    let stone = |p: &Parts, avoid, second| choose_look(School::Stone, p, avoid, second);
    assert_eq!(stone(&all, Regions::NONE, false), Some(1), "the club");
    assert_eq!(stone(&all, Regions::NONE, true), Some(3), "then the spades");
    let no_club = Parts { club: false, ..all };
    assert_eq!(stone(&no_club, Regions::NONE, false), Some(3));
    let strike = Parts {
        tail: true,
        strike: true,
        ..room()
    };
    assert_eq!(stone(&strike, Regions::NONE, false), Some(0), "forelimbs");
    assert_eq!(
        stone(&strike, Regions::NONE, true),
        Some(2),
        "then the ridge"
    );
    // A body with nothing in particular still has a back.
    assert_eq!(stone(&room(), Regions::NONE, false), Some(2));
    assert_eq!(stone(&room(), Regions::NONE, true), Some(2), "no second");
    // Plates: the ridge first, plates second.
    let plated = Parts {
        plates: true,
        ..room()
    };
    assert_eq!(stone(&plated, Regions::NONE, true), Some(4));
    // A region that is taken is never chosen.
    let taken = Regions::NONE.with(Region::Tail);
    assert_eq!(stone(&all, taken, false), Some(3));
    let limbs = taken.with(Region::Limbs);
    assert_eq!(stone(&all, limbs, false), Some(2));
    // Fire: a throat sac on a forward head, then the tail, the crown, the
    // flanks; the gills are anybody's.
    let fire = |p: &Parts, second| choose_look(School::Fire, p, Regions::NONE, second);
    let drake = Parts {
        forward: true,
        tail: true,
        horns: true,
        ..room()
    };
    assert_eq!(fire(&drake, false), Some(0));
    assert_eq!(fire(&drake, true), Some(3));
    assert_eq!(fire(&room(), false), Some(4));
    // Air wants wings, a tail, a frill or a throat, and a body with none of
    // them is not for air.
    assert_eq!(
        choose_look(School::Air, &room(), Regions::NONE, false),
        None
    );
    let flier = Parts {
        wings: true,
        tail: true,
        ..room()
    };
    assert_eq!(
        choose_look(School::Air, &flier, Regions::NONE, false),
        Some(0)
    );
    assert_eq!(
        choose_look(School::Air, &flier, Regions::NONE, true),
        Some(2)
    );
    // Blood: a blade tail first.
    let blade = Parts {
        blade: true,
        tail: true,
        forward: true,
        ..room()
    };
    assert_eq!(
        choose_look(School::Blood, &blade, Regions::NONE, false),
        Some(3)
    );
    assert_eq!(
        choose_look(School::Blood, &blade, Regions::NONE, true),
        Some(1)
    );
    // Shadow: the tail before the legs.
    let shade = Parts {
        tail: true,
        walk: true,
        ..room()
    };
    assert_eq!(
        choose_look(School::Shadow, &shade, Regions::NONE, false),
        Some(2)
    );
    assert_eq!(
        choose_look(School::Shadow, &shade, Regions::NONE, true),
        Some(0)
    );
    // And no school is "none".
    assert_eq!(choose_look(School::None, &all, Regions::NONE, false), None);
}

#[test]
fn every_look_of_every_school_is_chosen_by_some_body() {
    // A look the order can never reach would be a look nobody sees.
    let mut seen = [[false; 5]; School::COUNT];
    let mut bodies: Vec<Parts> = bases().iter().map(|(_, g)| Parts::of(g)).collect();
    bodies.extend(bred::TABLE.iter().map(|b| Parts::of(&b.genome)));
    // The bodies the cast does not have: every combination of a few traits.
    for bits in 0u32..(1 << 12) {
        let b = |n: u32| bits & (1 << n) != 0;
        bodies.push(Parts {
            tail: b(0) || b(1),
            club: b(1),
            blade: b(2) && b(0),
            strike: b(3),
            walk: b(4),
            dig: b(5),
            fins: b(6),
            wings: b(7),
            plates: b(8),
            forward: b(9),
            neck: b(10),
            frill: b(11),
            ..room()
        });
    }
    for p in &bodies {
        for s in School::ALL {
            for second in [false, true] {
                if let Some(l) = choose_look(s, p, Regions::NONE, second) {
                    assert!(look_fits(s, l, p), "{s:?} look {l} does not hold");
                    seen[s.index()][l as usize] = true;
                }
            }
        }
    }
    for s in School::ALL {
        for (i, l) in s.looks().iter().enumerate() {
            assert!(seen[s.index()][i], "{s:?}: {} is never chosen", l.name);
            assert!(l.name.starts_with(&format!("look.{}.", s.name())));
        }
    }
}

#[test]
fn every_school_has_at_least_four_looks_in_the_designs_order() {
    let counts: Vec<usize> = School::ALL.iter().map(|s| s.looks().len()).collect();
    assert_eq!(counts, [0, 5, 5, 4, 5, 4, 5, 4, 4]);
    for s in School::ALL {
        // The order lists each look at most once.
        let mut seen = vec![];
        for (i, _) in s.order() {
            assert!(!seen.contains(i), "{s:?} lists look {i} twice");
            seen.push(*i);
        }
    }
    assert_eq!(School::of(Magic::Stone), School::Stone);
    assert_eq!(
        School::Shape.magic(),
        Magic::None,
        "shape conjures nothing yet"
    );
    for m in Magic::ALL {
        assert_eq!(School::of(m).magic(), m);
    }
}

// ---------------------------------------------------------------------------
// What a body wears
// ---------------------------------------------------------------------------

/// A genome given a primary and an accent, each with the look the rule picks
/// (the second choice if `second`), or `None` if a school has no room.
fn with_schools(g: &Genome, primary: School, accent: School, second: bool) -> Option<Genome> {
    let parts = Parts::of(g);
    let l0 = choose_look(primary, &parts, Regions::NONE, second)?;
    let r0 = primary.looks()[l0 as usize].region;
    let (accent, l1) = if accent == School::None || accent == primary {
        (School::None, 0)
    } else {
        match choose_look(accent, &parts, Regions::NONE.with(r0), false) {
            Some(l) => (accent, l),
            None => (School::None, 0),
        }
    };
    let mut h = *g;
    h.organ.schools = Schools::new(primary, accent, l0, l1);
    h.organ.magic = primary.magic();
    Some(h)
}

#[test]
fn a_body_wears_at_most_three_indicators_in_three_regions() {
    let mut worn = [0usize; MAX_INDICATORS + 1];
    for (_, g) in bases() {
        for p in School::ALL.iter().skip(1) {
            for a in School::ALL {
                for second in [false, true] {
                    let Some(h) = with_schools(&g, *p, a, second) else {
                        continue;
                    };
                    let parts = Parts::of(&h);
                    let ind = indicators(&h.organ.schools, &parts);
                    let n = indicator_count(&h.organ.schools, &parts);
                    assert!((1..=MAX_INDICATORS).contains(&n));
                    worn[n] += 1;
                    let mut regions = Regions::NONE;
                    for i in ind.iter().flatten() {
                        assert!(
                            !regions.has(i.look().region),
                            "{:?} + {:?}: two schools in one region",
                            p,
                            a
                        );
                        regions = regions.with(i.look().region);
                        assert!(i.school == *p || i.school == h.organ.schools.accent);
                    }
                    // The accent wears one; the primary two at most.
                    let acc = ind.iter().flatten().filter(|i| i.school != *p).count();
                    assert!(acc <= 1);
                }
            }
        }
    }
    assert!(worn[1] > 0 && worn[2] > 0 && worn[3] > 0, "{worn:?}");
}

#[test]
fn each_indicator_is_a_part_on_the_body_and_the_body_stands_as_it_stood() {
    let mut checked = 0;
    for (name, g) in bases() {
        for p in School::ALL.iter().skip(1) {
            let Some(h) = with_schools(&g, *p, School::Light, false) else {
                continue;
            };
            let parts = Parts::of(&h);
            let want = indicator_count(&h.organ.schools, &parts);
            let body = build::body(&h);
            let looks: Vec<&str> = body
                .parts()
                .iter()
                .map(|p| p.name)
                .filter(|n| n.starts_with("look."))
                .collect();
            assert_eq!(looks.len(), want, "{name} {p:?}: {looks:?}");
            for i in indicators(&h.organ.schools, &parts).iter().flatten() {
                assert!(looks.contains(&i.look().name), "{name} {p:?}");
            }
            // The indicator is a shell round a part: it never moves how the
            // body stands.
            let mut bare = h;
            bare.organ.schools = Schools::NONE;
            assert_eq!(posture(&h).root, posture(&bare).root, "{name} {p:?}");
            checked += 1;
        }
    }
    assert!(checked > 100, "{checked}");
}

// ---------------------------------------------------------------------------
// Off adds nothing
// ---------------------------------------------------------------------------

#[test]
fn schools_that_are_off_add_nothing_and_on_they_are_a_body() {
    for (name, g) in bases() {
        assert_eq!(g.organ.schools, Schools::NONE, "{name}");
        let mut c = g;
        c.organ.schools = Schools::new(School::None, School::Fire, 3, 3);
        assert_eq!(
            c.organ.schools,
            Schools::NONE,
            "no accent without a primary"
        );
        assert_eq!(c.fingerprint(), g.fingerprint(), "{name}");
        assert_eq!(c.body_fingerprint(), g.body_fingerprint(), "{name}");
        assert_eq!(plan::repair(&mut c).count, plan::repair(&mut { g }).count);
    }
    // An example of a kind of magic is still a kind of magic.
    let g = sim::breed::archetypes::SLABBER;
    assert_eq!(g.organ.primary(), School::Stone);
    assert_eq!(g.organ.schools, Schools::NONE);
    assert!(
        build::body(&g)
            .parts()
            .iter()
            .any(|p| p.name == "gland.stone")
    );
    let h = with_schools(&GNAWER, School::Stone, School::None, false).unwrap();
    assert_ne!(h.body_fingerprint(), GNAWER.body_fingerprint());
    assert_eq!(h.frame_fingerprint(), GNAWER.frame_fingerprint());
    let mut i = h;
    i.organ.schools = Schools::new(School::Stone, School::None, 1, 0);
    assert_ne!(
        i.body_fingerprint(),
        h.body_fingerprint(),
        "the look is in it"
    );
    let mut j = h;
    j.organ.schools = Schools::new(School::Stone, School::Fire, 2, 4);
    assert_ne!(j.body_fingerprint(), h.body_fingerprint(), "the accent is");
}

// ---------------------------------------------------------------------------
// Repair
// ---------------------------------------------------------------------------

#[test]
fn repair_settles_a_school_the_body_cannot_wear() {
    let h = with_schools(&GNAWER, School::Stone, School::None, false).unwrap();
    // The look it has is the ridge: the body has a back.
    // A tail club on a body with no tail is chosen again.
    let mut g = h;
    g.organ.schools = Schools::new(School::Stone, School::None, 1, 0);
    g.segments.tail = sim::breed::Tail::None;
    g.minors.tail_tip = sim::breed::TailTip::Plain;
    let fixes = plan::repair(&mut g);
    assert!(fixes.has(Fix::SchoolsSettled));
    assert!(look_fits(
        School::Stone,
        g.organ.schools.look_of(School::Stone),
        &Parts::of(&g)
    ));
    // Air with no room for any look is dropped, and the magic with it.
    let mut a = h;
    a.organ.schools = Schools::new(School::Air, School::None, 0, 0);
    a.organ.magic = Magic::Air;
    a.segments.tail = sim::breed::Tail::None;
    a.minors.tail_tip = sim::breed::TailTip::Plain;
    a.minors.crown = sim::breed::Crown::None;
    a.head = sim::breed::HeadKind::Low;
    assert!(plan::repair(&mut a).has(Fix::SchoolsSettled));
    assert_eq!(a.organ.schools, Schools::NONE);
    assert_eq!(a.organ.magic, Magic::None);
    // An accent that is the primary, or sits where it does, is moved or gone.
    let mut b = h;
    b.organ.schools = Schools::new(School::Stone, School::Stone, 2, 2);
    plan::repair(&mut b);
    assert_eq!(b.organ.accent(), School::None);
    let mut c = h;
    // Stone's ridge and blood's seams are both the back.
    c.organ.schools = Schools::new(School::Stone, School::Blood, 2, 0);
    plan::repair(&mut c);
    let parts = Parts::of(&c);
    let ind = indicators(&c.organ.schools, &parts);
    assert!(ind.iter().flatten().count() >= 1);
    // The conjured magic is the primary's, whatever was crossed in.
    let mut d = h;
    d.organ.magic = Magic::Fire;
    plan::repair(&mut d);
    assert_eq!(d.organ.magic, Magic::Stone);
    // A genome with schools off is left as it is, magic and all.
    let mut e = sim::breed::archetypes::EMBERER;
    assert_eq!(plan::repair(&mut e).count, 0);
    assert_eq!(e.organ.magic, Magic::Fire);
}

// ---------------------------------------------------------------------------
// The guard
// ---------------------------------------------------------------------------

/// **Every school and accent at the extremes**: on every creature at its
/// smallest and largest and with a trunk at its longest, with a glow,
/// repaired, the build drops nothing, and the schools add at most three
/// indicator parts to what the kind of magic already was, and no move, bone
/// or leg.
#[test]
fn every_school_with_an_accent_at_its_extremes_fits_its_caps() {
    let mut checked = 0;
    // The creature with its schools taken off comes round again for every
    // accent and every school of the same magic; it is counted once.
    let mut counted: std::collections::HashMap<Genome, build::Budget> = Default::default();
    for (name, base) in bases() {
        for trunk in [0u8, MAX_TRUNK as u8] {
            for size in [Fx::ZERO, Fx::ONE] {
                let mut b = base;
                b.form.trunk = trunk;
                b.sliders.size = size;
                b.organ = Organ {
                    glow: Fx::ONE,
                    ..Organ::NONE
                };
                plan::repair(&mut b);
                for (n, p) in School::ALL.iter().skip(1).enumerate() {
                    // No accent, and the next school round as the accent.
                    for a in [School::None, School::ALL[1 + (n + 3) % 8]] {
                        let Some(mut g) = with_schools(&b, *p, a, n % 2 == 1) else {
                            continue;
                        };
                        plan::repair(&mut g);
                        let got = build::budget(&g);
                        let mut legacy = g;
                        legacy.organ.schools = Schools::NONE;
                        let was = *counted
                            .entry(legacy)
                            .or_insert_with(|| build::budget(&legacy));
                        assert!(
                            !got.overflow,
                            "{name} trunk {trunk} size {size:?} {:?}: {got:?}",
                            g.organ
                        );
                        assert!(
                            got.bones == was.bones
                                && got.legs == was.legs
                                && got.moves == was.moves,
                            "{name} trunk {trunk} size {size:?} {:?}: a school changed more than parts: {got:?} {was:?}",
                            g.organ
                        );
                        assert!(
                            got.parts <= was.parts + MAX_INDICATORS,
                            "{name}: {got:?} {was:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 1500, "only {checked} bodies");
}

#[test]
fn the_baked_table_wears_what_it_says() {
    let mut magical = 0;
    for e in bred::TABLE {
        let g = &e.genome;
        if g.organ.primary() == School::None {
            assert_eq!(g.organ.schools, Schools::NONE);
            continue;
        }
        magical += 1;
        assert_ne!(g.organ.schools, Schools::NONE, "{}", e.description);
        assert_eq!(
            g.organ.magic,
            g.organ.primary().magic(),
            "{}",
            e.description
        );
        let parts = Parts::of(g);
        let n = indicator_count(&g.organ.schools, &parts);
        assert!((1..=MAX_INDICATORS).contains(&n), "{}", e.description);
        let body = build::body(g);
        let looks = body
            .parts()
            .iter()
            .filter(|p| p.name.starts_with("look."))
            .count();
        assert_eq!(looks, n, "{}", e.description);
        let mut bare = *g;
        bare.organ.schools = Schools::NONE;
        assert_eq!(posture(g).root, posture(&bare).root, "{}", e.description);
    }
    assert!(magical > 0, "no kind is magical");
}

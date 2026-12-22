//! The morph: an egg makes it young, every trophy is a generation you can
//! see, and a handful of one creature's trophies make it more like that
//! creature -- fast enough to read in a short session.

use sim::breed::archetypes::{self, CAST};
use sim::breed::cross::{self, TrophyKind};
use sim::breed::morph::{Line, Morph};
use sim::breed::plan;
use sim::breed::{Genome, Hide};
use sim::fixed::Fx;

fn cast(name: &str) -> Genome {
    *CAST.iter().find(|c| c.1 == name).unwrap().2
}

#[test]
fn an_egg_makes_it_that_creatures_young() {
    let mut m = Morph::hatch(&cast("Hornback"), 1);
    assert_eq!(m.genome, cast("Hornback"));
    assert!(m.growth < Fx::ONE);
    assert!(m.shown().sliders.size < m.genome.sliders.size);
    m.eat(TrophyKind::Feather, &cast("Galewing"));
    m.eat_egg(&cast("Mantis"), 3);
    assert_eq!(m.genome, cast("Mantis"));
    assert_eq!(m.generation, 0);
}

#[test]
fn every_trophy_changes_something_you_can_see() {
    for (_, egg, eg, _) in CAST {
        for (_, donor, dg, _) in CAST {
            if egg == donor {
                continue;
            }
            let Some(kind) = archetypes::drops(dg).into_iter().flatten().next() else {
                continue;
            };
            let mut m = Morph::hatch(eg, 7);
            for feed in 1..=3 {
                let before = m.genome;
                let fed = m.eat(kind, dg);
                // Unless it is already the donor in every part a trophy
                // can move, something shows.
                let same = !cross::visible(&before, dg);
                assert!(
                    fed.iter().next().is_some() || same,
                    "{egg} fed {}'s {kind:?}, feeding {feed}: nothing changed",
                    donor
                );
            }
            assert!(m.growth > Morph::hatch(eg, 7).growth);
        }
    }
}

#[test]
fn a_few_of_one_creatures_trophies_make_it_more_like_that_creature() {
    // Feathers on a Hornback: within six, most seeds fly or have a wing;
    // and its hide has gone over to feathers.
    let mut winged = 0;
    let mut feathered = 0;
    for seed in 0..20 {
        let mut m = Morph::hatch(&cast("Hornback"), seed as u8);
        for _ in 0..6 {
            m.eat(TrophyKind::Feather, &cast("Galewing"));
        }
        if m.genome.has_wings() {
            winged += 1;
        }
        if m.genome.minors.hide == Hide::Feathers {
            feathered += 1;
        }
    }
    assert!(winged >= 10, "{winged} of 20 grew wings in six feathers");
    assert!(feathered >= 15, "{feathered} of 20 took feathers");
}

#[test]
fn a_sandworms_trophies_make_a_digger() {
    let mut dug = 0;
    for seed in 0..20 {
        let mut m = Morph::hatch(&cast("Hornback"), seed as u8);
        for _ in 0..6 {
            // It takes the trait: spades, or burrowing outright. (A plate
            // also pulls the size toward a Sandmaw's, and a body grown past
            // three fifths keeps its spades without going under.)
            let fed = m.eat(TrophyKind::Plate, &cast("Sandmaw"));
            let spades = fed
                .iter()
                .any(|l| matches!(l, Line::Limb(_, sim::breed::Build::Spade, _)));
            if spades || fed.iter().any(|l| *l == Line::Burrows(true)) {
                dug += 1;
                break;
            }
        }
    }
    assert!(dug >= 10, "{dug} of 20 took to digging in six plates");
}

#[test]
fn a_morph_grows_as_it_eats_and_stays_a_creature() {
    let mut m = Morph::hatch(&cast("Ridgeback"), 3);
    let born = m.growth;
    let donors = ["Galewing", "Mantis", "Sandmaw", "Broodmother", "The Pair"];
    for k in 0..15 {
        let d = cast(donors[k % donors.len()]);
        let kind = archetypes::drops(&d).into_iter().flatten().next().unwrap();
        m.eat(kind, &d);
        // Every generation is a body that stands.
        let mut r = m.genome;
        assert_eq!(
            plan::repair(&mut r).count,
            0,
            "generation {} needs repair",
            m.generation
        );
    }
    assert_eq!(m.growth, Fx::ONE);
    assert!(born < Fx::ONE);
    assert_eq!(m.generation, 15);
}

#[test]
fn a_feeding_starts_from_the_body_as_it_is_now() {
    // Two morphs that came to the same body by different roads: one
    // hatched a Ridgeback and fed, the other hatched straight into what
    // the first became. Fed the same trophy, they become the same thing --
    // there is no ancestor, and no shape, a feeding remembers.
    let galewing = cast("Galewing");
    let mut fed = Morph::hatch(&cast("Ridgeback"), 2);
    fed.eat(TrophyKind::Feather, &galewing);
    fed.eat(TrophyKind::Feather, &galewing);
    let mut born = Morph::hatch(&fed.genome, 2);
    born.generation = fed.generation;
    let a = fed.eat(TrophyKind::Horn, &cast("Hornback"));
    let b = born.eat(TrophyKind::Horn, &cast("Hornback"));
    assert_eq!(fed.genome, born.genome);
    assert_eq!(a, b);
}

#[test]
fn fed_the_same_thing_its_size_only_closes_on_the_donors() {
    // From every creature toward every other: each feeding of the same
    // trophy moves the size toward the donor's or leaves it, never back.
    for (_, egg, eg, _) in CAST {
        for (_, donor, dg, _) in CAST {
            let Some(kind) = archetypes::drops(dg).into_iter().flatten().next() else {
                continue;
            };
            let mut m = Morph::hatch(eg, 0);
            let target = dg.sliders.size;
            for feed in 1..=8 {
                let gap = target.sub(m.genome.sliders.size).abs();
                m.eat(kind, dg);
                // A stage (cut H) is size added on purpose, once it is the
                // donor in every part there is: past the donor's, by design.
                if m.tier > 0 {
                    break;
                }
                let now = target.sub(m.genome.sliders.size).abs();
                assert!(
                    now <= gap,
                    "{egg} fed {donor}'s {kind:?}, feeding {feed}: size went from \
                     {gap:?} to {now:?} off the donor's"
                );
            }
        }
    }
}

#[test]
fn a_new_stance_comes_over_a_third_a_feeding() {
    // Broodmother sacs, then Ridgeback trophies: the sprawl gives way to
    // legs under the body, which flipped in one feeding and read as the
    // whole creature shrinking. Now it is drawn between the two.
    let (brood, ridge) = (cast("Broodmother"), cast("Ridgeback"));
    let kinds: Vec<_> = archetypes::drops(&ridge).into_iter().flatten().collect();
    let mut m = Morph::hatch(&cast("Ridgeback"), 0);
    for _ in 0..6 {
        m.eat(TrophyKind::Sac, &brood);
    }
    let mut shares = Vec::new();
    let mut from = None;
    for k in 0..12 {
        let before = m.genome.stance;
        m.eat(kinds[k % kinds.len()], &ridge);
        if m.genome.stance != before {
            from = Some(before);
            shares.clear();
        }
        if let Some(from) = from {
            shares.push(m.stance_blend().map(|(was, share)| {
                // Drawn from the body as it stood before the flip.
                assert_eq!(was.stance, from);
                share
            }));
        }
    }
    let flipped = from.is_some();
    assert!(flipped, "the Ridgeback's stance never came over");
    assert_eq!(
        &shares[..3],
        &[Some(Fx::ratio(1, 3)), Some(Fx::ratio(2, 3)), None],
        "{shares:?}"
    );
}

/// Systems morph cut H: a morph that has grown and become what it eats is
/// not done; each meal after passes a stage, until the Oven's last.
#[test]
fn a_grown_morph_that_has_nowhere_left_to_go_passes_stages() {
    let gnawer = cast("Gnawers");
    let mut m = Morph::hatch(&gnawer, 2);
    // Fed its own kind: nothing to graft, so growth, then stages.
    let mut stages = Vec::new();
    for _ in 0..16 {
        let fed = m.eat(TrophyKind::Tooth, &gnawer);
        if m.grown() {
            stages.push((m.tier, m.stage(), fed.iter().next().is_some()));
        }
    }
    assert_eq!(m.stage(), "ancient", "stages: {stages:?}");
    assert_eq!(m.tier as i32, sim::tuning::morph_stages());
    // Every meal that passed a stage said so: a size line.
    assert!(
        stages
            .iter()
            .filter(|s| s.0 > 0)
            .all(|s| s.2 || s.0 as i32 == sim::tuning::morph_stages()),
        "{stages:?}"
    );
    // An egg starts it over, young again.
    m.eat_egg(&gnawer, 1);
    assert_eq!((m.tier, m.stage()), (0, "young"));
}

#[test]
fn a_young_morph_is_not_staged() {
    let mut m = Morph::hatch(&cast("Gnawers"), 2);
    m.eat(TrophyKind::Tooth, &cast("Gnawers"));
    assert!(!m.grown());
    assert_eq!(m.tier, 0);
    assert_eq!(m.stage(), "young");
}

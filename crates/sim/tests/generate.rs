//! The creature generator's first proof: the score's three parts, the grid,
//! the search, and the baked table (`docs/world/creatures/generator/first-proof.md`).
//!
//! The one slow test, that the committed `src/breed/bred.rs` is what the
//! search writes, is `#[ignore]`d with its reason: it runs the whole search,
//! about two and a quarter minutes in release and many more in debug. Run it
//! with `cargo test --release -p sim --test generate -- --ignored`. The fast
//! test beside it checks every baked creature is still whole and still
//! scores what the table says, which is what catches a change to the
//! builder or the score that the table has not been rebaked for.

use sim::breed::archetypes::{
    ADDER, BORER, CARRIONER, CENTIPEDE, GECKO, GNAWER, LAKESTILT, LURKER, MOTES, MOTH, PADDLER,
    PILLBUG, RIDGEBACK, SKITTER, SPITTER,
};
use sim::breed::habitat::{
    self, Band, Cell, DOZEN, Feeding, GREAT_WOOD, Habitat, Mode, PLACES, RULES, UNDERFALL,
};
use sim::breed::search::{self, Config};
use sim::breed::shape::{self, MIN_APART, PLANS, Plan, Shape};
use sim::breed::{Burrow, Eyes, Fear, Genome, Medium, Tip, bred, build, plan};
use sim::fixed::Fx;

fn fx(n: i32, d: i32) -> Fx {
    Fx::ratio(n, d)
}

// ---------------------------------------------------------------------------
// The grid
// ---------------------------------------------------------------------------

#[test]
fn the_grid_has_a_hundred_and_fifty_distinct_cells() {
    let mut seen = [false; habitat::CELLS];
    for band in Band::ALL {
        for feeding in Feeding::ALL {
            for mode in Mode::ALL {
                let i = Cell {
                    band,
                    feeding,
                    mode,
                }
                .index();
                assert!(!seen[i], "two cells share index {i}");
                seen[i] = true;
            }
        }
    }
    assert!(seen.iter().all(|s| *s));
}

#[test]
fn the_examples_land_in_the_cells_their_genes_name() {
    assert_eq!(habitat::feeding(&CARRIONER), Feeding::Scavenge);
    assert_eq!(habitat::mode(&MOTES), Mode::Swarm);
    assert_eq!(habitat::mode(&SPITTER), Mode::Ranged);
    assert_eq!(habitat::mode(&LURKER), Mode::Ambush);
    assert_eq!(habitat::mode(&PILLBUG), Mode::Armour);
    assert_eq!(habitat::mode(&SKITTER), Mode::Flees);
    assert_eq!(habitat::mode(&GNAWER), Mode::Charge);
    let mut water = GNAWER;
    water.form.medium = Medium::Water;
    water.minors.jaw = sim::breed::Jaw::Grinder;
    water.sliders.aggression = fx(1, 10);
    assert_eq!(habitat::feeding(&water), Feeding::Filter);
}

#[test]
fn bands_follow_the_length_in_metres() {
    assert_eq!(Band::of_length(fx(1, 2)), Band::Tiny);
    assert_eq!(Band::of_length(fx(4, 5)), Band::Small);
    assert_eq!(Band::of_length(Fx::from_int(2)), Band::Medium);
    assert_eq!(Band::of_length(Fx::from_int(4)), Band::Large);
    assert_eq!(Band::of_length(Fx::from_int(9)), Band::Huge);
    // The smallest the builder makes is already a tiny one.
    let mut g = GNAWER;
    g.sliders.size = Fx::ZERO;
    assert_eq!(Band::of(&g), Band::Tiny);
}

// ---------------------------------------------------------------------------
// (a) Fits the place
// ---------------------------------------------------------------------------

fn dark_blind() -> Genome {
    let mut g = GNAWER;
    g.mind.senses.eyes = Eyes::None;
    g.mind.senses.vibration = true;
    g
}

fn day_sighted() -> Genome {
    let mut g = GNAWER;
    g.mind.senses.eyes = Eyes::Sharp;
    g
}

#[test]
fn senses_suit_the_light() {
    let blind = dark_blind();
    let eyed = day_sighted();
    assert!(
        habitat::fit(&blind, &UNDERFALL) > habitat::fit(&eyed, &UNDERFALL),
        "a blind creature that feels the floor suits the dark pit better than eyes that need light"
    );
    assert!(
        habitat::fit(&eyed, &GREAT_WOOD) > habitat::fit(&blind, &GREAT_WOOD),
        "eyes suit the lit wood better than a blind creature"
    );
    let mut dark_eyed = GNAWER;
    dark_eyed.mind.senses.eyes = Eyes::Sharp;
    dark_eyed.mind.senses.dark = true;
    assert!(
        habitat::perceives(&dark_eyed, false) > habitat::perceives(&eyed, false),
        "sight in the dark sees in the dark and ordinary eyes do not"
    );
    assert!(
        habitat::perceives(&dark_eyed, true) < habitat::perceives(&eyed, true),
        "and is blinded by light"
    );
}

#[test]
fn a_swimmer_needs_water() {
    let mut g = PADDLER;
    g.form.medium = Medium::Water;
    assert!(habitat::fit(&g, &UNDERFALL) > habitat::fit(&g, &GREAT_WOOD));
    let dry = habitat::terms(&g, &GREAT_WOOD);
    assert_eq!(dry[1].name, "water");
    assert_eq!(dry[1].value, Fx::ZERO, "a water-only body in a dry place");
}

#[test]
fn a_clinger_needs_walls_and_a_roof() {
    let flat = Habitat {
        height: Fx::ZERO,
        cover: Fx::ZERO,
        ..UNDERFALL
    };
    let g = GECKO;
    assert!(habitat::fit(&g, &UNDERFALL) > habitat::fit(&g, &flat));
    let t = habitat::terms(&g, &flat);
    assert_eq!(t[2].name, "grip");
    assert_eq!(t[2].value, Fx::ZERO);
    // A body that does not cling does not care.
    assert_eq!(habitat::terms(&GNAWER, &flat)[2].value, Fx::ONE);
}

#[test]
fn burrowing_suits_soft_footing() {
    let g = BORER;
    assert!(habitat::fit(&g, &GREAT_WOOD) > habitat::fit(&g, &UNDERFALL));
}

#[test]
fn a_glow_suits_the_dark_and_shyness_too() {
    let mut glow = GNAWER;
    glow.organ.glow = Fx::ONE;
    assert!(habitat::fit(&glow, &UNDERFALL) > habitat::fit(&glow, &GREAT_WOOD));
    let mut shy = GNAWER;
    shy.mind.shy = true;
    assert!(habitat::fit(&shy, &UNDERFALL) > habitat::fit(&shy, &GREAT_WOOD));
}

#[test]
fn size_suits_the_cover() {
    let mut big = GNAWER;
    big.sliders.size = fx(3, 5);
    let mut small = GNAWER;
    small.sliders.size = fx(1, 4);
    let tight = Habitat {
        cover: fx(95, 100),
        ..GREAT_WOOD
    };
    let tt = |g: &Genome| habitat::terms(g, &tight)[6];
    assert_eq!(tt(&small).name, "size");
    assert!(tt(&small).value > tt(&big).value);
}

#[test]
fn food_follows_where_it_is() {
    let carrion = CARRIONER;
    let t = |g: &Genome, h: &Habitat| habitat::terms(g, h)[7];
    assert_eq!(t(&carrion, &UNDERFALL).name, "food");
    assert!(
        t(&carrion, &UNDERFALL).value > t(&carrion, &GREAT_WOOD).value,
        "the Underfall has a carcass and the Wood has none"
    );
}

#[test]
fn a_magic_the_ground_has_not_got_is_a_little_out_of_place() {
    let mut g = GNAWER;
    g.organ.magic = sim::breed::Magic::Stone;
    assert!(habitat::fit(&g, &UNDERFALL) < habitat::fit(&GNAWER, &UNDERFALL));
    let stony = Habitat {
        magic: sim::breed::Magic::Stone,
        ..UNDERFALL
    };
    assert!(habitat::fit(&g, &stony) > habitat::fit(&g, &UNDERFALL));
    assert_eq!(UNDERFALL.magic, sim::breed::Magic::None);
    assert_eq!(GREAT_WOOD.magic, sim::breed::Magic::None);
}

// ---------------------------------------------------------------------------
// (b) Plausible
// ---------------------------------------------------------------------------

fn broken_by(g: &Genome, name: &str) -> bool {
    let i = RULES.iter().position(|r| r.name == name).expect("a rule");
    habitat::broken(g) & (1 << i) != 0
}

#[test]
fn every_rule_fires_on_the_combination_it_names_and_not_on_the_cast() {
    let mut filter = GNAWER;
    filter.form.medium = Medium::Water;
    filter.minors.jaw = sim::breed::Jaw::Grinder;
    filter.sliders.aggression = fx(1, 10);
    filter.organ.spit = true;
    let mut swarm = MOTES;
    swarm.sliders.size = fx(3, 10);
    let mut scav = CARRIONER;
    scav.sliders.aggression = fx(9, 10);
    let mut ball = PILLBUG;
    ball.form.medium = Medium::Water;
    let mut digger = BORER;
    digger.form.medium = Medium::Water;
    let mut giant = GECKO;
    giant.sliders.size = fx(3, 5);
    let mut finless = GNAWER;
    finless.form.medium = Medium::Water;
    let mut moth = MOTH;
    moth.mind.senses.eyes = Eyes::None;
    let mut shy = GNAWER;
    shy.mind.shy = true;
    shy.organ.glow = fx(1, 2);
    // Round 2's: a gene brings its body.
    let mut flat_clinger = GECKO;
    flat_clinger.limbs[sim::breed::Station::Hind.index()]
        .as_mut()
        .expect("a hind pair")
        .tip = Tip::Pad;
    let mut eel_less = GNAWER;
    eel_less.form.medium = Medium::Water;
    let wide_digger = BORER;
    let mut soft_ball = GNAWER;
    soft_ball.form.ball = true;
    let mut stub_giant = GNAWER;
    stub_giant.sliders.size = fx(7, 10);
    for p in stub_giant.limbs.iter_mut().flatten() {
        p.length = fx(1, 10);
    }
    let cases: [(&str, &Genome); 14] = [
        ("filter-hunter", &filter),
        ("huge-swarm", &swarm),
        ("scavenger-brawler", &scav),
        ("ball-swimmer", &ball),
        ("burrow-aloft", &digger),
        ("clinger-giant", &giant),
        ("finless-swimmer", &finless),
        ("blind-moth", &moth),
        ("shy-glower", &shy),
        ("clinger-body", &flat_clinger),
        ("swimmer-body", &eel_less),
        ("burrower-wide", &wide_digger),
        ("ball-body", &soft_ball),
        ("huge-legs", &stub_giant),
    ];
    assert_eq!(cases.len(), RULES.len(), "a rule with no test");
    for (name, g) in cases {
        assert!(broken_by(g, name), "{name} should fire");
        assert!(
            habitat::plausible(g) < sim::breed::plan::assess(g).plausibility,
            "{name} should cost plausibility"
        );
    }
    for (_, name, g, _) in sim::breed::archetypes::CAST {
        assert_eq!(habitat::broken(g), 0, "{name} breaks a rule");
        assert_eq!(habitat::tricks(g), 0);
    }
}

#[test]
fn a_pile_of_tricks_costs_and_a_few_do_not() {
    let mut g = GNAWER;
    g.mind.senses.eyes = Eyes::None;
    g.mind.senses.vibration = true;
    g.mind.ambush = true;
    assert!(habitat::tricks(&g) <= habitat::TRICKS_FREE);
    let base = plan::assess(&g).plausibility;
    assert_eq!(habitat::plausible(&g), base);
    g.mind.senses.hearing = true;
    g.mind.senses.smell = true;
    g.mind.scavenger = true;
    g.mind.fear = Fear::Flee;
    assert!(habitat::tricks(&g) > habitat::TRICKS_FREE);
    assert!(habitat::plausible(&g) < base);
}

#[test]
fn a_gene_brings_its_body_and_the_examples_that_show_it_are_not_broken_by_it() {
    // The rules are not against the gene: the example that shows it is clean
    // where its body is what the gene wants.
    assert!(
        !broken_by(&GECKO, "clinger-body"),
        "a low flat gecko with suckers"
    );
    assert!(
        !broken_by(&PADDLER, "swimmer-body"),
        "a finned paddler with a tail"
    );
    assert!(!broken_by(&ADDER, "burrower-wide"));
    assert!(!broken_by(&CENTIPEDE, "ball-body"));
    assert!(
        !broken_by(&PILLBUG, "ball-body"),
        "short, wide and armoured"
    );
    // An eel is a swimmer's body without fins.
    let mut eel = ADDER;
    eel.form.medium = Medium::Water;
    assert!(!broken_by(&eel, "swimmer-body"));
    // A huge body's legs match it.
    let mut giant = RIDGEBACK;
    giant.sliders.size = fx(7, 10);
    assert!(
        !broken_by(&giant, "huge-legs"),
        "a ridgeback's legs are long"
    );
}

#[test]
fn the_slab_is_penalised_and_the_ball_is_allowed_to_be_one() {
    let mut slab = PILLBUG;
    slab.form.ball = false;
    assert!(habitat::slab(&slab), "a wide box on stubby feet");
    assert!(!habitat::slab(&PILLBUG), "a ball is short and wide");
    assert!(!habitat::slab(&GNAWER));
    assert!(!habitat::slab(&GECKO), "a gecko is flat, not a box");
    let mut cured = slab;
    cured
        .limbs
        .iter_mut()
        .flatten()
        .for_each(|p| p.length = fx(2, 5));
    assert_eq!(
        habitat::plausible(&slab),
        habitat::plausible(&cured).min(habitat::plausible(&slab)),
        "a slab is never more plausible than the same body on legs"
    );
    assert!(!habitat::slab(&cured), "long legs are not stubby feet");
}

// ---------------------------------------------------------------------------
// (c) Fights and reads well
// ---------------------------------------------------------------------------

#[test]
fn the_cast_reads_and_a_kit_of_nothing_does_not() {
    for (_, name, g, _) in sim::breed::archetypes::CAST {
        let r = habitat::read_kit(g);
        assert!(r.damaging >= 1, "{name} has no damaging move");
        assert!(habitat::reads(g) > fx(1, 2), "{name} does not read");
    }
    let r = habitat::read_kit(&sim::breed::archetypes::RIDGEBACK);
    assert_eq!(r.reaction, Fx::ONE, "every tell is a human reaction long");
    let mut mute = GNAWER;
    mute.limbs = [None; 4];
    mute.stance = sim::breed::Stance::Limbless;
    mute.minors.jaw = sim::breed::Jaw::Grinder;
    mute.sliders.size = Fx::ZERO;
    if habitat::read_kit(&mute).damaging == 0 {
        assert!(habitat::reads(&mute) < fx(1, 2));
    }
}

#[test]
fn judging_asks_the_budget_first() {
    // `judge` is `None` exactly where `build::budget` says a bone, part or
    // move was dropped. The repair keeps every genome it is given within
    // the caps (`tests/breed.rs`), so the search's own count of rejections
    // is nought; what is checked here is that the two agree on the extremes
    // a trunk reaches.
    for n in [2u8, 7, 13] {
        let mut g = sim::breed::archetypes::CENTIPEDE;
        g.form.trunk = n;
        plan::repair(&mut g);
        assert_eq!(
            habitat::judge(&g).is_some(),
            !build::budget(&g).overflow,
            "{n} segments"
        );
    }
    assert!(habitat::judge(&sim::breed::archetypes::CENTIPEDE).is_some());
}

// ---------------------------------------------------------------------------
// Round 2: the variety term, the plans, the seeding, the reads
// ---------------------------------------------------------------------------

#[test]
fn a_near_copy_at_another_size_is_no_distance_from_what_it_copies() {
    let mut big = GNAWER;
    big.sliders.size = fx(3, 5);
    let (a, b) = (Shape::of(&GNAWER), Shape::of(&big));
    assert!(
        shape::distance(&a, &b) < MIN_APART,
        "same animal, another size"
    );
    assert_eq!(shape::distance(&a, &a), Fx::ZERO);
    for (x, y) in [
        (&GNAWER, &CENTIPEDE),
        (&GNAWER, &ADDER),
        (&GNAWER, &PILLBUG),
        (&GNAWER, &GECKO),
        (&GECKO, &PADDLER),
    ] {
        let d = shape::distance(&Shape::of(x), &Shape::of(y));
        assert!(d >= MIN_APART, "{d:?} is too near for two kinds of body");
        assert_eq!(
            d,
            shape::distance(&Shape::of(y), &Shape::of(x)),
            "symmetric"
        );
    }
}

#[test]
fn every_body_plan_is_one_the_archive_keeps_apart() {
    assert_eq!(PLANS, Plan::ALL.len());
    assert_eq!(Plan::of(&CENTIPEDE), Plan::Trunk);
    assert_eq!(Plan::of(&ADDER), Plan::Limbless);
    assert_eq!(Plan::of(&PILLBUG), Plan::Ball);
    assert_eq!(Plan::of(&GNAWER), Plan::Quad);
    let mut seen = [false; PLANS];
    for (_, _, g, _) in sim::breed::archetypes::CAST {
        seen[Plan::of(g).index()] = true;
    }
    for (_, g) in sim::breed::archetypes::EXAMPLES {
        seen[Plan::of(g).index()] = true;
    }
    assert!(
        seen.iter().filter(|s| **s).count() >= 6,
        "the seeds alone cover most of the plans"
    );
}

#[test]
fn no_two_of_a_dozen_are_near_copies_and_a_dozen_has_four_plans() {
    for (p, h) in PLACES.iter().enumerate() {
        let bred: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| e.place as usize == p && e.name.is_empty())
            .collect();
        for (i, a) in bred.iter().enumerate() {
            for b in &bred[i + 1..] {
                let d = shape::distance(&Shape::of(&a.genome), &Shape::of(&b.genome));
                assert!(
                    d >= MIN_APART,
                    "{}: `{}` and `{}` are {d:?} apart",
                    h.name,
                    a.description,
                    b.description
                );
            }
        }
        let mut plans: Vec<_> = bred.iter().map(|e| Plan::of(&e.genome)).collect();
        plans.sort();
        plans.dedup();
        assert!(
            plans.len() >= 4,
            "{}: only {} body plans",
            h.name,
            plans.len()
        );
        let armoured = bred
            .iter()
            .filter(|e| {
                matches!(
                    e.genome.minors.hide,
                    sim::breed::Hide::Shell | sim::breed::Hide::Plates
                )
            })
            .count();
        // The cap is on the choice of the rest; the asked-for cells come first.
        assert!(
            armoured <= search::ARMOUR_CAP.max(habitat::wants(p).len()),
            "{}: {armoured} armoured",
            h.name
        );
        for plan in Plan::ALL {
            let n = bred.iter().filter(|e| Plan::of(&e.genome) == plan).count();
            assert!(n <= search::PLAN_CAP, "{}: {n} {}s", h.name, plan.name());
        }
    }
}

#[test]
fn the_dozen_is_chosen_for_variety_not_just_for_score() {
    // A search small enough to run here: every entry a dozen holds is at
    // least MIN_APART from every other, whatever it scored.
    let out = search::run(&Config {
        seed: 11,
        rounds: 300,
    });
    for (p, place) in PLACES.iter().enumerate() {
        let mine: Vec<_> = out
            .entries
            .iter()
            .filter(|e| e.place == p && e.name.is_empty())
            .collect();
        for (i, a) in mine.iter().enumerate() {
            for b in &mine[i + 1..] {
                let d = shape::distance(&Shape::of(&a.genome), &Shape::of(&b.genome));
                assert!(
                    d >= MIN_APART,
                    "{}: `{}` / `{}`",
                    place.name,
                    a.description,
                    b.description
                );
            }
        }
    }
}

#[test]
fn every_example_seeds_the_search_and_the_armoured_cast_seeds_it_least() {
    let seeds = search::seeds();
    let weights = search::seed_weights(&seeds);
    assert_eq!(
        seeds.len(),
        sim::breed::archetypes::CAST.len() + sim::breed::archetypes::EXAMPLES.len()
    );
    let cast = sim::breed::archetypes::CAST.len();
    let example_weight = weights[cast];
    for (i, (name, _)) in sim::breed::archetypes::EXAMPLES.iter().enumerate() {
        assert_eq!(
            weights[cast + i],
            example_weight,
            "{name} is in play in full"
        );
    }
    let mut armoured = 0;
    for (i, (_, name, g, _)) in sim::breed::archetypes::CAST.iter().enumerate() {
        if matches!(
            g.minors.hide,
            sim::breed::Hide::Shell | sim::breed::Hide::Plates
        ) {
            assert!(weights[i] < example_weight, "{name} is armoured and capped");
            armoured += weights[i];
        } else {
            assert_eq!(weights[i], example_weight, "{name}");
        }
    }
    assert!(armoured > 0, "capped, not removed");
    let total: u32 = weights.iter().sum();
    assert!(
        armoured * 50 < total,
        "the armoured cast seeds under a fiftieth"
    );
}

#[test]
fn reads_discriminates_and_still_rewards_a_tell_a_human_can_react_to() {
    // It is not 1.00 for everything: the table's reads are spread.
    let mut lo = Fx::ONE;
    let mut hi = Fx::ZERO;
    for e in bred::TABLE {
        lo = lo.min(e.score().reads);
        hi = hi.max(e.score().reads);
    }
    assert!(hi.sub(lo) >= fx(1, 10), "reads spans {lo:?}..{hi:?}");
    // M1 is the heaviest part, and a cast member with a tell under a human
    // reaction loses it.
    let w = habitat::READS_WEIGHTS;
    assert!(w.iter().all(|x| *x <= w[0]));
    assert_eq!(w.iter().sum::<i32>(), 20);
    let quick = habitat::read_kit(&sim::breed::archetypes::MANTIS);
    assert!(
        quick.reaction < Fx::ONE,
        "the Mantis has tells under a human reaction"
    );
    assert_eq!(habitat::read_kit(&RIDGEBACK).reaction, Fx::ONE);
    // Silhouette: the cast is not distinct from itself; a trunk is.
    assert_eq!(habitat::read_kit(&RIDGEBACK).silhouette, Fx::ZERO);
    assert!(habitat::read_kit(&CENTIPEDE).silhouette > fx(9, 10));
    // Kit variety: a ridgeback's seven kinds across three deliveries is a
    // fuller kit than the Gnawers' swept six.
    let big = habitat::read_kit(&RIDGEBACK);
    let small = habitat::read_kit(&GNAWER);
    assert!(big.variety > small.variety);
    assert!(big.variety > fx(99, 100));
    // Telegraph spread: a kit with one tell has none.
    assert!(big.spread > fx(1, 2));
}

// ---------------------------------------------------------------------------
// The search
// ---------------------------------------------------------------------------

#[test]
fn the_search_is_deterministic() {
    let cfg = Config {
        seed: 7,
        rounds: 60,
    };
    let a = search::emit(&search::run(&cfg));
    let b = search::emit(&search::run(&cfg));
    assert_eq!(a, b, "the same seed gives the same table");
    let c = search::emit(&search::run(&Config { seed: 8, ..cfg }));
    assert_ne!(a, c, "another seed gives another one");
}

#[test]
fn what_the_search_keeps_stands_up_and_fits_the_caps() {
    let out = search::run(&Config {
        seed: 3,
        rounds: 200,
    });
    for e in &out.entries {
        assert!(!build::budget(&e.genome).overflow, "{}", e.description);
        if e.name.is_empty() {
            let mut again = e.genome;
            plan::repair(&mut again);
            assert_eq!(again, e.genome, "repair moved {}", e.description);
        }
    }
}

// ---------------------------------------------------------------------------
// The baked table
// ---------------------------------------------------------------------------

#[test]
fn the_table_has_a_dozen_a_place_and_two_stand_ins() {
    for (p, h) in PLACES.iter().enumerate() {
        let bred: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| e.place as usize == p && e.name.is_empty())
            .collect();
        assert_eq!(bred.len(), DOZEN, "{}", h.name);
        let wanted = bred.iter().filter(|e| !e.want.is_empty()).count();
        assert_eq!(
            wanted,
            habitat::wants(p).len(),
            "{}: a wanted cell is unfilled",
            h.name
        );
        let mut cells: Vec<_> = bred.iter().map(|e| e.cell.index()).collect();
        let n = cells.len();
        cells.sort();
        cells.dedup();
        assert!(cells.len() >= n - habitat::wants(p).len(), "{}", h.name);
    }
    let names: Vec<_> = bred::TABLE
        .iter()
        .map(|e| e.name)
        .filter(|n| !n.is_empty())
        .collect();
    assert_eq!(names, ["Lakestilts (stand-in)", "Brackenmaw (stand-in)"]);
}

#[test]
fn every_baked_creature_is_whole_and_scores_what_the_table_says() {
    for e in bred::TABLE {
        let g = &e.genome;
        assert!(!build::budget(g).overflow, "{}", e.description);
        if e.name.is_empty() {
            let mut again = *g;
            plan::repair(&mut again);
            assert_eq!(
                &again, g,
                "repair moves a baked creature: {}",
                e.description
            );
        }
        assert_eq!(habitat::cell_of(g), e.cell, "{}", e.description);
        let s = habitat::score(g, &PLACES[e.place as usize]).expect("within the caps");
        assert_eq!(
            s,
            e.score(),
            "{}: rebake with the generate bin",
            e.description
        );
        assert_eq!(search::describe(g), e.description);
    }
}

#[test]
fn the_stand_ins_are_the_two_the_game_has() {
    let l = &LAKESTILT;
    assert_eq!(l.form.medium, Medium::Both);
    assert_eq!(l.mind.fear, Fear::Flock);
    assert!(l.limbs.iter().flatten().all(|p| p.tip != Tip::Hoof));
    assert_eq!(BORER.form.burrow, Burrow::Always);
}

#[test]
#[ignore = "runs the whole search: about 2 min 15 s in release, many minutes in debug; run with --release -- --ignored"]
fn the_committed_table_is_what_the_search_writes() {
    let wanted = search::emit(&search::run(&search::CONFIG));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/breed/bred.rs");
    let have = std::fs::read_to_string(path).expect("bred.rs is readable");
    assert!(
        have == wanted,
        "src/breed/bred.rs is not what the search writes: \
         run `cargo run --release -p sim --bin generate` and commit it"
    );
}

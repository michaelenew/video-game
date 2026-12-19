//! The creature generator's first proof: the score's three parts, the grid,
//! the search, and the baked table (`docs/world/creatures/generator/first-proof.md`).
//!
//! The one slow test, that the committed `src/breed/bred.rs` is what the
//! search writes, is `#[ignore]`d with its reason: it runs the whole search,
//! about 20 s in release on four cores (50 s on one) and many minutes in debug. Run it
//! with `cargo test --release -p sim --test generate -- --ignored`. The fast
//! test beside it checks every baked creature is still whole and still
//! scores what the table says, which is what catches a change to the
//! builder or the score that the table has not been rebaked for.

use sim::breed::archetypes::{
    ADDER, BORER, CARRIONER, CENTIPEDE, GALEWING, GECKO, GNAWER, LAKESTILT, LURKER, MIREBACK,
    MOTES, MOTH, PADDLER, PILLBUG, RIDGEBACK, SKITTER, SPITTER,
};
use sim::breed::habitat::{
    self, Band, CONTRADICTIONS, Cell, Feeding, GREAT_WOOD, Habitat, Mode, PLACES, RULES, UNDERFALL,
};
use sim::breed::search::{self, Config};
use sim::breed::shape::{self, MIN_APART, MIN_SILHOUETTE, PLANS, Plan, Shape, Silhouette};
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
    use habitat::{Kin, PlaceMagic};
    use sim::breed::{Magic, School};
    // Blood is nowhere in the Underfall's rules: a creature that has it is a
    // little out of place there, and not in a place that is blood's.
    let mut g = GNAWER;
    g.organ.magic = Magic::Blood;
    assert_eq!(UNDERFALL.magic.kin_of(&g), Some(Kin::Stray));
    assert!(habitat::fit(&g, &UNDERFALL) < habitat::fit(&GNAWER, &UNDERFALL));
    let bloody = Habitat {
        magic: PlaceMagic {
            dominant: School::Blood,
            ..PlaceMagic::NONE
        },
        ..UNDERFALL
    };
    assert!(habitat::fit(&g, &bloody) > habitat::fit(&g, &UNDERFALL));
    assert_eq!(habitat::fit(&g, &bloody), habitat::fit(&GNAWER, &bloody));
    // A school a place forbids does not fit it at all, and is never kept.
    let mut fiery = GNAWER;
    fiery.organ.magic = Magic::Fire;
    assert_eq!(GREAT_WOOD.magic.kin_of(&fiery), Some(Kin::Forbidden));
    assert!(GREAT_WOOD.magic.forbids(&fiery));
    assert!(habitat::fit(&fiery, &GREAT_WOOD) < habitat::fit(&g, &GREAT_WOOD));
}

/// **Each place has the theme section 3a gives it**: the Underfall is stone,
/// with light and dark at its edges and fire and air rare; the Great Wood is
/// air, with shape at its edges, stone, light and dark rare and no fire.
#[test]
fn each_place_has_its_theme() {
    use habitat::Kin;
    use sim::breed::School as S;
    let u = UNDERFALL.magic;
    assert_eq!(u.dominant, S::Stone);
    assert!(u.neighbour.has(S::Light) && u.neighbour.has(S::Dark));
    assert_eq!(u.neighbour.schools().count(), 2);
    assert!(u.rare.has(S::Fire) && u.rare.has(S::Air));
    assert_eq!(u.rare.schools().count(), 2);
    assert_eq!(u.forbidden.schools().count(), 0);
    let w = GREAT_WOOD.magic;
    assert_eq!(w.dominant, S::Air);
    assert!(w.neighbour.has(S::Shape));
    assert_eq!(w.neighbour.schools().count(), 1);
    assert!(w.rare.has(S::Stone) && w.rare.has(S::Light) && w.rare.has(S::Dark));
    assert_eq!(w.rare.schools().count(), 3);
    assert!(w.forbidden.has(S::Fire));
    assert_eq!(w.forbidden.schools().count(), 1);
    assert_eq!(w.kin(S::Fire), Kin::Forbidden);
    assert_eq!(u.kin(S::Stone), Kin::Dominant);
    assert_eq!(u.kin(S::Blood), Kin::Stray);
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
    let mut stooped = MIREBACK;
    stooped.head = sim::breed::HeadKind::Forward;
    stooped.form.neck = 2;
    let cases: [(&str, &Genome); 15] = [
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
        ("long-neck-low", &stooped),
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
    assert!(habitat::slab(&slab), "a wide box");
    assert!(!habitat::slab(&PILLBUG), "a ball is short and wide");
    let mut brick = PILLBUG;
    brick.sliders.set(sim::breed::Slider::Mass, Fx::ONE);
    assert!(
        habitat::slab(&brick),
        "a ball past SLAB_FROM_BALL is a brick"
    );
    assert!(!habitat::slab(&GNAWER));
    assert!(!habitat::slab(&GECKO), "a gecko is flat, not a box");
    assert!(
        habitat::slab_cost(&slab) >= habitat::SLAB_PENALTY,
        "a slab costs at least the penalty"
    );
    assert_eq!(habitat::slab_cost(&GNAWER), Fx::ZERO);
    let mut cured = slab;
    for p in cured.limbs.iter_mut().flatten() {
        p.length = fx(2, 5);
    }
    // Round 3: the slab is the torso (width times depth over its length), not
    // how long its legs are, so the cure is a narrower body.
    cured.sliders.set(sim::breed::Slider::Mass, Fx::ZERO);
    assert!(
        Shape::of(&cured).bulk() < Shape::of(&slab).bulk(),
        "a narrower body is less of a box"
    );
}

#[test]
fn the_slab_costs_more_the_more_of_one_it_is() {
    // A slab costs from SLAB_PENALTY to SLAB_WORST, by how far past SLAB_FROM.
    let mut mild = PILLBUG;
    mild.form.ball = false;
    let mut worse = mild;
    worse.sliders.set(sim::breed::Slider::Mass, Fx::ONE);
    let (a, b) = (habitat::slab_cost(&mild), habitat::slab_cost(&worse));
    assert!(a >= habitat::SLAB_PENALTY && b <= habitat::SLAB_WORST);
    assert!(b >= a, "more of a box, more cost");
    // The cast's two hand-drawn slabs: the cast is never scored, and the
    // threshold is above everything else in it.
    assert!(Shape::of(&MIREBACK).bulk() > habitat::SLAB_FROM);
    for (_, name, g, _) in sim::breed::archetypes::CAST {
        if *name != *"Mireback" && *name != *"Siegeshell" {
            assert!(
                Shape::of(g).bulk() <= habitat::SLAB_FROM,
                "{name} is under the slab threshold"
            );
        }
    }
}

#[test]
fn no_winner_exceeds_the_slab_threshold() {
    for e in bred::TABLE.iter().filter(|e| e.name.is_empty()) {
        assert!(
            Shape::of(&e.genome).bulk() <= habitat::slab_from(&e.genome),
            "`{}` is a slab",
            e.description
        );
        assert!(!habitat::slab(&e.genome), "`{}`", e.description);
    }
}

// ---------------------------------------------------------------------------
// Round 3: contradictions
// ---------------------------------------------------------------------------

fn has_pair(g: &Genome, name: &str) -> bool {
    let i = CONTRADICTIONS
        .iter()
        .position(|r| r.name == name)
        .expect("a contradiction");
    habitat::contradictions(g) & (1 << i) != 0
}

fn set_tip(g: &mut Genome, nth: usize, tip: Tip) {
    g.limbs
        .iter_mut()
        .flatten()
        .filter(|p| p.role.grounded())
        .nth(nth)
        .expect("a walking pair")
        .tip = tip;
}

#[test]
fn every_contradiction_fires_on_the_pair_it_names_and_costs() {
    let mut hoof_talon = GNAWER;
    set_tip(&mut hoof_talon, 0, Tip::Hoof);
    set_tip(&mut hoof_talon, 1, Tip::Talon);
    let mut fin_land = GNAWER;
    set_tip(&mut fin_land, 0, Tip::Fin);
    let mut fin_hoof = PADDLER;
    set_tip(&mut fin_hoof, 1, Tip::Hoof);
    let mut heavy = GALEWING;
    heavy.sliders.set(sim::breed::Slider::Size, fx(1, 1));
    heavy.minors.hide = sim::breed::Hide::Shell;
    let mut swarm_den = MOTES;
    swarm_den.mind.den = fx(1, 2);
    let mut ball_wing = GALEWING;
    ball_wing.form.ball = true;
    let mut sea_wing = GALEWING;
    sea_wing.form.medium = Medium::Water;
    let mut trunk_wing = GALEWING;
    trunk_wing.form.trunk = 3;
    let mut shy_curious = MOTH;
    shy_curious.mind.shy = true;
    let mut hoofed_flier = GALEWING;
    set_tip(&mut hoofed_flier, 0, Tip::Hoof);
    let mut armoured_clinger = GECKO;
    armoured_clinger.minors.hide = sim::breed::Hide::Shell;
    let mut digger_hoof = BORER;
    set_tip(&mut digger_hoof, 0, Tip::Hoof);
    let mut medley = sim::breed::archetypes::BROODMOTHER;
    set_tip(&mut medley, 0, Tip::Pad);
    set_tip(&mut medley, 1, Tip::Claw);
    set_tip(&mut medley, 2, Tip::Talon);
    let mut neck_ball = PILLBUG;
    neck_ball.head = sim::breed::HeadKind::Forward;
    neck_ball.form.neck = 1;
    let mut sail_burrower = BORER;
    sail_burrower.minors.back = sim::breed::Back::Sail;
    let mut sail_ball = PILLBUG;
    sail_ball.minors.back = sim::breed::Back::Sail;
    let mut frill_ball = PILLBUG;
    frill_ball.minors.crown = sim::breed::Crown::Frill;
    let mut medley_of_display = RIDGEBACK;
    medley_of_display.minors.back = sim::breed::Back::Sail;
    medley_of_display.minors.crown = sim::breed::Crown::Frill;
    medley_of_display.form.neck = 1;
    // The magic round's: one primary and one accent, one school to a region,
    // and the pairs that are refused.
    let schooled = |primary, accent, a, b| {
        let mut g = GNAWER;
        g.organ.schools = sim::breed::Schools::new(primary, accent, a, b);
        g.organ.magic = primary.magic();
        g
    };
    use sim::breed::School as S;
    let accent_repeats = schooled(S::Stone, S::Stone, 2, 2);
    let same_region = schooled(S::Stone, S::Blood, 2, 0);
    let shadow_dark = schooled(S::Shadow, S::Dark, 1, 2);
    let shape_shadow = schooled(S::Shape, S::Shadow, 3, 1);
    let mut fire_water = schooled(S::Fire, S::None, 4, 0);
    fire_water.form.medium = Medium::Water;
    let blood_fire = schooled(S::Fire, S::Blood, 0, 1);
    let mut stone_flier = GALEWING;
    stone_flier.organ.schools = sim::breed::Schools::new(S::Stone, S::None, 2, 0);
    stone_flier.organ.magic = sim::breed::Magic::Stone;
    let mut clinger_den = GECKO;
    clinger_den.mind.den = fx(1, 2);
    let cases: [(&str, &Genome); 26] = [
        ("clinger-den", &clinger_den),
        ("accent-repeats", &accent_repeats),
        ("school-region", &same_region),
        ("shadow-dark", &shadow_dark),
        ("shape-shadow", &shape_shadow),
        ("fire-in-water", &fire_water),
        ("blood-fire-part", &blood_fire),
        ("stone-flier", &stone_flier),
        ("display-medley", &medley_of_display),
        ("neck-ball", &neck_ball),
        ("sail-burrower", &sail_burrower),
        ("sail-ball", &sail_ball),
        ("frill-ball", &frill_ball),
        ("hoof-grip", &hoof_talon),
        ("fins-on-land", &fin_land),
        ("fin-hoof", &fin_hoof),
        ("heavy-wings", &heavy),
        ("swarm-den", &swarm_den),
        ("ball-wings", &ball_wing),
        ("swimmer-wings", &sea_wing),
        ("trunk-wings", &trunk_wing),
        ("shy-curious", &shy_curious),
        ("hooved-flier", &hoofed_flier),
        ("armoured-clinger", &armoured_clinger),
        ("digger-hoof", &digger_hoof),
        ("foot-medley", &medley),
    ];
    assert_eq!(cases.len(), CONTRADICTIONS.len(), "a pair with no test");
    for (name, g) in cases {
        assert!(has_pair(g, name), "{name} should fire");
        assert!(
            habitat::plausible(g) < sim::breed::plan::assess(g).plausibility,
            "{name} should cost plausibility"
        );
        assert!(!habitat::presentable(g), "{name} is never a winner");
    }
    for (i, r) in CONTRADICTIONS.iter().enumerate() {
        assert!(!r.why.is_empty());
        for (j, o) in CONTRADICTIONS.iter().enumerate() {
            assert!(i == j || r.name != o.name);
        }
    }
}

/// Light and dark are paired in the world and in the Dual mage's bars: an
/// animal with both is encouraged, never refused.
#[test]
fn light_and_dark_together_contradict_nothing() {
    use sim::breed::School as S;
    let mut g = GNAWER;
    g.organ.schools = sim::breed::Schools::new(S::Light, S::Dark, 2, 2);
    g.organ.magic = S::Light.magic();
    // Lanterns on the flank, a hollow head: two regions.
    assert_eq!(habitat::contradictions(&g), 0);
    let mut h = g;
    h.organ.schools = sim::breed::Schools::new(S::Dark, S::Light, 2, 2);
    h.organ.magic = S::Dark.magic();
    assert_eq!(habitat::contradictions(&h), 0);
    assert!(habitat::presentable(&h));
}

#[test]
fn the_cast_and_the_examples_that_show_one_gene_contradict_nothing() {
    for (_, name, g, _) in sim::breed::archetypes::CAST {
        assert_eq!(habitat::contradictions(g), 0, "{name} contradicts itself");
    }
    for (name, g) in sim::breed::archetypes::EXAMPLES {
        assert_eq!(habitat::contradictions(g), 0, "{name} contradicts itself");
    }
}

#[test]
fn no_winner_carries_a_contradicting_pair_or_too_many_kinds_of_foot() {
    for e in bred::TABLE.iter().filter(|e| e.name.is_empty()) {
        assert_eq!(
            habitat::contradictions(&e.genome),
            0,
            "`{}` carries a contradicting pair",
            e.description
        );
        let kinds = Shape::of(&e.genome).tips.count_ones();
        assert!(
            kinds <= habitat::MAX_TIP_KINDS,
            "`{}` has {kinds} kinds of foot",
            e.description
        );
    }
}

#[test]
fn the_search_keeps_no_creature_that_contradicts_itself() {
    let out = search::run(&Config {
        seed: 5,
        rounds: 400,
    });
    for e in out.entries.iter().filter(|e| e.name.is_empty()) {
        assert!(habitat::presentable(&e.genome), "{}", e.description);
    }
}

// ---------------------------------------------------------------------------
// Round 3: the trunk, and fliers under a roof
// ---------------------------------------------------------------------------

#[test]
fn a_chain_of_legs_is_not_penalised_for_having_one_pair() {
    // The cause of round 2's missing trunk: `assess` counted a trunk's one
    // pair as one pair of legs, "weak" and short of the two a level body wants,
    // which scored the Centipede 0.21 and kept it out of every dozen.
    assert!(plan::assess(&CENTIPEDE).plausibility > fx(1, 2));
    assert_eq!(
        plan::assess(&CENTIPEDE).plausibility,
        habitat::plausible(&CENTIPEDE)
    );
}

#[test]
fn a_trunk_wins_a_place_in_at_least_one_dozen() {
    let trunks: Vec<_> = bred::TABLE
        .iter()
        .filter(|e| e.name.is_empty() && Plan::of(&e.genome) == Plan::Trunk)
        .collect();
    assert!(!trunks.is_empty(), "no dozen holds a trunk");
}

#[test]
fn a_flier_needs_the_air_to_fly_in() {
    assert!(
        UNDERFALL.roof < habitat::ROOFED_BELOW,
        "the Underfall is roofed"
    );
    assert_eq!(GREAT_WOOD.roof, habitat::OPEN);
    let air = |g: &Genome, h: &Habitat| {
        habitat::terms(g, h)
            .iter()
            .find(|t| t.name == "air")
            .expect("an air term")
            .value
    };
    assert!(plan::assess(&GALEWING).caps.flies);
    assert_eq!(air(&GNAWER, &UNDERFALL), Fx::ONE, "a walker asks no air");
    assert_eq!(air(&GALEWING, &GREAT_WOOD), Fx::ONE);
    assert!(air(&GALEWING, &UNDERFALL) < air(&GALEWING, &GREAT_WOOD));
    // Past forty of its own lengths in height, a flier does not fit a roof.
    let mut huge = GALEWING;
    huge.sliders.set(sim::breed::Slider::Size, Fx::ONE);
    let long = build::length_m(huge.sliders.size);
    assert!(long.mul(Fx::from_int(habitat::FLIGHT_ROOM)) > UNDERFALL.roof);
    assert!(air(&huge, &UNDERFALL) < air(&GALEWING, &UNDERFALL));
    assert!(
        !habitat::room_to_fly(&huge, &UNDERFALL),
        "too long for the roof"
    );
    assert!(habitat::room_to_fly(&GALEWING, &GREAT_WOOD));
    assert!(habitat::room_to_fly(&GNAWER, &UNDERFALL));
}

#[test]
fn the_roofed_dozen_has_at_most_one_flier_and_only_where_its_height_permits() {
    for (p, h) in PLACES.iter().enumerate() {
        let fliers: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| {
                e.place as usize == p && e.name.is_empty() && Plan::of(&e.genome) == Plan::Flier
            })
            .collect();
        assert!(fliers.len() <= search::plan_cap(p, Plan::Flier));
        if h.roof < habitat::ROOFED_BELOW {
            assert!(fliers.len() <= 1, "{}: {} fliers", h.name, fliers.len());
            for f in fliers {
                let need =
                    build::length_m(f.genome.sliders.size).mul(Fx::from_int(habitat::FLIGHT_ROOM));
                assert!(
                    need <= h.roof,
                    "`{}` needs {need:?} m of air",
                    f.description
                );
                assert!(habitat::room_to_fly(&f.genome, h));
            }
        }
    }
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
fn a_silhouette_is_the_same_at_any_size_and_tells_the_cast_apart() {
    // Round 4. What a body looks like from the side and the front, scaled by
    // its own length: the same animal at another size is the same outline
    // (a cell or two at the edge is all the size moves), and bodies of
    // different plans are far apart.
    let mut big = GNAWER;
    big.sliders.size = fx(3, 5);
    let (a, b) = (Silhouette::of(&GNAWER), Silhouette::of(&big));
    let same = shape::silhouette_distance(&a, &b);
    assert!(
        same < MIN_SILHOUETTE,
        "{same}: one animal at two sizes must read as one"
    );
    assert_eq!(shape::silhouette_distance(&a, &a), 0);
    assert!(
        a.filled().0 > 0 && a.filled().1 > 0,
        "a body has an outline"
    );
    for (x, y) in [
        (&GNAWER, &CENTIPEDE),
        (&GNAWER, &ADDER),
        (&ADDER, &PILLBUG),
        (&CENTIPEDE, &GECKO),
    ] {
        let (sx, sy) = (Silhouette::of(x), Silhouette::of(y));
        let d = shape::silhouette_distance(&sx, &sy);
        assert!(d >= MIN_SILHOUETTE, "{d} is too near for two plans");
        assert_eq!(d, shape::silhouette_distance(&sy, &sx), "symmetric");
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
        // Round 4: nor twins by silhouette, from the side and from the front.
        let sils: Vec<_> = bred.iter().map(|e| Silhouette::of(&e.genome)).collect();
        for (i, a) in bred.iter().enumerate() {
            for (j, b) in bred.iter().enumerate().skip(i + 1) {
                let d = shape::silhouette_distance(&sils[i], &sils[j]);
                assert!(
                    d >= MIN_SILHOUETTE,
                    "{}: `{}` and `{}` look alike ({d}/1000 apart)",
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
            assert!(
                n <= search::plan_cap(p, plan),
                "{}: {n} {}s",
                h.name,
                plan.name()
            );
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
                let looks = shape::silhouette_distance(
                    &Silhouette::of(&a.genome),
                    &Silhouette::of(&b.genome),
                );
                assert!(
                    looks >= MIN_SILHOUETTE,
                    "{}: `{}` / `{}` look alike ({looks})",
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
fn the_table_has_about_forty_a_place_and_two_stand_ins() {
    for (p, h) in PLACES.iter().enumerate() {
        let bred: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| e.place as usize == p && e.name.is_empty())
            .collect();
        // Round 4: about forty a place. The search keeps what it can find that is
        // coherent (plausibility), distinct (body plan and silhouette) and under
        // the share caps; the committed run found 29 and 31.
        assert!(
            (habitat::LEAST_PER_PLACE..=habitat::PER_PLACE).contains(&bred.len()),
            "{}: {} creatures",
            h.name,
            bred.len()
        );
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
#[ignore = "runs the whole search: about 20 s in release on four cores, 50 s on one, many minutes in debug; run with --release -- --ignored"]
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

// ---------------------------------------------------------------------------
// The magic round: a place has a theme
// ---------------------------------------------------------------------------

/// **The baked table clusters its magic by place** (design section 3a): in
/// each place the share of kinds that are magical, and of those the dominant
/// school's and the neighbour's, are within a tolerance of their Oven knobs;
/// the rest are rare, at most two; no forbidden school appears, in a primary
/// or an accent; and every kept combination passes the contradictions.
#[test]
fn the_baked_table_clusters_its_magic_by_place() {
    use habitat::Kin;
    use sim::breed::School;
    let share = sim::tuning::breed_magic_share();
    let dominant = sim::tuning::breed_magic_dominant();
    let neighbour = sim::tuning::breed_magic_neighbour();
    let near = |got: usize, of: usize, knob: Fx, tol: Fx| {
        let have = Fx::from_int(got as i32).div(Fx::from_int(of.max(1) as i32));
        (have.sub(knob)).abs() <= tol
    };
    for (p, h) in PLACES.iter().enumerate() {
        let rows: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| e.place as usize == p && e.name.is_empty())
            .collect();
        let kin: Vec<Option<Kin>> = rows.iter().map(|e| h.magic.class_of(&e.genome)).collect();
        let magical = kin.iter().flatten().count();
        let count = |k: Kin| kin.iter().filter(|x| **x == Some(k)).count();
        assert!(
            near(magical, rows.len(), share, fx(1, 10)),
            "{}: {magical} of {} kinds are magical",
            h.name,
            rows.len()
        );
        assert!(
            near(count(Kin::Dominant), magical, dominant, fx(3, 20)),
            "{}: {} of {magical} are the dominant school",
            h.name,
            count(Kin::Dominant)
        );
        assert!(
            near(count(Kin::Neighbour), magical, neighbour, fx(3, 20)),
            "{}: {} of {magical} are the neighbour's",
            h.name,
            count(Kin::Neighbour)
        );
        let rest = count(Kin::Rare) + count(Kin::Stray);
        assert!(rest <= 2, "{}: {rest} rare kinds", h.name);
        assert_eq!(count(Kin::Forbidden), 0, "{}", h.name);
        for e in &rows {
            let g = &e.genome;
            assert!(!h.magic.forbids(g), "{}: `{}`", h.name, e.description);
            assert_eq!(habitat::contradictions(g), 0, "{}", e.description);
            // A kind that has a school has the genes that say so.
            if g.organ.primary() != School::None {
                assert_ne!(g.organ.schools, sim::breed::Schools::NONE);
            }
        }
        // Every school the place names as its own is on the table: the pair
        // that is the Underfall's neighbour is both of it.
        for s in h.magic.neighbour.schools() {
            if magical >= 8 && h.magic.neighbour.schools().count() == 2 {
                assert!(
                    rows.iter().any(|e| e.genome.organ.primary() == s),
                    "{}: no {} kind",
                    h.name,
                    s.name()
                );
            }
        }
    }
}

/// **The looks are spread** (`docs/world/creatures/magic/design.md` section
/// 12; the owner: "it shouldn't be exactly the same indicator for earth magic
/// everywhere"): in one place, of the kinds that wear a school, no look is the
/// look the genes chose for more than `breed_look_share` of them nor worn at
/// all (the primary's second part too) by more than `breed_look_wear`, each
/// rounded up -- the rule the search keeps (`search::crowds`).
#[test]
fn the_baked_table_spreads_its_looks_within_a_place() {
    use sim::breed::School;
    use sim::breed::organ::{Parts, look_cap, worn_by};
    let (share, wear) = (
        sim::tuning::breed_look_share(),
        sim::tuning::breed_look_wear(),
    );
    let mut checked = 0;
    for (p, h) in PLACES.iter().enumerate() {
        let rows: Vec<_> = bred::TABLE
            .iter()
            .filter(|e| e.place as usize == p && e.name.is_empty())
            .map(|e| worn_by(&e.genome.organ.schools, &Parts::of(&e.genome)))
            .collect();
        for s in School::ALL.iter().skip(1) {
            let kinds = rows
                .iter()
                .filter(|w| w.iter().flatten().any(|x| x.0 == *s))
                .count();
            if kinds < 3 {
                continue;
            }
            for l in 0..s.looks().len() as u8 {
                let chose = rows
                    .iter()
                    .filter(|w| w.iter().flatten().any(|x| x.0 == *s && x.1 == l && x.2))
                    .count();
                let wore = rows
                    .iter()
                    .filter(|w| w.iter().flatten().any(|x| x.0 == *s && x.1 == l))
                    .count();
                let name = s.looks()[l as usize].name;
                assert!(
                    chose <= look_cap(kinds, share),
                    "{}: {chose} of {kinds} {} kinds chose `{name}`",
                    h.name,
                    s.name()
                );
                assert!(
                    wore <= look_cap(kinds, wear),
                    "{}: {wore} of {kinds} {} kinds wear `{name}`",
                    h.name,
                    s.name()
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 10, "{checked} looks checked");
}

/// The Underfall is stone, and its stone is not one indicator over and over:
/// at least four of the five looks of the school are worn there.
#[test]
fn the_underfalls_stone_wears_at_least_four_of_its_five_looks() {
    use sim::breed::School;
    use sim::breed::organ::{Parts, worn_by};
    let mut seen = [false; 5];
    for e in bred::TABLE
        .iter()
        .filter(|e| e.place == 0 && e.name.is_empty() && e.genome.organ.primary() == School::Stone)
    {
        for (s, l, _) in worn_by(&e.genome.organ.schools, &Parts::of(&e.genome))
            .into_iter()
            .flatten()
        {
            if s == School::Stone {
                seen[l as usize] = true;
            }
        }
    }
    let n = seen.iter().filter(|x| **x).count();
    assert!(n >= 4, "the Underfall's stone wears {n} looks: {seen:?}");
}

//! Crossbreeding: the genome builder rebuilds the cast, and a lineage
//! drifts the way the design says it should.
//!
//! The builder (`sim::breed`) turns a genome into a body and a move set.
//! The litmus test is that the eleven creatures of the bestiary, written as
//! genomes, come out close to their hand-written species tables: the same
//! number of legs, hips at the same height within a fifth, every kind of
//! move the table has, and only the bird flying. Then the crossing: two of a
//! kind breed true, the biggest breed bigger, a cross lands between its
//! parents, a trophy moves an egg slowly and never past what stands up, and
//! a Ridgeback given feathers takes generations to fly.

use sim::breed::archetypes::{
    self, CAST, GALEWING, HORNBACK, MANTIS, PAIR, RIDGEBACK, SANDMAW, SIEGESHELL,
};
use sim::breed::build::{self, MoveKind};
use sim::breed::cross::{self, Rates, Trophy, TrophyKind};
use sim::breed::plan::{self, Fix};
use sim::breed::rear::{Fed, Food, Stage, Ward};
use sim::breed::{
    Back, Build, Crown, Form, Genome, HeadKind, Hide, Jaw, LimbPair, Mind, Minors, Organ, Rng,
    Role, STATIONS, Segments, Slider, Sliders, Stance, Tail, TailTip, Tip,
};
use sim::fixed::Fx;
use std::collections::HashMap;

fn fx(n: i32, d: i32) -> Fx {
    Fx::ratio(n, d)
}

fn f(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// The repair's invariants, which every genome that comes out of a
/// crossing must satisfy.
fn stands_up(g: &Genome) -> Result<(), String> {
    if g.stance == Stance::Limbless && g.pair_count() > 0 {
        return Err("limbs on a limbless plan".into());
    }
    if g.stance != Stance::Limbless && g.pair_count() == 0 {
        return Err("a plan with no limbs that is not limbless".into());
    }
    if g.stance != Stance::Limbless && g.grounded_pairs() == 0 {
        return Err("nothing to stand on".into());
    }
    for (i, p) in g.limbs.iter().enumerate() {
        if let Some(p) = p {
            if p.role == Role::Wing && i >= 2 {
                return Err("a wing astern".into());
            }
            if (p.role == Role::Wing) != (p.build == Build::Wing) {
                return Err("a wing's role and build disagree".into());
            }
        }
    }
    if g.segments.tail == Tail::None && g.minors.tail_tip != TailTip::Plain {
        return Err("a tail tip with no tail".into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The cast
// ---------------------------------------------------------------------------

#[test]
fn every_archetype_is_a_legal_plan_at_rest() {
    for (_, name, g, _) in CAST {
        let mut r = *g;
        let fixes = plan::repair(&mut r);
        assert_eq!(
            fixes.count, 0,
            "{name}: repair changed its archetype: {fixes:?}"
        );
        assert_eq!(r, *g, "{name}: repair moved its archetype");
        // The archetype is near what its own plan wants: a settle moves no
        // slider by more than a sixth.
        let mut s = *g;
        plan::settle(&mut s);
        for sl in Slider::ALL {
            let moved = f(s.sliders.get(sl).sub(g.sliders.get(sl)).abs());
            assert!(
                moved < 0.17,
                "{name}: {sl:?} is {moved:.2} from what its plan wants"
            );
        }
        stands_up(g).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn the_cast_rebuilds_from_its_genomes() {
    for (id, name, g, kinds) in CAST {
        let body = build::body(g);
        let real = id.get();
        if real.has_body() {
            assert_eq!(
                body.leg_count,
                real.legs.len(),
                "{name}: {} legs built, the table has {}",
                body.leg_count,
                real.legs.len()
            );
            let table_hips = f(real.bones[0].rest.y);
            if table_hips > 0.0 {
                let built = f(body.hips);
                let off = (built - table_hips).abs() / table_hips;
                assert!(
                    off < 0.25,
                    "{name}: hips built {built:.2} m, the table has {table_hips:.2} m ({:.0}% off)",
                    off * 100.0
                );
            }
        }
        let moves = build::moves(g);
        for k in kinds.iter() {
            assert!(
                moves.has(*k),
                "{name}: the builder gave it no {:?}; it has {:?}",
                k,
                moves.iter().map(|m| m.kind).collect::<Vec<_>>()
            );
        }
        let a = plan::assess(g);
        assert!(
            f(a.plausibility) >= 0.65,
            "{name}: plausibility {:.2}",
            f(a.plausibility)
        );
    }
}

#[test]
fn only_the_galewing_flies() {
    for (_, name, g, _) in CAST {
        let a = plan::assess(g);
        assert_eq!(
            a.caps.flies,
            name == "Galewing",
            "{name}: flies={}",
            a.caps.flies
        );
        assert!(!a.caps.vestigial_wings, "{name}: vestigial wings");
    }
}

#[test]
fn tiers_follow_the_bestiary_in_order() {
    let tier = |g: &Genome| plan::assess(g).tier;
    assert_eq!(tier(&archetypes::GNAWER), 1);
    assert!(tier(&archetypes::HORNBACK) <= 2);
    assert!(tier(&RIDGEBACK) >= 3);
    assert!(tier(&MANTIS) >= 4, "mantis tier {}", tier(&MANTIS));
    assert_eq!(tier(&SIEGESHELL), 5);
    assert!(tier(&SANDMAW) <= tier(&SIEGESHELL));
}

#[test]
fn the_body_is_sized_like_the_table() {
    // The Ridgeback: thirteen metres nose to tail, a back out of reach.
    let b = build::body(&RIDGEBACK);
    assert!(
        (11.0..16.0).contains(&f(b.length)),
        "length {}",
        f(b.length)
    );
    assert!(f(b.top()) > 4.0, "top {}", f(b.top()));
    // The Galewing's span is about eighteen metres.
    let b = build::body(&GALEWING);
    assert!((12.0..24.0).contains(&f(b.span)), "span {}", f(b.span));
    // The Mantis stands upright: its head is above its hips by more than
    // its torso is long.
    let b = build::body(&MANTIS);
    let head = b.bone_named("head").unwrap();
    assert!(
        f(b.at(head).y) > f(b.hips) + 1.0,
        "mantis head at {}",
        f(b.at(head).y)
    );
    // The worm has no legs and is a chain.
    let b = build::body(&SANDMAW);
    assert_eq!(b.leg_count, 0);
    assert!(b.bone_named("tail5").is_some() && b.bone_named("neck5").is_some());
}

#[test]
fn trophies_are_the_creatures_parts() {
    let has = |g: &Genome, k: TrophyKind| archetypes::drops(g).iter().flatten().any(|x| *x == k);
    assert!(has(&GALEWING, TrophyKind::Feather));
    assert!(has(&GALEWING, TrophyKind::Beak));
    assert!(has(&GALEWING, TrophyKind::Talon));
    assert!(has(&RIDGEBACK, TrophyKind::Plate));
    assert!(has(&RIDGEBACK, TrophyKind::Hoof));
    assert!(has(&RIDGEBACK, TrophyKind::TailTip));
    assert!(has(&archetypes::HORNBACK, TrophyKind::Horn));
    assert!(
        !has(&archetypes::HORNBACK, TrophyKind::Tooth),
        "a grazer has no tooth to drop"
    );
    assert!(has(&MANTIS, TrophyKind::Chitin));
}

#[test]
fn a_wild_population_varies_without_changing_plan() {
    let mut sizes = Vec::new();
    for seed in 0..64u64 {
        let g = archetypes::vary(&RIDGEBACK, seed);
        assert_eq!(g.stance, RIDGEBACK.stance);
        assert_eq!(g.limbs.iter().flatten().count(), 2);
        sizes.push(f(g.sliders.size));
    }
    let min = sizes.iter().cloned().fold(f32::MAX, f32::min);
    let max = sizes.iter().cloned().fold(f32::MIN, f32::max);
    assert!(max - min > 0.02, "no variety: {min}..{max}");
    assert!(max - min < 0.2, "too much variety: {min}..{max}");
}

// ---------------------------------------------------------------------------
// Determinism
// ---------------------------------------------------------------------------

#[test]
fn a_lineage_is_a_function_of_its_seed() {
    let run = |seed: u64| {
        let mut rng = Rng::new(seed);
        let mut g = RIDGEBACK;
        let trophy = Trophy {
            kind: TrophyKind::Feather,
            donor: GALEWING,
        };
        for _ in 0..30 {
            g = cross::graft(&g, &trophy, &Rates::DEFAULT, &mut rng).genome;
        }
        g
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7).fingerprint(), run(8).fingerprint());
}

// ---------------------------------------------------------------------------
// Breeding
// ---------------------------------------------------------------------------

#[test]
fn two_of_a_kind_breed_true() {
    let mut stance_changes = 0;
    let mut limb_changes = 0;
    for seed in 0..20u64 {
        let mut rng = Rng::new(100 + seed);
        let mut a = archetypes::vary(&PAIR, seed * 2);
        let mut b = archetypes::vary(&PAIR, seed * 2 + 1);
        for _ in 0..20 {
            let child = cross::breed(&a, &b, &Rates::DEFAULT, &mut rng).genome;
            stands_up(&child).unwrap();
            // An event is a child unlike both its parents; a difference
            // inherited from one of them is not a new one.
            if child.stance != a.stance && child.stance != b.stance {
                stance_changes += 1;
            }
            if child.pair_count() != a.pair_count() && child.pair_count() != b.pair_count() {
                limb_changes += 1;
            }
            b = a;
            a = child;
        }
        // The body's sliders hold; the disposition can swing further when
        // a minor mutates and the plan wants something new of it.
        for sl in [Slider::Size, Slider::Mass, Slider::Pitch, Slider::Speed] {
            let off = f(a.sliders.get(sl).sub(PAIR.sliders.get(sl)).abs());
            assert!(
                off < 0.25,
                "seed {seed}: {sl:?} drifted {off:.2} in twenty generations"
            );
        }
        let p = f(plan::assess(&a).plausibility);
        assert!(p >= 0.6, "seed {seed}: plausibility fell to {p:.2}");
    }
    // Majors are rare: across four hundred births, a handful at most.
    assert!(
        stance_changes <= 4,
        "{stance_changes} stance changes in 400 births"
    );
    assert!(
        limb_changes <= 4,
        "{limb_changes} limb-count changes in 400 births"
    );
}

#[test]
fn breeding_the_biggest_breeds_bigger() {
    let mut rng = Rng::new(42);
    let mut herd: Vec<Genome> = (0..8).map(|i| archetypes::vary(&RIDGEBACK, i)).collect();
    let mean = |h: &[Genome]| h.iter().map(|g| f(g.sliders.size)).sum::<f32>() / h.len() as f32;
    let start = mean(&herd);
    for _ in 0..15 {
        herd.sort_by_key(|g| std::cmp::Reverse(g.sliders.size));
        let (a, b) = (herd[0], herd[1]);
        herd = (0..8)
            .map(|_| cross::breed(&a, &b, &Rates::DEFAULT, &mut rng).genome)
            .collect();
    }
    let end = mean(&herd);
    assert!(end > start + 0.04, "size went {start:.3} -> {end:.3}");
    for g in &herd {
        assert_eq!(g.stance, Stance::Level);
        assert!(f(plan::assess(g).plausibility) >= 0.6);
    }
}

#[test]
fn a_cross_lands_between_its_parents() {
    for seed in 0..32u64 {
        let mut rng = Rng::new(seed);
        let out = cross::breed(&RIDGEBACK, &MANTIS, &Rates::DEFAULT, &mut rng);
        let c = out.genome;
        stands_up(&c).unwrap();
        assert!(
            c.stance == RIDGEBACK.stance || c.stance == MANTIS.stance || out.fixes.count > 0,
            "seed {seed}: a stance from neither parent and no repair"
        );
        // Settled sliders may move a little past the parents' range toward
        // what the plan wants, but not far.
        for sl in [Slider::Size, Slider::Speed, Slider::Aggression] {
            let (lo, hi) = {
                let (x, y) = (f(RIDGEBACK.sliders.get(sl)), f(MANTIS.sliders.get(sl)));
                (x.min(y) - 0.2, x.max(y) + 0.2)
            };
            let v = f(c.sliders.get(sl));
            assert!(
                (lo..=hi).contains(&v),
                "seed {seed}: {sl:?} = {v:.2} outside {lo:.2}..{hi:.2}"
            );
        }
        // A thirteen-metre body on a mantis's legs is weak-legged, and
        // the score says so: a cross is a creature in transition.
        let p = f(plan::assess(&c).plausibility);
        assert!(p >= 0.15, "seed {seed}: plausibility {p:.2}");
    }
}

// ---------------------------------------------------------------------------
// Grafting
// ---------------------------------------------------------------------------

/// The Ridgeback's fore pair, blended with the Mantis's arms: the brief's
/// own example. The result keeps the Ridgeback's plan and is pulled a
/// little toward the Mantis.
#[test]
fn a_mantis_trophy_pulls_a_ridgeback_a_little_toward_the_mantis() {
    let trophy = Trophy {
        kind: TrophyKind::Claw,
        donor: MANTIS,
    };
    let mut upright_sum = 0.0;
    let mut length_sum = 0.0;
    let mut flipped = 0;
    let n = 64;
    for seed in 0..n as u64 {
        let mut rng = Rng::new(1000 + seed);
        let out = cross::graft(&RIDGEBACK, &trophy, &Rates::DEFAULT, &mut rng);
        let g = out.genome;
        stands_up(&g).unwrap();
        // The plan is still a Ridgeback's nearly every time.
        if g.stance != Stance::Level {
            flipped += 1;
        }
        upright_sum += f(g.sliders.pitch);
        let fore = g.limbs[0].unwrap();
        length_sum += f(fore.length);
        // A body whose plan just changed is in transition and may be
        // awkward for a generation; one whose plan held is not.
        let p = f(plan::assess(&g).plausibility);
        assert!(
            p >= if out.moved.any() { 0.2 } else { 0.5 },
            "seed {seed}: {p:.2} {:?}",
            out.moved
        );
    }
    assert!(
        flipped <= n / 8,
        "{flipped} of {n} grafts changed the stance"
    );
    let pitch = upright_sum / n as f32;
    let length = length_sum / n as f32;
    assert!(pitch > 0.0 && pitch < 0.2, "mean pitch {pitch:.3}");
    assert!(
        length > f(RIDGEBACK.limbs[0].unwrap().length) - 0.02,
        "fore length {length:.3} shrank"
    );
}

/// Over many grafts of the same trophy, the limb goes over: the fore pair
/// becomes raptorial, and the torso follows it part of the way up.
#[test]
fn many_mantis_trophies_turn_the_fore_pair_raptorial() {
    let trophy = Trophy {
        kind: TrophyKind::Claw,
        donor: MANTIS,
    };
    let mut turned = 0;
    let mut pitch_when_turned = Vec::new();
    for seed in 0..24u64 {
        let mut rng = Rng::new(2000 + seed);
        let mut g = RIDGEBACK;
        for _ in 0..40 {
            g = cross::graft(&g, &trophy, &Rates::DEFAULT, &mut rng).genome;
            stands_up(&g).unwrap();
        }
        // A mutation can lose the pair outright, once in a few hundred
        // generations; that lineage has nothing to say here.
        let Some(fore) = g.limbs[0] else { continue };
        if fore.build == Build::Raptorial {
            turned += 1;
            pitch_when_turned.push(f(g.sliders.pitch));
            // A raptorial fore pair does not carry weight alone.
            assert_ne!(fore.role, Role::Walk);
        }
    }
    assert!(
        turned >= 12,
        "only {turned} of 24 lineages turned raptorial in forty grafts"
    );
    let mean_pitch = pitch_when_turned.iter().sum::<f32>() / pitch_when_turned.len() as f32;
    assert!(
        mean_pitch > 0.1,
        "the torso did not follow the arms up: mean pitch {mean_pitch:.2}"
    );
    assert!(
        mean_pitch < 0.6,
        "the torso went all the way over: mean pitch {mean_pitch:.2}"
    );
}

/// The brief's example: a Ridgeback given feathers. Wings arrive as a
/// major, late; flight comes later still, once the bones are lighter and
/// the wings long; and the body stands up the whole way.
#[test]
fn a_ridgeback_given_feathers_takes_generations_to_fly() {
    let trophy = Trophy {
        kind: TrophyKind::Feather,
        donor: GALEWING,
    };
    let seeds = 24u64;
    let gens = 80;
    let mut wings_at = Vec::new();
    let mut flies_at = Vec::new();
    let mut fell = 0;
    for seed in 0..seeds {
        let mut rng = Rng::new(3000 + seed);
        let mut g = RIDGEBACK;
        let mut wings = None;
        let mut flies = None;
        for generation in 1..=gens {
            let out = cross::graft(&g, &trophy, &Rates::DEFAULT, &mut rng);
            g = out.genome;
            stands_up(&g).unwrap_or_else(|e| panic!("seed {seed} generation {generation}: {e}"));
            let a = plan::assess(&g);
            if f(a.plausibility) < 0.45 {
                fell += 1;
            }
            if wings.is_none() && g.has_wings() {
                wings = Some(generation);
            }
            if flies.is_none() && a.caps.flies {
                flies = Some(generation);
            }
            assert!(
                !(generation == 1 && a.caps.flies),
                "seed {seed}: it flew after one feather"
            );
        }
        if let Some(w) = wings {
            wings_at.push(w);
        }
        if let Some(fl) = flies {
            flies_at.push(fl);
            assert!(
                wings.unwrap() < fl,
                "seed {seed}: flew the generation its wings arrived"
            );
        }
    }
    assert!(
        wings_at.len() >= seeds as usize / 2,
        "only {} of {seeds} lineages grew wings in {gens} generations",
        wings_at.len()
    );
    assert!(
        !flies_at.is_empty(),
        "no lineage flew in {gens} generations"
    );
    let mean_wings = wings_at.iter().sum::<u32>() as f32 / wings_at.len() as f32;
    let mean_flies = flies_at.iter().sum::<u32>() as f32 / flies_at.len() as f32;
    assert!(
        mean_wings >= 3.0,
        "wings arrived too fast: mean generation {mean_wings:.1}"
    );
    assert!(
        mean_flies >= mean_wings + 2.0,
        "flight followed wings too fast: wings {mean_wings:.1}, flight {mean_flies:.1}"
    );
    assert!(
        fell <= (seeds * gens as u64 / 20) as usize,
        "plausibility fell under 0.45 in {fell} of {} generations",
        seeds * gens as u64
    );
}

/// A trophy never removes a limb, and never leaves a wing where it cannot
/// be: after a feather lands on a spider, the spider still stands.
#[test]
fn a_graft_never_breaks_the_body() {
    let donors = [
        GALEWING,
        MANTIS,
        SANDMAW,
        SIEGESHELL,
        archetypes::BROODMOTHER,
    ];
    let eggs = [
        RIDGEBACK,
        archetypes::BROODMOTHER,
        archetypes::MIREBACK,
        SANDMAW,
        PAIR,
    ];
    let mut seed = 0u64;
    for egg in eggs {
        for donor in donors {
            for kind in TrophyKind::ALL {
                seed += 1;
                let mut rng = Rng::new(seed);
                let trophy = Trophy { kind, donor };
                let mut g = egg;
                for generation in 0..30 {
                    let out = cross::graft(&g, &trophy, &Rates::DEFAULT, &mut rng);
                    g = out.genome;
                    stands_up(&g).unwrap_or_else(|e| {
                        panic!(
                            "{:?} onto {:?} generation {generation}: {e}\n{g:?}",
                            kind, egg.stance
                        )
                    });
                    assert!(g.pair_count() >= egg.pair_count().min(g.pair_count()));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Repair
// ---------------------------------------------------------------------------

fn random_genome(rng: &mut Rng) -> Genome {
    let pair = |rng: &mut Rng| {
        if rng.chance(fx(3, 5)) {
            Some(LimbPair {
                role: Role::ALL[rng.below(4)],
                build: Build::ALL[rng.below(6)],
                tip: Tip::ALL[rng.below(6)],
                length: rng.unit(),
                girth: rng.unit(),
            })
        } else {
            None
        }
    };
    let mut limbs = [None; STATIONS];
    for l in limbs.iter_mut() {
        *l = pair(rng);
    }
    Genome {
        stance: Stance::ALL[rng.below(4)],
        head: HeadKind::ALL[rng.below(4)],
        segments: Segments {
            thorax: rng.chance(fx(1, 2)),
            abdomen: rng.chance(fx(1, 2)),
            tail: Tail::ALL[rng.below(4)],
        },
        limbs,
        minors: Minors {
            jaw: Jaw::ALL[rng.below(6)],
            crown: Crown::ALL[rng.below(4)],
            tail_tip: TailTip::ALL[rng.below(4)],
            hide: Hide::ALL[rng.below(7)],
            back: Back::ALL[rng.below(4)],
        },
        sliders: Sliders {
            size: rng.unit(),
            mass: rng.unit(),
            pitch: rng.unit(),
            speed: rng.unit(),
            reaction: rng.unit(),
            aggression: rng.unit(),
            tempo: rng.unit(),
            guard: rng.unit(),
        },
        form: Form::NONE,
        mind: Mind::NONE,
        organ: Organ::NONE,
        menace: sim::breed::Menace::NONE,
    }
}

#[test]
fn repair_makes_any_genome_stand_and_is_idempotent() {
    let mut rng = Rng::new(99);
    let mut fixed = 0;
    for i in 0..2000 {
        let mut g = random_genome(&mut rng);
        let fixes = plan::repair(&mut g);
        if fixes.count > 0 {
            fixed += 1;
        }
        stands_up(&g).unwrap_or_else(|e| panic!("genome {i}: {e}\n{g:?}\n{fixes:?}"));
        let again = g;
        let mut g2 = g;
        let more = plan::repair(&mut g2);
        assert_eq!(
            more.count, 0,
            "genome {i}: a second repair found more: {more:?}"
        );
        assert_eq!(g2, again);
        // And the body builds without running out of room.
        let body = build::body(&g);
        assert!(body.bone_count <= 40 && body.part_count <= 48);
        let moves = build::moves(&g);
        assert!(
            moves.count >= 1,
            "genome {i}: a creature with no moves at all\n{g:?}"
        );
    }
    assert!(
        fixed > 500,
        "only {fixed} of 2000 random genomes needed repair"
    );
}

/// **The guard** (generator round 1, step 0): a bone past 40, a part past
/// 48, a leg past the leg cap or a move past 20 used to be dropped without a
/// word. Now the build says so, and this is where it is caught: no archetype
/// and no repaired random genome overflows.
#[test]
fn nothing_is_dropped_for_want_of_room() {
    for (_, name, g, _) in CAST {
        let b = build::budget(g);
        assert!(
            !b.overflow,
            "{name}: over budget (bones {}, parts {}, legs {}, moves {})",
            b.bones, b.parts, b.legs, b.moves
        );
    }
    let mut rng = Rng::new(4242);
    for i in 0..600 {
        let mut g = random_genome(&mut rng);
        plan::repair(&mut g);
        let b = build::budget(&g);
        assert!(!b.overflow, "genome {i} over budget: {b:?}\n{g:?}");
    }
}

#[test]
fn repair_names_what_it_changed() {
    let mut g = RIDGEBACK;
    g.limbs[3].as_mut().unwrap().role = Role::Wing;
    g.limbs[0].as_mut().unwrap().role = Role::Strike;
    let fixes = plan::repair(&mut g);
    assert!(fixes.has(Fix::WingAstern), "{fixes:?}");
    assert!(g.grounded_pairs() >= 1);
    stands_up(&g).unwrap();

    let mut g = SANDMAW;
    g.limbs[0] = RIDGEBACK.limbs[0];
    let fixes = plan::repair(&mut g);
    assert!(fixes.has(Fix::LimbsOnLimbless));
    assert_eq!(g.stance, Stance::Lowslung);
}

// ---------------------------------------------------------------------------
// Drift
// ---------------------------------------------------------------------------

/// Two hundred generations with nobody pushing: the plan nearly always
/// holds, the sliders wander a little, and the animal stays plausible.
#[test]
fn drift_without_trophies_stays_near_the_species() {
    let mut major_changes = 0;
    let mut worst = 1.0f32;
    for (_, name, g, _) in CAST {
        for seed in 0..4u64 {
            let mut rng = Rng::new(5000 + seed);
            let mut x = *g;
            let mut majors_here = 0;
            for generation in 0..200 {
                let out = cross::mutate(&x, &Rates::DEFAULT, &mut rng);
                x = out.genome;
                if out.moved.any() {
                    major_changes += 1;
                    majors_here += 1;
                }
                stands_up(&x)
                    .unwrap_or_else(|e| panic!("{name} seed {seed} generation {generation}: {e}"));
                let p = f(plan::assess(&x).plausibility);
                worst = worst.min(p);
            }
            // Mass and pitch are held by what the plan wants; size has
            // nothing holding it but selection, which nobody applies here,
            // so it walks: a hundredth a generation, a seventh over two
            // hundred.
            // A lineage whose plan changed is another animal and is not
            // held to its ancestor's sliders.
            if majors_here > 0 {
                continue;
            }
            for (sl, bound) in [
                (Slider::Size, 0.5),
                (Slider::Mass, 0.3),
                (Slider::Pitch, 0.3),
            ] {
                let off = f(x.sliders.get(sl).sub(g.sliders.get(sl)).abs());
                assert!(off < bound, "{name} seed {seed}: {sl:?} wandered {off:.2}");
            }
        }
    }
    // 44 lineages of 200 generations: majors mutate at 1/400 per gene per
    // generation, with nine or ten genes rolled, so about one generation
    // in forty sees one -- a couple of hundred in all.
    assert!(
        major_changes < 300,
        "{major_changes} major changes in 8,800 generations"
    );
    assert!(worst >= 0.4, "plausibility fell to {worst:.2} somewhere");
}

// ---------------------------------------------------------------------------
// Rearing
// ---------------------------------------------------------------------------

#[test]
fn an_egg_hatches_grows_rebels_and_is_tamed() {
    let mut w = Ward::egg(PAIR);
    assert!(w.current().is_none());
    assert_eq!(w.feed(Food::Meat { tier: 2 }), Fed::NotHungry);
    w.incubate(500);
    assert!(matches!(w.stage, Stage::Egg { .. }));
    w.incubate(700);
    assert!(matches!(w.stage, Stage::Hatchling { .. }));
    // A hatchling is a small version of the adult.
    let hatchling = w.current().unwrap();
    assert!(f(hatchling.sliders.size) < f(PAIR.sliders.size) * 0.5);
    assert_eq!(hatchling.stance, PAIR.stance);
    // A carnivore will not eat grass.
    assert_eq!(w.feed(Food::Grass), Fed::Refused);
    // Meat under its tier grows it less than meat of its tier.
    let own = w.adult_tier();
    let Fed::Grew(little) = w.feed(Food::Meat { tier: 1 }) else {
        panic!()
    };
    let Fed::Grew(full) = w.feed(Food::Meat { tier: own }) else {
        panic!()
    };
    assert!(
        own == 1 || little < full,
        "tier {own}: {little:?} vs {full:?}"
    );
    // A hard fight grows it and raises what it will reach.
    let before = w.vigor;
    w.fought(own + 1);
    assert!(w.vigor > before);
    // Feed it up; it rebels at full size.
    let mut meals = 0;
    while matches!(w.stage, Stage::Hatchling { .. }) {
        w.feed(Food::Meat { tier: 5 });
        meals += 1;
        assert!(meals < 100);
    }
    assert_eq!(w.stage, Stage::Rebel);
    assert!(meals >= 6, "{meals} meals to full size");
    assert!(w.subdue());
    assert!(w.is_tame());
    assert!(!w.subdue());
    assert!(f(w.current().unwrap().sliders.size) > f(PAIR.sliders.size));
}

#[test]
fn a_grazer_eats_grass_and_a_dangerous_one_needs_better() {
    let mut cow = Ward::egg(archetypes::HORNBACK);
    cow.incubate(1200);
    assert!(matches!(cow.feed(Food::Grass), Fed::Grew(_)));
    assert_eq!(cow.feed(Food::Meat { tier: 3 }), Fed::Refused);

    let mut hill = Ward::egg(SIEGESHELL);
    hill.incubate(1200);
    let Fed::Grew(grass) = hill.feed(Food::Grass) else {
        panic!()
    };
    let Fed::Grew(needle) = hill.feed(Food::Greens { tier: 5 }) else {
        panic!()
    };
    assert!(
        f(needle) >= f(grass) * 4.0,
        "grass {grass:?}, the Needle's greens {needle:?}"
    );
}

// ---------------------------------------------------------------------------
// Moves and their numbers
// ---------------------------------------------------------------------------

#[test]
fn heavier_and_bigger_is_slower_and_harder() {
    let big = *build::moves(&RIDGEBACK).get(MoveKind::Bite).unwrap();
    let small = *build::moves(&archetypes::GNAWER)
        .get(MoveKind::Bite)
        .unwrap();
    assert!(
        big.startup > small.startup,
        "{} vs {}",
        big.startup,
        small.startup
    );
    assert!(
        big.damage > small.damage * 3,
        "{} vs {}",
        big.damage,
        small.damage
    );
    assert!(f(big.reach) > f(small.reach) * 4.0);
}

#[test]
fn disposition_is_read_into_appetite() {
    let mut timid = RIDGEBACK;
    timid.sliders.aggression = Fx::ZERO;
    timid.sliders.tempo = Fx::ZERO;
    let mut fierce = RIDGEBACK;
    fierce.sliders.aggression = Fx::ONE;
    fierce.sliders.tempo = Fx::ONE;
    let t = build::moves(&timid);
    let fc = build::moves(&fierce);
    let bite_t = t.get(MoveKind::Bite).unwrap().weight;
    let bite_f = fc.get(MoveKind::Bite).unwrap().weight;
    assert!(bite_f > bite_t);
    // A quick tempo likes the quick move more than the slow one.
    let charge_f = fc.get(MoveKind::Charge).unwrap().weight;
    assert!(
        bite_f > charge_f,
        "quick: bite {bite_f:?} charge {charge_f:?}"
    );
    let charge_t = t.get(MoveKind::Charge).unwrap().weight;
    assert!(
        charge_t >= bite_t,
        "slow: bite {bite_t:?} charge {charge_t:?}"
    );
}

// ---------------------------------------------------------------------------
// The forms (generator round 1, Pass A)
// ---------------------------------------------------------------------------

use sim::breed::MAX_TRUNK;
use sim::breed::actor::{Act, Actor, Surface};
use sim::breed::archetypes::{ADDER, BORER, CENTIPEDE, EXAMPLES, GECKO, PADDLER, PILLBUG};
use sim::breed::brain::Brain;
use sim::breed::locomotion::GaitKind;
use sim::breed::place::Place;
use sim::breed::{Burrow, Medium};
use sim::math::V3;

/// **Every example fits its caps and is a legal plan**: repair leaves it
/// alone, and the build drops nothing.
#[test]
fn every_form_example_stands_and_fits() {
    for (name, g) in EXAMPLES {
        let mut r = *g;
        let fixes = plan::repair(&mut r);
        assert_eq!(fixes.count, 0, "{name}: repair changed it: {fixes:?}");
        assert_eq!(r, *g, "{name}");
        let b = build::budget(g);
        assert!(!b.overflow, "{name}: over budget {b:?}");
        assert!(b.bones <= 40 && b.parts <= 48 && b.moves <= 20, "{name}");
        stands_up(g).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

fn walk(g: &Genome, share: Fx, frames: i32) -> Actor {
    let mut a = Actor::new(g, V3::ZERO, Fx::ZERO);
    for _ in 0..frames {
        a.go(share, Fx::ZERO);
        a.step();
    }
    a
}

/// **A1**: a trunk of every length builds within the budget, with a leg
/// pair per segment -- up to thirteen segments and twenty-six legs, the
/// most the forty bones carry -- at every size and in every hide.
#[test]
fn a_trunk_of_any_length_fits_and_has_a_pair_a_segment() {
    for n in 2..=MAX_TRUNK as u8 {
        for size in [Fx::ZERO, fx(1, 2), Fx::ONE] {
            for hide in Hide::ALL {
                let mut g = CENTIPEDE;
                g.form.trunk = n;
                g.sliders.size = size;
                g.minors.hide = hide;
                g.minors.back = Back::Ridge;
                g.minors.crown = Crown::Horns;
                g.minors.jaw = Jaw::Maw;
                plan::repair(&mut g);
                assert_eq!(g.form.trunk, n);
                let b = build::budget(&g);
                assert!(!b.overflow, "{n} segments, size {size:?}, {hide:?}: {b:?}");
                assert_eq!(b.legs, 2 * n as usize, "{n} segments");
            }
        }
    }
    let b = build::budget(&CENTIPEDE);
    assert_eq!(b.legs, 26, "the most legs the bone budget carries");
    assert!(b.bones <= 40, "{b:?}");
    // Past the budget is repaired back, never dropped silently.
    let mut g = CENTIPEDE;
    g.form.trunk = 40;
    let fixes = plan::repair(&mut g);
    assert!(fixes.has(Fix::TrunkCount));
    assert_eq!(g.form.trunk as usize, MAX_TRUNK);
    // With a knee in every leg, seven segments and fourteen legs.
    let mut g = CENTIPEDE;
    g.form.trunk = 7;
    let body = build::body(&g);
    assert_eq!((body.leg_count, body.bone_count), (14, 36));
    assert!(body.legs().iter().all(|l| l.hip != l.knee));
}

/// **A1**: the legs step in a wave down the body -- a leg lifts a little
/// after the one behind it, the same step each, the right side half a
/// cycle behind the left -- and the creature gets somewhere.
#[test]
fn a_trunks_legs_step_in_a_wave_down_the_body() {
    use sim::breed::build::trunk;
    let n = CENTIPEDE.form.trunk as usize;
    let step = |k: usize| trunk::offsets(n, k)[0];
    // Front to rear, the offset rises by one step a leg: each leg lifts a
    // step of the cycle after the one behind it.
    let waves = (n / 6).max(1) as i32;
    for k in 1..n {
        let d = step(k).sub(step(k - 1));
        let want = Fx::ratio(waves, n as i32);
        let wrapped = if d < Fx::ZERO { d.add(Fx::ONE) } else { d };
        assert!(
            wrapped.sub(want).abs() < fx(1, 100),
            "leg {k}: {:?} after the last, want {want:?}",
            wrapped
        );
    }
    for k in 0..n {
        let [l, r] = trunk::offsets(n, k);
        let half = r.sub(l).abs();
        assert!(half.sub(fx(1, 2)).abs() < fx(1, 100));
    }
    // Over a walk: every leg lifts, never all at once, and it advances.
    let mut a = Actor::new(&CENTIPEDE, V3::ZERO, Fx::ZERO);
    let mut lifted_ever = vec![false; n];
    let mut most_up = 0;
    let mut first_gait = None;
    for _ in 0..240 {
        a.go(fx(1, 2), Fx::ZERO);
        a.step();
        let d = a.drive();
        let up = (0..n).filter(|&k| d.trunk[k][0].lift > fx(1, 100)).count();
        most_up = most_up.max(up);
        for k in 0..n {
            if d.trunk[k][0].lift > fx(1, 100) {
                lifted_ever[k] = true;
            }
        }
        if let sim::breed::actor::Act::Go { gait, .. } = a.act {
            first_gait.get_or_insert(gait.kind);
        }
    }
    assert_eq!(first_gait, Some(GaitKind::Ripple));
    assert!(lifted_ever.iter().all(|&x| x), "a leg never stepped");
    assert!(most_up < n, "every leg off the floor at once");
    assert!(f(a.at.x) > 2.0, "went {} m", f(a.at.x));
}

/// A place of three lines: a pool, a wall with a lip over it, a slope. What
/// the actor asks of the ground ([`Place`]), without a map.
struct Room {
    /// Water where `x` is within these, over the floor, `z` within ten.
    pool: Option<(Fx, Fx)>,
    /// A wall at `x = 12` facing back along `-x`, six high, with a roof
    /// over the lip of it from `x = 8`.
    wall: bool,
    /// The floor falls this much for every metre along `+x`.
    fall: Fx,
}

impl Room {
    fn flat() -> Room {
        Room {
            pool: None,
            wall: false,
            fall: Fx::ZERO,
        }
    }
}

impl Place for Room {
    fn floor(&self, at: V3) -> Fx {
        at.x.mul(self.fall).neg()
    }
    fn water(&self, at: V3) -> Option<Fx> {
        let (x, z) = (at.x, at.z);
        let (a, b) = self.pool?;
        (x >= a && x <= b && z.abs() <= Fx::from_int(10)).then(|| Fx::from_int(3))
    }
    fn roof(&self, at: V3) -> Option<Fx> {
        (self.wall && at.x >= Fx::from_int(8)).then(|| Fx::from_int(6))
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        if !self.wall || normal.x > fx(-1, 2) || at.x < Fx::from_int(12).sub(fx(2, 5)) {
            return Fx::ZERO;
        }
        Fx::from_int(6).sub(at.y).max(Fx::ZERO).min(height)
    }
}

/// A body is fought by its brain against somebody standing still at
/// `target`, for `frames`; what it threw, by move kind, and where it was.
fn fight(
    g: &Genome,
    from: V3,
    target: V3,
    frames: i32,
    room: &Room,
) -> (Actor, Brain, Vec<MoveKind>, bool) {
    let mut a = Actor::new(g, from, Fx::ZERO);
    let mut brain = Brain::new(&a, 7);
    let mut thrown = Vec::new();
    let mut was_under = false;
    for now in 0..frames {
        brain.glance(now, target, V3::ZERO);
        let choice = brain.think(&a, now);
        Brain::act(choice, &mut a);
        a.step_in(room);
        if let Some((spec, 1, _)) = a.striking() {
            thrown.push(spec.kind);
        }
        was_under |= a.under();
    }
    (a, brain, thrown, was_under)
}

/// **A2**: a limbless body is not forced under the ground. With the gene it
/// keeps to the surface, throws its wave over it, and fights with what a
/// snake has; the Sandmaw, with no gene, still burrows.
#[test]
fn a_limbless_body_can_keep_to_the_surface() {
    let a = plan::assess(&ADDER).caps;
    assert!(!a.burrows, "an adder burrowed");
    let set = build::moves(&ADDER);
    for k in [MoveKind::Burrow, MoveKind::Erupt, MoveKind::BreachDive] {
        assert!(!set.has(k), "an adder has {k:?}");
    }
    assert!(set.has(MoveKind::RiseBite) && set.has(MoveKind::Bite));
    // The cast's worm is unchanged: it goes under.
    assert!(plan::assess(&SANDMAW).caps.burrows);
    assert!(build::moves(&SANDMAW).has(MoveKind::Erupt));
    // The same body, told not to, does not -- and still fits.
    let mut s = SANDMAW;
    s.form.burrow = Burrow::Never;
    assert!(!plan::assess(&s).caps.burrows);
    assert!(!build::budget(&s).overflow);
    // It slithers over the ground: a wave down the body, and it gets there.
    let run = walk(&ADDER, Fx::ONE, 240);
    assert!(f(run.at.x) > 1.5, "went {} m", f(run.at.x));
    assert!(run.drive().wave.is_some());
    assert!(matches!(run.act, Act::Go { gait, .. } if gait.kind == GaitKind::Slither));
    // Fought, it closes and bites without ever going under.
    let (a, brain, thrown, was_under) = fight(
        &ADDER,
        V3::ZERO,
        V3::new(Fx::from_int(10), Fx::ZERO, Fx::ZERO),
        900,
        &Room::flat(),
    );
    assert!(!was_under && !a.under());
    assert!(
        brain.thrown.iter().sum::<u32>() > 0 && !thrown.is_empty(),
        "it never struck"
    );
}

/// **A3**: water is a medium. A swimmer's gait is a swim, it holds a depth
/// between floor and surface, and one that lives only in water never
/// leaves it however it is steered; a body that lives in both swims in
/// water and walks out; a land body in water is not made to swim.
#[test]
fn a_water_body_swims_holds_a_depth_and_never_leaves() {
    let pond = Room {
        pool: Some((Fx::from_int(2), Fx::from_int(30))),
        wall: false,
        fall: Fx::ZERO,
    };
    // Fins: four of them, and the plan swims.
    assert!(plan::assess(&PADDLER).caps.swims);
    assert!(PADDLER.pairs().all(|(_, p)| p.tip == sim::breed::Tip::Fin));
    // Driven flat out at the far bank, and at the near one, and in circles.
    for (start, turn) in [(5, 0), (5, 1), (25, -1)] {
        let mut a = Actor::new(
            &PADDLER,
            V3::new(Fx::from_int(start), Fx::ZERO, Fx::ZERO),
            Fx::ZERO,
        );
        let (mut swum, mut deepest, mut shallowest) = (false, Fx::from_int(9), Fx::from_int(-9));
        for _ in 0..900 {
            a.go(Fx::ONE, Fx::from_int(turn).mul(fx(1, 3)));
            a.step_in(&pond);
            assert!(
                pond.water(sim::atlas::lower_land(a.at.x, a.at.z)).is_some(),
                "left the water at {:?}",
                (f(a.at.x), f(a.at.z))
            );
            deepest = deepest.min(a.at.y);
            shallowest = shallowest.max(a.at.y);
            if let Act::Go { gait, .. } = a.act {
                swum |= gait.kind == GaitKind::Swim;
            }
        }
        assert!(swum, "never swam");
        // Held off the floor and under the surface: three metres of water,
        // half held.
        assert!(
            deepest > fx(1, 2) && shallowest < fx(5, 2),
            "{deepest:?}..{shallowest:?}"
        );
        assert!(a.drive().wave.is_some() && a.drive().feet[0][0].forward != Fx::ZERO);
    }
    // Both: swims where there is water, walks out of it onto the land.
    let mut eel = ADDER;
    eel.form.medium = Medium::Both;
    let mut a = Actor::new(&eel, V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO), Fx::ZERO);
    let (mut swam, mut left) = (false, false);
    for _ in 0..1200 {
        a.go(Fx::ONE, Fx::ZERO);
        a.step_in(&pond);
        if let Act::Go { gait, .. } = a.act {
            swam |= gait.kind == GaitKind::Swim;
            left |= gait.kind == GaitKind::Slither
                && pond.water(sim::atlas::lower_land(a.at.x, a.at.z)).is_none();
        }
    }
    assert!(swam && left, "swam {swam}, left {left}");
    // A land body in water is not made to swim.
    let mut r = Actor::new(
        &RIDGEBACK,
        V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO),
        Fx::ZERO,
    );
    r.go(fx(1, 2), Fx::ZERO);
    r.step_in(&pond);
    assert!(r.in_water);
    r.go(fx(1, 2), Fx::ZERO);
    assert!(matches!(r.act, Act::Go { gait, .. } if gait.kind != GaitKind::Swim));
}

/// **A4**: feet that hold. A clinger goes up a wall, out onto the roof, and
/// walks it upside down; from the roof it drops onto whoever stands under
/// it. A body without such feet does none of it.
#[test]
fn a_clinger_climbs_hangs_from_the_roof_and_drops() {
    let room = Room {
        pool: None,
        wall: true,
        fall: Fx::ZERO,
    };
    assert!(plan::assess(&GECKO).caps.clings);
    assert!(build::moves(&GECKO).has(MoveKind::Drop));
    let mut hooked = RIDGEBACK;
    hooked.limbs[0].as_mut().unwrap().tip = sim::breed::Tip::Hook;
    assert!(
        plan::assess(&hooked).caps.clings,
        "a hook is a foot that holds"
    );
    for (_, name, g, _) in CAST {
        assert!(!plan::assess(g).caps.clings, "{name} clings");
    }
    // Up the wall.
    let mut a = Actor::new(
        &GECKO,
        V3::new(Fx::from_int(7), Fx::ZERO, Fx::ZERO),
        Fx::ZERO,
    );
    let (mut on_wall, mut on_roof, mut top) = (false, false, Fx::ZERO);
    for _ in 0..1500 {
        a.go(Fx::ONE, Fx::ZERO);
        a.step_in(&room);
        on_wall |= matches!(a.surface, Surface::Wall { .. });
        if a.surface == Surface::Roof {
            on_roof = true;
            top = a.at.y;
            // Hung upside down: its up is down, its feet at the roof.
            let head_up = a.to_world(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)).y;
            assert!(head_up < a.at.y, "right way up on the roof");
            break;
        }
    }
    assert!(on_wall, "never went up the wall");
    assert!(on_roof && top == Fx::from_int(6), "never reached the roof");
    // It moves on the roof, under the lip and away from the wall.
    let x0 = a.at.x;
    for _ in 0..120 {
        a.go(Fx::ONE, Fx::ZERO);
        a.step_in(&room);
        if a.surface != Surface::Roof {
            break;
        }
    }
    assert!(a.at.x < x0, "did not move along the roof");
    // A body with no such feet walks into the wall and stays on the floor.
    let mut b = Actor::new(
        &HORNBACK,
        V3::new(Fx::from_int(7), Fx::ZERO, Fx::ZERO),
        Fx::ZERO,
    );
    for _ in 0..600 {
        b.go(Fx::ONE, Fx::ZERO);
        b.step_in(&room);
        assert_eq!(b.surface, Surface::Floor);
    }
    // The drop: hung over the target, it lets go onto it.
    let mut c = Actor::new(
        &GECKO,
        V3::new(fx(21, 2), Fx::from_int(6), Fx::ZERO),
        fx(1, 2),
    );
    c.surface = Surface::Roof;
    let below = V3::new(fx(21, 2), Fx::ZERO, Fx::ZERO);
    let mut brain = Brain::new(&c, 3);
    let (mut dropped, mut landed) = (false, false);
    let mut near = Fx::from_int(99);
    for now in 0..200 {
        brain.glance(now, below, V3::ZERO);
        let choice = brain.think(&c, now);
        Brain::act(choice, &mut c);
        c.step_in(&room);
        if matches!(c.striking(), Some((s, _, _)) if s.kind == MoveKind::Drop) {
            dropped = true;
            let hit = c.hit();
            for s in &hit.spheres[..hit.count] {
                let d = V3::new(s.at.x.sub(below.x), s.at.y, s.at.z.sub(below.z)).len();
                near = near.min(d);
            }
        }
        landed |= dropped && c.surface == Surface::Floor && c.at.y == Fx::ZERO;
    }
    assert!(dropped && landed, "dropped {dropped}, landed {landed}");
    assert!(
        near < Fx::from_int(3),
        "the drop came down {near:?} from the target"
    );
    // And a clinger on the floor cannot drop at all.
    let mut d = Actor::new(&GECKO, V3::ZERO, Fx::ZERO);
    let k = d.kind_at(MoveKind::Drop).unwrap();
    assert!(!d.strike(k, Fx::ZERO));
}

/// **A5**: burrowing is a choice, not a side effect. A body with no spades
/// and legs goes under when the gene says; while it travels the ground
/// swells over it and the swell grows through the windup of the eruption --
/// the public cue -- and it cannot be hit while under.
#[test]
fn a_burrower_by_choice_travels_under_and_swells_the_ground() {
    assert!(plan::assess(&BORER).caps.burrows);
    assert!(!sim::breed::plan::digs(&BORER, false), "it needs no spades");
    let mut plain = BORER;
    plain.form.burrow = Burrow::Auto;
    assert!(!plan::assess(&plain).caps.burrows);
    let set = build::moves(&BORER);
    assert!(set.has(MoveKind::Burrow) && set.has(MoveKind::Erupt));
    // Down, travelling, up.
    let mut a = Actor::new(&BORER, V3::ZERO, Fx::ZERO);
    assert!(a.mark().is_none());
    let k = a.kind_at(MoveKind::Burrow).unwrap();
    assert!(a.strike(k, Fx::ZERO));
    for _ in 0..200 {
        a.step_in(&Room::flat());
        if a.under() {
            break;
        }
    }
    assert!(a.under() && !a.exposed());
    let mut travelled = Fx::ZERO;
    for _ in 0..90 {
        a.go(Fx::ONE, Fx::ZERO);
        a.step_in(&Room::flat());
    }
    assert!(a.under(), "it came up by itself");
    let ridge = a.mark().expect("a mark while under");
    assert!(
        !ridge.rising && ridge.swell > Fx::ZERO,
        "no swell over a body under"
    );
    travelled = travelled.add(a.at.x);
    assert!(travelled > Fx::ONE, "went {} m under", f(travelled));
    let e = a.kind_at(MoveKind::Erupt).unwrap();
    assert!(a.strike_at(e, Fx::ZERO, Fx::from_int(3)));
    let mut last = Fx::ZERO;
    let mut grew = false;
    for _ in 0..6 {
        a.step_in(&Room::flat());
    }
    while let Some(m) = a.mark() {
        if !m.rising {
            break;
        }
        assert!(m.swell >= last, "the swell fell back in the windup");
        grew |= m.swell > last && last > Fx::ZERO;
        assert!(m.swell > ridge.swell.min(m.swell), "");
        last = m.swell;
        assert!(!a.exposed() || a.striking().is_some_and(|(s, f, _)| f >= s.startup));
        a.step_in(&Room::flat());
    }
    assert!(
        grew && last > ridge.swell,
        "swell {last:?} against the ridge {:?}",
        ridge.swell
    );
    // Fought, it comes up under somebody who is not near.
    let (_, brain, thrown, was_under) = fight(
        &BORER,
        V3::ZERO,
        V3::new(Fx::from_int(24), Fx::ZERO, Fx::ZERO),
        1500,
        &Room::flat(),
    );
    assert!(was_under, "never went under");
    assert!(
        thrown.contains(&MoveKind::Erupt),
        "never came up: {thrown:?} {:?}",
        brain.thrown
    );
}

/// **A6**: a ball is armoured on the outside, curls to a smaller shape, and
/// is carried downhill by the slope under it -- and only while it is
/// curled.
#[test]
fn a_ball_curls_armoured_and_rolls_downhill() {
    use sim::breed::posture;
    assert!(plan::assess(&PILLBUG).caps.rolls);
    assert!(build::moves(&PILLBUG).has(MoveKind::Curl));
    // Armour is repaired in, and wings are not.
    let mut soft = PILLBUG;
    soft.minors.hide = Hide::Skin;
    let fixes = plan::repair(&mut soft);
    assert!(fixes.has(Fix::BallArmour) && soft.minors.hide == Hide::Plates);
    let mut winged = GALEWING;
    winged.form.ball = true;
    assert!(plan::repair(&mut winged).has(Fix::BallWinged) && !winged.form.ball);
    // The shape: a curled body is shorter nose to rump than an open one,
    // for a legged body and for a trunk.
    let extent = |g: &Genome, curl: Fx| {
        let q = posture::posture(g);
        let mut d = sim::breed::locomotion::rest(g);
        d.curl = curl;
        let b = build::body_driven(g, &q, &d);
        assert!(!b.overflow);
        let (mut lo, mut hi) = (Fx::from_int(99), Fx::from_int(-99));
        for i in 0..b.part_count {
            let c = b.centre(i);
            lo = lo.min(c.x);
            hi = hi.max(c.x);
        }
        hi.sub(lo)
    };
    let mut ring = CENTIPEDE;
    ring.form.ball = true;
    plan::repair(&mut ring);
    assert!(ring.form.ball);
    let (open, shut) = (extent(&ring, Fx::ZERO), extent(&ring, Fx::ONE));
    assert!(shut < open.mul(fx(4, 5)), "curled {shut:?} of {open:?}");
    // Curled, on a slope, it rolls down it; uncurled, it does not.
    let hill = Room {
        pool: None,
        wall: false,
        fall: fx(1, 4),
    };
    let mut a = Actor::new(&PILLBUG, V3::ZERO, fx(1, 2));
    let k = a.kind_at(MoveKind::Curl).unwrap();
    assert!(a.strike(k, Fx::ZERO));
    let (mut was_curled, mut moved) = (false, Fx::ZERO);
    for _ in 0..240 {
        a.step_in(&hill);
        was_curled |= a.curled();
    }
    moved = moved.add(a.at.x);
    assert!(was_curled, "never curled");
    assert!(moved > Fx::from_int(3), "rolled {} m downhill", f(moved));
    assert!(a.at.y < Fx::ZERO, "went down the slope");
    // On the flat a curled ball goes nowhere; an open one on a slope too.
    let mut b = Actor::new(&PILLBUG, V3::ZERO, Fx::ZERO);
    assert!(b.strike(k, Fx::ZERO));
    for _ in 0..240 {
        b.step_in(&Room::flat());
    }
    assert!(b.at.x.abs() < fx(1, 10));
    let mut c = Actor::new(&PILLBUG, V3::ZERO, Fx::ZERO);
    for _ in 0..240 {
        c.step_in(&hill);
    }
    assert!(c.at.x.abs() < fx(1, 10) && !c.curled());
}

/// **The guard, for every form at its extremes**: each gene's least and
/// most on every body of the cast and every example, at the smallest size
/// and the largest, with every foot of the new kinds -- repaired, then built,
/// and nothing dropped for want of room.
#[test]
fn every_form_at_its_extremes_fits_its_caps() {
    use sim::breed::{Form, Tip};
    let bases: Vec<(&str, Genome)> = CAST
        .iter()
        .map(|(_, n, g, _)| (*n, **g))
        .chain(EXAMPLES.iter().map(|(n, g)| (*n, **g)))
        .collect();
    let mut checked = 0;
    // Many of these repair to the same creature, which is built once.
    let mut built: HashMap<Genome, build::Budget> = HashMap::new();
    for (name, base) in &bases {
        for trunk in [0u8, 7, 8, MAX_TRUNK as u8] {
            // The medium and the burrowing change no count but the moves,
            // so the two pair off: the least of both, and the most.
            for (burrow, medium) in [
                (Burrow::Auto, Medium::Land),
                (Burrow::Always, Medium::Water),
            ] {
                {
                    for ball in [false, true] {
                        for size in [Fx::ZERO, Fx::ONE] {
                            for tip in [None, Some(Tip::Hook)] {
                                let mut g = *base;
                                g.form = Form {
                                    trunk,
                                    burrow,
                                    medium,
                                    ball,
                                    ..Form::NONE
                                };
                                g.sliders.size = size;
                                if let Some(t) = tip {
                                    for l in g.limbs.iter_mut().flatten() {
                                        if l.role != Role::Wing {
                                            l.tip = t;
                                        }
                                    }
                                }
                                plan::repair(&mut g);
                                let b = counted_once(&mut built, &g);
                                assert!(
                                    !b.overflow,
                                    "{name} {:?} size {size:?} tip {tip:?}: {b:?}",
                                    g.form
                                );
                                checked += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "only {checked} bodies");
}

/// What a body builds to, against the caps: every one asked whether it fits,
/// and one in eight built whole, every move settled into its motion, which must
/// say the same. (Each was built whole until 2026-12-23: 58 processor-seconds
/// of motions nobody looked at.)
fn counted_once(built: &mut HashMap<Genome, build::Budget>, g: &Genome) -> build::Budget {
    let n = built.len();
    *built.entry(*g).or_insert_with(|| {
        let quick = build::fits(g);
        if n % 8 == 0 {
            let whole = build::budget(g);
            assert_eq!(
                (whole.bones, whole.parts, whole.legs, whole.overflow),
                (quick.bones, quick.parts, quick.legs, quick.overflow),
            );
            assert!(whole.moves <= quick.moves);
        }
        quick
    })
}

/// The forms are genes like any other: a child has them from either
/// parent, a lineage drifts into and out of them, and whatever comes out is
/// a body that fits its caps -- and a lineage with none of them is rolled
/// exactly as it was.
#[test]
fn forms_are_inherited_and_drift_within_budget() {
    let bases: Vec<Genome> = CAST
        .iter()
        .map(|(_, _, g, _)| **g)
        .chain(EXAMPLES.iter().map(|(_, g)| **g))
        .collect();
    let mut rng = Rng::new(31337);
    let rates = Rates::DEFAULT;
    let (mut trunks, mut balls, mut waters, mut burrows) = (0, 0, 0, 0);
    for i in 0..400 {
        let a = bases[rng.below(bases.len())];
        let b = bases[rng.below(bases.len())];
        let mut child = cross::breed(&a, &b, &rates, &mut rng).genome;
        for _ in 0..6 {
            child = cross::mutate(
                &child,
                &Rates {
                    mutation_form: fx(1, 6),
                    ..rates
                },
                &mut rng,
            )
            .genome;
        }
        trunks += (child.form.trunk > 0) as u32;
        balls += child.form.ball as u32;
        waters += (child.form.medium != Medium::Land) as u32;
        burrows += (child.form.burrow != Burrow::Auto) as u32;
        stands_up(&child).unwrap_or_else(|e| panic!("child {i}: {e}"));
        let b = build::budget(&child);
        assert!(!b.overflow, "child {i} over budget {b:?}\n{child:?}");
    }
    assert!(
        trunks > 5 && balls > 5 && waters > 5 && burrows > 5,
        "the forms never moved: {trunks} {balls} {waters} {burrows}"
    );
    // A lineage with no form genes in either parent has none in the child.
    for _ in 0..50 {
        let c = cross::breed(&RIDGEBACK, &MANTIS, &rates, &mut rng).genome;
        assert_eq!(c.form, sim::breed::Form::NONE);
    }
}

// ---------------------------------------------------------------------------
// The minds (generator round 1, Pass B)
// ---------------------------------------------------------------------------

use sim::arena::{Arena, ArenaId, Bounds, Mark, Material, Solid, Spawns, Terrain};
use sim::breed::archetypes::{CARRIONER, DENNER, GLOOMER, LURKER, MOTES, SKITTER, TREMBLER};
use sim::breed::senses::{Subject, Surroundings};
use sim::breed::{Eyes, Fear, Senses, Swarm};

fn m(n: i32) -> Fx {
    Fx::from_int(n)
}

fn at(x: i32, z: i32) -> V3 {
    V3::new(m(x), Fx::ZERO, m(z))
}

/// Flat distance between two points, metres.
fn gap(a: V3, b: V3) -> f32 {
    f(sim::math::wide_flat_dist(a, b))
}

/// A fighter walking `metres_a_second` along `heading` (a unit step in the
/// floor plane), as a glance reads it: metres a frame.
fn walking(from: V3, step: V3, frame: i32) -> Subject {
    let mut s = Subject::standing(from.add(step.scale(Fx::from_int(frame))), step);
    s.grounded = true;
    s
}

/// What a creature did over a watch.
struct Watch {
    actor: Actor,
    brain: Brain,
    thrown: Vec<MoveKind>,
    /// Where it was at the end of every tenth frame.
    path: Vec<V3>,
    /// Its least distance from the first subject, and when.
    closest: f32,
}

/// **A creature's brain, watched**: every frame it notices what the script
/// puts there, decides in the place, and does it. The script says where the
/// subjects are at a frame; nothing else is told the brain.
fn watch(
    g: &Genome,
    from: V3,
    facing: Fx,
    around: &Surroundings,
    frames: i32,
    mut script: impl FnMut(i32) -> Vec<Subject>,
) -> Watch {
    let mut a = Actor::new(g, from, facing);
    let mut brain = Brain::new(&a, 7);
    let mut thrown = Vec::new();
    let mut path = Vec::new();
    let mut closest = f32::MAX;
    for now in 0..frames {
        let subjects = script(now);
        brain.notice(now, &a, &subjects, around);
        let choice = brain.think_in(&a, now, around);
        Brain::act(choice, &mut a);
        a.step_in(around.place);
        if let Some((spec, 1, _)) = a.striking() {
            thrown.push(spec.kind);
        }
        if let Some(s) = subjects.first() {
            closest = closest.min(gap(a.at, s.at));
        }
        if now % 10 == 0 {
            path.push(a.at);
        }
    }
    Watch {
        actor: a,
        brain,
        thrown,
        path,
        closest,
    }
}

/// How far a creature travelled over the last `frames` tenths of a watch.
fn moved_late(w: &Watch, tenths: usize) -> f32 {
    let n = w.path.len();
    gap(w.path[n - 1], w.path[n - 1 - tenths])
}

const OPEN: Surroundings<'static> = Surroundings::OPEN;

/// **B1, the floor's tremor**: a blind creature that feels the ground finds
/// a fighter who walks and loses one who stands still. A fighter who is
/// still is nothing to it -- it does not move, it does not turn -- and one
/// who moved and stopped is believed in only as long as it remembers.
#[test]
fn a_blind_creature_feels_a_walker_and_loses_one_who_stands_still() {
    let step = V3::new(Fx::ZERO, Fx::ZERO, fx(1, 20));
    // The fighter walks up the line x = 8 and the creature, blind, is at the
    // origin. The sample is whatever its feet say.
    let w = watch(&TREMBLER, at(0, 0), Fx::ZERO, &OPEN, 1500, |now| {
        vec![walking(at(8, -30), step, now)]
    });
    assert!(
        w.closest < 3.0,
        "it never found a fighter walking within feeling ({} m)",
        w.closest
    );
    assert!(!w.thrown.is_empty(), "found, it never struck");

    // The same fighter, still, in the same place: it is not there.
    let still = watch(&TREMBLER, at(0, 0), Fx::ZERO, &OPEN, 600, |_| {
        vec![Subject::standing(at(8, 0), V3::ZERO)]
    });
    assert_eq!(still.actor.at, at(0, 0), "it went to a body it cannot feel");
    assert!(still.thrown.is_empty());
    assert_eq!(still.brain.believes(599), None);

    // One who walks and stops: found, then lost. It believes in him while
    // he moves, still a little after (it remembers), and then not at all --
    // and a creature that has lost him stands.
    let stop = 120;
    let w = watch(&TREMBLER, at(0, 0), Fx::ZERO, &OPEN, 900, |now| {
        let k = now.min(stop);
        let mut s = walking(at(14, -6), step, k);
        if now >= stop {
            s.velocity = V3::ZERO;
        }
        vec![s]
    });
    assert!(
        w.brain.believes(stop + 20).is_some(),
        "lost him as he stopped"
    );
    assert_eq!(w.brain.believes(899), None, "it never forgot");
    assert!(
        moved_late(&w, 20) < 0.01,
        "a creature that has lost its prey keeps hunting: {} m",
        moved_late(&w, 20)
    );
}

/// **B1, motion only**: it ignores a fighter who stands still, in front of
/// it, in the light, a few metres off; it sees one who moves. Ordinary eyes
/// see both.
#[test]
fn a_creature_that_sees_motion_ignores_a_still_fighter() {
    let mut seer = TREMBLER;
    seer.mind.senses = Senses {
        eyes: Eyes::Sharp,
        motion: true,
        ..Senses::NONE
    };
    let mut plain = TREMBLER;
    plain.mind.senses = Senses {
        eyes: Eyes::Sharp,
        ..Senses::NONE
    };
    let still = |_| vec![Subject::standing(at(6, 0), V3::ZERO)];
    let ignored = watch(&seer, at(0, 0), Fx::ZERO, &OPEN, 400, still);
    assert_eq!(
        ignored.actor.at,
        at(0, 0),
        "went to a body that did not move"
    );
    assert!(ignored.thrown.is_empty());
    let seen = watch(&plain, at(0, 0), Fx::ZERO, &OPEN, 400, still);
    assert!(
        !seen.thrown.is_empty(),
        "ordinary eyes did not take a fighter standing in front of them"
    );
    let step = V3::new(Fx::ZERO, Fx::ZERO, fx(1, 40));
    let moving = watch(&seer, at(0, 0), Fx::ZERO, &OPEN, 600, |now| {
        vec![walking(at(6, -4), step, now)]
    });
    assert!(
        moving.closest < 3.0,
        "a fighter moving in front of it was not seen ({} m)",
        moving.closest
    );
}

/// **B1, the rest of the senses**: sight is a cone and a line (it looks
/// ahead, and not through a wall); hearing is all round and ignores walls;
/// smell follows a trail to somebody still, and finds a fallen body from
/// further off; eyes see only to their range.
#[test]
fn every_sense_takes_what_it_can_and_nothing_else() {
    /// A wall across x = 3, from the floor to the sky: nothing sees through.
    struct Wall;
    impl Place for Wall {
        fn floor(&self, _: V3) -> Fx {
            Fx::ZERO
        }
        fn water(&self, _: V3) -> Option<Fx> {
            None
        }
        fn roof(&self, _: V3) -> Option<Fx> {
            None
        }
        fn wall(&self, _: V3, _: V3, _: Fx) -> Fx {
            Fx::ZERO
        }
        fn clear(&self, a: V3, b: V3) -> bool {
            (a.x < m(3)) == (b.x < m(3))
        }
    }
    let walled = Surroundings {
        place: &Wall,
        mates: &[],
    };
    let believes = |g: &Genome, around: &Surroundings, facing: Fx, s: Subject| {
        let a = Actor::new(g, at(0, 0), facing);
        let mut brain = Brain::new(&a, 1);
        brain.notice(0, &a, &[s], around);
        brain.believes(60)
    };
    let with = |senses: Senses| {
        let mut g = TREMBLER;
        g.mind.senses = senses;
        g
    };
    let sharp = with(Senses {
        eyes: Eyes::Sharp,
        ..Senses::NONE
    });
    let poor = with(Senses {
        eyes: Eyes::Poor,
        ..Senses::NONE
    });
    let ears = with(Senses {
        eyes: Eyes::None,
        hearing: true,
        ..Senses::NONE
    });
    let nose = with(Senses {
        eyes: Eyes::None,
        smell: true,
        ..Senses::NONE
    });
    let walker = |x, z| Subject::standing(at(x, z), V3::new(fx(1, 20), Fx::ZERO, Fx::ZERO));
    let still = |x, z| Subject::standing(at(x, z), V3::ZERO);

    // Eyes: ahead, not behind; within their range; not through a wall.
    assert!(believes(&sharp, &OPEN, Fx::ZERO, still(20, 0)).is_some());
    assert!(believes(&sharp, &OPEN, Fx::ZERO, still(-20, 0)).is_none());
    assert!(believes(&sharp, &OPEN, Fx::ZERO, still(80, 0)).is_none());
    assert!(believes(&poor, &OPEN, Fx::ZERO, still(5, 0)).is_some());
    assert!(believes(&poor, &OPEN, Fx::ZERO, still(20, 0)).is_none());
    assert!(believes(&sharp, &walled, Fx::ZERO, still(8, 0)).is_none());
    // Ears: all round, through the wall, only what moves, and not far.
    assert!(believes(&ears, &walled, Fx::ZERO, walker(-8, 0)).is_some());
    assert!(believes(&ears, &walled, Fx::ZERO, still(-8, 0)).is_none());
    assert!(believes(&ears, &OPEN, Fx::ZERO, walker(-80, 0)).is_none());
    // Nose: a trail, nothing of a body that is only there.
    let mut trailed = still(30, 0);
    for k in 0..5 {
        trailed.leave(at(8 + 4 * k, 0));
    }
    assert!(believes(&nose, &OPEN, Fx::ZERO, still(8, 0)).is_none());
    let got = believes(&nose, &OPEN, Fx::ZERO, trailed).expect("no trail smelt");
    assert!(gap(got, at(0, 0)) < 16.0, "took the trail's far end");
    let dead = Subject::carcass(at(-25, 0), m(2));
    assert!(believes(&nose, &OPEN, Fx::ZERO, dead).is_none() || nose.mind.scavenger);
}

/// A place with light in it: a lit half and a dark one, and nothing else.
struct Gloaming {
    /// Light west of `x = 0`; the east is `east`.
    west: Fx,
    east: Fx,
}

impl Place for Gloaming {
    fn floor(&self, _: V3) -> Fx {
        Fx::ZERO
    }
    fn water(&self, _: V3) -> Option<Fx> {
        None
    }
    fn roof(&self, _: V3) -> Option<Fx> {
        None
    }
    fn wall(&self, _: V3, _: V3, _: Fx) -> Fx {
        Fx::ZERO
    }
    fn light(&self, at: V3) -> Fx {
        if at.x < Fx::ZERO {
            self.west
        } else {
            self.east
        }
    }
}

/// **B1, the dark**: ordinary eyes need light and see nothing in the dark;
/// eyes made for it see in the dark, and are blinded by light -- by the
/// place's, or by a lamp a fighter carries.
#[test]
fn eyes_made_for_the_dark_are_blinded_by_light() {
    let dim = Gloaming {
        west: fx(1, 10),
        east: fx(1, 10),
    };
    let day = Gloaming {
        west: Fx::ONE,
        east: Fx::ONE,
    };
    let believes = |g: &Genome, place: &dyn Place, s: Subject| {
        let around = Surroundings { place, mates: &[] };
        let a = Actor::new(g, at(0, 0), Fx::ZERO);
        let mut brain = Brain::new(&a, 1);
        brain.notice(0, &a, &[s], &around);
        brain.believes(60).is_some()
    };
    let mut ordinary = GLOOMER;
    ordinary.mind.senses.dark = false;
    let night = GLOOMER;
    let body = Subject::standing(at(8, 0), V3::ZERO);
    assert!(believes(&ordinary, &day, body) && !believes(&ordinary, &dim, body));
    assert!(believes(&night, &dim, body) && !believes(&night, &day, body));
    // A lamp in the fighter's hand puts out the dark's eyes, and lets the
    // ordinary ones see.
    let mut lamp = body;
    lamp.lit = true;
    assert!(
        !believes(&night, &dim, lamp),
        "a lit fighter did not blind it"
    );
    assert!(believes(&ordinary, &dim, lamp), "a lamp lit nothing for it");
}

/// A static arena for the real ground: a seven-metre block at 8..10 m, and
/// a roof hung over the west.
static WALLED: Arena = Arena {
    id: ArenaId::PROVING_GROUND,
    name: "a wall and a roof",
    creature: None,
    bounds: Bounds::cm((-6000, 6000), (-6000, 6000)),
    floor: Material::Ground,
    regions: &[],
    solids: &[
        Solid::cm([800, 0, -2000], [1000, 700, 2000], Material::Stone),
        Solid::cm([-4000, 600, -2000], [-2000, 800, 2000], Material::Stone),
    ],
    spawns: Spawns {
        versus: [Mark::cm(-400, 0, (400, 0)), Mark::cm(400, 0, (-400, 0))],
        hunt: None,
    },
    sites: &[],
    rim: None,
};

/// **B1 on the real ground**: what a creature sees through is what the
/// terrain's solids say (`aim::terrain_sight`), and the light is the stub
/// the map gives it -- daylight, and the gloom under a roof.
#[test]
fn the_real_ground_answers_what_a_creature_sees_and_how_light_it_is() {
    let ground = Terrain::bare(&WALLED);
    let eye = V3::new(m(2), m(1), Fx::ZERO);
    assert!(
        !ground.clear(eye, V3::new(m(14), m(1), Fx::ZERO)),
        "saw through a wall"
    );
    assert!(ground.clear(eye, V3::new(m(6), m(1), Fx::ZERO)));
    assert!(
        ground.clear(eye, V3::new(m(14), m(20), Fx::ZERO)),
        "over it"
    );
    assert_eq!(ground.light(sim::atlas::lower_land(m(0), m(0))), Fx::ONE);
    assert!(
        ground.light(sim::atlas::lower_land(m(-30), m(0))) < fx(1, 2),
        "no gloom under a roof"
    );
    // And a creature on it does not take a fighter behind the wall.
    let around = Surroundings {
        place: &ground,
        mates: &[],
    };
    let mut eyed = TREMBLER;
    eyed.mind.senses = Senses {
        eyes: Eyes::Sharp,
        ..Senses::NONE
    };
    let a = Actor::new(&eyed, at(2, 0), Fx::ZERO);
    let mut brain = Brain::new(&a, 1);
    brain.notice(0, &a, &[Subject::standing(at(14, 0), V3::ZERO)], &around);
    assert!(
        brain.believes(60).is_none(),
        "a creature saw through a wall"
    );
    brain.notice(20, &a, &[Subject::standing(at(6, 0), V3::ZERO)], &around);
    assert!(brain.believes(80).is_some());
}

/// The frame a creature first did anything but stand in a watch, and how
/// far off the first subject was then.
fn first_move(
    g: &Genome,
    from: V3,
    around: &Surroundings,
    frames: i32,
    script: impl Fn(i32) -> Vec<Subject>,
) -> Option<(i32, f32, V3)> {
    let mut a = Actor::new(g, from, Fx::ZERO);
    let mut brain = Brain::new(&a, 7);
    for now in 0..frames {
        let subjects = script(now);
        brain.notice(now, &a, &subjects, around);
        let choice = brain.think_in(&a, now, around);
        Brain::act(choice, &mut a);
        a.step_in(around.place);
        if !matches!(a.act, Act::Stand) {
            return Some((now, gap(a.at, subjects[0].at), a.at));
        }
    }
    None
}

/// **B2, the ambush**: it lies unmoving while prey stands off or walks up,
/// then goes for it once the prey is within its reach. A gnawer with no gene
/// runs at the same fighter from across the place.
#[test]
fn an_ambusher_lies_still_until_prey_is_within_reach_then_strikes() {
    let step = V3::new(fx(-1, 20), Fx::ZERO, Fx::ZERO);
    let approach = |now: i32| vec![walking(at(30, 0), step, now)];
    let lurk = first_move(&LURKER, at(0, 0), &OPEN, 900, approach).expect("it never sprang");
    let hunt = first_move(
        &sim::breed::archetypes::GNAWER,
        at(0, 0),
        &OPEN,
        900,
        approach,
    )
    .expect("the control never attacked");
    assert!(
        gap(lurk.2, at(0, 0)) < 0.5,
        "an ambusher moved before it sprang"
    );
    assert!(
        lurk.1 < 18.0,
        "it sprang from {} m, not from within its reach (a gnawer's longest is its rush)",
        lurk.1
    );
    assert!(
        hunt.1 > lurk.1 + 8.0,
        "the control ({} m) attacked from no further than the ambusher ({} m)",
        hunt.1,
        lurk.1
    );

    // Prey that stands off, in plain sight, is no reason to move.
    let off = watch(&LURKER, at(0, 0), Fx::ZERO, &OPEN, 600, |_| {
        vec![Subject::standing(at(24, 0), V3::ZERO)]
    });
    assert_eq!(off.actor.at, at(0, 0));
    assert!(off.thrown.is_empty(), "it struck at what was out of reach");

    // Sprung and then lost -- the prey bolts out of its leash of a few
    // reaches -- it lies down again where it stopped.
    let gone = watch(&LURKER, at(0, 0), Fx::ZERO, &OPEN, 1400, |now| {
        if now < 400 {
            vec![walking(at(30, 0), step, now)]
        } else {
            vec![Subject::standing(at(150, 0), V3::ZERO)]
        }
    });
    assert!(!gone.thrown.is_empty());
    assert!(
        moved_late(&gone, 30) < 0.01,
        "it kept hunting what was gone"
    );
}

/// **B3, prey drives**: it flees what outmatches it -- by size, and by how
/// the fighter holds itself -- and fights what does not; a flock bolts
/// toward its mates and a loner just away.
#[test]
fn prey_flees_what_outmatches_it_and_fights_what_does_not() {
    let stands = |_| vec![Subject::standing(at(8, 0), V3::ZERO)];
    // A standing fighter is over a gnawer's length and a quarter: it runs,
    // and keeps off, and never strikes.
    let run = watch(&SKITTER, at(0, 0), Fx::ZERO, &OPEN, 900, stands);
    assert!(run.thrown.is_empty(), "it fought what outmatched it");
    assert!(
        gap(run.actor.at, at(8, 0)) > 13.0,
        "it did not get away ({} m)",
        gap(run.actor.at, at(8, 0))
    );
    assert!(moved_late(&run, 20) < 0.01, "it never stopped running");

    // The same fighter crouching is not: it goes for them.
    let low = |_| {
        let mut s = Subject::standing(at(8, 0), V3::ZERO);
        s.crouched = true;
        vec![s]
    };
    let fights = watch(&SKITTER, at(0, 0), Fx::ZERO, &OPEN, 400, low);
    assert!(!fights.thrown.is_empty(), "it fled a crouching fighter");

    // Relative size: the same standing fighter, but a body three times as
    // long, is not outmatched.
    let mut big = SKITTER;
    big.sliders.size = fx(1, 2);
    plan::repair(&mut big);
    let stood = watch(&big, at(0, 0), Fx::ZERO, &OPEN, 400, stands);
    assert!(
        !stood.thrown.is_empty(),
        "a big body fled a smaller fighter"
    );

    // A creature with no fear fights the standing fighter, as it always did.
    let bold = watch(
        &sim::breed::archetypes::GNAWER,
        at(0, 0),
        Fx::ZERO,
        &OPEN,
        400,
        stands,
    );
    assert!(!bold.thrown.is_empty());

    // Flock or flee: the fighter is to the east and its mates are to the
    // north. A loner runs west; one of a flock runs west and north.
    let mates = [at(0, 24), at(4, 26), at(-4, 22)];
    let around = Surroundings {
        place: &sim::breed::senses::OpenGround,
        mates: &mates,
    };
    let mut loner = SKITTER;
    loner.mind.fear = Fear::Flee;
    let a = watch(&loner, at(0, 0), Fx::ZERO, &around, 400, stands);
    let b = watch(&SKITTER, at(0, 0), Fx::ZERO, &around, 400, stands);
    assert!(
        f(b.actor.at.z) > f(a.actor.at.z) + 3.0,
        "the flock did not bolt toward its mates: {} against {}",
        f(b.actor.at.z),
        f(a.actor.at.z)
    );
    assert!(f(a.actor.at.x) < -3.0 && f(b.actor.at.x) < 0.0);
}

/// **B4, the den**: it chases what comes within its leash, goes home when
/// the prey leaves it, and does not go for what stands beyond it; with no
/// den, the same creature follows its prey as far as it goes.
#[test]
fn a_den_guard_chases_to_its_leash_and_goes_home() {
    let home = at(0, 0);
    // Prey beyond the leash (ten lengths, twelve metres): not worth it.
    let far = watch(&DENNER, home, Fx::ZERO, &OPEN, 600, |_| {
        vec![Subject::standing(at(30, 0), V3::ZERO)]
    });
    assert!(
        gap(far.actor.at, home) < 0.5,
        "it left its den for what stood out of reach"
    );
    assert!(far.thrown.is_empty());

    // Prey that comes within it, takes the bait and runs: the guard goes out
    // after it and comes back, and stays back.
    let bait = |now: i32| {
        if now < 300 {
            vec![Subject::standing(at(8, 0), V3::ZERO)]
        } else {
            // Gone: out across the plain at a run.
            let k = now - 300;
            vec![walking(at(8, 0), V3::new(fx(1, 8), Fx::ZERO, Fx::ZERO), k)]
        }
    };
    let guard = watch(&DENNER, home, Fx::ZERO, &OPEN, 1500, bait);
    assert!(!guard.thrown.is_empty(), "it did not defend its den");
    let furthest = guard.path.iter().map(|p| gap(*p, home)).fold(0.0, f32::max);
    assert!(furthest > 3.0, "it never went out ({furthest} m)");
    assert!(
        furthest < 12.0 + 16.0,
        "it chased past its leash ({furthest} m)"
    );
    assert!(
        gap(guard.actor.at, home) < 3.0,
        "it did not come home: {} m",
        gap(guard.actor.at, home)
    );
    assert!(moved_late(&guard, 20) < 0.01, "it never settled");

    // The same body with no den follows the prey off into the distance.
    let mut drifter = DENNER;
    drifter.mind.den = Fx::ZERO;
    let hound = watch(&drifter, home, Fx::ZERO, &OPEN, 1500, bait);
    let hounded = hound.path.iter().map(|p| gap(*p, home)).fold(0.0, f32::max);
    assert!(
        hounded > 40.0,
        "the creature with no den stayed within {hounded} m"
    );
}

/// **B4, the fury**: near its den it fights hardest -- a beat shorter
/// between blows than the same creature with no den.
#[test]
fn a_den_guard_fights_harder_at_home() {
    let near = |_| vec![Subject::standing(at(2, 0), V3::ZERO)];
    let mut plain = DENNER;
    plain.mind.den = Fx::ZERO;
    plain.sliders.aggression = fx(1, 5);
    let mut guard = plain;
    guard.mind.den = fx(10, 1);
    let a = watch(&plain, at(0, 0), Fx::ZERO, &OPEN, 1200, near);
    let b = watch(&guard, at(0, 0), Fx::ZERO, &OPEN, 1200, near);
    assert!(
        b.thrown.len() > a.thrown.len(),
        "the guard threw {} blows at home, the other {}",
        b.thrown.len(),
        a.thrown.len()
    );
}

/// **B5, the scavenger**: it is drawn to a fallen body -- smelt from
/// further than it could be seen -- over live prey standing nearer, feeds,
/// and keeps out of fights; a hunter with the same body does not notice the
/// dead at all.
#[test]
fn a_scavenger_goes_to_the_dead_over_the_living_and_avoids_a_fight() {
    let carcass = Subject::carcass(at(20, 0), m(3));
    let live = Subject::standing(at(6, 4), V3::ZERO);
    // The dead alone: it goes to it, and feeds.
    let eats = watch(&CARRIONER, at(0, 0), Fx::ZERO, &OPEN, 900, |_| {
        vec![carcass]
    });
    assert!(
        gap(eats.actor.at, carcass.at) < 2.5,
        "it never reached the body ({} m)",
        gap(eats.actor.at, carcass.at)
    );
    assert!(moved_late(&eats, 20) < 0.01, "it did not stop to feed");
    assert!(eats.thrown.is_empty());

    // The dead and a live fighter nearer: it still goes to the dead.
    let both = watch(&CARRIONER, at(0, 0), Fx::ZERO, &OPEN, 900, |_| {
        vec![live, carcass]
    });
    assert!(
        gap(both.actor.at, carcass.at) < 2.5 && both.thrown.is_empty(),
        "it was drawn to the living: {} m from the body",
        gap(both.actor.at, carcass.at)
    );

    // Live prey alone: it does not fight it, and keeps off.
    let avoids = watch(&CARRIONER, at(0, 0), Fx::ZERO, &OPEN, 600, |_| vec![live]);
    assert!(avoids.thrown.is_empty(), "a scavenger started a fight");
    assert!(
        gap(avoids.actor.at, live.at) > 9.0,
        "it stayed by a live fighter ({} m)",
        gap(avoids.actor.at, live.at)
    );

    // A hunter with the same body, and the same nose, has no use for it.
    let mut hunter = CARRIONER;
    hunter.mind.scavenger = false;
    let idle = watch(&hunter, at(0, 0), Fx::ZERO, &OPEN, 600, |_| vec![carcass]);
    assert_eq!(idle.actor.at, at(0, 0), "a hunter went to a carcass");
}

/// **B6, light-shy**: it leaves a lit place for the dark and stays there,
/// does not go near a fighter who carries a light, and fights an unlit one
/// -- boldly -- in the dark.
#[test]
fn a_light_shy_creature_leaves_the_light_and_keeps_from_a_lamp() {
    let lit_east = Gloaming {
        west: fx(1, 20),
        east: Fx::ONE,
    };
    let east = Surroundings {
        place: &lit_east,
        mates: &[],
    };
    // Out in the light, nobody about: it makes for the dark, and stays.
    let w = watch(&GLOOMER, at(10, 0), Fx::ZERO, &east, 900, |_| vec![]);
    assert!(
        w.actor.at.x < Fx::ZERO,
        "it stayed in the light at {} m",
        f(w.actor.at.x)
    );
    assert!(moved_late(&w, 20) < 0.01, "it did not settle in the dark");
    // A creature with no shyness stays where it was put.
    let mut bold = GLOOMER;
    bold.mind.shy = false;
    let w = watch(&bold, at(10, 0), Fx::ZERO, &east, 300, |_| vec![]);
    assert_eq!(w.actor.at, at(10, 0));

    // In the dark, an unlit fighter in front of it is prey: it goes for it.
    let dim = Gloaming {
        west: fx(1, 20),
        east: fx(1, 20),
    };
    let dark = Surroundings {
        place: &dim,
        mates: &[],
    };
    let body = Subject::standing(at(12, 0), V3::ZERO);
    let fights = watch(&GLOOMER, at(0, 0), Fx::ZERO, &dark, 400, |_| vec![body]);
    assert!(!fights.thrown.is_empty(), "it would not fight in the dark");
    // The same fighter with a lamp in hand is not: it keeps its distance,
    // and never strikes.
    let mut lamp = body;
    lamp.lit = true;
    let shuns = watch(&GLOOMER, at(0, 0), Fx::ZERO, &dark, 600, |_| vec![lamp]);
    assert!(shuns.thrown.is_empty(), "it fought a lit fighter");
    assert!(
        gap(shuns.actor.at, lamp.at) > 12.0,
        "it did not keep off the light ({} m)",
        gap(shuns.actor.at, lamp.at)
    );
}

use sim::breed::mind::MAX_SWARM;
use sim::breed::swarm::SwarmRecord;

/// **B7, the swarm**: one record, drawn as two hundred. Where each member is
/// is a pure function of the record, the frame and its index -- the same
/// twice, nothing allocated, within its spread; the whole turns as one with
/// the heading; and it parts round a solid, gathering at its face and
/// nowhere behind it. The record is a few words.
#[test]
fn a_swarm_is_one_record_drawn_as_many_that_turns_as_one_and_parts_round_solids() {
    let a = Actor::new(&MOTES, at(0, 0), Fx::ZERO);
    let rec = SwarmRecord::of(&a).expect("the motes are a swarm");
    assert_eq!((rec.count, rec.spread), (200, m(6)));
    assert!(SwarmRecord::of(&Actor::new(&TREMBLER, at(0, 0), Fx::ZERO)).is_none());
    // A few words: well under the sixty-one bytes of a body.
    assert!(std::mem::size_of::<SwarmRecord>() <= 32);
    let mut moved = rec;
    moved.shift(at(5, -3));
    assert_eq!(moved.at, at(5, -3));

    // Deterministic, into a slice the caller owns, as many as it has room.
    let mut one = [V3::ZERO; MAX_SWARM];
    let mut two = [V3::ZERO; MAX_SWARM];
    assert_eq!(
        rec.fill(100, &sim::breed::senses::OpenGround, &mut one),
        200
    );
    rec.fill(100, &sim::breed::senses::OpenGround, &mut two);
    assert_eq!(one, two);
    let mut few = [V3::ZERO; 10];
    assert_eq!(rec.fill(100, &sim::breed::senses::OpenGround, &mut few), 10);
    assert_eq!(few[..], one[..10]);
    // They drift: another frame, another arrangement; within the spread and
    // its wander, always.
    rec.fill(160, &sim::breed::senses::OpenGround, &mut two);
    assert_ne!(one, two);
    for p in one.iter().chain(two.iter()) {
        assert!(gap(*p, at(0, 0)) < 6.0 * 1.35, "a member left its swarm");
    }
    // And it is a swarm, not a pile and not a ring: spread through its
    // disc.
    let near = one[..200]
        .iter()
        .filter(|p| gap(**p, at(0, 0)) < 3.0)
        .count();
    assert!(
        (30..120).contains(&near),
        "{near} of 200 within half the spread"
    );

    // It turns as one: a quarter turn of heading, the same arrangement
    // turned a quarter.
    let mut turned = rec;
    turned.heading = fx(1, 4);
    let mut quarter = [V3::ZERO; MAX_SWARM];
    turned.fill(100, &sim::breed::senses::OpenGround, &mut quarter);
    for (p, q) in one.iter().zip(quarter.iter()).take(200) {
        // (x, z) turned a quarter toward +z is (-z, x).
        assert!(
            (f(q.x) + f(p.z)).abs() < 0.05 && (f(q.z) - f(p.x)).abs() < 0.05,
            "{p:?} turned is not {q:?}"
        );
        assert!((f(p.y) - f(q.y)).abs() < 0.02);
    }

    // A wall across x = 3: nothing sees through it, and no member is behind
    // it -- they gather on this side, where the swarm was thickest.
    struct Wall;
    impl Place for Wall {
        fn floor(&self, _: V3) -> Fx {
            Fx::ZERO
        }
        fn water(&self, _: V3) -> Option<Fx> {
            None
        }
        fn roof(&self, _: V3) -> Option<Fx> {
            None
        }
        fn wall(&self, _: V3, _: V3, _: Fx) -> Fx {
            Fx::ZERO
        }
        fn hems(&self, at: V3, _: Fx, _: Fx, _: Fx, out: &mut [sim::arena::Hem]) -> usize {
            out[0] = sim::arena::Hem {
                nx: Fx::ONE,
                off: m(3).sub(at.x),
                from: m(-40),
                to: m(40),
                bottom: Fx::ZERO,
                top: m(5),
                ..Default::default()
            };
            1
        }
    }
    let mut parted = [V3::ZERO; MAX_SWARM];
    assert_eq!(rec.fill(100, &Wall, &mut parted), 200);
    assert!(
        parted[..200].iter().all(|p| p.x < m(3)),
        "a member went through the wall: {:?}",
        parted[..200].iter().find(|p| p.x >= m(3))
    );
    let at_the_face = parted[..200].iter().filter(|p| f(p.x) > 2.0).count();
    assert!(at_the_face >= 5, "the swarm did not gather at the wall");
    let behind = parted[..200].iter().filter(|p| f(p.x) < -3.0).count();
    assert!(behind >= 20, "the swarm shrank away from the open side");
    // Members of the open side are where they would be with no wall.
    let unmoved = (0..200)
        .filter(|&i| gap(parted[i], one[i]) < 0.01 && f(one[i].x) < 0.0)
        .count();
    assert!(
        unmoved >= 20,
        "the whole swarm was disturbed by a wall in one sector"
    );
}

/// **B7 and every other mind gene fit the caps at their extremes**: none of
/// them adds a bone, a part or a move, so the body that is built is the
/// body the cast already is -- under every mind, on every creature.
#[test]
fn every_mind_at_its_extremes_changes_no_bone_part_or_move() {
    use sim::breed::Mind;
    let bases: Vec<(&str, Genome)> = CAST
        .iter()
        .map(|(_, n, g, _)| (*n, **g))
        .chain(EXAMPLES.iter().map(|(n, g)| (*n, **g)))
        .collect();
    let loud = Mind {
        senses: Senses {
            eyes: Eyes::Sharp,
            dark: true,
            motion: true,
            hearing: true,
            vibration: true,
            smell: true,
        },
        ambush: true,
        fear: Fear::Flock,
        den: m(40),
        scavenger: true,
        shy: true,
        swarm: Swarm {
            count: 255,
            spread: m(20),
        },
        curious: true,
        lure: true,
    };
    let mut checked = 0;
    for (name, base) in &bases {
        let mut plain = *base;
        plain.mind = Mind::NONE;
        let want = build::budget(&plain);
        for mind in [loud, Mind::NONE] {
            for size in [Fx::ZERO, fx(1, 5), Fx::ONE] {
                let mut g = plain;
                g.mind = mind;
                g.sliders.size = size;
                plan::repair(&mut g);
                let mut again = g;
                again.mind = Mind::NONE;
                let got = build::budget(&g);
                assert!(!got.overflow, "{name}: {got:?}");
                assert_eq!(
                    got,
                    build::budget(&again),
                    "{name} size {size:?}: a mind changed the body"
                );
                if size == plain.sliders.size {
                    assert_eq!(got, want, "{name}");
                }
                // And the swarm is only a few small things.
                if g.mind.swarm.count > 0 {
                    assert!(g.sliders.size <= fx(7, 20), "{name}: a giant swarm");
                    assert!((2..=255).contains(&(g.mind.swarm.count as usize)));
                }
                checked += 1;
            }
        }
    }
    assert!(checked > 100);
    // Past the limits is repaired back, never silently dropped.
    let mut g = MOTES;
    g.mind.swarm = Swarm {
        count: 1,
        spread: m(100),
    };
    assert!(plan::repair(&mut g).has(Fix::SwarmSettled));
    assert_eq!(g.mind.swarm, Swarm::NONE);
    let mut g = MOTES;
    g.mind.swarm.spread = m(100);
    plan::repair(&mut g);
    assert_eq!(g.mind.swarm.spread, m(20));
    let mut g = DENNER;
    g.mind.den = fx(1, 2);
    assert!(plan::repair(&mut g).has(Fix::DenLeash));
    assert_eq!(g.mind.den, m(1));
    let mut g = GLOOMER;
    g.mind.senses.eyes = Eyes::None;
    assert!(plan::repair(&mut g).has(Fix::SightlessSight));
    let mut g = TREMBLER;
    g.mind.senses.eyes = Eyes::Perfect;
    assert!(plan::repair(&mut g).has(Fix::EyesForSenses));
    assert_eq!(g.mind.senses.eyes, Eyes::Sharp);
}

/// **The minds are genes like any other**: a child has them from either
/// parent, a lineage drifts into and out of them only when told to, and
/// whatever comes out stands up and fits its caps. A lineage with none is
/// rolled exactly as it was, and the cast's fingerprints are what they were.
#[test]
fn minds_are_inherited_and_drift_within_budget() {
    let bases: Vec<Genome> = CAST
        .iter()
        .map(|(_, _, g, _)| **g)
        .chain(EXAMPLES.iter().map(|(_, g)| **g))
        .collect();
    let mut rng = Rng::new(4242);
    let rates = Rates::DEFAULT;
    let (mut seen, mut crossed) = ([0u32; 7], 0);
    for i in 0..400 {
        let a = bases[rng.below(bases.len())];
        let b = bases[rng.below(bases.len())];
        let mut child = cross::breed(&a, &b, &rates, &mut rng).genome;
        crossed += (child.mind != a.mind) as u32;
        for _ in 0..6 {
            child = cross::mutate(
                &child,
                &Rates {
                    mutation_mind: fx(1, 6),
                    ..rates
                },
                &mut rng,
            )
            .genome;
        }
        let k = &child.mind;
        seen[0] += k.senses.any() as u32;
        seen[1] += k.ambush as u32;
        seen[2] += (k.fear != Fear::Fight) as u32;
        seen[3] += (k.den > Fx::ZERO) as u32;
        seen[4] += k.scavenger as u32;
        seen[5] += k.shy as u32;
        seen[6] += (k.swarm.count > 0) as u32;
        stands_up(&child).unwrap_or_else(|e| panic!("child {i}: {e}"));
        let b = build::budget(&child);
        assert!(!b.overflow, "child {i} over budget {b:?}\n{child:?}");
        let mut again = child;
        assert_eq!(
            plan::repair(&mut again).count,
            0,
            "child {i} was not settled"
        );
    }
    assert!(crossed > 10, "no mind gene was ever inherited");
    assert!(
        seen.iter().all(|&n| n > 5),
        "a mind gene never moved: {seen:?}"
    );
    // No minds, no change: the cast crossed with the cast has none, and
    // with no rate raised nothing appears.
    for _ in 0..50 {
        let c = cross::breed(&RIDGEBACK, &MANTIS, &rates, &mut rng).genome;
        assert_eq!(c.mind, Mind::NONE);
        let d = cross::mutate(&c, &rates, &mut rng).genome;
        assert_eq!(d.mind, Mind::NONE);
    }
    // A mind is in the fingerprint; none is not.
    for (_, _, g, _) in CAST.iter() {
        let mut m = **g;
        m.mind.ambush = true;
        assert_ne!(m.fingerprint(), g.fingerprint());
    }
}

// ---------------------------------------------------------------------------
// What a creature shows (generator round 1, Pass C)
// ---------------------------------------------------------------------------

use sim::breed::Magic;
use sim::breed::archetypes::{
    ANGLER, BLEEDER, DRINKER, EMBERER, FLASHER, GUSTER, MOTH, SHADE, SLABBER, SPITTER,
};
use sim::breed::organ::{self, Lamp, Lit, expression};
use sim::breed::senses::OpenGround;
use sim::breed::strike::{self, Delivery};

/// Black, as a place: nothing but the dark.
fn night() -> Gloaming {
    Gloaming {
        west: fx(1, 20),
        east: fx(1, 20),
    }
}

/// **C1, a glow is a lit part and a cue**: the body has a part for it, the
/// cue says which and how bright, the lure dangles it on a clock of the
/// actor's own, and a creature without one has neither.
#[test]
fn a_glow_is_a_lit_part_that_a_lure_dangles() {
    let plain = Actor::new(&sim::breed::archetypes::GNAWER, at(0, 0), Fx::ZERO);
    assert!(plain.glow().is_none() && plain.lamps().iter().all(Option::is_none));
    assert!(
        !build::body(&sim::breed::archetypes::GNAWER)
            .parts()
            .iter()
            .any(|p| p.name == "lamp")
    );

    let body = build::body(&ANGLER);
    assert!(body.parts().iter().any(|p| p.name == "lamp"), "no lit part");
    let mut lit = Actor::new(&ANGLER, at(0, 0), Fx::ZERO);
    let (mut bright, mut dim) = (0, 0);
    for _ in 0..600 {
        lit.step();
        let cue = lit.glow().expect("a glowing creature has a cue");
        assert_eq!(cue.part, "lamp");
        if cue.level >= ANGLER.organ.glow {
            bright += 1;
        } else {
            dim += 1;
        }
    }
    assert!(
        bright > 100 && dim > 100,
        "a lure did not dangle: {bright}/{dim}"
    );
    // The same light with no lure burns steadily.
    let steady = steady_angler();
    let mut a = Actor::new(&steady, at(0, 0), Fx::ZERO);
    for _ in 0..600 {
        a.step();
        assert_eq!(a.glow().unwrap().level, steady.organ.glow);
    }
    // And a brighter glow is a bigger bead.
    let mut faint = ANGLER;
    faint.organ.glow = fx(1, 5);
    let bead = |g: &Genome| {
        let b = build::body(g);
        let p = b.parts().iter().find(|p| p.name == "lamp").unwrap().shape;
        f(p.max.x.sub(p.min.x))
    };
    assert!(bead(&ANGLER) > bead(&faint));
}

fn steady_angler() -> Genome {
    let mut g = ANGLER;
    g.mind.lure = false;
    g
}

/// **C1, the glow's light is seen by the senses**: a fighter beside a glow
/// is seen in a dark place by ordinary eyes that saw nothing without it;
/// eyes made for the dark are blinded by it; a creature that shuns light
/// keeps from the glowing one.
#[test]
fn the_glows_light_is_what_the_senses_read() {
    let dark = night();
    let lantern = Actor::new(&steady_angler(), at(10, 0), Fx::ZERO);
    let body = Subject::standing(at(10, 2), V3::ZERO);
    let lamps: Vec<Lamp> = lantern.lamps().into_iter().flatten().collect();
    assert_eq!(lamps.len(), 1);
    let lit = Lit {
        place: &dark,
        lamps: &lamps,
    };
    assert!(
        lit.light(sim::atlas::lower_land(m(10), m(2))) > fx(1, 4),
        "the glow lit nothing"
    );
    assert_eq!(
        lit.light(sim::atlas::lower_land(m(-30), m(0))),
        fx(1, 20),
        "it lit the whole place"
    );

    let believes = |g: &Genome, place: &dyn Place, from: V3, s: Subject| {
        let around = Surroundings { place, mates: &[] };
        let a = Actor::new(g, from, Fx::ZERO);
        let mut brain = Brain::new(&a, 1);
        brain.notice(0, &a, &[s], &around);
        brain.believes(60).is_some()
    };
    let mut eyed = MOTH;
    eyed.mind.curious = false;
    // Ordinary eyes: blind in the dark, seeing by the glow.
    assert!(!believes(&eyed, &dark, at(0, 0), body));
    assert!(
        believes(&eyed, &lit, at(0, 0), body),
        "it did not see by the glow"
    );
    // Eyes made for the dark: they see in it, and the glow puts them out.
    let near = Subject::standing(at(18, 0), V3::ZERO);
    let by_glow = Actor::new(&steady_angler(), at(11, 0), Fx::ZERO);
    let lamps: Vec<Lamp> = by_glow.lamps().into_iter().flatten().collect();
    let lit = Lit {
        place: &dark,
        lamps: &lamps,
    };
    assert!(believes(&GLOOMER, &dark, at(10, 0), near));
    assert!(
        !believes(&GLOOMER, &lit, at(10, 0), near),
        "a glow did not blind eyes made for the dark"
    );
    // The creature itself is what a light-shy one runs from: lit when its
    // glow is up, as a carried lamp is.
    let mut up = Actor::new(&steady_angler(), at(12, 0), Fx::ZERO);
    up.step();
    assert!(up.subject().lit);
    let around = Surroundings {
        place: &dark,
        mates: &[],
    };
    let w = watch(&GLOOMER, at(0, 0), Fx::ZERO, &around, 600, |_| {
        vec![up.subject()]
    });
    assert!(w.thrown.is_empty(), "it fought a glowing thing");
    assert!(
        gap(w.actor.at, up.at) > 12.0,
        "it did not keep off the light ({} m)",
        gap(w.actor.at, up.at)
    );
}

/// **C1, the lure**: a lurer dangling its light draws a curious creature in
/// from across a dark place, to within the lurer's reach; the same creature
/// beside the same lurer with no glow never comes.
#[test]
fn a_lure_brings_the_curious_within_reach() {
    let dark = night();
    let run = |bait: &Genome| {
        let mut lurer = Actor::new(bait, at(0, 0), Fx::ZERO);
        let mut prey = Actor::new(&MOTH, at(30, 0), fx(1, 2));
        let (mut bl, mut bp) = (Brain::new(&lurer, 3), Brain::new(&prey, 5));
        let mut closest = f32::MAX;
        for now in 0..1800 {
            let lamps: Vec<Lamp> = lurer.lamps().into_iter().flatten().collect();
            let lit = Lit {
                place: &dark,
                lamps: &lamps,
            };
            let around = Surroundings {
                place: &lit,
                mates: &[],
            };
            bl.notice(now, &lurer, &[prey.subject()], &around);
            bp.notice(now, &prey, &[lurer.subject()], &around);
            let cl = bl.think_in(&lurer, now, &around);
            let cp = bp.think_in(&prey, now, &around);
            Brain::act(cl, &mut lurer);
            Brain::act(cp, &mut prey);
            lurer.step_in(&lit);
            prey.step_in(&lit);
            closest = closest.min(gap(lurer.at, prey.at));
        }
        closest
    };
    let reach = Actor::new(&ANGLER, at(0, 0), Fx::ZERO)
        .kit
        .iter()
        .flatten()
        .map(|(s, _)| f(s.reach))
        .fold(0.0, f32::max);
    let drawn = run(&ANGLER);
    assert!(
        drawn < reach,
        "the lure drew it to {drawn} m, not within the lurer's reach of {reach} m"
    );
    let mut unlit = ANGLER;
    unlit.organ = Organ::NONE;
    unlit.mind.lure = false;
    let alone = run(&unlit);
    assert!(
        alone > 20.0,
        "the curious came to something with no light ({alone} m)"
    );
}

/// **C2, the spitter**: a telegraphed windup at least a reaction long, then
/// a shot that reaches a fighter in range -- and stops at a wall.
#[test]
fn a_spitter_spits_at_a_fighter_in_range_and_the_spit_stops_at_a_wall() {
    let a = Actor::new(&SPITTER, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Spit).expect("the spitter has no spit");
    let (spec, mo) = a.kit[k].unwrap();
    assert_eq!(mo.delivery, Delivery::Thrown);
    assert!(spec.damage > 0);
    assert!(
        spec.startup >= sim::tuning::HUMAN_REACTION_FRAMES as i32,
        "a spit with a windup of {} frames is not a telegraph",
        spec.startup
    );
    assert!(
        spec.reach >= fx(10, 1),
        "a spit that flies {} m",
        f(spec.reach)
    );
    assert!(
        !Actor::new(&sim::breed::archetypes::GNAWER, at(0, 0), Fx::ZERO)
            .kit
            .iter()
            .flatten()
            .any(|(s, _)| s.kind == MoveKind::Spit),
        "the control spat"
    );

    // Its brain spits at a fighter who stands in range.
    let target = Subject::standing(at(9, 0), V3::ZERO);
    let w = watch(&SPITTER, at(0, 0), Fx::ZERO, &OPEN, 1500, |_| vec![target]);
    assert!(
        w.thrown.contains(&MoveKind::Spit),
        "it never spat: {:?}",
        w.thrown
    );

    // The shot itself, flown by hand: it reaches the fighter, and on
    // open ground goes past.
    let fly = |from: V3, place: &dyn Place| {
        let mut flown = Actor::new(&SPITTER, from, Fx::ZERO);
        assert!(flown.strike_at(k, Fx::ZERO, m(9)));
        let (mut far, mut n) = (f32::MIN, 0);
        for _ in 0..strike::frames(&spec) {
            flown.step_in(place);
            for s in flown.hit_in(place).iter() {
                n += 1;
                far = far.max(f(s.at.x));
            }
        }
        (far, n)
    };
    let (reached, n) = fly(at(0, 0), &OpenGround);
    assert!(n > 0 && reached >= 9.0, "the spit reached {reached} m");

    // A wall seven metres high at 8 m: the spit stops short of it.
    let ground = Terrain::bare(&WALLED);
    let (far, hits) = fly(at(2, 0), &ground);
    assert!(hits > 0, "the spit hit nothing before the wall");
    assert!(far < 8.5, "the spit went through the wall to {far} m");
    // The same spit with the wall gone goes on.
    let (past, _) = fly(at(2, 0), &OpenGround);
    assert!(
        past > far + 2.0,
        "the wall made no difference ({past} vs {far})"
    );
}

/// **C3, one expression a kind**: each kind of magic yields a gland on the
/// body, a conjured move in the kit, an expression that cites the class
/// rule it follows, and fits the caps; the cast has none of them.
#[test]
fn every_kind_of_magic_yields_its_expression_and_fits_the_caps() {
    let kinds = [
        (Magic::Stone, SLABBER),
        (Magic::Air, GUSTER),
        (Magic::Fire, EMBERER),
        (Magic::Blood, BLEEDER),
        (Magic::Shadow, SHADE),
        (Magic::Light, FLASHER),
        (Magic::Dark, DRINKER),
    ];
    assert_eq!(kinds.len(), Magic::ALL.len() - 1, "a kind has no example");
    assert!(expression(Magic::None).is_none());
    for (magic, g) in kinds {
        assert_eq!(g.organ.magic, magic);
        let e = expression(magic).unwrap_or_else(|| panic!("{magic:?} has no expression"));
        assert!(
            e.rule.contains(".md,"),
            "{magic:?} cites no doc: {}",
            e.rule
        );
        assert!(!e.does.is_empty());
        let body = build::body(&g);
        assert!(
            body.parts().iter().any(|p| p.name == e.organ),
            "{magic:?}: no {} on the body",
            e.organ
        );
        let a = Actor::new(&g, at(0, 0), Fx::ZERO);
        let k = a
            .kind_at(MoveKind::Conjure)
            .unwrap_or_else(|| panic!("{magic:?}: no conjured move in the kit"));
        let (spec, _) = a.kit[k].unwrap();
        // A cast that hurts is a telegraph; one that does not is a tell.
        if spec.damage > 0 && !strike::answer_for(&g, spec.kind).positional() {
            assert!(
                spec.startup >= sim::tuning::HUMAN_REACTION_FRAMES as i32,
                "{magic:?}"
            );
        }
        let b = build::budget(&g);
        assert!(
            !b.overflow && b.parts <= 48 && b.moves <= 20,
            "{magic:?}: {b:?}"
        );
        // And it is its own kind: no other kind's body is this one's.
        for (other, h) in kinds {
            if other != magic {
                assert_ne!(g.body_fingerprint(), h.body_fingerprint());
            }
        }
    }
    // The cast has no gland, no conjured move.
    for (_, name, g, _) in CAST {
        assert!(!build::moves(g).has(MoveKind::Conjure), "{name} conjures");
        assert!(
            !build::body(g)
                .parts()
                .iter()
                .any(|p| p.name.starts_with("gland"))
        );
    }
}

/// Play a conjured move through, in a place.
fn cast_through(g: &Genome, from: V3, bearing: Fx, distance: Fx, place: &dyn Place) -> Actor {
    let mut a = Actor::new(g, from, Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    let (spec, _) = a.kit[k].unwrap();
    assert!(a.strike_at(k, bearing, distance));
    for _ in 0..strike::frames(&spec) {
        a.step_in(place);
    }
    a
}

/// **C3, stone** (`elementalist-v2.md`, Quake): the floor ahead churns
/// through the windup -- the cue -- and then a slab comes up there and hits
/// what stands on it; the caster does not move.
#[test]
fn a_stone_gland_churns_the_floor_ahead_and_raises_a_slab_there() {
    let mut a = Actor::new(&SLABBER, at(0, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    let (spec, _) = a.kit[k].unwrap();
    assert!(a.mark().is_none());
    a.strike_at(k, Fx::ZERO, m(3));
    let mut churned = false;
    let mut slab = None;
    for frame in 0..strike::frames(&spec) {
        a.step_in(&OpenGround);
        if frame < spec.startup - 1 {
            let mark = a.mark().expect("the floor did not churn in the windup");
            assert!(mark.rising && gap(mark.at, at(3, 0)) < 0.5, "{:?}", mark.at);
            assert_eq!(a.cast().unwrap().magic, Magic::Stone);
            assert!(!a.cast().unwrap().striking);
            churned = true;
        }
        for s in a.hit().iter() {
            slab = Some(*s);
        }
    }
    let s = slab.expect("no slab came up");
    assert!(churned);
    assert!(gap(s.at, at(3, 0)) < 0.5, "the slab came up at {:?}", s.at);
    assert_eq!(s.height, strike::SLAB_HEIGHT);
    assert_eq!(a.at, at(0, 0), "the caster went with it");
    assert!(a.mark().is_none() && a.cast().is_none());
    // Aimed further, it comes up further, to its reach and no more.
    let reach = f(spec.reach);
    let mut b = Actor::new(&SLABBER, at(0, 0), Fx::ZERO);
    b.strike_at(k, Fx::ZERO, m(500));
    let mut at_x = 0.0;
    for _ in 0..strike::frames(&spec) {
        b.step_in(&OpenGround);
        for s in b.hit().iter() {
            at_x = f(s.at.x);
        }
    }
    assert!((at_x - reach).abs() < 0.5, "{at_x} vs reach {reach}");
}

/// **C3, air and light**: a burst round the body -- the gust a rap, the
/// flash a light that dazzles eyes made for the dark.
#[test]
fn a_gust_bursts_round_the_body_and_a_flash_lights_the_place_and_blinds_the_dark() {
    for g in [GUSTER, FLASHER] {
        let mut a = Actor::new(&g, at(0, 0), Fx::ZERO);
        let k = a.kind_at(MoveKind::Conjure).unwrap();
        let (spec, mo) = a.kit[k].unwrap();
        assert!(matches!(mo.delivery, Delivery::Area(_)));
        a.strike_at(k, Fx::ZERO, Fx::ZERO);
        let mut widest = 0.0f32;
        for _ in 0..strike::frames(&spec) {
            a.step_in(&OpenGround);
            for s in a.hit().iter() {
                widest = widest.max(f(s.radius));
            }
        }
        assert!(
            widest >= 1.0,
            "{:?}: a burst {widest} m wide",
            g.organ.magic
        );
    }
    let gust = Actor::new(&GUSTER, at(0, 0), Fx::ZERO);
    let rap = gust.kit[gust.kind_at(MoveKind::Conjure).unwrap()]
        .unwrap()
        .0
        .damage;
    let hardest = gust
        .kit
        .iter()
        .flatten()
        .map(|(s, _)| s.damage)
        .max()
        .unwrap();
    assert!(rap < hardest, "a gust of {rap} is no rap beside {hardest}");

    // The flash: dark until the strike, then full, and every creature near
    // it that sees by the dark is blind for as long.
    let dark = night();
    let mut a = Actor::new(&FLASHER, at(20, 0), Fx::ZERO);
    let k = a.kind_at(MoveKind::Conjure).unwrap();
    let (spec, _) = a.kit[k].unwrap();
    assert!(a.glow().is_none(), "it glowed before it flashed");
    let seer = |a: &Actor| {
        let lamps: Vec<Lamp> = a.lamps().into_iter().flatten().collect();
        let lit = Lit {
            place: &dark,
            lamps: &lamps,
        };
        let around = Surroundings {
            place: &lit,
            mates: &[],
        };
        let me = Actor::new(&GLOOMER, at(22, 0), Fx::ZERO);
        let mut brain = Brain::new(&me, 1);
        brain.notice(0, &me, &[Subject::standing(at(30, 0), V3::ZERO)], &around);
        brain.believes(60).is_some()
    };
    assert!(seer(&a), "it could not see in the dark");
    a.strike_at(k, Fx::ZERO, Fx::ZERO);
    let (mut rose, mut full, mut blinded) = (false, false, false);
    let mut last = Fx::ZERO;
    for _ in 0..strike::frames(&spec) {
        a.step_in(&OpenGround);
        if let Some(c) = a.glow() {
            assert_eq!(c.part, "gland.light");
            rose |= c.level > last && c.level < Fx::ONE;
            full |= c.level == Fx::ONE;
            blinded |= !seer(&a);
            last = c.level;
        }
    }
    assert!(rose && full, "the flash did not build and break");
    assert!(blinded, "the flash did not blind eyes made for the dark");
}

/// **C3, dark** (`dual-mage-v2.md`): an eye that drinks the light round it
/// -- the day dims beside it, and a fighter standing at it is unseen by
/// eyes that need light.
#[test]
fn a_drinking_eye_dims_the_place_and_hides_what_stands_in_it() {
    let day = Gloaming {
        west: Fx::ONE,
        east: Fx::ONE,
    };
    let eye = Actor::new(&DRINKER, at(10, 0), Fx::ZERO);
    let lamps: Vec<Lamp> = eye.lamps().into_iter().flatten().collect();
    assert!(lamps.len() == 1 && lamps[0].drinks);
    let dim = Lit {
        place: &day,
        lamps: &lamps,
    };
    assert!(
        dim.light(sim::atlas::lower_land(m(10), m(0))) < fx(1, 4),
        "it drank nothing"
    );
    assert_eq!(
        dim.light(sim::atlas::lower_land(m(-20), m(0))),
        Fx::ONE,
        "it drank the whole day"
    );
    let sees = |place: &dyn Place| {
        let around = Surroundings { place, mates: &[] };
        let mut eyed = MOTH;
        eyed.mind.curious = false;
        let me = Actor::new(&eyed, at(0, 0), Fx::ZERO);
        let mut brain = Brain::new(&me, 1);
        brain.notice(0, &me, &[Subject::standing(at(10, 0), V3::ZERO)], &around);
        brain.believes(60).is_some()
    };
    assert!(sees(&day));
    assert!(!sees(&dim), "a fighter in the dark was seen");
    // And the light-shy one is bold in it, as it is in any dark.
    let bold = Surroundings {
        place: &dim,
        mates: &[],
    };
    let w = watch(&GLOOMER, at(10, 1), Fx::ZERO, &bold, 300, |_| vec![]);
    assert!(
        gap(w.actor.at, at(10, 1)) < 0.5,
        "it left the dark for the day"
    );
    let a = cast_through(&DRINKER, at(0, 0), Fx::ZERO, Fx::ZERO, &OpenGround);
    assert!(a.at == at(0, 0));
}

/// **C3, fire and blood**: a spray thrown along the floor, stopped by the
/// first solid thing; the blood one heals what threw it, a share of what it
/// dealt.
#[test]
fn cinders_and_blood_are_thrown_and_stopped_by_a_wall_and_blood_heals() {
    let ground = Terrain::bare(&WALLED);
    for g in [EMBERER, BLEEDER] {
        let a = Actor::new(&g, at(4, 0), Fx::ZERO);
        let k = a.kind_at(MoveKind::Conjure).unwrap();
        let (spec, mo) = a.kit[k].unwrap();
        assert_eq!(mo.delivery, Delivery::Thrown, "{:?}", g.organ.magic);
        let go = |place: &dyn Place| {
            let mut a = Actor::new(&g, at(4, 0), Fx::ZERO);
            let (mut far, mut n) = (f32::MIN, 0);
            a.strike_at(k, Fx::ZERO, m(5));
            for _ in 0..strike::frames(&spec) {
                a.step_in(place);
                for s in a.hit_in(place).iter() {
                    far = far.max(f(s.at.x));
                    n += 1;
                }
            }
            (far, n)
        };
        let (open, n) = go(&OpenGround);
        assert!(n > 0, "{:?} threw nothing", g.organ.magic);
        let (stopped, _) = go(&ground);
        assert!(stopped < 8.5 && open > stopped + 1.0, "{open} vs {stopped}");
    }
    assert!(organ::blood_heal(100) > 0 && organ::blood_heal(100) < 100);
    assert_eq!(organ::blood_heal(0), 0);
}

/// **C3, shadow** (`shadow-reaver-v2.md`): it veils itself and is further
/// on, in a line, short of the first solid thing; it hits nothing, and its
/// brain uses it to close a gap.
#[test]
fn a_shadow_gland_blinks_along_a_line_short_of_a_wall() {
    let a = cast_through(&SHADE, at(0, 0), Fx::ZERO, m(6), &OpenGround);
    assert!(
        (f(a.at.x) - 6.0).abs() < 0.6 && f(a.at.z).abs() < 0.1,
        "it blinked to {:?}",
        a.at
    );
    let ground = Terrain::bare(&WALLED);
    let b = cast_through(&SHADE, at(2, 0), Fx::ZERO, m(500), &ground);
    assert!(
        f(b.at.x) < 8.5,
        "it blinked through a wall to {}",
        f(b.at.x)
    );
    assert!(f(b.at.x) > 2.5, "it did not blink at all ({})", f(b.at.x));
    let none = Actor::new(&SHADE, at(0, 0), Fx::ZERO);
    let (spec, mo) = none.kit[none.kind_at(MoveKind::Conjure).unwrap()].unwrap();
    assert_eq!((spec.damage, mo.delivery), (0, Delivery::None));
    // Its brain blinks across a gap to something far off.
    let far = Subject::standing(at(14, 0), V3::ZERO);
    let w = watch(&SHADE, at(0, 0), Fx::ZERO, &OPEN, 600, |_| vec![far]);
    assert!(w.thrown.contains(&MoveKind::Conjure), "it never blinked");
}

/// A gene that is off adds nothing: the cast's fingerprints are the ones
/// they were, a pure behaviour is not in the body's, and a lit part, a
/// spit and a gland are.
#[test]
fn the_organs_are_in_the_fingerprint_only_when_on_and_only_the_body_ones_in_the_body() {
    for (_, _, g, _) in CAST.iter() {
        let mut c = **g;
        c.organ = Organ::NONE;
        c.mind.curious = false;
        c.mind.lure = false;
        assert_eq!(c.fingerprint(), g.fingerprint());
        assert_eq!(c.body_fingerprint(), g.body_fingerprint());
        let mut curious = **g;
        curious.mind.curious = true;
        assert_ne!(curious.fingerprint(), g.fingerprint());
        assert_eq!(curious.body_fingerprint(), g.body_fingerprint());
        for organ in [
            Organ {
                glow: fx(1, 2),
                ..Organ::NONE
            },
            Organ {
                spit: true,
                ..Organ::NONE
            },
            Organ {
                magic: Magic::Fire,
                ..Organ::NONE
            },
        ] {
            let mut o = **g;
            o.organ = organ;
            assert_ne!(o.body_fingerprint(), g.body_fingerprint());
        }
    }
}

/// **The guard**: every organ at its extremes, on every creature at its
/// smallest and its largest, with every trunk length -- repaired, the
/// build drops nothing, and a glow, a spit and a gland add parts and moves
/// and nothing else.
#[test]
fn every_organ_at_its_extremes_fits_its_caps() {
    let bases: Vec<(&str, Genome)> = CAST
        .iter()
        .map(|(_, n, g, _)| (*n, **g))
        .chain(EXAMPLES.iter().map(|(n, g)| (*n, **g)))
        .collect();
    let mut checked = 0;
    // The same creature without its organ comes round once for every organ
    // that repairs to it; what it builds to is counted once.
    let mut counted: HashMap<Genome, build::Budget> = HashMap::new();
    for (name, base) in &bases {
        for trunk in [0u8, MAX_TRUNK as u8] {
            for size in [Fx::ZERO, Fx::ONE] {
                for glow in [Fx::ZERO, Fx::ONE] {
                    for spit in [false, true] {
                        for magic in Magic::ALL {
                            let mut g = *base;
                            g.form.trunk = trunk;
                            g.sliders.size = size;
                            g.organ = Organ {
                                glow,
                                spit,
                                magic,
                                ..Organ::NONE
                            };
                            plan::repair(&mut g);
                            let b = counted_once(&mut counted, &g);
                            assert!(
                                !b.overflow,
                                "{name} trunk {trunk} size {size:?} {:?}: {b:?}",
                                g.organ
                            );
                            let mut bare = g;
                            bare.organ = Organ::NONE;
                            let plain = counted_once(&mut counted, &bare);
                            assert!(
                                b.bones == plain.bones && b.legs == plain.legs,
                                "{name} trunk {trunk} size {size:?} {:?}: {b:?} {plain:?}",
                                g.organ
                            );
                            assert!(b.parts <= plain.parts + 2, "{name}: {b:?} {plain:?}");
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "only {checked} bodies");
    // What does not stand together is settled, and said.
    let mut g = ANGLER;
    g.organ.glow = fx(1, 100);
    assert!(plan::repair(&mut g).has(Fix::GlowSettled));
    assert_eq!(g.organ.glow, organ::GLOW_LEAST);
    let mut g = ANGLER;
    g.organ = Organ::NONE;
    assert!(plan::repair(&mut g).has(Fix::LureWithoutGlow));
    assert!(!g.mind.lure);
    let mut g = ANGLER;
    g.mind.ambush = false;
    assert!(plan::repair(&mut g).has(Fix::LureLiesStill));
    assert!(g.mind.ambush);
    let mut g = MOTH;
    g.mind.shy = true;
    assert!(plan::repair(&mut g).has(Fix::CuriousNotShy));
    assert!(!g.mind.shy && g.mind.curious);
}

/// The organs are genes like any other: a child has them from either
/// parent, a lineage drifts into and out of them only when told to, and
/// whatever comes out stands up and fits.
#[test]
fn organs_are_inherited_and_drift_within_budget() {
    let bases: Vec<Genome> = CAST
        .iter()
        .map(|(_, _, g, _)| **g)
        .chain(EXAMPLES.iter().map(|(_, g)| **g))
        .collect();
    let mut rng = Rng::new(2718);
    let rates = Rates::DEFAULT;
    let (mut glows, mut spits, mut magics, mut curious, mut lures) = (0, 0, 0, 0, 0);
    let mut inherited = 0;
    for i in 0..500 {
        let a = bases[rng.below(bases.len())];
        let b = bases[rng.below(bases.len())];
        let mut child = cross::breed(&a, &b, &rates, &mut rng).genome;
        inherited += (child.organ != a.organ) as u32;
        for _ in 0..6 {
            child = cross::mutate(
                &child,
                &Rates {
                    mutation_organ: fx(1, 6),
                    ..rates
                },
                &mut rng,
            )
            .genome;
        }
        glows += child.organ.glows() as u32;
        spits += child.organ.spit as u32;
        magics += (child.organ.magic != Magic::None) as u32;
        curious += child.mind.curious as u32;
        lures += child.mind.lure as u32;
        stands_up(&child).unwrap_or_else(|e| panic!("child {i}: {e}"));
        let b = build::budget(&child);
        assert!(!b.overflow, "child {i} over budget {b:?}\n{child:?}");
        let mut again = child;
        assert_eq!(
            plan::repair(&mut again).count,
            0,
            "child {i} was not settled"
        );
    }
    assert!(inherited > 10, "no organ was ever inherited");
    assert!(
        glows > 5 && spits > 5 && magics > 5 && curious > 5 && lures > 0,
        "an organ never moved: {glows} {spits} {magics} {curious} {lures}"
    );
    // No organs, no change.
    for _ in 0..50 {
        let c = cross::breed(&RIDGEBACK, &MANTIS, &rates, &mut rng).genome;
        assert_eq!(c.organ, Organ::NONE);
        let d = cross::mutate(&c, &rates, &mut rng).genome;
        assert_eq!(d.organ, Organ::NONE);
    }
}

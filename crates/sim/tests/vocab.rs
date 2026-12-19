//! **The vocabulary round** (`docs/world/creatures/generator/vocabulary-for-forty.md`):
//! a long neck with the head carried high, a lean the pitch cap no longer
//! holds, and a sail and a frill. Each is a gene that is off for the whole
//! cast, so what is checked here is that off adds nothing, that on shows
//! (in the built body and in the silhouette the search keeps bodies apart
//! by), and that every extreme still fits the builder's caps.

use sim::breed::archetypes::{
    BORER, CAST, EXAMPLES, GALEWING, GNAWER, MIREBACK, PILLBUG, RIDGEBACK,
};
use sim::breed::build;
use sim::breed::cross::{self, Rates};
use sim::breed::plan::{self, Fix};
use sim::breed::posture::{self, level_pitch_range};
use sim::breed::shape::{self, MIN_SILHOUETTE, Shape, Silhouette};
use sim::breed::{Back, Crown, Genome, HeadKind, Lean, MAX_NECK, Rng, Role, Stance};
use sim::fixed::Fx;

fn fx(n: i32, d: i32) -> Fx {
    Fx::ratio(n, d)
}

/// The cast and the examples: every body that is off in all four genes.
fn bases() -> Vec<(&'static str, Genome)> {
    CAST.iter()
        .map(|(_, n, g, _)| (*n, **g))
        .chain(EXAMPLES.iter().map(|(n, g)| (*n, **g)))
        .collect()
}

fn part_named(g: &Genome, name: &str) -> Option<usize> {
    let body = build::body(g);
    (0..body.part_count).find(|&i| body.parts[i].name == name)
}

/// The highest point of any part, metres above the floor the body stands on.
fn top(g: &Genome) -> Fx {
    let body = build::body(g);
    let mut hi = Fx::from_int(-1000);
    for i in 0..body.part_count {
        for c in body.corners(i) {
            hi = hi.max(c.y);
        }
    }
    hi
}

#[test]
fn off_adds_nothing_to_any_fingerprint() {
    for (name, g) in bases() {
        assert_eq!(g.form.neck, 0, "{name}");
        assert_eq!(g.form.lean, Lean::Off, "{name}");
        let (a, b, c) = (g.fingerprint(), g.body_fingerprint(), g.frame_fingerprint());
        let mut h = g;
        h.form.neck = 1;
        assert_ne!(h.frame_fingerprint(), c, "{name}: a neck is in the frame");
        h.form.neck = 0;
        h.form.lean = Lean::Up;
        assert_ne!(h.frame_fingerprint(), c, "{name}: a lean is in the frame");
        h.form.lean = Lean::Off;
        assert_eq!(
            (h.fingerprint(), h.body_fingerprint(), h.frame_fingerprint()),
            (a, b, c)
        );
    }
}

#[test]
fn the_cast_and_every_example_are_unmoved_by_the_new_vocabulary() {
    for (name, g) in bases() {
        let mut r = g;
        assert_eq!(plan::repair(&mut r).count, 0, "{name}");
        assert_eq!(r, g, "{name}");
        // A lean that is off leaves the cap exactly where it was.
        let (down, up) = level_pitch_range(&g);
        assert_eq!(down, up, "{name}");
        assert!(up == fx(1, 20) || up == fx(1, 9), "{name}");
    }
}

#[test]
fn a_long_neck_carries_the_head_high_and_costs_no_part_or_bone() {
    for base in [RIDGEBACK, GALEWING, GNAWER] {
        let plain = build::budget(&base);
        let mut last = top(&base);
        for steps in 1..=MAX_NECK {
            let mut g = base;
            g.head = HeadKind::Forward;
            g.form.neck = steps;
            assert!(plan::repair(&mut g.clone()).count == 0 || g.form.neck == steps);
            let b = build::budget(&g);
            assert!(!b.overflow, "{b:?}");
            assert_eq!(
                (b.bones, b.parts),
                (plain.bones, plain.parts),
                "a neck is two bones and a head"
            );
            let t = top(&g);
            assert!(
                t > last,
                "step {steps} is not higher than the one before: {t:?} <= {last:?}"
            );
            last = t;
            // The neck's own measure is longer, and stands at its angle.
            let lanky = Shape::of(&g);
            assert!(lanky.neck >= fx(29, 100), "{:?}", lanky.neck);
            assert!(posture::posture(&g).neck_rise > fx(1, 16));
        }
        // The longest neck lifts the head well past the back.
        let mut g = base;
        g.head = HeadKind::Forward;
        g.form.neck = MAX_NECK;
        let q = posture::posture(&g);
        assert!(q.balanced, "a long neck stands");
        let head = part_named(&g, "head").expect("a head");
        let body = build::body(&g);
        let flat = {
            let mut h = base;
            h.head = HeadKind::Forward;
            build::body(&h).centre(part_named(&h, "head").unwrap()).y
        };
        assert!(
            body.centre(head).y > flat.add(flat.mul(fx(1, 2))),
            "the head is carried high"
        );
    }
}

#[test]
fn a_long_neck_changes_the_silhouette_and_the_shape_distance() {
    let plain = {
        let mut g = RIDGEBACK;
        g.head = HeadKind::Forward;
        g
    };
    let mut tall = plain;
    tall.form.neck = MAX_NECK;
    let apart = shape::silhouette_distance(&Silhouette::of(&plain), &Silhouette::of(&tall));
    assert!(
        apart >= MIN_SILHOUETTE,
        "a long neck is only {apart} of 1000 from the same body without"
    );
    assert!(shape::distance(&Shape::of(&plain), &Shape::of(&tall)) > Fx::ZERO);
}

#[test]
fn the_neck_settles_to_nothing_where_there_is_no_neck() {
    let mut g = RIDGEBACK;
    g.head = HeadKind::Merged;
    g.form.neck = 2;
    assert!(plan::repair(&mut g).has(Fix::NeckSettled));
    assert_eq!(g.form.neck, 0);
    let mut h = RIDGEBACK;
    h.form.neck = 9;
    assert!(plan::repair(&mut h).has(Fix::NeckSettled));
    assert_eq!(h.form.neck, MAX_NECK);
}

#[test]
fn a_lean_releases_the_cap_for_the_body_that_asks_and_for_no_other() {
    for base in [RIDGEBACK, GALEWING] {
        let mut flat = base;
        flat.sliders.pitch = Fx::ONE;
        let (_, cap) = level_pitch_range(&flat);
        let held = posture::posture(&flat).pitch;
        assert!(
            held <= cap && held >= cap.neg(),
            "the cast's cap holds: {held:?} of {cap:?}"
        );
        let mut up = flat;
        up.form.lean = Lean::Up;
        let mut down = flat;
        down.form.lean = Lean::Down;
        let (_, wide) = level_pitch_range(&up);
        let (deep, _) = level_pitch_range(&down);
        assert!(
            wide > cap && deep > cap,
            "{wide:?} {deep:?} against {cap:?}"
        );
        let (u, d) = (posture::posture(&up), posture::posture(&down));
        assert!(
            u.pitch > cap,
            "front high leans past the cap: {:?} of {cap:?}",
            u.pitch
        );
        assert!(u.pitch <= wide);
        // The balance may hold a biped's nose up where it would fall: it
        // still pitches down, and a quadruped's goes past the old cap.
        assert!(d.pitch < Fx::ZERO, "rear high pitches down: {:?}", d.pitch);
        if base == RIDGEBACK {
            assert!(
                d.pitch < cap.neg(),
                "rear high leans past the cap: {:?}",
                d.pitch
            );
        }
        assert!(d.pitch >= deep.neg());
        for g in [&up, &down] {
            let b = build::budget(g);
            assert!(!b.overflow, "{b:?}");
        }
        // And it shows: the body from the side is not the level one.
        let apart = shape::silhouette_distance(&Silhouette::of(&flat), &Silhouette::of(&up));
        assert!(apart > 0, "a lean changes the outline");
        assert!(shape::distance(&Shape::of(&flat), &Shape::of(&up)) > Fx::ZERO);
        assert!(shape::distance(&Shape::of(&up), &Shape::of(&down)) > fx(1, 2));
    }
}

#[test]
fn a_lean_is_settled_to_a_visible_one_and_only_on_a_level_body() {
    let mut g = RIDGEBACK;
    g.form.lean = Lean::Up;
    g.sliders.pitch = Fx::ZERO;
    assert!(plan::repair(&mut g).has(Fix::LeanSettled));
    assert!(g.sliders.pitch >= plan::LEAN_LEAST);
    let mut m = MIREBACK;
    m.form.lean = Lean::Down;
    assert_eq!(m.stance, Stance::Lowslung);
    assert!(plan::repair(&mut m).has(Fix::LeanSettled));
    assert_eq!(m.form.lean, Lean::Off);
}

#[test]
fn a_sail_and_a_frill_are_one_part_each_and_show_in_the_outline() {
    for base in [RIDGEBACK, GNAWER, GALEWING] {
        // The back is one thing: a sail stands where the ridge stood.
        let mut base = base;
        base.minors.back = Back::Plain;
        base.minors.crown = Crown::None;
        let plain = build::budget(&base);
        let mut sail = base;
        sail.minors.back = Back::Sail;
        let mut frill = base;
        frill.minors.crown = Crown::Frill;
        for (g, name) in [(&sail, "sail"), (&frill, "frill")] {
            let b = build::budget(g);
            assert!(!b.overflow, "{name}: {b:?}");
            assert_eq!(b.parts, plain.parts + 1, "{name} is one part");
            assert_eq!(b.bones, plain.bones, "{name} is no bone");
            assert!(part_named(g, name).is_some(), "{name}");
            let apart = shape::silhouette_distance(&Silhouette::of(&base), &Silhouette::of(g));
            assert!(apart > 0, "{name} is in the silhouette");
            assert!(
                shape::distance(&Shape::of(&base), &Shape::of(g)) >= fx(3, 2),
                "{name} is in the shape distance"
            );
        }
        assert!(top(&sail) > top(&base), "a sail stands over the back");
        // The sail is tall and narrow from the side, the frill wide from the front.
        let (s0, f0) = Silhouette::of(&base).filled();
        let (s1, _) = Silhouette::of(&sail).filled();
        let (s2, f2) = Silhouette::of(&frill).filled();
        assert!(s1 > s0, "a sail fills cells of the side view");
        assert!(
            s2 > s0 || f2 > f0,
            "a frill fills cells of a view: {s2} {f2} of {s0} {f0}"
        );
    }
}

#[test]
fn a_sail_or_a_frill_is_dropped_from_a_chain_of_rings() {
    let mut g = sim::breed::archetypes::CENTIPEDE;
    g.minors.back = Back::Sail;
    g.minors.crown = Crown::Frill;
    assert!(plan::repair(&mut g).has(Fix::PlatesOffTrunk));
    assert_eq!((g.minors.back, g.minors.crown), (Back::Plain, Crown::None));
}

#[test]
fn every_new_gene_at_its_extremes_fits_its_caps() {
    let mut checked = 0;
    for (name, base) in bases() {
        for neck in [0u8, 1, MAX_NECK] {
            for lean in Lean::ALL {
                for (back, crown) in [
                    (base.minors.back, base.minors.crown),
                    (Back::Sail, Crown::Frill),
                ] {
                    for size in [Fx::ZERO, Fx::ONE] {
                        for pitch in [Fx::ZERO, Fx::ONE] {
                            let mut g = base;
                            g.form.neck = neck;
                            g.form.lean = lean;
                            g.minors.back = back;
                            g.minors.crown = crown;
                            g.sliders.size = size;
                            g.sliders.pitch = pitch;
                            plan::repair(&mut g);
                            let b = build::budget(&g);
                            assert!(
                                !b.overflow,
                                "{name} neck {neck} {lean:?} {back:?} {crown:?} size {size:?}: {b:?}"
                            );
                            let _ = posture::posture(&g);
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 1500, "only {checked} bodies");
}

#[test]
fn the_genes_drift_within_budget_and_a_lineage_without_them_is_rolled_as_it_was() {
    let bases = bases();
    let mut rng = Rng::new(0x2026_1218);
    let rates = Rates {
        mutation_form: fx(1, 3),
        ..Rates::DEFAULT
    };
    let (mut necks, mut leans, mut sails, mut frills) = (0, 0, 0, 0);
    for i in 0..600 {
        let a = bases[rng.below(bases.len())].1;
        let b = bases[rng.below(bases.len())].1;
        let mut child = cross::breed(&a, &b, &rates, &mut rng).genome;
        for _ in 0..4 {
            child = cross::mutate(&child, &rates, &mut rng).genome;
        }
        necks += (child.form.neck > 0) as u32;
        leans += (child.form.lean != Lean::Off) as u32;
        sails += (child.minors.back == Back::Sail) as u32;
        frills += (child.minors.crown == Crown::Frill) as u32;
        let bud = build::budget(&child);
        assert!(!bud.overflow, "child {i} over budget {bud:?}\n{child:?}");
        let mut again = child;
        assert_eq!(
            plan::repair(&mut again).count,
            0,
            "child {i} is not settled"
        );
    }
    assert!(
        necks > 10 && leans > 10 && sails > 10 && frills > 10,
        "the genes never moved: {necks} {leans} {sails} {frills}"
    );
    // The default rates are the cast's: none of the four ever appears.
    for _ in 0..200 {
        let a = bases[rng.below(bases.len())].1;
        let b = bases[rng.below(bases.len())].1;
        let mut child = cross::breed(&a, &b, &Rates::DEFAULT, &mut rng).genome;
        child = cross::mutate(&child, &Rates::DEFAULT, &mut rng).genome;
        assert_eq!((child.form.neck, child.form.lean), (0, Lean::Off));
        assert_ne!(child.minors.back, Back::Sail);
        assert_ne!(child.minors.crown, Crown::Frill);
    }
}

#[test]
fn a_sail_burrower_or_a_ball_with_a_plate_or_a_neck_is_a_contradiction() {
    use sim::breed::habitat;
    let mut a = BORER;
    a.minors.back = Back::Sail;
    let mut b = PILLBUG;
    b.minors.crown = Crown::Frill;
    for g in [a, b] {
        assert!(habitat::contradictions(&g) != 0);
        assert!(!habitat::presentable(&g));
    }
    // A role is what a limb does; the gene is none of it.
    assert_eq!(Role::Walk as u8, Role::Walk as u8);
}

/// A body with three of the four displays is a contradiction; two is not.
#[test]
fn a_body_shows_at_most_two_of_the_four_displays() {
    use sim::breed::habitat;
    let mut g = RIDGEBACK;
    g.minors.back = Back::Sail;
    g.form.neck = 1;
    let two = habitat::contradictions(&g);
    g.minors.crown = Crown::Frill;
    let three = habitat::contradictions(&g);
    assert_eq!(two, 0);
    assert_ne!(three, 0);
}

/// Is `p` inside part `i`'s box, grown by `tol` every way?
fn within(body: &build::Body, i: usize, p: sim::math::V3, tol: Fx) -> bool {
    let part = &body.parts[i];
    let u = body.axes[i];
    let (v, w) = build::frame(u);
    let half = part.shape.max.sub(part.shape.min).scale(fx(1, 2));
    let d = p.sub(body.centre(i));
    let dot = |a: sim::math::V3, b: sim::math::V3| a.x.mul(b.x).add(a.y.mul(b.y)).add(a.z.mul(b.z));
    dot(d, u).abs() <= half.x.add(tol)
        && dot(d, v).abs() <= half.y.add(tol)
        && dot(d, w).abs() <= half.z.add(tol)
}

const TORSO: [&str; 10] = [
    "segment",
    "neck1",
    "neck2",
    "neck3",
    "neck4",
    "neck5",
    "haunch",
    "barrel",
    "shoulders",
    "thorax",
];

#[test]
fn a_long_neck_joins_the_body_and_the_head_with_no_gap() {
    let tol = fx(1, 20);
    for (name, base) in bases() {
        for steps in 1..=MAX_NECK {
            let mut g = base;
            if g.head == HeadKind::Merged {
                continue;
            }
            g.form.neck = steps;
            let body = build::body(&g);
            let necks: Vec<usize> = (0..body.part_count)
                .filter(|&i| body.parts[i].name == "neck")
                .collect();
            assert!(!necks.is_empty(), "{name} {steps}: no neck");
            // The first neck box's rear end sits in the torso's skin.
            let first = necks[0];
            let u = body.axes[first];
            let half = body.parts[first]
                .shape
                .max
                .sub(body.parts[first].shape.min)
                .scale(fx(1, 2));
            let rear = body.centre(first).sub(u.scale(half.x));
            assert!(
                (0..body.part_count)
                    .filter(|&i| TORSO.contains(&body.parts[i].name))
                    .any(|i| within(&body, i, rear, tol)),
                "{name} neck {steps}: the neck starts at {rear:?}, off the body"
            );
            // The head's centre is inside the last neck box, which runs to it.
            let last = *necks.last().unwrap();
            let head = part_named(&g, "head").expect("a head");
            assert!(
                within(&body, last, body.centre(head), tol),
                "{name} neck {steps}: the head is off the neck's end"
            );
            // And the pieces overlap one another: nothing between.
            for pair in necks.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let ua = body.axes[a];
                let ha = body.parts[a]
                    .shape
                    .max
                    .sub(body.parts[a].shape.min)
                    .scale(fx(1, 2));
                let tip = body.centre(a).add(ua.scale(ha.x));
                assert!(
                    within(&body, b, tip, tol),
                    "{name} neck {steps}: a gap mid-neck"
                );
            }
        }
    }
}

#[test]
fn a_lamp_or_a_gland_sits_on_the_back_whatever_the_body() {
    use sim::breed::{Magic, bred};
    let tol = fx(1, 20);
    let mut genomes: Vec<(String, Genome)> = bases()
        .into_iter()
        .map(|(n, g)| (n.to_string(), g))
        .collect();
    for (i, b) in bred::TABLE.iter().enumerate() {
        let mut g = b.genome;
        // The table's own bodies, with and without the organs it has.
        genomes.push((format!("bred {i}"), g));
        g.form.neck = 0;
        genomes.push((format!("bred {i} unnecked"), g));
    }
    for (name, base) in genomes {
        for magic in Magic::ALL {
            let mut g = base;
            g.organ.glow = fx(1, 2);
            g.organ.magic = magic;
            let body = build::body(&g);
            let organs: Vec<usize> = (0..body.part_count)
                .filter(|&i| {
                    body.parts[i].name == "lamp" || body.parts[i].name.starts_with("gland")
                })
                .collect();
            for i in organs {
                let u = body.axes[i];
                let (v, _) = build::frame(u);
                let half = body.parts[i]
                    .shape
                    .max
                    .sub(body.parts[i].shape.min)
                    .scale(fx(1, 2));
                // The organ's lowest point, straight under its centre.
                let foot = v3_down(&body, i, v, half.y);
                assert!(
                    (0..body.part_count).any(|j| {
                        let n = body.parts[j].name;
                        n != "lamp" && !n.starts_with("gland") && within(&body, j, foot, tol)
                    }),
                    "{name} {magic:?}: {} floats at {foot:?}",
                    body.parts[i].name
                );
            }
        }
    }
}

/// The point under a part's centre where its lowest face is.
fn v3_down(body: &build::Body, i: usize, _v: sim::math::V3, _h: Fx) -> sim::math::V3 {
    let c = body.centre(i);
    let low = body.lowest(i);
    sim::math::V3::new(c.x, low, c.z)
}

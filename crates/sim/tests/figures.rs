//! **Two measures of whether two kinds look alike**, side by side: the
//! silhouette the search keeps kinds apart by (`shape::silhouette_distance`,
//! floor 150) and a figure, on trial (`shape::figure_distance`), which adds how
//! thick a body is and how big. Read what came of it in
//! `docs/world/creatures/notes/flesh/numbers.md`, section 7.
//!
//!     ./scripts/cargo.sh test --release -p sim --test figures -- --ignored --nocapture

use sim::breed::archetypes::{self, CAST};
use sim::breed::bred::TABLE;
use sim::breed::build::{self, Body};
use sim::breed::cross::{self, Rates};
use sim::breed::shape::{Figure, figure_distance, figure_parts, silhouette_distance};
use sim::breed::strike::decoration;
use sim::breed::{Genome, Rng};
use sim::fixed::Fx;
use sim::oven;

/// Unlike in one thing at a time, and by how much.
#[test]
fn a_figure_sees_thickness_and_size_and_a_silhouette_does_not() {
    let (_, _, g, _) = CAST[0];
    let body = build::body(g);
    let (a, thick) = (
        Figure::of_body(&body),
        Figure::of_body(&thicker(body, 2, 1)),
    );
    let big = {
        let mut b = Figure::of_body(&body);
        b.long = b.long.add(b.long);
        b
    };
    assert_eq!(figure_distance(&a, &a), 0);
    assert_eq!(figure_distance(&a, &thick), figure_distance(&thick, &a));
    assert_eq!(figure_parts(&a, &big), [0, 0, 50]);
    let [outline, build, size] = figure_parts(&a, &thick);
    assert!(build > outline && size == 0, "{outline} {build} {size}");
}

/// A body with its legs `n / d` times as thick.
fn thicker(mut b: Body, n: i32, d: i32) -> Body {
    let k = Fx::ratio(n, d);
    for l in 0..b.leg_count {
        let leg = b.legs[l];
        for i in [leg.upper, leg.foot] {
            if i == leg.foot && leg.foot == leg.upper {
                continue;
            }
            let s = &mut b.parts[i].shape;
            for (lo, hi) in [(&mut s.min.y, &mut s.max.y), (&mut s.min.z, &mut s.max.z)] {
                let mid = lo.add(*hi).mul(Fx::ratio(1, 2));
                let half = hi.sub(*lo).mul(Fx::ratio(1, 2)).mul(k);
                (*lo, *hi) = (mid.sub(half), mid.add(half));
            }
        }
    }
    b
}

struct Animal {
    name: String,
    body: Body,
    figure: Figure,
}

fn animal(name: String, body: Body) -> Animal {
    let figure = Figure::of_body(&body);
    Animal { name, body, figure }
}

/// `n` animals nobody chose: one of the cast or of the baked kinds, forty
/// generations on alone.
fn strangers(n: usize) -> Vec<(Genome, Animal)> {
    let mut rng = Rng::new(20);
    (0..n)
        .map(|i| {
            let from = rng.below(CAST.len() + TABLE.len());
            let mut g = match from.checked_sub(CAST.len()) {
                None => *CAST[from].2,
                Some(k) => TABLE[k].genome,
            };
            for _ in 0..40 {
                g = cross::mutate(&g, &Rates::DEFAULT, &mut rng).genome;
            }
            (g, animal(format!("s{i}"), build::body(&g)))
        })
        .collect()
}

fn dump(tag: &str, a: &Animal) {
    let f = |x: Fx| x.raw() as f64 / 65536.0;
    println!("animal {tag} {}", a.name.replace(' ', "_"));
    for i in 0..a.body.part_count {
        let (part, u, c) = (&a.body.parts[i], a.body.axes[i], a.body.centre(i));
        let half = part.shape.max.sub(part.shape.min).scale(Fx::ratio(1, 2));
        if decoration(part.name) {
            continue;
        }
        println!(
            "obox {} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
            part.name.replace(' ', "_"),
            f(c.x),
            f(c.y),
            f(c.z),
            f(u.x),
            f(u.y),
            f(u.z),
            f(half.x),
            f(half.y),
            f(half.z)
        );
    }
}

/// Pairs whose answer is known, and the two measures' answers.
///
/// ```text
/// pair <group> <a> <b> <outline> <build> <size>
/// ```
#[test]
#[ignore = "prints; for numbers.md section 7"]
fn two_measures() {
    let say = |group: &str, a: &Animal, b: &Animal| {
        let [o, t, z] = figure_parts(&a.figure, &b.figure);
        assert_eq!(o, silhouette_distance(&a.figure.outline, &b.figure.outline));
        println!(
            "pair {group} {} {} {o} {t} {z}",
            a.name.replace(' ', "_"),
            b.name.replace(' ', "_")
        );
    };
    let mut known: Vec<(Genome, Animal)> = Vec::new();
    for (_, name, g, _) in CAST {
        known.push((*g, animal(format!("cast:{name}"), build::body(g))));
    }
    for (k, e) in TABLE.iter().enumerate().filter(|(_, e)| e.name.is_empty()) {
        let place = ["cavern", "wood"][e.place as usize];
        known.push((
            e.genome,
            animal(format!("{place}:{k}"), build::body(&e.genome)),
        ));
    }
    let strangers = strangers(300);

    // The same animal, another of its kind: as the game spawns a herd's.
    for (g, a) in known.iter().chain(&strangers) {
        for seed in 0..3 {
            let mate = archetypes::vary(g, 1000 + seed);
            say(
                "same:mate",
                a,
                &animal(format!("mate{seed}"), build::body(&mate)),
            );
        }
        say(
            "same:legs1.2",
            a,
            &animal("legs".into(), thicker(a.body, 6, 5)),
        );
        say("legs2", a, &animal("legs".into(), thicker(a.body, 2, 1)));
        // A generation on, no major moved.
        let mut rng = Rng::new(7);
        let next = cross::mutate(g, &Rates::DEFAULT, &mut rng);
        if !next.moved.any() {
            say(
                "same:step",
                a,
                &animal("step".into(), build::body(&next.genome)),
            );
        }
    }
    // Different ones.
    let of = |tag: &str| {
        known
            .iter()
            .filter(|(_, a)| a.name.starts_with(tag))
            .collect::<Vec<_>>()
    };
    for tag in ["cast", "cavern", "wood"] {
        let v = of(tag);
        for (i, (_, a)) in v.iter().enumerate() {
            for (_, b) in &v[i + 1..] {
                say(&format!("other:{tag}"), a, b);
            }
        }
    }
    for (i, (_, a)) in strangers.iter().enumerate() {
        for (_, b) in &strangers[i + 1..] {
            say("other:strangers", a, b);
        }
    }
    // The cavern's, thin and fleshed, every way two could be paired.
    let mut both = Vec::new();
    for (k, e) in TABLE.iter().enumerate() {
        if e.place == 0 && e.name.is_empty() {
            both.push(animal(format!("{k}T"), build::plan_body(&e.genome)));
            both.push(animal(format!("{k}N"), build::fleshed_body(&e.genome)));
        }
    }
    // And with the builds on trial (`flesh`'s, off in the game).
    let was = oven::scalar(oven::Scalar::BredOwnBuild);
    oven::set_scalar(oven::Scalar::BredOwnBuild, 1);
    for (k, e) in TABLE.iter().enumerate() {
        if e.place == 0 && e.name.is_empty() {
            both.push(animal(format!("{k}O"), build::fleshed_body(&e.genome)));
        }
    }
    oven::set_scalar(oven::Scalar::BredOwnBuild, was);
    for (i, a) in both.iter().enumerate() {
        for b in &both[i + 1..] {
            say("cavern_either", a, b);
        }
    }
    for a in known.iter().chain(&strangers).map(|(_, a)| a).chain(&both) {
        dump("one", a);
    }
}

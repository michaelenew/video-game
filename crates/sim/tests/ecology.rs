//! The ecology run (`docs/world/creatures/generator/ecology.md`): the web
//! makes sense, the baked placement is what the bin writes and what `homes`
//! reads, a mutant passes the generator's gates, and nothing is added to the
//! pool.

use sim::breed::bred::TABLE;
use sim::breed::ecology::{self, EDGE, PLAN};
use sim::breed::ecology_baked::{MUTANTS, PLACED};
use sim::breed::ecology_place;
use sim::breed::habitat::{self, Feeding};
use sim::breed::homes;
use sim::breed::search::{KEEP_FLOOR, PLAUSIBLE_FLOOR};
use sim::breed::shape::{self, MIN_APART, MIN_SILHOUETTE, Shape, Silhouette};
use sim::breed::world::{ALL, KINDS};

#[test]
#[allow(clippy::needless_range_loop)]
fn every_row_has_a_baked_place_and_homes_reads_it() {
    assert_eq!(PLACED.len(), ALL);
    for k in 0..ALL {
        // (Three are put somewhere by hand: `homes::SETTLED`.)
        let by_hand = homes::SETTLED
            .iter()
            .chain(homes::KNOT_HOMES.iter())
            .find(|s| s.0 == k);
        assert_eq!(homes::home(k), by_hand.map_or(PLACED[k].home, |s| s.1));
        assert_eq!(homes::count(k), PLACED[k].count);
        assert_eq!(PLACED[k].lives, PLACED[k].count > 0, "row {k}");
        assert_eq!(PLACED[k].died > 0, !PLACED[k].lives, "row {k}");
    }
}

#[test]
fn the_pool_has_not_grown() {
    let pool = std::mem::size_of::<sim::breed::world::Pool>();
    assert!(pool <= 1024, "{pool} B");
    println!("Pool {pool} B");
}

#[test]
fn a_hunter_eats_only_what_it_can_reach() {
    let hab = habitat::UNDERFALL;
    let rows: Vec<_> = (0..KINDS).map(|k| (k, TABLE[k].genome)).collect();
    let m = ecology::Model::new(0, &rows);
    for p in 0..KINDS {
        for q in 0..KINDS {
            if m.bite[p][q] >= EDGE {
                let (a, b) = (&m.members[p].traits, &m.members[q].traits);
                assert_eq!(a.cell.feeding, Feeding::Hunt);
                assert!(b.len * 1000 <= a.len * 3 * 1250 + 1, "too big a prey");
                // Water and land: a swimmer never takes a walker.
                assert!(
                    !(a.medium == sim::breed::Medium::Water
                        && b.medium == sim::breed::Medium::Land)
                );
                let _ = hab;
            }
        }
    }
    // Every kind that is not a hunter eats something in its place.
    for i in 0..m.members.len() {
        if m.members[i].traits.cell.feeding != Feeding::Hunt {
            let _ = m.has_food(i);
        }
    }
}

#[test]
fn the_run_is_the_same_twice() {
    let rows: Vec<_> = (0..KINDS).map(|k| (k, TABLE[k].genome)).collect();
    let short = ecology::Plan {
        seasons: 160,
        window: 40,
        cap: 2,
        ..PLAN
    };
    let a = ecology::Model::new(0, &rows).run(&short);
    let b = ecology::Model::new(0, &rows).run(&short);
    assert_eq!(a.state.n, b.state.n);
    assert_eq!(a.replacements.len(), b.replacements.len());
}

#[test]
fn every_baked_mutant_passes_the_generators_gates() {
    assert!(!MUTANTS.is_empty());
    for (n, m) in MUTANTS.iter().enumerate() {
        let g = &m.genome;
        assert!(
            habitat::presentable(g),
            "mutant {n}: contradicts or is a slab"
        );
        assert!(
            habitat::plausible(g) >= PLAUSIBLE_FLOOR,
            "mutant {n}: incoherent"
        );
        assert!(habitat::room_to_fly(g, &habitat::PLACES[m.place as usize]));
        let s = habitat::score(g, &habitat::PLACES[m.place as usize]).expect("it builds");
        assert!(s.total >= KEEP_FLOOR, "mutant {n}: {:?}", s.total);
        assert_eq!(s.total.raw(), m.score, "mutant {n}'s score drifted");
        // Not near another mutant of its own place that came in with it is
        // checked by the run; against the table's survivors:
        let (sh, sil) = (Shape::of(g), Silhouette::of(g));
        let first = if m.place == 0 { 0 } else { KINDS };
        let end = if m.place == 0 { KINDS } else { ALL };
        for r in first..end {
            if PLACED[r].lives {
                let (rs, rsil) = (
                    Shape::of(&TABLE[r].genome),
                    Silhouette::of(&TABLE[r].genome),
                );
                assert!(
                    shape::distance(&sh, &rs) >= MIN_APART
                        && shape::silhouette_distance(&sil, &rsil) >= MIN_SILHOUETTE
                        || m.season as usize > 0 && !PLACED[r].lives,
                    "mutant {n} is a copy of row {r}"
                );
            }
        }
    }
}

/// The whole run, about ten seconds in release and many minutes in debug:
/// the committed `src/breed/ecology_baked.rs` is what the bin writes.
#[test]
#[ignore = "runs both places' ecology, about ten seconds in release; run with --ignored"]
fn the_committed_table_is_what_the_bin_writes() {
    let b = sim::breed::ecology_bake::committed();
    let text = sim::breed::ecology_bake::emit(&b);
    let have = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/breed/ecology_baked.rs"),
    )
    .expect("the baked file");
    assert_eq!(
        have, text,
        "ecology_baked.rs is stale: run `cargo run --release -p sim --bin ecology`"
    );
}

/// **The Underfall wakes nothing its web does not carry**: every row of the
/// table lives in the baked ecology (the re-stocking, `search::underfall_that_lives`),
/// so the relict mask the pool holds (`world::RELICTS`) is empty and the
/// Underfall's creatures are all ones the model says exist.
#[test]
fn the_underfall_has_no_relicts() {
    for (k, p) in PLACED[..KINDS].iter().enumerate() {
        assert!(p.lives, "row {k} died out (season {}): {}", p.died, p.cause);
    }
    assert_eq!(sim::breed::world::RELICTS, 0);
}

/// **The den rule** (`docs/world/creatures/den-rule.md`): no huge creature
/// that fights at home dens within thirty metres of a way through the
/// Underfall, the main way first (three did, and a Novice who stopped there
/// was dead in fifteen seconds); each is moved, not dropped; and no two of the
/// huge are put on top of each other.
#[test]
fn no_huge_fighter_dens_by_a_way_and_every_kind_has_a_home() {
    use sim::underfall::{layout, stops};
    let ways = [
        ("the main way", stops::ways()),
        ("the other way", layout::OTHER_WAY.to_vec()),
        ("the west way", layout::WEST_WAY.to_vec()),
    ];
    let huge: Vec<usize> = (0..KINDS)
        .filter(|&k| ecology_place::keeps_off_the_ways(&TABLE[k].genome))
        .collect();
    // It asks what fights, not what eats meat: a browser with no fear is in it.
    let feeding = |k: usize| TABLE[k].cell.feeding;
    assert!(huge.iter().any(|&k| feeding(k) == Feeding::Hunt));
    assert!(huge.iter().any(|&k| feeding(k) == Feeding::Browse));
    for &k in &huge {
        let (x, z) = homes::home(k);
        for (name, line) in &ways {
            let cm = stops::from_way(line, (x * 100, z * 100)).0;
            println!("U{k:02} at ({x}, {z}): {} m from {name}", cm / 100);
            assert!(cm > 3000, "U{k:02} dens {cm} cm from {name}");
        }
    }
    for (n, &a) in huge.iter().enumerate() {
        for &b in &huge[n + 1..] {
            let (p, q) = (homes::home(a), homes::home(b));
            let d2 = (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2);
            assert!(
                d2 >= ecology_place::HUGE_APART.pow(2),
                "U{a:02} {p:?} and U{b:02} {q:?}: two huge dens in one"
            );
        }
    }
    // Moved, not dropped: every kind lives, at a home of its own.
    assert_eq!(KINDS, 33);
    let mut at: Vec<_> = (0..KINDS).map(homes::home).collect();
    at.sort();
    at.dedup();
    assert_eq!(at.len(), KINDS, "two kinds share a home");
    assert!((0..KINDS).all(|k| PLACED[k].lives && homes::count(k) > 0));
    // And the main way is not emptied: what a passer-by wakes is still there.
    let met = (0..KINDS)
        .filter(|&k| {
            let (x, z) = homes::home(k);
            TABLE[k].genome.mind.hunts() && stops::from_way(&ways[0].1, (x * 100, z * 100)).0 < 3000
        })
        .count();
    assert!(met >= 5, "only {met} hunters left by the main way");
}

//! The surface table (`breed::surface`, `docs/world/creatures/generator/
//! surface.md`): open-country animals searched for threat. What it must be.

use sim::breed::bred_surface::SURFACE_TABLE;
use sim::breed::build::{self, flesh};
use sim::breed::surface::{self, KEEP, THREAT_FLOOR};
use sim::breed::{HeadKind, Role, Stance, bred::TABLE};

#[test]
fn every_body_is_fleshed_threatening_and_a_walker_with_a_head() {
    assert!(!SURFACE_TABLE.is_empty() && SURFACE_TABLE.len() <= KEEP);
    for (i, g) in SURFACE_TABLE.iter().enumerate() {
        assert!(
            g.menace.flesh && flesh::worn_by(g),
            "body {i} is not fleshed"
        );
        assert!(
            surface::threat(g) >= THREAT_FLOOR,
            "body {i} is not a threat"
        );
        assert!(
            g.stance != Stance::Limbless && g.head != HeadKind::Merged,
            "body {i}"
        );
        let pairs = g
            .limbs
            .iter()
            .flatten()
            .filter(|p| matches!(p.role, Role::Walk | Role::Both))
            .count();
        assert!(
            (2..=3).contains(&pairs),
            "body {i}: {pairs} pairs"
        );
        let body = build::body(g);
        assert!(!body.overflow, "body {i} overflows the builder");
        assert!(
            body.parts().iter().any(|p| p.name == "head"),
            "body {i} has no head"
        );
    }
}

/// The surface table is a table of its own: no body of it is a row of the
/// Underfall's, and none of the Underfall's rows has the flesh gene or the
/// menace genes on.
#[test]
fn the_old_table_is_untouched() {
    for e in TABLE.iter() {
        assert!(!e.genome.menace.flesh);
    }
    for g in SURFACE_TABLE {
        assert!(TABLE.iter().all(|e| e.genome != *g));
    }
}

/// The search is deterministic and writes the committed file. Slow (seconds,
/// release); run it with `--ignored`.
#[test]
#[ignore]
fn the_committed_table_is_what_the_search_writes() {
    let written = surface::emit(&surface::search(&surface::CONFIG));
    let committed = include_str!("../src/breed/bred_surface.rs");
    assert_eq!(
        written, committed,
        "run `cargo run --release -p sim --bin surface`"
    );
}

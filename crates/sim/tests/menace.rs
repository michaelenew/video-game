//! **The menace pass is off for every body that was here before it**: the
//! baked table, the cast and the examples carry [`Menace::NONE`], and build
//! none of its parts.

use sim::breed::bred::TABLE;
use sim::breed::build;
use sim::breed::{Menace, archetypes};

const WEAPONS: [&str; 5] = ["horn", "tusk", "spine", "beak", "claw"];

#[test]
fn every_baked_row_and_every_cast_member_has_no_menace() {
    for (i, e) in TABLE.iter().enumerate() {
        assert_eq!(e.genome.menace, Menace::NONE, "row {i}");
        let body = build::body(&e.genome);
        assert!(
            body.parts().iter().all(|p| !WEAPONS.contains(&p.name)),
            "row {i} has a weapon part"
        );
    }
    for (_, name, g, _) in archetypes::CAST {
        assert_eq!(g.menace, Menace::NONE, "{name}");
    }
}

/// A body with the pass on differs from the same body with it off, in exactly
/// the parts the pass names: so what it adds is only its own.
#[test]
fn the_pass_adds_its_parts_and_nothing_hangs_off_it_when_off() {
    let g = TABLE[30].genome;
    let plain = build::plan_body(&g);
    let mut on = g;
    on.menace = Menace {
        horns: 2,
        horn_len: 2,
        horn_rise: 2,
        horn_out: 1,
        tusks: 2,
        tusk_curve: 1,
        spines: 4,
        spine_height: 2,
        beak: 1,
        ..Menace::NONE
    };
    let dressed = build::plan_body(&on);
    assert_eq!(
        dressed.parts().len(),
        plain.parts().len() + on.menace.parts()
    );
    // Off again, it is the same body, part for part.
    on.menace = Menace::NONE;
    let again = build::plan_body(&on);
    assert_eq!(again.parts().len(), plain.parts().len());
    for (a, b) in again.parts().iter().zip(plain.parts()) {
        assert_eq!(
            (a.name, a.shape.min, a.shape.max),
            (b.name, b.shape.min, b.shape.max)
        );
    }
    assert_eq!(g.fingerprint(), on.fingerprint());
    on.menace.hump = 1;
    assert_ne!(g.fingerprint(), on.fingerprint());
}

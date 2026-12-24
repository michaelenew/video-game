//! **The Shelf** (`docs/world/shelf-r1/`, `shelf-r2/`): what stands on the lid
//! of the Underfall, west and north of where the climb comes out (-24, 574).
//!
//! Each part is in a file of its own, all of them level data in map
//! centimetres, raised into the Underfall's plan by one call ([`put`], from
//! `underfall::plan`). Everything stands on the lid ([`kit::TOP`], 190 m);
//! nothing here is east of x -36 (the Underfall's: the exit, the hole's rim
//! and the sight from the spur's tip into the pit).
//!
//! | id | file | what |
//! | --- | --- | --- |
//! | mountain | [`peak`] | the two-horned mountain, 360 m west; A3 hangs on it |
//! | A1 Tumble | [`tumble`] | a ridge of grey rock rising away to the west |
//! | A3 Hanging Stair | [`peak`] | stones up from the ground, then slabs hung up the tall horn |
//! | the worn way | [`way`] | trodden earth from the exit to both feet, and what lies by it |
//! | S2 tussock mat | [`mat`] | the dense ground by the exit, as ground cover |
//! | S3 the peg | [`peg`] | a stem-stump with a spiral of ledges |
//! | open ground | [`open`] | round 4's lures on the flat, one a file |
//!
//! A natural shape is an outline written once, as data, and the rock follows
//! it by a rule ([`kit::fill`]) with knobs; a thing that moves is a
//! [`crate::drift::Drift`], a function of the frame and never in the snapshot.

pub mod kit;
pub mod mat;
pub mod open;
pub mod peak;
pub mod peg;
pub mod tumble;
pub mod way;

use crate::arena::Solid;
use crate::atlas::Plan;
use crate::drift::Drift;

/// A lure's solids and the things that move.
#[derive(Default)]
pub struct Part {
    pub solids: Vec<Solid>,
    pub drifts: Vec<Drift>,
}

/// Every lure, by name, for the report and the tests.
pub fn parts() -> Vec<(&'static str, Part)> {
    vec![
        ("mountain", peak::mountain()),
        ("A3 hanging stair", peak::stair()),
        ("A1 tumble", tumble::part()),
        ("S2 tussock mat", mat::part()),
        ("S3 peg", peg::part()),
        ("worn way", way::part()),
        ("open ground", open::part()),
    ]
}

/// **Put the Shelf's top on the plan**: one call from `underfall::plan`,
/// after `summit::put`. **A rock already on the plan is not put there
/// twice**: the mountain is still in the Underfall's table
/// (`underfall::summit::PEAK`, the same numbers) and theirs is raised first,
/// so ours is skipped until that line goes.
pub fn put(plan: &mut Plan) {
    for (_, part) in parts() {
        for s in part.solids {
            if !plan.extras.contains(&s) {
                plan.extras.push(s);
            }
        }
        plan.drifts.extend(part.drifts);
    }
}

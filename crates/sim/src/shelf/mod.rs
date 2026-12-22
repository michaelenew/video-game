//! **The Shelf, round 1** (`docs/world/shelf-r1/`): what stands on the lid of
//! the Underfall, west and north of where the climb comes out (-24, 574), so
//! that the first minutes after the climb are worth the climb.
//!
//! Eight lures and a mountain, each in a file of its own, all of them level
//! data in map centimetres, raised into the Underfall's plan by one call
//! ([`put`], from `underfall::plan`). Everything stands on the lid
//! ([`kit::TOP`], 190 m); nothing here is east of x -36 (the Underfall's: the
//! exit, the hole's rim and the sight from the spur's tip into the pit).
//!
//! | id | file | what |
//! | --- | --- | --- |
//! | mountain | [`peak`] | the two-horned mountain, 360 m west; A3 hangs on it |
//! | A1 Tumble | [`tumble`] | a ridge of grey rock rising away to the west |
//! | A2 Bobbers | [`bobbers`] | three moored slabs rising and sinking by a tooth |
//! | A3 Hanging Stair | [`peak`] | slabs hung up the tall horn to a stone gate |
//! | A4 Hawser | [`hawser`] | a braided stone cord laid toward the mountain |
//! | S1 the drover | [`drover`] | a boulder that walks |
//! | S2 tussock mat | [`mat`] | the dense ground by the exit |
//! | S3 the peg | [`peg`] | a stem-stump with a spiral of ledges |
//! | S4 the welling | [`welling`] | a mound with a seep |
//!
//! A natural shape is an outline written once, as data, and the rock follows
//! it by a rule ([`kit::fill`]) with knobs; a thing that moves is a
//! [`crate::drift::Drift`], a function of the frame and never in the snapshot.

pub mod bobbers;
pub mod drover;
pub mod hawser;
pub mod kit;
pub mod mat;
pub mod peak;
pub mod peg;
pub mod tumble;
pub mod welling;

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
        ("A2 bobbers", bobbers::part()),
        ("A4 hawser", hawser::part()),
        ("S1 drover", drover::part()),
        ("S2 tussock mat", mat::part()),
        ("S3 peg", peg::part()),
        ("S4 welling", welling::part()),
    ]
}

/// **Put the Shelf's top on the plan**: one call from `underfall::plan`.
pub fn put(plan: &mut Plan) {
    for (_, part) in parts() {
        plan.extras.extend(part.solids);
        plan.drifts.extend(part.drifts);
    }
}

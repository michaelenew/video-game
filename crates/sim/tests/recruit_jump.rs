//! **The Recruit's jump envelope** (`docs/design/plans/camp-shelf.md`): the
//! numbers the camp's Span is sized against. The Recruit shares the Champion's
//! grid, and so its feet: a run-up changes nothing (the stride is full in a
//! frame or two), the apex of the held jump is 3.9 m, and the widest gap it
//! crosses -- landing on the far top, or caught by the hands on its face --
//! is what the Span's gap must stay clear of. If one of these moves, the Span
//! is re-sized; this test says so rather than letting it drift.

use sim::arena::cm;
use sim::class::Class;
use sim::envelope::{self as e, Extra};

fn best(class: Class, rise: i32) -> (i32, i32) {
    let paths = e::airdodge_paths(class);
    let caught = e::widest_caught(&paths, cm(rise)).map_or(0, e::to_cm);
    let landed = e::widest(&paths, cm(rise)).map_or(0, e::to_cm);
    (landed, caught)
}

#[test]
fn the_recruit_jumps_as_the_champion_does() {
    for rise in [-200, 0, 100, 200, 300, 400] {
        assert_eq!(
            best(Class::Recruit, rise),
            best(Class::Champion, rise),
            "rise {rise}"
        );
    }
}

#[test]
fn the_recruits_best_crossing_of_a_gap_two_metres_up_is_no_more_than_eight_point_two_metres() {
    // Plain, and with the air-dodge thrown at its best frame of every three.
    let (landed, caught) = best(Class::Recruit, 200);
    assert!(landed <= 700, "lands across {landed} cm");
    assert!(caught <= 820, "caught across {caught} cm");
    // The apex of a full jump off the runway's edge.
    let apex = e::to_cm(e::path_apex(&e::off_the_edge(
        Class::Recruit,
        Extra::Nothing,
    )));
    assert!((380..=400).contains(&apex), "apex {apex} cm");
}

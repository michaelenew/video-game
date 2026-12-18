//! **Reproducer: does `aim::line_clear` answer the same sight the same way
//! whatever ran before it?**
//!
//! Observed while building the cart's trail (`underfall/cart_trail.rs`,
//! `tests/underfall_trail.rs`): a sight from (-2280, 261, 8476) to
//! (562, 174, 7943) (centimetres, map frame, Underfall, Champion pair) gave
//! `false` as the first query of a fresh world, and a search that had asked
//! many other sights on the same thread reported the same pair as visible.
//! Each world was built afresh. The later search that wrote the trail's table
//! was run with the trail's own boxes in the world, and a changed table
//! changed the answers, so the first observation may be explained by the
//! world changing rather than by query history. This test checks the two
//! cases directly: the same line, asked cold (first query on a new thread,
//! fresh world) and warm (after a run of other sights on the same thread, same
//! world), and asserts they agree.
//!
//! **Result (2026-12-18): not reproduced.** Cold and warm both answered `true`
//! for the line above, on the trail as it now stands (first piece at
//! (-1700, 8200), not (-2280, 8476)). The earlier `false` came from a table in
//! which the first piece stood on the eye: the eye at (-2280, 261, 8476) was
//! inside that piece's own crate, so the answer was the crate's, and the
//! "warm" `true` for the same pair in a later search came from a run whose
//! world had a different trail. So the query-history dependence I reported is
//! not shown here; the confound was the world changing under the search.
//! Both answers are printed. If the assertion fails, the failing message names
//! both answers and the queries that preceded the warm one.

use sim::arena::ArenaId;
use sim::{Class, Fx, V3, World, aim, valley};

fn fx_cm(cm: i64) -> Fx {
    Fx::from_raw((cm * 65536 / 100) as i32)
}

type P = (i64, i64, i64);

fn sight(w: &World, a: P, b: P) -> bool {
    let o = w.map_origin();
    let stones = sim::stones::gather(&w.players);
    let players = w.players;
    let effects = w.effects;
    let ground = w.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &players,
        effects: &effects,
        quarry: &w.monsters,
        critters: &sim::critter::Critters::NONE,
        bred: Default::default(),
        arena: &ground,
    };
    let p = |t: P| V3::new(fx_cm(t.0), fx_cm(t.1), fx_cm(t.2)).sub(o);
    aim::line_clear(p(a), p(b), &scene)
}

fn world() -> World {
    World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

const LINE: (P, P) = ((-2280, 261, 8476), (562, 174, 7943));

/// Sights asked before the warm query: the trail search's candidates from the
/// same eye, farther and nearer, at both heights.
const BEFORE: [(P, P); 6] = [
    ((-2280, 261, 8476), (774, 174, 7660)),
    ((-2280, 261, 8476), (809, 174, 7696)),
    ((-2280, 261, 8476), (703, 174, 7590)),
    ((-2280, 261, 8476), (845, 174, 7731)),
    ((-2280, 261, 8476), (633, 174, 7519)),
    ((-2280, 261, 8476), (597, 174, 7554)),
];

#[test]
fn line_clear_is_the_same_cold_and_warm() {
    // Cold: a new thread (new thread-local caches), a fresh world, this sight first.
    let cold = std::thread::spawn(|| {
        let w = world();
        sight(&w, LINE.0, LINE.1)
    })
    .join()
    .unwrap();
    // Warm: the same thread and world, after a run of other sights.
    let warm = std::thread::spawn(|| {
        let w = world();
        for (a, b) in BEFORE {
            let _ = sight(&w, a, b);
        }
        sight(&w, LINE.0, LINE.1)
    })
    .join()
    .unwrap();
    println!(
        "line {:?} -> {:?}: cold {cold}, warm (after {} sights on the same thread and world) {warm}",
        LINE.0,
        LINE.1,
        BEFORE.len()
    );
    assert_eq!(
        cold, warm,
        "cold answer {cold}, warm answer {warm} for {:?} -> {:?}, warm after {:?}",
        LINE.0, LINE.1, BEFORE
    );
}

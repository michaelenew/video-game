//! **A stone creature opens with its stone** (design 2.1, "walks heavy" and
//! "fights from behind" its stone; `docs/world/creatures/magic/stone/walks.md`):
//! the Underfall's stone kinds, each fought once by a Novice, open with their
//! stone attack in at least a third of the fights in which they attack at
//! all. Before the brain's stone rule it was one in six (3 of 18), and a
//! blind walker who closed to melee was never shown a stone warning.

use hunt::bred;
use sim::breed::{Magic, bred::TABLE, build::MoveKind, world};

#[test]
fn the_underfalls_stone_creatures_open_with_their_stone() {
    let mut fought = 0;
    let mut opened = 0;
    for (kind, row) in TABLE.iter().enumerate().take(world::KINDS) {
        if row.genome.organ.magic != Magic::Stone {
            continue;
        }
        let f = bred::play_as(kind, sim::Class::Champion, true, 0, 60 * 120);
        let (moves, _) = world::moves_of(kind);
        let Some(first) = f.first.and_then(|k| moves[k]) else {
            continue;
        };
        fought += 1;
        if first.kind == MoveKind::Conjure {
            opened += 1;
        }
        println!("kind {kind}: opened with {:?}", first.kind);
    }
    println!("{opened} of {fought} fights opened with the stone");
    assert!(fought >= 4, "the Underfall's stone kinds fight: {fought}");
    assert!(
        opened * 3 >= fought,
        "{opened} of {fought} fights opened with the stone"
    );
}

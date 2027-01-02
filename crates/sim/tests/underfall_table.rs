//! **The growth table is the same table** whatever way it is built: an FNV-1a
//! hash over every field of every entry, in order, and over every solid it
//! makes. The table is made at load, and the way it is made has been sped up;
//! this is what says it came out byte for byte the same. Also prints how long
//! the build takes (`cargo test --release -p sim --test underfall_table --
//! --nocapture`).

use sim::underfall::growth;
use std::time::Instant;

fn fnv(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h ^= *b as u64;
        *h = h.wrapping_mul(0x100000001b3);
    }
}

fn table_hash() -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for p in growth::table() {
        fnv(&mut h, format!("{:?}", p).as_bytes());
        fnv(&mut h, b"\n");
    }
    h
}

fn solids_hash() -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for s in growth::solids() {
        fnv(&mut h, format!("{:?}", s).as_bytes());
        fnv(&mut h, b"\n");
    }
    h
}

#[test]
fn the_growth_table_is_the_table_it_was() {
    let t = Instant::now();
    let n = growth::table().len();
    let built = t.elapsed();
    println!("growth table: {n} entries built in {built:?}");
    println!(
        "table hash {:#018x}, solids hash {:#018x}",
        table_hash(),
        solids_hash()
    );
    assert_eq!(n, TABLE_LEN, "the table's length");
    assert_eq!(table_hash(), TABLE_HASH, "the table's hash");
    assert_eq!(solids_hash(), SOLIDS_HASH, "the solids' hash");
}

// The eastern root bay replaces the old hillside with open water.
// Its new shore and shallows grow their own plants. Two glimpses of the
// low fruit thin 17 soft trees. Exact spacing and rechecking newly exposed
// rows keep 37 more plants.
// The warning at the second ford clears eight trees and a bush
// (masks_den_rush). The sidestep on the far shore clears the willow at
// (935, 46121) cm (masks_shore_cast). All ten were soft. The other rows
// keep their order and the collision table stays unchanged.
// **Two tables, by `layout::CRAG_LAID`** (2026-12-24, `docs/world/hill27`): the
// low hill thins the trees before the great trunk's foot and round its ring,
// grows its plants in four thickets only, and lays big stones.
const CRAG: bool = sim::underfall::layout::CRAG_LAID;
const TABLE_LEN: usize = if CRAG { 32713 } else { 29899 };
const TABLE_HASH: u64 = if CRAG {
    0x521418b05d393f0d
} else {
    0x08ac74c8504e9aab
};
const SOLIDS_HASH: u64 = if CRAG {
    0xa2f3aeb3e29ac733
} else {
    0x6df40f85ca890dfa
};
// Re-pinned 2027-01-02, the lookout's shelf is land (`underfall::shelf`): 44 plants grow
// on and about it (x -7 to 15 m, z 538 to 563 m) and one scree there (3.3, 543) is gone; by a
// diff of the table against the line's, nothing else moved. The solids are the same.
// Re-pinned 2026-12-24, the climb's first step (`docs/world/climb27`): two trees of the far
// meadow and a reed by the first step moved off the line of sight from (0, 480) to it. The length and the solids are the same.
// Re-pinned 2026-12-23, the plunge pool (`layout::PLUNGE`): nine plants of the
// shallows fewer, where the shallows are now the pool. The solids are the same.
// Re-pinned 2026-12-21, round 12 SIDES (`docs/world/sides12`): the builder's hill moved
// 85 m west and 140 m on, to the west shore (`layout::HILL`); where it stood is the
// plain again (`layout::bank`, flat at 1 m) and grows plants (+952: grass and sedge, the
// way and den's keep-outs gone from it), and the new site is the shore's shallows.
// Re-pinned 2026-12-20, round 11 (`docs/world/line11`): the west way's land
// is new ground for the plants (+680: the sedge on its banks, the reeds at
// its edge); the crossing sedge's seed stays 229 (three in a row: none).
// Re-pinned 2026-12-20, round 9 merged: the course's fewer, lower foot stones
// beside the land's crossing (-33 plants; the crossing sedge's seed 229).
// Re-pinned 2026-12-19, round 9 (`docs/world/land9`): the lake is land bridges
// and the hill stands on the neck's west bank (+1461 plants: the sedge on the
// crossing thinned to one try in three, `growth::on_the_crossing`), and the
// growth keeps off the hill's ways and den where they now stand and off the cart trail's lines of sight.
// Re-pinned 2026-12-17 for the crag's talus (`spray::talus`): the footprint
// the growth keeps clear is wider (z to 700) and the pool's chute moved.
// Re-pinned 2026-12-18 for the crag as a hill (`layout::mounds`,
// `docs/world/mound6`): the land is 80 m higher where the crag was and the
// growth stands on it (1066 more plants: grass, scrub and a few trees on the
// dome and the lower wall), keeps off every tread of the ways up and round the
// den (`growth::keepouts`), and the sedge's seed is 227 (`growth::sedge`) so
// that no three of them stand in a row (`tests/growth.rs`).

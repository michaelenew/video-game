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

const TABLE_LEN: usize = 29700;
const TABLE_HASH: u64 = 0xaa14ee7b7afebd16;
const SOLIDS_HASH: u64 = 0xb9bf09a4a5db28cf;
// Re-pinned 2026-12-17 for the crag's talus (`spray::talus`): the footprint
// the growth keeps clear is wider (z to 700) and the pool's chute moved.
// Re-pinned 2026-12-19 for the crag's retirement and the fall's course
// (`docs/world/course8`): the land is 58 m lower where the crag stood and the
// growth stands on it (38 more plants, 29700 in all), nothing is kept clear of
// the three ways of treads (gone), the foot of the course is kept clear
// (`growth::keepouts`), and the sedge's seed is 228 (`growth::sedge`).
// Re-pinned 2026-12-18 for the crag as a hill (`layout::mounds`,
// `docs/world/mound6`): the land is 80 m higher where the crag was and the
// growth stands on it (1066 more plants: grass, scrub and a few trees on the
// dome and the lower wall), keeps off every tread of the ways up and round the
// den (`growth::keepouts`), and the sedge's seed is 227 (`growth::sedge`) so
// that no three of them stand in a row (`tests/growth.rs`).

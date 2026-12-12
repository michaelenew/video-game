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

const TABLE_LEN: usize = 24060;
const TABLE_HASH: u64 = 0x6864e9b9e619b5da;
const SOLIDS_HASH: u64 = 0x0824cc0d53a66d9c;

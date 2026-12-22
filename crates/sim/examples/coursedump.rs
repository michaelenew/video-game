//! Everything the Underfall's course and map are made of, printed, and how long
//! they took to make: run before and after a change meant to be cost only, and
//! compare (`cargo run --release -p sim --example coursedump > a.txt`).
use std::time::Instant;
fn main() {
    let t = Instant::now();
    let c = sim::underfall::course::course();
    let t1 = t.elapsed();
    let _world = sim::World::arrive(
        [sim::Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    let t2 = t.elapsed();
    println!("{c:?}");
    for s in &sim::atlas::underfall().solids {
        println!("{s:?}");
    }
    eprintln!("course {t1:?} all {t2:?}");
}

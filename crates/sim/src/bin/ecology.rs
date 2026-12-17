//! The ecology run (scratch while building).
use sim::breed::bred::TABLE;
use sim::breed::ecology::{self, Model, PLAN};
use sim::breed::world::{ALL, KINDS, kinds_of};
use std::time::Instant;

fn main() {
    for place in 0..2 {
        let range = if place == 0 { 0..KINDS } else { KINDS..ALL };
        let rows: Vec<(usize, sim::breed::Genome)> = range.map(|r| (r, TABLE[r].genome)).collect();
        let t0 = Instant::now();
        let m = Model::new(place, &rows);
        let rep = m.run(&PLAN);
        println!("place {place}: {} ms", t0.elapsed().as_millis());
        for (i, mem) in rep.model.members.iter().enumerate() {
            println!(
                "{i:2} row {:?} {:<24} len {:4} need {:6} n={} settled {} died {:?}",
                mem.row,
                mem.traits.cell.name(),
                mem.traits.len,
                mem.traits.need,
                rep.state.n[i] / ecology::SCALE,
                rep.settled(i),
                mem.died
            );
        }
        println!("failures {:?}", rep.failures);
        for r in &rep.replacements {
            println!("{r:?}");
        }
    }
    let _ = kinds_of;
}

//! What the snapshot spends, by field, biggest first. Printed with
//! `cargo test --release -p sim --test world_bytes -- --nocapture`; the only
//! assertion is that the fields add up to no more than a `World`.

use sim::state::World;
use std::mem::{size_of, size_of_val};

#[test]
fn the_snapshot_by_field() {
    let w = World::new();
    let mut rows: Vec<(&str, usize, &str)> = Vec::new();
    macro_rules! f {
        ($($n:ident),*) => {$(
            rows.push((stringify!($n), size_of_val(&w.$n), std::any::type_name_of_val(&w.$n)));
        )*};
    }
    f!(
        frame,
        players,
        phase,
        effects,
        ground,
        ground_held,
        bolts,
        debris,
        gusts,
        monsters,
        arena,
        critters,
        pack,
        lore,
        trail,
        pods,
        lifts,
        heave,
        course,
        paused,
        seats,
        edits,
        dummies,
        ids,
        valley,
        away,
        starting,
        crowd,
        meadow,
        bred,
        pops,
        special,
        dealt,
        loose,
        picked,
        morphs,
        hill,
        front,
        draft,
        dev
    );
    rows.sort_by_key(|r| std::cmp::Reverse(r.1));
    let sum: usize = rows.iter().map(|r| r.1).sum();
    for (n, b, t) in &rows {
        println!("{b:6}  {n:12} {t}");
    }
    println!("{sum:6}  sum of fields; World is {}", size_of::<World>());
    assert!(sum <= size_of::<World>());
}

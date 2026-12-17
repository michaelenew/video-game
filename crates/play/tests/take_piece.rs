//! One `take <name>` of a wreck piece walks there and takes it, even when the
//! walk is woken on the way by a part picked up (it used to take a second
//! `take`).

use play::Session;

#[test]
fn one_take_of_a_piece_walks_and_takes_it_though_a_part_wakes_the_walk() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    for _ in 0..3 {
        s.run("do goto -30 66");
    }
    // 29 m off, with a tooth on the way.
    let said = s.run("take maul");
    assert!(said.contains("going for the wheelwright's maul"), "{said}");
    let gear = s.run("gear");
    assert!(gear.contains("maul on lmb"), "{said}\n{gear}");
    let said = s.run("take mail coat");
    let gear = s.run("gear");
    assert!(gear.contains("mail coat: turns"), "{said}\n{gear}");
}

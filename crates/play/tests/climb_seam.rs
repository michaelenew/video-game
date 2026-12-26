//! **`climb course` walks the one-minute climb** (`sim::underfall::seam`):
//! from the apron, rest by rest, on each slab and up, out on to the lid.

use play::Session;

#[test]
fn climb_course_from_the_apron_comes_out_on_the_lid() {
    if !sim::underfall::seam::LAID {
        return;
    }
    let mut s = Session::new();
    s.run("start underfall novice");
    s.pilot(true);
    let a = sim::underfall::layout::APRON;
    s.stand_at(a.x as f32 / 100.0, a.top as f32 / 100.0, a.z as f32 / 100.0);
    s.run("step 30");
    let mut said = String::new();
    // Creatures coming into view across the pit end an ask early.
    for _ in 0..12 {
        said = s.run("climb course 90s");
        println!("{said}");
        if said.contains("out on the lid") {
            return;
        }
    }
    panic!("never came out: {said}");
}

//! **The heaps against the terraces' faces** (`sim::underfall::debris`, the
//! Novice's way back, `docs/world/novice-one-way.md`): thick enough to draw,
//! each rise a jump, and standing on the floor they are built on with room to
//! run at them, never over its front.

use sim::Fx;
use sim::underfall::{debris, layout, ledge};

fn front_cm(rocks: &[usize], x: i32) -> i32 {
    rocks
        .iter()
        .filter_map(|&r| ledge::bounds_cm(&ledge::ROCKS[r], x))
        .map(|b| b.1)
        .max()
        .unwrap_or(0)
}

fn m(v: Fx) -> f32 {
    v.to_f32_for_render()
}

#[test]
fn every_box_is_thick_enough_to_draw() {
    let all = debris::solids();
    assert!(all.len() > 40, "{} boxes", all.len());
    for s in &all {
        for (name, v) in [
            ("x", m(s.max.x) - m(s.min.x)),
            ("y", m(s.max.y) - m(s.min.y)),
            ("z", m(s.max.z) - m(s.min.z)),
        ] {
            assert!(v >= 0.3, "a heap box is {v:.2} m thick in {name}");
        }
    }
}

#[test]
fn every_rise_is_a_jump_and_a_flight_stands_on_its_terrace() {
    let floors: [&[usize]; 4] = [&[0, 1, 2], &[3], &[4], &[5]];
    for &x in debris::FLIGHTS.iter() {
        for (level, &floor_ids) in floors.iter().enumerate() {
            let floor = (layout::LANDING_Y - 9 * level as i32) as f32;
            let boxes = debris::flight_at(level, x);
            // Treads: the boxes standing on the stack (not the boulders).
            let mut tops: Vec<f32> = boxes.iter().map(|s| m(s.max.y)).collect();
            tops.sort_by(|a, b| a.partial_cmp(b).unwrap());
            tops.dedup_by(|a, b| (*a - *b).abs() < 0.01);
            let mut at = floor;
            for t in tops.iter().filter(|&&t| t > floor + 2.0) {
                assert!(
                    t - at <= 3.0 + 0.01,
                    "level {level} x {x}: a rise of {}",
                    t - at
                );
                at = *t;
            }
            assert!(
                at + 3.0 >= floor + 9.0 - 2.3,
                "level {level} x {x}: tops {tops:?}"
            );
            // Room: the farthest a box reaches is short of the front of the
            // terrace it stands on, by more than a body's width.
            let reach = boxes.iter().map(|s| m(s.max.z)).fold(0.0, f32::max);
            let front = front_cm(floor_ids, x * 100) as f32 / 100.0;
            eprintln!("level {level} x {x}: reaches z {reach:.1}, the front is at {front:.1}");
            assert!(
                reach + 1.9 <= front,
                "level {level} x {x}: reaches {reach}, front {front}"
            );
        }
    }
}

#[test]
fn every_heap_box_is_known_by_its_heap_and_nothing_else_is() {
    use sim::underfall::debris;
    let all = debris::solids();
    for (c, &x) in debris::FLIGHTS.iter().enumerate() {
        for level in 0..4 {
            for b in debris::flight_at(level, x) {
                assert_eq!(debris::heap(&b), Some(c * 4 + level));
            }
        }
    }
    let mut other = all[0];
    other.min.y.0 += 500 << 16;
    other.max.y.0 += 500 << 16;
    assert_eq!(debris::heap(&other), None);
}

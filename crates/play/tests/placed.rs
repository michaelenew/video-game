//! **The starts that put a tester in the water and over it**: `start
//! underfall_lake` and `start underfall_stones`. What a walk from the spawn
//! seldom reaches, so that somebody plays it.

use play::Session;
use sim::Input;

fn feet(s: &Session) -> (f32, f32, f32) {
    let p = s.world().players[0].pos.add(s.world().map_origin());
    let m = |v: sim::Fx| v.to_f32_for_render();
    (m(p.x), m(p.y), m(p.z))
}

#[test]
fn the_lake_start_swims_with_the_brackenmaw_after_her() {
    let mut s = Session::new();
    let said = s.run("start underfall_lake champion");
    assert!(said.contains("started place underfall_lake"), "{said}");
    let gap = |s: &Session| {
        let w = s.world();
        let m = w.monsters[0].as_ref().expect("the maw");
        m.pos.sub(w.players[0].pos).flat_len().to_f32_for_render()
    };
    assert!((gap(&s) - 11.0).abs() < 1.0);
    s.run("step 5");
    assert!(sim::water::afloat(
        &s.world().players[0],
        &s.world().terrain()
    ));
    assert_eq!(s.world().players[0].health, 1000, "put there, not dropped");
    // It comes: hurt or reached, with nobody moving, inside ten seconds.
    let mut near = gap(&s);
    for _ in 0..600 {
        s.world_mut().advance([Input::default(); 2]);
        near = near.min(gap(&s));
    }
    assert!(
        near < 6.0 || s.world().players[0].health < 1000,
        "it stayed {near} m off"
    );
}

#[test]
fn the_stones_start_stands_over_the_pool() {
    let mut s = Session::new();
    let said = s.run("start underfall_stones novice");
    assert!(said.contains("started place underfall_stones"), "{said}");
    s.run("step 2s");
    let (x, y, z) = feet(&s);
    assert!((x + 6.6).abs() < 0.3 && (z - 552.6).abs() < 0.3, "{x} {z}");
    assert!((19.0..20.5).contains(&y), "standing at {y}");
    assert!(s.world().players[0].grounded);
}

#[test]
fn the_hill_start_stands_at_the_foot_of_its_front_way() {
    let mut s = Session::new();
    let said = s.run("start underfall_hill novice");
    assert!(said.contains("started place underfall_hill"), "{said}");
    s.run("step 2s");
    let (x, y, z) = feet(&s);
    assert!(
        (x + 148.0).abs() < 0.3 && (z - 356.0).abs() < 0.3,
        "{x} {z}"
    );
    assert!((20.5..22.5).contains(&y), "standing at {y}");
    assert!(s.world().players[0].grounded);
}

/// None says more than where it is: the list names no creature, no fall
/// and no pool, for a tester reads it.
#[test]
fn the_list_gives_nothing_away() {
    let mut s = Session::new();
    let list = s.run("list");
    for line in list.lines().filter(|l| {
        l.contains("underfall_lake")
            || l.contains("underfall_stones")
            || l.contains("underfall_hill")
    }) {
        for word in [
            "maw", "pool", "drop", "chase", "deep", "view", "rock", "top",
        ] {
            assert!(!line.to_lowercase().contains(word), "{line}");
        }
    }
    assert!(!s.run("help").contains("underfall_lake"));
}

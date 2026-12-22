//! **`start shelf <class>`**: the Underfall with the Shelf's lures, the fighter
//! standing on the roof at the climb-out, looking west.

use play::Session;

#[test]
fn the_shelf_starts_on_the_roof_facing_west() {
    let mut s = Session::new();
    let said = s.run("start shelf champion");
    assert!(said.contains("started place shelf"), "{said}");
    assert!(s.run("list").contains("start shelf"));
    let w = s.world();
    let o = w.map_origin();
    let p = w.players[0].pos.add(o);
    let m = |v: sim::fixed::Fx| v.raw() as f32 / 65536.0;
    assert!((m(p.x) + 24.0).abs() < 0.1 && (m(p.z) - 574.0).abs() < 0.1);
    assert!((m(p.y) - 190.2).abs() < 0.1, "{}", m(p.y));
    assert!(w.players[0].facing.x.raw() < 0 && w.players[0].facing.z.raw() == 0);
    s.run("step 2s");
    let y = m(s.world().players[0].pos.add(s.world().map_origin()).y);
    assert!((y - 190.2).abs() < 1.0, "fell to {y}");
}

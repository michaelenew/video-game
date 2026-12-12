//! **Not held in the air by a reed** (the blind playtest, 2026-12-12, `start
//! underfall bloodmage`): chasing the brackenmaw along the west bank the
//! fighter caught the top of a reed stalk at (-8.6, 95.8) and hung there --
//! `w`, `w+jump` and a goto all into the wall, which climbs only a top with
//! room on it -- for 324 frames. The same commands now leave it free, and
//! able to walk on.

use play::Session;

#[test]
fn the_blind_playtests_walk_to_the_west_bank_does_not_end_hanging() {
    let mut s = Session::new();
    for c in [
        "start underfall bloodmage",
        "do approach m0",
        "do approach m0 20s",
        "look at m0; raw mmb 30",
        "do auto m0 15s",
        "do auto m0 30s",
        "do auto m0 30s",
    ] {
        s.run(c);
    }
    let at = s.world().players[0].pos;
    s.run("raw w+lmb 40");
    s.run("raw w+jump 30");
    let p = s.world().players[0];
    assert!(!p.ledge.is_some(), "hanging from an edge at {:?}", p.pos);
    let moved = (p.pos.x.raw() - at.x.raw()).abs() + (p.pos.z.raw() - at.z.raw()).abs();
    assert!(moved > 65536, "stood where it was at {:?}", p.pos);
}

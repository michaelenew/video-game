//! **Down off the crag** (round 14): `go down` from high up comes right down,
//! by the places the body has stood on, with no fall that hurts.

use play::Session;

fn at(s: &Session) -> (f32, f32, f32) {
    let w = s.world();
    let p = w.players[0].pos.add(w.map_origin());
    (
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    )
}

/// Up the crag as the tester went: walked, so the places stood on are a way back.
#[test]
fn go_down_from_high_on_the_crag_comes_right_down() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    s.stand_at(-96.4, 1.0, 214.4);
    s.run("step 30; look round");
    for _ in 0..4 {
        for c in [
            "go crag 120s",
            "look round",
            "climb crag 120s",
            "look round",
        ] {
            s.run(c);
        }
        if at(&s).1 > 40.0 {
            break;
        }
    }
    let (_, up, _) = at(&s);
    assert!(up > 40.0, "climbed to {up}");
    let hp = s.world().players[0].health;
    let mut r = s.run("go down 120s");
    // A thing coming into view stops any walk; carried on with.
    for _ in 0..3 {
        if r.contains("woke: new") {
            r = s.run("go on 120s");
        }
    }
    let (_, down, _) = at(&s);
    assert!(down < 12.0, "from {up} only to {down} at {:?}: {r}", at(&s));
    assert_eq!(s.world().players[0].health, hp, "a fall that hurt: {r}");
}

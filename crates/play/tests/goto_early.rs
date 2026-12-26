//! `do goto` says at once, before a frame runs, when walking does not reach
//! the place -- and never says so of a place a walk has reached.

use play::Session;

fn pos(s: &Session) -> (f32, f32) {
    let w = s.world();
    let o = w.map_origin();
    let p = w.players[0].pos;
    (
        p.x.add(o.x).to_f32_for_render(),
        p.z.add(o.z).to_f32_for_render(),
    )
}

#[test]
fn a_sheer_place_is_refused_before_a_step_with_its_size() {
    let mut s = Session::new();
    s.run("start underfall champion");
    let frame = s.world().frame;
    let r = s.run("do goto -200 0");
    assert!(r.starts_with("error not_walkable"), "{r}");
    assert_eq!(s.world().frame, frame, "no time was spent: {r}");
    assert!(
        r.contains(" m high") || r.contains("a drop of"),
        "it names what stops the walk, with a size: {r}"
    );
    assert!(r.contains("limit of walking"), "{r}");
    assert!(r.contains("by hand, a held jump clears"), "{r}");
    let l = r.to_lowercase();
    for bad in ["no way", "no path", "unreachable", "lure"] {
        assert!(!l.contains(bad), "{bad}: {r}");
    }
}

#[test]
fn every_place_a_walk_has_reached_is_open_to_goto() {
    let mut s = Session::new();
    s.run("start underfall champion");
    let mut seen = vec![pos(&s)];
    // Walk a long way down the ledges to the herd, then sample the road.
    let shore = {
        let me = s.world().players[0].pos;
        let o = s.world().map_origin();
        let (mx, mz) = (
            me.x.add(o.x).to_f32_for_render(),
            me.z.add(o.z).to_f32_for_render(),
        );
        s.animals()
            .into_iter()
            .map(|(_, p)| p)
            .min_by(|a, b| {
                (a.0 - mx)
                    .hypot(a.1 - mz)
                    .total_cmp(&(b.0 - mx).hypot(b.1 - mz))
            })
            .expect("a herd")
    };
    s.run("wake -windup -hit -new -seen");
    for _ in 0..40 {
        let r = s.run(&format!("do goto {} {} 5s", shore.0, shore.1));
        seen.push(pos(&s));
        if r.contains("woke: arrived") || r.contains("woke: stuck") {
            break;
        }
    }
    assert!(seen.len() > 3, "the walk went somewhere");
    let mut fresh = Session::new();
    fresh.run("start underfall champion");
    for (x, z) in seen {
        let r = fresh.run(&format!("do goto {x:.1} {z:.1} 1s"));
        assert!(
            !r.starts_with("error not_walkable"),
            "({x},{z}) walked to: {r}"
        );
    }
}

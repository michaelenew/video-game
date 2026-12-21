//! **The way back down**: the places the body has stood on are kept, `go down`
//! (or `go back`) walks to the last lower one, and a bot that stops says where
//! the stone it came from is.

use play::Session;

fn begun() -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("wake -new -seen -heard");
    s.world_mut().bred.on = false;
    s.stand_at(-40.0, 12.0, 75.0);
    s.run("step 30");
    s
}

/// Up the plain's scramble by `do goto`, the first three slabs.
fn up_the_stair(s: &mut Session) {
    for k in &sim::underfall::scramble::SLABS[..3] {
        let to = format!("{:.1} {:.1}", k.x as f32 / 100.0, k.z as f32 / 100.0);
        let mut r = String::new();
        for _ in 0..12 {
            r = s.run(&format!("do goto {to} 10s"));
            if r.contains("woke: arrived") {
                break;
            }
        }
        assert!(r.contains("woke: arrived"), "to {to}: {r}");
    }
}

fn height(s: &Session) -> f32 {
    let o = s.world().map_origin();
    s.world().players[0].pos.y.add(o.y).to_f32_for_render()
}

#[test]
fn nothing_lower_is_said_plainly() {
    let mut s = begun();
    let r = s.run("go down 5s");
    assert!(r.contains("no lower place you have stood on"), "{r}");
}

#[test]
fn go_down_walks_back_to_the_lower_place_and_says_which() {
    let mut s = begun();
    up_the_stair(&mut s);
    let up = height(&s);
    assert!(up > 5.0, "up on the third slab, not {up}");
    let r = s.run("go down 20s");
    assert!(
        r.contains("going to the stone you came from:") && r.contains(" m down"),
        "{r}"
    );
    assert!(height(&s) < up - 1.0, "still at {up}: {r}");
}

#[test]
fn the_stone_you_came_from_is_said_with_a_way_and_a_depth() {
    let mut s = begun();
    assert_eq!(s.way_back_words(), None, "nothing lower yet");
    up_the_stair(&mut s);
    let w = s.way_back_words().expect("a lower place was stood on");
    assert!(
        w.starts_with("the stone you came from is ") && w.contains(" m ") && w.ends_with(" m down"),
        "{w}"
    );
}

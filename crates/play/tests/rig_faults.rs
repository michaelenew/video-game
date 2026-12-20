//! Round 12's rig faults (scratch).
use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}
fn underfall() -> Session {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    s
}
fn look_round(s: &mut Session) {
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
}
fn woke(r: &str) -> &str {
    r.lines().rev().find(|l| l.starts_with("woke:")).unwrap_or("")
}

fn reason(r: &str) -> &str {
    woke(r)
        .trim_start_matches("woke: ")
        .split_whitespace()
        .next()
        .unwrap_or("")
}
fn why(r: &str) -> String {
    let w = woke(r);
    match w.find("why=\"") {
        Some(i) => w[i + 5..].split('"').next().unwrap_or("").to_string(),
        None => String::new(),
    }
}
fn ran(r: &str) -> u32 {
    woke(r)
        .split("ran=")
        .nth(1)
        .and_then(|t| t.split('f').next())
        .and_then(|t| t.parse().ok())
        .unwrap_or(0)
}

/// **Round 12, fault 1**: in the pool at the fall's foot, `go` swims to the nearest seen dry
/// ground first (and says so), instead of "a jump from here lands nowhere nearer".
#[test]
fn a_bot_in_deep_water_swims_out_first() {
    let mut s = underfall();
    s.stand_at(3.2, -1.3, 583.5);
    s.run("step 2");
    look_round(&mut s);
    let r = s.run("go course 30s");
    println!("{r}");
    assert!(
        r.starts_with("note: you are in deep water; swimming out to dry ground first"),
        "{r}"
    );
    assert!(!r.contains("lands nowhere nearer"), "{r}");
    assert!(ran(&r) > 0, "{r}");
    let w = s.world();
    let me = w.players[0];
    let wet = sim::water::wet(&w.terrain(), me.pos);
    assert!(
        wet.is_none_or(|x| m(x.surface.sub(me.pos.y)) < 1.0),
        "still deep: y {}",
        m(me.pos.y)
    );
}

//! **`start underfall_walk <class>`**: the Underfall as a second visit. The
//! same place and spawn as `start underfall`, but the Brackenmaw's first take
//! is over and it is at its den, so a tester can walk the shore without the
//! hunt in their face at frame 0.

use play::Session;
use sim::replay::Tape;
use sim::species::brackenmaw::{TakePhase, take_phase};

fn hunter_at_den(s: &Session) -> (TakePhase, f32) {
    let w = s.world();
    let o = w.map_origin();
    let m = w.monsters[0].as_ref().expect("the hunter is in its slot");
    let (hx, hz) = sim::underfall::HERD_HOME;
    let (dx, dz) = sim::underfall::DEN;
    let x = m.pos.x.add(o.x).to_f32_for_render() - (hx + dx) as f32;
    let z = m.pos.z.add(o.z).to_f32_for_render() - (hz + dz) as f32;
    (take_phase(m), x.hypot(z))
}

#[test]
fn the_walk_has_the_normal_spawn_and_a_hunter_that_is_not_hunting() {
    let mut normal = Session::new();
    normal.run("start underfall champion");
    let mut s = Session::new();
    let said = s.run("start underfall_walk champion");
    assert!(said.contains("started place underfall_walk"), "{said}");
    // The fighter stands where the normal start puts it (idle, nothing moved it).
    assert_eq!(s.world().players[0].pos, normal.world().players[0].pos);
    assert_eq!(s.world().arena, normal.world().arena);
    assert!(!s.animals().is_empty(), "the herd is there");
    assert_eq!(
        s.world().players[0].health,
        normal.world().players[0].health
    );

    // At its den, calm, for the first ten seconds.
    for _ in 0..10 {
        let (phase, gap) = hunter_at_den(&s);
        assert!(
            !matches!(
                phase,
                TakePhase::Stalk | TakePhase::Rush | TakePhase::Strike
            ),
            "{phase:?}"
        );
        assert!(gap < 6.0, "{gap} m from its den");
        s.run("step 1s");
    }
    // The normal start, by contrast, has it out at the herd.
    assert!(hunter_at_den(&normal).1 > 30.0);
}

#[test]
fn a_walk_replays_bit_for_bit() {
    let mut s = Session::new();
    s.run("start underfall_walk reaver");
    s.run("raw w 4s");
    s.run("step 2s");
    let path = std::env::temp_dir()
        .join(format!("play-walk-{}.tape", std::process::id()))
        .to_string_lossy()
        .into_owned();
    let said = s.run(&format!("save {path}"));
    assert!(said.contains("saved"), "{said}");
    let text = std::fs::read_to_string(&path).expect("the tape was written");
    let _ = std::fs::remove_file(&path);
    let tape = Tape::from_text(&text).expect("the tape parses");
    assert_eq!(tape.len(), s.world().frame as usize);
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
    assert_eq!(judged.end.state_checksum(), s.world().state_checksum());
}

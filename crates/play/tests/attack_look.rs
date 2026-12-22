//! Where the look goes after `do attack` (every blind tester's top complaint:
//! the pitch ended near -70 and they had to type `look 0 0`). A melee target
//! that is short and in reach is looked at from the pitch the player had
//! (the swing stoops to it, `aim::swing_stands`), and the pitch returns when
//! the intent ends. Trace by hand with
//! `cargo test --release -p play --test attack_look -- --nocapture`.

use play::Session;

/// The wanted pitch in degrees, from the `look` reply (`look 97/-12`).
fn pitch(s: &mut Session) -> f32 {
    let r = s.run("look");
    let first = r.lines().next().unwrap_or("").to_string();
    let rest = first.strip_prefix("look ").unwrap_or(&first);
    let tok = rest.split_whitespace().next().unwrap_or("0/0");
    tok.split('/')
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("no pitch in `{first}`"))
}

fn near_a_gnawer() -> Session {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    s.run("do approach near 4s");
    s
}

#[test]
fn the_look_stays_level_through_an_attack_on_a_gnawer() {
    let mut s = near_a_gnawer();
    assert!(
        pitch(&mut s).abs() < 15.0,
        "after approach: {}",
        pitch(&mut s)
    );
    for i in 0..12 {
        let r = s.run("do attack near 0.25s");
        let p = pitch(&mut s);
        assert!(p.abs() < 15.0, "attack {i}: pitch {p} | {r}");
    }
    let r = s.run("do attack near 6s");
    assert!(pitch(&mut s).abs() < 15.0, "long attack: {r}");
}

#[test]
fn an_attack_on_a_gnawer_at_arms_length_still_lands() {
    let mut s = near_a_gnawer();
    let mut dealt = 0;
    for _ in 0..4 {
        dealt += s.run("do attack near 2.5s").matches(" dealt ").count();
    }
    assert!(dealt > 0, "no blow landed in ten seconds");
    assert!(pitch(&mut s).abs() < 15.0, "pitch {}", pitch(&mut s));
}

#[test]
fn the_pitch_the_player_had_comes_back_when_the_intent_ends() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    s.run("look 90 -10");
    for _ in 0..3 {
        s.run("do attack near 2s");
    }
    let p = pitch(&mut s);
    assert!((p + 10.0).abs() < 1.5, "pitch {p}, wanted -10");
}

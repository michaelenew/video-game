//! Where the look goes after `do attack` (every blind tester's top complaint:
//! the pitch ended near -70 and they had to type `look 0 0`). A standing
//! fighter with a swing fights with the look near level -- the swing is level
//! there whatever the body's height (`aim::swing_path`, `aim::swing_stands`)
//! -- and the pitch returns when the intent ends. Trace by hand with
//! `cargo test --release -p play --test attack_look -- --nocapture`.

use play::Session;
use sim::V3;
use sim::breed::world;
use sim::fixed::Fx;
use sim::salvage::{Piece, Weapon};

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

/// An Underfall champion `d` metres from the home of bred creature `kind`,
/// facing it, the creature awake and on the screen.
fn beside_bred(who: &str, kind: usize, d: i32) -> Session {
    let mut s = Session::new();
    s.run(&format!("start underfall {who}"));
    let at = {
        let w = s.world();
        let home = world::home_in(kind, w.map_origin(), &w.terrain());
        V3::new(home.x.add(Fx::from_int(d)), home.y, home.z)
    };
    s.world_mut().bred.live = [world::Live::EMPTY; world::LIVE];
    s.world_mut().players[0].pos = at;
    s.run("look 180 0");
    for _ in 0..8 {
        if s.world().bred.slot_of(kind).is_some() {
            break;
        }
        s.run("step 15");
    }
    assert!(s.world().bred.slot_of(kind).is_some(), "b{kind} never woke");
    s.run(&format!("look at b{kind}"));
    s.run("look +0 -5");
    s.run("step 20");
    s
}

/// The pitch of the screen itself, as a reply's state line has it.
fn screen_pitch(reply: &str) -> f32 {
    reply
        .lines()
        .find(|l| l.trim_start().starts_with("t="))
        .and_then(|l| l.split(" look ").nth(1))
        .and_then(|t| t.split_whitespace().next())
        .and_then(|t| t.split('/').nth(1))
        .and_then(|p| p.parse().ok())
        .unwrap_or_else(|| panic!("no look in {reply}"))
}

/// Six commands of `do attack` on a bred body: the screen is never looked
/// down past near level (up is the blow's own, a body overhead), the body
/// stays on it (but for one dropping on him), blows land, and the look the player had is back.
fn fights_level(kind: usize, d: i32) {
    fights_level_as("champion", None, kind, d);
}

fn fights_level_as(who: &str, weapon: Option<Weapon>, kind: usize, d: i32) {
    let mut s = beside_bred(who, kind, d);
    if let Some(w) = weapon {
        let kit = &mut s.world_mut().players[0].kit;
        kit.take(Piece::Weapon(w)).expect("a Novice takes a weapon");
    }
    let health = world::health_of(kind);
    for i in 0..6 {
        let full = s.world().players[0].full_health();
        s.world_mut().players[0].health = full;
        let r = s.run(&format!("do attack b{kind} 2s"));
        let p = screen_pitch(&r);
        assert!(p > -16.0, "b{kind} attack {i}: screen {p}\n{r}");
        if s.world().bred.slain >> kind & 1 != 0 {
            break;
        }
        // One that climbs may be coming down on him off the wall just then
        // (its drop): over his head it is on nobody's level screen.
        let overhead = {
            let w = s.world();
            w.bred
                .slot_of(kind)
                .is_some_and(|i| w.bred.live[i].pos().y > w.players[0].pos.y.add(Fx::ONE))
        };
        assert!(
            overhead || r.lines().any(|l| l.starts_with(&format!("b{kind} "))),
            "b{kind} off the screen after attack {i}\n{r}"
        );
        let back = pitch(&mut s);
        assert!((back + 5.0).abs() < 1.5, "b{kind} attack {i}: want {back}");
    }
    let w = s.world();
    // Gone from the pool is a kill or a sleep, and a sleep is no blow landed.
    let left = match w.bred.slot_of(kind) {
        Some(i) => i32::from(w.bred.live[i].health),
        None if w.bred.slain >> kind & 1 != 0 => 0,
        None => panic!("b{kind} went to rest, not down"),
    };
    assert!(left < health, "no blow landed on b{kind}");
}

#[test]
fn a_low_bred_crawler_is_fought_with_a_level_look() {
    // b2: 0.9 m long, 0.35 m high, the tester's crawler.
    fights_level(2, 6);
}

#[test]
fn a_middling_bred_creature_is_fought_with_a_level_look() {
    fights_level(23, 5);
}

#[test]
fn a_big_bred_creature_is_fought_with_a_level_look() {
    // b8: its middle is 1.6 m up, and the crosshair on it close by is -60.
    fights_level(8, 5);
}

#[test]
fn a_novice_with_the_spear_fights_a_big_creature_with_a_level_look() {
    fights_level_as("novice", Some(Weapon::Spear), 8, 5);
}

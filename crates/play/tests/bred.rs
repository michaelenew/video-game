//! A bred creature of the Underfall is listed once it wakes, and it is
//! named the way a first-time player would name it: by its body, in plain
//! words. Never by its row, its genes or the generator's vocabulary.

use play::Session;
use sim::V3;
use sim::breed::world;
use sim::fixed::Fx;

/// The flat distance between two points, metres.
fn flat_m(a: V3, b: V3) -> f32 {
    let dx = (a.x.raw() - b.x.raw()) as f32 / 65536.0;
    let dz = (a.z.raw() - b.z.raw()) as f32 / 65536.0;
    dx.hypot(dz)
}

#[test]
fn an_awake_bred_creature_is_named_by_its_body() {
    let mut s = Session::new();
    s.run("start underfall champion");
    // A spot 5 m out from a home, on the side of the plain, with no other home
    // nearer to it: the four slots go to the nearest (round four: twenty-nine
    // homes twelve metres apart, so thirty metres out is among a dozen of them),
    // so the creature aimed at is one of them.
    let (kind, home, at) = {
        let w = s.world();
        let origin = w.map_origin();
        let ground = w.terrain();
        let homes: Vec<V3> = (0..world::KINDS)
            .map(|k| world::home_in(k, origin, &ground))
            .collect();
        let middle = V3::new(
            Fx::ZERO.sub(origin.x),
            Fx::ZERO,
            Fx::from_int(96).sub(origin.z),
        );
        (0..world::KINDS)
            .find_map(|k| {
                let home = homes[k];
                let out =
                    V3::new(middle.x.sub(home.x), Fx::ZERO, middle.z.sub(home.z)).normalized();
                let at = home.add(out.scale(Fx::from_int(5)));
                let nearer = (0..world::KINDS)
                    .filter(|&j| j != k && flat_m(homes[j], at) <= flat_m(home, at))
                    .count();
                (nearer == 0).then_some((k, home, at))
            })
            .expect("some home has few others near it")
    };
    // Nobody is awake yet: the four slots are empty, as they are before any
    // fighter has come near the Underfall's homes.
    s.world_mut().bred.live = [world::Live::EMPTY; world::LIVE];
    s.world_mut().players[0].pos = V3::new(at.x, home.y, at.z);
    let yaw = {
        let dx = (home.x.raw() - at.x.raw()) as f32;
        let dz = (home.z.raw() - at.z.raw()) as f32;
        dz.atan2(dx).to_degrees().rem_euclid(360.0)
    };
    s.run(&format!("look {yaw:.1}"));

    // Step until it wakes: a fighter within 45 m of its home does that.
    let mut awake = false;
    for _ in 0..40 {
        s.run("step 15");
        if s.world().bred.slot_of(kind).is_some() {
            awake = true;
            break;
        }
    }
    assert!(awake, "creature {kind} never woke");
    s.run("step 30");

    let obs = s.run("obs");
    let line = obs
        .lines()
        .find(|l| l.starts_with(&format!("b{kind} ")))
        .unwrap_or_else(|| panic!("no line for the awake creature: {obs}"));
    assert!(line.contains(" about "), "sized by its body: {line}");
    assert!(
        line.contains("legged") || line.contains("legless") || line.contains("a swarm"),
        "named by its legs: {line}"
    );
    assert!(line.contains(" hp"), "its health is told: {line}");
    let words = line.to_lowercase();
    for banned in [
        "bred", "genome", "gene", "row", "table", "kind", "species", "mind",
    ] {
        assert!(
            !words
                .split(|c: char| !c.is_alphabetic())
                .any(|w| w == banned),
            "internal word `{banned}` in: {line}"
        );
    }
}

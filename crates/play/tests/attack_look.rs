//! Where the look goes after `do attack` (every blind tester's top complaint:
//! the pitch ends near -70 and they must type `look 0 0`). A trace, ignored
//! by default: `cargo test --release -p play --test attack_look -- --ignored --nocapture`.

use play::Session;

fn pitch(s: &mut Session) -> String {
    s.run("look").lines().next().unwrap_or("").to_string()
}

fn trace(start: &str) {
    let mut s = Session::new();
    s.run(start);
    s.run("wake -windup -new");
    println!("{start}: before {}", pitch(&mut s));
    println!(
        "approach: {}",
        s.run("do approach near 4s").lines().next().unwrap_or("")
    );
    println!("after approach {}", pitch(&mut s));
    for i in 0..12 {
        let r = s.run("do attack near 0.25s");
        println!(
            "attack {i}: {} | {}",
            pitch(&mut s),
            r.lines().next().unwrap_or("")
        );
    }
    let r = s.run("do attack near 6s");
    println!(
        "long attack: {} | {}",
        pitch(&mut s),
        r.lines().next().unwrap_or("")
    );
    println!("{}", s.run("obs"));
}

#[test]
#[ignore = "a trace for the Rig lead, not a check"]
fn trace_the_look_across_an_attack_on_a_gnawer() {
    trace("start gnawers champion");
}

#[test]
#[ignore = "a trace for the Rig lead, not a check"]
fn trace_the_look_frame_by_frame_into_a_gnawer() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    for f in 0..90 {
        let r = s.run("do approach near 0.02s");
        let d = s.run("obs").lines().nth(1).unwrap_or("").to_string();
        println!(
            "f{f:02} {} | {} | {}",
            pitch(&mut s),
            r.lines().next().unwrap_or(""),
            d
        );
    }
}

#[test]
#[ignore = "a trace for the Rig lead, not a check"]
fn count_the_blows_that_land_in_ten_seconds() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("wake -windup -new");
    s.run("do approach near 4s");
    let mut dealt = 0;
    for _ in 0..4 {
        dealt += s.run("do attack near 2.5s").matches(" dealt ").count();
    }
    println!("blows landed: {dealt}; look {}", pitch(&mut s));
}

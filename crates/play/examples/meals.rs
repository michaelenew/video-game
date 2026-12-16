//! Meals per minute of steady fighting, through the rig: wake the morph, walk
//! to the lakestilts and fight them with `do attack`, take every part that
//! falls (`goto` to its listed spot) and feed whenever the morph is hungry.
//! Prints the frame of each meal, the rate, and the morph after each.
//!
//!     cargo run --release -p play --example meals [frames]

use play::Session;

const ROUND: [(f32, f32); 7] = [
    (-34.0, 82.0),
    (-33.0, 84.0),
    (-42.0, 83.0),
    (-41.0, 80.0),
    (-39.0, 83.0),
    (-36.0, 82.0),
    (-36.0, 82.0),
];

fn frame_of(reply: &str, last: u32) -> u32 {
    reply
        .split("t=")
        .nth(1)
        .and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(last)
}

fn meals(s: &mut Session) -> u32 {
    let m = s.run("morph");
    m.split("morph: ")
        .nth(1)
        .and_then(|r| r.split(" meals").next())
        .and_then(|r| r.rsplit(", ").next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or(0)
}

fn main() {
    let budget: u32 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(10800);
    // MORPH_BLOOD=1: hunger at once, to watch what a grown morph does.
    if let Some(n) = std::env::var("MORPH_BLOOD")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        sim::oven::set_scalar(sim::oven::Scalar::MorphBlood, n);
    }
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    for (x, z) in ROUND {
        for _ in 0..3 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
    println!("{}", s.run("feed 1"));
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    println!("at the herd: {}", s.run("morph"));
    let mut now = 0u32;
    let _ = s.run("obs");
    let mut start = None;
    let mut eaten = meals(&mut s);
    let mut at: Vec<u32> = Vec::new();
    let mut stalled = 0;
    for _ in 0..40000 {
        if start.is_some_and(|b| now >= b + budget) {
            break;
        }
        let obs = s.run("obs");
        let prey = obs
            .lines()
            .find(|l| l.starts_with('c') && l.contains(" lakestilt "))
            .or_else(|| obs.lines().find(|l| l.starts_with("m0 ")))
            .and_then(|l| l.split(' ').next())
            .map(str::to_string);
        let r = match prey {
            Some(id) => s.run(&format!("do attack {id} 6s")),
            None => s.run("do wait 5s"),
        };
        if r.contains("woke: dead") {
            println!("died at {now}");
            break;
        }
        if std::env::var("MEALS_TRACE").is_ok() {
            println!("{}", r.lines().next().unwrap_or(""));
        }
        let before = now;
        now = frame_of(&r, now);
        stalled = if now == before { stalled + 1 } else { 0 };
        if stalled > 60 {
            println!("stalled at {now}: {}", r);
            println!("{}", s.run("obs"));
            break;
        }
        start.get_or_insert(now);
        // Take what lies about.
        for _ in 0..2 {
            let obs = s.run("obs");
            let part = obs.lines().find(|l| l.starts_with("part "));
            let Some(p) = part else { break };
            let spot = p.rsplit('@').next().unwrap_or("").replace(',', " ");
            if let Some(g) = p.split(" d").nth(1).and_then(|g| g.split(' ').next())
                && g.parse::<f32>().unwrap_or(99.0) > 25.0
            {
                break;
            }
            let r = s.run(&format!("do goto {spot} 8s"));
            now = frame_of(&r, now);
        }
        let bag = s.run("bag");
        if let Some(n) = bag
            .strip_prefix("bag: ")
            .and_then(|b| b.split("  ").position(|x| !x.contains("egg")))
        {
            let r = s.run(&format!("feed {}", n + 1));
            if r.contains("morph eats") {
                eaten += 1;
                at.push(now);
                println!(
                    "meal {eaten} at frame {now}: {}",
                    r.lines().next().unwrap_or("")
                );
                println!("  {}", s.run("morph"));
            }
        }
    }
    let minutes = (now - start.unwrap_or(0)) as f32 / 3600.0;
    let end = s.run("morph");
    println!("{end}");
    let blows: u32 = end
        .split("; ")
        .find_map(|p| p.strip_suffix(" blows struck")?.parse().ok())
        .unwrap_or(0);
    println!(
        "{blows} blows in all (walk and fight): {:.1} a minute of fight",
        blows as f32 / minutes
    );
    println!(
        "{} meals past the first in {minutes:.1} minutes: {:.2} a minute",
        at.len(),
        at.len() as f32 / minutes
    );
}

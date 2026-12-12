//! **Lures C by every mover** (`sim::underfall::lures_c`): walk from the
//! start to each find the way a player would (`do goto`), and from the last
//! one back out. A find is *reached* when the tool's own report says arrived
//! and the body is within `lures_c::REACH` of it (`lures_c::reached`).
//! `LURES_C_CLASS` narrows the run to one mover; `--nocapture` prints a line a leg.

use play::Session;
use sim::class::MOVERS;
use sim::underfall::lures_c;

fn slug(c: sim::Class) -> &'static str {
    match c {
        sim::Class::Champion => "champion",
        sim::Class::ShadowReaver => "reaver",
        sim::Class::Elementalist => "elementalist",
        sim::Class::BloodMage => "blood",
        sim::Class::DualMage => "dualmage",
        _ => "bulwark",
    }
}

fn here(s: &Session) -> (i32, i32, i32) {
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    (
        (me.x.to_f32_for_render() + o.x.to_f32_for_render()).round() as i32,
        (me.z.to_f32_for_render() + o.z.to_f32_for_render()).round() as i32,
        (me.y.to_f32_for_render() + o.y.to_f32_for_render()).round() as i32,
    )
}

/// Go to a point by goto, as a player would: when the planner says it has no
/// way on from where it stands (it has been seen to, beside a knee-high
/// boulder), step forward with the jump held and ask again. True if it arrived.
fn go(s: &mut Session, x: i32, z: i32) -> (bool, String) {
    let mut last = String::new();
    let mut nudges = 0;
    for _ in 0..40 {
        last = s.run(&format!("do goto {x} {z} 150s"));
        if last.contains("woke: arrived") {
            return (true, last);
        }
        if last.contains("woke: dead") {
            break;
        }
        if last.contains("woke: stuck") {
            if nudges >= 4 {
                break;
            }
            nudges += 1;
            s.run("look +40; raw w+jump 40");
        }
    }
    (false, last)
}

#[test]
fn every_mover_walks_the_chain_and_back() {
    let only = std::env::var("LURES_C_CLASS").ok();
    let mut failed = Vec::new();
    for class in MOVERS {
        if only.as_deref().is_some_and(|o| o != slug(class)) {
            continue;
        }
        // The jam first, from the near shore (the straight line from the far
        // plain crosses the pool, which no lure of ours sends anyone to), and
        // out again; then the chain, then out again from its end.
        let all = lures_c::finds();
        let jam: Vec<_> = all.iter().filter(|f| f.lure == "C4").collect();
        let chain: Vec<_> = all.iter().filter(|f| f.lure == "C1").collect();
        for (label, finds, home) in [("jam", jam, (20, 90)), ("chain", chain, (20, 90))] {
            let mut s = Session::new();
            s.run(&format!("start underfall {}", slug(class)));
            for f in finds {
                let (ok, last) = go(&mut s, f.x, f.z);
                let at = here(&s);
                let hit = lures_c::reached(at.0, at.1, at.2);
                println!(
                    "{} {} {:<22} arrived={ok} at {:?} reached={} frame {}",
                    slug(class),
                    f.lure,
                    f.name,
                    at,
                    hit.map_or("-".to_string(), |h| h.lure.to_string()),
                    s.world().frame
                );
                if !ok || hit.is_none() {
                    println!("   {}", last.lines().last().unwrap_or(""));
                    failed.push(format!("{} {} {}", slug(class), f.lure, f.name));
                }
            }
            // Out the way the line came (the east shore): the straight line
            // from the far plain crosses the 30 m pool, which is a trap of its
            // own (`docs/world/lures.md`, C's notes), not the lure's.
            let mut ok = true;
            let mut last = String::new();
            let back: &[(i32, i32)] = if label == "chain" {
                &[(228, 740), (228, 470), (150, 300)]
            } else {
                &[(228, 470), (150, 300)]
            };
            for &(x, z) in back.iter().chain(std::iter::once(&home)) {
                (ok, last) = go(&mut s, x, z);
                if !ok {
                    break;
                }
            }
            let at = here(&s);
            println!(
                "{} home from the {label} arrived={ok} at {at:?}",
                slug(class)
            );
            if !ok {
                println!("   {}", last.lines().last().unwrap_or(""));
                failed.push(format!("{} could not leave the {label}", slug(class)));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

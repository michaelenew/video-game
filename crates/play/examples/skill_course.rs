//! **The skill table for the Underfall's course** (round 12, item 6): the Novice from the apron
//! asks `climb course` as a tester would, over and over, on a hand of a given skill and seed, and
//! this records whether it got to the lookout and how high it got.
//!
//! `cargo run --release -p play --example skill_course -- <skill>[,<skill>..] [seeds=20] [minutes=8] [lookout|lid]`
//!
//! `lid` goes on to the lid (y 190) after the lookout; the lookout column is then when it was
//! first reached on the way. `SKILL_FIRST=<seed>` starts the seeds there.
//!
//! One run is a fresh Underfall as a Novice (the bred creatures off, as the intents tests have
//! them), stood at the apron's foot with a look all the way round (what a tester does first); then
//! `climb course 15s` is asked until the lookout is reached (y 22.5 m, the lookout's top 24 less a
//! step), the game-time budget is spent, or the bot dies. A kick-out is answered the way a tester
//! answers it: ground not looked at is looked at; a fall is climbed again.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;
use std::time::Instant;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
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

fn reason(r: &str) -> &str {
    r.lines()
        .rev()
        .find(|l| l.starts_with("woke:"))
        .and_then(|l| l.trim_start_matches("woke: ").split_whitespace().next())
        .unwrap_or("")
}

fn y_of(s: &Session) -> f32 {
    let w = s.world();
    m(w.players[0].pos.y.add(w.map_origin().y))
}

struct Out {
    lookout_at: Option<u32>,
    lid_at: Option<u32>,
    highest: f32,
    falls: u32,
    asks: u32,
    frames: u32,
    why: &'static str,
}

fn run(skill: u8, seed: u32, minutes: u32, lid: bool) -> Out {
    let (ax, az) = sim::underfall::course::APRON.0;
    let (ax, az) = (ax as f32 / 100.0, az as f32 / 100.0 - 3.0);
    let mut s = Session::new();
    s.run("start underfall novice");
    s.pilot(true);
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(ax).sub(o.x), Fx::from_int(60).sub(o.y), f(az).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(ax, y, az);
    s.run("step 2");
    look_round(&mut s);
    s.run(&format!("skill {skill} seed {seed}"));
    let top = {
        let c = sim::underfall::course::course();
        c.stands[c.lookout].top as f32 / 100.0 - 1.5
    };
    let lid_top = sim::underfall::course::LID_TOP as f32 / 100.0 - 1.5;
    let t0 = s.world().frame;
    let mut out = Out {
        lookout_at: None,
        lid_at: None,
        highest: y_of(&s),
        falls: 0,
        asks: 0,
        frames: 0,
        why: "time",
    };
    let mut asks_without_ground = 0;
    while s.world().frame - t0 < minutes * 3600 {
        let before = y_of(&s);
        let r = s.run("climb course 15s");
        out.asks += 1;
        let now = y_of(&s);
        if std::env::var("SKILL_DEBUG").is_ok() {
            let w = s.world();
            let (p, o) = (w.players[0].pos, w.map_origin());
            eprintln!("  at {:.1},{:.1}", m(p.x.add(o.x)), m(p.z.add(o.z)));
            eprintln!(
                "  y {now:.1}: {}",
                r.lines()
                    .rev()
                    .find(|l| l.starts_with("woke:"))
                    .unwrap_or("")
            );
        }
        // A death on the Underfall is a waking at the start, high up and far from the climb.
        if r.contains("-- you wake at") {
            out.why = "died";
            break;
        }
        out.highest = out.highest.max(now);
        if now >= top && out.lookout_at.is_none() {
            out.lookout_at = Some(s.world().frame - t0);
            if !lid {
                out.why = "lookout";
                break;
            }
        }
        if lid && now >= lid_top {
            out.lid_at = Some(s.world().frame - t0);
            out.why = "lid";
            break;
        }
        match reason(&r) {
            "unseen" => look_round(&mut s),
            "dropped" | "hurt" => out.falls += 1,
            "dead" | "over" => {
                out.why = "dead";
                break;
            }
            "done" | "arrived" | "cannot" => {
                // The bot has no way on from where it stands.
                if now <= before + 0.5 {
                    asks_without_ground += 1;
                    if asks_without_ground >= 6 {
                        out.why = "no way on";
                        break;
                    }
                }
            }
            _ => {}
        }
        if now > before + 0.5 {
            asks_without_ground = 0;
        }
    }
    out.frames = s.world().frame - t0;
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let skills: Vec<u8> = args
        .first()
        .map_or("100,50".to_string(), |a| a.clone())
        .split(',')
        .filter_map(|t| t.parse().ok())
        .collect();
    let seeds: u32 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(20);
    let minutes: u32 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(8);
    let lid = args.get(3).is_some_and(|a| a == "lid");
    println!("skill seed result lookout_s lid_s highest_y falls asks game_s wall_s");
    for skill in skills {
        let (mut won, mut hs, mut times) = (0u32, Vec::new(), Vec::new());
        let mut lids: Vec<f32> = Vec::new();
        let start = Instant::now();
        let first: u32 = std::env::var("SKILL_FIRST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        for seed in first..first + seeds {
            let t = Instant::now();
            let o = run(skill, seed, minutes, lid);
            println!(
                "{skill} {seed} {} {} {} {:.1} {} {} {:.0} {:.1}",
                o.why.replace(' ', "-"),
                o.lookout_at
                    .map_or("-".to_string(), |f| format!("{:.0}", f as f32 / 60.0)),
                o.lid_at
                    .map_or("-".to_string(), |f| format!("{:.0}", f as f32 / 60.0)),
                o.highest,
                o.falls,
                o.asks,
                o.frames as f32 / 60.0,
                t.elapsed().as_secs_f32()
            );
            won += u32::from(o.lookout_at.is_some());
            hs.push(o.highest);
            if let Some(f) = o.lookout_at {
                times.push(f as f32 / 60.0);
            }
            if let Some(f) = o.lid_at {
                lids.push(f as f32 / 60.0);
            }
        }
        hs.sort_by(f32::total_cmp);
        times.sort_by(f32::total_cmp);
        println!(
            "SUMMARY skill {skill}: {won}/{seeds} reached the lookout; highest median {:.1} min {:.1} max {:.1}; median time to the lookout {} s; wall {:.0} s",
            hs[hs.len() / 2],
            hs[0],
            hs[hs.len() - 1],
            times
                .get(times.len() / 2)
                .map_or("-".to_string(), |t| format!("{t:.0}")),
            start.elapsed().as_secs_f32()
        );
        if lid {
            lids.sort_by(f32::total_cmp);
            println!(
                "LID skill {skill}: {}/{seeds}; median time {} s",
                lids.len(),
                lids.get(lids.len() / 2)
                    .map_or("-".to_string(), |t| format!("{t:.0}"))
            );
        }
    }
}

//! **Where the clumsy runs fall** (round 12, ease): `skill_course`, with every fall put on a hop of
//! the course (the stand it left and the one it aimed at) and the whole line as a goal.
//!
//! `cargo run --release -p play --example skill_falls -- <skill>[,..] [seeds=20] [minutes=8] [goal=lookout|lid] [first=0]`
//!
//! Was: **The skill table for the Underfall's course** (round 12, item 6): the Novice from the apron
//! asks `climb course` as a tester would, over and over, on a hand of a given skill and seed, and
//! this records whether it got to the lookout and how high it got.
//!
//! `cargo run --release -p play --example skill_course -- <skill>[,<skill>..] [seeds=20] [minutes=8]`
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
    highest: f32,
    falls: u32,
    asks: u32,
    frames: u32,
    why: &'static str,
    falls_at: Vec<FallAt>,
    min_hp: i32,
    lid_at: Option<u32>,
    swims: u32,
}

struct FallAt {
    at: u32,
    from: Option<usize>,
    aim: Option<usize>,
    drop: f32,
    high: f32,
    regained: Option<u32>,
    hp_lost: i32,
}

/// The stand a point on the course stands over: the one whose top is near `y` and whose edge
/// is nearest.
fn stand_of(c: &sim::underfall::course::Course, p: [f32; 3], slack: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, st) in c.stands.iter().enumerate() {
        let top = st.top as f32 / 100.0;
        if (top - p[1]).abs() > slack {
            continue;
        }
        let (dx, dz) = (st.at.0 as f32 / 100.0 - p[0], st.at.1 as f32 / 100.0 - p[2]);
        let r = st.radius_at(st.top) as f32 / 100.0;
        let d = (dx * dx + dz * dz).sqrt() - r;
        if d < 1.5 && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, i));
        }
    }
    best.map(|b| b.1)
}

fn run(skill: u8, seed: u32, minutes: u32, lid: bool) -> Out {
    let (ax, az) = sim::underfall::course::APRON.0;
    let (ax, az) = (ax as f32 / 100.0, az as f32 / 100.0 - 3.0);
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(ax).sub(o.x), Fx::from_int(60).sub(o.y), f(az).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(ax, y, az);
    s.run("step 2");
    look_round(&mut s);
    s.run(&format!("skill {skill} seed {seed}"));
    let course = sim::underfall::course::course();
    let top = course.stands[course.lookout].top as f32 / 100.0 - 1.5;
    let goal = if lid {
        course.exit.top as f32 / 100.0 - 1.5
    } else {
        top
    };
    let t0 = s.world().frame;
    let mut out = Out {
        lookout_at: None,
        highest: y_of(&s),
        falls: 0,
        asks: 0,
        frames: 0,
        why: "time",
        falls_at: Vec::new(),
        min_hp: s.world().players[0].health,
        lid_at: None,
        swims: 0,
    };
    let mut seen_falls = 0usize;
    let mut asks_without_ground = 0;
    while s.world().frame - t0 < minutes * 3600 {
        let before = y_of(&s);
        let hp_start = s.world().players[0].health;
        let r = s.run("climb course 15s");
        out.asks += 1;
        let now = y_of(&s);
        if std::env::var("SKILL_DEBUG").is_ok() {
            let w = s.world();
            let (p, o) = (w.players[0].pos, w.map_origin());
            eprintln!(
                "  at {:.1},{:.1} grounded {} vel {:.2},{:.2},{:.2} act {:?}",
                m(p.x.add(o.x)),
                m(p.z.add(o.z)),
                w.players[0].grounded,
                m(w.players[0].vel.x),
                m(w.players[0].vel.y),
                m(w.players[0].vel.z),
                w.players[0].action
            );
            eprintln!(
                "  y {now:.1}: {}",
                r.lines()
                    .rev()
                    .find(|l| l.starts_with("woke:"))
                    .unwrap_or("")
            );
        }
        let hp_before = hp_start;
        out.highest = out.highest.max(now);
        out.min_hp = out.min_hp.min(s.world().players[0].health);
        let nowf = s.world().frame - t0;
        if out.lookout_at.is_none() && out.highest >= top {
            out.lookout_at = Some(nowf);
        }
        for f in &s.fall_log[seen_falls..] {
            let drop = f.from[1] - f.landed[1];
            out.falls_at.push(FallAt {
                at: nowf,
                from: stand_of(course, f.from, 1.5),
                aim: f.aim.and_then(|a| stand_of(course, a, 1.5)),
                drop,
                high: out.highest,
                regained: None,
                hp_lost: (hp_before - s.world().players[0].health).max(0),
            });
        }
        seen_falls = s.fall_log.len();
        // A fall is regained once the highest point is passed again.
        for f in out.falls_at.iter_mut() {
            if f.regained.is_none() && f.at < nowf && now > f.high + 0.5 {
                f.regained = Some(nowf);
            }
        }
        if now >= goal {
            out.lid_at = Some(nowf);
            out.why = if lid { "lid" } else { "lookout" };
            break;
        }
        match reason(&r) {
            "unseen" => look_round(&mut s),
            "dropped" | "hurt" => out.falls += 1,
            "dead" | "over" => {
                out.why = "dead";
                break;
            }
            "done" | "arrived" | "cannot" | "time" | "slow" => {
                // The bot has no way on from where it stands (or has spent its ask in the water
                // getting nowhere): a tester looks round from here (it goes only over ground
                // that has been on the screen), and, down at the water, swims back to the apron
                // (the bot only swims when told).
                if now <= before + 0.5 {
                    match asks_without_ground {
                        0 => look_round(&mut s),
                        1 | 3 | 5 | 7 if now < 3.0 => {
                            // The apron, the north ramp's first boulder (which the shore's plates
                            // lead to) or the first step: where a swimmer climbs out.
                            let (x, z) = match asks_without_ground {
                                1 => {
                                    let (ax, az) = sim::underfall::course::APRON.0;
                                    (ax, az - 200)
                                }
                                3 => course.stands[course.ramps[0].stands[0]].at,
                                _ => {
                                    // The nearest low stone in sight: a swimmer's way out.
                                    let w = s.world();
                                    let (px, pz) = (
                                        m(w.players[0].pos.x.add(w.map_origin().x)) * 100.0,
                                        m(w.players[0].pos.z.add(w.map_origin().z)) * 100.0,
                                    );
                                    course
                                        .stands
                                        .iter()
                                        .filter(|st| {
                                            st.top <= 300
                                                && st.sort != sim::underfall::course::Sort::Pillar
                                        })
                                        .min_by(|a, b| {
                                            let d = |st: &sim::underfall::course::Stand| {
                                                (st.at.0 as f32 - px).hypot(st.at.1 as f32 - pz)
                                            };
                                            d(a).total_cmp(&d(b))
                                        })
                                        .map_or((0, 0), |st| st.at)
                                }
                            };
                            s.run(&format!(
                                "go {} {} swim 20s",
                                x as f32 / 100.0,
                                z as f32 / 100.0
                            ));
                            out.swims += 1;
                        }
                        _ => {}
                    }
                    asks_without_ground += 1;
                    if asks_without_ground >= 9 {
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

fn name(c: &sim::underfall::course::Course, i: Option<usize>) -> String {
    i.map_or("?".to_string(), |i| {
        let st = &c.stands[i];
        format!(
            "{i}@{:.1},{:.1},y{:.1}",
            st.at.0 as f32 / 100.0,
            st.at.1 as f32 / 100.0,
            st.top as f32 / 100.0
        )
    })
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
    let first: u32 = args.get(4).and_then(|a| a.parse().ok()).unwrap_or(0);
    let course = sim::underfall::course::course();
    println!("skill seed result goal_s lookout_s highest_y falls min_hp game_s wall_s swims");
    for skill in skills {
        let mut per_hop: std::collections::BTreeMap<(Option<usize>, Option<usize>), u32> =
            Default::default();
        let (mut won, mut looked, mut times, mut costs, mut hps) =
            (0u32, 0u32, Vec::new(), Vec::new(), Vec::new());
        let (mut falls, mut regained_never, mut deaths) = (0u32, 0u32, 0u32);
        for seed in first..first + seeds {
            let t = Instant::now();
            let o = run(skill, seed, minutes, lid);
            println!(
                "{skill} {seed} {} {} {} {:.1} {} {} {:.0} {:.1} {}",
                o.why,
                o.lid_at
                    .map_or("-".to_string(), |f| format!("{:.0}", f as f32 / 60.0)),
                o.lookout_at
                    .map_or("-".to_string(), |f| format!("{:.0}", f as f32 / 60.0)),
                o.highest,
                o.falls_at.len(),
                o.min_hp,
                o.frames as f32 / 60.0,
                t.elapsed().as_secs_f32(),
                o.swims
            );
            for f in &o.falls_at {
                println!(
                    "FALL {skill} {seed} t{:.0} from {} aim {} drop {:.1} hp -{} back {}",
                    f.at as f32 / 60.0,
                    name(course, f.from),
                    name(course, f.aim),
                    f.drop,
                    f.hp_lost,
                    f.regained.map_or("never".to_string(), |r| format!(
                        "{:.0}s",
                        (r - f.at) as f32 / 60.0
                    )),
                );
                *per_hop.entry((f.from, f.aim)).or_default() += 1;
                falls += 1;
                match f.regained {
                    Some(r) => costs.push((r - f.at) as f32 / 60.0),
                    None => regained_never += 1,
                }
                hps.push(f.hp_lost);
            }
            if o.why == "dead" {
                deaths += 1;
            }
            won += u32::from(o.lid_at.is_some());
            looked += u32::from(o.lookout_at.is_some());
            if let Some(f) = o.lid_at {
                times.push(f as f32 / 60.0);
            }
        }
        times.sort_by(f32::total_cmp);
        costs.sort_by(f32::total_cmp);
        println!(
            "SUMMARY skill {skill}: goal {won}/{seeds}, lookout {looked}/{seeds}; median time {} s; falls {falls}, never regained {regained_never}, deaths {deaths}, median regain {} s, hp lost total {}",
            times
                .get(times.len() / 2)
                .map_or("-".to_string(), |t| format!("{t:.0}")),
            costs
                .get(costs.len() / 2)
                .map_or("-".to_string(), |t| format!("{t:.0}")),
            hps.iter().sum::<i32>()
        );
        let mut hops: Vec<_> = per_hop.into_iter().collect();
        hops.sort_by_key(|h| std::cmp::Reverse(h.1));
        for ((a, b), n) in hops {
            let gap = match (a, b) {
                (Some(a), Some(b)) => format!(
                    "gap {:.1} rise {:.1}",
                    sim::underfall::course::gap(&course.stands[a].poly(), &course.stands[b].poly())
                        as f32
                        / 100.0,
                    (course.stands[b].top - course.stands[a].top) as f32 / 100.0
                ),
                _ => String::new(),
            };
            println!(
                "HOP skill {skill} n {n}: {} -> {} {gap}",
                name(course, a),
                name(course, b)
            );
        }
    }
}

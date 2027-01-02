//! `--sight screen`: a fight told with what the screen and the speakers carry,
//! and fought by the tester's own presses (`src/screen.rs`, `src/pose.rs`).
//! Without it every reply is what it was.

use play::Session;
use play::pose::{Pose, Seen};
use sim::breed::{build::MoveKind, homes::FIRST_HUNT, world};
use sim::{Fx, V3};

fn slot(s: &Session) -> usize {
    s.world().bred.slot_of(FIRST_HUNT).expect("the quarry")
}

/// The first quarry on its pasture at the first frame of this move, facing east,
/// and the fighter `off` metres from it (east, south), looking at it.
fn staged(screen: bool, class: &str, kind: MoveKind, off: (i32, i32)) -> Session {
    let mut s = Session::new();
    s.set_screen(screen);
    s.run(&format!("start harrowgate {class}"));
    s.world_mut().players[0].pos = s.world().harrow_saddle();
    let yaw = (-off.1 as f32)
        .atan2(-off.0 as f32)
        .to_degrees()
        .rem_euclid(360.0);
    s.run(&format!("look {yaw:.0} -5"));
    s.run("step 12");
    let i = slot(&s);
    let w = s.world_mut();
    let mut at = w.bred.live[i].pos().add(V3::new(
        Fx::from_int(off.0),
        Fx::from_int(8),
        Fx::from_int(off.1),
    ));
    at.y = w.terrain().ground_under(at);
    w.players[0].pos = at;
    w.players[0].vel = V3::ZERO;
    let q = &mut w.bred.live[i];
    q.act = 3;
    q.index = world::moves_of(FIRST_HUNT)
        .0
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == kind))
        .unwrap() as u8;
    q.act_a = 0;
    q.act_b = 0;
    q.facing = 0;
    q.stun = 0;
    q.dist = Fx::from_int(12).raw();
    s
}

fn kit() -> Vec<sim::breed::build::MoveSpec> {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    moves[..n].iter().flatten().copied().collect()
}

/// A count of frames (`27f`), a health number, or a word only the data has.
fn leaks(reply: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in reply.lines().filter(|l| !l.starts_with("eye: ")) {
        for w in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')) {
            let w = w.trim_matches('.');
            let counted = w
                .strip_suffix('f')
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            let health = w
                .strip_prefix("hp")
                .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()));
            if counted || health {
                out.push(format!("{w}: {line}"));
            }
        }
        for word in [
            "WINDUP",
            "STRIKING",
            "(open",
            "open!",
            "HITSTUN",
            "invulnerable",
            "TOPPLED",
            "topple bar",
            "blow(s)",
            "windup",
            "tailsweep",
            "backkick",
            "rearslam",
            "spikespray",
            "charge",
            "stomp",
            "hp=",
            "ran=",
        ] {
            if line.contains(word) {
                out.push(format!("{word}: {line}"));
            }
        }
    }
    out
}

/// The `ev` lines that tell a pose.
fn poses(reply: &str) -> Vec<&str> {
    reply
        .lines()
        .filter_map(|l| l.strip_prefix("  ev "))
        .filter(|l| {
            l.starts_with("it ")
                || l.starts_with("its ")
                || l.contains(" it, off the ")
                || l.starts_with("the lifted")
                || l.starts_with("both hind")
                || l.starts_with("quills ")
        })
        .collect()
}

#[test]
fn every_move_of_the_first_quarry_is_seen_in_its_own_phase_once() {
    let kit = kit();
    assert!(kit.len() >= 8, "{kit:?}");
    let mut drawn = Vec::new();
    for (index, spec) in kit.iter().enumerate() {
        for bearing in [0i16, 6000, -6000] {
            let l = world::Live {
                kind: FIRST_HUNT as u8,
                health: 100,
                act: 3,
                index: index as u8,
                act_b: bearing,
                ..world::Live::EMPTY
            };
            let seen = Seen::of(&l).unwrap();
            let end = spec.startup + spec.active + spec.recovery;
            let mut told: Vec<(i32, Pose)> = Vec::new();
            for f in 0..end {
                let p = seen.at(f);
                if told.last().is_none_or(|t| t.1 != p) {
                    told.push((f, p));
                }
            }
            let k = spec.kind;
            let order: Vec<Pose> = told.iter().map(|t| t.1).collect();
            assert_eq!(
                order,
                [
                    Pose::Level,
                    Pose::Drawn(k),
                    Pose::Loosed(k),
                    Pose::Sagging,
                    Pose::Level
                ],
                "{k:?} turned {bearing}: {told:?}"
            );
            // The warning is a warning: the body shows it in the first half.
            assert!(
                told[1].0 > 0 && told[1].0 <= spec.startup / 2,
                "{k:?} {told:?}"
            );
            let strike = spec.startup..spec.startup + spec.active;
            assert!(strike.contains(&told[2].0), "{k:?} {told:?}");
            assert!(told[3].0 >= strike.end && told[4].0 < end, "{k:?} {told:?}");
            // Spent through the whole recovery: its head is up again at the end of it.
            assert!(told[4].0 >= end - 4, "{k:?} up at {} of {end}", told[4].0);
        }
        let words = Pose::Drawn(spec.kind).sentence(Pose::Level).unwrap();
        assert!(!drawn.contains(&words), "two moves drawn alike: {words}");
        drawn.push(words);
        // Said without the move's name.
        let name = format!("{:?}", spec.kind).to_lowercase();
        for p in [Pose::Drawn(spec.kind), Pose::Loosed(spec.kind)] {
            let said = format!("{} {}", p.sentence(Pose::Level).unwrap(), p.held());
            assert!(!said.to_lowercase().contains(&name), "{said}");
        }
    }
}

#[test]
fn a_fight_says_each_pose_once_and_in_order() {
    for spec in kit() {
        // Beside it and out of the way, so that nothing interrupts.
        let mut s = staged(true, "champion", spec.kind, (3, 11));
        let end = spec.startup + spec.active + spec.recovery;
        let r = s.run(&format!("step {}", end - 1));
        let said = poses(&r);
        let want = [
            Pose::Drawn(spec.kind).sentence(Pose::Level).unwrap(),
            Pose::Loosed(spec.kind).sentence(Pose::Level).unwrap(),
            Pose::Sagging.sentence(Pose::Level).unwrap(),
            Pose::Level.sentence(Pose::Sagging).unwrap(),
        ];
        assert_eq!(&said[..4.min(said.len())], want, "{:?}: {r}", spec.kind);
        assert_eq!(leaks(&r), Vec::<String>::new(), "{r}");
    }
}

#[test]
fn the_lane_is_told_as_the_picture_has_it_and_whether_you_stand_in_it() {
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    let r = s.run("step 20 wake");
    assert!(
        r.contains("ev a violet lane on the floor ahead of it, you are standing in it"),
        "{r}"
    );
    assert!(
        r.contains("\nfloor: a violet lane on the floor ahead of it"),
        "{r}"
    );
    assert!(r.contains("woke: seen "), "{r}");
    let mut s = staged(true, "champion", MoveKind::Charge, (6, 11));
    let r = s.run("step 20 wake");
    assert!(
        r.contains("ev a violet lane on the floor ahead of it\n"),
        "{r}"
    );
}

/// The moves whose mark is a disc or a fan, and how each is told.
const LANDING: [(MoveKind, &str); 4] = [
    (MoveKind::Stomp, "disc on the floor ahead of it"),
    (MoveKind::RearSlam, "disc on the floor ahead of it"),
    (MoveKind::BackKick, "disc on the floor under its hind legs"),
    (MoveKind::TailSweep, "fan on the floor behind it"),
];

fn spec_of(kind: MoveKind) -> sim::breed::build::MoveSpec {
    kit().into_iter().find(|m| m.kind == kind).unwrap()
}

#[test]
fn each_disc_and_the_fan_are_told_at_first_sight_and_once_red() {
    for (kind, mark) in LANDING {
        let spec = spec_of(kind);
        // The very first frame it is drawn, before the body has shown anything.
        let mut s = staged(true, "champion", kind, (3, 11));
        let from = s.world().frame;
        let r = s.run("step 1 wake");
        assert!(
            r.contains(&format!("\n  ev a violet {mark}\n")),
            "{kind:?}: {r}"
        );
        assert!(
            r.contains(&format!("\nfloor: a violet {mark}")),
            "{kind:?}: {r}"
        );
        // The time to take it in runs from the mark, not from the pose over it.
        assert_eq!(
            s.world().frame,
            from + 1 + hunt::REACTION as u32,
            "{kind:?}"
        );
        let mut s = staged(true, "champion", kind, (3, 11));
        let r = s.run(&format!("step {}", spec.startup + spec.active + 4));
        let said: Vec<&str> = r
            .lines()
            .filter(|l| l.starts_with("  ev ") && l.contains(" on the floor"))
            .collect();
        let shape = mark.split(' ').next().unwrap();
        assert_eq!(
            said,
            [
                format!("  ev a violet {mark}"),
                format!("  ev the {shape} on the floor turns red")
            ],
            "{kind:?}: {r}"
        );
        // The mark before the pose.
        let at = |w: &str| r.find(w).unwrap_or_else(|| panic!("{w}: {r}"));
        assert!(at(mark) < at(Pose::Drawn(kind).sentence(Pose::Level).unwrap()));
        assert_eq!(leaks(&r), Vec::<String>::new(), "{r}");
        // While it is out, and never after.
        let mut s = staged(true, "champion", kind, (3, 11));
        let i = slot(&s);
        s.world_mut().bred.live[i].act_a = spec.startup as i16;
        let r = s.run("step 1");
        assert!(
            r.contains(&format!("ev a red {mark}")),
            "first seen red, {kind:?}: {r}"
        );
        assert!(!r.contains("\nfloor: "), "{kind:?}: {r}");
    }
}

/// The mark on the screen and the animal off it, then turned toward: its pose is new
/// on the frame it comes into view, however long the mark has lain there.
#[test]
fn a_pose_first_seen_long_after_its_mark_is_waited_for() {
    for (kind, off) in [(MoveKind::RearSlam, (8, 1)), (MoveKind::Charge, (10, 2))] {
        let pose = Pose::Drawn(kind).sentence(Pose::Level).unwrap();
        let mut late = 0;
        for yaw in (0..360).step_by(15) {
            let mut s = staged(true, "champion", kind, off);
            let (i, q, me) = (
                slot(&s),
                s.world().bred.live[slot(&s)],
                s.world().players[0],
            );
            s.world_mut().bred.live[i].act = 0;
            s.run(&format!("look {yaw} -20"));
            s.run("step 120");
            s.world_mut().bred.live[i].act = 0;
            s.run("step 1");
            // Looking that way already as the move begins.
            s.world_mut().bred.live[i] = q;
            s.world_mut().players[0] = me;
            let r = s.run("step 1");
            if !r.contains("ev a violet ") || r.contains(pose) {
                continue;
            }
            s.run("step 4");
            s.run("look at b65");
            for _ in 0..30 {
                let from = s.world().frame;
                let r = s.run("step 1");
                if r.contains(pose) {
                    let took = s.world().frame - from;
                    assert!(
                        took >= hunt::REACTION as u32,
                        "{kind:?} looking {yaw}: back {took} frames after it came into view, \
                         the mark {} old: {r}",
                        s.world().bred.live[i].act_a
                    );
                    late += 1;
                    break;
                }
            }
        }
        assert!(late > 0, "{kind:?}: never turned toward");
    }
}

#[test]
fn whether_you_stand_in_a_disc_or_the_fan_is_what_its_blow_can_reach() {
    let words = ", you are standing in it";
    for (kind, mark) in LANDING {
        let mut answers = [0; 2];
        for off in [
            (2, 0),
            (-1, 1),
            (-2, 0),
            (-4, 0),
            (0, 3),
            (4, 1),
            (0, 8),
            (9, 0),
        ] {
            let mut s = staged(true, "champion", kind, off);
            let r = s.run("step 1");
            // The ground its blow reaches, as the game draws it, as the reply ends.
            let (w, l) = (s.world(), s.world().bred.live[slot(&s)]);
            let (ground, me) = (w.terrain(), w.players[0].pos);
            let (now, o) = (w.frame as i32, w.map_origin());
            let on = match world::blow_wedge(&l, now, o, &ground) {
                Some((at, reach, start, span, inner)) => {
                    let to = me.sub(at);
                    let (x, z) = (to.x.to_f32_for_render(), to.z.to_f32_for_render());
                    let turn = z.atan2(x) / std::f32::consts::TAU - start.to_f32_for_render();
                    to.flat_len() <= inner
                        || to.flat_len() <= reach
                            && turn.rem_euclid(1.0) <= span.to_f32_for_render()
                }
                None => {
                    let (at, r) = world::blow_area(&l, now, o, &ground).unwrap();
                    me.sub(at).flat_len() <= r
                }
            };
            let Some(line) = r.lines().find(|l| l.starts_with("floor: ")) else {
                // Behind the look, or under it: not on the screen, so not told.
                continue;
            };
            assert!(line.contains(&format!("a violet {mark}")), "{kind:?}: {r}");
            assert_eq!(line.ends_with(words), on, "{kind:?} from {off:?}: {r}");
            answers[usize::from(on)] += 1;
        }
        assert!(answers[0] > 0 && answers[1] > 0, "{kind:?}: {answers:?}");
    }
}

#[test]
fn getting_out_of_a_disc_or_the_fan_is_logged_as_out_of_the_lane() {
    for (kind, _) in LANDING {
        for keys in ["s 20", "s+dodge 6"] {
            // Before it could have been taken in, in the line it showed in.
            let mut s = staged(true, "champion", kind, (2, 0));
            let r = reactions(&mut s, &format!("raw - 6; raw {keys}"));
            for what in ["chained answer", "early press"] {
                assert!(
                    r.iter().any(|l| l.contains(what) && l.contains("of=mark")),
                    "{kind:?} {keys} {what}: {r:?}"
                );
            }
            assert_eq!(s.early_presses().len(), 1, "{kind:?} {keys}");
            // Chained, in good time; and read first, then left.
            let mut s = staged(true, "champion", kind, (2, 0));
            let r = reactions(&mut s, &format!("step 60 wake; raw {keys}"));
            assert!(
                r.len() == 1 && r[0].contains("chained answer") && r[0].contains("of=mark"),
                "{kind:?} {keys}: {r:?}"
            );
            let mut s = staged(true, "champion", kind, (2, 0));
            s.run("step 1 wake");
            let r = reactions(&mut s, &format!("raw {keys}"));
            assert!(r.is_empty(), "{kind:?} {keys}: {r:?}");
        }
    }
}

#[test]
fn the_step_back_is_told_when_it_steps_back_and_never_after_its_run() {
    const SAID: &str = "ev it walks away from you, head up";
    // Each move to the last frame of its recovery, with you close or far off it.
    let after = |kind: MoveKind, off: (i32, i32)| {
        let spec = spec_of(kind);
        let mut s = staged(true, "champion", kind, (3, 9));
        let i = slot(&s);
        let end = spec.startup + spec.active + spec.recovery;
        s.world_mut().bred.live[i].act_a = (end - 20) as i16;
        let w = s.world_mut();
        let middle = world::stands(&w.bred.live[i]);
        let mut at = middle.add(V3::new(
            Fx::from_int(off.0),
            Fx::from_int(8),
            Fx::from_int(off.1),
        ));
        at.y = w.terrain().ground_under(at);
        w.players[0].pos = at;
        // As it is when it has made the move itself.
        let l = &mut w.bred.live[i];
        l.brain.last = l.index;
        l.brain.rest = 108;
        s.run("look at b65");
        s.run("step 100")
    };
    assert!(after(MoveKind::TailSweep, (4, 0)).contains(SAID));
    assert!(!after(MoveKind::TailSweep, (10, 0)).contains(SAID));
    for off in [(4, 0), (0, 3), (-4, 0), (10, 0)] {
        let r = after(MoveKind::Charge, off);
        assert!(!r.contains(SAID), "{off:?}: {r}");
    }
}

#[test]
fn the_picture_draws_a_disc_and_the_fan_violet_and_then_red_in_every_mode() {
    for (kind, mark) in LANDING {
        let spec = spec_of(kind);
        let s = staged(false, "champion", kind, (8, 0));
        let mut opts = eye::Options::new(480, 270);
        opts.look = Some(eye::Look {
            aim: 32768,
            pitch: -3000,
        });
        // The same frame with and without its mark: what is left is the mark's.
        let shot = |f: i32| {
            let mut w = s.world().clone();
            w.bred.live[slot(&s)].act_a = f as i16;
            eye::draw_with(&w, 0, &opts)
        };
        let n = |img: &eye::Image, f: fn(&&[u8; 3]) -> bool| img.px.iter().filter(f).count();
        let violet =
            |p: &&[u8; 3]| p[2] > p[1].saturating_add(40) && p[0] > p[1].saturating_add(20);
        let red = |p: &&[u8; 3]| p[0] > 120 && p[1] < 110 && p[2] < 75;
        let (wound, live, over) = (
            shot(spec.startup - 1),
            shot(spec.startup),
            shot(spec.startup + spec.active),
        );
        let (v, r) = (n(&wound, violet), n(&live, red));
        assert!(
            v > 150 && n(&live, violet) < v / 10,
            "{kind:?} violet {v}, {} live",
            n(&live, violet)
        );
        assert!(
            r > n(&over, red) + 100,
            "{kind:?} red {r}, {} after",
            n(&over, red)
        );
        let shape = mark.split(' ').next().unwrap();
        let says = |img: &eye::Image, c: &str| {
            img.bright
                .iter()
                .any(|b| b.what == format!("a {c} {shape} on the floor"))
        };
        assert!(says(&wound, "violet") && says(&live, "red"), "{kind:?}");
        assert!(!says(&over, "red") && !says(&over, "violet"), "{kind:?}");
    }
}

#[test]
fn without_the_mode_a_disc_is_told_as_it_was() {
    let mut s = staged(false, "champion", MoveKind::Stomp, (2, 0));
    let r = s.run("step 30 wake");
    assert!(
        r.contains("ev +1 windup b65 WINDUP stomp 41/42f -- the floor shivers in a ring 4 m across, its middle "),
        "{r}"
    );
    assert!(!r.contains(" disc ") && !r.contains("violet"), "{r}");
}

#[test]
fn a_fight_by_hand_gives_no_data_away() {
    for class in [
        "champion",
        "reaver",
        "elementalist",
        "bloodmage",
        "dualmage",
    ] {
        let mut s = staged(true, class, MoveKind::Charge, (9, 0));
        let mut all = String::new();
        // Stand in its way, then swing at it for a while.
        for line in [
            "step 130",
            "look at b65",
            "raw w 20",
            "raw lmb 30",
            "obs",
            "raw lmb 30",
            "look at b65",
            "raw a+dodge 8",
            "raw rmb 40",
            "step 60 wake",
            "raw mmb 30",
            "kit",
            "look at b65",
            "raw w+lmb 60",
            "step 200",
            "strip",
            "wake +dealt",
            "raw lmb 30 wake",
            "gear",
            "score",
            "help",
        ] {
            all.push_str(&format!("> {line}\n{}\n", s.run(line)));
        }
        let shown: String = all
            .lines()
            .filter(|l| !l.starts_with("> "))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(leaks(&shown), Vec::<String>::new(), "{all}");
        assert!(shown.contains("your bar drops, "), "{all}");
        // The state the rig's own reports read is on the side, and only there.
        let side = s.take_side();
        assert!(
            side.iter()
                .any(|l| l.starts_with("t=") && l.contains(" hp")),
            "{side:?}"
        );
    }
}

#[test]
fn a_blow_dealt_keeps_its_number_and_the_running_total() {
    let mut s = staged(true, "champion", MoveKind::RearSlam, (3, 0));
    s.run("wake +dealt");
    let i = slot(&s);
    let mut totals = Vec::new();
    for _ in 0..12 {
        s.run("look at b65");
        let before = s.world().bred.live[i].health;
        let r = s.run("raw w+lmb 40");
        let lost = before - s.world().bred.live[i].health;
        if let Some(l) = r.lines().find(|l| l.contains(" dealt ")) {
            assert!(lost > 0 && l.contains(" over it; its bar "), "{l}");
            if let Some((_, t)) = l.split_once("running total ") {
                totals.push(t.parse::<i32>().unwrap());
            }
        }
    }
    assert!(!totals.is_empty(), "no run of blows");
}

#[test]
fn the_other_creatures_lose_their_names_for_moves_and_their_numbers() {
    for scn in ["start gnawers champion", "start mantis champion"] {
        let mut s = Session::new();
        s.set_screen(true);
        let mut all = s.run(scn);
        for line in [
            "obs",
            "step 200",
            "raw w 60",
            "raw lmb 30",
            "step 300 wake",
            "step 300",
            "obs",
        ] {
            all.push('\n');
            all.push_str(&s.run(line));
        }
        assert_eq!(leaks(&all), Vec::<String>::new(), "{all}");
        assert!(all.contains("its bar "), "{all}");
        assert!(
            all.contains("winding up") || all.contains("struck from"),
            "{all}"
        );
    }
}

#[test]
fn a_bot_is_refused_in_a_fight_and_walks_out_of_one() {
    const NO: &str =
        "error screen_only: in this mode a fight is fought with your own presses (raw, step)";
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    assert!(!s.run("step 20 wake").contains("error"));
    assert!(s.in_fight());
    let at = s.world().frame;
    for line in [
        "fight b65",
        "fight near 8s",
        "do attack",
        "do attack b65",
        "do dodge l",
        "do auto 10s",
        "do approach b65",
        "do circle-left",
        "do retreat",
        "do goto 0 0",
        "get away",
        "flee",
        "go 0 0",
        "climb 0 0",
        "hop",
        "go on",
        "watch 2s",
    ] {
        assert_eq!(s.run(line), NO, "{line}");
    }
    assert!(s.run("fork 1").starts_with("error screen_only: "));
    assert_eq!(s.world().frame, at, "a refusal costs no time");
    assert!(!s.run("raw w 5").contains("error"));

    // Out of a fight a walk is a walk; a fight's bot is still refused.
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start harrowgate champion");
    assert!(!s.in_fight());
    assert!(!s.run("do goto -66 26 5s").contains("error"));
    assert!(!s.run("hop").contains("error"));
    assert_eq!(s.run("fight near"), NO);
}

#[test]
fn a_walk_stops_when_a_fight_begins() {
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start harrowgate champion");
    s.run("wake -new -seen");
    s.run("look 169 0");
    s.run("raw w 1000");
    assert!(!s.in_fight(), "too near already");
    let r = s.run("do approach b65 30s");
    assert!(
        r.contains("a fight: from here it is your own presses"),
        "{r}"
    );
    assert!(s.in_fight());
}

#[test]
fn an_early_press_is_recorded_and_still_happens() {
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    s.take_side();
    // Pressed blind, as it begins: the plan was made before it showed.
    let r = s.run("raw - 8; raw a+dodge 6");
    let early = s.early_presses().to_vec();
    assert_eq!(early.len(), 1, "{early:?} {r}");
    assert_eq!(early[0].key, "dodge");
    assert!((early[0].after as usize) < hunt::REACTION, "{early:?}");
    let side = s.take_side();
    let line = format!(
        "REACTION early press frame={} key=dodge after={} of={} limit={}",
        early[0].frame,
        early[0].after,
        early[0].of,
        hunt::REACTION
    );
    assert!(side.contains(&line), "{side:?}");
    assert!(!r.contains("REACTION") && !r.contains("early"), "{r}");
    assert!(r.contains(" rolling "), "the press was dropped: {r}");
    // One a person could have made is not.
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    s.run("step 5");
    s.run("raw a+dodge 6");
    assert!(s.early_presses().is_empty(), "{:?}", s.early_presses());
}

#[test]
fn a_score_counts_the_early_presses_and_keeps_its_page_to_the_log() {
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start gnawers champion");
    s.run("raw w 200");
    s.run("raw lmb 20");
    s.take_side();
    let r = s.run("score");
    let early = s.early_presses().len();
    assert!(
        r.contains(&format!("REACTION early presses: {early} of 1")),
        "{r}"
    );
    assert_eq!(leaks(&r), Vec::<String>::new(), "{r}");
    assert!(s.take_side().iter().any(|l| l.starts_with("SCORE ")));
}

#[test]
fn a_reply_waits_until_what_showed_could_be_taken_in() {
    for line in ["step 1", "step 60 wake", "raw w 3"] {
        let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
        let from = s.world().frame;
        let r = s.run(line);
        // The lane is there on its first frames.
        assert!(r.contains("a violet lane"), "{line}: {r}");
        assert!(
            s.world().frame >= from + hunt::REACTION as u32,
            "{line}: back after {} frames",
            s.world().frame - from
        );
        assert!(
            r.contains(&format!(
                "woke: {} t={} ",
                if line.contains("wake") {
                    "seen"
                } else {
                    "time"
                },
                s.world().frame
            )),
            "{r}"
        );
    }
}

#[test]
fn help_offers_only_what_the_mode_gives() {
    let mut s = Session::new();
    s.set_screen(true);
    for start in ["", "start harrowgate champion", "start underfall recruit"] {
        if !start.is_empty() {
            s.run(start);
        }
        let h = s.run("help");
        for gone in [
            "windup",
            "ev hit -",
            "do <intent>",
            "auto",
            "fight <id",
            "fork",
            "hp30",
            "min_hold",
        ] {
            assert!(!h.contains(gone), "{gone}: {h}");
        }
        assert!(h.contains("raw <keys>") && h.contains("your bar"), "{h}");
    }
}

#[test]
fn without_the_mode_a_fight_is_told_as_it_was() {
    let mut s = staged(false, "champion", MoveKind::Charge, (9, 0));
    let spec = kit()
        .into_iter()
        .find(|m| m.kind == MoveKind::Charge)
        .unwrap();
    let r = s.run("step 30 wake");
    let left = spec.startup - 1;
    assert!(r.starts_with("+1f\n"), "{r}");
    assert!(
        r.contains(&format!(
            "\n  ev +1 windup b65 WINDUP charge {left}/{}f -- a line churns along the floor from it, ",
            spec.startup
        )),
        "{r}"
    );
    let w = s.world();
    assert!(
        r.contains(&format!(
            "\nwoke: windup t={} ran=1f hp={}/{} foes=",
            w.frame,
            w.players[0].health,
            w.players[0].full_health()
        )),
        "{r}"
    );
    let full = world::health_of(FIRST_HUNT);
    assert!(
        r.contains(&format!(" hp{full}/{full} WINDUP charge ")),
        "{r}"
    );
    // Struck where they stand: the amount, its source, the total.
    let r = s.run("step 130");
    let lost = 1000 - s.world().players[0].health;
    assert!(lost > 0, "{r}");
    assert!(
        r.contains(&format!(
            "hit -{lost} from a four-legged creature, about 5 m, "
        )),
        "{r}"
    );
    assert!(r.contains(&format!("took 1 blow(s), -{lost}")), "{r}");
    assert!(!r.contains("your bar") && !r.contains("its bar"), "{r}");
    assert!(s.early_presses().is_empty() && s.take_side().iter().all(|l| !l.starts_with("t=")));
    assert!(s.run("do dodge l").starts_with('+'));
    assert!(s.run("help").contains("INTENTS auto"));
}

#[test]
fn walking_off_is_told_by_the_way_the_gap_goes() {
    let at = |x: i32| world::Live {
        kind: FIRST_HUNT as u8,
        health: 100,
        act: 1,
        x: Fx::ratio(x, 20).raw(),
        ..world::Live::EMPTY
    };
    let me = V3::new(Fx::from_int(-5), Fx::ZERO, Fx::ZERO);
    use play::pose::going;
    assert_eq!(going(&at(0), &at(1), me), Some("away from you"));
    assert_eq!(going(&at(1), &at(0), me), Some("toward you"));
    assert_eq!(going(&at(0), &at(0), me), None);
    let stood = world::Live { act: 0, ..at(1) };
    assert_eq!(going(&at(0), &stood, me), None);
}

#[test]
fn the_picture_draws_the_lane_violet_in_every_mode() {
    // The game paints it violet (`game::spoor::Batch::lane`), in every mode.
    // Violet has more blue than green, amber the other way about.
    let s = staged(false, "champion", MoveKind::Charge, (11, 0));
    let mut w = s.world().clone();
    for _ in 0..30 {
        w.advance([sim::Input::looking_at(0, 32768, -1500); 2]);
    }
    let mut opts = eye::Options::new(320, 180);
    opts.look = Some(eye::Look {
        aim: 32768,
        pitch: -1500,
    });
    let img = eye::draw_with(&w, 0, &opts);
    let n = |f: fn(&&[u8; 3]) -> bool| img.px.iter().filter(f).count();
    let violet = n(|p| p[2] > p[1].saturating_add(40) && p[0] > p[1].saturating_add(20));
    let amber = n(|p| p[0] > p[2].saturating_add(80) && p[1] > p[2].saturating_add(40));
    assert!(
        violet > 200 && violet > amber,
        "violet {violet} amber {amber}"
    );
}

/// **A practice-course target is not a fight** (`sim::targets`): `go c1` in a
/// course is walked, not refused as a fight, and stones and blows on a target
/// start none. A real creature's fight still refuses
/// (`a_bot_is_refused_in_a_fight_and_walks_out_of_one`).
#[test]
fn a_course_target_is_not_a_fight() {
    let mut s = Session::new();
    // A class just taken at a camp hunter, its flash over, and up to the teacher.
    s.run("start recruit_hunter elementalist");
    s.run("take");
    s.run("step 90");
    s.run("obs");
    let walk = s.run("go -27.5 -6 30s");
    let lesson = s.run("take");
    assert!(s.world().standing_course().is_some(), "{walk}\n{lesson}");
    s.run("step 120");
    s.set_screen(true);
    let me = s.world().players[0].pos;
    let targets = (0..s.world().critters.len())
        .filter(|i| {
            s.world()
                .critters
                .get(*i)
                .is_some_and(|c| c.alive() && c.has(sim::critter::flag::TARGET))
        })
        .count();
    assert!(targets > 1, "a course has its targets ({me:?})");
    for line in [
        "look at c1",
        "raw lmb 20",
        "step 30",
        "look at c0",
        "raw lmb 10",
        "step 30",
    ] {
        s.run(line);
        assert!(!s.in_fight(), "after {line}");
    }
    let r = s.run("go c1 5s");
    assert!(!r.contains("screen_only"), "{r}");
    assert!(!s.in_fight(), "{r}");
}

/// A move of the default mode or of the simulation, in any line of a reply.
fn raw_state(reply: &str) -> Vec<&str> {
    reply
        .lines()
        .filter(|l| {
            [
                "open)",
                "open!",
                "TOPPLED",
                "STUMBLED",
                "flinch (",
                "winding up, then striking",
                "held ",
                "toppled",
                "stumble",
                "{",
            ]
            .iter()
            .any(|w| l.contains(w))
        })
        .collect()
}

#[test]
fn a_long_walk_in_a_fight_passes_the_quarry_by_its_pose() {
    let mut s = Session::new();
    s.set_screen(true);
    for line in [
        "start harrowgate champion",
        "look 169 0",
        "raw w 1000",
        "do approach b65 30s",
        "look at b65",
    ] {
        s.run(line);
    }
    let r = s.run("raw w 500");
    let line = r
        .lines()
        .skip_while(|l| !l.contains("on the way:"))
        .find(|l| l.contains("(b65)"))
        .unwrap_or_else(|| panic!("no passage: {r}"));
    assert!(line.contains("head low, legs braced"), "{line}");
    for sim in ["winding up", "striking", "recovering"] {
        assert!(!line.contains(sim), "{line}");
    }
    assert_eq!(leaks(&r), Vec::<String>::new(), "{r}");
    assert_eq!(raw_state(&r), Vec::<&str>::new(), "{r}");
}

#[test]
fn a_long_walk_by_another_creature_says_no_raw_state() {
    use sim::monster::Doing;
    for doing in [
        Doing::Toppled { left: 600 },
        Doing::Stumble {
            left: 600,
            front: true,
        },
        Doing::Flinch { left: 600 },
        Doing::Climb {
            left: 600,
            total: 600,
            rise: 0,
        },
    ] {
        let mut s = Session::new();
        s.set_screen(true);
        s.run("start mantis champion");
        s.run("look at near");
        s.run("step 5");
        s.world_mut().monsters[0].as_mut().unwrap().doing = doing;
        let r = s.run("raw a 490") + &s.run("obs");
        assert!(r.contains("on the way:"), "{r}");
        assert_eq!(leaks(&r), Vec::<String>::new(), "{doing:?}: {r}");
        assert_eq!(raw_state(&r), Vec::<&str>::new(), "{doing:?}: {r}");
    }
}

#[test]
fn a_held_key_moves_the_body_through_a_hold() {
    for (kind, asked) in [
        (MoveKind::Charge, 3),
        (MoveKind::Charge, 68),
        (MoveKind::Bite, 28),
        (MoveKind::Stomp, 46),
        (MoveKind::BackKick, 26),
    ] {
        let mut held = staged(true, "champion", kind, (3, 11));
        let (from, began) = (held.world().players[0].pos, held.world().frame);
        held.run(&format!("raw s {asked}"));
        let ran = held.world().frame - began;
        assert!(ran > asked, "{kind:?}: nothing held the reply back");
        // The same key held for all that time by a hand nobody held back.
        let mut free = staged(false, "champion", kind, (3, 11));
        free.run(&format!("raw s {ran}"));
        assert_eq!(free.world().frame, held.world().frame);
        let (a, b) = (held.world().players[0].pos, free.world().players[0].pos);
        assert_eq!(a, b, "{kind:?}: {asked} asked, {ran} ran");
        let went = a.sub(from).flat_len().to_f32_for_render();
        println!(
            "{kind:?}: raw s {asked} ran {ran} frames and went {went:.2} m, as an unheld hand does"
        );
        assert!(went > ran as f32 * 0.05, "{kind:?}: {went} m in {ran}");
    }
    // With no key held it stands, and an attack is not held down for it.
    let mut s = staged(true, "champion", MoveKind::Charge, (3, 11));
    let from = s.world().players[0].pos;
    s.run("step 3");
    assert_eq!(s.world().players[0].pos, from);
}

/// The reaction lines a command line leaves.
fn reactions(s: &mut Session, line: &str) -> Vec<String> {
    s.take_side();
    s.run(line);
    s.take_side()
        .into_iter()
        .filter(|l| l.starts_with("REACTION"))
        .collect()
}

#[test]
fn an_answer_chained_before_it_was_read_is_logged_apart() {
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    let r = reactions(&mut s, "step 60 wake; raw a+dodge 6");
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].starts_with("REACTION chained answer frame=") && r[0].contains(" key=dodge after="),
        "{r:?}"
    );
    // Read first, then answered: nothing to log.
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    s.run("step 60 wake");
    let r = reactions(&mut s, "raw a+dodge 6");
    assert!(r.is_empty(), "{r:?}");
}

#[test]
fn a_press_is_measured_against_what_it_answers() {
    // Twenty-seven frames after the lane, fifteen after the head came down: in time. (The charge follows the fighter through the first half of its warning, so the head it is drawn with comes down later than it did when the lane was fixed at once.)
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    let r = reactions(&mut s, "raw - 27; raw a+dodge 6");
    assert!(r.iter().all(|l| l.contains("chained")), "{r:?}");
    assert!(s.early_presses().is_empty(), "{:?}", s.early_presses());
    // As the lifted forefoot comes down: an answer to the lifting, long seen.
    let stomp = kit()
        .into_iter()
        .find(|m| m.kind == MoveKind::Stomp)
        .unwrap();
    for at in stomp.startup - 2..stomp.startup + stomp.active {
        let mut s = staged(true, "champion", MoveKind::Stomp, (3, 11));
        s.run("step 9");
        let gone = s.world().bred.live[slot(&s)].act_a as i32;
        let r = reactions(&mut s, &format!("raw - {}; raw a+dodge 6", at - gone));
        assert!(r.is_empty(), "pressed at {at}: {r:?}");
    }
    // A swing at a windup is not an answer to it; one at an opening is.
    let bite = kit()
        .into_iter()
        .find(|m| m.kind == MoveKind::Bite)
        .unwrap();
    let mut s = staged(true, "champion", MoveKind::Bite, (3, 11));
    assert!(reactions(&mut s, "raw - 10; raw lmb 4").is_empty());
    let mut s = staged(true, "champion", MoveKind::Bite, (3, 11));
    let sag = (1..)
        .find(|f| {
            let l = world::Live {
                act_a: *f as i16,
                ..s.world().bred.live[slot(&s)]
            };
            Seen::of(&l).unwrap().at(*f) == Pose::Sagging
        })
        .unwrap();
    assert!(sag > bite.startup + bite.active);
    let r = reactions(&mut s, &format!("raw - {}; raw lmb 4", sag + 4));
    assert!(
        r.iter().any(|l| l.contains("early press")
            && l.contains("key=lmb")
            && l.contains("of=sagging")),
        "{r:?}"
    );
}

#[test]
fn stepping_out_of_the_lane_too_soon_is_logged() {
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    let r = reactions(&mut s, "raw - 5; raw d 20");
    assert!(
        r.iter()
            .any(|l| l.contains("early press") && l.contains("key=d ") && l.contains("of=mark")),
        "{r:?}"
    );
    assert_eq!(s.early_presses().len(), 1);
    // In time, or already on the way when it showed: nothing.
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    s.run("step 5");
    assert!(reactions(&mut s, "raw d 20").is_empty());
    let mut s = staged(true, "champion", MoveKind::Bite, (3, 11));
    assert!(
        reactions(&mut s, "raw - 10; raw d 5").is_empty(),
        "nothing on the floor to leave"
    );
}

#[test]
fn the_quills_are_told_on_the_frame_they_are_first_drawn() {
    let mut s = staged(true, "champion", MoveKind::SpikeSpray, (9, 0));
    // What the eye and the game draw (`view::spoor`), frame by frame.
    let mut w = s.world().clone();
    let mut tracks = view::spoor::Tracks::default();
    let mut drawn = None;
    for _ in 0..120 {
        let keep = [sim::Input::looking_at(0, 32768, 0); 2];
        w.advance(keep);
        tracks.record(&w);
        if tracks
            .shown(&w)
            .any(|(t, _)| t.sign == view::spoor::Sign::Flight)
        {
            drawn = Some(w.bred.live[w.bred.slot_of(FIRST_HUNT).unwrap()].act_a as i32);
            break;
        }
    }
    let l = s.world().bred.live[slot(&s)];
    let told = (0..)
        .find(|f| Seen::of(&l).unwrap().at(*f) == Pose::Loosed(MoveKind::SpikeSpray))
        .unwrap();
    assert_eq!(drawn, Some(told));
    assert!(s.run("step 70").contains("  ev quills fly out from it"));
}

#[test]
fn list_wake_and_do_speak_the_modes_own_words() {
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start mantis champion");
    for (line, gone) in [("wake foo", "windup"), ("list", "do auto"), ("do", "auto")] {
        let r = s.run(line);
        assert!(!r.contains(gone), "{line}: {r}");
    }
}

/// **A blow on a practice-course target is no fight**: slot1's blind run, a
/// Champion through the courses, its presses replayed as they were. The last
/// press lands a hit on `c0` without killing it (`ev dealt you hit c0
/// target`), and the next `go c1` was refused with `screen_only`.
const COURSE_RUN: &[&str] = &[
    "help",
    "start harrowgate champion",
    // The opening look is along the lit way now, as the game's is.
    "look round",
    "go Training teacher",
    "kit",
    "go -27.5 -6 30s",
    "take",
    "look at c0",
    "go c0",
    "look at c0",
    "raw w+lmb 40",
    "look at c1",
    "raw w+lmb 40",
    "go c2",
    "look at c2",
    "raw w+lmb 40",
    "look at c3",
    "raw w+lmb 90",
    "look at c3",
    "raw w+jump+lmb 40",
    "step 60",
    "obs",
    "look at c4",
    "raw w+lmb 60",
    "raw w+jump+lmb 40",
    "step 40",
    "raw w+jump 20",
    "raw lmb 10",
    "take",
    "go c0",
    "look at c0",
    "raw mmb 30",
    "look 29 -10",
    "raw w+mmb 40",
    "look at c0",
    "raw mmb 40",
    "look 287 0",
    "step 30",
    "look -10",
    "raw w+mmb 30",
    "go c2",
    "look at c2",
    "raw w+mmb 30",
    "go c3",
    "look at c3",
    "raw w+mmb 40",
    "look 0 0",
    "obs",
    "look 9 60",
    "raw jump+mmb 40",
    "raw jump 12",
    "raw mmb 20",
    "take",
    "look at c0",
    "raw w+rmb 50",
    "look 26 -8",
    "raw w+rmb 40",
    "raw w+rmb 40",
    "raw s 20",
    "raw rmb 30",
    "go c2",
    "look at c2",
    "raw rmb 30",
    "go c3",
    "look at c3",
    "raw jump+rmb 30",
    "step 60",
    "go c4",
    "look at c4",
    "raw w+rmb 40",
    "take",
    "look at c0",
    "raw w+lmb 40",
    "look 25 -30",
    "raw lmb 30",
    "raw lmb 30",
    "raw mmb 40",
    "go c1",
];

#[test]
fn a_blow_on_a_course_target_leaves_no_fight() {
    let mut s = Session::new();
    s.set_screen(true);
    let mut dealt = false;
    for c in COURSE_RUN {
        dealt |= s.run(c).contains("dealt you hit c0 target");
    }
    assert!(dealt, "the replay no longer lands a hit on a target");
    assert!(!s.in_fight());
    let r = s.run("go c1");
    assert!(!r.contains("screen_only"), "{r}");
}

// ---------------------------------------------------------------------------
// The Underfall's crossing: kinds 4, 7, 17, 22 and 23 (`pose::CROSSING`)
// ---------------------------------------------------------------------------

use play::pose::CROSSING;
use sim::breed::build::MoveSpec;

fn kit_of(kind: usize) -> Vec<MoveSpec> {
    let (moves, n) = world::moves_of(kind);
    moves[..n].iter().flatten().copied().collect()
}

/// A crossing kind at the first frame of its move `index`, turning by `bearing`.
fn in_a_move(kind: usize, index: usize, bearing: i16, dist: i32) -> world::Live {
    world::Live {
        kind: kind as u8,
        health: world::health_of(kind) as i16,
        act: 3,
        index: index as u8,
        act_b: bearing,
        dist: Fx::from_int(dist).raw(),
        ..world::Live::EMPTY
    }
}

/// The poses a move is told by, in order, each with its first frame.
fn told(seen: &Seen, end: i32) -> Vec<(i32, Pose)> {
    let mut out: Vec<(i32, Pose)> = Vec::new();
    for f in 0..end {
        let p = seen.at(f);
        if out.last().is_none_or(|t| t.1 != p) {
            out.push((f, p));
        }
    }
    out
}

/// What the crossing kinds cannot show: the gathering of the guard, and the
/// letting go of the curl, which is the same pose as its gathering.
fn untold(kind: usize, k: MoveKind, struck: bool) -> bool {
    matches!(
        (kind, k, struck),
        (22, MoveKind::Guard, false) | (22, MoveKind::Curl, true)
    )
}

#[test]
fn every_move_of_the_crossing_kinds_is_seen_in_its_own_phase_once() {
    for kind in CROSSING {
        let mut drawn = Vec::new();
        for (index, spec) in kit_of(kind).iter().enumerate() {
            let k = spec.kind;
            let (up, done) = (spec.startup, spec.startup + spec.active);
            for (bearing, dist) in [(0, 12), (6000, 12), (-6000, 12), (0, 1), (0, 3)] {
                let seen = Seen::of(&in_a_move(kind, index, bearing, dist)).unwrap();
                let told = told(&seen, done + spec.recovery);
                let what = format!("{kind} {k:?} turned {bearing} at {dist}: {told:?}");
                let mut want = vec![Pose::Level];
                if !untold(kind, k, false) {
                    want.push(Pose::Drawn(k));
                    // A warning is a warning: the body shows it in the first half.
                    assert!(told[1].0 > 0 && told[1].0 <= up / 2, "{what}");
                }
                if !untold(kind, k, true) {
                    let at = told[want.len()].0;
                    want.push(Pose::Loosed(k));
                    assert!((up..done).contains(&at), "{what}");
                }
                // Back as it stood, in the recovery and not before.
                assert!(told.last().unwrap().0 >= done, "{what}");
                want.push(Pose::Level);
                let order: Vec<Pose> = told.iter().map(|t| t.1).collect();
                assert_eq!(order, want, "{what}");
            }
            for (pose, struck) in [(Pose::Drawn(k), false), (Pose::Loosed(k), true)] {
                let said = pose.said(kind, Pose::Level);
                assert_eq!(said.is_none(), untold(kind, k, struck), "{kind} {pose:?}");
                if let (Some(said), false) = (said, struck) {
                    drawn.push((k, said));
                }
                // Said without a move's name, its own or another's.
                let all = format!("{} {}", said.unwrap_or(""), pose.holds(kind));
                assert_eq!(crossing_leaks(&all), Vec::<String>::new());
            }
        }
        // No two moves are drawn alike, but for the far shore hunter's two that are.
        for (i, (a, words)) in drawn.iter().enumerate() {
            for (b, other) in &drawn[..i] {
                let alike = kind == 23 && (*b, *a) == (MoveKind::Conjure, MoveKind::Shake);
                assert_eq!(words == other, alike, "{kind} {a:?} {b:?}: {words}");
            }
        }
    }
}

/// [`leaks`], and the name of any move a crossing kind has, or of its magic.
fn crossing_leaks(reply: &str) -> Vec<String> {
    let mut names: Vec<String> = CROSSING
        .iter()
        .flat_map(|k| kit_of(*k))
        .map(|m| format!("{:?}", m.kind).to_lowercase())
        .collect();
    names.extend(["stamp", "crack", "hurl"].map(String::from));
    let mut out = leaks(reply);
    // `meters:` is the fighter's own (the Champion has a rush).
    let own = |l: &str| l.starts_with("eye: ") || l.starts_with("meters: ");
    for line in reply.lines().filter(|l| !own(l)) {
        let said = line.to_lowercase();
        let has = |n: &str| {
            said.split(|c: char| !c.is_ascii_alphanumeric())
                .any(|w| w == n)
        };
        for n in &names {
            if has(n) {
                out.push(format!("{n}: {line}"));
            }
        }
    }
    out
}

#[test]
fn a_crossing_kind_that_is_hit_flinches_and_then_stands() {
    for kind in CROSSING {
        let mut l = in_a_move(kind, 0, 0, 3);
        let seen = Seen::of(&l).unwrap();
        l.stun = 5;
        assert_eq!(play::pose::now(&l, Some(&seen)), Pose::Flinching);
        assert_eq!(Pose::Flinching.said(kind, Pose::Level), Some("it flinches"));
        // No legs are counted: one of them has six, one eight, one two.
        assert_eq!(
            Pose::Level.said(kind, Pose::Flinching),
            Some("it stands as it did before")
        );
    }
    // The first quarry keeps its own words.
    for p in [Pose::Level, Pose::Sagging, Pose::Drawn(MoveKind::Bite)] {
        assert_eq!(p.said(FIRST_HUNT, Pose::Sagging), p.sentence(Pose::Sagging));
        assert_eq!(p.holds(FIRST_HUNT), p.held());
    }
}

#[test]
fn a_pose_that_leads_to_no_blow_is_nothing_to_answer() {
    for kind in CROSSING {
        for m in kit_of(kind) {
            let of = Pose::Drawn(m.kind).answered(kind);
            assert_eq!(of, (m.damage > 0).then_some("drawn"), "{kind} {:?}", m.kind);
        }
    }
}

/// A crossing kind on the Underfall's turf at the first frame of a move, facing
/// east, nothing else of the pool about, and the fighter `off` metres from it.
fn on_the_turf(screen: bool, class: &str, kind: usize, index: usize, off: (i32, i32)) -> Session {
    let mut s = Session::new();
    s.set_screen(screen);
    s.run(&format!("start underfall_plain {class}"));
    let yaw = (-off.1 as f32)
        .atan2(-off.0 as f32)
        .to_degrees()
        .rem_euclid(360.0);
    s.run(&format!("look {yaw:.0} -8"));
    s.run("step 12");
    let w = s.world_mut();
    for m in w.monsters.iter_mut() {
        *m = None;
    }
    let me = w.players[0].pos;
    let mut at = me.sub(V3::new(Fx::from_int(off.0), Fx::ZERO, Fx::from_int(off.1)));
    at.y = w
        .terrain()
        .ground_under(at.add(V3::new(Fx::ZERO, Fx::from_int(8), Fx::ZERO)));
    for l in w.bred.live.iter_mut() {
        *l = world::Live::EMPTY;
    }
    w.bred.live[0] = world::Live {
        x: at.x.raw(),
        y: at.y.raw(),
        z: at.z.raw(),
        ..in_a_move(kind, index, 0, 4)
    };
    s
}

#[test]
fn a_crossing_fight_says_each_pose_once_and_in_order() {
    for kind in CROSSING {
        for (index, spec) in kit_of(kind).iter().enumerate() {
            let k = spec.kind;
            let end = spec.startup + spec.active + spec.recovery;
            let mut s = on_the_turf(true, "champion", kind, index, (3, 9));
            let r = s.run(&format!("step {}", end - 1));
            let want: Vec<&str> = [(Pose::Drawn(k), false), (Pose::Loosed(k), true)]
                .iter()
                .filter(|(_, struck)| !untold(kind, k, *struck))
                .filter_map(|(p, _)| p.said(kind, Pose::Level))
                .chain(["it stands as it did before"])
                .collect();
            let said: Vec<&str> = r
                .lines()
                .filter_map(|l| l.strip_prefix("  ev "))
                .filter(|l| want.contains(l))
                .collect();
            assert_eq!(
                &said[..want.len().min(said.len())],
                want,
                "{kind} {k:?}: {r}"
            );
            for w in &want[..want.len() - 1] {
                assert_eq!(r.matches(w).count(), 1, "{kind} {k:?} {w}: {r}");
            }
            assert!(!r.contains("winding up"), "{kind} {k:?}: {r}");
            assert_eq!(
                crossing_leaks(&r),
                Vec::<String>::new(),
                "{kind} {k:?}: {r}"
            );
        }
    }
}

#[test]
fn a_crossing_fight_by_hand_gives_no_data_away() {
    for kind in CROSSING {
        let mut s = on_the_turf(true, "champion", kind, 0, (4, 0));
        let id = format!("look at b{kind}");
        let mut shown = String::new();
        for line in [
            "step 60",
            &id,
            "raw w 20",
            "raw lmb 30",
            "obs",
            &id,
            "raw lmb 30",
            "raw a+dodge 8",
            "raw rmb 40",
            "step 60 wake",
            &id,
            "raw w+lmb 60",
            "step 200",
            "obs",
            "raw a 490",
            "strip",
            "score",
        ] {
            let r = s.run(line);
            shown.push_str(&format!("{r}\n"));
        }
        assert_eq!(
            crossing_leaks(&shown),
            Vec::<String>::new(),
            "{kind}: {shown}"
        );
        assert_eq!(raw_state(&shown), Vec::<&str>::new(), "{kind}: {shown}");
    }
}

#[test]
fn a_crossing_kinds_stone_is_told_on_the_floor_beside_its_pose() {
    for kind in [22, 23] {
        let index = kit_of(kind)
            .iter()
            .position(|m| m.kind == MoveKind::Conjure)
            .unwrap();
        let mut s = on_the_turf(true, "champion", kind, index, (3, 9));
        let r = s.run("step 30");
        let marks = r
            .lines()
            .filter(|l| {
                l.starts_with("  ev ")
                    && ["the floor shivers", "a line churns", "it holds a slab"]
                        .iter()
                        .any(|w| l.contains(w))
            })
            .count();
        assert_eq!(marks, 1, "{kind}: {r}");
    }
}

#[test]
fn what_a_crossing_kind_throws_is_told_on_the_frame_it_is_first_drawn() {
    for (kind, k) in [(17, MoveKind::Spit), (23, MoveKind::SpikeSpray)] {
        let index = kit_of(kind).iter().position(|m| m.kind == k).unwrap();
        let s = on_the_turf(false, "champion", kind, index, (3, 9));
        let l = s.world().bred.live[0];
        let mut w = s.world().clone();
        let mut tracks = view::spoor::Tracks::default();
        let mut drawn = None;
        for _ in 0..60 {
            w.advance([sim::Input::looking_at(0, 32768, 0); 2]);
            tracks.record(&w);
            if tracks
                .shown(&w)
                .any(|(t, _)| t.sign == view::spoor::Sign::Flight)
            {
                drawn = Some(i32::from(w.bred.live[0].act_a));
                break;
            }
        }
        let seen = Seen::of(&l).unwrap();
        let told = (0..60).find(|f| seen.at(*f) == Pose::Loosed(k));
        assert!(
            drawn.is_some() && drawn == told,
            "{kind}: {drawn:?} {told:?}"
        );
    }
}

#[test]
fn without_the_mode_a_crossing_fight_is_told_as_it_was() {
    for kind in CROSSING {
        // The first move with a warning worth a line.
        let (index, spec) = kit_of(kind)
            .into_iter()
            .enumerate()
            .find(|(_, m)| m.damage > 0 && m.kind != MoveKind::Conjure)
            .unwrap();
        let mut s = on_the_turf(false, "champion", kind, index, (3, 5));
        let r = s.run("step 3");
        let name = format!("{:?}", spec.kind).to_lowercase();
        let want = format!(
            "windup b{kind} WINDUP {name} {}/{}f",
            spec.startup - 1,
            spec.startup
        );
        assert!(r.contains(&want), "{want}: {r}");
        for m in kit_of(kind) {
            for p in [Pose::Drawn(m.kind), Pose::Loosed(m.kind)] {
                if let Some(w) = p.said(kind, Pose::Level) {
                    assert!(!r.contains(w), "{w}: {r}");
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// When a fight is over (the armed Recruit walks, 2027-01-02: `go` was refused for
// ten seconds after killing anything that was not after the tester -- a grazer, a
// quarry walking off -- because a blow on it was kept with nobody's name, so its
// fall ended nothing)
// ---------------------------------------------------------------------------

/// The quarry two metres in front, with this much health left and not after you.
fn dazed(class: &str, health: i16) -> Session {
    let mut s = staged(true, class, MoveKind::Charge, (2, 0));
    calm(&mut s);
    let i = slot(&s);
    s.world_mut().bred.live[i].health = health;
    s
}

/// It has given you up, and only stands there.
fn calm(s: &mut Session) {
    let i = slot(s);
    let q = &mut s.world_mut().bred.live[i];
    (q.act, q.act_a, q.stun) = (0, 0, 200);
    q.brain.pursuit = sim::pursuit::Pursuit::NONE;
}

/// Strike until the quarry is down: a blow it lives through, then the last one.
fn fell_it(s: &mut Session, blows: &str) {
    let mut lived = false;
    for _ in 0..30 {
        calm(s);
        let r = s.run(&format!("look at b65; {blows}"));
        lived |= r.contains("ev dealt you hit b65");
        if r.contains("ev kill you killed b65") {
            assert!(lived, "it fell to the first blow");
            return;
        }
    }
    panic!("the quarry would not fall");
}

fn may_walk(s: &mut Session) {
    let r = s.run("do goto -62 24 1s");
    assert!(!s.in_fight() && !r.contains("screen_only"), "{r}");
}

#[test]
fn a_fight_is_over_when_what_you_fought_falls() {
    let mut s = dazed("champion", 120);
    fell_it(&mut s, "raw lmb 20");
    may_walk(&mut s);
}

#[test]
fn a_fire_pillar_left_burning_is_no_fight() {
    let mut s = dazed("elementalist", 60);
    s.run("look at b65; step 15; raw mmb 10");
    fell_it(&mut s, "step 3");
    let r = s.run("obs");
    assert!(r.contains("fire pillar still out"), "{r}");
    may_walk(&mut s);
}

#[test]
fn a_fight_is_over_when_it_is_left_forty_metres_behind() {
    let mut s = staged(true, "champion", MoveKind::Charge, (9, 0));
    s.run("step 20 wake");
    assert!(s.in_fight());
    // Turned away from it, it is still after you.
    s.run("look 0 0; raw w 20");
    assert!(s.in_fight(), "it is behind you, not gone");
    let far = s.world().harrow_witness();
    s.world_mut().players[0].pos = far;
    s.run("step 1");
    may_walk(&mut s);
}

#[test]
fn a_fight_goes_on_while_blows_pass_and_ends_ten_seconds_after() {
    let mut s = dazed("champion", 400);
    for _ in 0..12 {
        if s.run("look at b65; raw lmb 30").contains("ev dealt") {
            break;
        }
    }
    // The blow alone holds the fight.
    for left in [true, false] {
        for _ in 0..if left { 20 } else { 50 } {
            calm(&mut s);
            s.run("step 10");
        }
        calm(&mut s);
        s.run("step 1");
        assert_eq!(s.in_fight(), left);
    }
    may_walk(&mut s);
}

#[test]
fn a_bar_is_told_to_the_tenth_and_a_big_blow_leaves_its_slice() {
    let mut s = staged(true, "champion", MoveKind::Charge, (30, 0));
    let i = slot(&s);
    let full = world::health_of(FIRST_HUNT);
    let mut said = Vec::new();
    // Not one blow apart: a new creature's bar each time, as a strike leaves no slice.
    for tenth in (0..=10).rev() {
        s.world_mut().bred.live[i].health = (full * tenth / 10).max(1) as i16;
        s.run("step 60");
        let r = s.run("look at b65; step 12; obs");
        let Some(line) = r.lines().rev().find(|l| l.contains("b65 ")) else {
            continue;
        };
        let bar = line.split("its bar ").nth(1).expect(line);
        said.push(bar.split(',').next().unwrap().to_string());
    }
    for word in [
        "full",
        "about nine tenths",
        "about eight tenths",
        "about seven tenths",
        "about six tenths",
        "about half",
        "about four tenths",
        "about three tenths",
        "about a fifth",
        "about a tenth",
        "nearly empty",
    ] {
        assert!(said.iter().any(|b| b == word), "{word}: {said:?}");
    }

    // A charge taken: a third of the bar, with the slice it took.
    let mut s = staged(true, "champion", MoveKind::Charge, (6, 0));
    let r = s.run("step 130");
    let hit = r.lines().find(|l| l.contains("you are struck")).expect(&r);
    assert!(
        hit.contains("your bar drops, about ") && hit.contains(", a pale slice of about "),
        "{hit}"
    );
}

#[test]
fn a_refused_take_names_no_scenario_of_the_tool_to_a_screen_only_tester() {
    // After the class, `take` again at a hunter: "nothing to take here", which used
    // to end "-- `start underfall novice`", a scenario of this tool.
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start recruit_hunter champion");
    s.run("take");
    let said = s.run("take");
    assert!(said.contains("error "), "{said}");
    assert!(!said.contains("`start "), "{said}");
    let mut t = Session::new();
    t.run("start recruit_hunter champion");
    t.run("take");
    let said = t.run("take");
    assert!(said.contains("`start "), "{said}");
}

#[test]
fn a_mending_animals_green_part_is_told_from_where_it_began_and_goes_when_it_is_hit() {
    use sim::breed::homes::FIRST_HUNT;
    let mut s = Session::new();
    s.set_screen(true);
    s.run("start recruit_hunt recruit");
    // The herd is awake and the fighter is beyond its ranges: well past the
    // mend's own reach from the mark (`FirstMendLeft`, 60 m), 75 m off.
    let saddle = s.world().harrow_saddle();
    s.world_mut().players[0].pos = saddle;
    s.run("look 180 0");
    s.run("step 30");
    let (mx, mz) = sim::breed::homes::HARROW_HUNT_MARK;
    let o = s.world().map_origin();
    let (x, z) = (Fx::from_int(mx + 75).sub(o.x), Fx::from_int(mz).sub(o.z));
    let y = {
        let t = s.world().terrain();
        t.floor_below(t.over_the_lower(x, z))
    };
    s.world_mut().players[0].pos = sim::V3::new(x, y, z);
    s.run("step 30");
    // The animal hurt, nobody near it: it mends two a second.
    let slot = s.world().bred.slot_of(FIRST_HUNT).expect("the quarry");
    s.world_mut().bred.live[slot].health = 200;
    s.run("step 240");
    let now = i32::from(s.world().bred.live[slot].health);
    assert!(now > 200, "it mended: {now}");
    // Back within forty metres, looking at it: the bar is shown, with the green part.
    let at = sim::breed::world::stands(&s.world().bred.live[slot]);
    let mut near = at;
    near.x = near.x.add(Fx::from_int(32));
    s.world_mut().players[0].pos = near;
    s.run("look 180 0");
    s.run("step 20");
    let text = s.run("obs");
    assert!(text.contains("a green part on its bar from"), "{text}");
    assert!(text.contains("stays until it is hit again"), "{text}");
    // Hit again: the green is gone.
    s.world_mut().bred.live[slot].health -= 40;
    s.run("step 2");
    let text = s.run("obs");
    assert!(!text.contains("a green part on its bar"), "{text}");
}

//! A scripted session: start the tier-one fight, set an intent, be woken,
//! save the tape, and the tape comes back out of the hunter's judge as the
//! same final state.

use play::Session;
use sim::replay::Tape;

fn tape_path(name: &str) -> String {
    std::env::temp_dir()
        .join(format!("play-a-{name}-{}.tape", std::process::id()))
        .to_string_lossy()
        .into_owned()
}

#[test]
fn a_session_saves_a_tape_that_replays_to_the_same_end() {
    let mut s = Session::new();
    let first = s.run("start gnawers champion");
    assert!(first.contains("started gnawers"), "{first}");
    assert!(
        first.contains("gnawer"),
        "the pack is on the screen: {first}"
    );

    // An intent runs until something wakes the agent, and says which.
    let woke = s.run("do auto 30s");
    assert!(woke.contains("woke:"), "{woke}");
    assert!(
        ["hit", "windup", "new", "kill", "cap", "dead", "won", "done"]
            .iter()
            .any(|e| woke.contains(&format!("woke: {e}"))),
        "{woke}"
    );

    // Raw buttons for a stretch, and the reflex layer's own pieces.
    let swing = s.run("look at near; step 10; raw w+lmb 20");
    assert!(
        swing.contains("+20f") || swing.contains("f woke"),
        "{swing}"
    );
    let again = s.run("do attack near 5s");
    assert!(again.contains("woke:"), "{again}");

    // Play on to an end, or a minute.
    s.run("wake -windup -new -kill -hit");
    for _ in 0..8 {
        let r = s.run("do auto 20s");
        if r.contains("won") || r.contains("dead") || r.contains("over") {
            break;
        }
    }

    let path = tape_path("session");
    let said = s.run(&format!("save {path}"));
    assert!(said.contains("saved"), "{said}");
    let text = std::fs::read_to_string(&path).expect("the tape was written");
    let _ = std::fs::remove_file(&path);
    let tape = Tape::from_text(&text).expect("the tape parses");
    assert_eq!(tape.len(), s.world().frame as usize);

    // The hunter's judge, fed from the books, reaches the frame and hash the
    // session ended on.
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
    assert_eq!(judged.end.frame, s.world().frame);
    assert_eq!(judged.end.state_checksum(), s.world().state_checksum());
    assert!(judged.report.is_some(), "the creature's report is there");
}

#[test]
fn what_is_behind_the_camera_is_not_listed() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    let ahead = s.run("obs");
    assert!(ahead.contains("gnawer"), "{ahead}");
    // Turn right round: the pack is behind the camera.
    let behind = s.run("look +180; obs");
    assert!(
        !behind
            .lines()
            .any(|l| l.starts_with('c') && l.contains("gnawer")),
        "{behind}"
    );
    assert!(behind.contains("view: nothing"), "{behind}");
}

#[test]
fn a_hall_has_tasks_and_replays_too() {
    let mut s = Session::new();
    let first = s.run("start hall champion");
    assert!(first.contains("hall room 1/"), "{first}");
    let task = s.run("task");
    assert!(task.contains("[ ]"), "{task}");
    // Hit the dummy until a task is ticked, or a few seconds pass.
    let r = s.run("do attack near 6s");
    assert!(r.contains("woke:"), "{r}");
    // Walking on ticks off the jump task on the way; carry on until the
    // next room.
    for _ in 0..6 {
        let on = s.run("do next 20s");
        assert!(on.contains("woke:"), "{on}");
        if on.contains("in room 2") {
            break;
        }
    }
    assert!(
        s.run("obs").contains("hall room 2/"),
        "walked into the next room"
    );
    let tape = s.tape();
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
}

#[test]
fn help_teaches_every_command() {
    let mut s = Session::new();
    let help = s.run("help");
    for word in [
        "start",
        "list",
        "obs",
        "step",
        "raw",
        "do",
        "look",
        "wake",
        "save",
        "score",
        "kit",
        "approach",
        "attack",
        "auto",
        "circle-left",
        "retreat",
        "dodge",
        "windup",
        "task",
    ] {
        assert!(help.contains(word), "help does not teach `{word}`");
    }
    assert!(s.run("list").contains("gnawers(1)"));
    assert!(s.run("step 5").contains("no scenario"));
}

#[test]
fn a_replayed_log_is_the_same_game() {
    let script = [
        "start gnawers champion",
        "do auto 4s",
        "look +30",
        "raw w 40",
        "do attack near 3s",
    ];
    let mut a = Session::new();
    for l in script {
        a.run(l);
    }
    let mut b = Session::new();
    for l in script {
        b.run(l);
    }
    assert_eq!(a.world().state_checksum(), b.world().state_checksum());
    assert_eq!(a.tape().to_text(), b.tape().to_text());
}

fn shots_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("play-shots-{name}-{}", std::process::id()))
}

#[test]
fn every_input_is_a_hands_so_the_tape_audits_clean() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    // Taps, and a look that jumps the whole way round, then an intent, then
    // more raw: all of it through the seat's governor.
    for _ in 0..12 {
        s.run("raw lmb 1");
        s.run("raw - 1");
    }
    s.run("look +170; raw w 20; look -170; raw w+lmb 1; raw w 5");
    s.run("raw lmb 1; raw lmb 1; raw lmb 1; raw dodge 1; raw w+dodge 1");
    s.run("wake -windup -new -hit");
    s.run("do auto 3s");
    s.run("look 0 -80; raw w 10; look 180 40; raw lmb 1");
    s.run("do attack near 2s");
    s.run("raw lmb 1");
    let tape = s.tape();
    assert!(tape.len() > 200);
    let audit = hunt::hand::audit_tape(&tape, 0).expect("the start rebuilds");
    assert!(audit.clean(), "{}", audit.render());
    // And the second seat's idle hand is clean too.
    let other = hunt::hand::audit_tape(&tape, 1).expect("the start rebuilds");
    assert!(other.clean(), "{}", other.render());
}

#[test]
fn a_look_is_turned_at_a_hands_speed() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.run("raw - 2");
    let said = s.run("look +180");
    assert!(said.contains("a hand turns"), "{said}");
    let at = s.run("obs");
    assert!(at.contains("gnawer"), "the screen has not turned yet: {at}");
    s.run("step 30");
    let behind = s.run("obs");
    assert!(behind.contains("view: nothing"), "{behind}");
}

#[test]
fn replies_have_one_observation_and_a_woke_line() {
    let mut s = Session::new();
    let started = s.run("start gnawers champion");
    assert!(!started.contains("woke:"), "{started}");
    assert_eq!(started.matches("t=0 ").count(), 1, "{started}");

    let chain = s.run("step 10; raw w 10; raw - 5");
    assert_eq!(chain.matches("\nt=").count(), 1, "one observation: {chain}");
    let last = chain.lines().last().unwrap();
    assert!(last.starts_with("woke: time t=25 ran=5f"), "{chain}");
    assert!(chain.matches("woke:").count() == 1, "{chain}");

    let obs = s.run("obs");
    assert!(obs.starts_with("t=25 "), "{obs}");
    assert!(!obs.contains("woke:"), "{obs}");
    // `obs` inside a chain: still just the one at the end.
    let both = s.run("step 3; obs");
    assert_eq!(both.matches("\nt=").count(), 1, "{both}");
}

#[test]
fn errors_are_one_shaped_line() {
    let mut s = Session::new();
    for (line, code) in [
        ("step 5", "no_scenario"),
        ("obs", "no_scenario"),
        ("eye", "no_scenario"),
        ("frobnicate", "unknown_command"),
        ("start hunt 77 proving_ground", "no_species"),
        ("start hunt 200 proving_ground", "no_species"),
        ("start hunt ridgeback nowhere", "no_arena"),
        ("start hunt ridgeback commons nobody", "no_class"),
        ("start nothing", "no_scenario"),
    ] {
        let said = s.run(line);
        assert!(
            said.starts_with(&format!("error {code}: ")) && said.contains(" -- "),
            "{line}: {said}"
        );
    }
    s.run("start gnawers champion");
    for (line, code) in [
        ("raw nokey 5", "bad_key"),
        ("do dance", "no_intent"),
        ("do approach c99 2s", "none"),
        ("wake +nothing", "no_event"),
        ("eye 4x4", "usage"),
        ("watch", "usage"),
    ] {
        let said = s.run(line);
        if code == "none" {
            continue;
        }
        assert!(
            said.starts_with(&format!("error {code}: ")) && said.contains(" -- "),
            "{line}: {said}"
        );
    }
}

#[test]
fn any_species_in_any_arena() {
    let mut s = Session::new();
    let said = s.run("start hunt 0 commons reaver");
    assert!(
        said.contains("started hunt ridgeback commons Shadow Reaver"),
        "{said}"
    );
    assert_eq!(
        s.world().arena,
        sim::arena::named("commons").unwrap().id,
        "the arena is the one named"
    );
    // A species with no hunter plan still starts; `auto` says so.
    let said = s.run("start hunt 12 proving_ground");
    assert!(said.contains("started hunt sentinel"), "{said}");
    let auto = s.run("do auto 1s");
    assert!(auto.starts_with("error no_plan: "), "{auto}");
    // The short form still works, and a tape of the long one replays.
    assert!(s.run("start gnawers champion").contains("started gnawers"));
    s.run("start hunt hornback mire");
    s.run("do auto 3s");
    let tape = s.tape();
    let judged = hunt::replay::judge(&tape).expect("the start rebuilds");
    assert_eq!(
        judged.matched,
        Some(true),
        "{}",
        judged.render(&tape, false)
    );
}

#[test]
fn the_eye_draws_what_was_sent() {
    let dir = shots_dir("eye");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::new();
    s.set_shots(&dir);
    s.run("start gnawers champion");
    let one = s.run("eye");
    let path = one.strip_prefix("eye: ").expect(&one).trim().to_string();
    assert!(std::path::Path::new(&path).is_absolute(), "{path}");
    assert!(path.ends_with("eye-0001.png"), "{path}");
    let png = std::fs::read(&path).expect("the picture is there");
    assert_eq!(&png[1..4], b"PNG");
    let two = s.run("eye 160x90");
    assert!(two.contains("eye-0002.png"), "{two}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn watch_idles_takes_pictures_and_logs_what_creatures_did() {
    let dir = shots_dir("watch");
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::new();
    s.set_shots(&dir);
    s.run("start gnawers champion");
    s.run("wake -windup -new -hit");
    let said = s.run("watch 6s every 2s");
    let eyes = said.lines().filter(|l| l.contains("eye: ")).count();
    assert_eq!(eyes, 3, "{said}");
    assert!(said.contains(" gnawer "), "the log names creatures: {said}");
    assert!(said.lines().last().unwrap().starts_with("woke: "), "{said}");
    assert_eq!(said.matches("\nt=").count(), 1, "{said}");
    // The fighter only stood there: no key was ever pressed.
    assert!(s.tape().frames.iter().all(|f| f[0].bits == 0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_is_behind_is_not_named_by_any_reply_line() {
    let mut s = Session::new();
    s.run("start ridgeback champion");
    s.run("raw - 2");
    s.run("look +180");
    s.run("step 30");
    s.run("wake -new");
    let mut blind = 0;
    for _ in 0..12 {
        let r = s.run("step 3s wake");
        if !r.contains("view: nothing") {
            continue;
        }
        blind += 1;
        for l in r.lines() {
            assert!(
                !l.to_lowercase().contains("ridgeback") && !l.contains("m0"),
                "a creature behind the camera is named: {l}\n{r}"
            );
        }
        if r.contains("woke: dead") {
            break;
        }
    }
    assert!(blind > 0, "the creature was never behind");
    // And nothing can be aimed at that was not seen.
    let mut t = Session::new();
    t.run("start ridgeback champion");
    t.run("raw - 2");
    t.run("look +180");
    t.run("step 40");
    let said = t.run("look at near");
    assert!(said.starts_with("error no_target: "), "{said}");
    let said = t.run("do approach near 2s");
    assert!(said.starts_with("error no_target: "), "{said}");
}

#[test]
fn long_times_odd_words_and_bad_numbers_are_refused() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    for (line, code) in [
        ("step 700s", "usage"),
        ("raw w 36001", "usage"),
        ("wake windup=nan", "usage"),
        ("wake windup=-3", "usage"),
        ("do auto zz", "usage"),
        ("do auto 9999s", "usage"),
    ] {
        let said = s.run(line);
        assert!(
            said.starts_with(&format!("error {code}: ")),
            "{line}: {said}"
        );
    }
    assert!(s.run("step 700s").contains("too long"));
}

/// The distance the tool reports is the distance between the bodies, however
/// far: `V3::flat_len` saturates at 181 m, and the Underfall's herd is more
/// than that off the Lip, so the herd once read 181 m whatever the fighter did.
/// Whether the herd is in view from the spawn is the layout's business, so this
/// walks toward it (by `do goto`, to where the world says it is) and, from the
/// first frame it is listed, holds the report to the truth and to falling.
#[test]
fn the_underfall_herd_gets_nearer_once_it_is_seen() {
    let mut s = Session::new();
    let first = s.run("start underfall");
    assert!(first.contains("started place underfall"), "{first}");

    // An animal's flat distance from the fighter and where it is in the map's
    // metres, by the id the listing names: bodies and the Meadow's records
    // alike (`Session::animals`), which is where the herd lives past the tier line.
    let at = |s: &Session, id: usize| -> (f32, (f32, f32)) {
        let w = s.world();
        let o = w.map_origin();
        let me = w.players[0].pos;
        let f = |x: sim::fixed::Fx| x.to_f32_for_render();
        let (_, p) = s
            .animals()
            .into_iter()
            .find(|(i, _)| *i == id)
            .expect("a listed animal exists");
        let d = f64::from(p.0 - (f(me.x) + f(o.x))).hypot(f64::from(p.1 - (f(me.z) + f(o.z))));
        (d as f32, p)
    };
    let nearest = |s: &Session| -> usize {
        s.animals()
            .into_iter()
            .map(|(i, _)| i)
            .min_by(|&a, &b| at(s, a).0.total_cmp(&at(s, b).0))
            .expect("the start has a herd")
    };
    let reported = |s: &mut Session| -> Option<(usize, f32)> {
        let out = s.run("obs");
        let line = out.lines().find(|l| l.starts_with("c"))?;
        let mut cols = line.split_whitespace();
        let id = cols.next()?.trim_start_matches('c').parse().ok()?;
        let d = cols.nth(1).expect("distance column");
        Some((id, d.trim_start_matches('d').parse().expect("a number")))
    };

    let mut first: Option<f32> = None;
    let mut last: Option<(usize, f32)> = None;
    let mut listed = 0;
    let mut chase = nearest(&s);
    let mut goal: Option<(f32, f32)> = None;
    for _ in 0..90 {
        // The place's hunter takes an animal early; follow the nearest left.
        if !s.animals().iter().any(|(i, _)| *i == chase) {
            chase = nearest(&s);
            goal = None;
        }
        // A goal that holds still while the animal hardly moves, so the way
        // `goto` rehearsed is walked on; a bolting herd drags it after it.
        let here = at(&s, chase).1;
        if goal.is_none_or(|g| (g.0 - here.0).hypot(g.1 - here.1) > 15.0) {
            goal = Some(here);
        }
        let said = s.run(&format!(
            "do goto {} {} 4s",
            goal.unwrap().0,
            goal.unwrap().1
        ));
        assert!(!said.contains("woke: dead"), "{said}");
        let Some((id, d)) = reported(&mut s) else {
            // Behind a ledge again, as a fold in the way can put it.
            continue;
        };
        let truth = at(&s, id).0;
        assert!((d - truth).abs() < 0.5, "c{id}: reported {d}, true {truth}");
        chase = id;
        first.get_or_insert(d);
        last = Some((id, d));
        listed += 1;
        if d < 40.0 {
            break;
        }
    }
    let (_, end) = last.expect("the herd was never listed on the way to it");
    assert!(
        listed >= 2 && end < 40.0,
        "listed {listed} times, ended {end} m off"
    );
}

/// `--sight scene`: the first reply says what fills the view, in neutral
/// words, within a frame's reach, and never mentions a lure.
#[test]
fn scene_words_describe_the_view_without_names() {
    let mut s = play::Session::new();
    s.set_scene_words(true);
    let r = s.run("start underfall champion");
    assert!(r.contains("view fills with:"), "{r}");
    assert!(r.contains("tall"), "a tall structure: {r}");
    assert!(r.contains("moving"), "moving water: {r}");
    assert!(r.contains("ground"), "{r}");
    let o = s.run("obs");
    assert!(o.contains("view fills with:"), "{o}");
    for t in [&r, &o] {
        let l = t.to_lowercase();
        for banned in ["lure", "stem", "plunge", "fall", "column", "brackenmaw"] {
            let in_scene = l.split("view fills with:").nth(1).unwrap_or("");
            let in_scene = in_scene.split("\nt=").next().unwrap_or("");
            assert!(!in_scene.contains(banned), "{banned} in {in_scene}");
        }
    }
    assert!(s.scene_ms < 250.0, "{} ms", s.scene_ms);
    eprintln!("scene cost {:.1} ms\n{o}", s.scene_ms);
}

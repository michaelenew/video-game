//! What a creature does to another body, as the screen shows it: the
//! Underfall's first take (the Brackenmaw stalks, rushes, kills, and the herd
//! bolts), told to a player who is walking, and not told to one who cannot see.

use std::sync::OnceLock;

use play::Session;
use sim::V3;

/// The cases the take is told for: each is walked on its own (see `taken`).
const CASES: [(&str, u32); 6] = [
    ("dualmage", 300),
    ("dualmage", 400),
    ("elementalist", 300),
    ("elementalist", 400),
    ("champion", 300),
    ("champion", 400),
];

fn herd_at(s: &Session) -> (f32, f32) {
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    let (mx, mz) = (
        me.x.to_f32_for_render() + o.x.to_f32_for_render(),
        me.z.to_f32_for_render() + o.z.to_f32_for_render(),
    );
    s.animals()
        .into_iter()
        .map(|(_, p)| p)
        .min_by(|a, b| {
            (a.0 - mx)
                .hypot(a.1 - mz)
                .total_cmp(&(b.0 - mx).hypot(b.1 - mz))
        })
        .expect("the start has a herd")
}

/// A body that fell this frame, if any lies where the take left it.
fn fallen(s: &Session) -> Option<V3> {
    let w = s.world();
    let sp = w.critters.sp();
    w.critters
        .iter()
        .find(|c| c.present() && !c.alive() && c.timer > 0)
        .map(|c| c.body(sp).middle())
}

#[test]
fn a_kill_in_view_is_told_in_a_long_walk_and_listed_in_the_reply() {
    // A fighter walks down to the shore (inside the witness's seventy metres)
    // as far as f400, turns to the Brackenmaw and waits: the take waits on that look, and the
    // whole of it is on screen.
    let mut s = watching_from("dualmage", 400);
    let mut told = Vec::new();
    while s.world().frame < 1500 {
        let r = s.run("do wait 20s");
        for l in r.lines().filter(|l| l.contains("  ev f")) {
            told.push((s.world().frame, l.trim().to_string(), r.clone()));
        }
        if r.contains("woke: over") {
            break;
        }
    }
    let text: Vec<&str> = told.iter().map(|t| t.1.as_str()).collect();
    assert!(
        text.iter().any(|l| l.contains("lunges at")),
        "the rush is told (the hunter is on the screen as it begins): {text:?}"
    );
    let kill = told
        .iter()
        .find(|t| t.1.contains("goes down under the brackenmaw"))
        .unwrap_or_else(|| panic!("the kill is told: {text:?}"));
    assert!(
        kill.1
            .starts_with(&format!("ev f{} ", taken("dualmage", 400).kill.0)),
        "it carries the frame the world's kill happened on: {kill:?}"
    );
    assert!(
        text.iter().any(|l| l.contains("the herd bolts")),
        "the herd bolting is told: {text:?}"
    );
}

/// A fighter some way down the route, then turned to the Brackenmaw and held
/// there: wherever the way has taken it, the take is on its screen. (Where the
/// route is at the kill's frame is the ground's business, not this tool's: the
/// property is about what is in view, so it is put in view.)
fn watching_from(class: &str, until: u32) -> Session {
    let mut s = Session::new();
    s.run(&format!("start underfall {class}"));
    let shore = herd_at(&s);
    s.run("wake -seen -new");
    while s.world().frame < until {
        let left = (until - s.world().frame) as f32 / 60.0;
        let r = s.run(&format!("do goto {} {} {left}s", shore.0, shore.1));
        if r.contains("woke: arrived") || r.contains("woke: stuck") || r.contains("woke: dead") {
            break;
        }
    }
    let r = s.run("look at m0; step 20");
    assert!(
        !r.contains("error"),
        "{class}: the Brackenmaw is in sight: {r}"
    );
    s
}

/// What the take did on one fighter's screen, read from the world frame by
/// frame (the simulation's own `aim::in_view`) beside what the reply said.
#[derive(Clone, Copy, Debug)]
struct Take {
    /// The frame the rush began, whether the hunter was on the screen then,
    /// and whether that frame's reply named the lunge.
    rush: (u32, bool, bool),
    /// The same for the kill: the frame the young fell.
    kill: (u32, bool, bool),
}

/// The take of each of [`CASES`], walked once per test run: the tests that
/// look at the same case read the same result. It is a value, not a session --
/// a session holds a scripted hunter, which is not cloneable -- so this is
/// exact because the walk is deterministic and every test starts it afresh.
static TAKES: [OnceLock<Take>; 6] = [const { OnceLock::new() }; 6];

fn taken(class: &str, until: u32) -> Take {
    let i = CASES
        .iter()
        .position(|&c| c == (class, until))
        .expect("a case the table names");
    *TAKES[i].get_or_init(|| the_take(class, until))
}

/// Walk a fighter to the shore, turn it to the Brackenmaw and step a frame at
/// a time until a body has fallen (the witnessed take is over by about f600;
/// a fighter who cannot see it waits out the cap, about ninety seconds).
fn the_take(class: &str, until: u32) -> Take {
    let mut s = watching_from(class, until);
    let (mut rush, mut kill) = (None, None);
    let mut was_rushing = false;
    while s.world().frame < 7000 {
        let r = s.run("step 1");
        let w = s.world();
        let hunter = w.monsters.iter().flatten().next().expect("the hunter");
        let rushing = sim::species::brackenmaw::looks(hunter) == Some("rushing");
        if rushing && !was_rushing {
            let point = hunter.nearest_to(sim::aim::origin(w.players[0].pos));
            rush = Some((w.frame, s.sees(point), r.contains("lunges at")));
        }
        was_rushing = rushing;
        if let Some(body) = fallen(&s) {
            let w = s.world();
            let sp = w.critters.sp();
            let middle = w
                .critters
                .iter()
                .find(|c| c.present() && !c.alive() && c.timer > 0)
                .map_or(body, |c| c.body(sp).middle());
            kill = Some((w.frame, s.sees(middle), r.contains("goes down under")));
            break;
        }
    }
    Take {
        rush: rush.unwrap_or_else(|| panic!("{class}: it never rushed")),
        kill: kill.unwrap_or_else(|| panic!("{class}: nobody was killed by f7000")),
    }
}

/// One long walk's reply, every line: the same fighter held on the take
/// through one long `do wait`, which lists what was seen on the way.
fn one_long_walk(class: &str, from: u32, until: u32) -> String {
    let mut s = watching_from(class, from);
    let mut all = String::new();
    while s.world().frame < until {
        all.push_str(&s.run("do wait m0 15s"));
        all.push('\n');
    }
    all
}

#[test]
fn a_kill_is_named_when_it_was_in_view_and_a_long_walk_lists_it() {
    // Each case is its own fighter in its own session, so the six run on six
    // threads (they share nothing: the walk is deterministic and a thread
    // starts with no state of its own). Their results are checked below in
    // the order the cases are written, with the same assertions as before.
    let runs: Vec<(Take, String)> = std::thread::scope(|sc| {
        let handles: Vec<_> = CASES
            .iter()
            .map(|&(class, until)| {
                sc.spawn(move || {
                    let take = taken(class, until);
                    let long = one_long_walk(class, until, take.kill.0 + 20);
                    (take, long)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let (mut rushes_seen, mut kills_seen) = (0, 0);
    for (&(class, until), (take, long)) in CASES.iter().zip(runs) {
        let ((rf, rush_on, rush_said), (kf, kill_on, kill_said)) = (take.rush, take.kill);
        eprintln!("{class} {until}: rush {:?} kill {:?}", take.rush, take.kill);
        assert_eq!(
            rush_on, rush_said,
            "{class}: the lunge (f{rf}) on the screen: {rush_on}, the reply said it: {rush_said}"
        );
        assert_eq!(
            kill_on, kill_said,
            "{class}: the kill (f{kf}) on the screen: {kill_on}, the reply said it: {kill_said}"
        );
        // A whole run in one reply lists what was in view, and only that.
        assert_eq!(
            long.contains("lunges at"),
            rush_on,
            "{class}: one long reply lists the lunge if it was in view:\n{long}"
        );
        assert_eq!(
            long.contains("goes down under the brackenmaw"),
            kill_on,
            "{class}: one long reply lists the kill if it was in view, and not if it was not:\n{long}"
        );
        if kill_on {
            // The run was not woken by it (the wake is off), and still says when.
            let line = long
                .lines()
                .find(|l| l.contains("goes down under"))
                .unwrap();
            assert!(
                line.trim().starts_with(&format!("ev f{kf} ")),
                "{class}: the kill landed on f{kf}: {line}"
            );
        }
        if rush_on {
            let line = long.lines().find(|l| l.contains("lunges at")).unwrap();
            assert!(
                line.trim().starts_with(&format!("ev f{rf} ")),
                "{class}: the rush began on f{rf}: {line}"
            );
        }
        rushes_seen += rush_on as u32;
        kills_seen += kill_on as u32;
    }
    assert!(
        rushes_seen > 0 && kills_seen > 0,
        "a fighter turned to the take has its rush and its kill in view"
    );
}

#[test]
fn a_kill_off_the_screen_is_not_named() {
    let mut s = Session::new();
    s.run("start underfall dualmage");
    // Turn away from the shore and stay: the herd is behind the camera, and
    // a hundred metres off, so nobody witnesses the stalk and the rush waits
    // out its cap (about ninety seconds) before it goes.
    s.run("look 270 0; step 40");
    let mut all = String::new();
    while fallen(&s).is_none() && s.world().frame < 9000 {
        all.push_str(&s.run("step 100"));
    }
    assert!(
        fallen(&s).is_some(),
        "the unwatched take went on to its kill behind the player's back (f{})",
        s.world().frame
    );
    for words in ["lunges", "goes down under", "the herd bolts"] {
        assert!(
            !all.contains(words),
            "{words} was not on the screen:\n{all}"
        );
    }
}

#[test]
fn a_stalk_is_said_from_the_body_not_the_brains_state() {
    let mut s = Session::new();
    s.run("start underfall dualmage");
    s.run("look at m0; step 120");
    let creeping = s.run("obs");
    assert!(
        creeping.contains("creeping at the herd, head carried at the ground"),
        "{creeping}"
    );
    s.run("step 180");
    let still = s.run("obs");
    assert!(
        still.contains("head down on the ground, standing still, facing the herd"),
        "{still}"
    );
    assert!(
        !still.contains("frozen flat") && !still.contains("stalking"),
        "{still}"
    );
}

/// The ground on the screen is read back from a picture; an unchanged view is not drawn
/// again within the second. A turn is drawn at once, and standing still teaches nothing new.
#[test]
fn a_turn_is_remembered_at_once_and_a_still_view_is_not_read_twice() {
    let mut s = Session::new();
    s.run("start underfall novice");
    s.run("look 0 0; step 60");
    s.run("step 1");
    let before = s.seen_cells();
    for _ in 0..10 {
        s.run("step 1");
    }
    assert_eq!(s.seen_cells(), before, "the same view, ten frames on");
    s.run("look 180 0; step 60");
    assert!(
        s.seen_cells() > before,
        "the ground behind is known as soon as it is looked at"
    );
}

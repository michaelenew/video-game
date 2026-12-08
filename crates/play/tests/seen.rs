//! What a creature does to another body, as the screen shows it: the
//! Underfall's first take (the Brackenmaw stalks, rushes, kills, and the herd
//! bolts), told to a player who is walking, and not told to one who cannot see.

use play::Session;
use sim::V3;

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
    let mut s = Session::new();
    s.run("start underfall dualmage");
    // The player looks at the Brackenmaw and waits: the whole take is on screen.
    s.run("look at m0; step 30; wake -new");
    let mut told = Vec::new();
    while s.world().frame < 900 {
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
        "the rush is told: {text:?}"
    );
    let kill = told
        .iter()
        .find(|t| t.1.contains("goes down under the brackenmaw"))
        .unwrap_or_else(|| panic!("the kill is told: {text:?}"));
    assert!(
        kill.1.starts_with(&format!("ev f{}", kill.0)),
        "it carries the frame it happened on: {kill:?}"
    );
    assert!(
        text.iter().any(|l| l.contains("the herd bolts")),
        "the herd bolting is told: {text:?}"
    );
}

/// The Brackenmaw's body: where a watcher would look for it.
fn killer_at(s: &Session) -> Option<V3> {
    s.world().monsters.iter().flatten().next().map(|m| {
        m.pos
            .add(V3::new(sim::Fx::ZERO, sim::Fx::ONE, sim::Fx::ZERO))
    })
}

/// A fighter some way down the route, then turned to the Brackenmaw and held
/// there: wherever the way has taken it, the take is on its screen. (Where the
/// route is at the kill's frame is the ground's business, not this tool's: the
/// property is about what is in view, so it is put in view.)
fn watching_from_the_way(class: &str) -> Session {
    let mut s = Session::new();
    s.run(&format!("start underfall {class}"));
    let shore = herd_at(&s);
    s.run("wake -seen -new");
    while s.world().frame < 300 {
        let left = (300 - s.world().frame) as f32 / 60.0;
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

/// The frame the kill lands: was it on the screen (the simulation's own
/// `aim::in_view`), and did that frame's reply say so?
fn the_kill_frame(class: &str) -> (bool, bool) {
    let mut s = watching_from_the_way(class);
    while s.world().frame < 700 {
        let r = s.run("step 1");
        if fallen(&s).is_some() {
            let on_screen =
                fallen(&s).is_some_and(|p| s.sees(p)) || killer_at(&s).is_some_and(|p| s.sees(p));
            return (on_screen, r.contains("goes down under"));
        }
    }
    panic!("{class}: nobody was killed by f700");
}

/// One long walk's reply, every line: the same fighter held on the take
/// through one long `do wait`, which lists what was seen on the way.
fn one_long_walk(class: &str) -> String {
    let mut s = watching_from_the_way(class);
    let mut all = String::new();
    while s.world().frame < 900 {
        all.push_str(&s.run("do wait m0 15s"));
        all.push('\n');
    }
    all
}

#[test]
fn a_kill_is_named_when_it_was_in_view_and_a_long_walk_lists_it() {
    let mut in_view = 0;
    for class in ["dualmage", "elementalist", "champion"] {
        let (on_screen, said) = the_kill_frame(class);
        assert_eq!(
            on_screen, said,
            "{class}: the screen showed it: {on_screen}, the reply said it: {said}"
        );
        let long = one_long_walk(class);
        assert_eq!(
            long.contains("goes down under the brackenmaw"),
            on_screen,
            "{class}: one long reply lists the kill if it was in view, and not if it was not:\n{long}"
        );
        if on_screen {
            in_view += 1;
            // The run was not woken by it (the wake is off), and still says when.
            let line = long
                .lines()
                .find(|l| l.contains("goes down under"))
                .unwrap();
            assert!(line.trim().starts_with("ev f614 "), "{line}");
        }
    }
    assert!(
        in_view > 0,
        "a fighter turned to the take has the kill in view"
    );
}

#[test]
fn a_kill_off_the_screen_is_not_named() {
    let mut s = Session::new();
    s.run("start underfall dualmage");
    // Turn away from the shore and stay: the herd is behind the camera.
    s.run("look 270 0; step 40");
    let mut all = String::new();
    while s.world().frame < 900 {
        all.push_str(&s.run("step 100"));
    }
    assert!(
        fallen(&s).is_some(),
        "the take happened behind the player's back"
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

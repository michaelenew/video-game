//! `--sight round`: the opening reply and `look round` say what dominates
//! each of eight bearings, in neutral words, and never a lure.

use play::Session;

fn bearing_lines(r: &str) -> Vec<&str> {
    let names = [
        "ahead:",
        "ahead-right:",
        "right:",
        "behind-right:",
        "behind:",
        "behind-left:",
        "left:",
        "ahead-left:",
    ];
    r.lines()
        .filter(|l| names.iter().any(|n| l.trim_start().starts_with(n)))
        .collect()
}

fn session() -> Session {
    let mut s = Session::new();
    s.set_sight_round(true);
    s
}

#[test]
fn the_start_reply_has_eight_bearings_with_something_tall_and_water() {
    let mut s = session();
    let r = s.run("start underfall champion");
    let lines = bearing_lines(&r);
    assert_eq!(lines.len(), 8, "{r}");
    // Something more than 50 m over the eye, and water.
    let tall = lines.iter().any(|l| {
        l.split("~")
            .skip(1)
            .filter_map(|t| t.split(' ').next()?.parse::<f32>().ok())
            .any(|h| h > 50.0)
    });
    assert!(tall, "{r}");
    assert!(lines.iter().any(|l| l.contains("water")), "{r}");
    assert!(!r.to_lowercase().contains("lure"), "{r}");
}

#[test]
fn look_round_takes_the_time_the_turn_takes_and_is_neutral() {
    let mut s = session();
    s.run("start underfall champion");
    let before = s.world().frame;
    let r = s.run("look round");
    let took = s.world().frame - before;
    assert!((8..=480).contains(&took), "{took}f: {r}");
    assert_eq!(bearing_lines(&r).len(), 8, "{r}");
    assert!(!r.to_lowercase().contains("lure"), "{r}");
    assert!(s.take_side().iter().all(|l| !l.is_empty()));
}

#[test]
fn without_the_flag_only_the_opening_is_plain() {
    let mut s = Session::new();
    let r = s.run("start underfall champion");
    assert!(bearing_lines(&r).is_empty(), "{r}");
    assert!(!r.contains("heights over your eye"), "{r}");
    // `look round` itself is there in every mode; only the opening differs.
    let r = s.run("look round");
    assert!(r.contains("round (bearings"), "{r}");
}

/// What `look round` turned through is ground that has been on the screen: of the places round
/// one, some are refused as unseen before it, and none after.
#[test]
fn a_look_round_is_remembered_all_the_way_round() {
    let unseen = |first: &str| -> usize {
        (0..8)
            .filter(|k| {
                let mut s = Session::new();
                s.run("start underfall champion; wake -new -seen");
                s.world_mut().bred.on = false;
                s.stand_at(-96.4, 1.0, 214.4);
                s.run("step 2");
                s.run(first);
                let a = std::f32::consts::FRAC_PI_4 * *k as f32;
                let (x, z) = (-96.4 + 60.0 * a.cos(), 214.4 + 60.0 * a.sin());
                let r = s.run(&format!("go {x:.1} {z:.1} 1s"));
                r.contains("unseen") || r.contains("has not been on your screen")
            })
            .count()
    };
    let (before, after) = (unseen("step 1"), unseen("look round"));
    assert!(
        before >= 1,
        "the place chosen shows all of it without a look round"
    );
    assert_eq!(after, 0, "of 8, still unseen after a look round");
}

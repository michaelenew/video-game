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

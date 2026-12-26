//! **On the way**: what a long walk passed is told at the end of it, only what
//! was on the screen, and the walk is the same walk either way.

use play::Session;

fn start(line: &str) -> Session {
    let mut s = Session::new();
    s.run(line);
    // A newcomer is told at the end, not stopped for.
    s.run("wake new=off");
    s
}

/// The passage of a reply: the lines under `on the way:`.
fn passage(reply: &str) -> Vec<&str> {
    reply
        .lines()
        .skip_while(|l| *l != "  on the way:")
        .skip(1)
        .take_while(|l| l.starts_with("    "))
        .map(str::trim)
        .collect()
}

#[test]
fn the_walk_is_the_same_walk_with_and_without_it() {
    let run = |on: bool| {
        let mut s = start("start shelf champion");
        s.set_passing(on);
        let r = s.run("go -120 560 20s");
        (s.world().checksum(), s.world().frame, r)
    };
    let (with, frames_with, said) = run(true);
    let (without, frames_without, quiet) = run(false);
    assert_eq!((with, frames_with), (without, frames_without), "{said}");
    assert!(!passage(&said).is_empty(), "{said}");
    assert!(passage(&quiet).is_empty(), "{quiet}");
}

#[test]
fn a_short_walk_has_no_passage() {
    let mut s = start("start shelf champion");
    let r = s.run("go -120 560 4s");
    assert!(passage(&r).is_empty(), "{r}");
}

#[test]
fn its_pictures_are_on_the_strip() {
    let mut s = start("start shelf champion");
    // Cut before it arrives (16 s), so that the walk is still in hand.
    let r = s.run("go -120 560 15s");
    let lines = passage(&r);
    let pictures = lines
        .iter()
        .find_map(|l| l.strip_prefix("pictures: "))
        .unwrap_or_else(|| panic!("no pictures: {r}"));
    let n: u32 = pictures
        .split("shot ")
        .nth(1)
        .and_then(|t| t.split(',').next())
        .and_then(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("{pictures}"));
    let shown = s.run(&format!("shot {n}"));
    assert!(shown.contains("passed on the way"), "{shown}");
    let forked = s.run(&format!("fork {n}"));
    assert!(forked.contains("`go on` carries on"), "{forked}");
}

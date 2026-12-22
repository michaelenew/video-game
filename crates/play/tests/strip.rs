//! The review strip (`strip.rs`): a picture for every reply that ends game
//! time, notes on them, forks that restore the game as it was at a picture
//! (its World, and the ground the bot had been shown), and the bound.

use play::Session;
use sim::World;

fn started() -> Session {
    let mut s = Session::new();
    let r = s.run("start underfall champion");
    assert!(r.contains("started"), "{r}");
    s
}

/// The grid of map points the probe asks about: the ground round the fighter.
fn probe(s: &Session) -> Vec<(f32, f32)> {
    let me = s.world().players[0].pos;
    let o = s.world().map_origin();
    let (mx, mz) = (
        me.x.to_f32_for_render() + o.x.to_f32_for_render(),
        me.z.to_f32_for_render() + o.z.to_f32_for_render(),
    );
    let mut out = Vec::new();
    for i in -25..=25 {
        for j in -25..=25 {
            out.push((mx + i as f32 * 6.0, mz + j as f32 * 6.0));
        }
    }
    out
}

fn seen_now(s: &Session) -> Vec<(f32, f32)> {
    probe(s)
        .into_iter()
        .filter(|&(x, z)| s.has_seen_ground(x, z))
        .collect()
}

#[test]
fn a_strip_grows_once_per_reply_that_ends_time() {
    let mut s = started();
    assert!(s.run("strip").contains("(0 pictures kept)"));
    s.run("step 2s");
    s.run("step 1s");
    // A refusal costs no time, so it keeps no picture.
    let _ = s.run("go nowhere-at-all");
    let strip = s.run("strip");
    assert!(strip.contains("(2 pictures kept)"), "{strip}");
    assert_eq!(
        strip.lines().filter(|l| l.contains("time")).count(),
        2,
        "{strip}"
    );
}

#[test]
fn the_reply_that_ends_time_names_its_run_and_picture() {
    let mut s = started();
    let r = s.run("step 2s");
    let woke = r
        .lines()
        .find(|l| l.starts_with("woke:"))
        .expect("a woke line");
    assert!(woke.contains("run=r1 pic=1"), "{woke}");
}

#[test]
fn a_note_is_shown_on_its_picture() {
    let mut s = started();
    s.run("step 2s");
    let r = s.run("note 1 the herd came too soon");
    assert!(r.contains("noted r1:1"), "{r}");
    let strip = s.run("strip");
    assert!(strip.contains("note: the herd came too soon"), "{strip}");
    let e = s.run("note 9 nothing here");
    assert!(e.starts_with("error no_picture"), "{e}");
}

#[test]
fn a_fork_is_the_world_as_it_was_at_its_picture() {
    let mut s = started();
    s.run("step 2s");
    let at1: World = s.world().clone();
    s.run("step 3s");
    let at2: World = s.world().clone();
    assert_ne!(at1, at2);

    let r = s.run("fork 1");
    assert!(r.contains("run r1.1 from r1:1"), "{r}");
    assert_eq!(*s.world(), at1, "the fork is the stored World");
    assert_eq!(s.world().state_checksum(), at1.state_checksum());

    // The original run is still reachable, from its own picture.
    let back = s.run("fork r1:2");
    assert!(back.contains("from r1:2"), "{back}");
    assert_eq!(*s.world(), at2, "r1:2 is the stored World of picture 2");
}

#[test]
fn a_fork_of_a_fork_is_numbered_under_it_and_runs_lists_them() {
    let mut s = started();
    s.run("step 2s");
    s.run("step 2s");
    // r1.1 is made by a fork that plays on, so it has a picture of its own.
    assert!(s.run("fork 1 then step 1s").contains("run r1.1 "));
    assert!(s.run("fork r1:1").contains("run r1.2 "));
    assert!(s.run("fork r1.1:1").contains("run r1.1.1 "));
    let runs = s.run("runs");
    assert!(runs.contains("r1.1  from r1:1"), "{runs}");
    assert!(runs.contains("r1.1.1  from r1.1:1"), "{runs}");
}

#[test]
fn a_fork_has_the_ground_its_picture_had_and_no_more() {
    let mut s = started();
    s.run("step 2s");
    let then = seen_now(&s);
    // Turn and walk on, so the screen shows ground that was not there at picture 1.
    s.run("look +90");
    s.run("step 4s");
    let now = seen_now(&s);
    let later = now
        .iter()
        .copied()
        .find(|p| !then.contains(p))
        .expect("the walk showed ground the first picture did not");
    assert!(s.has_seen_ground(later.0, later.1));

    s.run("fork 1");
    assert!(
        !s.has_seen_ground(later.0, later.1),
        "ground first seen after picture 1 is not known in the fork"
    );
    assert_eq!(
        seen_now(&s),
        then,
        "the fork knows exactly the ground of picture 1"
    );
}

#[test]
fn the_strip_is_bounded_and_old_pictures_say_so() {
    let mut s = started();
    for _ in 0..(play::STRIP_KEEP + 5) {
        s.run("step 1");
    }
    let strip = s.run("strip");
    assert!(
        strip.contains(&format!("({} pictures kept)", play::STRIP_KEEP)),
        "{strip}"
    );
    let gone = s.run("shot 1");
    assert!(gone.starts_with("error no_picture"), "{gone}");
    let kept = s.run("fork 6");
    assert!(kept.contains("fork: run r1.1 from r1:6"), "{kept}");
}

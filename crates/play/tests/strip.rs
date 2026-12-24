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

/// A walk toward the waterfall that a wake or its own time cut short, so it is in hand, and
/// the picture it ended on.
fn cut_short() -> (Session, String) {
    let mut s = started();
    s.run("look round");
    s.run("look 90 -30");
    s.run("step 30");
    s.run("obs");
    let r = s.run("go waterfall 3s");
    assert!(
        (r.contains("woke: new ") || r.contains("woke: time ")) && !r.contains("ran=0f"),
        "cut short: {r}"
    );
    let pic = pic_of(&r);
    (s, pic)
}

fn pic_of(reply: &str) -> String {
    let at = reply
        .rfind("pic=")
        .unwrap_or_else(|| panic!("no picture: {reply}"));
    reply[at + 4..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect()
}

#[test]
fn a_fork_says_what_was_in_hand_and_go_on_carries_it_on() {
    let (mut s, pic) = cut_short();
    let r = s.run(&format!("fork {pic}"));
    assert!(r.contains("\nin hand: go waterfall (`go on`"), "{r}");
    let at = s.world().frame;
    let on = s.run("go on 2s");
    assert!(on.contains("woke:") && !on.contains("error"), "{on}");
    assert!(s.world().frame > at, "{on}");
    // Which one the name came to was said when it was asked.
    assert!(!on.contains("going to"), "{on}");
}

#[test]
fn a_resumed_fork_plays_the_same_way_twice() {
    let (mut s, pic) = cut_short();
    let at = s.world().frame;
    s.run(&format!("fork r1:{pic} then go on 4s"));
    let first = s.world().state_checksum();
    assert!(s.world().frame > at);
    s.run(&format!("fork r1:{pic} then go on 4s"));
    assert_eq!(s.world().state_checksum(), first);
}

#[test]
fn a_step_leaves_it_in_hand_and_a_finished_intent_is_not() {
    let (mut s, _) = cut_short();
    let r = s.run("step 30");
    let r = s.run(&format!("fork {}", pic_of(&r)));
    assert!(r.contains("in hand: go waterfall"), "{r}");

    // A dodge is over at once: nothing held.
    let mut s = started();
    s.run("step 30");
    let r = s.run("do dodge");
    let r = s.run(&format!("fork {} then go on", pic_of(&r)));
    assert!(!r.contains("in hand"), "{r}");
    assert!(r.contains("error nothing_in_hand"), "{r}");
}

#[test]
fn a_cut_do_intent_is_in_hand_with_its_words() {
    let mut s = started();
    // Whatever walks into view is not what is tested.
    s.run("wake -new");
    let r = s.run("do wait near 2s");
    assert!(r.contains("woke:"), "{r}");
    let r = s.run("fork 1");
    assert!(r.contains("in hand: do wait near "), "{r}");
    let r = s.run("go on 1s");
    assert!(r.contains("+60f"), "{r}");
}

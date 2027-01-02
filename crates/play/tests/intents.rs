//! **The bot's intents** (`go`, `climb`, `get away`, `fight`; backlog item 11):
//! a blind tester says what it wants and a bot plays the stick, over ground
//! the tester has seen, and kicks out with the reason in plain words.
//!
//! What is asked here, in the order the tester meets it: the words parse and
//! refuse plainly; a `go` to a landmark from the wake spot arrives dry, by the
//! land; a `climb` from the apron takes the course's stones up; a way over
//! ground nobody has looked at is not quietly found; every kind of kick-out
//! fires and says what happened with its sizes; and no reply calls anything
//! "stuck".

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// The Underfall as a Novice, the bred creatures off (they wake by distance and
/// would make the minutes of a walk differ).
fn underfall() -> Session {
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    s
}

/// Put the fighter's feet on the ground at a map point (the way `west_way`
/// does), and let a couple of frames settle.
fn stand(s: &mut Session, x: f32, z: f32) {
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(x).sub(o.x), Fx::from_int(60).sub(o.y), f(z).sub(o.z));
    let y = s.world().terrain().ground_under(p).add(o.y);
    s.stand_at(x, m(y), z);
    s.run("step 2");
}

/// Look all the way round, three pitches: what a tester does with `look` and
/// `obs` before it asks for a long way.
fn look_round(s: &mut Session) {
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
}

/// The `woke:` line of a reply.
fn woke(r: &str) -> &str {
    r.lines()
        .rev()
        .find(|l| l.starts_with("woke:"))
        .unwrap_or_else(|| panic!("no woke line in:\n{r}"))
}

/// The reason word of the `woke:` line.
fn reason(r: &str) -> &str {
    woke(r)
        .trim_start_matches("woke: ")
        .split_whitespace()
        .next()
        .unwrap_or("")
}

/// The `why=` text of the `woke:` line.
fn why(r: &str) -> String {
    let w = woke(r);
    match w.find("why=") {
        Some(i) => {
            let rest = &w[i + 4..];
            match rest.strip_prefix('"') {
                Some(q) => q.split('"').next().unwrap_or("").to_string(),
                None => rest.split_whitespace().next().unwrap_or("").to_string(),
            }
        }
        None => String::new(),
    }
}

/// **No reply says the harness gave up as a verdict**: the words of the old
/// tool that a tester read as the game's. A bot that cannot do a thing says what is in
/// the way, with its size.
fn plain(r: &str) {
    for bad in ["stuck", "no way", "no path", "unreachable"] {
        assert!(
            !r.to_lowercase().contains(bad),
            "a reply says `{bad}`:\n{r}"
        );
    }
}

fn feet(s: &Session) -> (f32, f32, f32) {
    let w = s.world();
    let o = w.map_origin();
    let p = w.players[0].pos;
    (m(p.x.add(o.x)), m(p.y.add(o.y)), m(p.z.add(o.z)))
}

fn apron() -> (f32, f32) {
    let (x, z) = sim::underfall::course::APRON.0;
    (x as f32 / 100.0, z as f32 / 100.0)
}

// ---------------------------------------------------------------------
// the words
// ---------------------------------------------------------------------

#[test]
fn the_verbs_parse_and_refuse_plainly() {
    let mut s = Session::new();
    s.set_passing(false);
    // Before a start: the game's own refusal.
    assert!(s.run("go 1 2").contains("error no_scenario"), "no start");
    assert!(
        s.run("get away").contains("error no_scenario"),
        "no start, two words"
    );
    let mut s = underfall();
    assert!(
        s.run("go").contains("error usage"),
        "go wants somewhere to go"
    );
    let r = s.run("go c99");
    assert!(r.contains("error no_target"), "{r}");
    let r = s.run("go the moon");
    assert!(r.contains("error no_target"), "{r}");
    // A landmark that is not on the screen yet is not known to the bot.
    let r = s.run("go crag");
    assert!(
        r.contains("error no_target") || r.contains("woke:"),
        "a landmark never seen is refused or kicked out: {r}"
    );
    // The help names them, and says nothing of a way.
    let help = s.run("help");
    for word in ["go <target>", "climb <target>", "get away", "fight"] {
        assert!(help.contains(word), "help lacks `{word}`");
    }
    let bot = help
        .split("BOT")
        .nth(1)
        .and_then(|t| t.split("WAKE").next())
        .expect("a BOT section")
        .to_lowercase();
    for hint in ["route", "lure", "bridge", "apron", "waterfall"] {
        assert!(!bot.contains(hint), "the BOT help says `{hint}`");
    }
    // `fight` is `do attack`: it refuses a creature never seen the same way.
    let r = s.run("fight c77");
    assert!(r.contains("error"), "{r}");
}

// ---------------------------------------------------------------------
// go
// ---------------------------------------------------------------------

/// **From the wake spot, `go waterfall` goes by the land**, as a player does:
/// down the plain, up the west bank and across to the apron, over ground the
/// tester has looked at, and arrives dry -- the first walker in four rounds
/// that did, by its own hand. The kick-outs on the way (something new in
/// view, ground not yet looked at) are answered the way a tester answers
/// them, and the way is not walked in the lake.
#[test]
fn go_to_a_seen_landmark_arrives_dry() {
    let mut s = underfall();
    look_round(&mut s);
    let mut kicks: Vec<String> = Vec::new();
    let mut last = String::new();
    for _ in 0..24 {
        last = s.run("go waterfall 40s");
        plain(&last);
        let why = reason(&last).to_string();
        println!("go waterfall: {} -- {}", why, self::why(&last));
        kicks.push(why.clone());
        match why.as_str() {
            "arrived" => break,
            "unseen" => look_round(&mut s),
            "time" | "new" => {}
            other => panic!("a go to the waterfall ended `{other}`: {}", woke(&last)),
        }
    }
    assert_eq!(reason(&last), "arrived", "kicks: {kicks:?}\n{last}");
    // That a walk stops when something new comes into view is held by
    // `something_new_in_view_kicks_out_and_is_named`.
    let (x, y, z) = feet(&s);
    println!("arrived at ({x:.1},{y:.1},{z:.1}), kicks {kicks:?}");
    // At the foot of the fall, on the land, not in the lake.
    assert!(z > 520.0, "z {z}");
    assert!(y > -0.5, "feet at y {y}");
    let (wet, walked) = s.bot_wet();
    assert!(walked > 3000, "walked only {walked} frames");
    println!("wet {wet} of {walked}");
    assert!(
        wet * 20 < walked,
        "{wet} of {walked} frames were spent in water: the lake bed is not a road"
    );
}

/// **Blindness kept**: a way over ground that has not been on the screen is not found for the
/// tester. The walk goes as far as what was seen goes, then says to look round -- and never
/// where the unseen ground is or how far, which would say that a way is there.
#[test]
fn go_toward_ground_never_seen_kicks_out_with_the_plain_reason() {
    // From the ledge they wake on, whose foot cannot be seen from its top: it goes down and on.
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start underfall novice; wake -new");
    s.run("look round");
    for ask in 0..4 {
        let r = s.run("go waterfall 90s");
        plain(&r);
        assert!(ask > 0 || !woke(&r).contains("ran=0f"), "a first step: {r}");
        match reason(&r) {
            "arrived" => break,
            "unseen" => {
                assert_eq!(
                    why(&r),
                    "the way there is not all on ground you have seen; look round first",
                    "no bearing, no distance, nothing else"
                );
                s.run("look round");
            }
            _ => {}
        }
        assert!(ask < 3, "not at the fall in four asks: {r}");
    }
    // A place by its numbers that has never been on the screen: behind us.
    let mut s = underfall();
    let r = s.run("go -60 -40 30s");
    plain(&r);
    assert_eq!(reason(&r), "unseen", "{r}");
    assert!(why(&r).contains("has not been on your screen"), "{r}");
}

// ---------------------------------------------------------------------
// climb
// ---------------------------------------------------------------------

/// **`climb` from the apron takes the Novice up the course's stones**: the
/// first steps (a hand over the apron, a plain step), the line above them and
/// -- the planner rehearses every hop on a cloned world with the hand the real
/// frames go through -- on to the lookout at the top of the foot.
#[test]
fn climb_from_the_apron_gets_the_novice_up_the_course() {
    let (ax, az) = apron();
    let mut s = underfall();
    stand(&mut s, ax, az - 3.0);
    look_round(&mut s);
    let (_, y0, _) = feet(&s);
    let mut r = String::new();
    for _ in 0..8 {
        r = s.run("climb course 60s");
        plain(&r);
        println!("climb: {} -- {}", reason(&r), why(&r));
        match reason(&r) {
            "arrived" | "done" => break,
            "unseen" => look_round(&mut s),
            "time" | "new" => {}
            other => panic!("a climb ended `{other}`: {}", woke(&r)),
        }
    }
    let (_, y1, _) = feet(&s);
    println!("from y {y0:.2} to y {y1:.2}");
    // The first rest: past it the way goes on by a slab that rises under whoever stands on
    // it, which this climber does not know (`climb_seam.rs` flies that with the pilot).
    let rest = sim::underfall::seam::RESTS[0].top as f32 / 100.0;
    assert!(y1 > rest - 0.1, "at y {y1:.1}, the first rest is {rest:.1}");
    // The reply counts the steps and says where it ended.
    let w = why(&r);
    assert!(w.contains("step"), "{w}");
    assert!(
        reason(&r) == "arrived"
            || w.contains("the steps end here")
            || w.contains("no higher step to take from here"),
        "{w}"
    );
    // The whole course: the lookout, a long way over the apron.
    let c = sim::underfall::course::course();
    let top = c.stands[c.lookout].top as f32 / 100.0;
    assert!(
        y1 > top - 1.5,
        "reached y {y1:.1}, the lookout's top is {top:.1}"
    );
}

/// **How high `climb` gets the Novice from the apron toward the fall**, and
/// what it says where the stones stop: the whole course, the line out of the
/// pit, and at the end a size, not a verdict on the place.
#[test]
fn a_climb_that_ends_says_how_high_the_next_ground_is() {
    let (ax, az) = apron();
    let mut s = underfall();
    stand(&mut s, ax, az - 3.0);
    look_round(&mut s);
    let (_, y0, _) = feet(&s);
    let mut r = String::new();
    for _ in 0..12 {
        r = s.run("climb waterfall 60s");
        plain(&r);
        println!("{} -- {}", reason(&r), why(&r));
        match reason(&r) {
            "done" | "arrived" => break,
            "unseen" => look_round(&mut s),
            _ => {}
        }
    }
    let (_, y1, _) = feet(&s);
    println!("climbed from y {y0:.2} to y {y1:.2}");
    assert_eq!(reason(&r), "done", "{r}");
    let w = why(&r);
    if sim::underfall::seam::LAID {
        // The one-minute climb's stones go to its first rest, and a slab on from there, which
        // `climb` does not ride: it ends so, with how much higher the target is.
        assert!(
            w.contains("the target is ") && w.contains(" m higher"),
            "{w}"
        );
        assert!(y1 > 5.0, "only to y {y1:.1}, under the first rest");
        return;
    }
    // Past the fall's own height the climb goes on to the top of the line, and says how it
    // ended without a word of ground it has not seen.
    assert!(w.contains("past the top of waterfall"), "{w}");
    assert!(!w.contains("higher ground"), "{w}");
    assert!(y1 - y0 > 100.0, "only {:.1} m up the fall", y1 - y0);
}

// ---------------------------------------------------------------------
// the kick-outs
// ---------------------------------------------------------------------

/// **Hurt**: health lost stops the bot and says what it cost. Walking up to
/// the brackenmaw is how a Novice finds out.
#[test]
fn hurt_kicks_out_with_what_it_cost() {
    let mut s = underfall();
    let h = s.world().monsters[0].as_ref().expect("a hunter").pos;
    let o = s.world().map_origin();
    stand(&mut s, m(h.x.add(o.x)) - 25.0, m(h.z.add(o.z)));
    s.run("look 0 0");
    s.run("step 30");
    s.run("obs");
    let mut told = None;
    let mut ask = "go m0 30s";
    for _ in 0..12 {
        let r = s.run(ask);
        plain(&r);
        // Come up to it unhurt, she stands there: a `go` that has arrived
        // takes no time, and no blow can land in none. Hit, she goes at it
        // again, and it is `go` that is stopped by what a blow costs.
        ask = match reason(&r) {
            "arrived" | "windup" => "do wait m0 15s",
            _ => "go m0 30s",
        };
        println!("{} -- {}", reason(&r), why(&r));
        if reason(&r) == "hurt" {
            told = Some(why(&r));
            break;
        }
    }
    let w = told.expect("the brackenmaw hit it");
    assert!(w.contains("lost ") && w.contains(" hp"), "{w}");
}

/// **Something new**: a creature or a landmark not seen before.
#[test]
fn something_new_in_view_kicks_out_and_is_named() {
    // From the wake spot, having looked only the way it is going (the half
    // circle round the fall), so there is something behind it and to its
    // sides that was never on the screen when the walk began. Looked all round
    // first, what was left to come into view was a far herd, and whether it
    // did was a matter of where the walk was when it stood there.
    let mut s = underfall();
    for pitch in [0, -25, -50] {
        for k in [9, 10, 11, 0, 1, 2, 3] {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
    let r = s.run("go waterfall 120s");
    println!("{} -- {}", reason(&r), why(&r));
    plain(&r);
    assert_eq!(reason(&r), "new", "{r}");
    let w = why(&r);
    assert!(w.contains("came into view"), "{w}");
    // It is in the picture the reply carries and on the next ask is not new.
    assert!(r.contains("t="), "an observation comes with it: {r}");
}

/// **A fall**: how far, where to, what it cost.
#[test]
fn a_fall_kicks_out_with_how_far() {
    let mut s = underfall();
    look_round(&mut s);
    let (x, y, z) = feet(&s);
    // Six metres up, in the air, nobody's leg.
    s.stand_at(x, y + 6.0, z);
    s.world_mut().players[0].grounded = false;
    let r = s.run("go 3 200 40s");
    plain(&r);
    println!("{} -- {}", reason(&r), why(&r));
    assert_eq!(reason(&r), "dropped", "{r}");
    let w = why(&r);
    assert!(w.contains("fell 6.0 m"), "{w}");
}

/// **No headway** is said as a number of seconds, and **a thing it cannot do**
/// is said as sizes. Both from the apron, toward water.
#[test]
fn no_headway_and_cannot_say_how_long_and_how_big() {
    let (ax, az) = apron();
    let mut s = underfall();
    stand(&mut s, ax, az - 3.0);
    look_round(&mut s);
    // The fall's foot: the way is water, over a head, to ground nobody walks.
    // (20, 590) since 2026-12-22: (6, 585), asked before, is open water that a
    // swim at 0.55 of a walk reaches, where one at 0.3 ran out of patience.
    // Since swimmers climb out onto stones (2026-12-21, the Engine lead) the
    // swim reaches the stones by the fall before the cliff stops it: the go
    // ends `slow`, no nearer, with the same sizes, rather than `cannot`. A
    // creature coming into view first (`new`) is asked again from there,
    // up to four times. (-60, 640), on the rock west of the fall, since
    // 2026-12-23: a swim is planned whole now, and gets to (20, 590).
    let mut r = s.run("go -60 640 swim 40s");
    for _ in 0..4 {
        if reason(&r) != "new" {
            break;
        }
        r = s.run("go -60 640 swim 40s");
    }
    plain(&r);
    println!("{} -- {}", reason(&r), why(&r));
    assert!(
        reason(&r) == "cannot" || (reason(&r) == "slow" && why(&r).contains("no nearer")),
        "{r}"
    );
    let w = why(&r);
    assert!(
        w.chars().any(|c| c.is_ascii_digit()) && w.contains(" m"),
        "sizes: {w}"
    );
    // A place across the lake on a rim of the water, asked by its numbers.
    stand(&mut s, ax, az - 3.0);
    let r = s.run("go 60 560 swim 40s");
    plain(&r);
    println!("{} -- {}", reason(&r), why(&r));
    assert!(
        matches!(reason(&r), "slow" | "arrived" | "cannot" | "new" | "time"),
        "{r}"
    );
    if reason(&r) == "slow" {
        let w = why(&r);
        assert!(
            w.contains(" s ") || w.contains(" s)") || w.contains("for "),
            "how long: {w}"
        );
    }
}

/// **Water only when told, or when it is the only way, and said**.
#[test]
fn swimming_is_said_before_it_is_done() {
    let (ax, az) = apron();
    let mut s = underfall();
    stand(&mut s, ax, az - 3.0);
    look_round(&mut s);
    let r = s.run("go 8 575 40s");
    plain(&r);
    let mut end = r.clone();
    // Something new in sight stops a walk to say so, and is no part of this.
    for _ in 0..3 {
        if reason(&end) == "new" {
            end = s.run("go 8 575 40s");
        }
    }
    let first = r.lines().next().unwrap_or("");
    assert!(
        first.starts_with("note: the only way to 8,575 is through deep water"),
        "the reply opens by saying so: {r}"
    );
    assert_eq!(reason(&end), "arrived", "{r}{end}");
    // And with it said, no note: the tester knew.
    stand(&mut s, ax, az - 3.0);
    let r = s.run("go 8 575 swim 40s");
    assert!(!r.starts_with("note:"), "{r}");
}

// ---------------------------------------------------------------------
// get away, fight
// ---------------------------------------------------------------------

#[test]
fn get_away_runs_over_seen_ground_to_out_of_sight() {
    let mut s = underfall();
    let h = s.world().monsters[0].as_ref().expect("a hunter").pos;
    let o = s.world().map_origin();
    let (hx, hz) = (m(h.x.add(o.x)), m(h.z.add(o.z)));
    stand(&mut s, hx - 30.0, hz);
    look_round(&mut s);
    s.run("look 0 0");
    s.run("step 20");
    s.run("obs");
    let r = s.run("get away 10s");
    plain(&r);
    println!("{} -- {}", reason(&r), why(&r));
    assert_eq!(reason(&r), "done", "{r}");
    let w = why(&r);
    assert!(w.contains(" m from m0"), "{w}");
    let (x, _, z) = feet(&s);
    let far = (x - hx).hypot(z - hz);
    assert!(far > 55.0, "{far:.0} m from it");
}

#[test]
fn fight_is_do_attack() {
    let mut s = Session::new();
    s.set_passing(false);
    s.run("start gnawers champion");
    let r = s.run("fight near 6s");
    println!("{r}");
    assert!(r.contains("woke:"), "{r}");
    plain(&r);
}

// ---------------------------------------------------------------------
// the picture and its memory
// ---------------------------------------------------------------------

#[test]
fn what_has_been_on_the_screen_is_remembered_by_the_picture() {
    let mut s = underfall();
    let (x, _, z) = feet(&s);
    // The start reply has shown the plain ahead (yaw 78), not what is behind.
    let ahead = (1..=15)
        .filter(|k| s.has_seen_ground(x + 0.2 * 20.0 * *k as f32, z + 0.98 * 20.0 * *k as f32))
        .count();
    assert!(
        ahead >= 3,
        "only {ahead} of 15 places along the look were on the opening screen"
    );
    assert!(
        !s.has_seen_ground(x - 100.0, z - 100.0),
        "the ground behind was not"
    );
    // Look back and it is.
    s.run("look 225 -10");
    s.run("step 30");
    s.run("obs");
    let before = s.seen_cells();
    assert!(before > 100, "{before} cells");
}

/// The longest hop the planner searches for is longer than the longest run
/// jump any class makes.
#[test]
fn the_hop_search_reaches_as_far_as_the_longest_jump() {
    let (ax, az) = apron();
    let mut longest = 0.0f32;
    for class in [
        "novice",
        "champion",
        "reaver",
        "elementalist",
        "blood",
        "dualmage",
    ] {
        let mut s = Session::new();
        s.set_passing(false);
        s.run(&format!("start underfall {class}"));
        s.world_mut().bred.on = false;
        stand(&mut s, ax - 4.0, az);
        s.run("look 90");
        s.run("step 30");
        s.run("raw w 20");
        let p0 = s.world().players[0].pos;
        let mut air = false;
        for _ in 0..200 {
            s.run("raw w+jump 1");
            let p = s.world().players[0];
            air |= !p.grounded;
            if air && p.grounded {
                break;
            }
        }
        let p = s.world().players[0].pos;
        let d = m(p.sub(p0).flat_len());
        println!("{class}: run-jump {d:.1} m");
        longest = longest.max(d);
    }
    assert!(
        longest <= play::HOP_REACH,
        "a class jumps {longest:.1} m; the search looks {} m",
        play::HOP_REACH
    );
}

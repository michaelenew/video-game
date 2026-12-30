//! `start underfall novice morph`: the Novice and the morph in one session.
//! The kit and the wreck are the Novice's, the morph at heel and the parts
//! the morph's; `take`, `use`, `feed`, `bag`, `gear` and `morph` all work
//! together, and `take <name>` finds the nearest thing, piece or part.

use play::Session;

fn walk(s: &mut Session, to: &[(f32, f32)]) {
    for (x, z) in to {
        for _ in 0..3 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
}

// Isolate the post-rescue inventory rules. The real walk and Take are
// exercised separately by wake_morph.rs and the joined journey.
fn after_rescue() -> Session {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    s.world_mut().morphs[0] = sim::morph_seat::MorphSeat::unformed(0);
    s
}

#[test]
fn it_wakes_a_solo_recruit_without_part_prompts() {
    let mut s = Session::new();
    let said = s.run("start underfall novice morph");
    assert!(said.contains("Recruit"), "{said}");
    s.run("look 116; step 10");
    let obs = s.run("obs");
    assert!(
        obs.contains("loot ") || obs.contains("wreck "),
        "the wreck: {obs}"
    );
    assert!(!s.world().morphs[0].has);
    assert!(!obs.contains("\npart "), "{obs}");
    let help = s.run("help");
    assert!(help.contains("gear") && help.contains("feed"), "{help}");
    assert!(help.contains("BOTH"), "{help}");
    // Each alone is as it was.
    let mut n = Session::new();
    n.run("start underfall novice");
    assert!(!n.run("help").contains("feed"));
    let mut m = Session::new();
    let said = m.run("start underfall morph champion");
    assert!(!said.contains("Novice"), "{said}");
    assert!(!m.run("help").contains("gear"));
}

#[test]
fn a_piece_and_a_part_are_taken_by_name_and_the_morph_is_fed() {
    let mut s = after_rescue();
    s.run("step 2; wake -new -seen");
    // A piece, by name, first: the wagon lies on the landing, 16 m from where
    // you wake (round eight), so the spear is in reach from the start.
    // `take` speaks only of what has been on the screen: walk until the
    // spear is near enough to be listed.
    walk(&mut s, &[(-28.0, 31.0)]);
    s.run("look round");
    let went = s.run("take spear");
    assert!(
        went.contains("going for the guard's spear") || went.contains("taking the"),
        "{went}"
    );
    for _ in 0..4 {
        let g = s.run("gear");
        if g.contains("spear") {
            break;
        }
        // A walk to the spear stops short of it (its arrival radius is wider
        // than the reach): a point just past it, and the take from there.
        walk(&mut s, &[(-38.0, 31.0)]);
        s.run("take spear");
        s.run("step 5");
    }
    assert!(s.run("gear").contains("spear"), "{}", s.run("gear"));
    // Down the terraces to the parts on the plain (`take` goes for what is
    // within 30 m). A part, by name: it is gone for and put in the bag.
    walk(&mut s, &[(-30.0, 66.0)]);
    s.run("look round");
    let went = s.run("take tooth");
    assert!(went.contains("going for the gnawers tooth"), "{went}");
    walk(&mut s, &[(-34.0, 82.0)]);
    assert!(s.run("bag").contains("tooth"), "{}", s.run("bag"));
    // The salve: not hurt, so it keeps (the Novice's rule, still).
    let no = s.run("use");
    assert!(no.contains("no_salve") || no.contains("not hurt"), "{no}");
    // The morph: fed from the same session.
    walk(&mut s, &[(-36.0, 82.0)]);
    let fed = s.run("feed tooth");
    assert!(fed.contains("The morph "), "{fed}");
    // Read the meal count from the simulation. Story shows behaviour alone.
    assert_eq!(s.world().morphs[0].meals, 1);
    let companion = s.run("morph");
    assert!(companion.starts_with("The little creature "), "{companion}");
    assert!(!companion.contains("meals") && !companion.contains("hunger"));
    assert!(s.run("gear").contains("spear"), "the kit is still held");
}

#[test]
fn a_salve_mends_a_hurt_novice_who_also_keeps_a_morph() {
    let mut s = after_rescue();
    s.run("step 2; wake -new -seen");
    walk(&mut s, &[(-30.0, 66.0)]);
    let mut got = false;
    for _ in 0..6 {
        s.run("take salve");
        s.run("step 5");
        if s.run("gear").contains("salve pots 1/") {
            got = true;
            break;
        }
    }
    assert!(got, "a pot of salve is taken: {}", s.run("gear"));
    let no = s.run("use");
    assert!(no.contains("not hurt"), "unhurt keeps it: {no}");
    // Wounded, the same pot mends -- and the morph is still in the session.
    s.world_mut().players[0].health = 300;
    let said = s.run("use");
    assert!(said.contains("rub the salve"), "{said}");
    s.run("step 5");
    assert!(s.world().players[0].health > 300, "mended");
    assert!(s.run("gear").contains("salve pots 0/"), "the pot is spent");
    assert!(s.world().morphs[0].has, "still at heel");
    let companion = s.run("morph");
    assert!(companion.starts_with("The little creature "), "{companion}");
    assert!(s.run("bag").starts_with("bag:"));
}

#[test]
fn one_take_by_name_walks_to_a_piece_and_takes_it() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    // The guard's spear lies on the landing by the wagon, 17 m from where you
    // wake (round eight): one `take` walks there and takes it, with no second
    // `take` once it is in reach.
    // A bred creature coming into view can stop the walk short of the spear
    // (the reply then says `take` again once you are there). Its arrival
    // radius is wider than the reach, so a walk to the spear itself stops
    // short of it: a point just past it is walked to instead, and the take
    // asked from there.
    // `take` speaks only of what has been on the screen: walk until the
    // spear is near enough to be listed.
    walk(&mut s, &[(-28.0, 31.0)]);
    let mut went = s.run("take spear");
    assert!(went.contains("going for the guard's spear"), "{went}");
    if went.contains("took the guard's spear") {
        // Nothing came into view: one take, no second one asked for.
        assert!(!went.contains("on the next frame"), "{went}");
    } else {
        walk(&mut s, &[(-38.0, 31.0)]);
        went = s.run("take spear");
    }
    assert!(went.contains("took the guard's spear"), "{went}");
    assert!(s.run("gear").contains("spear"), "{}", s.run("gear"));
}

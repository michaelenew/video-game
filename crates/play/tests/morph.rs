//! Systems morph cut Z, played through the rig: the morph is caged in the
//! wreck, a part frees it, and it is refused until the hunt -- and says so.

use play::Session;

/// Walk to each place in turn (a pickup wakes a `goto`, and so does a bred
/// creature coming into view, so ask again, for as many newcomers as it
/// takes).
fn walk(s: &mut Session, to: &[(f32, f32)]) {
    for (x, z) in to {
        for _ in 0..8 {
            s.run(&format!("do goto {x} {z}"));
        }
    }
}

/// Round the cage at the Underfall's hulk (`play::morph`): the three teeth
/// first, the feather, the egg, then the cage itself.
const ROUND: [(f32, f32); 7] = [
    (-34.0, 82.0),
    (-33.0, 84.0),
    (-42.0, 83.0),
    (-41.0, 80.0),
    (-39.0, 83.0),
    (-36.0, 82.0),
    (-36.0, 82.0),
];

#[test]
fn z_is_a_cage_that_a_part_opens_and_the_hunt_feeds() {
    let mut s = Session::new();
    s.run("start underfall morph; look 116; step 10");
    let obs = s.run("obs");
    assert!(obs.contains("part "), "parts in the wreck: {obs}");
    walk(&mut s, &ROUND);
    let obs = s.run("obs");
    assert!(obs.contains("rattling"), "the cage answers a part: {obs}");
    let fed = s.run("feed 1");
    assert!(fed.contains("The bars give way"), "{fed}");
    assert!(fed.contains("cut deeper"), "a tooth lends an edge: {fed}");
    assert!(s.run("morph").contains("1 meals"));
    let obs = s.run("obs");
    assert!(obs.contains("sated (0 of 4)"), "it reads sated: {obs}");
    s.run("step 7200");
    let no = s.run("feed 1");
    assert!(no.contains("not hungry yet"), "says which refusal: {no}");
    assert!(no.contains("hunger 0 of 4"), "and how far: {no}");
    assert!(
        s.run("obs").contains("sated (0 of 4)"),
        "waiting raises nothing"
    );
}

#[test]
fn the_old_name_is_the_same_thing() {
    let mut s = Session::new();
    s.run("start underfall morph-y; look 116; step 10");
    assert!(s.run("obs").contains("cage"));
}

#[test]
fn a_kill_leaves_a_part_that_goes_in_the_bag_and_is_fed() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    walk(&mut s, &ROUND[..6]);
    s.run("feed 1");
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    let mut bag = String::new();
    for _ in 0..25 {
        s.run("do attack c8 5s");
        s.run("do attack c7 5s");
        bag = s.run("bag");
        if bag.contains("lakestilts talon") {
            break;
        }
    }
    assert!(
        bag.contains("lakestilts talon"),
        "a kill's part is in the bag: {bag}"
    );
    let n = bag
        .split("  ")
        .position(|p| p.contains("lakestilts talon"))
        .unwrap()
        + 1;
    // Hurting creatures is what makes it hungry; the walk above has done it
    // or the reply says how far it is. Either way the part is the bag's.
    let fed = s.run(&format!("feed {n}"));
    assert!(
        fed.contains("The morph cracks the lakestilts talon")
            || fed.contains("not hungry yet") && fed.contains("lakestilts talon"),
        "{fed}"
    );
}

/// Cut H: one `goto` to a part's listed spot takes it (it leaves you inside
/// the reach), and `take <name>` goes for the nearest one that matches.
#[test]
fn a_part_is_taken_by_one_goto_or_by_take() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    // A creature that comes into view stops a walk, and a bred one of the
    // Underfall's dozen does too (it is news, as any body is): the goto is asked
    // again from where it stopped, for as many newcomers as it takes.
    let mut said = String::new();
    for _ in 0..8 {
        said = s.run("do goto -34 82");
        if said.contains("picked up the gnawers tooth") || !said.contains("woke: new") {
            break;
        }
    }
    assert!(said.contains("picked up the gnawers tooth"), "{said}");
    assert!(s.run("bag").contains("1) gnawers tooth"));
    let none = s.run("take unicorn");
    assert!(none.starts_with("error nothing_near"), "{none}");
    let mut bag = String::new();
    for _ in 0..4 {
        let said = s.run("take horn");
        assert!(said.contains("going for the hornback horn"), "{said}");
        bag = s.run("bag");
        if bag.contains("hornback horn") {
            break;
        }
    }
    assert!(bag.contains("hornback horn"), "take went for it: {bag}");
}

/// Cut H: feed by name, and the bag comes back with the reply so the numbers
/// never shift under the player.
#[test]
fn feed_by_name_lists_the_bag_it_leaves() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    // The horn lies off the round (the cage's own parts are teeth, a feather, the egg).
    walk(&mut s, &[(-35.0, 78.0)]);
    walk(&mut s, &ROUND);
    let bag = s.run("bag");
    assert!(bag.contains("hornback egg"), "{bag}");
    let bad = s.run("feed unicorn");
    assert!(
        bad.starts_with("error no_item") && bad.contains("bag:"),
        "{bad}"
    );
    let fed = s.run("feed horn");
    assert!(fed.contains("The morph cracks the hornback horn"), "{fed}");
    assert!(
        fed.contains("bag: ") && !fed.contains("horn  ") && fed.contains("hornback egg"),
        "the reply lists what is left: {fed}"
    );
    // A part named alone never picks the egg.
    assert!(!fed.contains("starts over"), "{fed}");
    let no = s.run("feed tooth");
    assert!(
        no.contains("not hungry yet") && no.contains("bag: "),
        "{no}"
    );
}

/// Seconds of fighting the morph line reports.
fn fought(morph: &str) -> u32 {
    morph
        .split("; ")
        .find_map(|p| p.strip_suffix(" s fought")?.parse().ok())
        .unwrap()
}

/// Cut M: hunger fills by seconds in which damage of the fighter's own
/// landed, so a caster fills it as a melee class does. The Elementalist throws
/// her kit at the herd and the count rises with fighting time, not with the
/// handful of blows a pillar and a bolt are; one count a second at most.
#[test]
fn a_caster_fills_it_by_fighting_time_as_a_melee_class_does() {
    let mut seen = Vec::new();
    for class in ["champion", "elementalist"] {
        let mut s = Session::new();
        s.run(&format!("start underfall morph {class}; look 116; step 10"));
        // This measures the morph's fighting time against the herd; a bred
        // creature coming into view would stop the walks it is timed by.
        s.world_mut().bred.on = false;
        s.world_mut().bred.live = [sim::breed::world::Live::EMPTY; sim::breed::world::LIVE];
        // Nor the Brackenmaw, which hunts the fighter through the fight: an
        // ask it breaks off is one the herd is not struck in, and one it
        // kills is walked back from.
        for hunter in s.world_mut().monsters.iter_mut() {
            *hunter = None;
        }
        walk(&mut s, &ROUND[..6]);
        s.run("feed tooth");
        for _ in 0..4 {
            s.run("do goto -5 110 30s");
        }
        for _ in 0..30 {
            let obs = s.run("obs");
            let id = obs
                .lines()
                .find(|l| l.starts_with('c') && l.contains(" lakestilt "))
                .and_then(|l| l.split(' ').next())
                .unwrap_or("m0")
                .to_string();
            s.run(&format!("do attack {id} 6s"));
            if class == "elementalist" {
                for k in ["lmb", "lmb", "rmb", "q", "e", "f"] {
                    s.run(&format!("raw {k} 24"));
                }
            }
        }
        let morph = s.run("morph");
        let secs = fought(&morph);
        assert!(secs >= 10, "{class} fought for a while: {morph}");
        assert!(secs <= 100, "one count a second at most: {morph}");
        seen.push(secs);
    }
    assert!(
        seen[1] * 3 >= seen[0],
        "the caster is within a third of the melee class's seconds: {seen:?}"
    );
}

/// Cut H, then M: a whole fight with the herd is not a meal every ten
/// seconds -- the first meal and at most one more. It was four or five, when
/// damage and then blows filled the morph.
#[test]
fn a_herd_fight_is_a_meal_or_so_not_one_every_ten_seconds() {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    walk(&mut s, &ROUND[..6]);
    s.run("feed tooth");
    for _ in 0..4 {
        s.run("do goto -5 110 30s");
    }
    for _ in 0..30 {
        s.run("do attack c8 5s");
        s.run("do attack c7 5s");
        s.run("feed tooth");
        s.run("feed horn");
        s.run("feed feather");
        s.run("feed talon");
    }
    let morph = s.run("morph");
    let meals: u32 = morph
        .split("morph: ")
        .nth(1)
        .and_then(|r| r.split(" meals").next())
        .and_then(|r| r.rsplit(", ").next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap();
    assert!((1..=2).contains(&meals), "{morph}");
}

#[test]
fn obs_shows_the_hunger_word_and_step_of_a_free_morph() {
    let mut s = Session::new();
    s.run("start underfall morph; look 116; step 10");
    walk(&mut s, &ROUND);
    assert!(s.run("feed 1").contains("The bars give way"));
    let obs = s.run("obs");
    let line = obs
        .lines()
        .find(|l| l.starts_with("morph d") && l.contains("follows"))
        .unwrap_or_else(|| panic!("a follows line in obs: {obs}"));
    assert!(line.contains("follows: sated (0 of 4)"), "{line}");
}

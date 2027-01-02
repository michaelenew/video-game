//! **Everything the game draws at Harrowgate's camp is in the screen-only
//! tester's picture**, or the rig tests a game the player does not see (the
//! lit way, the captain, the veterans and the ring were each missing once:
//! 2027-01-02, walks L and M). Two halves: the marks are there in words; and
//! a tripwire on the GAME'S source, which lists what the game draws at camp.
//! When the game gains a camp mark this fails, and the fix is to draw it in
//! `eye::marks::camp` and add it here.

use play::Session;

fn screen() -> Session {
    let mut s = Session::new();
    s.set_screen(true);
    s.set_picture(true);
    s.set_scene_words(true);
    s
}

fn yaw_to(s: &Session, at: sim::V3) -> f32 {
    let d = at.sub(s.world().players[0].pos);
    d.z.to_f32_for_render()
        .atan2(d.x.to_f32_for_render())
        .to_degrees()
        .rem_euclid(360.0)
}

#[test]
fn the_veterans_the_captain_and_the_ring_are_in_the_testers_picture() {
    let mut s = screen();
    s.run("start recruit_camp recruit");
    // The five, looked at one by one from where the camp starts.
    let mut seen = std::collections::BTreeSet::new();
    for yaw in (0..360).step_by(20) {
        s.run(&format!("look {yaw} 0"));
        let text = s.run("obs");
        for line in text.lines().filter(|l| l.contains("a veteran")) {
            seen.insert(line.split(',').take(3).collect::<Vec<_>>().join(","));
        }
    }
    assert!(seen.len() >= 5, "five veterans stand in camp: {seen:?}");
    // The captain at his board.
    let board = sim::V3::new(
        sim::arena::cm(sim::harrow::TEACHER.x - 120),
        sim::Fx::ZERO,
        sim::arena::cm(sim::harrow::TEACHER.z),
    )
    .sub(s.world().map_origin());
    // From 15 m: at the start he is 54 m off and a 1 m figure is not told
    // at that range (the game's captain is found by his coat from 8 to 15 m).
    let mut near = board;
    near.x = near.x.add(sim::Fx::from_int(15));
    near.y = s.world().players[0].pos.y;
    s.world_mut().players[0].pos = near;
    let yaw = yaw_to(&s, board);
    s.run(&format!("look {yaw:.0} 0"));
    let text = s.run("obs");
    assert!(text.contains("the captain, who teaches"), "{text}");
    // A Recruit has a lesson now (first_cuts): the ring is over the board too.
    assert!(text.contains("a blue ring floating"), "{text}");
    // A Recruit within 7 m of a veteran is shown their move (`Held::Fx`).
    let hunter = sim::harrow::camp::HUNTERS[0].body;
    let mut at = sim::V3::new(
        sim::arena::cm(hunter.0 + 300),
        sim::Fx::ZERO,
        sim::arena::cm(hunter.1),
    )
    .sub(s.world().map_origin());
    at.y = s.world().players[0].pos.y;
    s.world_mut().players[0].pos = at;
    let yaw = yaw_to(
        &s,
        at.sub(sim::V3::new(
            sim::Fx::from_int(3),
            sim::Fx::ZERO,
            sim::Fx::ZERO,
        )),
    );
    s.run(&format!("look {yaw:.0} 0"));
    let text = s.run("obs");
    assert!(
        text.contains("a bright set piece thrown by the veteran"),
        "{text}"
    );
    let mut s = screen();
    s.run("start recruit_hunter champion");
    let taken = s.run("take");
    assert!(taken.contains("You become the Champion"), "{taken}");
    let board = sim::V3::new(
        sim::arena::cm(sim::harrow::TEACHER.x - 120),
        sim::Fx::ZERO,
        sim::arena::cm(sim::harrow::TEACHER.z),
    )
    .sub(s.world().map_origin());
    let yaw = yaw_to(&s, board);
    s.run(&format!("look {yaw:.0} 0"));
    let text = s.run("obs");
    assert!(
        text.contains("a blue ring floating over the captain's board"),
        "{text}"
    );
}

/// The game's camp pictures, by what its source declares. **A tripwire by
/// text**, said plainly: it cannot see a mark made some other way, it sees
/// the ways this one was made.
#[test]
fn the_games_camp_marks_are_the_ones_the_picture_knows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../game/src");
    let camp = std::fs::read_to_string(root.join("camp.rs")).expect("game/src/camp.rs");
    let guide = std::fs::read_to_string(root.join("camp/guidance.rs")).expect("camp/guidance.rs");
    let note = "the game draws something new at camp: draw it in eye::marks::camp \
                and update this list (crates/play/tests/camp_marks.rs)";
    // Six people: the captain and five veterans.
    assert!(camp.contains("const PEOPLE: usize = 6;"), "{note}");
    // What they hold.
    let mut held: Vec<String> = camp
        .split("Held::")
        .skip(1)
        .map(|t| t.chars().take_while(|c| c.is_alphanumeric()).collect())
        .collect();
    held.sort();
    held.dedup();
    assert_eq!(
        held,
        [
            "Bandage", "Blood", "Book", "Cloak", "Dark", "Fx", "Light", "Orbit", "Pool", "Post",
            "Roll", "Scarf", "Shadow", "Sword"
        ],
        "{note}"
    );
    // The floating signals: the blue ring and the gold mark, and the lit way.
    assert!(
        guide.contains("fn signals(w: &World, me: usize) -> [Option<Transform>; 2]"),
        "{note}"
    );
    // The way has two looks (lit stakes, or lozenges; the owner is choosing):
    // the picture draws the stakes, so the game must be showing them.
    assert!(
        guide.contains("pub(crate) const WAY_LOOK: WayLook = WayLook::Stakes;"),
        "the game's lit way is not the stakes any more: draw the other look in eye::marks::lit_way"
    );
    assert!(
        guide.contains("fn way(w: &World, me: usize) -> [Option<Transform>; SLOTS]"),
        "{note}"
    );
    let mut makers: Vec<&str> = guide
        .lines()
        .filter(|l| l.contains("fn ") && l.contains("-> [Option<Transform>"))
        .collect();
    makers.sort();
    // `signals`, `way`, and the two that take a look (`signals_in`, `way_in`).
    assert_eq!(makers.len(), 4, "{note}: {makers:?}");
    // The things the camp's update shows and hides by name.
    for field in ["here.guides", "here.way", "here.plate", "here.fire"] {
        assert!(camp.contains(field), "{note}: {field}");
    }
    // The return light has three looks (plate, crest, hunters).
    let proof = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sim/src/harrow/proof.rs"),
    )
    .unwrap();
    assert!(proof.contains("pub enum ReturnLight"), "{note}");
}

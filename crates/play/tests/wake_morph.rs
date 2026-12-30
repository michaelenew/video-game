//! Public rig commands only. No teleport, preset companion or private state changes.
use play::Session;
use sim::breed::morph::Morph;

#[test]
fn a_hand_at_the_wagon_is_optional_and_only_the_first_meal_gives_shape() {
    let mut s = Session::new();
    s.pilot(true);
    let first = s.run("start underfall recruit morph");
    println!("{first}");
    assert_eq!(s.world().players[0].class, sim::Class::Recruit);
    s.run("wake new=off");
    s.run("look round");
    assert!(!s.world().morphs[0].has);
    assert!(!first.contains("at your heel"));
    assert!(!s.run("obs").contains("Hold out your hand"));
    assert!(s.run("feed 1").contains("Nothing follows"));
    let approach = s.run("go -41 32 15s");
    println!("{approach}");
    s.run("raw w 10");
    let choice = s.run("obs");
    println!("{choice}");
    assert!(choice.contains("Hold out your hand"), "{choice}");
    assert!(!s.world().morphs[0].has);
    let picked = s.run("take");
    println!("{picked}");
    assert!(s.world().morphs[0].has);
    assert_eq!(s.world().morphs[0].morph.of, Morph::UNFORMED);
    assert!(!s.run("obs").contains("Hold out your hand"));
    s.run("look round");
    println!("{}", s.run("go waterfall 21s"));
    s.run("look round");
    let parts = s.run("go -39 83 20s");
    println!("{parts}");
    assert!(s.world().morphs[0].carried() > 0);
    let meal = s.run("feed 1");
    println!("{meal}");
    s.run("step 10");
    assert_eq!(s.world().morphs[0].meals, 1);
    assert_ne!(s.world().morphs[0].morph.of, Morph::UNFORMED);
}

#[test]
fn documented_recruit_starts_match_legacy_walks() {
    fn opening(prefix: &str, name: &str) -> (String, String) {
        let mut session = Session::new();
        let first = session.run(&format!("{prefix} {name}"));
        assert_eq!(
            session.world().players[0].class,
            sim::Class::Recruit,
            "{first}"
        );
        (first, session.run("gear"))
    }
    for prefix in ["start underfall", "start underfall top"] {
        let old = opening(prefix, "novice");
        for name in ["recruit", "recruit-c", "novice-c"] {
            assert_eq!(opening(prefix, name), old);
        }
    }
}

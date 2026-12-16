//! The Underfall is a place, not a hunt: the game plays on through a kill and
//! through a death (`sim::state`, the valley arm of the round-over pause), so
//! the session does too. Hunts and halls still end.

use play::Session;

#[test]
fn a_kill_on_the_underfall_does_not_end_the_session() {
    for scn in ["underfall", "underfall_walk"] {
        let mut s = Session::new();
        s.run(&format!("start {scn} champion"));
        // Woken, it is a hunt; at its loop it is the place's own. And the
        // herd is down too: the hunt is won when nothing small is left.
        s.world_mut().critters = sim::critter::Critters::NONE;
        for m in s.world_mut().monsters.iter_mut().flatten() {
            m.own[0 /* brackenmaw AWAKE */] = 1;
            m.health = 0;
        }
        let r = s.run("step 60");
        assert!(
            r.contains("the hunt is won -- the world goes on"),
            "{scn}: {r}"
        );
        // Through the round-over pause and out of it, the place still there.
        let after = s.run("step 300");
        assert!(!after.contains("error"), "{scn}: time still runs: {after}");
        assert!(after.contains("+300f"), "{scn}: {after}");
    }
}

#[test]
fn a_death_on_the_underfall_is_told_when_it_happens() {
    for scn in ["underfall", "underfall_walk"] {
        let mut s = Session::new();
        s.run(&format!("start {scn} champion"));
        // The tester cannot switch it off.
        s.run("wake -dead");
        for m in s.world_mut().monsters.iter_mut().flatten() {
            m.own[0 /* brackenmaw AWAKE */] = 1;
        }
        s.world_mut().players[0].health = 0;
        let said = s.run("step 60");
        assert!(said.contains("you died -- you wake at "), "{scn}: {said}");
        assert!(said.contains(" s"), "{scn}: {said}");
        assert!(said.contains("woke: dead"), "{scn}: {said}");
        assert!(
            s.world().players[0].health <= 0,
            "{scn}: still in the pause"
        );
        let mut woke = String::new();
        for _ in 0..30 {
            woke = s.run("step 30");
            assert!(!woke.contains("error"), "{scn}: {woke}");
            if s.world().players[0].health > 0 {
                break;
            }
        }
        let me = s.world().players[0];
        assert!(
            me.health > 0 && me.health == me.full_health(),
            "{scn}: whole"
        );
        assert!(woke.contains("you wake at"), "{scn}: {woke}");
        let again = s.run("step 10");
        assert!(
            again.contains("+10f") && !again.contains("error"),
            "{scn}: {again}"
        );
    }
}

#[test]
fn a_hunt_still_ends_when_it_is_won() {
    let mut s = Session::new();
    s.run("start gnawers champion");
    s.world_mut().critters = sim::critter::Critters::NONE;
    s.run("step 600");
    let r = s.run("step 10");
    assert!(r.contains("error over") || r.contains("over"), "{r}");
}

#[test]
fn look_round_is_there_in_every_sight_mode() {
    let mut s = Session::new();
    s.run("start underfall champion");
    let r = s.run("look round");
    assert!(r.contains("round (bearings"), "{r}");
    assert!(r.contains("+"), "it takes the turn's frames: {r}");
    let mut s = Session::new();
    s.set_scene_words(true);
    s.run("start underfall champion");
    assert!(s.run("look round").contains("round (bearings"));
}

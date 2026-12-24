//! `feed` reaches only as far as the sim's own `morph_reach`; out of it the
//! refusal says how far the cage is, and within 30 m of the cage `feed` walks
//! there first, as `take` goes to a part.

use play::Session;
use sim::fixed::Fx;
use sim::keep::Item;
use sim::math::V3;
use sim::species::SpeciesId;

/// Stand the fighter on the floor at a map point (metres), wherever a walk
/// would or would not have ended.
fn stand(s: &mut Session, x: i32, z: i32) {
    let o = s.world().map_origin();
    let p = V3::new(
        Fx::from_int(x).sub(o.x),
        Fx::from_int(200),
        Fx::from_int(z).sub(o.z),
    );
    let y = s.world().terrain().ground_under(p);
    s.stand_at(x as f32, y.to_f32_for_render(), z as f32);
    s.run("step 2");
    // The teleport shows the fighter things new to them; a walk is not to be
    // cut short by the first sight of the cage's morph.
    s.run("wake -new -seen");
}

/// A morph session that carries a part, standing 17 m or so from the cage.
fn carrying() -> Session {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    stand(&mut s, -30, 66);
    // The part goes into the bag directly, not by a walk that may end anywhere.
    assert!(s.world_mut().morphs[0].put(Item::Egg(SpeciesId::HORNBACK)));
    assert!(s.run("bag").contains("1)"), "{}", s.run("bag"));
    s
}

#[test]
fn the_help_says_how_near_the_cage_feed_reaches() {
    let mut s = Session::new();
    s.run("start underfall morph champion");
    let help = s.run("help");
    let reach = sim::tuning::morph_reach().to_f32_for_render();
    assert!(
        help.contains(&format!("within {reach:.0} m of the cage")),
        "{help}"
    );
}

#[test]
fn feed_far_from_the_cage_says_how_far_and_how_near() {
    let mut s = carrying();
    // Up the slope, 35 m from the cage: more than `feed` will walk for.
    stand(&mut s, -36, 48);
    let said = s.run("feed 1");
    assert!(said.contains("m off, and feed reaches"), "{said}");
    assert!(said.contains("the cage is 3"), "{said}");
}

#[test]
fn feed_within_30_m_of_the_cage_walks_there_and_feeds() {
    let mut s = carrying();
    // 23 m from the cage: out of reach, within what `feed` walks for.
    stand(&mut s, -36, 60);
    let said = s.run("feed 1");
    assert!(said.contains("going to the cage"), "{said}");
    assert!(said.contains("The morph "), "{said}");
    assert!(said.contains("breaks the hornback egg"), "{said}");
    // The egg carried is gone. (The walk may pick up another that lies by the cage: it goes last.)
    assert!(
        !s.run("bag").contains("1) hornback egg"),
        "{}",
        s.run("bag")
    );
}

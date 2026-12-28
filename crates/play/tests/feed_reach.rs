//! `feed` and the morph: the sim's own `morph_reach`; a
//! morph at heel from the first second is fed wherever you stand.

use play::Session;
use sim::breed::cross::TrophyKind;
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

/// A morph session that carries a part.
fn carrying() -> Session {
    let mut s = Session::new();
    s.run("start underfall morph champion; look 116; step 10");
    stand(&mut s, -30, 66);
    // The part goes into the bag directly, not by a walk that may end anywhere.
    assert!(s.world_mut().morphs[0].put(Item::Trophy(TrophyKind::Talon, SpeciesId::LAKESTILTS)));
    assert!(s.run("bag").contains("1)"), "{}", s.run("bag"));
    s
}

#[test]
fn the_help_says_how_near_the_morph_feed_reaches() {
    let mut s = Session::new();
    s.run("start underfall morph champion");
    let help = s.run("help");
    let reach = sim::tuning::morph_reach().to_f32_for_render();
    assert!(
        help.contains(&format!("within {reach:.0} m of the morph")),
        "{help}"
    );
}

/// The morph is at heel from the first second, so a part in the bag is fed
/// wherever you stand: no cage to walk to, and the reply says what changed.
#[test]
fn a_part_in_the_bag_is_fed_to_the_morph_at_heel() {
    let mut s = carrying();
    stand(&mut s, -36, 60);
    let said = s.run("feed 1");
    assert!(said.contains("The morph "), "{said}");
    assert!(!said.contains("cage") && !said.contains("egg"), "{said}");
    assert!(!s.run("bag").contains("1) lakestilts talon"));
}

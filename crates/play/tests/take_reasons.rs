//! `take` says why it refuses: a part that lies in `obs` and is near is
//! gone for (or refused for a full bag, which the world would not take it
//! for), a part beyond `take`'s reach is said with its distance, and a name
//! nothing matches is said as that.

use play::Session;
use sim::breed::cross::TrophyKind;
use sim::fixed::Fx;
use sim::keep::{Item, Lying};
use sim::math::V3;
use sim::species::SpeciesId;

/// Lay a lakestilt's talon `dx`, `dz` metres from the Novice, in the last
/// floor slot (the wreck's pieces fill the first ones).
fn lay_talon(s: &mut Session, dx: f32, dz: f32) {
    let me = s.world().players[0].pos;
    let at = V3::new(
        me.x.add(Fx::ratio((dx * 1000.0) as i32, 1000)),
        me.y,
        me.z.add(Fx::ratio((dz * 1000.0) as i32, 1000)),
    );
    s.world_mut().loose[7] = Some(Lying {
        item: Item::Trophy(TrophyKind::Talon, SpeciesId::LAKESTILTS),
        at,
        since: 0,
    });
}

fn fill_bag(s: &mut Session) {
    for _ in 0..sim::morph_seat::BAG {
        let _ = s.world_mut().morphs[0].put(Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS));
    }
}

#[test]
fn a_part_near_with_a_full_bag_is_refused_for_the_bag() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    fill_bag(&mut s);
    lay_talon(&mut s, 1.0, 0.0);
    let said = s.run("take lakestilts talon");
    assert!(said.starts_with("error bag_full"), "{said}");
    assert!(
        !said.contains("going for"),
        "no walk to a part it cannot take: {said}"
    );
    // Still refused a frame later, and the part is still there to be seen.
    s.run("step 2");
    assert!(s.run("take lakestilts talon").starts_with("error bag_full"));
    assert!(s.run("obs").contains("part lakestilts talon"));
}

#[test]
fn a_part_near_with_room_is_taken_and_in_the_bag() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    lay_talon(&mut s, 1.0, 0.0);
    let said = s.run("take lakestilts talon");
    assert!(said.contains("going for the lakestilts talon"), "{said}");
    s.run("step 3");
    assert!(
        s.run("bag").contains("lakestilts talon"),
        "{}",
        s.run("bag")
    );
}

#[test]
fn a_part_beyond_take_reach_is_said_with_its_distance() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    lay_talon(&mut s, 40.0, 0.0);
    // It has to have been on the screen to be spoken of.
    s.run("look at near; look 0 -5; step 30; obs");
    let said = s.run("take lakestilts talon");
    assert!(said.starts_with("error out_of_reach"), "{said}");
    assert!(said.contains("40 m") && said.contains("30 m"), "{said}");
}

#[test]
fn a_name_nothing_matches_is_nothing_near() {
    let mut s = Session::new();
    s.run("start underfall novice morph; look 116; step 10");
    let said = s.run("take unicorn");
    assert!(said.starts_with("error nothing_near"), "{said}");
    assert!(said.contains("unicorn"), "{said}");
}

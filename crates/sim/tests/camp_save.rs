//! A named hunter's camp save for a Recruit (first-hour.md, "Keeping a hunter"):
//! the four reload points, and the defeat restart. `game::front` records
//! through `Camp::record` for a Recruit as for a graduate; these are what it
//! writes and what a reload brings back.

use sim::{
    Class, Fx, Input, V3, World,
    breed::world::FirstHunt,
    harrow::camp::hunter_of,
    harrow::start::{recruit_camp_start, recruit_with_plate_start},
    input::Travel,
    replay::{Camp, Start},
    salvage::{Carry, Weapon},
};

fn reload(start: &Start) -> World {
    Start::parse(&start.to_line())
        .expect("the line parses")
        .world()
}

fn holds_the_spear(w: &World) {
    assert_eq!(w.players[0].class, Class::Recruit);
    assert_eq!(w.players[0].kit.weapon(), Some(Weapon::Spear));
    assert_ne!(w.players[0].kit, Carry::GRADUATED);
}

#[test]
fn arriving_as_a_recruit_reloads_as_a_recruit_holding_the_spear_hunt_laid() {
    let saved = recruit_camp_start();
    assert_eq!(saved.classes[0], Class::Recruit);
    let w = reload(&saved);
    holds_the_spear(&w);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
}

#[test]
fn a_recruit_who_won_and_lifted_the_plate_reloads_holding_it_at_the_camp_hunters() {
    let mut w = recruit_camp_start().world();
    let mut saved = recruit_camp_start();
    for state in [FirstHunt::HarrowWon, FirstHunt::HarrowPlate] {
        w.bred.first_hunt = state;
        assert_eq!(Camp::record(&mut saved, &w, &[]), Some(true), "{state:?}");
        saved = Start::parse(&saved.to_line()).unwrap();
    }
    let back = reload(&saved);
    holds_the_spear(&back);
    assert_eq!(back.bred.first_hunt, FirstHunt::HarrowPlate);
    assert_eq!(back.harrow_proof_target(), Some(back.harrow_camp_hunters()));
}

#[test]
fn taking_the_class_moves_the_save_to_it_and_a_reload_is_a_graduate_at_camp() {
    for class in sim::class::MOVERS {
        let mut saved = recruit_with_plate_start(class);
        let mut w = reload(&saved);
        holds_the_spear(&w);
        let h = hunter_of(class).unwrap();
        w.players[0].pos = V3::new(
            sim::arena::cm(h.mark.x),
            Fx::from_int(1),
            sim::arena::cm(h.mark.z),
        )
        .sub(w.map_origin());
        for _ in 0..30 {
            w.advance([Input::default()]);
        }
        w.advance([Input::default().travelling(Travel::TAKE)]);
        assert_eq!(w.players[0].class, class);
        assert_eq!(Camp::record(&mut saved, &w, &[]), Some(true));
        assert_eq!(saved.classes[0], class);
        let again = reload(&saved);
        assert_eq!(again.players[0].class, class);
        assert_eq!(again.players[0].kit, Carry::GRADUATED);
        assert!(again.harrow_hunt_laid());
        assert_eq!(again.bred.first_hunt, FirstHunt::HarrowNotched);
        // And it is the same save afterwards: nothing to rewrite.
        assert_eq!(Camp::record(&mut saved, &again, &[]), Some(false));
    }
}

#[test]
fn a_defeat_restart_keeps_the_recruits_spear_and_the_plate() {
    for state in [FirstHunt::HarrowLaid, FirstHunt::HarrowPlate] {
        let mut w = recruit_camp_start().world();
        w.bred.first_hunt = state;
        let kit = w.players[0].kit;
        holds_the_spear(&w);
        w.players[0].health = 0;
        for input in [Travel::NONE, Travel::RESTART] {
            w.advance([Input::default().travelling(input)]);
            holds_the_spear(&w);
            assert_eq!(w.players[0].kit, kit, "{state:?}");
            assert_eq!(w.bred.first_hunt, state);
            assert!(w.harrow_hunt_laid());
            assert_eq!(w.players[0].health, w.players[0].full_health());
        }
    }
}

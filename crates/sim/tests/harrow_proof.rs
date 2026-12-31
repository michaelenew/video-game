use sim::{
    Class, Fx, Input, V3, World,
    arena::ArenaId,
    breed::{homes::FIRST_HUNT, world::FirstHunt},
    input::{CourseWord, Travel},
    salvage::Carry,
};

fn camp(class: Class) -> World {
    let mut w = World::versus_in([class; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::MORPH)]);
    w.players[0].kit = Carry::GRADUATED;
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    w
}

fn press(w: &mut World, travel: Travel) {
    w.advance([Input::default().travelling(travel)]);
}

fn at(w: &mut World, p: V3) {
    w.players[0].pos = p;
    w.players[0].vel = V3::ZERO;
}

#[test]
fn loose_plate_needs_a_kill_then_a_visit_to_the_hunter() {
    for class in sim::class::MOVERS {
        let mut w = camp(class);
        let witness = w.harrow_witness();
        at(&mut w, witness);
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
        assert!(w.bred.slot_of(FIRST_HUNT).is_none());
        let saddle = w.harrow_saddle();
        at(&mut w, saddle);
        w.advance([Input::default()]);
        // Stage the post-kill position. The joined route kills the animal.
        let slot = w.bred.slot_of(FIRST_HUNT).unwrap();
        w.bred.live[slot].health = 0;
        w.bred.first_hunt = FirstHunt::HarrowWon;
        let plate = w.harrow_plate().unwrap();
        assert!(plate.sub(witness).flat_len() > Fx::from_int(15));
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowWon);
        at(&mut w, plate);
        assert!(w.near_proof(0));
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
        assert!(w.harrow_plate().is_none());
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
        press(&mut w, Travel::RESTART);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
        at(&mut w, witness);
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
        assert!(w.harrow_proof_target().is_none());
        for word in [Travel::TAKE, Travel::RESTART] {
            press(&mut w, word);
            assert!(w.first_hunt_won() && w.harrow_hunt_laid());
            assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
            assert!(w.bred.is_slain(FIRST_HUNT));
            assert_eq!(w.players[0].class, class);
        }
    }
}

#[test]
fn returning_to_camp_with_a_loose_plate_and_trying_a_lesson_cannot_lose_it() {
    let mut w = camp(Class::Champion);
    w.bred.first_hunt = FirstHunt::HarrowWon;
    press(&mut w, Travel::RESTART);
    let plate = w.harrow_plate().unwrap();
    assert!(plate.sub(w.harrow_witness()).flat_len() <= Fx::from_int(2));
    let t = sim::harrow::TEACHER;
    let here = V3::new(sim::arena::cm(t.x), Fx::ZERO, sim::arena::cm(t.z)).sub(w.map_origin());
    at(&mut w, here);
    press(&mut w, Travel::course(CourseWord::Next));
    assert!(w.standing_course().is_some());
    assert!(w.harrow_proof_target().is_none());
    press(&mut w, Travel::course(CourseWord::Previous));
    assert!(w.standing_course().is_none());
    assert!(w.harrow_plate().is_some());
}

#[test]
fn the_return_light_finds_the_rise_then_the_hunter_without_requiring_a_waypoint() {
    use sim::harrow::proof::ReturnLight;
    let mut w = camp(Class::ShadowReaver);
    let crest = w.harrow_saddle();
    let watcher = w.harrow_witness();
    assert!(w.harrow_return_light(0).is_none());
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    at(
        &mut w,
        crest.sub(V3::new(Fx::from_int(35), Fx::ZERO, Fx::ZERO)),
    );
    assert_eq!(w.harrow_return_light(0), Some((ReturnLight::Rise, crest)));
    assert_eq!(w.harrow_proof_target(), Some(watcher));
    at(&mut w, crest.sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)));
    assert_eq!(w.harrow_return_light(0), Some((ReturnLight::Rise, crest)));
    at(&mut w, crest);
    assert_eq!(
        w.harrow_return_light(0),
        Some((ReturnLight::Hunter, watcher))
    );
    at(&mut w, watcher);
    assert!(w.harrow_return_light(0).is_none());
    press(&mut w, Travel::TAKE);
    at(&mut w, crest);
    assert!(w.harrow_return_light(0).is_none());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
}

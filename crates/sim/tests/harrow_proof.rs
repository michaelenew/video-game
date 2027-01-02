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

/// A Recruit from the summit: the Novice's wreck kit kept, the class not
/// chosen, in Harrowgate with the first hunt laid.
fn recruit() -> World {
    let mut w = World::versus_in([Class::Champion; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::NOVICE)]);
    assert_eq!(w.players[0].class, Class::Recruit);
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.players[0].class, Class::Recruit);
    assert_ne!(w.players[0].kit, Carry::GRADUATED, "the loot is kept");
    w
}

fn mark_of(w: &World, class: Class) -> V3 {
    let h = sim::harrow::camp::hunter_of(class).unwrap();
    V3::new(
        sim::arena::cm(h.mark.x),
        Fx::from_int(1),
        sim::arena::cm(h.mark.z),
    )
    .sub(w.map_origin())
}

#[test]
fn the_recruits_plate_is_lifted_and_then_handed_to_a_camp_hunter() {
    for class in sim::class::MOVERS {
        let mut w = recruit();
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
        // A restart keeps the plate, the class and the loot.
        let kit = w.players[0].kit;
        press(&mut w, Travel::RESTART);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
        assert_eq!(w.players[0].class, Class::Recruit);
        assert_eq!(w.players[0].kit, kit);
        // Nobody on the road's shoulder takes it any more: it goes to camp.
        at(&mut w, witness);
        press(&mut w, Travel::TAKE);
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowPlate);
        assert_eq!(w.players[0].class, Class::Recruit);
        assert!(w.harrow_proof_target().is_some());
        // Walk to the hunter and hand it over: the class and the notch, at once.
        let there = mark_of(&w, class);
        at(&mut w, there);
        for _ in 0..30 {
            w.advance([Input::default()]);
        }
        assert_eq!(w.at_camp_hunter(0), Some(class));
        press(&mut w, Travel::TAKE);
        assert_eq!(w.players[0].class, class);
        assert_eq!(w.became(0), Some(class));
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
        assert!(w.harrow_proof_target().is_none());
        for word in [Travel::TAKE, Travel::RESTART] {
            press(&mut w, word);
            assert!(w.first_hunt_won() && w.harrow_hunt_laid());
            assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
            assert!(w.bred.is_slain(FIRST_HUNT));
            assert_eq!(w.players[0].class, class);
            assert_eq!(w.players[0].kit, Carry::GRADUATED);
        }
    }
}

/// **The five stand on level, clear ground**: a body dropped on a mark or on
/// where its hunter stands settles where it was put, at the floor's height,
/// with bare level ground 1.5 m round it. And one mark only holds a body.
#[test]
fn the_five_hunters_stand_on_level_clear_ground_each_in_their_own_mark() {
    use sim::harrow::camp::{HUNTERS, hunter_at};
    let base = recruit();
    for h in HUNTERS {
        for (what, (x, z)) in [("mark", (h.mark.x, h.mark.z)), ("body", h.body)] {
            let mut w = base.clone();
            let put = V3::new(sim::arena::cm(x), Fx::from_int(3), sim::arena::cm(z));
            let origin = w.map_origin();
            at(&mut w, put.sub(origin));
            for _ in 0..25 {
                w.advance([Input::default()]);
            }
            let p = w.players[0].pos.add(w.map_origin());
            let off = p.sub(V3::new(sim::arena::cm(x), p.y, sim::arena::cm(z)));
            assert!(
                off.flat_len() < sim::arena::cm(5),
                "{:?} {what} is pushed",
                h.class
            );
            assert!(
                p.y.abs() < sim::arena::cm(5),
                "{:?} {what} is off the floor",
                h.class
            );
            for k in 0..8 {
                let a = k as f64 * std::f64::consts::FRAC_PI_4;
                let (px, pz) = (x + (150.0 * a.cos()) as i32, z + (150.0 * a.sin()) as i32);
                let q = V3::new(sim::arena::cm(px), Fx::from_int(6), sim::arena::cm(pz))
                    .sub(w.map_origin());
                let g = w.terrain().ground_under(q);
                assert!(
                    g.abs() < sim::arena::cm(5),
                    "{:?} {what} has a step by it",
                    h.class
                );
            }
            if what == "mark" {
                assert_eq!(hunter_at(p), Some(h.class));
            }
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
fn the_return_light_finds_the_rise_then_the_camp_hunters_without_requiring_a_waypoint() {
    use sim::harrow::proof::ReturnLight;
    let mut w = recruit();
    let crest = w.harrow_saddle();
    assert!(w.harrow_return_light(0).is_none());
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    let hunters = w.harrow_camp_hunters();
    at(
        &mut w,
        crest.sub(V3::new(Fx::from_int(35), Fx::ZERO, Fx::ZERO)),
    );
    assert_eq!(w.harrow_return_light(0), Some((ReturnLight::Rise, crest)));
    assert_eq!(w.harrow_proof_target(), Some(hunters));
    at(&mut w, crest.sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)));
    assert_eq!(w.harrow_return_light(0), Some((ReturnLight::Rise, crest)));
    at(&mut w, crest);
    assert_eq!(
        w.harrow_return_light(0),
        Some((ReturnLight::Hunter, hunters))
    );
    // The middle hunter's mark: the light is done, and the press is the choice.
    let there = mark_of(&w, Class::Elementalist);
    at(&mut w, there);
    for _ in 0..30 {
        w.advance([Input::default()]);
    }
    assert!(w.harrow_return_light(0).is_none());
    press(&mut w, Travel::TAKE);
    assert_eq!(w.players[0].class, Class::Elementalist);
    at(&mut w, crest);
    assert!(w.harrow_return_light(0).is_none());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
}

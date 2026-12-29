//! **The Harrowgate teacher** starts the chosen class's first course and
//! returns from that first course to the camp, using the existing course
//! words only on the first-hour story route.

use sim::Class;
use sim::arena::{ArenaId, cm};
use sim::fixed::Fx;
use sim::harrow::TEACHER;
use sim::input::{CourseWord, Input, Travel};
use sim::math::V3;
use sim::replay::Start;
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::targetcourses::COURSES;
use sim::underfall::camp;

fn at_teacher(w: &World) -> V3 {
    V3::new(cm(TEACHER.x), Fx::ZERO, cm(TEACHER.z)).sub(w.map_origin())
}

fn story_start(class: Class) -> World {
    story_with(class, |w| {
        w.advance([Input::default().travelling(Travel::MORPH), Input::default()])
    })
}

fn story_with(class: Class, before_climb: impl FnOnce(&mut World)) -> World {
    let mut w = Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world();
    w.advance([
        Input::default().travelling(Travel::NOVICE),
        Input::default(),
    ]);
    w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    w.players[0].kit.take(Piece::Salve).unwrap();
    before_climb(&mut w);
    let hunter = camp::hunter(class).unwrap();
    w.players[0].pos = camp::at(hunter.mark.at).sub(w.map_origin());
    let before = w.clone();
    w.advance([
        Input::default().travelling(Travel::step_up(class)),
        Input::default(),
    ]);
    let trip = camp::after_choice(&before, &w).expect("accepted summit choice");
    w.advance([Input::default().travelling(trip), Input::default()]);
    w.advance([Input::default(), Input::default()]);
    assert!(w.harrow_hunt_laid());
    assert!(w.standing_course().is_none());
    w
}

#[test]
fn teacher_starts_first_course_and_previous_returns_to_harrowgate() {
    let mut w = story_start(Class::Champion);
    w.players[0].pos = at_teacher(&w);

    let start = Input::default().travelling(Travel::course(CourseWord::Next));
    w.advance([start]);
    let first = COURSES
        .iter()
        .position(|course| course.class == Class::Champion)
        .unwrap();
    let course = w.standing_course().expect("teacher starts a course");
    assert_eq!(course.number, first);
    assert_eq!(course.course.class, Class::Champion);
    assert!(!w.bred.on, "the first hunt pauses during a lesson");

    assert_eq!(w.players[0].kit, Carry::GRADUATED);
    assert!(w.morphs[0].has);
    let class_courses: Vec<usize> = COURSES
        .iter()
        .enumerate()
        .filter_map(|(i, course)| (course.class == Class::Champion).then_some(i))
        .collect();
    for &expected in class_courses.iter().skip(1) {
        let next = Input::default().travelling(Travel::course(CourseWord::Next));
        w.advance([next]);
        assert_eq!(w.standing_course().unwrap().number, expected);
    }
    let wrap = Input::default().travelling(Travel::course(CourseWord::Next));
    w.advance([wrap]);
    assert_eq!(w.standing_course().unwrap().number, first);

    let back = Input::default().travelling(Travel::course(CourseWord::Previous));
    w.advance([back]);
    assert!(w.standing_course().is_none());
    assert_eq!(w.players[0].class, Class::Champion);
    assert_eq!(w.players[0].kit, Carry::GRADUATED);
    assert!(w.morphs[0].has);
    assert!(w.bred.on, "the first hunt resumes in the camp");
    assert!(w.harrow_hunt_laid());
}

#[test]
fn standalone_course_previous_keeps_cycling_courses() {
    let first = COURSES
        .iter()
        .position(|course| course.class == Class::Champion)
        .unwrap();
    let mut w = World::yard([Class::Champion], first);
    let back = Input::default().travelling(Travel::course(CourseWord::Previous));
    w.advance([back]);
    let course = w
        .standing_course()
        .expect("standalone course remains active");
    assert_eq!(course.number, (first + COURSES.len() - 1) % COURSES.len());
}

#[test]
fn defeat_and_backspace_return_each_class_to_the_camp_road() {
    for class in sim::class::MOVERS {
        let mut w = story_start(class);
        let arrival = w.players[0].pos;
        w.players[0].health = 0;
        for input in [Travel::NONE, Travel::RESTART] {
            w.advance([Input::default().travelling(input)]);
            assert!(
                w.standing_course().is_none(),
                "death is not a course selection"
            );
            assert!(w.harrow_hunt_laid() && w.bred.on && !w.first_hunt_won());
            assert_eq!(w.players[0].pos.sub(arrival).flat_len(), Fx::ZERO);
            assert_eq!(w.players[0].health, w.players[0].full_health());
            assert_eq!(w.players[0].class, class);
            assert_eq!(w.players[0].kit, Carry::GRADUATED);
            assert!(w.morphs[0].has);
        }
    }
}

#[test]
fn backspace_keeps_a_hunt_won_and_retries_a_lesson_in_place() {
    let mut w = story_start(Class::ShadowReaver);
    w.bred.first_hunt = sim::breed::world::FirstHunt::HarrowWon;
    w.advance([Input::default().travelling(Travel::RESTART)]);
    assert!(w.first_hunt_won());
    w.players[0].pos = at_teacher(&w);
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    let number = w.standing_course().unwrap().number;
    w.advance([Input::default().travelling(Travel::RESTART)]);
    assert_eq!(w.standing_course().unwrap().number, number);
    assert!(w.first_hunt_won());
}

#[test]
fn a_reloaded_character_retries_with_the_same_companion_and_bag() {
    use sim::{morph_seat::WRECK, replay::Camp};
    for class in sim::class::MOVERS {
        let mut first = story_start(class);
        let meal = WRECK[4];
        assert!(first.morphs[0].put(meal));
        first.advance([Input::default().travelling(Travel::feed(meal))]);
        assert_eq!(first.morphs[0].meals, 1);
        assert!(first.morphs[0].put(WRECK[5]));
        let saved = Camp::arrival(&first, &[meal]).unwrap().to_line();
        let mut w = sim::replay::Start::parse(&saved).unwrap().world();
        let arrival = w.players[0].pos;
        w.players[0].health = 0;
        for word in [Travel::NONE, Travel::RESTART] {
            w.advance([Input::default().travelling(word)]);
            assert_eq!(w.players[0].pos.sub(arrival).flat_len(), Fx::ZERO);
            assert_eq!(w.players[0].class, class);
            assert_eq!(w.players[0].kit, Carry::GRADUATED);
            assert!(w.harrow_hunt_laid() && w.standing_course().is_none());
            assert_eq!(w.morphs[0].morph, first.morphs[0].morph);
            assert_eq!(w.morphs[0].bag, first.morphs[0].bag);
            assert_eq!(w.morphs[0].meals, 1);
        }
    }
}

#[test]
fn the_loose_plate_carried_plate_and_notch_survive_reloading_in_order() {
    use sim::{
        breed::world::FirstHunt::*,
        morph_seat::WRECK,
        replay::{Camp, Tape, Unfed},
    };
    let mut w = story_start(Class::BloodMage);
    assert!(w.morphs[0].put(WRECK[4]));
    let mut saved = Camp::arrival(&w, &[]).expect("fresh camp");
    let original = saved.to_line();
    assert!(
        original.ends_with(".0"),
        "existing fresh saves have no suffix"
    );
    assert!(Start::parse(&format!("{original}.unknown")).is_err());
    assert!(!Camp::record_hunt(&mut saved, &w));
    for (state, label) in [
        (HarrowWon, ".won"),
        (HarrowPlate, ".plate"),
        (HarrowNotched, ".notched"),
    ] {
        w.bred.first_hunt = state;
        assert!(Camp::record_hunt(&mut saved, &w));
        assert!(!Camp::record_hunt(&mut saved, &w));
        assert_eq!(saved.to_line(), format!("{original}{label}"));
        saved = Start::parse(&saved.to_line()).unwrap();
        let mut back = saved.world();
        assert_eq!(back.bred.first_hunt, state);
        assert!(back.first_hunt_won());
        assert_eq!(back.morphs[0].bag, w.morphs[0].bag);
        let mut tape = Tape::begin(&back, "reward");
        tape.start = saved;
        let restart = [Input::default().travelling(Travel::RESTART)];
        tape.record(back.frame, restart);
        back.advance(restart);
        tape.finish(&back);
        let tape = Tape::from_text(&tape.to_text()).unwrap();
        let played = tape.play(&mut Unfed, |_, _, _| {}).unwrap();
        assert_eq!(tape.matched(&played), Some(true));
        assert_eq!(played.bred.first_hunt, state);
        assert!(!Camp::record_hunt(
            &mut saved,
            &Start::parse(&original).unwrap().world()
        ));
    }
}

#[test]
fn the_recruit_may_leave_alone_or_reach_for_the_unformed_morph() {
    use sim::{breed::morph::Morph, morph_seat::WRECK, replay::Camp};
    for mode in 0..3 {
        let mut meals = Vec::new();
        let w = story_with(Class::Champion, |w| {
            let ask = |w: &mut World| {
                w.advance([
                    Input::default().travelling(Travel::BEFRIEND),
                    Input::default(),
                ])
            };
            ask(w);
            assert!(!w.morphs[0].has);
            let at = w.waiting_morph(0).unwrap();
            w.players[0].pos = at.add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO));
            assert!(!w.can_befriend(0));
            w.players[0].pos = at;
            w.advance([Input::default(); 2]);
            assert!(w.can_befriend(0));
            assert!(!w.morphs[0].has);
            if mode == 0 {
                return;
            }
            ask(w);
            assert!(w.morphs[0].has);
            assert_eq!(w.morphs[0].morph.of, Morph::UNFORMED);
            assert!(!w.can_befriend(0));
            if mode == 2 {
                let item = WRECK[0];
                w.players[0].pos = sim::underfall::wreck::parts()[0].sub(w.map_origin());
                for word in [Travel::TAKE, Travel::feed(item), Travel::BEFRIEND] {
                    w.advance([Input::default().travelling(word), Input::default()]);
                }
                assert_eq!(w.morphs[0].meals, 1);
                assert_ne!(w.morphs[0].morph.of, Morph::UNFORMED);
                meals.push(item);
            }
        });
        assert_eq!(w.morphs[0].has, mode != 0);
        assert!(w.waiting_morph(0).is_none());
        let text = Camp::arrival(&w, &meals).unwrap().to_line();
        let mut back = Start::parse(&text).unwrap().world();
        back.advance([
            Input::default().travelling(Travel::RESTART),
            Input::default(),
        ]);
        assert_eq!(back.morphs[0].has, mode != 0);
        assert_eq!(back.morphs[0].morph, w.morphs[0].morph);
    }
}

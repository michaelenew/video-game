//! **The Harrowgate teacher** starts the chosen class's first course and
//! returns from that first course to the camp, using the existing course
//! words only on the first-hour story route.

use sim::Class;
use sim::arena::{ArenaId, cm};
use sim::breed::world::FirstHunt;
use sim::fixed::Fx;
use sim::harrow::TEACHER;
use sim::harrow::camp::hunter_of;
use sim::input::{CourseWord, Input, Travel};
use sim::math::V3;
use sim::replay::Start;
use sim::salvage::{Carry, Piece, Weapon};
use sim::state::{MAX_PLAYERS, World};
use sim::targetcourses::COURSES;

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
    // The summit: the Recruit goes to Harrowgate as it is, and hunts there.
    w.advance([
        Input::default().travelling(Travel::arena(ArenaId::YARD)),
        Input::default(),
    ]);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.players[0].class, Class::Recruit);
    // The plate in hand, handed to the class's hunter: one press (the hunt's
    // own kill is staged, `harrow_proof.rs` walks the whole of it).
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    let hunter = hunter_of(class).unwrap();
    w.players[0].pos =
        V3::new(cm(hunter.mark.x), Fx::from_int(1), cm(hunter.mark.z)).sub(w.map_origin());
    for _ in 0..30 {
        w.advance([Input::default(), Input::default()]);
    }
    w.advance([Input::default().travelling(Travel::TAKE), Input::default()]);
    assert_eq!(w.players[0].class, class);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
    // Back on the camp road, a graduate, for the lessons: the lesson tests
    // below run on a fresh camp (the hunt's proof is staged back to laid).
    w.advance([Input::default().travelling(Travel::RESTART)]);
    w.bred.first_hunt = FirstHunt::HarrowLaid;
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
    assert_eq!(sim::targets::steps_to_camp(&w), Some(1));
    for (index, &expected) in class_courses.iter().enumerate().skip(1) {
        let next = Input::default().travelling(Travel::course(CourseWord::Next));
        w.advance([next]);
        assert_eq!(w.standing_course().unwrap().number, expected);
        assert_eq!(sim::targets::steps_to_camp(&w), Some(index + 1));
        let mut retrace = w.clone();
        for left in (1..=index + 1).rev() {
            assert_eq!(sim::targets::steps_to_camp(&retrace), Some(left));
            retrace.advance([Input::default().travelling(Travel::course(CourseWord::Previous))]);
        }
        assert!(retrace.standing_course().is_none());
        assert_eq!(sim::targets::steps_to_camp(&retrace), None);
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
fn the_teacher_starts_a_recruit_on_first_cuts_and_previous_returns_it_still_a_recruit() {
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
    // The wreck's spear, as the Recruit reaches the camp.
    w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    w.advance([
        Input::default().travelling(Travel::arena(ArenaId::YARD)),
        Input::default(),
    ]);
    assert_eq!(w.players[0].class, Class::Recruit);
    assert!(
        sim::targets::has_lesson(&w, 0),
        "the teacher has the Recruit's"
    );
    let kit = w.players[0].kit;

    // Away from the teacher's mark, X does nothing.
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    assert!(w.standing_course().is_none());

    w.players[0].pos = at_teacher(&w);
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    let now = w
        .standing_course()
        .expect("X at the teacher starts a course");
    assert_eq!(now.course.slug, "first_cuts");
    assert_eq!(now.course.class, Class::Recruit);
    assert_eq!(w.players[0].class, Class::Recruit, "still a Recruit");
    assert_eq!(w.players[0].kit, kit, "the spear is kept");
    assert!(!w.bred.on, "the first hunt pauses during a lesson");
    assert_eq!(sim::targets::steps_to_camp(&w), Some(1));

    // The next course word, as every class with several courses has it, is
    // the Recruit's second, `up`; the one before is `first_cuts` again, and
    // one more goes home. (No menu: the same two words.)
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    let second = w.standing_course().expect("the next course");
    assert_eq!(second.course.slug, "up");
    assert_eq!(second.course.class, Class::Recruit);
    assert_eq!(sim::targets::steps_to_camp(&w), Some(2));
    assert_eq!(w.players[0].kit, kit, "the spear is kept");
    w.advance([Input::default().travelling(Travel::course(CourseWord::Previous))]);
    assert_eq!(w.standing_course().unwrap().course.slug, "first_cuts");
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
    assert_eq!(
        w.standing_course().unwrap().course.slug,
        "first_cuts",
        "the Recruit's courses wrap round"
    );

    // Shift+X, from the first course, goes home.
    w.advance([Input::default().travelling(Travel::course(CourseWord::Previous))]);
    assert!(w.standing_course().is_none());
    assert_eq!(w.players[0].class, Class::Recruit);
    assert_eq!(w.players[0].kit, kit);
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
    assert_eq!(sim::targets::steps_to_camp(&w), None);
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
    assert_eq!(Camp::record(&mut saved, &w, &[]), Some(false));
    for (state, label) in [
        (HarrowWon, ".won"),
        (HarrowPlate, ".plate"),
        (HarrowNotched, ".notched"),
    ] {
        w.bred.first_hunt = state;
        assert_eq!(Camp::record(&mut saved, &w, &[]), Some(true));
        assert_eq!(Camp::record(&mut saved, &w, &[]), Some(false));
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
        assert_eq!(
            Camp::record(&mut saved, &Start::parse(&original).unwrap().world(), &[]),
            None
        );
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

#[test]
fn the_recipe_and_remaining_parts_survive_separate_rests_between_hunt_milestones() {
    use sim::{
        breed::world::FirstHunt::*,
        morph_seat::WRECK,
        replay::{Camp, Scene, Tape, Unfed},
    };
    let mut w = story_start(Class::Champion);
    let mut save = Camp::arrival(&w, &[]).unwrap();
    for i in 0..12 {
        let item = WRECK[i % WRECK.len()];
        let m = &mut w.morphs[0];
        assert!(m.put(item));
        if i == 0 {
            assert!(m.put(WRECK[5]));
        }
        let Some(Scene::Harrow(camp)) = save.scene else {
            panic!()
        };
        let mut meals: Vec<_> = camp.meals().collect();
        // A pickup must survive even if neither proof nor growth changed.
        assert_eq!(Camp::record(&mut save, &w, &meals), Some(true));
        save = Start::parse(&save.to_line()).unwrap();
        let mut fed = save.world();
        assert_eq!(fed.morphs[0].bag, w.morphs[0].bag);
        let mut tape = Tape::begin(&fed, "feed");
        tape.start = save;
        let input = [Input::default().travelling(Travel::feed(item))];
        tape.record(fed.frame, input);
        fed.advance(input);
        tape.finish(&fed);
        meals.push(item);
        assert_eq!(fed.morphs[0].items().collect::<Vec<_>>(), [WRECK[5]]);
        assert!(fed.morphs[0].lent.is_some());
        let replay = Tape::from_text(&tape.to_text()).unwrap();
        assert_eq!(
            replay.matched(&replay.play(&mut Unfed, |_, _, _| {}).unwrap()),
            Some(true)
        );
        // Proof can advance in the same render frame as a change to the bag.
        fed.bred.first_hunt = match i {
            0..=4 => HarrowLaid,
            5..=7 => HarrowWon,
            8 => HarrowPlate,
            _ => HarrowNotched,
        };
        let prior = save;
        assert_eq!(Camp::record(&mut save, &fed, &meals[..i]), None);
        assert_eq!(save, prior);
        assert_eq!(Camp::record(&mut save, &fed, &meals), Some(true));
        let text = save.to_line();
        assert_eq!(text.contains(".more."), i >= 8);
        save = Start::parse(&text).unwrap();
        let Some(Scene::Harrow(camp)) = save.scene else {
            panic!()
        };
        assert!(camp.meals().eq(meals.iter().copied()));
        w = save.world();
        assert_eq!(w.bred.first_hunt, fed.bred.first_hunt);
        assert_eq!(w.morphs[0].morph, fed.morphs[0].morph);
        assert_eq!(w.morphs[0].eaten, fed.morphs[0].eaten);
        assert_eq!(w.morphs[0].bag, fed.morphs[0].bag);
        assert!(w.morphs[0].lent.is_none());
        assert_eq!(Camp::record(&mut save, &w, &meals), Some(false));
        assert_eq!(Camp::record(&mut save, &prior.world(), &meals[..i]), None);
        assert_eq!(save.to_line(), text);
    }
}

#[test]
fn bad_food_missing_slots_and_a_truncated_history_cannot_load() {
    use sim::{keep::Item, morph_seat::WRECK, replay::Camp, species::SpeciesId};
    let mut w = story_start(Class::Champion);
    let empty = Camp::arrival(&w, &[]).unwrap().to_line();
    let good = Travel::feed(WRECK[0]).0;
    let egg = Travel::feed(Item::Egg(SpeciesId::GNAWERS)).0;
    let root = empty.strip_suffix(".0.0").unwrap();
    for bad in [
        format!("{root}.0.{good}"),
        format!("{root}.{egg}.0"),
        format!("{root}.{good}.0.alone"),
        format!("{root}.65536.0"),
        format!("{empty}.more.1.{good}"),
        empty.replace("harrow-0.", "harrow-255."),
    ] {
        assert!(Start::parse(&bad).is_err(), "{bad}");
    }
    let meal = WRECK[0];
    for _ in 0..9 {
        assert!(w.morphs[0].put(meal));
        w.advance([Input::default().travelling(Travel::feed(meal))]);
    }
    let save = Camp::arrival(&w, &[meal; 9]).unwrap().to_line();
    let prefix = save.split_once(".more.").unwrap().0;
    for tail in ["", "1", "1.0", "2.123", "0", "999999999", "1.65536"] {
        assert!(Start::parse(&format!("{prefix}.more.{tail}")).is_err());
    }
}

#[test]
fn consecutive_meals_between_saves_count_once_and_a_full_recipe_is_never_truncated() {
    use sim::{
        morph_seat::{MorphSeat, WRECK},
        replay::{Camp, Scene},
    };
    let mut w = story_start(Class::Champion);
    w.morphs[0] = MorphSeat::unformed(0);
    let mut save = Camp::arrival(&w, &[]).unwrap();
    assert!(save.to_line().ends_with(".wreck"));
    let mut meals = vec![];
    for meal in [WRECK[4], WRECK[5]] {
        assert!(w.put_in_bag(0, meal));
        w.advance([Input::default().travelling(Travel::feed(meal))]);
        meals.push(meal);
    }
    assert_eq!(Camp::record(&mut save, &w, &meals), Some(true));
    w = Start::parse(&save.to_line()).unwrap().world();
    assert_eq!(w.morphs[0].meals, 2);
    assert_eq!(w.morphs[0].items().count(), 0);
    for i in 2..=80 {
        let item = WRECK[i % WRECK.len()];
        assert!(w.put_in_bag(0, item));
        w.morphs[0].eat_slot(0, 0).unwrap();
        meals.push(item);
        if i == 79 {
            assert_eq!(Camp::record(&mut save, &w, &meals), Some(true));
            save = Start::parse(&save.to_line()).unwrap();
            let Some(Scene::Harrow(camp)) = save.scene else {
                panic!()
            };
            assert!(camp.meals().eq(meals.iter().copied()));
            assert_eq!(save.world().morphs[0].morph, w.morphs[0].morph);
        }
    }
    let prior = save;
    assert_eq!(Camp::record(&mut save, &w, &meals), None);
    assert_eq!(save, prior);
}

/// **A reload with the plate already held still ends at the camp's hunters**:
/// the Recruit is saved as one (its wreck loot is not saved), comes back with
/// the plate, and handing it to a hunter moves the save on to the class.
#[test]
fn a_recruit_reloaded_holding_the_plate_still_ends_at_the_camp_hunters() {
    use sim::{replay::Camp, salvage::Carry};
    for class in sim::class::MOVERS {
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
        w.advance([
            Input::default().travelling(Travel::arena(ArenaId::YARD)),
            Input::default(),
        ]);
        let mut saved = Camp::arrival(&w, &[]).expect("a Recruit's camp is kept");
        assert_eq!(saved.classes[0], Class::Recruit);
        for state in [FirstHunt::HarrowWon, FirstHunt::HarrowPlate] {
            w.bred.first_hunt = state;
            assert_eq!(Camp::record(&mut saved, &w, &[]), Some(true));
            saved = Start::parse(&saved.to_line()).unwrap();
        }
        assert!(saved.to_line().ends_with(".plate"));
        let mut back = saved.world();
        assert_eq!(back.players[0].class, Class::Recruit);
        assert_eq!(back.bred.first_hunt, FirstHunt::HarrowPlate);
        // A restart keeps the plate; the hunters are still where it goes.
        back.advance([Input::default().travelling(Travel::RESTART)]);
        assert_eq!(back.bred.first_hunt, FirstHunt::HarrowPlate);
        let h = hunter_of(class).unwrap();
        back.players[0].pos =
            V3::new(cm(h.mark.x), Fx::from_int(1), cm(h.mark.z)).sub(back.map_origin());
        for _ in 0..30 {
            back.advance([Input::default()]);
        }
        let mut twin = back.clone();
        let take = [Input::default().travelling(Travel::TAKE)];
        back.advance(take);
        twin.advance(take);
        assert_eq!(
            back.checksum(),
            twin.checksum(),
            "the same press, the same world"
        );
        assert_eq!(back.players[0].class, class);
        assert_eq!(back.players[0].kit, Carry::GRADUATED);
        assert_eq!(back.bred.first_hunt, FirstHunt::HarrowNotched);
        assert_eq!(Camp::record(&mut saved, &back, &[]), Some(true));
        assert_eq!(saved.classes[0], class);
        let again = Start::parse(&saved.to_line()).unwrap().world();
        assert_eq!(again.players[0].class, class);
        assert_eq!(again.bred.first_hunt, FirstHunt::HarrowNotched);
    }
}

/// The advancement at a camp hunter, and then -- with no restart, no reload
/// -- the teacher, as the new class (the blind walk: "the teacher at the
/// marker taught nothing").
fn just_advanced(class: Class) -> World {
    let mut w = story_with(class, |_| {});
    // `story_with` goes back to the camp road; do it again from the notch.
    w.bred.first_hunt = FirstHunt::HarrowPlate;
    w.players[0].class = Class::Recruit;
    let hunter = hunter_of(class).unwrap();
    w.players[0].pos =
        V3::new(cm(hunter.mark.x), Fx::from_int(1), cm(hunter.mark.z)).sub(w.map_origin());
    for _ in 0..30 {
        w.advance([Input::default(), Input::default()]);
    }
    w.advance([Input::default().travelling(Travel::TAKE), Input::default()]);
    assert_eq!(w.players[0].class, class);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
    w
}

#[test]
fn the_teacher_teaches_the_new_class_right_after_the_advancement() {
    for class in sim::class::MOVERS {
        let mut w = just_advanced(class);
        // Wait out the flash, as a player does.
        for _ in 0..200 {
            w.advance([Input::default(), Input::default()]);
        }
        assert!(w.becoming(0).is_none());
        w.players[0].pos = at_teacher(&w);
        assert!(sim::targets::near_teacher(&w, 0), "{class:?}");
        w.advance([Input::default().travelling(Travel::course(CourseWord::Next))]);
        let now = w
            .standing_course()
            .unwrap_or_else(|| panic!("{class:?}: no lesson"));
        assert_eq!(now.course.class, class);
        assert_eq!(
            now.number,
            COURSES.iter().position(|c| c.class == class).unwrap()
        );
    }
}

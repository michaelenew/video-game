//! The camp starts tools use (`sim::harrow::start`).

use sim::breed::world::FirstHunt;
use sim::class::MOVERS;
use sim::harrow::start::{recruit_camp_start, recruit_with_plate_start};
use sim::input::Travel;
use sim::{Class, Input};

fn take() -> [Input; 2] {
    [Input::default().travelling(Travel::TAKE), Input::default()]
}

#[test]
fn the_camp_start_is_a_recruit_with_the_hunt_laid_and_is_deterministic() {
    let s = recruit_camp_start();
    let (a, b) = (s.world(), s.world());
    assert_eq!(a.state_checksum(), b.state_checksum());
    assert_eq!(
        a.state_checksum(),
        recruit_camp_start().world().state_checksum()
    );
    assert_eq!(a.players[0].class, Class::Recruit);
    assert!(a.harrow_hunt_laid());
    assert_ne!(a.bred.first_hunt, FirstHunt::HarrowPlate);
    assert_eq!(a.at_camp_hunter(0), None);
}

#[test]
fn the_plate_start_advances_to_its_class_and_no_other() {
    for to in MOVERS {
        let s = recruit_with_plate_start(to);
        assert_eq!(
            s.world().state_checksum(),
            recruit_with_plate_start(to).world().state_checksum()
        );
        let mut w = s.world();
        assert_eq!(w.players[0].class, Class::Recruit);
        assert_eq!(w.at_camp_hunter(0), Some(to));
        for other in MOVERS.into_iter().filter(|c| *c != to) {
            assert!(!w.clone().advance_class(0, other), "{other:?}");
        }
        w.advance(take());
        assert_eq!(w.players[0].class, to);
        assert_eq!(w.became(0), Some(to), "the flash");
        assert_eq!(w.bred.first_hunt, FirstHunt::HarrowNotched);
    }
}

#[test]
fn the_mark_survives_a_start_line() {
    for to in MOVERS {
        let s = recruit_with_plate_start(to);
        let back = sim::replay::Start::parse(&s.to_line()).expect("parses");
        assert_eq!(back, s, "{}", s.to_line());
    }
}

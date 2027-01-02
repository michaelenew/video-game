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

mod kit {
    use sim::harrow::start::{recruit_camp_start, recruit_camp_start_bare};
    use sim::replay::{Camp, Start};
    use sim::salvage::{Armour, Carry, Piece, Weapon};

    #[test]
    fn the_camp_start_holds_the_spear_and_a_reload_keeps_it() {
        let s = recruit_camp_start();
        assert_eq!(s.world().players[0].kit.weapon(), Some(Weapon::Spear));
        assert_eq!(
            recruit_camp_start_bare().world().players[0].kit,
            Carry::NONE
        );
        let back = Start::parse(&s.to_line()).expect("parses");
        assert_eq!(back, s, "{}", s.to_line());
        assert_eq!(back.world().players[0].kit.weapon(), Some(Weapon::Spear));
        assert_eq!(back.world().state_checksum(), s.world().state_checksum());
    }

    #[test]
    fn a_full_kit_round_trips_with_its_wear() {
        let mut w = recruit_camp_start().world();
        let k = &mut w.players[0].kit;
        k.take(Piece::Weapon(Weapon::Maul)).unwrap();
        k.take(Piece::Armour(Armour::Mail)).unwrap();
        k.take(Piece::Salve).unwrap();
        k.take(Piece::Salve).unwrap();
        k.turn(30);
        let want = *k;
        let start = Camp::arrival(&w, &[]).unwrap();
        let line = start.to_line();
        assert!(line.contains(".kit") && line.contains(".wear"), "{line}");
        let got = Start::parse(&line).expect("parses").world().players[0].kit;
        assert_eq!(got.weapon(), Some(Weapon::Maul));
        assert_eq!(got.armour(), Some(Armour::Mail));
        assert_eq!(got.salves(), 2);
        assert_eq!(got.turned(), want.turned());
        assert!(got.turned() > 0);
    }

    #[test]
    fn an_old_line_loads_bare_and_a_bad_kit_is_refused() {
        let line = recruit_camp_start_bare().to_line();
        assert!(!line.contains(".kit"), "{line}");
        assert_eq!(
            Start::parse(&line).unwrap().world().players[0].kit,
            Carry::NONE
        );
        let armed = recruit_camp_start().to_line();
        // The graduate's weapon code, and wear with no armour, are not kits.
        assert!(Start::parse(&armed.replace(".kit1", ".kit3")).is_err());
        assert!(Start::parse(&format!("{armed}.wear9")).is_err());
        assert!(Start::parse(&armed.replace(".kit1", ".kit255")).is_err());
    }

    #[test]
    fn a_graduates_kit_is_the_mark_and_a_new_pick_up_is_recorded() {
        let mut w = recruit_camp_start_bare().world();
        let mut save = Camp::arrival(&w, &[]).unwrap();
        assert_eq!(Camp::record(&mut save, &w, &[]), Some(false));
        w.players[0].kit.take(Piece::Salve).unwrap();
        assert_eq!(Camp::record(&mut save, &w, &[]), Some(true));
        assert_eq!(save.world().players[0].kit.salves(), 1);
        let to = sim::class::MOVERS[0];
        let mut g = sim::harrow::start::recruit_with_plate_start(to).world();
        g.advance([
            sim::Input::default().travelling(sim::input::Travel::TAKE),
            sim::Input::default(),
        ]);
        assert_eq!(g.players[0].class, to);
        let s = Camp::arrival(&g, &[]).unwrap();
        assert!(!s.to_line().contains(".kit"));
        assert_eq!(s.world().players[0].kit, Carry::GRADUATED);
    }
}

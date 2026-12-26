//! Nothing is said of a part or a piece that has not been on the screen.

use play::Session;
use sim::breed::cross::TrophyKind;
use sim::fixed::Fx;
use sim::keep::{Item, Lying};
use sim::math::V3;
use sim::species::SpeciesId;

/// A talon `dx`, `dz` metres from the Novice.
fn lay_talon(s: &mut Session, dx: i32, dz: i32) {
    let me = s.world().players[0].pos;
    let at = V3::new(me.x.add(Fx::from_int(dx)), me.y, me.z.add(Fx::from_int(dz)));
    s.world_mut().loose[7] = Some(Lying {
        item: Item::Trophy(TrophyKind::Talon, SpeciesId::LAKESTILTS),
        at,
        since: 0,
    });
}

/// An unseen part, near or far, answers as a name that is nothing does.
#[test]
fn an_unseen_part_is_as_a_name_that_is_nothing() {
    for start in ["start underfall morph", "start underfall novice morph"] {
        let answer = |gap: Option<i32>, name: &str| {
            let mut s = Session::new();
            s.run(&format!("{start}; look 0; step 30"));
            // Behind the look.
            if let Some(gap) = gap {
                lay_talon(&mut s, -gap, 0);
            }
            let r = s.run(&format!("take {name}"));
            let line = r
                .lines()
                .find(|l| l.starts_with("error"))
                .map(str::to_string);
            line.unwrap_or(r).replace(name, "X")
        };
        let nothing = answer(None, "unicorn");
        for gap in [20, 45] {
            assert_eq!(answer(Some(gap), "talon"), nothing, "{start} {gap}");
        }
    }
}

#[test]
fn the_wreck_line_counts_nothing() {
    let mut s = Session::new();
    s.run("start underfall novice; look 0; step 30");
    let r = s.run("obs");
    let line = r
        .lines()
        .find(|l| l.starts_with("wreck "))
        .expect("a wreck line");
    assert!(line.ends_with("things lie about it out of sight"), "{line}");
}

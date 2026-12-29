//! Exercise the recorded attack on the upper map, including replay from disk.
use sim::{
    World,
    breed::quarry::{self, Doing, Tail},
    cart::IronState,
    fixed::Fx,
    heave::BODY_LINE,
    input::{CrewWord, Travel},
    math::wide_flat_dist,
    replay::{Tape, Unfed},
    scene::{Crew, DACE, SHOWN},
    underfall::bowl,
};

#[test]
fn hunt_in_the_bowl() {
    let mut w = World::bowl_intro(SHOWN);
    let mut tape = Tape::begin(&w, "bowl");
    let mut crew = Crew::new();
    let root = w.bred.live[0].pos();
    assert_eq!(root.x, Fx::ratio(bowl::TAIL.0, 100));
    assert_eq!(root.z, Fx::ratio(bowl::TAIL.1, 100));
    assert!(w.terrain().on_upper(w.players[0].pos));
    assert!(w.roof_intact());
    let (x, z) = bowl::BODY[0];
    let mouth = sim::V3::new(Fx::ratio(x, 100), Fx::from_int(190), Fx::ratio(z, 100));
    assert!(w.terrain().on_upper(mouth));

    let mut ran = false;
    let mut all_aboard = false;
    let mut cut = false;
    let mut escaped: Option<Box<World>> = None;
    let mut free = false;
    for _ in 0..4500 {
        let commands = crew.inputs(&w);
        tape.record(w.frame, commands);
        let l = &w.bred.live[0];
        let before = l.pos();
        let impact = Tail::of(l).beating() == Some(quarry::lands_at());
        let intact = w.roof_intact();
        w.advance(commands);
        let after = w.bred.live[0].pos();
        // A root must swim back to its line, and descend into the breach.
        // Neither transition may jump to a distant target in a single tick.
        assert!(
            wide_flat_dist(before, after) < Fx::ONE,
            "horizontal jump at {}",
            w.frame
        );
        assert!(
            after.y.sub(before.y).abs() < Fx::ONE,
            "vertical jump at {}",
            w.frame
        );
        ran |= Tail::of(&w.bred.live[0]).doing() == Doing::Run;
        all_aboard |= w.cart.lashed == u8::MAX;
        if intact && !w.roof_intact() {
            assert!(impact && ran && all_aboard);
            assert_eq!(w.heave.line, BODY_LINE);
            assert!(!w.terrain().on_upper(mouth));
            println!("Roof opens at frame {}", w.frame);
            escaped = Some(Box::new(w.clone()));
            continue;
        }
        if let Some(other) = &mut escaped {
            // The nearer Dace tries the second drum too. Only an ordinary
            // input differs. If both lines go, does the cart still fall?
            let mut save = commands;
            save[DACE].travel = Travel::crew(CrewWord::CutTwo);
            other.advance(save);
            free |= other.cart.irons.iter().all(|i| i.state == IronState::Cut);
            cut |= w.cart.irons[0].state == IronState::Cut
                && matches!(w.cart.irons[1].state, IronState::Fast | IronState::Taut);
            if w.into_the_pit() {
                break;
            }
        }
    }
    tape.finish(&w);
    let text = tape.to_text();
    if let Some(path) = std::env::var_os("BOWL_TAPE") {
        std::fs::write(path, &text).unwrap();
    }
    let other = escaped.expect("no collapse");
    println!(
        "frame {} cart {:?} Recruit {:?} released cart {:?} cut={cut} free={free}",
        w.frame, w.cart.pos, w.players[0].pos, other.cart.pos
    );
    assert!(cut && free);
    assert!(w.into_the_pit() && !other.into_the_pit());
    assert!(w.heave.head() > Fx::from_int(100));
    let restored = Tape::from_text(&text).unwrap();
    let end = restored.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(restored.matched(&end), Some(true));
    assert!(end.into_the_pit());
}

//! **The chain jump's Space key is lit exactly while a press counts**: along
//! the good run's ride, on every frame the world is forked, Space is pressed in
//! one fork, and the press must bank a jump in exactly the frames the key is lit
//! (`sim::dual::jump_window_open`, which the jump itself banks by).

use sim::class::Mechanic;
use sim::input::Input;

fn banked(w: &sim::World) -> bool {
    matches!(
        w.players[0].mechanic,
        Mechanic::Meter {
            dash_jump: true,
            ..
        }
    )
}

#[test]
fn a_press_counts_exactly_when_the_tile_is_lit() {
    let n = sim::targets::named("chain_jump").unwrap();
    let c = sim::targets::course(n);
    let mut w = sim::World::yard([c.class], n);
    let mut runner = hunt::course::Runner::new(0, hunt::course::Skill::Good);
    let (mut lit_frames, mut counted_frames, mut rides) = (0, 0, 0);
    for _ in 0..700 {
        // The script's own jump is left out during the ride, so nothing is
        // banked before the fork.
        let mut input = runner.input(&w);
        if w.players[0].haul > 0 {
            input.bits &= !Input::SPACE;
        }
        if w.players[0].haul > 0 {
            rides += 1;
            let lit = sim::dual::jump_window_open(&w.players[0]);
            // The same frame's input, with Space pressed fresh and nothing held
            // that could bank it anyway.
            let mut pressed = input;
            pressed.bits |= Input::SPACE;
            let control = input;
            let mut a = w.clone();
            let mut b = w.clone();
            a.advance([pressed]);
            b.advance([control]);
            let counted = banked(&a)
                || a.players[0].vel.y.raw() > b.players[0].vel.y.raw() + Fx::from_int(5).raw();
            assert_eq!(
                lit,
                counted,
                "frame {}: haul {} lit {lit} but a press {}",
                w.frame,
                w.players[0].haul,
                if counted { "counts" } else { "does not count" }
            );
            lit_frames += lit as u32;
            counted_frames += counted as u32;
        }
        w.advance([input]);
    }
    assert!(rides > 6, "the good run rides");
    assert_eq!(lit_frames, counted_frames);
    assert!(
        lit_frames >= 6,
        "the window is open for {lit_frames} frames"
    );
}

use sim::Fx;

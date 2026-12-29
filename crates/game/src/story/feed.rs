//! Reproduce the recording driver's inputs. The two offline intro recorders
//! used World::advance without a regional feed. Game saves and other replays
//! use the ledger even if they started on the same map.
use sim::{
    Input, World,
    replay::{Scene, Tape},
    state::MAX_PLAYERS,
};

pub fn advance(
    cur: &mut World,
    ledger: &regions::Ledger,
    tape: Option<&Tape>,
    inputs: [Input; MAX_PLAYERS],
) {
    if tape.is_some_and(|t| {
        t.online.is_none()
            && matches!(
                (t.build.as_str(), t.start.scene),
                ("column", Some(Scene::Column | Scene::Approach))
                    | ("bowl", Some(Scene::Opening(_)))
            )
    }) {
        cur.advance(inputs);
    } else {
        ledger.advance(cur, inputs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_driver_reaches_both_transitions() {
        for text in [
            include_str!("../../../../docs/world/intro/scene/column.replay"),
            include_str!("../../../../docs/world/intro/scene/bowl.replay"),
        ] {
            let tape = Tape::from_text(text).unwrap();
            let mut w = tape.world().unwrap();
            let mut ledger = regions::Ledger::for_tape(&tape, &w, false);
            assert!(tape.events.is_empty());
            for &inputs in &tape.frames {
                ledger.tick();
                assert!(ledger.may_advance(w.frame + 1));
                ledger.record(&w, inputs);
                advance(&mut w, &ledger, Some(&tape), inputs);
                ledger.confirm_through(w.frame, &w);
            }
            assert_eq!(tape.matched(&w), Some(true), "{}", tape.build);
            if matches!(tape.start.scene, Some(Scene::Column | Scene::Approach)) {
                assert!(sim::scene::column::arrived(&w));
            } else {
                assert!(w.into_the_pit());
            }
            println!(
                "{} • {} ticks through local playback • checksum and transition passed",
                tape.build, w.frame
            );
        }
    }
}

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
        let mut client = crate::Sim::default();
        let mut look = crate::Look::default();
        crate::story::begin(&mut client, &mut look);
        for expected in ["column", "bowl"] {
            assert!(crate::story::active(&client));
            let playback = client.playing.as_mut().unwrap();
            let tape = &playback.tape;
            assert_eq!(tape.build, expected);
            assert_eq!(crate::stream::lower_line(&client.cur), 0);
            assert!(tape.events.is_empty());
            let w = &mut client.cur;
            let ledger = &mut client.ledger;
            for &inputs in &tape.frames {
                ledger.tick();
                assert!(ledger.may_advance(w.frame + 1));
                ledger.record(w, inputs);
                playback.at += 1;
                advance(w, ledger, Some(tape), inputs);
                client.furrow.record(w);
                ledger.confirm_through(w.frame, w);
            }
            assert_eq!(tape.matched(w), Some(true), "{}", tape.build);
            assert_eq!(crate::stream::lower_line(w), 0);
            if expected == "column" {
                assert!(sim::scene::column::arrived(w));
            } else {
                assert!(w.into_the_pit());
            }
            assert!(crate::story::eye(&client).is_some());
            crate::story::next(&mut client, &mut look);
        }
        assert!(client.playing.is_none());
        assert!(crate::story::eye(&client).is_none());
        assert!(crate::story::recruit_ready(&client));
        assert!(client.camp.is_some() && client.morph.is_some());
        assert_eq!(client.cur.players[0].class, sim::Class::Recruit);
        assert!(client.cur.waiting_morph(0).is_some() && !client.cur.morphs[0].has);
        assert_eq!(client.cur.frame, 0);
        let wake = client.cur.checksum();
        let line = crate::stream::lower_line(&client.cur);
        assert_eq!(line, sim::heave::PIT_LINE);
        assert_eq!(client.cur.heave.line, 0);
        let start = client.cur.players[0].pos;
        let mut controls = [Input::default(); MAX_PLAYERS];
        controls[0] = Input::new(Input::W);
        for _ in 0..60 {
            client.ledger.tick();
            client.ledger.record(&client.cur, controls);
            advance(&mut client.cur, &client.ledger, None, controls);
            client.ledger.confirm_through(client.cur.frame, &client.cur);
            assert_eq!(client.cur.heave.line, line);
            assert_eq!(crate::stream::lower_line(&client.cur), line);
        }
        assert_ne!(client.cur.players[0].pos, start);
        // The Space skip: mid-march, straight to the pit.
        crate::story::begin(&mut client, &mut look);
        assert!(crate::story::active(&client) && !crate::story::recruit_ready(&client));
        crate::story::enter_pit(&mut client, &mut look);
        assert!(client.playing.is_none() && crate::story::recruit_ready(&client));
        assert_eq!(client.cur.checksum(), wake);
        assert_eq!(crate::stream::lower_line(&client.cur), line);
    }
}

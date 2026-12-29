//! The Underfall ambush played without a crew, recording or cart.
use sim::breed::quarry::{self, Doing, Tail};
use sim::replay::{Start, Tape, Unfed};
use sim::{Class, Fx, Input, World, tuning as t};

fn tail(w: &World) -> Tail {
    Tail::of(&w.bred.live[0])
}

fn go(w: &mut World, bits: u16) {
    w.advance([Input::aimed(bits, 16384)]);
}

fn wait_for_bait(w: &mut World) {
    let at = w.bred.live[0].pos();
    for _ in 0..180 {
        go(w, 0);
        if tail(w).doing() == Doing::Lure && tail(w).frame() >= 20 {
            assert!(w.bred.live[0].pos() != at);
            return;
        }
    }
    panic!("no bait in sight: {:?} {:?}", tail(w), w.players[0].pos)
}

#[test]
fn a_watcher_sees_only_the_tip_and_can_spoil_the_trap() {
    let mut w = World::quarry_ambush([Class::DualMage], 24, 3);
    assert_eq!(w.present(), 1);
    assert!(!w.cart.there && w.roof_intact());
    assert!(w.players[0].pos.y > Fx::from_int(160));
    wait_for_bait(&mut w);
    let at = w.bred.live[0].pos();
    let tip = |w: &World| quarry::pieces(&w.bred.live[0])[quarry::PLATES - 1].at;
    let first = tip(&w);
    let mut moved = false;
    for _ in 0..420 {
        go(&mut w, 0);
        assert_eq!(tail(&w).doing(), Doing::Lure);
        assert_eq!(at, w.bred.live[0].pos());
        let pieces = quarry::pieces(&w.bred.live[0]);
        assert!(
            pieces[..quarry::PLATES - 3]
                .iter()
                .all(|p| p.at.y.add(p.girth) < at.y)
        );
        assert!(tip(&w).y.add(pieces.last().unwrap().girth) > at.y);
        moved |= tip(&w).z != first.z || tip(&w).x != first.x;
    }
    assert!(moved);
    // Close to casting range, settle and send a single ordinary shot.
    for _ in 0..105 {
        go(&mut w, Input::W);
    }
    for _ in 0..24 {
        go(&mut w, 0);
    }
    assert_eq!(tail(&w).doing(), Doing::Lure);
    let health = w.bred.live[0].health;
    let me = w.players[0];
    let target = tip(&w);
    let yaw = sim::math::atan2_turns(target.z.sub(me.pos.z), target.x.sub(me.pos.x));
    let wire = yaw.sub(me.carry_yaw).raw() as u16;
    let pitch = sim::aim::look_onto_closely(me.pos, wire, me.aloft, me.clear, target);
    for i in 0..60 {
        let bits = if i == 0 { Input::LEFT } else { 0 };
        w.advance([Input::looking_at(bits, wire, pitch)]);
        assert!(sim::math::wide_flat_dist(w.players[0].pos, at) > Fx::from_int(5));
        if tail(&w).doing() == Doing::Burst {
            break;
        }
    }
    assert_eq!(tail(&w).doing(), Doing::Burst);
    assert!(w.bred.live[0].health < health);
    assert_eq!(w.bred.live[0].pos(), at);
}

#[test]
fn the_bite_lands_only_if_you_stay_and_the_same_inputs_replay() {
    let mut w = World::quarry_ambush([Class::ShadowReaver], 24, 19);
    let mut tape = Tape::begin(&w, "ambush");
    for _ in 0..450 {
        let wire = Input::aimed(if w.frame < 120 { 0 } else { Input::W }, 16384);
        tape.record(w.frame, [wire]);
        w.advance([wire]);
        if tail(&w).doing() == Doing::Burst {
            break;
        }
    }
    assert_eq!(tail(&w).doing(), Doing::Burst);
    let root = w.bred.live[0].pos();
    let health = w.players[0].health;
    let mut dodge = w.clone();
    for k in 0..t::quarry_warns() + 8 {
        go(&mut w, 0);
        let wire = Input::aimed(if k < 15 { 0 } else { Input::S }, 16384);
        tape.record(dodge.frame, [wire]);
        dodge.advance([wire]);
        assert_eq!(dodge.bred.live[0].pos(), root);
        if k + 1 < t::quarry_warns() {
            assert_eq!(w.players[0].health, health);
        }
    }
    assert!(w.players[0].health < health);
    assert_eq!(dodge.players[0].health, health);
    tape.finish(&dodge);
    let replay = Tape::from_text(&tape.to_text()).unwrap();
    let end = replay.play(&mut Unfed, |_, _, _| {}).unwrap();
    assert_eq!(replay.matched(&end), Some(true));
    let retry = w.restarted([Class::Champion]);
    assert_eq!(retry.present(), 1);
    assert!(retry.roof_intact() && tail(&retry).lures());
    assert_eq!(
        Start::of(&retry).world().state_checksum(),
        retry.state_checksum()
    );
}

#[test]
fn withdrawing_makes_it_fold_and_stalk_again() {
    let mut w = World::quarry_ambush([Class::Champion], 24, 1);
    wait_for_bait(&mut w);
    let root = w.bred.live[0].pos();
    for _ in 0..450 {
        go(&mut w, Input::S);
        if tail(&w).doing() == Doing::Under {
            break;
        }
    }
    assert_eq!(tail(&w).doing(), Doing::Under);
    wait_for_bait(&mut w);
    assert_ne!(w.bred.live[0].pos(), root);
}

#[test]
fn a_second_hunter_can_spring_the_trap_while_the_first_holds_back() {
    let mut w = World::quarry_ambush([Class::Champion, Class::ShadowReaver], 24, 7);
    let start = Start::of(&w);
    assert_eq!(
        Start::parse(&start.to_line())
            .unwrap()
            .world()
            .state_checksum(),
        w.state_checksum()
    );
    wait_for_bait(&mut w);
    let health = w.players[1].health;
    let first = w.players[0].health;
    for _ in 0..360 {
        w.advance([Input::default(), Input::aimed(Input::W, 16384)]);
        if tail(&w).doing() == Doing::Burst {
            break;
        }
    }
    assert_eq!(tail(&w).doing(), Doing::Burst);
    assert_eq!(tail(&w).after(), 1);
    for _ in 0..t::quarry_warns() + 8 {
        w.advance([Input::default(); 2]);
    }
    assert_eq!(w.players[0].health, first);
    assert!(w.players[1].health < health);
}

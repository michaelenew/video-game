//! **A pod's glide** (`sim::glide`): taken by jumping into it, flown toward
//! the look, let go by a jump, ended by water, ground and blows, and grown back.
//! The pods are not on the map yet (`glide::LAID`); each test hangs them.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::glide::{self, NEVER, PODS};
use sim::{Class, Fx, Input, V3, World, tuning, valley, water};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn world(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w.pods = [0; PODS.len()];
    w
}

/// Player one falling past pod `k`, looking along `yaw` (a wire angle).
fn at_the_pod(class: Class, k: usize, yaw: u16) -> World {
    let mut w = world(class);
    let pod = glide::at(k, w.map_origin());
    let look = Input::looking_at(0, yaw, 0);
    let p = &mut w.players[0];
    p.pos = pod.sub(V3::new(Fx::ZERO, Fx::from_int(1), Fx::ZERO));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.facing = V3::from_turns(look.aim_turns());
    for _ in 0..30 {
        w.advance([look, Input::default()]);
        if w.players[0].glide > 0 {
            return w;
        }
    }
    panic!("{class:?} fell past pod {k}");
}

/// Toward the Lip, across the lake: the way the page draws.
const OUT: u16 = 0xC000;

#[test]
fn every_mover_takes_a_pod_and_is_carried_far_and_slowly_down() {
    for class in MOVERS {
        for k in 0..PODS.len() {
            let mut w = at_the_pod(class, k, OUT);
            assert!(
                w.pods[k] > 0 && w.pods[k] != NEVER,
                "it is gone from the limb"
            );
            let from = w.players[0].pos;
            let health = w.players[0].health;
            let mut frames = 0;
            while w.players[0].glide > 0 {
                let was = w.players[0].pos;
                w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
                frames += 1;
                let step = w.players[0].pos.sub(was);
                assert!(
                    f(step.len()) < 0.5,
                    "{class:?}: {} m in a frame",
                    f(step.len())
                );
                assert!(frames < 3600, "{class:?} never came down");
            }
            let to = w.players[0].pos.sub(from);
            let (far, down) = (f(to.flat_len()), -f(to.y));
            println!("{class:?} pod {k}: {far:.0} m out, {down:.0} m down in {frames} frames");
            assert!(
                far > 60.0 && far / down > 2.5,
                "{class:?} {k}: {far} m, {down} m"
            );
            // Ended by the ground, the water or a wall; and on the first two
            // nothing is charged. (Against a wall it is a fall from there.)
            let p = &w.players[0];
            println!(
                "  ended at {:?}, vel {:?}",
                (f(p.pos.x), f(p.pos.y), f(p.pos.z)),
                p.vel
            );
            let down = p.grounded || water::afloat(p, &w.terrain());
            for _ in 0..30 {
                w.advance([Input::default(); 2]);
            }
            assert!(
                !down || w.players[0].health == health,
                "{class:?}: a landing from it is free"
            );
        }
    }
}

#[test]
fn it_turns_toward_the_look_a_little_a_frame() {
    let mut w = at_the_pod(Class::Champion, 0, OUT);
    let mut turned = 0;
    let most = tuning::glide_turn() as f32 / 60.0 + 0.1;
    // Asked for the way back, over the west.
    for _ in 0..240 {
        let was = w.players[0].facing;
        w.advance([Input::looking_at(0, 0x8000, 0), Input::default()]);
        let now = w.players[0].facing;
        if w.players[0].glide == 0 {
            break;
        }
        let round = |v: V3| f(v.z).atan2(f(v.x)).to_degrees();
        let deg = (round(now) - round(was) + 540.0).rem_euclid(360.0) - 180.0;
        assert!(deg.abs() < most, "{deg} degrees in a frame");
        turned += 1;
    }
    let p = &w.players[0];
    assert!(
        turned > 90 && f(p.facing.x) < -0.99,
        "{turned}: {:?}",
        p.facing
    );
}

#[test]
fn a_jump_lets_go_with_the_speed_kept_and_a_blow_takes_the_hands_off() {
    let mut w = at_the_pod(Class::Champion, 0, OUT);
    for _ in 0..60 {
        w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
    }
    let flying = w.clone();
    w.advance([Input::looking_at(Input::SPACE, OUT, 0), Input::default()]);
    let p = &w.players[0];
    assert_eq!(p.glide, 0, "a jump lets go");
    assert!(
        f(p.vel.flat_len()) > 0.9 * f(tuning::glide_speed()),
        "and keeps its speed"
    );
    for _ in 0..20 {
        w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
    }
    assert!(
        w.players[0].vel.y < tuning::glide_sink().neg(),
        "into a fall"
    );

    let mut w = flying;
    w.players[0].action = sim::state::Action::HitStun { left: 20 };
    w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
    assert_eq!(w.players[0].glide, 0, "a blow takes the hands off");
}

#[test]
fn a_pod_is_one_bodys_and_grows_back() {
    let mut w = at_the_pod(Class::Champion, 0, OUT);
    let gone = w.pods[0];
    assert!(gone >= tuning::glide_regrow() - 1, "{gone}");
    // A second body at the same place falls past it.
    let pod = glide::at(0, w.map_origin());
    w.players[1].pos = pod.sub(V3::new(Fx::ZERO, Fx::from_int(1), Fx::ZERO));
    w.players[1].grounded = false;
    w.players[1].health = 1000;
    for _ in 0..60 {
        w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
        assert_eq!(w.players[1].glide, 0);
    }
    for _ in 60..tuning::glide_regrow() as u32 + 1 {
        w.advance([Input::looking_at(0, OUT, 0), Input::default()]);
    }
    assert_eq!(w.pods[0], 0, "ripe again");
}

/// Until they are laid there are none, and nothing that has none hashes them.
#[test]
fn there_are_none_until_they_are_laid() {
    let w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    assert_eq!(w.pods, glide::hung());
    if !glide::LAID {
        assert_eq!(w.pods, [NEVER; PODS.len()]);
    }
}

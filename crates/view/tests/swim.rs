//! **A body in deep water is drawn swimming** (2026-12-20, `sim::water`): the
//! simulation holds it at the surface and never calls it grounded, so until
//! this the drawn body took the airborne pose. The answer comes from the
//! terrain (`sim::water::afloat`), through `PlayerView::afloat`, and the pose
//! is a function of the simulation's frame and nothing else.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};
use view::play::{PoseInput, pose_for};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn world() -> World {
    World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

/// Player one at a point on the lake, settled: where the water is over its head.
fn in_the_lake(x: f32, z: f32) -> World {
    let mut w = world();
    // From 3 m, not 60: a stone of the course's line hung over the lake is not the lake (round 12).
    let y = w.terrain().ground_under(V3::new(fx(x), fx(3.0), fx(z)));
    w.players[0].pos = V3::new(fx(x), y, fx(z));
    w.players[0].vel = V3::ZERO;
    for _ in 0..90 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    w
}

#[test]
fn a_body_over_its_head_is_afloat_and_one_wading_is_not() {
    // (-30, 548) is 3 m of water; (0, 380) 0.65 m (`sim/tests/water.rs`).
    let deep = in_the_lake(-30.0, 548.0);
    assert!(sim::water::afloat(&deep.players[0], &deep.terrain()));
    assert!(view::interpolate(&deep, &deep, 1.0).players[0].afloat);

    let shallow = in_the_lake(0.0, 380.0);
    assert!(!view::interpolate(&shallow, &shallow, 1.0).players[0].afloat);

    // On dry ground, in a fight arena, nobody is afloat.
    let dry = World::new();
    assert!(!view::interpolate(&dry, &dry, 1.0).players[0].afloat);
}

fn swimming(frame: u32, speed: f32) -> PoseInput {
    let w = world();
    let mut input = PoseInput::of(
        &view::interpolate(&w, &w, 1.0).players[0],
        Class::Champion,
        &view::interpolate(&w, &w, 1.0),
    );
    input.swimming = true;
    input.grounded = false;
    input.sim_frame = frame;
    input.speed = speed;
    input.eased_speed = speed;
    input
}

#[test]
fn a_swimmer_is_not_drawn_in_flight_and_leans_into_the_water_when_it_goes() {
    let still = pose_for(swimming(10, 0.0));
    let going = pose_for(swimming(10, 2.0));
    let mut air = swimming(10, 2.0);
    air.swimming = false;
    let flying = pose_for(air);
    assert_ne!(going, flying, "the swim pose is not the airborne one");
    assert_ne!(going, still, "a swimmer under way is not treading water");
    // Under way, the body lies forward: more lean at the hips than treading.
    let lean = |p: &view::pose::Pose| p.degrees(view::skeleton::Joint::Root, 0);
    assert!(lean(&going) > lean(&still) + 20.0);
}

#[test]
fn the_swim_is_a_pure_function_of_the_frame_and_stays_in_the_joints_limits() {
    let skeleton = view::pose::reference();
    for speed in [0.0, 0.1, 0.6, 2.1] {
        for frame in 0..240 {
            let a = pose_for(swimming(frame, speed));
            assert_eq!(a, pose_for(swimming(frame, speed)), "frame {frame}");
            assert!(a.channels.iter().all(|v| v.is_finite()));
            let bad = a.violations(skeleton);
            assert!(bad.is_empty(), "speed {speed} frame {frame}: {bad:?}");
        }
    }
    // The stroke repeats: one cycle on, the same arms.
    let a = pose_for(swimming(20, 2.1));
    let b = pose_for(swimming(20 + 56, 2.1));
    let (a, b) = (
        a.angles(view::skeleton::Joint::ArmL),
        b.angles(view::skeleton::Joint::ArmL),
    );
    assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-4), "{a:?} {b:?}");
}

#[test]
fn the_swim_puts_the_hips_at_the_surface_whatever_the_build() {
    // The pose's hip offset is in reference metres and the build scales it, so
    // the hips are solved for every class and measured over the feet.
    let float = sim::tuning::water_float().to_f32_for_render();
    for class in sim::class::ALL_CLASSES {
        let mut input = swimming(0, 2.1);
        input.class = class;
        let skeleton = view::skeleton::Skeleton::new(view::skeleton::build_for(class));
        let skin = view::skeleton::solve(&skeleton, &pose_for(input));
        let hips = skin.origin[view::skeleton::Joint::Root.index()][1];
        assert!(
            (float - 0.2..=float + 0.25).contains(&hips),
            "{class:?}: hips {hips} m over the feet, surface {float}"
        );
    }
}

/// Every move of every class, at the frame it lands, swum and on land.
fn struck(class: Class, kind: u8, swum: bool, speed: f32) -> PoseInput {
    let mut input = swimming(30, speed);
    input.class = class;
    input.swimming = swum;
    input.grounded = !swum;
    input.eased_travel = [0.0, speed];
    input.travel = input.eased_travel;
    let (_, active, _) = sim::moves::frames(class, kind);
    input.action = sim::state::Action::Active { kind, left: active };
    input
}

fn skin(input: PoseInput) -> view::skeleton::Skin {
    let skeleton = view::skeleton::Skeleton::new(view::skeleton::build_for(input.class));
    view::skeleton::solve(&skeleton, &pose_for(input))
}

#[test]
fn a_swimmer_who_attacks_keeps_the_swims_legs_and_leans_and_hits_where_it_would() {
    use view::skeleton::Joint;
    let mut worst = (0.0_f32, Class::Champion, 0);
    for class in sim::class::ALL_CLASSES {
        for kind in 0..sim::moves::slots(class) as u8 {
            for speed in [0.0, 2.0] {
                let input = struck(class, kind, true, speed);
                let fighting = pose_for(input);
                let mut free = input;
                free.action = sim::state::Action::Free;
                let swum = pose_for(free);
                for j in [Joint::ThighL, Joint::ThighR, Joint::ShinL, Joint::ShinR] {
                    let (a, b) = (fighting.angles(j), swum.angles(j));
                    assert!(
                        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3),
                        "{class:?} {kind} {j:?}: the swim's legs"
                    );
                }
                // Nothing past a joint's range that the move on land is not
                // (a few clips push a collarbone past it).
                let dry = pose_for(struck(class, kind, false, 0.0));
                let dry = dry.violations(view::pose::reference());
                for (joint, channel, _) in fighting.violations(view::pose::reference()) {
                    assert!(
                        dry.iter().any(|&(j, c, _)| (j, c) == (joint, channel)),
                        "{class:?} {kind} {speed}: {joint:?} {channel}"
                    );
                }
                // The weapon hand, against the same move on the floor.
                let (wet, dry) = (skin(input), skin(struck(class, kind, false, 0.0)));
                for hand in [Joint::HandL, Joint::HandR] {
                    let (a, b) = (wet.origin[hand.index()], dry.origin[hand.index()]);
                    let d = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
                    if d > worst.0 {
                        worst = (d, class, kind);
                    }
                }
            }
        }
    }
    println!("furthest a hand is drawn from its place on land: {worst:?}");
    assert!(worst.0 < 0.6, "{worst:?}");
}

fn in_state(class: Class, action: sim::state::Action, swum: bool) -> PoseInput {
    let mut input = swimming(30, 0.0);
    input.class = class;
    input.swimming = swum;
    input.grounded = !swum;
    input.action = action;
    input
}

#[test]
fn struck_staggered_and_held_keep_the_treads_legs_and_their_own_arms() {
    use sim::state::Action;
    use view::skeleton::Joint;
    for class in sim::class::ALL_CLASSES {
        let tread = pose_for(in_state(class, Action::Free, true));
        for action in [
            Action::HitStun { left: 6 },
            Action::Stagger { left: 6 },
            Action::Held { left: 6 },
        ] {
            let wet = pose_for(in_state(class, action, true));
            for j in [Joint::Root, Joint::ThighL, Joint::ShinR] {
                assert_eq!(wet.angles(j), tread.angles(j), "{class:?} {action:?} {j:?}");
            }
            assert_ne!(wet.angles(Joint::ArmR), tread.angles(Joint::ArmR));
        }
    }
}

/// On land these states are the clips they always were.
#[test]
fn on_dry_land_the_states_a_swimmer_changes_are_their_clips() {
    use sim::state::Action;
    use view::clips::Clip;
    let at = |clip: Clip, left: u16| {
        let last = clip.length() - 1;
        clip.at((last - left.min(last)) as u32)
    };
    for class in sim::class::ALL_CLASSES {
        let dry = |a| pose_for(in_state(class, a, false));
        let stagger = dry(Action::Stagger { left: 6 });
        let want = view::pose::secondary(at(Clip::Stagger, 6));
        assert_eq!(stagger, want, "{class:?}");
        let held = dry(Action::Held { left: 6 });
        assert_eq!(
            held,
            view::pose::secondary(Clip::Grabbed.at(30)),
            "{class:?}"
        );
        let hit = dry(Action::HitStun { left: 6 });
        assert_eq!(
            hit,
            view::pose::secondary(at(Clip::HitLight, 6)),
            "{class:?}"
        );
    }
}

#[test]
fn a_dodge_in_the_water_lies_flat_and_turns_to_its_travel() {
    use sim::state::Action;
    use view::skeleton::Joint;
    for class in sim::class::ALL_CLASSES {
        let skin = skin(in_state(class, Action::Dodge { left: 8 }, true));
        let (hip, head) = (
            skin.origin[Joint::Root.index()],
            skin.origin[Joint::Head.index()],
        );
        let (up, ahead) = (head[1] - hip[1], head[2] - hip[2]);
        assert!(ahead > up, "{class:?}: {up} up, {ahead} ahead");
        let hand = skin.origin[Joint::HandR.index()];
        assert!(hand[2] > head[2], "{class:?}: the arms lead");
    }
    let dodge = Action::Dodge { left: 8 };
    let yaw = |travel| view::interp::dive_yaw(dodge, travel);
    assert_eq!(yaw([0.0, 5.0]), 0.0);
    // `travel`'s strafe is positive to the body's left, which is +X.
    assert!((yaw([5.0, 0.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    assert_eq!(view::interp::dive_yaw(Action::Free, [5.0, 0.0]), 0.0);
}

/// No state steps in one frame on the way into or out of the water.
#[test]
fn nothing_pops_into_an_attack_out_of_it_or_when_a_blow_lifts_the_body() {
    use sim::state::Action;
    use view::play::Crossfade;
    for class in sim::class::ALL_CLASSES {
        for (from, to) in [
            (
                (Action::Free, true),
                (Action::Startup { kind: 1, left: 8 }, true),
            ),
            (
                (Action::Recovery { kind: 1, left: 1 }, true),
                (Action::Free, true),
            ),
            (
                (Action::HitStun { left: 20 }, true),
                (Action::HitStun { left: 19 }, false),
            ),
            (
                (Action::HitStun { left: 20 }, false),
                (Action::HitStun { left: 19 }, true),
            ),
        ] {
            let mut fade = Crossfade::default();
            let mut was = in_state(class, from.0, from.1);
            let mut is = in_state(class, to.0, to.1);
            // In the air, a struck body is not on the floor either.
            was.grounded = false;
            is.grounded = false;
            let before = fade.pose(was, 1.0 / 60.0);
            let first = fade.pose(is, 1.0 / 60.0);
            let whole = before.separation(&pose_for(is));
            let step = before.separation(&first);
            assert!(
                step <= whole * 0.25 + 0.5,
                "{class:?} {from:?} to {to:?}: {step} of {whole}"
            );
        }
    }
}

/// Every move of every class, on the floor, standing and level, is still its
/// own clip and nothing of the swim; so are the guard and the dodge.
#[test]
fn on_dry_land_attacks_guards_and_dodges_are_their_clips() {
    use sim::state::Action;
    use view::clips::Clip;
    for class in sim::class::ALL_CLASSES {
        for kind in 0..sim::moves::slots(class) as u8 {
            let (startup, active, _) = sim::moves::frames(class, kind);
            let mut input = in_state(class, Action::Active { kind, left: active }, false);
            input.aim_pitch = 0.0;
            let clip = view::play::move_clip(class, kind).at(startup as u32);
            assert_eq!(
                pose_for(input),
                view::pose::secondary(clip),
                "{class:?} {kind}"
            );
        }
        let guard = pose_for(in_state(class, Action::BlockStun { left: 3 }, false));
        let clip = Clip::BlockStun.at((Clip::BlockStun.length() - 4) as u32);
        assert_eq!(guard, view::pose::secondary(clip), "{class:?}");
        let dodge = pose_for(in_state(class, Action::Dodge { left: 8 }, false));
        let clip = view::dodge::clip(class, view::dodge::way([0.0, 0.0]));
        let clip = clip.at(clip.length().saturating_sub(8) as u32);
        assert_eq!(dodge, view::pose::secondary(clip), "{class:?}");
    }
}

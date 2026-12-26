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
    // The stroke runs on the stride, not the frame: the same phase of it
    // draws the same arms whenever it comes round.
    let at = |frame, stride| {
        let mut input = swimming(frame, 3.85);
        input.stride = stride;
        pose_for(input)
    };
    assert_eq!(at(20, 0.3), at(500, 0.3));
    assert_ne!(at(20, 0.3), at(20, 0.55));
}

#[test]
fn the_swim_puts_the_hips_at_the_surface_whatever_the_build() {
    // The pose's hip offset is in reference metres and the build scales it, so
    // the hips are solved for every class and measured over the feet.
    let float = sim::tuning::water_float().to_f32_for_render();
    for class in sim::class::ALL_CLASSES {
        let mut input = swimming(0, 3.85);
        input.class = class;
        let skeleton = view::skeleton::Skeleton::new(view::skeleton::build_for(class));
        let skin = view::skeleton::solve(&skeleton, &pose_for(input));
        let hips = skin.origin[view::skeleton::Joint::Root.index()][1];
        assert!(
            (float - 0.3..=float + 0.25).contains(&hips),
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
fn struck_staggered_and_held_keep_the_treads_legs_and_are_thrown_about() {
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
            // A stagger kicks to stay up; the other two keep the tread's legs.
            if !matches!(action, Action::Stagger { .. }) {
                for j in [Joint::ThighL, Joint::ShinR] {
                    assert_eq!(wet.angles(j), tread.angles(j), "{class:?} {action:?} {j:?}");
                }
            }
            // A blow and a stagger rock the whole body back; a hold does not.
            let held = matches!(action, Action::Held { .. });
            let (root, was) = (wet.degrees(Joint::Root, 0), tread.degrees(Joint::Root, 0));
            assert!(
                if held { root == was } else { root < was - 8.0 },
                "{class:?} {action:?}: {root} from {was}"
            );
            assert_ne!(wet.angles(Joint::ArmR), tread.angles(Joint::ArmR));
        }
    }
}

#[test]
fn a_heavy_blow_throws_a_swimmer_further_than_a_light_one() {
    use sim::state::Action;
    use view::skeleton::Joint;
    for class in sim::class::ALL_CLASSES {
        let at = |total: u16| {
            let mut input = in_state(class, Action::HitStun { left: total - 2 }, true);
            input.stun_total = total;
            pose_for(input)
        };
        let (light, heavy) = (at(14), at(34));
        let lean = |p: &view::pose::Pose| p.degrees(Joint::Root, 0);
        let roll = |p: &view::pose::Pose| p.degrees(Joint::Root, 1);
        assert!(lean(&heavy) < lean(&light) - 8.0, "{class:?}");
        assert!(roll(&heavy) > roll(&light) + 6.0, "{class:?}");
    }
}

/// A staggered swimmer flounders: never both arms out level, one up as the
/// other drops, and the legs out of step.
#[test]
fn a_staggered_swimmer_flounders() {
    use sim::state::Action;
    use view::skeleton::Joint;
    for class in sim::class::ALL_CLASSES {
        let (mut left_up, mut right_up, mut kicked) = (false, false, false);
        for left in 1..=40 {
            let mut input = in_state(class, Action::Stagger { left }, true);
            input.stun_total = 40;
            let pose = pose_for(input);
            let (l, r) = (pose.degrees(Joint::ArmL, 1), pose.degrees(Joint::ArmR, 1));
            assert!(l < 45.0 && r < 45.0, "{class:?} {left}: out {l} {r}");
            let skin = skin(input);
            let y = |j: Joint| skin.origin[j.index()][1];
            let apart = y(Joint::HandL) - y(Joint::HandR);
            left_up |= apart > 0.3;
            right_up |= apart < -0.3;
            let legs = pose.degrees(Joint::ThighL, 0) - pose.degrees(Joint::ThighR, 0);
            kicked |= legs.abs() > 30.0;
        }
        assert!(left_up && right_up && kicked, "{class:?}");
    }
}

/// A blow on a swimmer is on screen on its first frame and whole on its
/// second; on land it fades in as ever.
#[test]
fn a_blow_on_a_swimmer_shows_at_once() {
    use sim::state::Action;
    use view::play::Crossfade;
    for action in [Action::HitStun { left: 30 }, Action::Stagger { left: 30 }] {
        for swum in [true, false] {
            let mut fade = Crossfade::default();
            let was = in_state(Class::Champion, Action::Free, swum);
            let mut is = in_state(Class::Champion, action, swum);
            is.stun_total = 34;
            let before = fade.pose(was, 1.0 / 60.0);
            let first = fade.pose(is, 1.0 / 60.0);
            let second = fade.pose(is, 1.0 / 60.0);
            let whole = before.separation(&pose_for(is));
            let (a, b) = (before.separation(&first), before.separation(&second));
            if swum {
                assert!(a > whole * 0.3 && b > whole * 0.9, "{a} {b} of {whole}");
            } else {
                assert!(a < whole * 0.1, "{a} of {whole}");
            }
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

#[test]
fn a_dodge_backward_shoves_off_facing_where_it_faced() {
    use sim::state::Action;
    use view::skeleton::Joint;
    let dodge = Action::Dodge { left: 8 };
    let back_left = std::f32::consts::FRAC_1_SQRT_2 * 5.0;
    for travel in [
        [0.0, -5.0],
        [back_left, -back_left],
        [-back_left, -back_left],
    ] {
        assert!(view::interp::swims_backward(travel), "{travel:?}");
        assert_eq!(view::interp::dive_yaw(dodge, travel), 0.0, "{travel:?}");
    }
    // Sideways, give or take the fixed point's last bit, is not backward.
    for travel in [
        [5.0, 0.0],
        [-5.0, -0.01],
        [back_left, back_left],
        [0.0, 5.0],
    ] {
        assert!(!view::interp::swims_backward(travel), "{travel:?}");
    }
    for class in sim::class::ALL_CLASSES {
        let mut input = in_state(class, dodge, true);
        input.travel = [0.0, -5.0];
        let skin = skin(input);
        let at = |j: Joint| skin.origin[j.index()];
        let (hip, head, hand) = (at(Joint::Root), at(Joint::Head), at(Joint::HandR));
        assert!(head[2] < hip[2], "{class:?}: leaning back");
        assert!(head[1] > hip[1], "{class:?}: head up");
        for foot in [Joint::FootL, Joint::FootR] {
            assert!(at(foot)[2] > hip[2] + 0.2, "{class:?}: legs in front");
        }
        assert!(hand[2] > head[2], "{class:?}: arms ahead");
        assert!(
            pose_for(input)
                .violations(view::pose::reference())
                .is_empty()
        );
    }
}

/// Drifting backward, after the dodge or with the key held, is a tread and not
/// a crawl: a crawl would tip the body from leaning back to lying forward.
#[test]
fn a_swimmer_carried_backward_does_not_lie_into_a_crawl() {
    use view::play::Crossfade;
    for (travel, crawls) in [([0.0, -3.0], false), ([0.0, 3.0], true)] {
        let mut fade = Crossfade::default();
        let mut input = in_state(Class::Champion, sim::state::Action::Free, true);
        input.speed = 3.0;
        input.travel = travel;
        let mut pose = view::pose::Pose::rest();
        for _ in 0..60 {
            pose = fade.pose(input, 1.0 / 60.0);
        }
        let lean = pose.degrees(view::skeleton::Joint::Root, 0);
        assert_eq!(lean > 30.0, crawls, "{travel:?}: {lean}");
    }
}

/// In the game, not from a made-up travel: a swimmer's dodge keeps one shape
/// from its first frame to its last, whichever way the keys ask.
#[test]
fn a_swimmers_dodge_is_one_shape_all_the_way_through() {
    use sim::state::Action;
    let settled = afloat(Class::Champion);
    for (keys, back) in [
        (Input::S, true),
        (Input::S | Input::A, true),
        (Input::S | Input::D, true),
        (Input::A, false),
        (Input::D, false),
        (Input::W, false),
    ] {
        let mut w = settled.clone();
        let mut frames = 0;
        for i in 0..60 {
            let bits = if i < 2 { keys | Input::SHIFT } else { 0 };
            w.advance([Input::new(bits).looking(0, 0), Input::new(0)]);
            let view = view::interpolate(&w, &w, 1.0);
            let v = &view.players[0];
            if matches!(v.action, Action::Dodge { .. }) {
                frames += 1;
                let got = view::interp::swims_backward(v.travel);
                assert_eq!(got, back, "keys {keys} frame {frames}: {:?}", v.travel);
            }
        }
        assert!(frames > 8, "keys {keys}: {frames}");
    }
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

/// A swing thrown with `bits`, looked at with `pitch`, on every frame its
/// volume is out: the world as it stood then.
fn swung(mut w: World, bits: u16, pitch: i16) -> Vec<World> {
    let mut out = Vec::new();
    let input = |b| Input::new(b).looking(0, pitch);
    for i in 0..150 {
        w.advance([input(if i < 2 { bits } else { 0 }), Input::new(0)]);
        if sim::state::hitbox(&w.players[0]).is_some() {
            out.push(w.clone());
        } else if !out.is_empty() {
            break;
        }
    }
    out
}

/// Metres from `p` to the segment `a`..`b`.
fn from_segment(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> f32 {
    let ab: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
    let len: f32 = ab.iter().map(|v| v * v).sum::<f32>().max(1e-6);
    let t = (0..3).map(|i| (p[i] - a[i]) * ab[i]).sum::<f32>() / len;
    let t = t.clamp(0.0, 1.0);
    (0..3)
        .map(|i| (p[i] - a[i] - t * ab[i]).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// How far the drawn hands and weapon are outside the volume on one frame:
/// `(hand, tip)` in metres, and the move. The hand is the nearer of the two to
/// the volume's surface; the tip is the drawn weapon's (the Champion's and the
/// scythe's), from the volume's far end.
fn miss(w: &World, swum: bool) -> (u8, f32, Option<f32>) {
    let p = &w.players[0];
    let hb = sim::state::hitbox(p).unwrap();
    let frame = view::interpolate(w, w, 1.0);
    let v = &frame.players[0];
    let mut input = PoseInput::of(v, p.class, &frame);
    input.swimming &= swum;
    let skin = skin(input);
    let at = |j: view::skeleton::Joint| {
        view::into_world(skin.origin[j.index()], v.pos, [v.facing[0], v.facing[2]])
    };
    let (left, right) = (at(view::hand_joint(true)), at(view::hand_joint(false)));
    let m = |a: V3| {
        [
            a.x.to_f32_for_render(),
            a.y.to_f32_for_render(),
            a.z.to_f32_for_render(),
        ]
    };
    let (from, to) = (m(hb.from), m(hb.to));
    let radius = hb.radius.to_f32_for_render();
    // A flat volume is tested on the floor, whatever the height.
    let level = |p: [f32; 3]| if hb.flat { [p[0], 0.0, p[2]] } else { p };
    let gap = |h: [f32; 3]| (from_segment(level(h), level(from), level(to)) - radius).max(0.0);
    let hand = gap(left).min(gap(right));
    let end = |tip: [f32; 3]| from_segment(tip, to, to);
    let torso = view::arms::Torso {
        chest: at(view::skeleton::Joint::Chest),
        chest_turn: view::body_turn([v.facing[0], v.facing[2]]),
        hips: at(view::skeleton::Joint::Root),
        hips_turn: view::body_turn([v.facing[0], v.facing[2]]),
        shoulder: at(view::skeleton::Joint::ArmR),
        elbow: at(view::skeleton::Joint::ForearmR),
    };
    let tip = view::arms::champion_arms(p, left, right, &torso)
        .map(|a| end(a.weapons[a.held as usize].tip))
        .or_else(|| view::scythe::scythe(p, left, right).map(|s| end(s.tip)));
    let sim::state::Action::Active { kind, .. } = p.action else {
        unreachable!()
    };
    (kind, hand, tip)
}

/// The floor of a fight arena, the other fighter well out of reach.
fn ashore(class: Class) -> World {
    let mut w = World::with_classes([class, class]);
    w.players[1].pos.x = w.players[1].pos.x.add(Fx::from_int(12));
    for _ in 0..30 {
        w.advance([Input::new(0).looking(0, 0), Input::new(0)]);
    }
    w
}

fn afloat(class: Class) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let y = w
        .terrain()
        .ground_under(V3::new(fx(-30.0), fx(3.0), fx(548.0)));
    w.players[0].pos = V3::new(fx(-30.0), y, fx(548.0));
    for _ in 0..90 {
        w.advance([Input::new(0).looking(0, 0), Input::new(0)]);
    }
    w
}

/// **A swimmer's swing lies over its volume as well as the same move drawn
/// standing does**: the drawn hands and weapon against `state::hitbox`, on
/// every active frame, on land and swimming. The same frames of the same move,
/// posed with and without the swim, so the volume is the same.
#[test]
fn a_swimmers_swing_is_drawn_on_its_volume() {
    let mut checked = 0;
    for class in [
        Class::Champion,
        Class::BloodMage,
        Class::ShadowReaver,
        Class::Bulwark,
    ] {
        for bits in [
            Input::LEFT,
            Input::RIGHT,
            Input::MIDDLE,
            Input::MECHANIC,
            Input::SPECIAL,
        ] {
            for pitch in [0i16, -3000] {
                for (name, w) in [("land", ashore(class)), ("swim", afloat(class))] {
                    let base = w.frame;
                    for f in swung(w, bits, pitch) {
                        let p = &f.players[0];
                        let sim::state::Action::Active { kind, left } = p.action else {
                            unreachable!()
                        };
                        // A move that is not a swing of the body's: nothing
                        // drawn in the hands is meant to be on it.
                        if sim::moves::get(class, kind).aim() != sim::aim::Kind::Swing {
                            continue;
                        }
                        let (_, hand, tip) = miss(&f, true);
                        let (_, dry_hand, dry_tip) = miss(&f, false);
                        checked += 1;
                        println!(
                            "MISS {class:?} {} {name} pitch {pitch} left {left} on {}: hand {hand:.2} (stood {dry_hand:.2}) tip {tip:?} (stood {dry_tip:?})",
                            sim::moves::get(class, kind).name,
                            f.frame - base,
                        );
                        assert!(hand <= dry_hand + 0.1, "{class:?} {kind} {name}");
                        if let (Some(a), Some(b)) = (tip, dry_tip) {
                            assert!(a <= b + 0.1, "{class:?} {kind} {name}: {a} {b}");
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 50, "{checked}");
}

/// The crawl, at the swim's pace, `u` of the way through a stroke.
fn crawling(class: Class, u: f32) -> PoseInput {
    let mut input = swimming(30, 3.85);
    input.class = class;
    input.stride = u;
    input
}

/// The head-up crawl, through a whole stroke, for every build: the recovering
/// hand over the water and the pulling one under it, the trunk near level and
/// the head clear.
#[test]
fn the_crawl_recovers_over_the_water_and_pulls_under_it() {
    use view::skeleton::Joint;
    let float = sim::tuning::water_float().to_f32_for_render();
    for class in sim::class::ALL_CLASSES {
        for i in 0..72 {
            let u = i as f32 / 72.0;
            let skin = skin(crawling(class, u));
            let at = |j: Joint| skin.origin[j.index()];
            // The right hand is at `u`, the left half a stroke on.
            for (hand, at_u) in [(Joint::HandR, u), (Joint::HandL, (u + 0.5) % 1.0)] {
                let y = at(hand)[1];
                if (0.64..=0.90).contains(&at_u) {
                    assert!(y > float + 0.03, "{class:?} {hand:?} {at_u}: {y}");
                }
                if (0.14..=0.43).contains(&at_u) {
                    assert!(y < float - 0.1, "{class:?} {hand:?} {at_u}: {y}");
                }
            }
            let (hip, chest, neck) = (at(Joint::Root), at(Joint::Chest), at(Joint::Neck));
            let rise = neck[1] - hip[1];
            let run = ((neck[0] - hip[0]).powi(2) + (neck[2] - hip[2]).powi(2)).sqrt();
            let lie = rise.atan2(run).to_degrees();
            assert!(
                lie.abs() < 25.0,
                "{class:?} {u}: the trunk at {lie} degrees"
            );
            assert!(chest[1] < float + 0.15, "{class:?} {u}: riding high");
            // The boots at the surface at most: any higher and they are seen
            // as two things with no legs.
            for foot in [Joint::FootL, Joint::FootR] {
                let y = at(foot)[1] * view::skeleton::build_for(class).scale.min(1.0);
                assert!(y < float + 0.08, "{class:?} {u}: a boot at {y}");
            }
            let head = at(Joint::Head)[1];
            assert!(head > float + 0.02, "{class:?} {u}: head under {head}");
        }
        // Treading, the head is clear too and the trunk upright.
        for frame in 0..96 {
            let mut input = swimming(frame, 0.0);
            input.class = class;
            let skin = skin(input);
            let at = |j: Joint| skin.origin[j.index()];
            assert!(at(Joint::Head)[1] > float + 0.05, "{class:?} {frame}");
            assert!(at(Joint::Neck)[2] - at(Joint::Root)[2] < 0.2, "{class:?}");
        }
    }
}

/// From treading through starting, a turn, stopping and treading again, no
/// joint moves or turns far between one frame and the next.
#[test]
fn no_joint_jumps_through_a_start_a_turn_and_a_stop() {
    use view::play::Crossfade;
    use view::skeleton::JOINTS;
    for class in sim::class::ALL_CLASSES {
        let mut fade = Crossfade::default();
        let skeleton = view::skeleton::Skeleton::new(view::skeleton::build_for(class));
        let mut was: Option<view::skeleton::Skin> = None;
        let mut stride = 0.0_f32;
        let mut turned = 0.0_f32;
        let mut worst = (0.0_f32, 0.0_f32, 0, view::skeleton::Joint::Root);
        for frame in 0..320 {
            let mut input = swimming(frame, 0.0);
            input.class = class;
            let going = (60..220).contains(&frame);
            input.speed = if going { 3.85 } else { 0.0 };
            // Forward, then to a side, then forward again.
            input.travel = match frame {
                60..140 => [0.0, 3.85],
                140..180 => [3.85, 0.0],
                180..220 => [0.0, 3.85],
                _ => [0.0, 0.0],
            };
            if going {
                // A stroke in 62 frames, which is the sim's at this speed.
                stride = (stride + 1.0 / 62.0).fract();
            }
            input.stride = stride;
            let pose = fade.pose(input, 1.0 / 60.0);
            let skin = view::skeleton::solve(&skeleton, &pose);
            let step = (fade.turn() - turned).abs();
            turned = fade.turn();
            assert!(step < 0.4, "{class:?} {frame}: turned {step} in a frame");
            if let Some(was) = was {
                for j in JOINTS {
                    let i = j.index();
                    let d = (0..3)
                        .map(|c| (skin.origin[i][c] - was.origin[i][c]).powi(2))
                        .sum::<f32>()
                        .sqrt();
                    let (a, b) = (skin.rot[i], was.rot[i]);
                    let v = [0.0, 1.0, 0.0];
                    let w = [0.0, 0.0, 1.0];
                    let angle = [v, w]
                        .map(|v| {
                            let (p, q) = (a.rotate(v), b.rotate(v));
                            let dot: f32 = (0..3).map(|c| p[c] * q[c]).sum();
                            dot.clamp(-1.0, 1.0).acos().to_degrees()
                        })
                        .into_iter()
                        .fold(0.0, f32::max);
                    if d > worst.0 {
                        worst = (d, worst.1, frame, j);
                    }
                    worst.1 = worst.1.max(angle);
                }
            }
            was = Some(skin);
        }
        println!("{class:?}: furthest step, most turned: {worst:?}");
        assert!(worst.0 < 0.20, "{class:?}: {worst:?}");
        assert!(worst.1 < 45.0, "{class:?}: {worst:?}");
    }
}

/// Where the look puts a swimmer's head on the reticle, the body is not
/// dimmed for it: all but the head and arms is under water. (Over deep water
/// that was every look, when the camera took a swimmer for a body in the air.)
#[test]
fn a_swimmer_is_not_dimmed_for_the_reticle() {
    let mut met = 0;
    for pitch in [-0.75, -0.6, -0.45, -0.3, -0.15, 0.0, 0.15, 0.3, 0.45] {
        let mut w = in_the_lake(44.0, 688.0);
        let mut rig = view::CameraRig::new(view::camera::RigConfig::default());
        let mut framing = None;
        for _ in 0..120 {
            w.advance([Input::new(0), Input::new(0)]);
            let p = view::interpolate(&w, &w, 1.0).players[0];
            let around = view::Surroundings {
                aloft: p.aloft,
                clear: p.clear,
                over: p.over,
                arena: w.terrain(),
                ..Default::default()
            };
            framing = Some(rig.update_around(1.0 / 60.0, p.pos, 0.0, pitch, around));
        }
        let f = framing.unwrap();
        println!("{pitch}: {} {} {}", f.hidden, f.hidden_of(true), f.crowding);
        assert_eq!(f.hidden_of(false), f.hidden);
        assert_eq!(f.hidden_of(true), f.crowding, "at {pitch}");
        if f.hidden > 0.1 && f.crowding == 0.0 {
            met += 1;
        }
    }
    assert!(met > 0, "no look puts the head on the reticle");
}

/// A crawl's hands splash as they go in: once a stroke each, to their own
/// sides, where the drawn hand is; not treading and not going backward.
#[test]
fn a_hand_going_in_splashes() {
    let mut w = in_the_lake(44.0, 688.0);
    let count = |w: &mut World, keys: u16| {
        let mut marks = Vec::new();
        for _ in 0..180 {
            let before = w.clone();
            w.advance([Input::looking_at(keys, 0, 0), Input::new(0)]);
            marks.extend(view::splash::hand_entry(&before, w, 0).map(|m| (m, w.players[0].pos)));
        }
        marks
    };
    assert!(count(&mut w, 0).is_empty());
    let going = count(&mut w, Input::W);
    // A stroke is 62 frames at full pace: two entries each.
    assert!((4..=7).contains(&going.len()), "{}", going.len());
    let z = going
        .iter()
        .map(|(m, p)| m.at[2] - p.z.to_f32_for_render() - w.map_origin().z.to_f32_for_render());
    assert!(z.clone().any(|z| z > 0.1) && z.clone().any(|z| z < -0.1));
    let skin = skin(crawling(Class::Champion, 0.02));
    let hand = skin.origin[view::skeleton::Joint::HandR.index()];
    let want = view::splash::HAND_IN;
    let scale = view::skeleton::build_for(Class::Champion).scale;
    assert!((hand[0] - want[0] * scale).abs() < 0.3, "{hand:?}");
    assert!((hand[2] - want[1] * scale).abs() < 0.3, "{hand:?}");
    assert!(count(&mut w, Input::S).len() <= 1);
}

/// Falling in, the feet go under before the body: it is drawn falling until
/// it is down in the water, not crawling over it.
#[test]
fn a_body_only_just_in_is_not_yet_drawn_swimming() {
    let mut w = in_the_lake(44.0, 688.0);
    // It is 14 m deep there: up to the surface's line.
    for _ in 0..300 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let line = w.players[0].pos.y;
    let up = |v: f32| Fx::from_raw(line.raw() + fx(v).raw());
    w.players[0].pos.y = up(1.0);
    assert!(sim::water::afloat(&w.players[0], &w.terrain()));
    assert!(!view::interpolate(&w, &w, 1.0).players[0].afloat);
    w.players[0].pos.y = up(0.3);
    assert!(view::interpolate(&w, &w, 1.0).players[0].afloat);
}

/// From the catch to the push the hand stays where it is in the water while
/// the body goes on past it: a stroke is `water_stroke` of way.
#[test]
fn the_pulling_hand_holds_the_water() {
    let stroke = sim::tuning::water_stroke().to_f32_for_render();
    for class in [Class::Champion, Class::ShadowReaver, Class::DualMage] {
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..=20 {
            let u = 0.22 + 0.01 * i as f32;
            let body = skin(crawling(class, u));
            let z = body.origin[view::Joint::HandR.index()][2] + stroke * u;
            (lo, hi) = (lo.min(z), hi.max(z));
        }
        // The pull is 0.8 m of way; under a third of it slips.
        assert!(hi - lo < 0.26, "{class:?}: the hand slips {:.2} m", hi - lo);
    }
}

/// From a little past the depth the simulation swims her at, she is drawn
/// swimming and nothing else: the Underfall's lake is about two metres.
#[test]
fn two_metres_of_water_is_a_swim_and_no_walk() {
    let from = sim::tuning::water_swim_from().to_f32_for_render();
    for depth in [from + view::wade::EASE, 1.9, 2.1, 2.8] {
        let wade = view::wade::Wade { depth, sunk: 1.3 };
        assert_eq!(view::wade::swum(wade), 1.0, "{depth}");
    }
}

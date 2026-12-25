//! **Wading** (`view::wade`): up a shelving shore and back in, drawn off the
//! depth of the water alone, with no joint jumping anywhere on the way.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};
use view::play::{Crossfade, PoseInput, pose_for};
use view::skeleton::{Joint, Skeleton, build_for, solve};
use view::wade::Wade;

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// Player one on the Underfall lake's shelving shore at (x, 470): dry at 18,
/// over its head past 34, facing `face` along x.
fn on_the_shore(class: Class, x: f32, face: f32) -> World {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let at = V3::new(fx(x), fx(3.0), fx(470.0));
    let y = w.terrain().ground_under(at);
    w.players[0].pos = V3::new(fx(x), y, fx(470.0));
    w.players[0].vel = V3::ZERO;
    w.players[0].facing = V3::new(fx(face), Fx::ZERO, Fx::ZERO);
    w
}

/// Joint places over the surface of the world (height) and about the feet.
fn drawn(input: PoseInput, fade: &mut Crossfade, feet: f32) -> [[f32; 3]; 6] {
    let skeleton = Skeleton::new(build_for(input.class));
    let skin = solve(&skeleton, &fade.pose(input, 1.0 / 60.0));
    [
        Joint::Root,
        Joint::Head,
        Joint::HandL,
        Joint::HandR,
        Joint::FootL,
        Joint::FootR,
    ]
    .map(|j| {
        let [x, y, z] = skin.origin[j.index()];
        [x, y + feet, z]
    })
}

/// The furthest any of hips-and-head, hands, and feet go in one frame, on a
/// walk of `frames` from `x`, and how deep it got.
fn walk(class: Class, x: f32, face: f32, frames: u32) -> ([f32; 3], f32, u32) {
    let mut w = on_the_shore(class, x, face);
    let mut fade = Crossfade::default();
    let (mut last, mut most, mut deepest, mut waded) = (None, [0.0f32; 3], 0.0f32, 0);
    // The wire's yaw: nought along +x, half a turn along -x.
    let yaw = if face > 0.0 { 0 } else { 1 << 15 };
    for i in 0..frames {
        let before = w.clone();
        let keys = if i < 20 { 0 } else { Input::W };
        w.advance([Input::looking_at(keys, yaw, 0), Input::new(0)]);
        let frame = view::interpolate(&before, &w, 1.0);
        let v = &frame.players[0];
        let input = PoseInput::of(v, class, &frame);
        let now = drawn(input, &mut fade, v.pos[1]);
        deepest = deepest.max(v.wade.map_or(0.0, |w| w.depth));
        waded += u32::from(v.wade.is_some());
        if let Some(was) = last
            && i > 25
        {
            let was: [[f32; 3]; 6] = was;
            for k in 0..6 {
                let d = (0..3).map(|c| (now[k][c] - was[k][c]).powi(2)).sum::<f32>();
                most[k / 2] = most[k / 2].max(d.sqrt());
            }
        }
        last = Some(now);
    }
    (most, deepest, waded)
}

#[test]
fn no_joint_jumps_from_land_to_deep_water_and_back() {
    for class in sim::class::ALL_CLASSES {
        // The dry walk the water's is measured against.
        let (dry, _, wet) = walk(class, 14.0, -1.0, 120);
        assert_eq!(wet, 0, "{class:?}: this stretch is dry");
        for (x, face) in [(19.0, 1.0), (43.0, -1.0)] {
            let (most, deepest, waded) = walk(class, x, face, 420);
            println!("{class:?} from {x}: {most:?} dry {dry:?} deepest {deepest}");
            assert!(deepest > 2.3 && waded > 100, "{class:?}: {deepest} {waded}");
            // Hips and head, hands, feet, metres in one frame.
            for (i, spare) in [0.07, 0.1, 0.1].into_iter().enumerate() {
                assert!(
                    most[i] <= dry[i].max([0.08, 0.14, 0.2][i]) + spare,
                    "{class:?} from {x}: {i} {most:?} against {dry:?}"
                );
            }
        }
    }
}

/// An input standing still in water `depth` deep, as the simulation has it
/// on either side of the swim's line, its feet `sunk` under the surface.
fn standing(class: Class, depth: f32, sunk: f32, speed: f32) -> PoseInput {
    let w = on_the_shore(class, 14.0, 1.0);
    let frame = view::interpolate(&w, &w, 1.0);
    let mut input = PoseInput::of(&frame.players[0], class, &frame);
    let afloat = depth >= sim::tuning::water_swim_from().to_f32_for_render();
    input.swimming = afloat;
    input.grounded = !afloat;
    input.wade = Some(Wade { depth, sunk });
    input.speed = speed;
    input.eased_speed = speed;
    input.travel = [0.0, speed];
    input.eased_travel = input.travel;
    input.sim_frame = 30;
    input.stride = 0.2;
    input
}

/// Height of the head and hips over the surface.
fn over_surface(input: PoseInput) -> [f32; 2] {
    let skeleton = Skeleton::new(build_for(input.class));
    let skin = solve(&skeleton, &pose_for(input));
    let sunk = input.wade.unwrap().sunk;
    [Joint::Root, Joint::Head].map(|j| skin.origin[j.index()][1] - sunk)
}

#[test]
fn the_swims_line_shows_nothing_whichever_side_the_water_is() {
    let float = sim::tuning::water_float().to_f32_for_render();
    for class in sim::class::ALL_CLASSES {
        for speed in [0.0, 2.1] {
            let wading = over_surface(standing(class, 1.59, 1.59, speed));
            // Just in, with its feet on the bed, and held up once it has risen.
            for sunk in [1.61, float] {
                let swimming = over_surface(standing(class, 1.61, sunk, speed));
                for k in 0..2 {
                    assert!(
                        (wading[k] - swimming[k]).abs() < 0.04,
                        "{class:?} {speed} {sunk}: {wading:?} {swimming:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_wader_lifts_its_knees_at_the_knee_and_holds_its_arms_up_at_the_waist() {
    let skin = |depth: f32, stride: f32| {
        let mut input = standing(Class::Champion, depth, depth, 3.0);
        input.stride = stride;
        let skeleton = Skeleton::new(build_for(input.class));
        solve(&skeleton, &pose_for(input))
    };
    let highest = |depth: f32, j: Joint| {
        (0..40)
            .map(|i| skin(depth, i as f32 / 40.0).origin[j.index()][1])
            .fold(0.0f32, f32::max)
    };
    let (dry, knee, waist) = (0.03, 0.45, 1.1);
    assert!(highest(knee, Joint::FootL) > highest(dry, Joint::FootL) + 0.12);
    assert!(highest(knee, Joint::FootL) > 0.4);
    assert!(highest(waist, Joint::FootL) < highest(dry, Joint::FootL));
    let hands = (highest(waist, Joint::HandR), highest(dry, Joint::HandR));
    assert!(hands.0 > hands.1 + 0.2, "{hands:?}");
}

#[test]
fn a_treading_swimmer_sits_low_and_bobs_and_on_land_nobody_wades() {
    let float = sim::tuning::water_float().to_f32_for_render();
    let heads: Vec<f32> = (0..96)
        .map(|f| {
            let mut input = standing(Class::Champion, 2.9, float, 0.0);
            input.sim_frame = f;
            over_surface(input)[1]
        })
        .collect();
    let (low, high) = heads
        .iter()
        .fold((9.0f32, -9.0f32), |(l, h), &v| (l.min(v), h.max(v)));
    // The head joint is at the neck's top: chin at the water.
    assert!(low > -0.25 && high < 0.3, "{low} {high}");
    assert!(high - low > 0.12, "{low} {high}");
    let w = World::new();
    assert!(view::interpolate(&w, &w, 1.0).players[0].wade.is_none());
    let w = on_the_shore(Class::Champion, 14.0, 1.0);
    assert!(view::interpolate(&w, &w, 1.0).players[0].wade.is_none());
}

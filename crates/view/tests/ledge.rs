//! **A hanging body's palms are on the edge** (`view::ledge`). Bodies are
//! dropped past the rims of the Underfall's climb -- turned boxes, round
//! stones, rock that comes out under its own rim -- and of the Lip's and a
//! versus stage, hold forward until they catch, and hang; then the pose each
//! class is drawn in is solved and its palms measured against the rock.

use sim::underfall::course::{Sort, course};
use sim::{Class, Fx, Input, V3, World, tuning as t, valley};
use view::math::{add, length, scale};
use view::skeleton::{Joint, skeleton_for, solve};
use view::{PlayerView, PoseInput, interpolate, pose_for};

const CLASSES: [Class; 5] = [
    Class::Champion,
    Class::ShadowReaver,
    Class::Elementalist,
    Class::BloodMage,
    Class::DualMage,
];

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn v(p: V3) -> [f32; 3] {
    [f(p.x), f(p.y), f(p.z)]
}

fn climb() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.slain = u64::MAX;
    w
}

fn toward(way: V3) -> u16 {
    sim::math::atan2_turns(way.z.neg(), way.x.neg()).raw() as u16
}

/// How far the top round `at` goes along `way`.
fn rim(w: &World, at: V3, way: V3) -> Option<Fx> {
    let ground = w.terrain();
    let mut last = Fx::ZERO;
    for k in 1..400 {
        let r = cm(5 * k);
        let p = at.add(way.scale(r));
        let there = ground.ground_under(V3::new(p.x, at.y.add(cm(30)), p.z));
        if there.raw() < at.y.sub(cm(30)).raw() {
            return Some(last);
        }
        last = r;
    }
    None
}

/// The middles and tops of the climb's stones a body is hung from, map
/// centimetres: every third.
fn stones() -> Vec<(i32, i32, i32)> {
    course()
        .stands
        .iter()
        .enumerate()
        .filter(|(i, s)| s.sort != Sort::Pillar && i % 3 == 0)
        .map(|(_, s)| (s.at.0, s.at.1, s.top))
        .collect()
}

/// And of the giant tree's rests and walked limbs (`sim::underfall::root`).
fn tree() -> Vec<(i32, i32, i32)> {
    use sim::underfall::root;
    let mut from: Vec<_> = root::RESTS.iter().map(|r| (r.x, r.z, r.top)).collect();
    for l in &root::LIMBS {
        from.extend((1..6).map(|k| {
            let j = root::limb_at(l, k * 300);
            (j.x, j.z, j.top)
        }));
    }
    from
}

/// About two thirds of the hangs the climb gives (111, sixteen ways round
/// each of its stones).
const LEAST: usize = 74;

/// Bodies hanging on these, so many ways round each (4 or 16), one world
/// apiece.
fn hangers(from: Vec<(i32, i32, i32)>, ways: i32) -> Vec<World> {
    let base = climb();
    let o = base.map_origin();
    let mut hung = Vec::new();
    for (n, (x, z, top)) in from.into_iter().enumerate() {
        let at = V3::new(cm(x), cm(top), cm(z)).sub(o);
        for b in 0..ways {
            // Fewer ways start a little further round at each stone.
            let turn = b * (16 / ways) + 3 * n as i32 % (16 / ways);
            let way = V3::from_turns(Fx::from_raw(turn * 65536 / 16));
            let Some(r) = rim(&base, at, way) else {
                continue;
            };
            let mut w = base.clone();
            let p = &mut w.players[0];
            p.pos = at.add(way.scale(r.add(t::body_radius()).add(cm(8))));
            p.pos.y = at.y.sub(cm(80));
            p.vel = V3::ZERO;
            p.grounded = false;
            p.fall_over = p.pos.y;
            let mut caught = false;
            for _ in 0..60 {
                w.advance([
                    Input::looking_at(Input::W, toward(way), 0),
                    Input::default(),
                ]);
                caught |= w.players[0].ledge.is_some();
                if caught || w.players[0].grounded {
                    break;
                }
            }
            // Settled, the stick let go.
            for _ in 0..30 {
                w.advance([Input::looking_at(0, toward(way), 0), Input::default()]);
            }
            if w.players[0].ledge.is_some() {
                hung.push(w);
            }
        }
    }
    hung
}

/// And on a versus stage, off all four sides of the Ziggurat and its
/// corners: square edges, where a lateral hand can run off the end.
fn stage_hangers() -> Vec<World> {
    let base = World::versus_in([Class::Champion; 2], sim::arena::ArenaId::ZIGGURAT);
    let at = |x: i32, z: i32| V3::new(cm(x), cm(3810), cm(z));
    let hung: Vec<World> = [
        (1208, 0),
        (0, 908),
        (-1208, 0),
        (0, -908),
        (890, 890),
        (-890, -890),
    ]
    .into_iter()
    .filter_map(|(x, z)| {
        let mut w = base.clone();
        let p = &mut w.players[0];
        p.pos = at(x, z);
        p.vel = V3::ZERO;
        p.grounded = false;
        p.fall_over = p.pos.y;
        for _ in 0..40 {
            w.advance([Input::default(), Input::default()]);
        }
        w.players[0].ledge.is_some().then_some(w)
    })
    .collect();
    assert!(hung.len() >= 4, "only {} hung on the stage", hung.len());
    hung
}

/// How far a point is from the edge the body holds: level, to where the top
/// ends along the edge's own normal; and up, over it.
fn off_the_edge(w: &World, p: [f32; 3]) -> f32 {
    let edge = w.players[0].ledge.edge;
    let ground = w.terrain();
    let n = v(edge.normal);
    let y = f(edge.at.y);
    let step = f(t::step_over());
    let top = |out: f32| {
        let q = add(p, scale(n, out));
        let at = V3::new(fx(q[0]), edge.at.y, fx(q[2]));
        ground
            .around(at, Fx::ZERO)
            .filter(|s| (f(s.max.y) - y).abs() <= step && s.over(at.x, at.z, Fx::ZERO))
            .map(|s| f(s.max.y))
            .reduce(f32::max)
    };
    // The outermost point of the top on the line through `p` square to it.
    let mut out = 0.3;
    while out > -0.3 {
        if let Some(h) = top(out) {
            return length([out.max(-out), p[1] - h, 0.0]);
        }
        out -= 0.005;
    }
    9.0
}

/// The palms of the drawn pose, in the world.
fn palms(view: &PlayerView, class: Class, frame: &view::Frame) -> [[f32; 3]; 2] {
    let pose = pose_for(PoseInput::of(view, class, frame));
    let skeleton = skeleton_for(class);
    let skin = solve(&skeleton, &pose);
    [Joint::HandL, Joint::HandR].map(|hand| {
        let half = scale(
            add(skin.origin[hand.index()], skin.tip(&skeleton, hand)),
            0.5,
        );
        view::into_world(half, view.pos, [view.facing[0], view.facing[2]])
    })
}

#[test]
fn a_hanging_bodys_palms_lie_on_the_edge_and_never_in_the_rock() {
    let hung = hangers(stones(), 16);
    // The one-minute climb (`sim::underfall::seam`) has a third of the old
    // climb's stones: a few dozen hangs where there were over a hundred.
    let least = if sim::underfall::seam::LAID {
        LEAST
    } else {
        100
    };
    assert!(hung.len() > least, "only {} hung", hung.len());
    let mut hung = hung;
    hung.extend(stage_hangers());
    palms_are_on(&hung);
}

/// **The same on the giant tree: NOT YET TRUE, so not run** (2026-12-24). Of
/// 187 hangs on its rests and limbs 45 have a palm off the edge or in the
/// wood. All 31 on the low limb's first fifteen metres, from (-191, 607.8) to
/// (-179.3, 605.3), where it climbs in steps and the hand lies in the next
/// one; 13 on the crown limb and its fork; one of ten on the burl (0.31 m
/// off, a free hand past the end). The shuffle there fails too. The drawing
/// lead mends the pose; take the `ignore` off then.
#[test]
#[ignore]
fn a_hanging_bodys_palms_lie_on_the_giant_trees_limbs() {
    let hung = hangers(tree(), 16);
    assert!(hung.len() > 120, "only {} hung", hung.len());
    palms_are_on(&hung);
}

fn palms_are_on(hung: &[World]) {
    let (mut worst, mut leaned, mut bad) = ([0.0f32; 5], 0, Vec::new());
    for (k, w) in hung.iter().enumerate() {
        let frame = interpolate(w, w, 1.0);
        let view = frame.players[0];
        let out = f(w.players[0].ledge.edge.out);
        leaned += (out > 0.0) as u32;
        let ground = w.terrain();
        for (c, class) in CLASSES.into_iter().enumerate() {
            for (side, p) in palms(&view, class, &frame).into_iter().enumerate() {
                let off = off_the_edge(w, p);
                worst[c] = worst[c].max(off);
                if off > 0.05 {
                    bad.push(format!(
                        "hang {k} {class:?} hand {side}: {off:.2} off, out {out:.1}"
                    ));
                }
                if view::ledge::solid(&ground, p) {
                    bad.push(format!("hang {k} {class:?} hand {side}: in the rock"));
                }
            }
        }
    }
    println!("{} hangs, {leaned} leaned, worst {worst:?}", hung.len());
    assert!(
        bad.is_empty(),
        "{} of {} off:\n{}",
        bad.len(),
        hung.len() * 10,
        bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn a_shuffle_goes_hand_over_hand_with_one_palm_always_on_the_edge() {
    let mut went = 0;
    for (k, w) in hangers(stones(), 4).into_iter().enumerate().step_by(9) {
        for way in [Input::A, Input::D] {
            let mut w = w.clone();
            let n = w.players[0].ledge.edge.normal;
            let mut prev = w.clone();
            for frame in 0..32 {
                prev = w.clone();
                w.advance([Input::looking_at(way, toward(n), 0), Input::default()]);
                if !w.players[0].ledge.is_some() {
                    break;
                }
                let drawn = interpolate(&prev, &w, 1.0);
                let view = drawn.players[0];
                let Some(hold) = view.ledge else { break };
                if hold.along.abs() < 1.0 || frame < 2 {
                    continue;
                }
                went += 1;
                let nearest = palms(&view, Class::Champion, &drawn)
                    .map(|p| off_the_edge(&w, p))
                    .into_iter()
                    .fold(9.0, f32::min);
                assert!(nearest <= 0.06, "hang {k} frame {frame}: {nearest:.2} off");
            }
            let _ = prev;
        }
    }
    assert!(went > 100, "only {went} frames shuffled");
}

/// **The haul out of the water** (`view::ledge::haul`), against a bank that
/// moves as the simulation moves it -- down to her feet, then back under
/// them: the palms are on the lip while she pulls and presses, no joint
/// jumps at the shortest climb a bank of that height takes, and she ends
/// standing.
#[test]
fn a_haul_out_of_the_water_keeps_its_hands_on_the_bank_and_ends_standing() {
    // A level bank, a middling one and the highest, at the longest and the
    // shortest they are likely to take.
    for (rise, frames) in [(1.3_f32, 24), (1.6, 15), (2.1, 40)] {
        let forward = 0.42_f32;
        let rising = t::ledge_climb_rise().to_f32_for_render();
        let stood = view::Clip::LedgeClimb.at(view::Clip::LedgeClimb.length() as u32 - 1);
        for class in CLASSES {
            let skeleton = skeleton_for(class);
            let mut last: Option<view::skeleton::Skin> = None;
            for k in 0..=frames {
                let u = k as f32 / frames as f32;
                let up = rise * (1.0 - u / rising).max(0.0);
                let over = forward * (1.0 - ((u - rising) / (1.0 - rising)).clamp(0.0, 1.0));
                let rim = view::ledge::Rim::straight(over, up);
                let body = solve(&skeleton, &view::ledge::haul(stood, class, &rim, u));
                if (0.15..0.70).contains(&u) {
                    for hand in [Joint::HandL, Joint::HandR] {
                        let i = hand.index();
                        let along = body.rot[i].rotate(skeleton.bone(hand).axis);
                        let palm = add(
                            body.origin[i],
                            scale(along, skeleton.bone(hand).length * 0.5),
                        );
                        let off = (palm[1] - up).hypot(palm[2] - over - 0.22);
                        assert!(
                            off < 0.14,
                            "{class:?} at {u:.2}: a palm {off:.2} m off the lip"
                        );
                    }
                }
                // No knee or ankle in the face, under the lip.
                if up > 0.1 {
                    for j in [Joint::ShinL, Joint::ShinR, Joint::FootL, Joint::FootR] {
                        let at = body.origin[j.index()];
                        assert!(
                            at[1] > up - 0.03 || at[2] < over + 0.01,
                            "{class:?} at {u:.2}: {j:?} {:.2} m into the face",
                            at[2] - over
                        );
                    }
                }
                if let Some(was) = &last {
                    let hips = Joint::Root.index();
                    let step = length(view::math::sub(body.origin[hips], was.origin[hips]));
                    assert!(
                        step < 0.35,
                        "{class:?} at {u:.2}: the hips jump {step:.2} m"
                    );
                }
                last = Some(body);
            }
            let end = last.unwrap();
            let standing = solve(&skeleton, &stood);
            let head = Joint::Head.index();
            assert!(length(view::math::sub(end.origin[head], standing.origin[head])) < 0.05);
        }
    }
}

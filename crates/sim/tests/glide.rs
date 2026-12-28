//! **A pod's glide** (`sim::glide`): taken by jumping into it, flown toward
//! the look, let go by a jump, ended by water, ground and blows, and grown back.
//! The pods are on the map (`glide::LAID`); each test hangs them afresh.

use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::glide::{self, NEVER, PODS};
use sim::underfall::root::{self, ROOTS};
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
        // The two on the limbs: the low pod over the root has its own test.
        for k in 0..2 {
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
            // Ended by the ground or the water, and nothing is charged.
            let p = &w.players[0];
            println!(
                "  ended at {:?}, vel {:?}",
                (f(p.pos.x), f(p.pos.y), f(p.pos.z)),
                p.vel
            );
            assert!(
                p.grounded || water::afloat(p, &w.terrain()),
                "{class:?} {k}: left in the air"
            );
            for _ in 0..30 {
                w.advance([Input::default(); 2]);
            }
            assert!(
                w.players[0].health == health,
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

// ------------------------------------------------------------------ walls

thread_local! {
    /// Frames with the middle inside and the deepest, the same for the head,
    /// and frames in all.
    static SUNK: std::cell::Cell<[(u32, f32); 3]> = const { std::cell::Cell::new([(0, 0.0); 3]) };
}

/// How deep inside the solids a point is: nought outside them all.
fn sunk(w: &World, at: V3) -> f32 {
    use sim::arena::Shape;
    let t = w.terrain();
    let mut most = 0.0f32;
    for s in t.around(at, Fx::ONE) {
        let y = f(at.y);
        let under = (y - f(s.min.y)).min(f(s.max.y) - y);
        if under <= 0.0 {
            continue;
        }
        let (mx, mz) = s.middle();
        let (dx, dz) = (f(at.x) - f(mx), f(at.z) - f(mz));
        let side = match s.shape {
            Shape::Round { bottom, top, .. } => {
                let k = (y - f(s.min.y)) / (f(s.max.y) - f(s.min.y));
                f(bottom) + (f(top) - f(bottom)) * k - dx.hypot(dz)
            }
            Shape::Turned {
                half,
                half_wide,
                cos,
                sin,
            } => (f(half) - (dx * f(cos) + dz * f(sin)).abs())
                .min(f(half_wide) - (dz * f(cos) - dx * f(sin)).abs()),
            Shape::Box => (f(at.x) - f(s.min.x))
                .min(f(s.max.x) - f(at.x))
                .min(f(at.z) - f(s.min.z))
                .min(f(s.max.z) - f(at.z)),
            _ => 0.0,
        };
        most = most.max(side.min(under));
    }
    most
}

/// Hold a pod from `from` (map metres) looking at `to` to the end, and then
/// walk off. Lower every second on the way down, ends on the ground or in
/// the water or at a ledge, costs nothing, and is not held where it ends.
/// What went wrong, if anything did.
fn held_into(w0: &World, from: (f32, f32, f32), to: (f32, f32)) -> Option<String> {
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut w = w0.clone();
    let origin = w.map_origin();
    let at = V3::new(fx(from.0), fx(from.1), fx(from.2)).sub(origin);
    // Inside the wood to start with: not a place a body can be.
    let clear = w.terrain().resolve(at, V3::ZERO, false);
    if f(clear.pos.sub(at).len()) > 0.02 || clear.grounded {
        return None;
    }
    let yaw = sim::math::atan2_turns(fx(to.1 - from.2), fx(to.0 - from.0)).raw() as u16;
    let look = Input::looking_at(0, yaw, 0);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = false;
    p.facing = V3::from_turns(look.aim_turns());
    p.glide = 1;
    let health = p.health;
    let what = |w: &World, why: &str| {
        let p = w.players[0].pos.add(w.map_origin());
        Some(format!(
            "from {from:?} toward {to:?}: {why} at ({:.1}, {:.1}, {:.1})",
            f(p.x),
            f(p.y),
            f(p.z)
        ))
    };
    let (mut frames, mut was) = (0, from.1);
    while w.players[0].glide > 0 {
        w.advance([look, Input::default()]);
        frames += 1;
        // Her middle and her head, and how deep in the wood they are.
        let p = w.players[0].pos;
        for (k, up) in [(0, 0.9), (1, 1.7)] {
            let deep = sunk(&w, p.add(V3::new(Fx::ZERO, fx(up), Fx::ZERO)));
            if deep > 0.0 {
                SUNK.with(|s| {
                    let mut v = s.get();
                    v[k].0 += 1;
                    v[k].1 = v[k].1.max(deep);
                    s.set(v);
                });
            }
        }
        SUNK.with(|s| {
            let mut v = s.get();
            v[2].0 += 1;
            s.set(v);
        });
        if sunk(&w, p.add(V3::new(Fx::ZERO, fx(0.9), Fx::ZERO))) > 0.0 {
            return what(&w, "her middle is in the wood");
        }
        // The first second is spent drawing up.
        if frames % 60 == 0 && w.players[0].glide > 0 {
            let y = f(w.players[0].pos.y);
            if y > was - 1.0 {
                return what(&w, "not sinking");
            }
            was = y;
        }
        if frames > 3600 {
            return what(&w, "never came down");
        }
    }
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let p = &w.players[0];
    if !(p.grounded || p.ledge.is_some() || water::afloat(p, &w.terrain())) {
        return what(&w, "left in the air");
    }
    if p.health != health {
        return what(&w, "hurt");
    }
    // Walks or swims off, one of eight ways.
    let here = p.pos;
    let off = (0..8u16).any(|i| {
        let mut v = w.clone();
        for n in 0..180 {
            let bits = if n % 60 < 15 {
                Input::W | Input::SPACE
            } else {
                Input::W
            };
            v.advance([Input::looking_at(bits, i * 8192, 0), Input::default()]);
        }
        f(v.players[0].pos.sub(here).flat_len()) > 3.0
    });
    if !off {
        return what(&w, "held fast");
    }
    None
}

fn metres(v: i32) -> f32 {
    v as f32 / 100.0
}

#[test]
fn a_glider_held_into_the_trunk_sinks_down_it() {
    let w = world(Class::Champion);
    let axis = (metres(root::AXIS.0), metres(root::AXIS.1));
    // The measure does see the wood.
    let inside = V3::new(
        Fx::from_raw((axis.0 * 65536.0) as i32),
        Fx::from_int(40),
        Fx::from_raw((axis.1 * 65536.0) as i32),
    );
    assert!(sunk(&w, inside.sub(w.map_origin())) > 1.0);
    let mut bad = Vec::new();
    for k in 0..32u16 {
        for y in [20.0, 40.0, 70.0] {
            let turn = k * 2048;
            let a = turn as f32 / 65536.0 * std::f32::consts::TAU;
            let r = metres(root::shaft_radius((y * 100.0) as i32, turn)) + 2.0;
            let from = (axis.0 + r * a.cos(), y, axis.1 + r * a.sin());
            bad.extend(held_into(&w, from, axis));
        }
    }
    eprintln!("trunk: (middle, head, all) {:?}", SUNK.with(|s| s.get()));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The inside corners: between each root and the shaft, from either side,
/// pressed into the angle.
#[test]
fn a_glider_held_into_a_roots_corner_comes_down() {
    let w = world(Class::Champion);
    let axis = (metres(root::AXIS.0), metres(root::AXIS.1));
    let mut bad = Vec::new();
    let mut tried = 0;
    for r in ROOTS.iter() {
        let len = root::root_length(r);
        // Where it comes out of the bark.
        let out = (0..len)
            .step_by(100)
            .map(|s| root::root_at(r, s))
            .find(|n| {
                let (dx, dz) = (metres(n.x) - axis.0, metres(n.z) - axis.1);
                let turn = (dz.atan2(dx) / std::f32::consts::TAU * 65536.0) as i32 as u16;
                dx.hypot(dz) > metres(root::shaft_radius(n.crest, turn))
            });
        let Some(n) = out else { continue };
        let at = (metres(n.x), metres(n.z));
        let (dx, dz) = (at.0 - axis.0, at.1 - axis.1);
        let long = dx.hypot(dz);
        let along = (dx / long, dz / long);
        for side in [-1.0f32, 1.0] {
            let across = (-along.1 * side, along.0 * side);
            for (wide, high) in [(2.0, 4.0), (6.0, 12.0), (12.0, 25.0)] {
                let d = metres(n.foot) + wide;
                let from = (
                    at.0 + across.0 * d + along.0 * 4.0,
                    metres(n.crest) * 0.3 + high,
                    at.1 + across.1 * d + along.1 * 4.0,
                );
                // Into the angle, and along the flank toward the shaft.
                for to in [(at.0 - along.0 * 6.0, at.1 - along.1 * 6.0), axis] {
                    tried += 1;
                    bad.extend(held_into(&w, from, to));
                }
            }
        }
    }
    assert!(tried > 60, "{tried}");
    eprintln!("corners: (middle, head, all) {:?}", SUNK.with(|s| s.get()));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The root's first pod, taken from the floor by a jump and flown along the
/// root: every mover and the Novice, a standing jump and a running one.
#[test]
fn the_low_pod_is_taken_from_the_ground_and_lands_on_the_root() {
    const WEST: u16 = 0x8000;
    assert_eq!(PODS[..2], [(-11810, 6620, 59850), (-12644, 4590, 54900)]);
    let mut bodies: Vec<(Class, bool)> = MOVERS.iter().map(|&c| (c, false)).collect();
    bodies.push((Class::Champion, true));
    let cm = sim::arena::cm;
    for (class, novice) in bodies {
        for stand in [true, false] {
            let mut w = world(class);
            if novice {
                w.players[0].kit = sim::salvage::Carry::novice();
            }
            w.pods = [NEVER, NEVER, 0];
            let o = w.map_origin();
            let from = if stand { PODS[2].0 + 60 } else { -10040 };
            let at = V3::new(cm(from), cm(70), cm(63540)).sub(o);
            {
                let p = &mut w.players[0];
                p.pos = at;
                p.vel = V3::ZERO;
                p.grounded = true;
                p.fall_over = at.y;
            }
            for _ in 0..20 {
                w.advance([Input::looking_at(0, WEST, 0), Input::default()]);
            }
            let health = w.players[0].health;
            let (mut taken, mut held) = (false, 0);
            for fr in 0..300 {
                let bits = if taken {
                    Input::W
                } else {
                    (if stand { 0 } else { Input::W }) | if fr < 12 { Input::SPACE } else { 0 }
                };
                w.advance([Input::looking_at(bits, WEST, 0), Input::default()]);
                if w.players[0].glide > 0 {
                    taken = true;
                }
                if taken {
                    held += 1;
                    if w.players[0].glide == 0 {
                        break;
                    }
                }
            }
            // A standing jump under it always takes it; a running one when it
            // is timed so that it meets it.
            if !stand && !taken {
                continue;
            }
            let who = format!("{class:?} novice {novice} stand {stand}");
            assert!(taken && w.players[0].glide == 0, "{who}: never took it");
            let p = &w.players[0];
            assert!(p.grounded, "{who}: left in the air");
            // Down on the same root: its nose or its ramp, under 4 m up.
            let end = p.pos.add(o);
            assert!(
                f(end.x) < -100.0 && f(end.x) > -116.0 && f(end.y) < 4.0 && f(end.y) > 0.3,
                "{who}: came down at ({}, {}, {})",
                f(end.x),
                f(end.y),
                f(end.z)
            );
            assert!(p.health == health, "{who}: a landing from it is free");
            assert!(held < 120, "{who}: {held} frames");
        }
    }
}

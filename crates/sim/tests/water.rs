//! **Water a body wades and swims in** (`sim::water`, the owner 2026-12-20).
//!
//! Knee deep or less walks as on land; the slowing eases in to the waist and
//! on to the swim's pace over the head; over its head a body hangs at the
//! surface and never touches the bed; a swimmer reaches the bank and climbs
//! out, for every mover; a swimmer attacks and dodges and does not jump or
//! guard (`tests/water_fight.rs` has the fighting itself); a creature
//! on foot does not walk into deep water; and the swim is the same on a
//! rollback.

use sim::arena::{ArenaId, Terrain};
use sim::class::{ALL_CLASSES, MOVERS};
use sim::state::Action;
use sim::{Class, Fx, Input, V3, World, tuning, valley, water};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

/// Depth of water at a point, metres (nought on dry ground).
fn depth(t: &Terrain, x: f32, z: f32) -> f32 {
    t.water_depth_at(sim::atlas::lower_land(fx(x), fx(z)))
        .map_or(0.0, f)
}

fn aim_at(dx: f32, dz: f32) -> u16 {
    sim::math::atan2_turns(fx(dz), fx(dx)).raw() as u16
}

/// Stand player 0 at a point on whatever is under it.
fn stand(w: &mut World, x: f32, z: f32) {
    let t = w.terrain();
    let y = t.ground_under(V3::new(fx(x), fx(60.0), fx(z)));
    let p = &mut w.players[0];
    p.pos = V3::new(fx(x), y, fx(z));
    p.vel = V3::ZERO;
    p.grounded = true;
}

fn flat(a: V3, b: V3) -> f32 {
    let (dx, dz) = (f(b.x) - f(a.x), f(b.z) - f(a.z));
    (dx * dx + dz * dz).sqrt()
}

/// Walk toward a point (forward held, looking at it) for `frames`.
fn go(w: &mut World, to: (f32, f32), frames: u32) {
    for _ in 0..frames {
        let p = w.players[0].pos;
        let aim = aim_at(to.0 - f(p.x), to.1 - f(p.z));
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
    }
}

/// The pace over 20 frames along +x from a point, metres a second.
fn pace_at(class: Class, x: f32, z: f32) -> f32 {
    let mut w = world(class);
    stand(&mut w, x, z);
    // Settle: one still frame, so a fall to the floor is not in the pace.
    w.advance([Input::new(0), Input::new(0)]);
    let from = w.players[0].pos;
    for _ in 0..20 {
        w.advance([
            Input::looking_at(Input::W, aim_at(1.0, 0.0), 0),
            Input::new(0),
        ]);
    }
    flat(from, w.players[0].pos) / (20.0 / 60.0)
}

/// A point whose water is `lo..hi` deep, and stays so for 4 m either way along x.
fn spot(w: &World, lo: f32, hi: f32, near: (f32, f32)) -> (f32, f32) {
    let t = w.terrain();
    let mut best: Option<(f32, (f32, f32))> = None;
    for zi in 100..800 {
        for xi in -90..90 {
            let (x, z) = (xi as f32, zi as f32);
            let ok = (-4..=4).step_by(2).all(|d| {
                let v = depth(&t, x + d as f32, z);
                v >= lo && v <= hi
            });
            if ok {
                let d = (x - near.0).hypot(z - near.1);
                if best.is_none_or(|(b, _)| d < b) {
                    best = Some((d, (x, z)));
                }
            }
        }
    }
    best.unwrap_or_else(|| panic!("no water {lo}..{hi} m deep in the Underfall"))
        .1
}

#[test]
fn the_pace_in_water_eases_in_with_depth() {
    // The curve itself: land speed to the knee, the waist's share at the
    // waist, the swim's over the head, and never a step up on the way down.
    let knee = tuning::water_knee();
    assert_eq!(water::pace(Fx::ZERO), Fx::ONE);
    assert_eq!(water::pace(knee), Fx::ONE);
    assert_eq!(
        water::pace(tuning::water_waist()),
        tuning::water_waist_slow()
    );
    assert_eq!(
        water::pace(tuning::water_swim_from()),
        tuning::water_swim_speed()
    );
    assert_eq!(water::pace(Fx::from_int(30)), tuning::water_swim_speed());
    let mut last = Fx::ONE;
    for cm in 0..400 {
        let p = water::pace(Fx::ratio(cm, 100));
        assert!(p.raw() <= last.raw(), "the pace rose at {cm} cm");
        last = p;
    }
}

#[test]
fn walking_in_water_is_land_speed_to_the_knee_then_slower_then_a_swim() {
    for class in MOVERS {
        let w = world(class);
        let dry = spot_dry(&w);
        let ankle = spot(&w, 0.12, 0.38, (0.0, 450.0));
        let waist = spot(&w, 0.8, 1.0, (0.0, 450.0));
        let head = spot(&w, 2.4, 3.5, (0.0, 420.0));
        let land = pace_at(class, dry.0, dry.1);
        let a = pace_at(class, ankle.0, ankle.1);
        let b = pace_at(class, waist.0, waist.1);
        let c = pace_at(class, head.0, head.1);
        eprintln!("{class:?}: land {land:.2} ankle {a:.2} waist {b:.2} head {c:.2} m/s");
        assert!(
            (a - land).abs() < 0.15,
            "{class:?}: ankle deep {a} is not land speed {land}"
        );
        assert!(
            b < land * 0.8,
            "{class:?}: the waist {b} is not slower than land {land}"
        );
        // The decided pair (0.55 swimming, 0.75 at the waist) is a swim at
        // about three quarters of a waist-deep wade.
        assert!(
            c < b * 0.8,
            "{class:?}: swimming {c} is not slower than the waist {b}"
        );
        let swim = f(tuning::move_speed().mul(tuning::water_swim_speed()));
        assert!(
            (c - swim).abs() < 0.3,
            "{class:?}: swims at {c}, the knob says {swim}"
        );
    }
}

/// Some dry ground on the plain.
fn spot_dry(w: &World) -> (f32, f32) {
    let t = w.terrain();
    for z in 230..290 {
        if (-2..=2).all(|d| depth(&t, d as f32 * 2.0, z as f32) == 0.0) {
            return (0.0, z as f32);
        }
    }
    panic!("no dry ground");
}

#[test]
fn over_its_head_the_body_stays_at_the_surface_and_never_touches_the_bed() {
    for class in MOVERS {
        let mut w = world(class);
        let (x, z) = spot(&w, 2.4, 3.5, (0.0, 420.0));
        stand(&mut w, x, z);
        let t = w.terrain();
        let mut lowest = f32::MAX;
        let mut gap = f32::MAX;
        for frame in 0..600u32 {
            // Stand still, then swim along the deep.
            let keys = if frame > 120 { Input::W } else { 0 };
            w.advance([Input::looking_at(keys, aim_at(0.0, 1.0), 0), Input::new(0)]);
            let p = w.players[0].pos;
            let bed = f(t.relief_at(sim::atlas::lower_land(p.x, p.z)));
            let d = depth(&t, f(p.x), f(p.z));
            if d >= f(tuning::water_swim_from()) && frame > 60 {
                lowest = lowest.min(f(p.y));
                gap = gap.min(f(p.y) - bed);
            }
        }
        let float = f(tuning::water_float());
        assert!(
            lowest > -float - 0.1,
            "{class:?}: sank to {lowest}, the line is -{float}"
        );
        assert!(gap > 0.5, "{class:?}: came within {gap} of the bed");
        assert!(
            !w.players[0].grounded,
            "{class:?}: a swimmer is not standing on anything"
        );
    }
}

#[test]
fn a_fall_into_deep_water_is_soft_and_leaves_the_body_at_the_surface() {
    let mut w = world(Class::Champion);
    let (x, z) = spot(&w, 2.4, 3.5, (0.0, 420.0));
    stand(&mut w, x, z);
    w.players[0].pos.y = fx(40.0);
    w.players[0].grounded = false;
    w.players[0].fall_over = fx(40.0);
    let health = w.players[0].health;
    for _ in 0..240 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    assert_eq!(w.players[0].health, health, "water broke the fall");
    assert!(f(w.players[0].pos.y) > -1.5);
}

#[test]
fn a_swimmer_reaches_the_bank_and_climbs_out() {
    for class in MOVERS {
        let mut w = world(class);
        // From the middle of the deep channel to the bar's dry ground.
        stand(&mut w, 0.0, 420.0);
        let t = w.terrain();
        let mut swam = false;
        let mut out_at = None;
        for frame in 0..4000u32 {
            go(&mut w, (0.0, 500.0), 1);
            let p = w.players[0].pos;
            swam |= water::afloat(&w.players[0], &t);
            if depth(&t, f(p.x), f(p.z)) == 0.0 && w.players[0].grounded {
                out_at = Some(frame);
                break;
            }
        }
        assert!(swam, "{class:?} never swam");
        eprintln!("{class:?}: out after {:?} frames", out_at);
        assert!(
            out_at.is_some(),
            "{class:?}: still in at {:?}",
            w.players[0].pos
        );
    }
}

#[test]
fn a_swimmer_is_lifted_onto_a_stone_or_bank_at_the_edge_and_not_onto_a_wall() {
    // The pond's pillar (12.9..15.7, 492.8..495.6): its top is 0.62 over the
    // surface, in water 2.2 deep, and a swimmer pressed against its side is
    // lifted onto it. (A slab hangs over it, 1 m higher, so in the game a
    // head meets it: the lift is the rule's, the headroom is the level's.)
    let mut w = world(Class::Champion);
    stand(&mut w, 19.0, 494.2);
    w.advance([Input::new(0), Input::new(0)]);
    let t = w.terrain();
    let swimmer = V3::new(fx(16.4), fx(-1.3), fx(494.2));
    let ahead = V3::new(fx(15.0), fx(-1.3), fx(494.2));
    let top = water::bank_at(&t, swimmer, ahead, Fx::ZERO).expect("a stone at the edge");
    assert!((f(top) - 0.62).abs() < 0.01, "lifted to {}", f(top));
    // Flat water beside it: nothing to climb. A face well over the surface
    // is a wall: the lift is for what a hand reaches.
    let open = V3::new(fx(25.0), fx(-1.3), fx(494.2));
    assert!(water::bank_at(&t, open, open, Fx::ZERO).is_none());
    assert!(
        water::bank_at(&t, swimmer, ahead, fx(-0.5)).is_none(),
        "a face 1.1 m over the surface"
    );
    // And it is in the step: a swimmer walked at the pillar rises out of the
    // water onto its edge.
    let mut w = world(Class::Champion);
    stand(&mut w, 19.0, 494.2);
    let mut rose = f32::MIN;
    for _ in 0..600 {
        go(&mut w, (14.0, 494.2), 1);
        rose = rose.max(f(w.players[0].pos.y));
    }
    assert!(rose > 0.1, "never lifted out: highest {rose}");
}

/// The owner, 2026-12-22: "turn it on with swimming at 55% and wading at
/// 75%".
#[test]
fn the_water_is_as_the_owner_decided() {
    assert!(tuning::water_fight());
    assert_eq!(tuning::water_swim_speed(), Fx::ratio(55, 100));
    assert_eq!(tuning::water_waist_slow(), Fx::ratio(75, 100));
}

#[test]
fn a_swimmer_attacks_and_dodges_but_cannot_jump_or_guard() {
    for class in ALL_CLASSES {
        let mut w = world(class);
        stand(&mut w, 0.0, 420.0);
        for _ in 0..90 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        assert!(water::afloat(&w.players[0], &w.terrain()));
        let y = w.players[0].pos.y;
        let swim = f(tuning::move_speed().mul(tuning::water_swim_speed()));
        // Swimming with the jump button worked: no jump, and no faster than a
        // swim.
        let mut peak = f(y);
        for frame in 0..90u32 {
            let keys = if frame % 4 < 2 {
                Input::W | Input::SPACE
            } else {
                Input::W
            };
            let from = w.players[0].pos;
            w.advance([Input::looking_at(keys, aim_at(0.0, 1.0), 0), Input::new(0)]);
            let p = &w.players[0];
            assert!(
                p.action.actionable(),
                "{class:?}: space began {:?}",
                p.action
            );
            let speed = flat(from, p.pos) * 60.0;
            assert!(speed < swim + 0.5, "{class:?}: moved at {speed}");
            peak = peak.max(f(p.pos.y));
        }
        // Every click and ability key, a dodge, and a jump, held.
        let all = Input::LEFT
            | Input::RIGHT
            | Input::SPECIAL
            | Input::SHIFT
            | Input::W
            | Input::SPACE
            | Input::MECHANIC
            | Input::MIDDLE
            | Input::SIDE_A
            | Input::SIDE_B
            | Input::KEY_F
            | Input::KEY_R;
        let mut began = false;
        for frame in 0..180u32 {
            // Press and release so every edge is seen; every other press
            // without `E`, which a Dual mage's holds over her clicks.
            let keys = match frame % 8 {
                0 | 1 => all,
                4 | 5 => all & !Input::MECHANIC,
                _ => Input::W,
            };
            w.advance([Input::looking_at(keys, aim_at(0.0, 1.0), 0), Input::new(0)]);
            let p = &w.players[0];
            began |= !p.action.actionable();
            assert!(
                !matches!(p.action, Action::Guard { .. }),
                "{class:?}: guarding at frame {frame}"
            );
            assert!(!p.grounded, "{class:?}: standing on the lake");
            peak = peak.max(f(p.pos.y));
        }
        assert!(began, "{class:?}: did nothing");
        assert!(
            peak < f(y) + 0.3,
            "{class:?}: jumped to {peak} from {}",
            f(y)
        );
        // Shift and a direction alone is a dodge.
        for _ in 0..240 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        w.advance([
            Input::looking_at(Input::SHIFT | Input::D, aim_at(0.0, 1.0), 0),
            Input::new(0),
        ]);
        assert!(
            matches!(w.players[0].action, Action::Dodge { .. }),
            "{class:?}: no dodge, {:?}",
            w.players[0].action
        );
    }
}

#[test]
fn a_creature_on_foot_does_not_walk_into_deep_water() {
    let w = world(Class::Champion);
    let t = w.terrain();
    // From the shallows into the deep channel and from dry ground into the
    // deep: refused. From the deep toward the shore: allowed.
    let shallow = V3::new(
        fx(0.0),
        t.relief_at(sim::atlas::lower_land(fx(0.0), fx(380.0))),
        fx(380.0),
    );
    let deep = V3::new(
        fx(0.0),
        t.relief_at(sim::atlas::lower_land(fx(0.0), fx(400.0))),
        fx(400.0),
    );
    assert!(depth(&t, 0.0, 380.0) < f(tuning::water_roam_deep()));
    assert!(depth(&t, 0.0, 400.0) > f(tuning::water_roam_deep()));
    assert!(sim::valley::roam::ground_step(&t, shallow, deep).is_none());
    // Out: a step along the deep toward shallower water, which a creature in
    // it can always make.
    let ok = (410..460).any(|z| {
        let a = V3::new(
            fx(0.0),
            t.relief_at(sim::atlas::lower_land(fx(0.0), fx(z as f32))),
            fx(z as f32),
        );
        let b = V3::new(
            fx(0.0),
            t.relief_at(sim::atlas::lower_land(fx(0.0), fx(z as f32 + 0.1))),
            fx(z as f32 + 0.1),
        );
        depth(&t, 0.0, z as f32) > f(tuning::water_roam_deep())
            && sim::valley::roam::ground_step(&t, a, b).is_some()
    });
    assert!(ok, "a creature in the deep cannot step along it");
    // And a whole roaming creature, left to wander: every body of the
    // lake's herd stays out of the deep.
    let mut w = world(Class::Champion);
    stand(&mut w, 0.0, 250.0);
    for _ in 0..3000 {
        w.advance([Input::new(0), Input::new(0)]);
        for m in w.monsters.iter().flatten() {
            let d = depth(&w.terrain(), f(m.pos.x), f(m.pos.z));
            assert!(
                d <= f(tuning::water_roam_deep()) + 0.2,
                "a creature is in water {d} deep"
            );
        }
    }
}

#[test]
fn a_swimmer_is_the_same_after_a_rollback() {
    // Two worlds, one stepped straight and one stepped, copied halfway and
    // stepped on from the copy, agree to the checksum.
    let inputs = |frame: u32| {
        let keys = if frame % 90 < 60 {
            Input::W | Input::SPACE
        } else {
            Input::LEFT
        };
        [Input::looking_at(keys, aim_at(0.3, 1.0), 0), Input::new(0)]
    };
    let mut a = world(Class::Champion);
    stand(&mut a, 0.0, 420.0);
    let mut half = None;
    for frame in 0..600u32 {
        if frame == 300 {
            half = Some(a.clone());
        }
        a.advance(inputs(frame));
    }
    let mut b = half.unwrap();
    for frame in 300..600u32 {
        b.advance(inputs(frame));
    }
    assert_eq!(a.checksum(), b.checksum());
    assert!(water::afloat(&a.players[0], &a.terrain()) || a.players[0].pos.y.raw() > 0);
}

#[test]
fn a_swimmer_in_the_deep_pool_gets_out_by_its_chute() {
    // The pool under the great fall is 30 m deep. A body dropped on its floor
    // comes up to the surface and swims to the chute worn into its north bank
    // and out, for every mover.
    for class in MOVERS {
        let mut w = world(class);
        stand(&mut w, 0.0, 700.0);
        let t = w.terrain();
        let mut out_at = None;
        'swim: for (leg, to) in [(30.0f32, 625.0f32), (10.0, 560.0), (0.0, 500.0)]
            .into_iter()
            .enumerate()
        {
            for frame in 0..6000u32 {
                go(&mut w, to, 1);
                let p = w.players[0].pos;
                if depth(&t, f(p.x), f(p.z)) == 0.0 && w.players[0].grounded {
                    out_at = Some((leg, frame));
                    break 'swim;
                }
                if flat(p, V3::new(fx(to.0), p.y, fx(to.1))) < 3.0 {
                    break;
                }
            }
        }
        assert!(
            out_at.is_some(),
            "{class:?}: still in at {:?}",
            w.players[0].pos
        );
    }
}

/// **Where the land says there can be no water, there is none**
/// (`Land::may_be_wet`): what lets a shot over dry ground skip the land. Asked
/// over the whole map; and it says no over most of it, or it saves nothing.
#[test]
fn no_water_where_the_land_says_there_can_be_none() {
    let a = sim::atlas::of(sim::arena::ArenaId::SADDLE);
    let land = a.land.as_ref().expect("the valley is land");
    // An odd stride, so that the points fall anywhere in a cell.
    let stride = sim::Fx::ratio(137, 100);
    let (mut dry, mut maybe, mut wet) = (0u32, 0u32, 0u32);
    let mut z = a.lo.1;
    while z.raw() < a.hi.1.raw() {
        let mut x = a.lo.0;
        while x.raw() < a.hi.0.raw() {
            if land.may_be_wet(x, z) {
                maybe += 1;
                wet += u32::from(land.sample(x, z).water.is_some());
            } else {
                dry += 1;
                assert!(
                    land.sample(x, z).water.is_none(),
                    "water at ({x:?}, {z:?}), where the land says there can be none"
                );
            }
            x = x.add(stride);
        }
        z = z.add(stride);
    }
    println!("dry {dry}, may be wet {maybe}, wet {wet}");
    assert!(wet > 1000, "the map has water: {wet}");
    assert!(dry > 3 * maybe, "dry {dry} against {maybe}");
}

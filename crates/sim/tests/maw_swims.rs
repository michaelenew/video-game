//! **The Brackenmaw follows a fighter into deep water** (the owner: animals
//! can dive, and nowhere is perfectly safe; `FightDecl::swims`,
//! `valley::roam::Swim`). After somebody it swims, its feet held its draught
//! under the surface; on its loop it keeps out of the deep as it did, and one
//! left out there gets itself out.

use sim::arena::{ArenaId, Terrain};
use sim::monster::Doing;
use sim::species::SpeciesId;
use sim::species::brackenmaw;
use sim::valley::roam::{self, Swim};
use sim::{Class, Fx, Input, V3, World, tuning};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[1].health = 0;
    w
}

fn depth(t: &Terrain, at: V3) -> Fx {
    t.water_depth_at(sim::atlas::lower_land(at.x, at.z))
        .unwrap_or(Fx::ZERO)
}

/// A swimmer held still at a point, never dying.
fn swimmer(w: &mut World, x: Fx, z: Fx) {
    let t = w.terrain();
    let (s, _) = sim::water::column(&t, sim::atlas::lower_land(x, z)).expect("in the lake");
    let p = &mut w.players[0];
    p.pos = V3::new(x, s.sub(tuning::water_float()), z);
    p.vel = V3::ZERO;
    p.health = 1000;
    p.fall_over = p.pos.y.sub(tuning::fall_free());
}

/// The maw put in the shallows 11 m short of the fighter, who is out in the
/// pool under the fall's near side, and facing her.
fn chase() -> (World, (Fx, Fx)) {
    let mut w = world();
    let at = (Fx::ZERO, m(396));
    swimmer(&mut w, at.0, at.1);
    let t = w.terrain();
    let z = m(385);
    let y = t.ground_under(V3::new(Fx::ZERO, m(60), z));
    let beast = w.monsters[0].as_mut().expect("the maw");
    assert_eq!(beast.species, SpeciesId::BRACKENMAW);
    beast.pos = V3::new(Fx::ZERO, y, z);
    // Facing +z, toward her, and struck while its chase is cooling: awake
    // and after her with no leash to call it off. The pool is some 300 m from
    // its den, far past the 120 m a chase goes, so this is the way it gets
    // there.
    beast.yaw = Fx::ratio(1, 4);
    beast.health -= 1;
    beast.pursuit.cool = 36000;
    assert!(depth(&t, V3::new(at.0, Fx::ZERO, at.1)) > tuning::water_roam_deep());
    assert!(depth(&t, beast.pos) < Fx::ONE);
    (w, at)
}

#[test]
fn only_the_brackenmaw_swims() {
    let w = world();
    let beast = w.monsters[0].unwrap();
    let swim = beast.swim().expect("it swims");
    assert!(swim.draught > Fx::ONE && swim.draught < tuning::water_roam_deep());
    assert!(!swim.enters, "on its loop");
    assert!(swim.pace < Fx::ONE);
    for sp in sim::species::all() {
        assert_eq!(
            sp.fight.swims.is_some(),
            sp.id == SpeciesId::BRACKENMAW,
            "{}",
            sp.name
        );
    }
}

#[test]
fn a_walker_is_refused_the_deep_and_a_swimmer_on_a_hunt_is_not() {
    let w = world();
    let t = w.terrain();
    // Across the edge of the pool, a step at a time.
    let at = |z: i32| {
        V3::new(
            Fx::ZERO,
            t.relief_at(sim::atlas::lower_land(Fx::ZERO, m(z))),
            m(z),
        )
    };
    let edge = (380..420)
        .find(|&z| depth(&t, at(z + 1)) > tuning::water_roam_deep())
        .expect("an edge");
    let (from, to) = (at(edge), at(edge + 1));
    let draught = Fx::ratio(6, 5);
    let swim = |enters| {
        Some(Swim {
            draught,
            enters,
            pace: Fx::ONE,
        })
    };
    assert_eq!(roam::ground_step(&t, from, to), None);
    assert_eq!(roam::ground_step_as(&t, from, to, swim(false)), None);
    let y = roam::ground_step_as(&t, from, to, swim(true)).expect("after somebody");
    assert_eq!(y, roam::held_to(&t, to, swim(true)));
    assert!(
        y > t.relief_at(sim::atlas::lower_land(to.x, to.z)),
        "it walks the bed"
    );
    // Once in, it may move about and out, hunting or not.
    let (a, b) = (at(edge + 4), at(edge + 6));
    assert!(roam::ground_step_as(&t, a, b, swim(false)).is_some());
    assert!(roam::ground_step_as(&t, to, from, swim(false)).is_some());
    // A walker in it may still only come out.
    assert_eq!(
        roam::ground_step(&t, a, b).is_some(),
        depth(&t, b) <= depth(&t, a)
    );
}

#[test]
fn it_swims_after_a_swimmer_held_at_its_draught_and_does_not_bob() {
    let (mut w, (x, z)) = chase();
    let (mut near, mut deep_frames, mut turns, mut rising) = (f32::MAX, 0, 0, false);
    let mut last: Option<Fx> = None;
    let (mut climbs, mut climbing) = (0, false);
    for _ in 0..900 {
        swimmer(&mut w, x, z);
        w.advance([Input::default(); 2]);
        let t = w.terrain();
        let beast = w.monsters[0].unwrap();
        let at = beast.pos;
        near = near.min(f(at.x.sub(x)).hypot(f(at.z.sub(z))));
        // (Hauling itself up a shelf, the climb carries its height.)
        if !matches!(beast.doing, Doing::Climb { .. }) {
            assert!(
                at.y >= t
                    .relief_at(sim::atlas::lower_land(at.x, at.z))
                    .sub(Fx::ratio(1, 10)),
                "under the bed"
            );
        } else if !climbing {
            climbs += 1;
        }
        climbing = matches!(beast.doing, Doing::Climb { .. });
        if depth(&t, at) > tuning::water_roam_deep() {
            deep_frames += 1;
            if deep_frames > 60 {
                let swim = beast.swim().unwrap();
                let line = roam::held_to(&t, at, Some(swim));
                assert!(
                    at.y.sub(line).abs() <= Fx::ratio(1, 4),
                    "at {} for {}",
                    f(at.y),
                    f(line)
                );
            }
        }
        if let Some(was) = last
            && at.y != was
        {
            turns += u32::from((at.y > was) != rising);
            rising = at.y > was;
        }
        last = Some(at.y);
    }
    assert!(near < 5.0, "came no nearer than {near} m");
    assert!(deep_frames > 300, "{deep_frames} frames out in the deep");
    assert!(turns <= 8, "bobbed: {turns}");
    assert!(climbs <= 3, "climbing and climbing: {climbs}");
}

#[test]
fn left_out_in_the_deep_it_gets_itself_out_and_home() {
    let (mut w, (x, z)) = chase();
    for _ in 0..600 {
        swimmer(&mut w, x, z);
        w.advance([Input::default(); 2]);
    }
    let t = w.terrain();
    let at = w.monsters[0].unwrap().pos;
    println!("at {} {} depth {}", f(at.x), f(at.z), f(depth(&t, at)));
    assert!(depth(&t, at) > tuning::water_roam_deep());
    // The fighter is gone: away up the shore on dry ground.
    let away = |w: &mut World| {
        let z = m(254);
        let y = w.terrain().ground_under(V3::new(Fx::ZERO, m(60), z));
        let p = &mut w.players[0];
        p.pos = V3::new(Fx::ZERO, y, z);
        p.vel = V3::ZERO;
        p.health = 1000;
        p.fall_over = y.sub(tuning::fall_free());
    };
    let (mut out, mut still, mut worst) = (None, 0, 0);
    let mut last = w.monsters[0].unwrap().pos;
    for frame in 0..7200 {
        away(&mut w);
        w.advance([Input::default(); 2]);
        let t = w.terrain();
        let beast = w.monsters[0].unwrap();
        let deep = depth(&t, beast.pos);
        if out.is_none() && deep <= tuning::water_roam_deep() {
            out = Some(frame);
        }
        // Out once, it stays out: roaming it keeps the walker's rule.
        assert!(
            out.is_none() || deep <= tuning::water_roam_deep(),
            "back in at {frame}"
        );
        let moved = beast.pos.x != last.x || beast.pos.z != last.z;
        still = if out.is_none() && !moved {
            still + 1
        } else {
            0
        };
        worst = worst.max(still);
        last = beast.pos;
    }
    let beast = w.monsters[0].unwrap();
    assert!(
        out.is_some(),
        "still in {} m",
        f(depth(&w.terrain(), beast.pos))
    );
    assert!(worst < 900, "stood {worst} frames out there");
    assert!(brackenmaw::at_its_loop(&beast), "not back to its loop");
    println!(
        "out of the deep {:?} frames after, {worst} the longest still",
        out
    );
}

#[test]
fn it_is_the_same_twice_and_after_a_rollback() {
    let (mut w, (x, z)) = chase();
    for _ in 0..300 {
        swimmer(&mut w, x, z);
        w.advance([Input::default(); 2]);
    }
    let saved = w.clone();
    let run = |mut w: World| {
        for _ in 0..300 {
            swimmer(&mut w, x, z);
            w.advance([Input::default(); 2]);
        }
        w.checksum()
    };
    assert_eq!(run(saved.clone()), run(saved));
}

/// **It aims at where she is, however far down the map that is**: a move
/// kept its mark in centimetres held at 327 m, the Underfall runs to 960, and
/// a pounce over the deep of the lake (z 396) was marked, and tested, sixty
/// metres behind the creature (2026-12-23).
#[test]
fn a_pounce_lands_by_her_wherever_on_the_map_she_is() {
    for z in [250, 340, 396, 600] {
        let mut w = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            1,
        );
        let m = w.monsters[0].as_mut().expect("the maw");
        m.pos = V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(z));
        let mark = m
            .pos
            .add(V3::new(Fx::from_int(3), Fx::ZERO, Fx::from_int(8)));
        m.aim_at(mark);
        let off = m.aimed_at().sub(mark).flat_len();
        assert!(off < Fx::ratio(1, 20), "at z {z}: {:?}", m.aimed_at());
    }
}

/// **And on the ground she stands on**: a lobbed move lands at nought unless
/// its species says, and most of the Underfall is higher, so on land over two
/// metres up a pounce passed under her feet. Left to hunt somebody standing on
/// a bank, it pounces, and the pounce's hit is at her height every time.
#[test]
fn a_pounce_lands_on_the_ground_under_its_mark() {
    let (mut pounces, mut uphill) = (0, 0);
    for (x, z) in [(-21, 24), (0, 260), (40, 416)] {
        let mut w = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            1,
        );
        let ground = w.terrain();
        let on = |x: i32, z: i32| {
            let at = V3::new(Fx::from_int(x), Fx::from_int(60), Fx::from_int(z));
            V3::new(at.x, ground.ground_under(at), at.z)
        };
        w.players[1].health = 0;
        let me = on(x, z);
        let m = w.monsters[0].as_mut().expect("the maw");
        m.pos = on(x + 6, z);
        m.health -= 1;
        m.pursuit.cool = 36_000;
        let mut was = 0;
        for _ in 0..3600 {
            w.players[0].health = 1000;
            w.players[0].pos = me;
            w.players[0].vel = V3::ZERO;
            w.advance([Input::default(); 2]);
            let m = w.monsters[0].expect("alive");
            let out = matches!(
                m.doing,
                sim::monster::Doing::Active {
                    kind: sim::species::brackenmaw::POUNCE,
                    ..
                }
            );
            if out && was == 0 {
                pounces += 1;
                uphill += u32::from(me.y > Fx::from_int(2));
                let (at, _, low, high) = m.hit_volume().expect("its hit");
                assert!(
                    low <= me.y.add(sim::tuning::body_height()) && high >= me.y,
                    "at {at:?} from {low:?} to {high:?}, and she stands at {me:?}"
                );
            }
            was = u32::from(out);
        }
    }
    assert!(
        pounces >= 3 && uphill >= 1,
        "{pounces} pounces, {uphill} high up"
    );
}

/// **A swimmer gets the long warning from a hunter in the shallows too**: its
/// pounce is wound up for the water its fighter is in, not only the water it
/// is in itself; at somebody ashore it is the short one.
#[test]
fn a_pounce_at_a_swimmer_is_warned_of_as_long_from_the_shallows() {
    use sim::species::brackenmaw::{self, Knob, POUNCE};
    let tell = brackenmaw::SPECIES.own_raw(Knob::PounceTell as usize) as u16;
    assert!(tell > 0);
    // The pounce's own windup is 30 frames.
    let short = 30;
    let (mut wading, mut ashore) = (0, 0);
    // In the lake with it in the shallows, and both ashore.
    for swims in [true, false] {
        let mut w = World::arrive(
            [Class::Champion; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::UNDERFALL,
            None,
            1,
        );
        let ground = w.terrain();
        let on = |(x, z): (i32, i32)| {
            let (x, z) = (Fx::from_int(x), Fx::from_int(z));
            V3::new(x, ground.relief_at(sim::atlas::lower_land(x, z)), z)
        };
        let deep = |at: V3| {
            ground
                .water_depth_at(sim::atlas::lower_land(at.x, at.z))
                .unwrap_or(Fx::ZERO)
        };
        // She swims with it wading eight metres off: found, not named.
        let shore = (-300..300)
            .step_by(4)
            .flat_map(|x| (264..460).map(move |z| (x, z)))
            .find(|&(x, z)| {
                deep(on((x, z))) >= sim::tuning::water_swim_from().add(Fx::ratio(1, 4))
                    && deep(on((x, z - 8))) < Fx::ratio(3, 2)
            })
            .expect("a shore");
        let (she, it) = if swims {
            (on(shore), on((shore.0, shore.1 - 8)))
        } else {
            (on((0, 262)), on((0, 254)))
        };
        w.players[1].health = 0;
        for _ in 0..12 {
            let m = w.monsters[0].as_mut().expect("the maw");
            m.pos = it;
            m.health -= 1;
            // Free, so that a windup found below is on its first frame.
            m.doing = sim::monster::Doing::Prowl;
            for _ in 0..240 {
                w.players[0].health = 1000;
                w.players[0].pos = V3::new(she.x, she.y.add(deep(she)), she.z);
                w.players[0].vel = V3::ZERO;
                w.advance([Input::default(); 2]);
                let m = w.monsters[0].expect("alive");
                let sim::monster::Doing::Startup {
                    kind: POUNCE, left, ..
                } = m.doing
                else {
                    continue;
                };
                if m.floating(&ground) {
                    break;
                }
                if swims {
                    wading += 1;
                    assert!(left + 1 >= short + tell, "{left} frames at a swimmer");
                } else {
                    ashore += 1;
                    assert!(left <= short, "{left} frames at somebody ashore");
                }
                break;
            }
        }
    }
    assert!(wading > 0 && ashore > 0, "{wading} wading, {ashore} ashore");
}

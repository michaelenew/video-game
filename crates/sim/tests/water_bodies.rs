//! **The lake's water holds up for creatures** (`sim::water`,
//! `sim::breed::place`, `breed::actor`; `docs/world/water-bodies/README.md`).
//!
//! Every water-going kind there is -- the kinds of the table that are not land
//! animals, each as baked and as a body of the water only, and the Paddler --
//! on the real Underfall: its water is the water a fighter is told of, it
//! stays between the bed and the surface, one of the water only does not leave
//! it or stick at its edge, one of both goes in and out without a pop, and
//! what a fighter throws goes through the surface to it.

use sim::arena::{ArenaId, Terrain};
use sim::breed::actor::{Act, Actor, wrap_half};
use sim::breed::archetypes::PADDLER;
use sim::breed::brain::Brain;
use sim::breed::bred::TABLE;
use sim::breed::homes;
use sim::breed::locomotion::GaitKind;
use sim::breed::place::Place;
use sim::breed::senses::{Subject, Surroundings};
use sim::breed::world::{self, ALL, KINDS};
use sim::breed::{Genome, Medium};
use sim::fixed::{Fx, cos_turns, sin_turns};
use sim::{Class, Input, V3, World, tuning, water};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn underfall() -> Terrain {
    World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
    .terrain()
}

/// The kinds of the table that are not land animals.
fn water_going_kinds() -> Vec<usize> {
    let kinds: Vec<usize> = (0..KINDS)
        .filter(|&k| TABLE[k].genome.form.medium != Medium::Land)
        .collect();
    assert!(!kinds.is_empty(), "nothing in the Underfall takes to water");
    kinds
}

/// Every water-going body there is to try.
fn bodies() -> Vec<(String, Genome)> {
    let mut out = vec![("Paddler".to_string(), PADDLER)];
    for k in water_going_kinds() {
        for medium in [Medium::Both, Medium::Water] {
            let mut g = TABLE[k].genome;
            g.form.medium = medium;
            out.push((format!("kind {k} {medium:?}"), g));
        }
    }
    out
}

/// The depth a swimmer is told there is at a point.
fn depth(t: &Terrain, x: Fx, z: Fx) -> Fx {
    let Some(over) = t.water_depth_at(sim::atlas::lower_land(x, z)) else {
        return Fx::ZERO;
    };
    let line = t
        .relief_at(sim::atlas::lower_land(x, z))
        .add(over)
        .sub(tuning::water_float());
    water::wet(t, V3::new(x, line, z)).map_or(Fx::ZERO, |w| w.depth)
}

/// Somewhere under the fall with water over 2.5 m for eight metres all round,
/// nothing standing in it.
fn deep_spot(t: &Terrain) -> (Fx, Fx) {
    for z in (420..640).rev() {
        for x in -30..30 {
            let open = (-8..=8).step_by(2).all(|dx| {
                (-8..=8).step_by(2).all(|dz| {
                    water::column(t, sim::atlas::lower_land(m(x + dx), m(z + dz)))
                        .is_some_and(|(s, b)| s.sub(b) > Fx::ratio(5, 2))
                })
            });
            if open {
                return (m(x), m(z));
            }
        }
    }
    panic!("no deep open water under the fall")
}

/// A point of the lake with rock standing higher out of it than anything can
/// climb, and water 1.6 m deep or more six metres west of it: a stone, or
/// (with the one-minute climb laid there is no tall stone left in the lake) a
/// wall of one of the giant tree's roots.
fn tall_stone(t: &Terrain) -> (Fx, Fx) {
    let found = |x: i32, z: i32| {
        let tall = water::column(t, sim::atlas::lower_land(m(x), m(z)))
            .is_some_and(|(s, b)| b > s.add(tuning::water_climb_out()));
        let open = water::column(t, sim::atlas::lower_land(m(x - 6), m(z)))
            .is_some_and(|(s, b)| b <= s.sub(Fx::ratio(16, 10)));
        tall && open
    };
    let lake = (420..660).flat_map(|z| (-90..90).map(move |x| (x, z)));
    let roots = sim::underfall::root::ROOTS
        .iter()
        .flat_map(|r| r.nodes)
        .flat_map(|n| {
            let (cx, cz) = (n.x / 100, n.z / 100);
            (cz - 8..=cz + 8).flat_map(move |z| (cx - 8..=cx + 8).map(move |x| (x, z)))
        });
    let (x, z) = lake
        .chain(roots)
        .find(|&(x, z)| found(x, z))
        .expect("no tall stone or root wall in the lake");
    (m(x), m(z))
}

/// Somewhere to start a drive: each home in the shallows, eight ways off it.
fn drives() -> impl Iterator<Item = ((i32, i32), Fx)> {
    homes::SHALLOWS
        .iter()
        .take(6)
        .flat_map(|&h| (0..8).map(move |k| (h, Fx::ratio(k, 8))))
}

fn placed(g: &Genome, t: &Terrain, x: Fx, z: Fx, facing: Fx) -> Actor {
    Actor::new(
        g,
        V3::new(x, t.relief_at(sim::atlas::lower_land(x, z)), z),
        facing,
    )
}

/// **One answer**: a creature is told of the water a fighter is, everywhere in
/// the lake and round it, stones and all.
#[test]
fn a_creature_is_told_of_the_water_a_fighter_is() {
    let t = underfall();
    let (mut wet, mut under_stones) = (0, 0);
    for z in (80..660).step_by(3) {
        for x in (-99..100).step_by(3) {
            let (x, z) = (m(x), m(z));
            let told = Place::water(&t, sim::atlas::lower_land(x, z)).unwrap_or(Fx::ZERO);
            assert_eq!(told, depth(&t, x, z), "at {},{}", f(x), f(z));
            if told > Fx::ZERO {
                wet += 1;
                let (s, _) = Place::water_column(&t, sim::atlas::lower_land(x, z)).unwrap();
                under_stones += i32::from(told < s.sub(t.relief_at(sim::atlas::lower_land(x, z))));
            }
        }
    }
    assert!(wet > 500 && under_stones > 0, "{wet} wet, {under_stones}");
}

/// **Between the bed and the surface**, in the shallows and in deep water:
/// never under the bed, never with its feet over the surface, on the bed
/// where the water is shallower than it is tall, and its back not over the
/// surface where it is deeper.
#[test]
fn a_water_body_keeps_between_the_bed_and_the_surface() {
    let t = underfall();
    let deep = deep_spot(&t);
    let shallow = homes::SHALLOWS[0];
    for (name, g) in bodies() {
        for (x, z) in [deep, (m(shallow.0), m(shallow.1))] {
            let mut a = placed(&g, &t, x, z, Fx::ZERO);
            for frame in 0..600 {
                a.go(Fx::ratio(1, 4), Fx::ONE);
                a.step_in(&t);
                let Some((s, b)) = water::column(&t, sim::atlas::lower_land(a.at.x, a.at.z)) else {
                    continue;
                };
                if b >= s {
                    continue;
                }
                let at = format!(
                    "{name} frame {frame} at {:?}",
                    (f(a.at.x), f(a.at.y), f(a.at.z))
                );
                // A stone it has not yet risen onto aside: a step a frame.
                let slack = tuning::water_buoy().mul(sim::DT).mul(m(4));
                assert!(a.at.y >= b.sub(slack), "under the bed: {at}");
                assert!(a.at.y <= s, "over the water: {at}");
                if frame > 60 && s.sub(b) > a.height().add(Fx::ONE) && a.height() < Fx::ONE {
                    assert!(a.at.y.add(a.height()) <= s.add(slack), "back out: {at}");
                }
                assert!(a.in_water || s.sub(b) < water::draught(a.height()), "{at}");
            }
        }
    }
}

/// **A body of the water only never goes where it cannot swim**, is not held
/// fast at the edge, and is never snapped round by it.
#[test]
fn a_body_of_the_water_only_stays_in_it_and_keeps_moving() {
    let t = underfall();
    for (name, g) in bodies() {
        if g.form.medium != Medium::Water {
            continue;
        }
        for (home, heading) in drives() {
            let mut a = placed(&g, &t, m(home.0), m(home.1), heading);
            let need = water::draught(a.height());
            assert!(Place::deep_enough(
                &t,
                sim::atlas::lower_land(a.at.x, a.at.z),
                a.height()
            ));
            let rate = a.turn_rate().add(Fx::from_raw(64));
            let mut travelled = 0.0;
            for frame in 0..900 {
                let (was, facing) = (a.at, a.facing);
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
                assert!(
                    depth(&t, a.at.x, a.at.z) >= need,
                    "{name} from {home:?}: left the water at {:?}, frame {frame}",
                    (f(a.at.x), f(a.at.z))
                );
                assert!(
                    wrap_half(a.facing.sub(facing)).abs() <= rate,
                    "{name}: snapped"
                );
                travelled += f(a.at.x.sub(was.x)).hypot(f(a.at.z.sub(was.z)));
            }
            assert!(
                travelled > 8.0,
                "{name} from {home:?}: stuck, {travelled:.1} m in 15 s"
            );
        }
    }
}

/// **A body of both goes out of the lake and back**: its gait changes at the
/// edge, and it never pops more than a step up or down on the way.
#[test]
fn a_body_of_both_changes_its_gait_at_the_edge() {
    let t = underfall();
    for (name, g) in bodies() {
        if g.form.medium != Medium::Both {
            continue;
        }
        let (mut swam, mut walked, mut cuts) = (0, 0, 0);
        for (home, heading) in drives() {
            // Start a couple of metres inside the edge that way, and go out
            // and back.
            let (dx, dz) = (cos_turns(heading), sin_turns(heading));
            let along = |d: i32| (m(home.0).add(dx.mul(m(d))), m(home.1).add(dz.mul(m(d))));
            let Some(edge) = (1..60).find(|&d| {
                let (x, z) = along(d);
                depth(&t, x, z) == Fx::ZERO
            }) else {
                continue;
            };
            let (x, z) = along(edge - 2);
            let mut a = placed(&g, &t, x, z, heading);
            a.step_in(&t);
            for frame in 0..900 {
                if frame == 450 {
                    a.facing = wrap_half(a.facing.add(Fx::ratio(1, 2)));
                }
                let was = a.at;
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
                if let Act::Go { gait, .. } = a.act {
                    let wet = depth(&t, a.at.x, a.at.z);
                    swam += i32::from(gait.kind == GaitKind::Swim && wet > Fx::ZERO);
                    walked += i32::from(gait.kind != GaitKind::Swim && wet == Fx::ZERO);
                }
                let step = f(a.at.y.sub(was.y)).abs();
                let ground = f(t
                    .relief_at(sim::atlas::lower_land(a.at.x, a.at.z))
                    .sub(t.relief_at(sim::atlas::lower_land(was.x, was.z))))
                .abs();
                // Where the land's water stops short over ground that is
                // still under its surface (`docs/world/water-bodies`), there
                // is nothing to hold it up on the far side: not the
                // creature's edge to smooth.
                let cut = [(was, a.at), (a.at, was)].iter().any(|(p, q)| {
                    water::column(&t, sim::atlas::lower_land(p.x, p.z)).is_some_and(|(s, b)| b < s)
                        && water::column(&t, sim::atlas::lower_land(q.x, q.z)).is_none()
                        && t.relief_at(sim::atlas::lower_land(q.x, q.z)) < m(0).sub(Fx::ratio(1, 4))
                });
                // Stepping off a stone standing out of the water at its
                // edge is a step down, not a pop.
                let stone = [was, a.at].iter().any(|p| {
                    water::column(&t, sim::atlas::lower_land(p.x, p.z))
                        .is_some_and(|(_, b)| b > t.relief_at(sim::atlas::lower_land(p.x, p.z)))
                });
                if stone {
                    continue;
                }
                if cut {
                    cuts += 1;
                    continue;
                }
                assert!(
                    step <= ground + 0.1,
                    "{name}: popped {step} m at {:?}",
                    (f(a.at.x), f(a.at.z))
                );
            }
        }
        println!("{name}: swam {swam}, walked {walked}, {cuts} frames at a cut edge");
        assert!(
            swam > 100 && walked > 100,
            "{name}: swam {swam}, walked {walked}"
        );
        assert!(cuts < 100, "{name}: {cuts}");
    }
}

/// **A stone standing high out of the lake stops a swimmer**, of both kinds of
/// water body: driven at it from every side, it is never inside it.
#[test]
fn a_swimmer_does_not_go_through_a_stone_in_the_lake() {
    let t = underfall();
    let (x, z) = tall_stone(&t);
    for (name, g) in bodies() {
        for k in 0..8 {
            let turn = Fx::ratio(k, 8);
            let (sx, sz) = (
                x.sub(cos_turns(turn).mul(m(6))),
                z.sub(sin_turns(turn).mul(m(6))),
            );
            let open = |x: Fx, z: Fx| {
                water::column(&t, sim::atlas::lower_land(x, z))
                    .is_some_and(|(s, b)| b < s.sub(water::draught(m(3))))
            };
            if !open(sx, sz) {
                continue;
            }
            let mut a = placed(&g, &t, sx, sz, turn);
            for _ in 0..600 {
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
                let high = water::column(&t, sim::atlas::lower_land(a.at.x, a.at.z))
                    .is_some_and(|(s, b)| b > s.add(tuning::water_climb_out()));
                assert!(
                    !high,
                    "{name}: into a stone at {:?}",
                    (f(a.at.x), f(a.at.z))
                );
            }
        }
    }
}

/// How far the water stays deep enough along a way: as far as it says and no
/// further.
#[test]
fn the_deep_room_along_a_way_is_where_the_water_runs_out() {
    let t = underfall();
    let (x, z) = homes::SHALLOWS[0];
    let from = V3::new(m(x), Fx::ZERO, m(z));
    let need = water::draught(Fx::ONE);
    let mut ran_out = 0;
    // Thirty-two ways: since the water reached its banks (2026-12-22) half of
    // any sixteen run out of it within the reach, and no longer more.
    for k in 0..32 {
        let turn = Fx::ratio(k, 32);
        let dir = V3::new(cos_turns(turn), Fx::ZERO, sin_turns(turn));
        let room = Place::deep_room(&t, from, dir, m(31), need);
        let at = from.add(dir.scale(room));
        assert!(depth(&t, at.x, at.z) >= need, "way {k}: dry at its own end");
        if room < m(31) {
            ran_out += 1;
            // It asks every 31/32 of a metre: one asking on is dry.
            let past = from.add(dir.scale(room.add(Fx::ratio(31, 32))));
            assert!(
                depth(&t, past.x, past.z) < need,
                "way {k}: room left at {}",
                f(room)
            );
        }
    }
    assert!(ran_out > 8);
}

/// **The kinds of the world, in the world**: woken in the lake with a fighter
/// swimming or wading by them, their feet stay between the bed and the
/// surface, and a swarm's members swim with it.
#[test]
fn the_kinds_of_the_world_stay_in_their_water() {
    for kind in water_going_kinds() {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
        for frame in 0..1200 {
            w.advance([Input::default(); 2]);
            for p in w.players.iter_mut() {
                p.health = p.health.max(500);
            }
            let t = w.terrain();
            let Some(slot) = w.bred.slot_of(kind) else {
                continue;
            };
            let l = w.bred.live[slot];
            // Where it stands, not where its move began: in a rush the record
            // keeps the start, and the body is sunk to the bed it is over.
            let at = world::stands(&l);
            let Some((s, b)) = water::column(&t, sim::atlas::lower_land(at.x, at.z)) else {
                continue;
            };
            if b < s && l.surface & 3 == 0 {
                assert!(at.y <= s, "kind {kind} frame {frame}: over the water");
                assert!(
                    at.y >= b.sub(Fx::ratio(1, 4)),
                    "kind {kind} frame {frame}: under"
                );
            }
            let mut members = [V3::ZERO; world::SWARM_TOTAL];
            let n = world::swarm_members(&l, w.frame as i32, &t, &mut members);
            for p in &members[..n] {
                if depth(&t, p.x, p.z) > Fx::ZERO && b < s {
                    let low = at.y.sub(Fx::ratio(1, 2));
                    assert!(p.y >= low, "kind {kind}: a member left on the bed");
                }
            }
        }
    }
}

/// **The surface stops nothing**: a shot down into the lake hurts a creature
/// that is wholly under it.
#[test]
fn a_shot_goes_through_the_surface_to_what_is_under_it() {
    for kind in water_going_kinds() {
        let mut w = World::bred_hunt([Class::Elementalist; 2], kind, 12);
        for _ in 0..90 {
            w.advance([Input::default(); 2]);
        }
        let slot = w.bred.slot_of(kind).expect("awake");
        let t = w.terrain();
        let (x, z) = deep_spot(&t);
        let (surface, _) = water::column(&t, sim::atlas::lower_land(x, z)).unwrap();
        // The fighters too, so it is not sent back to rest.
        for (i, p) in w.players.iter_mut().enumerate().take(2) {
            p.pos = V3::new(
                x.add(m(10 + 2 * i as i32)),
                surface.sub(tuning::water_float()),
                z,
            );
            p.fall_over = p.pos.y.sub(tuning::fall_free());
        }
        let under = surface.sub(Fx::from_int(2));
        w.bred.live[slot].x = x.raw();
        w.bred.live[slot].y = under.raw();
        w.bred.live[slot].z = z.raw();
        let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
        let n = world::balls(
            &w.bred.live[slot],
            w.frame as i32,
            w.map_origin(),
            &mut balls,
        );
        let target = balls[..n]
            .iter()
            .map(|b| b.0)
            .find(|b| b.y < surface)
            .expect("something of it under the water");
        let from = V3::new(target.x, surface.add(Fx::from_int(3)), target.z);
        let before = w.bred.live[slot].health;
        sim::bolt::light(
            &mut w.bolts,
            0,
            from,
            V3::new(Fx::ZERO, Fx::ONE.neg(), Fx::ZERO),
        );
        for _ in 0..30 {
            w.advance([Input::default(); 2]);
        }
        let after = w.bred.live[w
            .bred
            .slot_of(kind)
            .expect("it has gone to rest: nothing is being measured")]
        .health;
        assert!(after < before, "kind {kind}: {before} -> {after}");
    }
}

// ---------------------------------------------------------------------------
// Land bodies wade by their height
// ---------------------------------------------------------------------------

/// Every land kind of both places (the Underfall's and the Great Wood's; the
/// Wood has no water, so its kinds are walked into the Underfall's).
fn land_bodies() -> Vec<(usize, Genome)> {
    let out: Vec<(usize, Genome)> = (0..ALL)
        .filter(|&k| TABLE[k].genome.form.medium == Medium::Land)
        .map(|k| (k, TABLE[k].genome))
        .collect();
    assert!(out.len() > 40, "{}", out.len());
    out
}

/// Dry points a few metres back from the lake's edge, each with the way in:
/// round the shallows, and round the deep water under the fall.
fn shores(t: &Terrain) -> Vec<((Fx, Fx), Fx)> {
    let (x, z) = deep_spot(t);
    let shallow = homes::SHALLOWS[0];
    let middles = [(m(shallow.0), m(shallow.1)), (m(0), m(120)), (x, z)];
    let mut out = Vec::new();
    for (x, z) in middles {
        for k in 0..8 {
            let turn = Fx::ratio(k, 8);
            let (dx, dz) = (cos_turns(turn), sin_turns(turn));
            let along = |d: i32| (x.add(dx.mul(m(d))), z.add(dz.mul(m(d))));
            let edge = (1..90).find(|&d| {
                let (x, z) = along(d);
                t.water_depth_at(sim::atlas::lower_land(x, z)).is_none()
            });
            if let Some(edge) = edge {
                out.push((along(edge + 3), wrap_half(turn.add(Fx::ratio(1, 2)))));
            }
        }
    }
    assert!(out.len() >= 8, "{} shores", out.len());
    out
}

/// **A land body goes no deeper than it wades**, walked at the lake from
/// every side; it is not held fast at the edge, and it does not jitter there:
/// walking back, it walks out.
#[test]
fn a_land_body_wades_no_deeper_than_its_share_of_its_height() {
    let t = underfall();
    let shores = shores(&t);
    let mut wood_held = Vec::new();
    for (kind, g) in land_bodies() {
        let mut deepest = Fx::ZERO;
        let mut stopped = 0;
        for &((x, z), heading) in &shores {
            let mut a = placed(&g, &t, x, z, heading);
            // Some of these points are inside a stone. The world puts a creature
            // down standing (`world::born`), and so out of it, before its
            // first step: that is not one of its steps.
            a.step_in(&t);
            let most = a.wade_depth();
            let (mut last, mut still) = ((Fx::ZERO, Fx::ZERO), 0);
            for n in 0..900 {
                let (was, facing) = (a.at, a.facing);
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
                // Held at the edge, it is not seen to be moving.
                if a.at == was {
                    assert_eq!((a.velocity.x, a.velocity.z), (Fx::ZERO, Fx::ZERO), "{kind}");
                }
                if a.on_wall() || a.on_roof() {
                    break;
                }
                let d = depth(&t, a.at.x, a.at.z);
                // (Off a bank higher than a step it climbs, it does not wade
                // in: it falls, and the pool makes it a thrown body
                // (`Actor::fell`, `tests/ledge_fall.rs`).)
                assert!(
                    d <= most || d <= depth(&t, was.x, was.z) || a.fell.is_some(),
                    "kind {kind}: {} m deep, wades {}",
                    f(d),
                    f(most)
                );
                deepest = deepest.max(d);
                let moved = (a.at.x.sub(was.x), a.at.z.sub(was.z));
                // Never a step and back again.
                // Exactly: `Fx::mul` rounds down, so of two steps a millimetre
                // long on the same way it made a step back.
                let times = |a: Fx, b: Fx| a.raw() as i64 * b.raw() as i64;
                let back = times(moved.0, last.0) + times(moved.1, last.1);
                assert!(
                    back >= 0,
                    "kind {kind}: jitters at {:?} in frame {n}: {:?} then {:?}",
                    (f(a.at.x), f(a.at.z)),
                    (f(last.0), f(last.1)),
                    (f(moved.0), f(moved.1))
                );
                assert_eq!(a.facing, facing, "kind {kind}: turned by the water");
                last = moved;
                still += i32::from(moved == (Fx::ZERO, Fx::ZERO));
            }
            if still > 60 && !a.on_wall() {
                stopped += 1;
                let from = a.at;
                // Back the way it came by its own walk (`Brain::amble`), as in
                // the world: turned about in one frame, five metres of it swung
                // through the stones it stands among.
                let mut brain = Brain::new(&a, 1);
                // Ten metres back from where it set out: a point at its own feet
                // is one it only goes round.
                let to = V3::new(
                    x.sub(cos_turns(heading).mul(m(10))),
                    a.at.y,
                    z.sub(sin_turns(heading).mul(m(10))),
                );
                let mut out = 0.0f32;
                for _ in 0..600 {
                    let walk = brain.amble(&a, to, Fx::ONE, &t);
                    Brain::act(walk, &mut a);
                    a.step_in(&t);
                    out = out.max(f(a.at.x.sub(from.x)).hypot(f(a.at.z.sub(from.z))));
                }
                if out <= 1.0 {
                    let at = (f(from.x), f(from.z));
                    // Its own water, for a kind that lives by it. One of the
                    // Wood's, which has none, wedges at one of these shores: it
                    // rocks to and fro against a stone.
                    assert!(kind >= world::KINDS, "kind {kind}: held fast at {at:?}");
                    wood_held.push((kind, at));
                }
            }
        }
        let a = Actor::new(&g, V3::ZERO, Fx::ZERO);
        println!(
            "kind {kind}: {:.2} m tall, wades {:.2} m, got {:.2} m deep, stopped on {stopped} of {} ways",
            f(a.height()),
            f(a.wade_depth()),
            f(deepest),
            shores.len()
        );
    }
    assert!(wood_held.len() <= 1, "held fast: {wood_held:?}");
}

/// **Knocked into deep water, or woken there, it is not held fast**: a step to
/// somewhere no deeper is always open.
#[test]
fn a_land_body_in_water_too_deep_for_it_can_still_walk() {
    let t = underfall();
    let (x, z) = deep_spot(&t);
    for (kind, g) in land_bodies() {
        let mut far = 0.0f32;
        for k in 0..8 {
            let mut a = placed(&g, &t, x, z, Fx::ratio(k, 8));
            assert!(depth(&t, x, z) > a.wade_depth() || a.wade_depth() > m(2));
            for _ in 0..600 {
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
            }
            far = far.max(f(a.at.x.sub(x)).hypot(f(a.at.z.sub(z))));
        }
        assert!(far > 2.0, "kind {kind}: held, {far} m at the most");
    }
}

/// **A tall walker fords what a short one cannot.**
#[test]
fn a_tall_walker_fords_what_a_short_one_cannot() {
    let t = underfall();
    let by_height = |g: &Genome| Actor::new(g, V3::ZERO, Fx::ZERO).height().raw();
    let bodies = land_bodies();
    let tall = bodies.iter().max_by_key(|(_, g)| by_height(g)).unwrap();
    let short = bodies.iter().min_by_key(|(_, g)| by_height(g)).unwrap();
    let (mut tall_wet, mut short_wet) = (Fx::ZERO, Fx::ZERO);
    for ((x, z), heading) in shores(&t) {
        for (g, deepest) in [(&tall.1, &mut tall_wet), (&short.1, &mut short_wet)] {
            let mut a = placed(g, &t, x, z, heading);
            for _ in 0..900 {
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
                *deepest = (*deepest).max(depth(&t, a.at.x, a.at.z));
            }
        }
    }
    let most = Actor::new(&short.1, V3::ZERO, Fx::ZERO).wade_depth();
    assert!(
        short_wet <= most,
        "the short one got {} m deep",
        f(short_wet)
    );
    assert!(
        tall_wet > most.add(Fx::ratio(1, 4)),
        "the tall one {} m",
        f(tall_wet)
    );
}

/// A creature hunting a fighter standing at `quarry` from `from` for 30
/// seconds: how near it came, flat, and the frames on which its blow reached.
fn hunted(g: &Genome, t: &Terrain, from: (Fx, Fx), quarry: V3) -> (f32, u32) {
    let mut a = placed(g, t, from.0, from.1, Fx::ZERO);
    a.facing = sim::math::atan2_turns(quarry.z.sub(from.1), quarry.x.sub(from.0));
    let mut brain = Brain::new(&a, 7);
    let (mut near, mut hits) = (f32::MAX, 0);
    for now in 0..1800 {
        let mut subject = Subject::standing(quarry, V3::ZERO);
        // Lit for eyes of the day, dark for eyes the light blinds.
        subject.lit = !g.mind.senses.dark;
        let around = Surroundings {
            place: t,
            mates: &[],
        };
        brain.notice(now, &a, &[subject], &around);
        let choice = brain.think_in(&a, now, &around);
        Brain::act(choice, &mut a);
        a.step_in(t);
        near = near.min(f(a.at.x.sub(quarry.x)).hypot(f(a.at.z.sub(quarry.z))));
        let hit = a.hit_in(t);
        hits += u32::from(
            hit.spheres[..hit.count]
                .iter()
                .any(|s| world::reaches(s, quarry, Fx::ratio(9, 5), Fx::ratio(2, 5))),
        );
    }
    (near, hits)
}

/// **A hunter still closes on a fighter across the shallows**: whoever lands a
/// blow on one standing ten metres off with no water in the way comes as near
/// to one standing the same way off in water it fords. (Whether its blow lands
/// there is its brain's, and printed.) Or strikes it from where it stands: a
/// hunter that throws keeps its distance, and is not held back by the water.
#[test]
fn a_land_hunter_reaches_a_fighter_in_water_it_fords() {
    let t = underfall();
    let (mut fords, mut hunters, mut struck) = (0, 0, 0);
    for (kind, g) in land_bodies() {
        let most = Actor::new(&g, V3::ZERO, Fx::ZERO).wade_depth();
        // A shore whose water, ten metres in from its dry point, it wades.
        let found = shores(&t).into_iter().find_map(|((x, z), heading)| {
            let (qx, qz) = (
                x.add(cos_turns(heading).mul(m(10))),
                z.add(sin_turns(heading).mul(m(10))),
            );
            let wet = depth(&t, qx, qz);
            let way = (0..=10).all(|i| {
                let s = Fx::ratio(i, 10);
                depth(&t, x.add(qx.sub(x).mul(s)), z.add(qz.sub(z).mul(s))) <= most
            });
            (wet > Fx::ZERO && way).then_some(((x, z), (qx, qz)))
        });
        let Some(((x, z), (qx, qz))) = found else {
            continue;
        };
        fords += 1;
        let quarry = V3::new(qx, t.ground_under(V3::new(qx, m(1), qz)), qz);
        // The control: the same ten metres with no water in the way, the
        // fighter at the dry point and the creature behind it.
        let back = (x.sub(qx.sub(x)), z.sub(qz.sub(z)));
        let dry = V3::new(x, t.relief_at(sim::atlas::lower_land(x, z)), z);
        let (near_dry, hits_dry) = hunted(&g, &t, back, dry);
        if hits_dry == 0 {
            continue;
        }
        hunters += 1;
        let (near, hits) = hunted(&g, &t, (x, z), quarry);
        assert!(
            hits > 0 || near <= near_dry + 1.5,
            "kind {kind}: came {near:.1} m, {near_dry:.1} m on the dry, {} m deep",
            f(depth(&t, qx, qz))
        );
        if hits > 0 {
            struck += 1;
        } else {
            println!("kind {kind}: came to {near:.1} m in the water and did not strike");
        }
    }
    println!(
        "{fords} kinds ford a way ten metres in; {hunters} strike on the dry, {struck} of them in the water too"
    );
    assert!(fords > 10 && hunters > 3, "{fords} ford, {hunters} hunt");
}

/// The walk's phase, if it is walking.
fn phase(a: &Actor) -> Option<Fx> {
    match a.act {
        Act::Go { phase, .. } => Some(phase),
        _ => None,
    }
}

/// **A body that is stopped stands with its legs still** (seen in the game:
/// land kinds running on the spot at the water's edge): over every kind, and
/// every way it takes to water, the walk goes on only as far as the body
/// does -- never more than a few frames of legs moving on a body that is not.
#[test]
fn legs_keep_still_on_a_body_the_water_stops() {
    let t = underfall();
    let shores = shores(&t);
    let mut every: Vec<(String, Genome)> = bodies();
    every.extend(
        land_bodies()
            .into_iter()
            .map(|(k, g)| (format!("kind {k}"), g)),
    );
    let mut stood = 0;
    for (name, g) in every {
        for &((x, z), heading) in &shores {
            let (x, z) = if g.form.medium == Medium::Water {
                (m(homes::SHALLOWS[0].0), m(homes::SHALLOWS[0].1))
            } else {
                (x, z)
            };
            let mut a = placed(&g, &t, x, z, heading);
            let (mut running, mut worst) = (0, 0);
            for _ in 0..900 {
                let (was, legs) = (a.at, phase(&a));
                a.go(Fx::ONE, Fx::ZERO);
                let started = phase(&a);
                a.step_in(&t);
                // (All three: a clinger climbs.)
                let here = a.at == was;
                if here && legs.is_some() {
                    stood += 1;
                }
                // (Only a walk already going: the first frame has no
                // phase to keep.)
                running = if here && legs.is_some() && phase(&a) != started {
                    running + 1
                } else {
                    0
                };
                worst = worst.max(running);
            }
            assert!(worst <= 3, "{name}: ran on the spot for {worst} frames");
        }
    }
    assert!(stood > 1000, "nothing was ever stopped: {stood}");
}

/// **Stopped, it goes on from the same pose**: turned away from the edge, the
/// legs move on from where they stopped, a frame's worth at a time.
#[test]
fn legs_go_on_from_where_they_stopped() {
    let t = underfall();
    for (kind, g) in land_bodies() {
        for &((x, z), heading) in &shores(&t)[..3] {
            let mut a = placed(&g, &t, x, z, heading);
            for _ in 0..900 {
                a.go(Fx::ONE, Fx::ZERO);
                a.step_in(&t);
            }
            a.facing = wrap_half(a.facing.add(Fx::ratio(1, 2)));
            for _ in 0..30 {
                let Some(before) = phase(&a) else { break };
                a.go(Fx::ONE, Fx::ZERO);
                let cycle = match a.act {
                    Act::Go { gait, .. } => gait.cycle.max(1),
                    _ => break,
                };
                a.step_in(&t);
                let on = wrap_half(phase(&a).unwrap().sub(before));
                assert!(
                    on >= Fx::ZERO && on <= Fx::ONE.div(Fx::from_int(cycle)).add(Fx::from_raw(2)),
                    "kind {kind}: the pose jumped {} of a cycle of {cycle}",
                    f(on)
                );
            }
        }
    }
}

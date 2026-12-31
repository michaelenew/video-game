//! **A swimmer dives, comes up to strike, and can be fought**
//! (`breed::actor::Actor::depth_wanted`, `water::depths`;
//! `docs/world/water-bodies/README.md`). The owner: "Animals can dive", and a
//! fight in water is to be fun before it is real: a diver is always fightable
//! sooner or later, and every blow it throws is seen coming.
//!
//! Every water-going body -- the Underfall's kinds of both land and water,
//! their copies of the water only, and the Paddler -- in the lake where it is
//! 1, 2, 4 and 8 m deep and at its home.

use sim::arena::{ArenaId, Terrain};
use sim::breed::actor::Actor;
use sim::breed::archetypes::PADDLER;
use sim::breed::brain::Brain;
use sim::breed::bred::TABLE;
use sim::breed::homes;
use sim::breed::place::Place;
use sim::breed::senses::{Subject, Surroundings};
use sim::breed::world::{self, KINDS};
use sim::breed::{Fear, Genome, Medium};
use sim::fixed::Fx;
use sim::{Class, V3, World, tuning, water};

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

fn bodies() -> Vec<(String, Genome)> {
    let mut out = vec![("Paddler".to_string(), PADDLER)];
    for k in (0..KINDS).filter(|&k| TABLE[k].genome.form.medium != Medium::Land) {
        for medium in [Medium::Both, Medium::Water] {
            let mut g = TABLE[k].genome;
            g.form.medium = medium;
            out.push((format!("kind {k} {medium:?}"), g));
        }
    }
    assert!(out.len() > 4);
    out
}

/// The point of the lake whose depth is nearest `deep` metres among those
/// open two metres round (the lake has little water of just 2 m: within half a
/// metre or a quarter of the depth, whichever is more).
fn spot(t: &Terrain, deep: i32) -> (Fx, Fx) {
    let off = |x: i32, z: i32| {
        water::column(t, sim::atlas::lower_land(m(x), m(z)))
            .map(|(s, b)| s.sub(b).sub(m(deep)).abs())
    };
    let slack = m(deep).mul(Fx::ratio(1, 4)).max(Fx::ratio(3, 4));
    let mut best: Option<(Fx, (Fx, Fx))> = None;
    for z in 80..800 {
        for x in -150..150 {
            let Some(d) = off(x, z).filter(|d| *d <= slack) else {
                continue;
            };
            let open = [-2, 0, 2].iter().all(|&dx| {
                [-2, 0, 2]
                    .iter()
                    .all(|&dz| off(x + dx, z + dz).is_some_and(|d| d <= slack))
            });
            if open && best.is_none_or(|(b, _)| d < b) {
                best = Some((d, (m(x), m(z))));
            }
        }
    }
    best.unwrap_or_else(|| panic!("no water {deep} m deep")).1
}

/// The places it is tried: 1, 2, 4 and 8 m of water, and a home's shallows.
fn places(t: &Terrain) -> Vec<(String, (Fx, Fx))> {
    let mut out: Vec<(String, (Fx, Fx))> = [1, 2, 4, 8]
        .iter()
        .map(|&d| {
            let (x, z) = spot(t, d);
            let (s, b) = water::column(t, sim::atlas::lower_land(x, z)).unwrap();
            (format!("{d} m ({:.1})", f(s.sub(b))), (x, z))
        })
        .collect();
    let h = homes::SHALLOWS[0];
    out.push(("home".into(), (m(h.0), m(h.1))));
    out
}

fn placed(g: &Genome, t: &Terrain, x: Fx, z: Fx) -> Actor {
    let (_, bed) = water::column(t, sim::atlas::lower_land(x, z)).expect("in the lake");
    Actor::new(g, V3::new(x, bed, z), Fx::ZERO)
}

/// **At rest it dives**: a share of the real column, however deep, its back
/// under and never on the bed; in water too shallow to cover it, it stands.
#[test]
fn at_rest_a_swimmer_dives_by_the_real_depth() {
    let t = underfall();
    for (name, g) in bodies() {
        for (place, (x, z)) in places(&t) {
            let mut a = placed(&g, &t, x, z);
            for _ in 0..600 {
                a.stand();
                a.step_in(&t);
            }
            let (surface, bed) = water::column(&t, sim::atlas::lower_land(a.at.x, a.at.z)).unwrap();
            let (deep, h) = (surface.sub(bed), a.height());
            let under = a.back_under(&t).unwrap();
            let cover = tuning::breed_dive_cover();
            let at = format!("{name} in {place} ({} m), {} m tall", f(deep), f(h));
            if deep < h.add(cover) {
                assert_eq!(a.at.y, bed, "{at}: not on the bed");
                continue;
            }
            assert!(under >= Fx::ZERO, "{at}: back out by {}", -f(under));
            assert!(a.at.y >= bed, "{at}: under the bed");
            if deep > h.add(cover).add(cover) {
                assert!(a.at.y > bed, "{at}: lying on the bed");
            }
            // In the 8 m it goes down past the old 3 m.
            if deep > m(6) {
                assert!(
                    surface.sub(a.at.y) > m(3),
                    "{at}: only {}",
                    f(surface.sub(a.at.y))
                );
            }
        }
    }
}

/// What it is hunting.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Prey {
    Swimmer,
    Bank,
    Wader,
}

struct Hunt {
    strikes: u32,
    /// Frames its blow reached the prey.
    reached: u32,
    /// Longest run of frames with its back more than [`out_of_reach`] under,
    /// after the first second.
    hidden: u32,
    /// Times its rise turned to a fall or back.
    turns: u32,
}

/// How far under the surface its back may be and a sword from a bank or a
/// stone at the water's level still find it: measured with a real swing, which
/// lands on a low body level with the fighter's feet or a hand below, and no
/// more.
fn out_of_reach() -> Fx {
    Fx::ratio(1, 10)
}

/// Thirty seconds of a body hunting a fighter two metres off, stepped as the
/// world steps one.
fn hunt(g: &Genome, t: &Terrain, x: Fx, z: Fx, prey: Prey) -> Option<Hunt> {
    let mut g = *g;
    g.mind.ambush = false;
    g.mind.scavenger = false;
    g.mind.fear = Fear::Fight;
    let mut a = placed(&g, t, x, z);
    let mut brain = Brain::new(&a, 7).lean();
    let (qx, qz) = (x.add(a.height()).add(m(2)), z);
    let (surface, bed) = water::column(t, sim::atlas::lower_land(qx, qz))?;
    let y = match prey {
        Prey::Swimmer if surface.sub(bed) >= tuning::water_swim_from() => {
            surface.sub(tuning::water_float())
        }
        Prey::Wader if surface.sub(bed) < tuning::water_swim_from() => bed,
        Prey::Bank => surface,
        _ => return None,
    };
    let quarry = V3::new(qx, y, qz);
    let mut out = Hunt {
        strikes: 0,
        reached: 0,
        hidden: 0,
        turns: 0,
    };
    let (mut run, mut rising) = (0, false);
    for now in 0..1800 {
        let mut subject = Subject::standing(quarry, V3::ZERO);
        subject.lit = !g.mind.senses.dark;
        let around = Surroundings {
            place: t,
            mates: &[],
        };
        brain.notice(now, &a, &[subject], &around);
        let chasing = brain.keep(now, V3::ZERO).pursuit.chase > 0;
        a.attend(brain.believes(now), chasing, false);
        let choice = brain.think_in(&a, now, &around);
        Brain::act(choice, &mut a);
        let was = a.at;
        a.step_in(t);
        if let Some((spec, frame, _)) = a.striking()
            && spec.damage > 0
            && frame < spec.startup + spec.active
        {
            // **Its whole tell is seen where the blow comes from**: at least
            // a reaction long, and at one depth.
            assert!(spec.startup >= i32::from(tuning::HUMAN_REACTION_FRAMES));
            if frame == 1 {
                out.strikes += 1;
            }
            // A rush carries the body beyond its recorded start. The only
            // change allowed in water is a rise forced by the bed under it.
            let at = a.root();
            let here = water::column(t, sim::atlas::lower_land(at.x, at.z));
            if let Some((s, b)) = here
                && b < s
            {
                assert_eq!(
                    at.y,
                    was.y.max(b),
                    "moved in its {:?} tell f{frame} at {at:?}, from {was:?}, bed {b:?}",
                    spec.kind
                );
            }
            // And it came up first: it began at the blow's depth.
            if frame == 1
                && let Some((s, b)) = here
                && let Some(to) = water::depths(s, b, a.height())
            {
                let want = brain
                    .believes(now)
                    .map_or(to.top, |q| q.y.min(to.top).max(b));
                assert!(
                    a.at.y.sub(want).abs() <= tuning::breed_dive_cover(),
                    "began at {} for {}",
                    f(a.at.y),
                    f(want)
                );
            }
        }
        let dy = a.at.y.sub(was.y);
        if dy.raw() != 0 {
            out.turns += u32::from((dy > Fx::ZERO) != rising);
            rising = dy > Fx::ZERO;
        }
        if now >= 60 {
            run = if a.back_under(t).is_some_and(|u| u > out_of_reach()) {
                run + 1
            } else {
                0
            };
            out.hidden = out.hidden.max(run);
        }
        let hit = a.hit_in(t);
        // Keep this dive probe hunting through misses. In play only
        // contact with a fighter refreshes the pursuit.
        if hit.count > 0 {
            brain.landed();
        }
        out.reached += u32::from(
            hit.spheres[..hit.count]
                .iter()
                .any(|s| world::reaches(s, quarry, Fx::ratio(9, 5), Fx::ratio(2, 5))),
        );
        let at = a.root();
        if let Some((s, b)) = water::column(t, sim::atlas::lower_land(at.x, at.z)) {
            // (A clinger going up a stone's face is not swimming.)
            assert!(
                at.y >= b.sub(Fx::ratio(1, 2)) || b >= s || a.on_wall(),
                "{now} under the bed: {} of {}",
                f(at.y),
                f(b)
            );
        }
    }
    Some(out)
}

/// **Every tell in full, and blows that land**: on a swimmer, on somebody on
/// the bank, on a wader.
#[test]
fn a_hunter_comes_up_first_and_holds_its_depth_through_the_tell() {
    let t = underfall();
    let mut landed = [0u32; 3];
    let mut hidden = [0u32; 3];
    for (name, g) in bodies() {
        for (place, (x, z)) in places(&t) {
            for (i, prey) in [Prey::Swimmer, Prey::Bank, Prey::Wader]
                .into_iter()
                .enumerate()
            {
                let Some(h) = hunt(&g, &t, x, z, prey) else {
                    continue;
                };
                println!(
                    "{name}, {place}, {prey:?}: {} strikes, reached on {} frames, hidden {} at most, {} turns",
                    h.strikes, h.reached, h.hidden, h.turns
                );
                landed[i] += h.reached;
                // (One that never stirred for it has not been provoked: it
                // rests, dived, until it is.)
                if h.strikes > 0 {
                    hidden[i] = hidden[i].max(h.hidden);
                }
                // No bobbing: a turn for each blow and a few for the chase.
                assert!(
                    h.turns <= 2 * h.strikes + 12,
                    "{name} {place}: {} turns",
                    h.turns
                );
            }
        }
    }
    println!("landed {landed:?}, hidden at most {hidden:?} frames (swimmer, bank, wader)");
    assert!(landed.iter().all(|&n| n > 0), "{landed:?}");
    // Hunting somebody on the bank it is never long out of their reach.
    assert!(hidden[1] <= tuning::breed_up_every() as u32, "{hidden:?}");
}

/// **Hurt or fleeing, it dives and comes up**: up for at least a reaction and
/// a swing, and never hidden longer than the rest of the cycle.
#[test]
fn a_hurt_or_fleeing_swimmer_comes_up_in_turns() {
    let t = underfall();
    let every = tuning::breed_up_every() as u32;
    let mut worst = 0;
    for (name, g) in bodies() {
        for (place, (x, z)) in places(&t) {
            for fleeing in [false, true] {
                let mut g = g;
                if fleeing {
                    g.mind.fear = Fear::Flee;
                }
                let mut a = placed(&g, &t, x, z);
                let (surface, bed) = water::column(&t, sim::atlas::lower_land(x, z)).unwrap();
                if water::depths(surface, bed, a.height()).is_none() {
                    continue;
                }
                let far = V3::new(x.add(m(60)), surface, z);
                let (mut hidden, mut longest, mut shown, mut shortest) = (0, 0, 0, u32::MAX);
                for frame in 0..every * 3 {
                    a.attend(fleeing.then_some(far), false, !fleeing);
                    a.stand();
                    a.step_in(&t);
                    if a.back_under(&t).unwrap() > out_of_reach() {
                        if shown > 0 && frame > every {
                            shortest = shortest.min(shown);
                        }
                        (shown, hidden) = (0, hidden + 1);
                    } else {
                        (shown, hidden) = (shown + 1, 0);
                    }
                    longest = longest.max(hidden);
                }
                worst = worst.max(longest);
                assert!(
                    shortest != u32::MAX,
                    "{name} {place}: never came up and went"
                );
                assert!(
                    shortest >= tuning::breed_up_for() as u32,
                    "{name} {place}: up only {shortest}"
                );
                assert!(longest < every, "{name} {place}: hidden {longest}");
            }
        }
    }
    println!("hidden {worst} frames at most, of a cycle of {every}");
}

/// **The world's own kinds**, in the world: the one query says how deep each
/// is, and it agrees with where it stands.
#[test]
fn how_far_under_the_surface_is_read_off_the_record() {
    for kind in (0..KINDS).filter(|&k| TABLE[k].genome.form.medium != Medium::Land) {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 30);
        let mut seen = 0;
        for _ in 0..300 {
            w.advance([sim::Input::default(); 2]);
            let t = w.terrain();
            let Some(slot) = w.bred.slot_of(kind) else {
                continue;
            };
            let l = w.bred.live[slot];
            let at = l.pos();
            let under = world::back_under(&l, &t);
            assert_eq!(
                under.is_some(),
                water::column(&t, sim::atlas::lower_land(at.x, at.z)).is_some_and(|(s, b)| b < s)
            );
            if let (Some(u), Some((s, _))) = (
                under,
                Place::water_column(&t, sim::atlas::lower_land(at.x, at.z)),
            ) {
                seen += 1;
                assert!(u < s.sub(at.y), "its own height is not counted");
            }
        }
        assert!(seen > 0, "kind {kind} was never in the water");
    }
}

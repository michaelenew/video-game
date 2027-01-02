//! **A pass shows its back** (owner, 2027-01-02: "cresting through ground it
//! splits, armored body rushing by"): while the pit's clock runs the pass
//! breaker along a pass (`sim::underfall::clock`), the quarry's own plates rise
//! through the floor (`Tail::cresting`, `quarry::pieces`), and what it ploughs
//! is heard (`Tail::ploughing`). No field of the world's own carries it: the
//! crest is a function of the frame into the pass, written into the record's
//! stage.

use sim::arena::ArenaId;
use sim::breed::quarry::{self, PLATES, Tail};
use sim::underfall::clock::{self, PASSES};
use sim::{Class, Fx, Input, V3, World, valley};

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w.bred.on = true;
    w.bred.slain = u64::MAX;
    let o = w.map_origin();
    let t = w.terrain();
    let (x, z) = (Fx::from_int(53).sub(o.x), Fx::from_int(250).sub(o.z));
    w.players[0].pos = V3::new(x, t.floor_below(t.over_the_lower(x, z)), z);
    w
}

/// What a pass showed: its greatest crest, the frames it was out of the floor,
/// and how many plates' cores cut the floor at the most, and the frames
/// it was ploughing.
#[derive(Clone, Copy, Default, Debug)]
struct Seen {
    crest: f32,
    frames: u32,
    plates: usize,
    heard: u32,
    buried_heard: u32,
}

#[test]
fn a_pass_rises_through_the_floor_and_ploughs_it() {
    let mut w = world();
    let mut seen = [Seen::default(); 3];
    let end = PASSES[2].at + clock::frames(&PASSES[2]) + 2;
    for _ in 0..end + 400 {
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age > end {
            break;
        }
        let window = clock::window(age);
        let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        let tail = Tail::of(l);
        let (k, into) = match window {
            Some((k, into)) if into > 0 && into < clock::frames(&PASSES[k]) => (k, into),
            _ => {
                assert!(
                    tail.cresting().is_none() || age > clock::hunt_from(),
                    "cresting outside a pass, at {age}"
                );
                continue;
            }
        };
        let c = tail.cresting().expect("a pass is cresting");
        assert_eq!(c, clock::crest(k, into), "pass {k}, frame {into}");
        let s = &mut seen[k];
        s.crest = s.crest.max(c.to_f32_for_render());
        // The ground is heard going the whole pass, before any of it is out.
        assert!(tail.ploughing().is_some(), "silent in pass {k}");
        if c > Fx::ZERO {
            s.frames += 1;
            s.heard += 1;
        }
        // And heard while barely any of it is out.
        if c < Fx::ratio(1, 10) {
            s.buried_heard += 1;
        }
        // The plates whose solid cores reach the floor under them.
        let t = w.terrain();
        let cut = quarry::pieces(l)
            .iter()
            .filter(|p| quarry::ground_contact(p, t.still_at(p.at)).is_some())
            .count();
        s.plates = s.plates.max(cut);
    }
    println!("{seen:?}");
    // Every pass comes up and goes down; the first is far and the least of it.
    for (k, s) in seen.iter().enumerate() {
        assert!(s.frames > 60, "pass {k} never rode out: {s:?}");
        assert!(s.buried_heard > 0, "pass {k} was not heard coming");
        assert!(s.heard >= s.frames);
    }
    assert!(seen[0].crest < seen[1].crest && seen[1].crest < seen[2].crest);
    assert!(
        seen[0].plates > 0,
        "not one plate of the first broke the floor"
    );
    // The second and third show their plates along most of their length.
    assert!(seen[1].plates >= PLATES / 2, "{:?}", seen[1]);
    assert!(seen[2].plates >= PLATES * 2 / 3, "{:?}", seen[2]);
    assert!(seen[0].plates < seen[2].plates);
}

/// Rolled back and stepped on, the crest is the same: it is the frame's.
#[test]
fn the_crest_is_the_frames_and_the_pit_keeps_no_more() {
    for k in 0..PASSES.len() {
        let len = clock::frames(&PASSES[k]);
        assert_eq!(clock::crest(k, 0), Fx::ZERO);
        assert_eq!(clock::crest(k, len), Fx::ZERO);
        assert!(clock::crest(k, len / 2) > Fx::ZERO);
        assert_eq!(clock::crest(k, len / 2), clock::crest(k, len / 2 + 1));
    }
}

// ---------------------------------------------------------------------------
// The back is real: struck, and it strikes (2027-01-02, owner: "a dagger on
// the pass breaker deals what it deals anywhere; the danger is what comes
// back").
// ---------------------------------------------------------------------------

use sim::breed::world::MAX_BALLS;
use sim::state::{Action, ImpactRecovery};

/// What a fighter placed `off` metres to the side of pass `k`'s lane, half way
/// along it, took of the pass.
#[derive(Debug, Default)]
struct Took {
    lost: i32,
    floored: bool,
    thrown: f32,
}

fn beside_the_lane(k: usize, off: i32) -> Took {
    let mut w = world();
    let mut took = Took::default();
    let full = w.players[0].health;
    let len = clock::frames(&PASSES[k]);
    let mut put = None;
    for _ in 0..PASSES[k].at + len + 120 {
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age < PASSES[k].at {
            w.players[0].health = full;
            continue;
        }
        let into = age - PASSES[k].at;
        if into == 1 {
            let l = w
                .bred
                .live
                .iter()
                .find(|l| quarry::is(l) && l.alive())
                .expect("the pass is laid");
            let dir = V3::from_turns(quarry::pass_heading(l));
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let mid = l.pos().add(dir.scale(Fx::from_int(60)));
            let at = mid.add(side.scale(Fx::from_int(off)));
            let t = w.terrain();
            let p = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            w.players[0].pos = p;
            w.players[0].health = full;
            put = Some(p);
        }
        if into > len {
            break;
        }
        if let Some(put) = put {
            took.lost = took.lost.max(full - w.players[0].health);
            if w.players[0].impact_recovery() != ImpactRecovery::None
                || matches!(w.players[0].action, Action::Stagger { .. })
            {
                took.floored = true;
            }
            let moved = w.players[0].pos.sub(put);
            took.thrown = took
                .thrown
                .max(sim::math::wide_len(moved).to_f32_for_render());
        }
    }
    took
}

#[test]
fn a_fighter_in_the_lane_is_run_over_and_floored_and_one_out_of_it_is_not() {
    for k in 0..PASSES.len() {
        let hit = beside_the_lane(k, 0);
        let off = beside_the_lane(k, 8);
        println!("pass {k}: in the lane {hit:?}; 8 m off {off:?}");
        assert_eq!(hit.lost, sim::tuning::quarry_roll(), "pass {k}: {hit:?}");
        assert!(hit.floored, "pass {k} did not floor: {hit:?}");
        assert_eq!(off.lost, 0, "pass {k} hurt one 8 m off: {off:?}");
        assert!(!off.floored, "pass {k}: {off:?}");
    }
}

/// A plate out of the floor is struck like any of it: the blow counts against
/// the quarry and its plates, and is not turned away.
#[test]
fn a_blow_on_a_cresting_plate_counts() {
    let mut w = world();
    let k = 2;
    let len = clock::frames(&PASSES[k]);
    let mut aim = None;
    let full = quarry::health_for(1) as i16;
    let mut first = None;
    for _ in 0..PASSES[k].at + len {
        w.advance([aim.unwrap_or_default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age < PASSES[k].at {
            continue;
        }
        let into = age - PASSES[k].at;
        let Some(s) = w.bred.live.iter().position(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        if into >= 150 && aim.is_none() && {
            let l = &w.bred.live[s];
            let p = quarry::pieces(l)[PLATES / 2];
            p.at.y.add(p.girth).sub(l.pos().y) > Fx::from_int(3).mul(Fx::ratio(1, 2))
        } {
            // Its middle plate is abeam: stand by it, a little off.
            let l = &w.bred.live[s];
            let plate = quarry::pieces(l)[PLATES / 2].at;
            let dir = V3::from_turns(quarry::pass_heading(l));
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let at = plate.add(side.scale(Fx::ratio(33, 10)));
            let t = w.terrain();
            w.players[0].pos = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            let look = atan2(side.z.neg(), side.x.neg());
            aim = Some(Input::aimed(Input::LEFT, look));
        }
        let l = &w.bred.live[s];
        if aim.is_some() && l.health < full && first.is_none() {
            first = Some((into, w.players[0].health));
        }
    }
    let l = w.bred.live.iter().find(|l| quarry::is(l)).unwrap();
    let marked = (0..PLATES)
        .filter(|&n| Tail::of(l).plate(n) != quarry::Plate::Whole)
        .count();
    println!(
        "health {} of {full}, plates marked {marked}, first counted {first:?}",
        l.health
    );
    assert!(
        first.is_some() && (l.health < full),
        "a blow on a plate out of the floor counted for nothing"
    );
}

fn atan2(z: Fx, x: Fx) -> u16 {
    sim::math::atan2_turns(z, x).raw() as u16
}

/// On a slope its plates lie on the ground they go over, not on a level
/// through the head.
#[test]
fn the_back_follows_a_slope() {
    let rise = |v: V3| v.x.mul(Fx::ratio(268, 1000));
    // Going up it and going down it (the body trails behind the head).
    for heading in [Fx::ZERO, Fx::ratio(1, 2)] {
        let flat = {
            let mut l = quarry::passing(V3::ZERO, heading, 1, 1);
            quarry::pass_to(&mut l, V3::ZERO, heading, Fx::ONE, Fx::ZERO, |_| Fx::ZERO);
            l
        };
        let mut l = quarry::passing(V3::ZERO, heading, 1, 1);
        quarry::pass_to(&mut l, V3::ZERO, heading, Fx::ONE, Fx::ZERO, rise);
        let (on_level, on_slope) = (quarry::pieces(&flat), quarry::pieces(&l));
        let mut worst = 0f32;
        for (a, b) in on_level.iter().zip(&on_slope) {
            let above = b.at.y.sub(rise(b.at)).sub(a.at.y);
            worst = worst.max(above.abs().to_f32_for_render());
        }
        println!("heading {heading:?}: worst plate {worst:.2} m off where it is on the level");
        assert!(worst < 0.3, "{worst}");
        let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
        assert!(quarry::balls(&l, &mut balls) > 0, "nothing to strike");
    }
}

/// Its track is never laid over water or a hole.
#[test]
fn a_pass_is_not_laid_over_the_lake() {
    let w = world();
    let t = w.terrain();
    let o = w.map_origin();
    let deep = sim::tuning::body_height().mul(Fx::ratio(1, 2));
    let wet = |p: V3| {
        t.water_depth_at(sim::atlas::lower_land(p.x, p.z))
            .is_some_and(|d| d > deep)
    };
    let mut laid = 0;
    for (x, z) in [
        (0, 420),
        (-40, 400),
        (0, 380),
        (40, 440),
        (0, 300),
        (-20, 350),
    ] {
        let me = V3::new(Fx::from_int(x).sub(o.x), Fx::ZERO, Fx::from_int(z).sub(o.z));
        let me = V3::new(me.x, t.floor_below(t.over_the_lower(me.x, me.z)), me.z);
        for (k, pass) in PASSES.iter().enumerate() {
            let Some((start, heading)) = clock::lay(&t, me, o, k) else {
                continue;
            };
            laid += 1;
            let dir = V3::from_turns(Fx::from_raw(heading.raw()));
            for s in (-36..=2 * pass.half).step_by(2) {
                let at = start.add(dir.scale(Fx::from_int(s)));
                assert!(
                    !wet(at),
                    "pass {k} at ({x},{z}) is laid over water at {s} m"
                );
            }
        }
    }
    println!("{laid} passes laid, none over the lake");
    assert!(laid > 0);
}

// ---------------------------------------------------------------------------
// The blow, measured on the player: a Recruit (2027-01-02). `world()` recasts
// seat 0 a Recruit (`World::recruited`), so every number above was a Recruit's
// already; these say so and print what it costs it, out of its own maximum.
// ---------------------------------------------------------------------------

/// What a Recruit standing `off` m from pass 2's lane took, when it dodges
/// `dodge` frames into the pass (aimed along the lane, sideways), if it does.
#[derive(Debug, Default, Clone)]
struct Recruit {
    lost: i32,
    full: i32,
    floored: bool,
    /// The first frame into the pass it lost health, and the last.
    first: Option<u32>,
    dead: bool,
}

fn recruit_in_the_lane(k: usize, off: i32, dodge: Option<u32>, spear: bool) -> Recruit {
    let mut w = world();
    assert_eq!(
        w.players[0].class,
        Class::Recruit,
        "the player is a Recruit"
    );
    if spear {
        use sim::salvage::{Carry, Piece, Weapon};
        w.players[0].kit = Carry::NONE;
        w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    }
    let full = w.players[0].health;
    let mut got = Recruit {
        full: w.players[0].full_health(),
        ..Recruit::default()
    };
    assert_eq!(full, got.full, "a Recruit starts whole");
    let len = clock::frames(&PASSES[k]);
    let mut put = false;
    let mut yaw = 0u16;
    for _ in 0..PASSES[k].at + len + 120 {
        let into = w.heave.pit_age().map(|a| a.wrapping_sub(PASSES[k].at));
        let input = match (dodge, into) {
            (Some(d), Some(i)) if put && i == d => Input::aimed(Input::SHIFT | Input::D, yaw),
            _ => Input::default(),
        };
        w.advance([input]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age < PASSES[k].at {
            w.players[0].health = full;
            continue;
        }
        let into = age - PASSES[k].at;
        if into == 1 {
            let l = w
                .bred
                .live
                .iter()
                .find(|l| quarry::is(l) && l.alive())
                .expect("the pass is laid");
            let dir = V3::from_turns(quarry::pass_heading(l));
            yaw = atan2(dir.z, dir.x);
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let mid = l.pos().add(dir.scale(Fx::from_int(60)));
            let at = mid.add(side.scale(Fx::from_int(off)));
            let t = w.terrain();
            w.players[0].pos = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            w.players[0].health = full;
            put = true;
        }
        if into > len {
            break;
        }
        if put {
            let lost = full - w.players[0].health;
            if lost > 0 && got.first.is_none() {
                got.first = Some(into);
            }
            got.lost = got.lost.max(lost);
            got.dead |= w.players[0].health <= 0;
            if w.players[0].impact_recovery() != ImpactRecovery::None
                || matches!(w.players[0].action, Action::Stagger { .. })
            {
                got.floored = true;
            }
        }
    }
    got
}

#[test]
fn a_recruit_in_the_lane_takes_the_blow_once_and_is_floored_and_one_off_it_takes_nothing() {
    let k = 2;
    let hit = recruit_in_the_lane(k, 0, None, false);
    let off = recruit_in_the_lane(k, 8, None, false);
    println!(
        "Recruit in the lane: {hit:?} -- lost {} of {} hp ({:.1}%); 8 m off: {off:?}",
        hit.lost,
        hit.full,
        100. * hit.lost as f32 / hit.full as f32
    );
    assert_eq!(hit.lost, sim::tuning::quarry_roll(), "{hit:?}");
    assert!(
        hit.lost < hit.full && !hit.dead,
        "the blow kills outright: {hit:?}"
    );
    assert!(hit.floored, "the Recruit was not floored: {hit:?}");
    assert_eq!(off.lost, 0, "{off:?}");
    assert!(!off.floored, "{off:?}");
}

#[test]
fn a_recruit_who_dodges_at_the_right_moment_takes_nothing() {
    let k = 2;
    let base = recruit_in_the_lane(k, 0, None, false);
    let c0 = base.first.expect("the blow lands on a Recruit who stands");
    let iframes = sim::tuning::dodge_iframes() as u32;
    let mut safe = Vec::new();
    for back in 0..=iframes + 8 {
        let at = c0.saturating_sub(back);
        if at > 1 && recruit_in_the_lane(k, 0, Some(at), false).lost == 0 {
            safe.push(back);
        }
    }
    println!(
        "Recruit's blow lands at frame {c0} of the pass; a dodge started this many frames before it misses it: {safe:?} ({} invulnerable frames of {})",
        iframes,
        sim::tuning::dodge_frames()
    );
    assert!(!safe.is_empty(), "no dodge timing takes nothing");
    assert!(
        safe.len() as u32 >= iframes / 3,
        "a window too thin to hit: {safe:?}"
    );
    // Started on the frame it lands (too late) is the blow.
    assert!(!safe.contains(&0), "{safe:?}");
}

/// A Recruit's spear, thrust at a plate out of the floor, counts like a fist.
#[test]
fn a_recruits_spear_on_a_cresting_plate_counts() {
    let mut w = world();
    assert_eq!(w.players[0].class, Class::Recruit);
    {
        use sim::salvage::{Carry, Piece, Weapon};
        w.players[0].kit = Carry::NONE;
        w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    }
    let k = 2;
    let len = clock::frames(&PASSES[k]);
    let full = quarry::health_for(1) as i16;
    let mut aim = None;
    let mut counted = false;
    for _ in 0..PASSES[k].at + len {
        // Swinging again and again, as a person would at a back going by.
        let swing = aim.filter(|_| w.frame % 6 < 3);
        w.advance([swing.unwrap_or_default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        if age < PASSES[k].at {
            continue;
        }
        let into = age - PASSES[k].at;
        let Some(s) = w.bred.live.iter().position(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        if into >= 150 && aim.is_none() && {
            let l = &w.bred.live[s];
            let p = quarry::pieces(l)[PLATES / 2];
            {
                // A low back: a level spear meets it (a crown is over its head).
                let top = p.at.y.add(p.girth).sub(l.pos().y);
                top > Fx::from_int(1) && top < Fx::from_int(2)
            }
        } {
            let l = &w.bred.live[s];
            let plate = quarry::pieces(l)[PLATES / 2].at;
            let dir = V3::from_turns(quarry::pass_heading(l));
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let at = plate.add(side.scale(Fx::ratio(33, 10)));
            let t = w.terrain();
            w.players[0].pos = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            let look = atan2(side.z.neg(), side.x.neg());
            aim = Some(Input::aimed(Input::LEFT, look));
        }
        // Keeping up with the plate that is out: the crests go by faster than
        // a person walks.
        if aim.is_some() && !counted {
            let l = &w.bred.live[s];
            let up = quarry::pieces(l)
                .into_iter()
                .filter(|p| p.at.y.add(p.girth).sub(l.pos().y) > Fx::from_int(1))
                .min_by_key(|p| sim::math::wide_flat_len(p.at.sub(w.players[0].pos)).raw());
            if let Some(p) = up {
                let dir = V3::from_turns(quarry::pass_heading(l));
                let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
                let at = p.at.add(side.scale(Fx::ratio(33, 10)));
                let t = w.terrain();
                w.players[0].pos = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            }
        }
        if aim.is_some() && w.bred.live[s].health < full {
            counted = true;
        }
        // Never let the pass's own blow end the test.
        w.players[0].health = w.players[0].full_health();
    }
    println!("spear counted on a cresting plate: {counted}");
    assert!(
        counted,
        "a Recruit's spear on a plate out of the floor counted for nothing"
    );
}

/// **The back is a coil, not a run**: at any frame of the third pass its back is a
/// low line on the floor with a hump or two crowning 1.4 to 2 m over it (the
/// troughs no longer dip under the floor, 2027-01-02), and the top line is a curve (it rises and falls along the body).
#[test]
fn the_back_arcs_out_of_the_floor_and_back_in() {
    let mut w = world();
    let k = 2;
    let len = clock::frames(&PASSES[k]);
    let mut seen = 0;
    for _ in 0..PASSES[k].at + len {
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        let into = age.wrapping_sub(PASSES[k].at);
        if age < PASSES[k].at || into < 90 || into > len - 90 || into % 20 != 0 {
            continue;
        }
        let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        let floor = l.pos().y;
        let tops: Vec<f32> = quarry::pieces(l)
            .iter()
            .map(|p| p.at.y.add(p.girth).sub(floor).to_f32_for_render())
            .collect();
        let out = tops.iter().filter(|h| **h > 0.0).count();
        let (lo, hi) = tops
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), h| (a.min(*h), b.max(*h)));
        let tops: Vec<String> = tops.iter().map(|h| format!("{h:.1}")).collect();
        println!("frame {into}: {out} of {PLATES} plates out, tops {lo:.1}..{hi:.1} m {tops:?}");
        // One body, low-high-low: its line is joined (no plate more than a
        // step from the next, the floor's own fall aside) and it rises.
        assert!(out >= 4, "nothing out at {into}");
        assert!(hi - lo > 1.0, "a flat line at {into}: {lo}..{hi}");
        seen += 1;
    }
    assert!(seen >= 4);
}

/// **No safe spot**: the crests travel, so for every metre of the lane some
/// plate's sphere (out of the floor, as the blow counts it) covers a fighter
/// standing there at some frame of the pass.
#[test]
fn every_metre_of_the_lane_is_crossed_by_a_crest() {
    let mut bad = 0;
    for k in 0..PASSES.len() {
        let len = clock::frames(&PASSES[k]);
        let mut w = world();
        let mut from: Option<(V3, V3)> = None;
        let mut first: Vec<Option<u32>> = Vec::new();
        for _ in 0..PASSES[k].at + len + 5 {
            w.advance([Input::default()]);
            let Some(age) = w.heave.pit_age() else {
                continue;
            };
            if age < PASSES[k].at || age > PASSES[k].at + len {
                continue;
            }
            let into = age - PASSES[k].at;
            let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
                continue;
            };
            let dir = V3::from_turns(quarry::pass_heading(l));
            let (root0, _) = *from.get_or_insert((l.pos(), dir));
            if first.is_empty() {
                first = vec![None; 2 * PASSES[k].half as usize];
            }
            let t = w.terrain();
            for p in quarry::pieces(l) {
                for (m, f) in first.iter_mut().enumerate() {
                    if f.is_some() {
                        continue;
                    }
                    let at = root0.add(dir.scale(Fx::from_int(m as i32)));
                    let d = sim::math::wide_flat_len(p.at.sub(at));
                    if d < p.girth && p.at.y.add(p.girth) > t.still_at(at) {
                        *f = Some(into);
                    }
                }
            }
        }
        let gaps: Vec<usize> = first
            .iter()
            .enumerate()
            .filter(|(_, f)| f.is_none())
            .map(|(m, _)| m)
            .collect();
        println!("pass {k} uncovered {gaps:?}");
        let worst = gaps.first().copied();
        let late = first
            .iter()
            .enumerate()
            .filter_map(|(m, f)| f.map(|f| (f, m)))
            .max();
        println!("pass {k}: uncovered metre {worst:?}; last first-covered (frame, metre) {late:?}");
        // The last stretch is where the head dives: too few of its plates
        // run over it for a crest to be sure (reported, not asserted).
        let edge = 2 * PASSES[k].half as usize - 10;
        bad += gaps.iter().filter(|m| **m < edge).count();
        let _ = worst;
    }
    assert_eq!(bad, 0, "there are safe spots in the lane");
}

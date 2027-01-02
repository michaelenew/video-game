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
    // Every pass comes up and goes down.
    for (k, s) in seen.iter().enumerate() {
        assert!(s.frames > 60, "pass {k} never rode out: {s:?}");
        assert!(s.buried_heard > 0, "pass {k} was not heard coming");
        assert!(s.heard >= s.frames);
    }
    // **Every pass is the whole midsection** (the owner, 2027-01-02): each
    // comes all the way up, and its great back cuts the floor along its length.
    for (k, s) in seen.iter().enumerate() {
        assert!(s.crest > 0.99, "pass {k} never crested fully: {s:?}");
        assert!(s.plates >= PLATES * 2 / 3, "pass {k}: {s:?}");
    }
}

/// Rolled back and stepped on, the crest is the same: it is the frame's.
#[test]
fn the_crest_is_the_frames_and_the_pit_keeps_no_more() {
    for (k, pass) in PASSES.iter().enumerate() {
        let len = clock::frames(pass);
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
    /// The farthest the fighter was, sideways, from the axis of the back, and
    /// where they ended, metres.
    clear: f32,
    ended: f32,
    alive: bool,
}

fn beside_the_lane(k: usize, off: i32) -> Took {
    let mut w = world();
    let mut took = Took::default();
    let full = w.players[0].health;
    let len = clock::frames(&PASSES[k]);
    let mut put = None;
    let mut line = None;
    took.alive = true;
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
            let mid = l.pos().add(dir.scale(Fx::from_int(PASSES[k].half)));
            let at = mid.add(side.scale(Fx::from_int(off)));
            let t = w.terrain();
            let p = V3::new(at.x, t.floor_below(t.over_the_lower(at.x, at.z)), at.z);
            w.players[0].pos = p;
            w.players[0].health = full;
            put = Some(p);
            line = Some((l.pos(), dir));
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
            took.alive &= w.players[0].health > 0;
            if let Some((root, dir)) = line {
                let rel = w.players[0].pos.sub(root);
                let off = dir
                    .x
                    .mul(rel.z)
                    .sub(dir.z.mul(rel.x))
                    .abs()
                    .to_f32_for_render();
                took.clear = took.clear.max(off);
                took.ended = off;
            }
        }
    }
    took
}

#[test]
fn a_fighter_under_the_back_is_thrown_clear_of_it_alive_and_one_beyond_its_flank_is_not_touched() {
    let clear = quarry::PASS_CLEAR.to_f32_for_render();
    for k in 0..PASSES.len() {
        for off in [0, 8] {
            let hit = beside_the_lane(k, off);
            println!("pass {k}: {off} m off its axis {hit:?}");
            assert_eq!(hit.lost, sim::tuning::quarry_roll(), "pass {k}: {hit:?}");
            assert!(hit.alive, "pass {k}: {hit:?}");
            assert!(hit.floored, "pass {k} did not floor: {hit:?}");
            // **Thrown well clear of the body**: past its flank (12 m) and
            // the earth heaved up it, and never left standing inside it.
            assert!(hit.clear >= clear - 1.0, "pass {k}, {off} m off: {hit:?}");
            assert!(hit.ended > 12.5, "pass {k} left them in the body: {hit:?}");
        }
        // 14 m off: beyond the flank (12 m), standing on the heaved earth.
        let off = beside_the_lane(k, 14);
        println!("pass {k}: 14 m off its axis {off:?}");
        assert_eq!(off.lost, 0, "pass {k} hurt one beyond its flank: {off:?}");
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
            p.at.y.add(p.girth).sub(l.pos().y) > Fx::from_int(3)
        } {
            // Its middle plate is abeam: stand by it, a little off.
            let l = &w.bred.live[s];
            let plate = quarry::pieces(l)[PLATES / 2].at;
            let dir = V3::from_turns(quarry::pass_heading(l));
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let at = plate.add(side.scale(quarry::PASS_GIRTH.add(Fx::ratio(17, 10))));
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
            quarry::pass_to(&mut l, V3::ZERO, heading, Fx::ONE, |_| Fx::ZERO);
            l
        };
        let mut l = quarry::passing(V3::ZERO, heading, 1, 1);
        quarry::pass_to(&mut l, V3::ZERO, heading, Fx::ONE, rise);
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
            let mid = l.pos().add(dir.scale(Fx::from_int(PASSES[k].half)));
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
fn a_recruit_in_the_lane_takes_the_blow_once_and_is_floored_and_one_beyond_its_flank_takes_nothing()
{
    let k = 2;
    let hit = recruit_in_the_lane(k, 0, None, false);
    let off = recruit_in_the_lane(k, 14, None, false);
    println!(
        "Recruit in the lane: {hit:?} -- lost {} of {} hp ({:.1}%); 14 m off: {off:?}",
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

/// **A dodge does not save a fighter under a back 24 m thick** (it is a wall
/// a dodge does not cross): the Recruit is meant to be out of the lane, and
/// every pass is laid so that a Recruit who stands where they were when it
/// set out is not touched (near edge of its heaved earth 50, 30 and 12 m off).
#[test]
fn a_recruit_who_stays_where_a_pass_was_laid_for_is_missed_by_all_three() {
    for (k, pass) in PASSES.iter().enumerate() {
        let mut w = world();
        let full = w.players[0].health;
        let len = clock::frames(pass);
        let mut nearest = f32::MAX;
        for _ in 0..PASSES[k].at + len + 120 {
            w.advance([Input::default()]);
            assert_eq!(
                w.players[0].health, full,
                "pass {k} touched a Recruit who stood"
            );
            if let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive())
                && Tail::of(l).cresting().is_some()
            {
                let dir = V3::from_turns(quarry::pass_heading(l));
                let rel = w.players[0].pos.sub(l.pos());
                let off = dir
                    .x
                    .mul(rel.z)
                    .sub(dir.z.mul(rel.x))
                    .abs()
                    .to_f32_for_render();
                nearest = nearest.min(off);
            }
        }
        println!("pass {k}: the Recruit stood {nearest:.1} m from the axis at the nearest");
        assert!(nearest > 12.0 + 1.0, "pass {k}: {nearest}");
    }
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
            p.at.y.add(p.girth).sub(l.pos().y) > Fx::from_int(3)
        } {
            let l = &w.bred.live[s];
            let plate = quarry::pieces(l)[PLATES / 2].at;
            let dir = V3::from_turns(quarry::pass_heading(l));
            let side = V3::new(dir.z.neg(), Fx::ZERO, dir.x);
            let at = plate.add(side.scale(quarry::PASS_GIRTH.add(Fx::ratio(17, 10))));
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
                let at = p.at.add(side.scale(p.girth.add(Fx::ratio(17, 10))));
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

/// **One great rounded back** (2027-01-02, the owner: "its midsection
/// cresting for a few moments then falling"): at six frames of the second pass
/// the top of every piece over the floor is printed; one swell (it rises to the
/// middle and falls, no humps), 12 m at the peak, less while it rises and falls.
#[test]
fn the_back_is_one_great_swell_twelve_metres_at_the_crest() {
    let mut w = world();
    let k = 1;
    let len = clock::frames(&PASSES[k]);
    let mut peak = 0f32;
    let mut at_frame = Vec::new();
    for _ in 0..PASSES[k].at + len {
        w.advance([Input::default()]);
        let Some(age) = w.heave.pit_age() else {
            continue;
        };
        let into = age.wrapping_sub(PASSES[k].at);
        let marks = [30, 60, 90, len / 2, len - 90, len - 30];
        if age < PASSES[k].at || !marks.contains(&into) {
            continue;
        }
        let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
            continue;
        };
        let t = w.terrain();
        let tops: Vec<f32> = quarry::pieces(l)
            .iter()
            .map(|p| {
                p.at.y
                    .add(p.girth)
                    .sub(t.still_at(p.at))
                    .to_f32_for_render()
            })
            .collect();
        let hi = tops.iter().cloned().fold(f32::MIN, f32::max);
        let shown: Vec<String> = tops.iter().map(|h| format!("{h:.1}")).collect();
        println!(
            "frame {into} (crest {:.2}): highest {hi:.1} m over the plane {shown:?}",
            clock::crest(k, into).to_f32_for_render()
        );
        // One swell: the tops rise to the middle and fall, never twice.
        let mut turns = 0;
        for i in 2..tops.len() {
            if (tops[i] - tops[i - 1]) * (tops[i - 1] - tops[i - 2]) < -2.0 {
                turns += 1;
            }
        }
        assert!(turns <= 1, "humps at {into}: {shown:?}");
        peak = peak.max(hi);
        at_frame.push((into, hi));
    }
    let want = quarry::PASS_GIRTH.to_f32_for_render();
    assert!(
        (peak - want).abs() < 0.2,
        "the crest stands {peak} m over the plane, not {want}"
    );
    assert_eq!(at_frame.len(), 6, "{at_frame:?}");
    // It rises, holds and falls: each side of the middle is lower.
    assert!(at_frame[0].1 < at_frame[1].1 && at_frame[1].1 < at_frame[2].1);
    assert!(at_frame[3].1 > 11.8 && at_frame[4].1 < at_frame[3].1 && at_frame[5].1 < at_frame[4].1);
}

/// **No safe spot**: the crests travel, so for every metre of the lane some
/// plate's sphere (out of the floor, as the blow counts it) covers a fighter
/// standing there at some frame of the pass.
#[test]
fn every_metre_of_the_lane_is_crossed_by_a_crest() {
    let mut bad = 0;
    for (k, pass) in PASSES.iter().enumerate() {
        let len = clock::frames(pass);
        let mut w = world();
        let mut from: Option<(V3, V3)> = None;
        let mut first: Vec<Option<u32>> = Vec::new();
        for _ in 0..pass.at + len + 5 {
            w.advance([Input::default()]);
            let Some(age) = w.heave.pit_age() else {
                continue;
            };
            if age < pass.at || age > pass.at + len {
                continue;
            }
            let into = age - pass.at;
            let Some(l) = w.bred.live.iter().find(|l| quarry::is(l) && l.alive()) else {
                continue;
            };
            let dir = V3::from_turns(quarry::pass_heading(l));
            let (root0, _) = *from.get_or_insert((l.pos(), dir));
            if first.is_empty() {
                first = vec![None; 2 * pass.half as usize];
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
        // Its back is 24 m thick and comes up whole: a metre of the lane is
        // uncovered only in the last eight, where the head dives.
        let edge = 2 * pass.half as usize - 8;
        bad += gaps.iter().filter(|m| **m < edge).count();
        let _ = worst;
    }
    assert_eq!(bad, 0, "there are safe spots in the lane");
}

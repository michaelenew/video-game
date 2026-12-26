//! **The one that teaches the dodge** (`sim::breed::homes::TEACHER`,
//! `docs/world/creatures/dodge-teacher-proposal.md`): it is met before the lake, beside the
//! way, with nobody else about, and what it shows is what it does.

use sim::breed::build::MoveKind;
use sim::breed::homes::{self, TEACHER, TEACHER_HOME};
use sim::breed::world::{self, KINDS};
use sim::{Class, Fx, Input, World, tuning, underfall};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn apart(a: (i32, i32), b: (i32, i32)) -> f32 {
    (((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as f32).sqrt()
}

/// **Alone, and on the way**: the main way runs into it, nothing else dens
/// within thirty metres but the mites, who do nothing to anybody and eat what
/// falls (the coordinator, 2026-12-24: the lesson may not be walked past, and
/// the rest of the way may not be bare for its sake), and its feet are dry.
#[test]
fn it_is_met_alone_beside_the_way() {
    const MITES: usize = 0;
    for k in (0..KINDS).filter(|&k| k != TEACHER) {
        let d = apart(homes::home(k), TEACHER_HOME);
        let least = if k == MITES { 15.0 } else { 30.0 };
        assert!(d > least, "row {k} lies {d:.0} m from it");
    }
    let way = underfall::stops::ways();
    let mut on = f32::MAX;
    for w in way.windows(2) {
        for s in 0..20 {
            let at = |a: i32, b: i32| (a + (b - a) * s / 20) / 100;
            on = on.min(apart(
                (at(w[0].0, w[1].0), at(w[0].1, w[1].1)),
                TEACHER_HOME,
            ));
        }
    }
    println!("{on:.0} m from the main way");
    assert!(on <= 3.0, "{on} m from the main way");
    let w = World::bred_hunt([Class::Champion; 2], TEACHER, 12);
    let t = w.terrain();
    let at = world::home_in(TEACHER, w.map_origin(), &t);
    assert!(
        t.water_depth_at(sim::atlas::lower_land(at.x, at.z))
            .is_none_or(|d| d <= Fx::ZERO),
        "wet"
    );
}

/// **What is shown is what strikes**: through a second's windup the cue runs
/// from nought to one, on the frame it says it goes off the flash is out, no
/// wider than it said from the first, and never before.
#[test]
fn its_flash_is_told_for_a_second() {
    let mut w = World::bred_hunt([Class::Champion; 2], TEACHER, 3);
    w.players[1].health = 0;
    let mut told = Vec::new();
    let mut reach = Fx::ZERO;
    let mut went = false;
    let mut landed = 0;
    for _ in 0..3000 {
        w.players[0].health = w.players[0].health.max(500);
        let was = w.clone();
        w.advance([Input::default(); 2]);
        let hit = world::flash_landed(&was, &w, 0);
        landed += hit as i32;
        assert!(!hit || w.players[0].health < was.players[0].health);
        let Some(s) = w.bred.slot_of(TEACHER) else {
            continue;
        };
        let (l, g) = (w.bred.live[s], w.terrain());
        let Some(c) = world::light_cue(&l, w.frame as i32, w.map_origin(), &g) else {
            if went {
                break;
            }
            told.clear();
            continue;
        };
        assert!(c.gland.is_some(), "no gland to gather in");
        let out = world::blow_out(&l, w.frame as i32, w.map_origin(), &g);
        let widest = out.iter().map(|s| s.radius).fold(Fx::ZERO, Fx::max);
        if c.live {
            assert!(widest == c.burst.1, "{} told {}", f(widest), f(c.burst.1));
            assert!(told.len() as i32 >= tuning::teach_warning());
            went = true;
        } else if !c.spent {
            assert!(told.last().is_none_or(|p| *p <= c.progress));
            assert!(reach == Fx::ZERO || reach == c.burst.1, "its reach changed");
            reach = c.burst.1;
            told.push(c.progress);
        }
    }
    assert!(went, "it never flashed");
    // He stood in it: told of it once, on that frame.
    assert_eq!(landed, 1, "the one who stands in it is told once");
    println!("told for {} frames, {:.1} m", told.len(), f(reach));
    let (moves, n) = world::moves_of(TEACHER);
    let flash = moves[..n]
        .iter()
        .flatten()
        .find(|m| m.kind == MoveKind::Conjure)
        .expect("its flash");
    assert_eq!(flash.startup, tuning::teach_warning());
    assert_eq!(flash.damage, tuning::teach_damage());
}

/// **Dull after its flash and after nothing else**: its gland is spent through
/// the rest that follows a flash, never while one gathers, and a rest after a
/// bite leaves it bright.
#[test]
fn its_gland_is_dull_only_after_the_flash() {
    let mut w = World::bred_hunt([Class::Champion; 2], TEACHER, 3);
    w.players[1].health = 0;
    let (moves, n) = world::moves_of(TEACHER);
    let (mut dull, mut bright) = (0, 0);
    for _ in 0..6000 {
        w.players[0].health = w.players[0].health.max(500);
        w.advance([Input::default(); 2]);
        let Some(s) = w.bred.slot_of(TEACHER) else {
            continue;
        };
        let (l, g) = (w.bred.live[s], w.terrain());
        let spent = world::light_spent(&l);
        if let Some(c) = world::light_cue(&l, w.frame as i32, w.map_origin(), &g) {
            assert!(!spent || c.spent, "dull while it gathers");
        }
        if l.act == 3 || l.brain.rest == 0 {
            continue;
        }
        let last = moves[..n].get(l.brain.last as usize).copied().flatten();
        let flash = last.is_some_and(|m| m.kind == MoveKind::Conjure);
        assert_eq!(spent, flash);
        dull += flash as i32;
        bright += !flash as i32;
    }
    println!("dull for {dull} frames of rest, bright for {bright}");
    assert!(dull > 0 && bright > 0, "both rests were not seen");
}

/// **Nobody runs past it untaught**: whoever holds forward along the way, over
/// it or up to three metres either side, meets its flash first and is struck
/// by it; and it lies still for one who stops short to look.
#[test]
fn a_walker_meets_the_flash_first() {
    let raw = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let mut start = World::bred_hunt([Class::Champion; 2], TEACHER, 30);
    start.players[1].health = 0;
    start.advance([Input::default(); 2]);
    let slot = start.bred.slot_of(TEACHER).expect("it is awake");
    let c = start.bred.live[slot].pos();
    // `along` the way there (north and a little east), `side` of it.
    let stand = |w: &mut World, along: f32, side: f32| {
        let (x, z) = (
            c.x.add(raw(0.17 * along - 0.985 * side)),
            c.z.add(raw(0.985 * along + 0.17 * side)),
        );
        let y = w
            .terrain()
            .ground_under(sim::V3::new(x, Fx::from_int(50), z));
        w.players[0].pos = sim::V3::new(x, y, z);
    };
    for side in [-3.0, -1.5, 0.0, 1.5, 3.0] {
        let mut w = start.clone();
        let (mut along, mut struck) = (-14.0, false);
        while along < 6.0 && !struck {
            along += 7.0 / 60.0;
            stand(&mut w, along, side);
            let was = w.clone();
            w.advance([Input::default(); 2]);
            if w.players[0].health < was.players[0].health {
                assert!(
                    world::flash_landed(&was, &w, 0),
                    "{side} m off the middle, {along:.1} m along: struck by something else first, {:?}",
                    w.bred.live[slot]
                );
                struck = true;
            }
        }
        assert!(struck, "{side} m off the middle: walked past it");
    }
    let mut w = start.clone();
    for _ in 0..600 {
        stand(&mut w, -11.0, 0.0);
        w.advance([Input::default(); 2]);
        assert!(
            w.bred.live[slot].act != 3,
            "it begins at one who only looks"
        );
    }
}

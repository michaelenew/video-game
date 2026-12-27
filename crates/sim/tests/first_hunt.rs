//! **The first small hunt** (`World::first_hunt`,
//! `docs/world/creatures/first-hunt.md`): one animal alone on the South Bank,
//! with one attack, that is whole again for whoever comes back to it, and
//! whose death is said once and stays.

use sim::breed::actor::Actor;
use sim::breed::build::MoveKind;
use sim::breed::homes::{self, FIRST_HUNT, FIRST_HUNT_MARK, TEACHER, TEACHER_HOME};
use sim::breed::world::{self, FirstHunt};
use sim::class::MOVERS;
use sim::valley::ranges::{self, Temperament};
use sim::{Class, Fx, Input, V3, World, tuning};

const PAIR: [Class; 2] = [Class::Champion; 2];

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn idle(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance([Input::default(); 2]);
    }
}

/// Fighter one on the ground at a point of the valley's map.
fn stand(w: &mut World, x: f32, z: f32) {
    let raw = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let o = w.map_origin();
    let (x, z) = (raw(x).sub(o.x), raw(z).sub(o.z));
    let t = w.terrain();
    let y = t.floor_below(t.over_the_lower(x, z));
    w.players[0].pos = V3::new(x, y, z);
    w.players[0].vel = V3::ZERO;
}

fn mark() -> (f32, f32) {
    (FIRST_HUNT_MARK.0 as f32, FIRST_HUNT_MARK.1 as f32)
}

/// The hunt, player one alone, stood `north` metres from the mark toward the
/// river, and the animal awake.
fn met(class: Class, north: f32) -> World {
    let mut w = World::first_hunt([class; 2]).seated(1);
    let (x, z) = mark();
    stand(&mut w, x, z + north);
    idle(&mut w, 1);
    assert!(w.bred.slot_of(FIRST_HUNT).is_some(), "it is not awake");
    w
}

fn animal(w: &World) -> Option<world::Live> {
    w.bred.slot_of(FIRST_HUNT).map(|s| w.bred.live[s])
}

#[test]
fn its_one_attack_is_the_teachers_flash() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    assert_eq!(n, 1, "{moves:?}");
    let flash = moves[0].expect("its flash");
    assert_eq!(flash.kind, MoveKind::Conjure);
    assert_eq!(flash.startup, tuning::teach_warning());
    assert_eq!(flash.damage, tuning::teach_damage());
    assert_eq!(world::genome_of(FIRST_HUNT), world::genome_of(TEACHER));
}

/// **The cavern's own row 30 is what it was**: the whole kit its genes build,
/// the health its length gives, its home, and no death shared either way.
#[test]
fn the_caverns_teacher_is_unchanged_and_shares_no_death() {
    let genome = world::genome_of(TEACHER);
    let built = Actor::new(genome, V3::ZERO, Fx::ZERO);
    let (moves, n) = world::moves_of(TEACHER);
    assert_eq!(n, built.kit_len);
    assert!(n > 1, "it lost moves");
    for k in 0..n {
        assert_eq!(moves[k], built.kit[k].map(|(s, _)| s), "move {k}");
    }
    let length = sim::breed::build::proportions(genome).len;
    let health = tuning::bred_health()
        .add(tuning::bred_health_length().mul(length))
        .to_int();
    assert_eq!(world::health_of(TEACHER), health);
    let more = Fx::from_int(health)
        .mul(tuning::first_hunt_health())
        .to_int();
    assert_eq!(world::health_of(FIRST_HUNT), more);
    assert_eq!(homes::home(TEACHER), TEACHER_HOME);

    let mut ours = met(Class::Champion, 6.0);
    let slot = ours.bred.slot_of(FIRST_HUNT).expect("awake");
    ours.bred.hurt(slot, 100_000);
    assert!(ours.first_hunt_won());
    assert!(!ours.bred.is_slain(TEACHER) && ours.bred.slain == 0);

    let mut cavern = World::bred_hunt(PAIR, TEACHER, 6);
    idle(&mut cavern, 2);
    let slot = cavern.bred.slot_of(TEACHER).expect("awake");
    cavern.bred.hurt(slot, 100_000);
    assert!(cavern.bred.is_slain(TEACHER));
    assert!(!cavern.first_hunt_won() && !cavern.bred.is_slain(FIRST_HUNT));
    assert_eq!(cavern.bred.first_hunt, FirstHunt::Off);
}

/// **Three flashes taken do not kill**, any class that walks to it.
#[test]
fn three_flashes_do_not_kill() {
    for class in MOVERS {
        let mut w = met(class, 3.0);
        let mut struck = 0;
        for _ in 0..4000 {
            let was = w.clone();
            w.advance([Input::default(); 2]);
            if world::flash_landed(&was, &w, 0) {
                struck += 1;
                // (One killed is stood up whole the same frame.)
                assert!(
                    w.players[0].health < was.players[0].health && w.players[0].health > 0,
                    "{class:?}: flash {struck} killed"
                );
                if struck == 3 {
                    break;
                }
                // Back beside it, wherever the blow and the animal have gone.
                let at = animal(&w).expect("awake").pos().add(w.map_origin());
                stand(&mut w, f(at.x), f(at.z) + 3.0);
            }
        }
        assert_eq!(struck, 3, "{class:?} was not struck three times");
    }
}

/// **It stands spent after each flash**, which is when it is struck.
#[test]
fn it_stands_spent_after_each_flash() {
    let mut w = met(Class::Champion, 3.0);
    let (mut ended, mut gaps, mut was_flashing) = (None, Vec::new(), false);
    for _ in 0..6000 {
        w.players[0].health = 1000;
        let at = animal(&w).expect("awake").pos().add(w.map_origin());
        stand(&mut w, f(at.x), f(at.z) + 3.0);
        w.advance([Input::default(); 2]);
        let flashing = animal(&w).is_some_and(|l| l.act == 3);
        if flashing && !was_flashing {
            gaps.extend(ended.map(|e| w.frame - e));
        }
        if !flashing && was_flashing {
            ended = Some(w.frame);
        }
        was_flashing = flashing;
    }
    let rest = tuning::first_hunt_rest() as u32;
    assert!(gaps.len() >= 3, "{gaps:?}");
    assert!(gaps.iter().all(|&g| g >= rest), "{gaps:?} under {rest}");
}

/// **Every mover can walk from the gate to it**, holding forward.
#[test]
fn every_mover_can_walk_from_the_gate_to_it() {
    let (mx, mz) = mark();
    for class in MOVERS {
        let mut w = World::first_hunt([class; 2]).seated(1);
        let mut there = false;
        for _ in 0..1200 {
            w.players[0].health = 1000;
            let feet = w.players[0].pos.add(w.map_origin());
            let (dx, dz) = (mx - f(feet.x), mz - f(feet.z));
            if (dx * dx + dz * dz).sqrt() < 4.0 {
                there = true;
                break;
            }
            let raw = |v: f32| Fx::from_raw((v * 65536.0) as i32);
            let aim = sim::math::atan2_turns(raw(dz), raw(dx)).raw() as u16;
            w.advance([Input::looking_at(Input::W, aim, -1500), Input::default()]);
        }
        let feet = w.players[0].pos.add(w.map_origin());
        assert!(there, "{class:?} stuck at ({}, {})", f(feet.x), f(feet.z));
    }
}

/// How far a map point is from a segment, metres.
fn off_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    ((p.0 - a.0 - dx * t).powi(2) + (p.1 - a.1 - dz * t).powi(2)).sqrt()
}

/// **Nothing else that would fight wakes within 45 m of it**: the South
/// Bank's gnawers are away, no other range that is not peaceful comes that
/// near, and no other bred creature lives there.
#[test]
fn nothing_else_hostile_is_within_45_m() {
    let mk = mark();
    for r in &ranges::RANGES {
        let calm = matches!(r.temperament, Temperament::Peaceful | Temperament::Skittish);
        if r.arena == ranges::SOUTH_BANK || calm || r.stacked.is_some() {
            continue;
        }
        let m = |p: (i32, i32)| (p.0 as f32 / 100.0, p.1 as f32 / 100.0);
        let mut near = off_segment(mk, m(r.at), m((r.at.0 + 1, r.at.1))) - r.half as f32 / 100.0;
        for k in 0..r.walk.len() {
            let d = off_segment(mk, m(r.walk[k]), m(r.walk[(k + 1) % r.walk.len()]));
            near = near.min(d);
        }
        assert!(near > 45.0, "{} comes within {near:.0} m", r.name);
    }
    // And, standing on the mark while the South Bank's herd goes round its
    // loop, nothing wakes but the animal.
    let mut w = met(Class::Champion, 6.0);
    for k in 0..40 {
        w.players[0].health = 1000;
        w.frame = w.frame.wrapping_add(900);
        stand(&mut w, mk.0, mk.1 + 6.0);
        idle(&mut w, 30);
        assert!(!w.hunting(), "a hunt began at step {k}");
        assert!(w.monsters.iter().all(Option::is_none) && w.pack.is_none());
        for l in w.bred.live.iter().filter(|l| l.here()) {
            assert_eq!(l.kind as usize, FIRST_HUNT);
        }
    }
}

/// Where the South Bank's herd is in a world, on the flat of the map.
fn herd_at(w: &World) -> (f32, f32) {
    let mid = sim::valley::sight::herd_middle(&ranges::RANGES[1], w.frame);
    (f(mid.x), f(mid.z))
}

/// **A valley that did not ask is the valley it was**: no animal on the mark,
/// the gnawers where they were; and asking sends them away.
#[test]
fn the_gnawers_are_away_only_while_it_is_laid() {
    let plain = || {
        World::arrive(
            PAIR,
            sim::valley::Journey::default(),
            sim::arena::ArenaId::MOUTH,
            Some(0),
            1,
        )
    };
    let mut w = plain();
    assert_eq!(w.bred.first_hunt, FirstHunt::Off);
    let (x, z) = mark();
    stand(&mut w, x, z + 6.0);
    idle(&mut w, 30);
    assert!(animal(&w).is_none());

    let mut w = plain();
    let (x, z) = herd_at(&w);
    stand(&mut w, x, z);
    idle(&mut w, 2);
    assert!(w.hunting(), "the gnawers did not wake: {x} {z}");
    // Asked while they are after somebody: their hunt ends.
    w.begin_first_hunt();
    assert!(!w.hunting());
    for _ in 0..20 {
        w.players[0].health = 1000;
        let (x, z) = herd_at(&w);
        stand(&mut w, x, z);
        idle(&mut w, 30);
        assert!(!w.hunting(), "the gnawers are back");
    }
}

/// **Knocked out, stood up at the gate, and it is fresh**: whole, and back on
/// its mark.
#[test]
fn it_is_whole_and_home_again_after_a_knock_out() {
    let mut w = met(Class::Champion, 6.0);
    let full = world::health_of(FIRST_HUNT) as i16;
    // Sprung at six metres, it comes off its mark after her, and she hurts it.
    for k in 0..1200 {
        w.players[0].health = 1000;
        stand(
            &mut w,
            mark().0,
            mark().1 + if k < 100 { 6.0 } else { 12.0 },
        );
        idle(&mut w, 1);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, 300);
    let moved = animal(&w).expect("awake").pos().add(w.map_origin());
    let off = |p: V3| ((f(p.x) - mark().0).powi(2) + (f(p.z) - mark().1).powi(2)).sqrt();
    assert!(off(moved) > 2.0, "it never left its mark: {}", off(moved));
    idle(&mut w, 60);
    assert!(
        animal(&w).is_some_and(|l| l.health < full),
        "it healed with her beside it"
    );

    w.players[0].health = 0;
    idle(&mut w, 2);
    assert!(w.players[0].health > 0, "nobody stood her up");
    let gate = w.players[0].pos.add(w.map_origin());
    assert!(
        off(gate) > f(tuning::first_hunt_left()),
        "stood up {} m off",
        off(gate)
    );
    idle(&mut w, 2);
    assert!(animal(&w).is_none_or(|l| l.health == full), "not whole");
    idle(&mut w, 1800);
    let ground = w.terrain();
    let now = w.frame as i32;
    let body = w
        .bred
        .body_of(FIRST_HUNT, now, w.map_origin(), &ground, false)
        .expect("it is somewhere");
    assert_eq!(body.health, full);
    let at = body.pos().add(w.map_origin());
    assert!(off(at) < 1.0, "{} m from its mark", off(at));
}

/// **Its death is said once and stays**, and the call that lays the hunt
/// clears it.
#[test]
fn its_death_is_said_once_and_stays() {
    let mut w = met(Class::Champion, 6.0);
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    let mut said = 0;
    let mut won = w.first_hunt_won();
    assert!(!won);
    for k in 0..900 {
        if k == 10 {
            w.bred.hurt(slot, 100_000);
        }
        if k == 100 {
            // Gone to the town's gate, and later back.
            stand(&mut w, 60.0, 0.0);
        }
        if k == 500 {
            stand(&mut w, mark().0, mark().1 + 6.0);
        }
        idle(&mut w, 1);
        said += (w.first_hunt_won() != won) as u32;
        won = w.first_hunt_won();
        assert!(k < 10 || animal(&w).is_none_or(|l| l.health <= 0));
    }
    assert!(won);
    assert_eq!(said, 1);

    w.begin_first_hunt();
    assert!(!w.first_hunt_won());
    idle(&mut w, 2);
    let again = animal(&w).expect("awake again");
    assert_eq!(again.health as i32, world::health_of(FIRST_HUNT));
}

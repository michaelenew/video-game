//! **The first small hunt** (`World::first_hunt`,
//! `docs/world/creatures/first-hunt.md`): one animal alone on the South Bank,
//! with one attack, that is whole again for whoever comes back to it, and
//! whose death is said once and stays.

use sim::breed::actor::Actor;
use sim::breed::build::MoveKind;
use sim::breed::homes::{self, FIRST_HUNT, FIRST_HUNT_MARK, FIRST_SMALL, TEACHER, TEACHER_HOME};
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
    assert_eq!(flash.startup, 58, "the teacher's warning");
    assert_eq!(flash.damage, tuning::teach_damage());
    // The teacher's body: the same shape, only bigger, heavier and brighter.
    let (q, t) = (world::genome_of(FIRST_HUNT), world::genome_of(TEACHER));
    assert_eq!(
        (q.stance, q.head, q.minors.hide, q.minors.crown),
        (t.stance, t.head, t.minors.hide, t.minors.crown)
    );
    assert!(q.sliders.size > t.sliders.size && q.sliders.mass > t.sliders.mass);
    assert!(q.organ.glow > t.organ.glow);
    for small in FIRST_SMALL {
        assert_eq!(world::genome_of(small), t);
    }
}

/// **The quarry is the big one and the small ones are the teacher's size.**
#[test]
fn the_quarry_is_big_and_the_small_ones_are_the_teachers_size() {
    let m = |v: Fx| f(v);
    let (len, high) = world::size_of(FIRST_HUNT);
    assert!((5.7..=6.2).contains(&m(len)), "{} m long", m(len));
    assert!((3.0..=4.2).contains(&m(high)), "{} m high", m(high));
    let (tl, th) = world::size_of(TEACHER);
    for small in FIRST_SMALL {
        let (l, h) = world::size_of(small);
        assert_eq!((l, h), (tl, th));
        assert!((1.9..=2.3).contains(&m(l)), "{} m long", m(l));
        assert_eq!(world::health_of(small), world::health_of(TEACHER));
        let (moves, n) = world::moves_of(small);
        assert_eq!(n, 0, "{moves:?}");
        assert!(moves.iter().all(Option::is_none));
    }
}

/// **Three small ones lie 8 to 14 m from the quarry's mark**, apart from one
/// another, and wake only where the hunt is laid.
#[test]
fn three_small_ones_lie_near_the_mark_and_only_where_laid() {
    let (mx, mz) = mark();
    let mut seen = Vec::new();
    for small in FIRST_SMALL {
        let (x, z) = homes::home(small);
        let d = ((x as f32 - mx).powi(2) + (z as f32 - mz).powi(2)).sqrt();
        assert!((8.0..=14.0).contains(&d), "{small} is {d} m off");
        assert!(homes::is_first_hunt_kind(small));
        assert!(!seen.contains(&(x, z)));
        seen.push((x, z));
        // On the meadow's flat.
        assert!(
            (50..=80).contains(&x) && (-60..=-34).contains(&z),
            "{x}, {z}"
        );
    }
    // From 15 m back of the quarry, looking at it, two or three are in frame
    // (within 30 degrees of the look) and none is nearer than the quarry.
    let eye = (mx - 15.0, mz);
    let in_frame = seen
        .iter()
        .filter(|&&(x, z)| {
            let (dx, dz) = (x as f32 - eye.0, z as f32 - eye.1);
            dx > 15.0 && (dz.abs() / dx).atan().to_degrees() < 30.0
        })
        .count();
    assert!(in_frame >= 2, "{in_frame} in frame");
    let ground = World::first_hunt(PAIR).terrain();
    let o = World::first_hunt(PAIR).map_origin();
    for small in FIRST_SMALL {
        let at = world::home_in(small, o, &ground);
        let t = &ground;
        assert!(
            (f(at.y) - f(t.floor_below(t.over_the_lower(at.x, at.z)))).abs() < 0.5,
            "{small} is not on the floor"
        );
    }
    assert!(homes::is_first_hunt_kind(FIRST_HUNT) && !homes::is_first_hunt_kind(TEACHER));
    // Standing among them, all four are awake (the pool's limit).
    let mut w = World::first_hunt(PAIR).seated(1);
    let (x, z) = homes::home(FIRST_SMALL[1]);
    stand(&mut w, x as f32, z as f32);
    idle(&mut w, 2);
    let awake: Vec<_> = w
        .bred
        .live
        .iter()
        .filter(|l| l.here())
        .map(|l| l.kind as usize)
        .collect();
    assert!(FIRST_SMALL.iter().all(|k| awake.contains(k)), "{awake:?}");
    // And in a valley that did not ask, none of them is anywhere.
    let mut plain = World::arrive(
        PAIR,
        sim::valley::Journey::default(),
        sim::arena::ArenaId::MOUTH,
        Some(0),
        1,
    );
    stand(&mut plain, x as f32, z as f32);
    idle(&mut plain, 30);
    assert!(plain.bred.live.iter().all(|l| !l.here()));
}

/// **Killing a small one does not end the hunt; killing the quarry does**, and
/// laying the hunt again brings the small ones back.
#[test]
fn a_small_one_dying_is_not_the_hunt_won() {
    let mut w = World::first_hunt(PAIR).seated(1);
    let (x, z) = homes::home(FIRST_SMALL[0]);
    stand(&mut w, x as f32, z as f32);
    idle(&mut w, 2);
    let slot = w.bred.slot_of(FIRST_SMALL[0]).expect("awake");
    w.bred.hurt(slot, 100_000);
    assert!(w.bred.is_slain(FIRST_SMALL[0]));
    assert!(!w.bred.is_slain(FIRST_SMALL[1]) && !w.bred.is_slain(FIRST_HUNT));
    assert!(!w.first_hunt_won() && w.bred.slain == 0);
    idle(&mut w, 120);
    assert!(!w.first_hunt_won());
    // The quarry, on its mark, does.
    let (mx, mz) = mark();
    stand(&mut w, mx, mz + 6.0);
    idle(&mut w, 2);
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, 100_000);
    assert!(w.first_hunt_won() && w.bred.is_slain(FIRST_SMALL[0]));
    // Laid again: all of it is back.
    w.begin_first_hunt();
    assert!(!w.first_hunt_won() && w.bred.first_small == 0);
    assert!(FIRST_SMALL.iter().all(|&k| !w.bred.is_slain(k)));
}

/// **What the small ones do** when a fighter comes near: printed, and bounded
/// (they hurt nobody, and do not leave their meadow).
#[test]
fn the_small_ones_are_harmless() {
    let mut w = World::first_hunt(PAIR).seated(1);
    let (x, z) = homes::home(FIRST_SMALL[0]);
    stand(&mut w, x as f32 + 5.0, z as f32);
    idle(&mut w, 2);
    let start: Vec<_> = FIRST_SMALL
        .iter()
        .map(|&k| {
            w.bred.live[w.bred.slot_of(k).expect("awake")]
                .pos()
                .add(w.map_origin())
        })
        .collect();
    let health = w.players[0].health;
    for k in 0..1200 {
        stand(&mut w, x as f32 + 5.0, z as f32);
        w.players[0].health = health;
        idle(&mut w, 1);
        for (i, &kind) in FIRST_SMALL.iter().enumerate() {
            let l = w.bred.live[w.bred.slot_of(kind).expect("awake")];
            let at = l.pos().add(w.map_origin());
            if k % 300 == 0 {
                println!(
                    "frame {k} small {i}: act {} at ({:.1}, {:.1}) moved {:.1} m from its start",
                    l.act,
                    f(at.x),
                    f(at.z),
                    f(at.sub(start[i]).flat_len())
                );
            }
            assert!(
                f(at.sub(start[i]).flat_len()) < 40.0,
                "small {i} wandered off"
            );
        }
    }
    assert_eq!(w.players[0].health, health);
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
    // Its own, bigger body's length, times the knob.
    let big = sim::breed::build::proportions(world::genome_of(FIRST_HUNT)).len;
    let more = tuning::bred_health()
        .add(tuning::bred_health_length().mul(big))
        .to_int();
    let more = Fx::from_int(more).mul(tuning::first_hunt_health()).to_int();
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
            assert!(homes::is_first_hunt_kind(l.kind as usize), "{}", l.kind);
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
    assert!(off(moved) > 1.0, "it never left its mark: {}", off(moved));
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

/// **The quarry's menace is its own**: a jaw, four horns, two tusks and six
/// spines, and no other body (the teacher's, the small ones', every baked row)
/// has any of them: the menace pass is off for all of them.
#[test]
fn only_the_quarry_wears_the_menace() {
    let count = |kind: usize, name: &str| {
        let g = world::genome_of(kind);
        let mut a = Actor::new(g, V3::ZERO, Fx::ZERO);
        let body = a.body();
        assert!(body.part_count <= sim::beast::MAX_PARTS);
        body.parts().iter().filter(|p| p.name == name).count()
    };
    assert_eq!(count(FIRST_HUNT, "horn"), 4);
    assert_eq!(count(FIRST_HUNT, "tusk"), 2);
    assert_eq!(count(FIRST_HUNT, "spine"), 6);
    assert_eq!(count(FIRST_HUNT, "jaw"), 1);
    assert_ne!(
        world::genome_of(FIRST_HUNT).menace,
        sim::breed::Menace::NONE
    );
    for kind in [TEACHER, FIRST_SMALL[0], FIRST_SMALL[1], FIRST_SMALL[2]] {
        assert_eq!(
            world::genome_of(kind).menace,
            sim::breed::Menace::NONE,
            "{kind}"
        );
        for name in ["horn", "tusk", "spine", "beak", "claw"] {
            assert_eq!(count(kind, name), 0, "{kind} {name}");
        }
        assert_eq!(count(kind, "jaw"), 0, "{kind}");
    }
}

/// **The quarry's flash is as wide as its own knob says**, told and struck
/// alike (the ring the game draws reads the same cue), not as its body is long.
#[test]
fn its_flash_reaches_its_own_knob() {
    let mut w = met(Class::Champion, 6.0);
    let want = tuning::first_hunt_reach();
    let mut live = 0;
    for _ in 0..1500 {
        w.players[0].health = 1000;
        idle(&mut w, 1);
        let Some(l) = animal(&w) else { continue };
        let g = w.terrain();
        let Some(c) = world::light_cue(&l, w.frame as i32, w.map_origin(), &g) else {
            continue;
        };
        if c.live {
            let out = world::blow_out(&l, w.frame as i32, w.map_origin(), &g);
            let widest = out.iter().map(|s| s.radius).fold(Fx::ZERO, Fx::max);
            assert_eq!(widest, want);
            assert_eq!(c.burst.1, want);
            live += 1;
        }
    }
    assert!(live > 0, "it never flashed");
    assert_eq!(world::moves_of(FIRST_HUNT).0[0].expect("flash").reach, want);
}

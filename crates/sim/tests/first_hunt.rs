//! The first quarry's body, pressure, positioning, warnings and openings.
//! The original valley fixture and the full Harrowgate arrival are both
//! exercised here. See docs/context/creatures/first-hunt.md.

use sim::breed::actor::Actor;
use sim::breed::build::MoveKind;
use sim::breed::homes::{self, FIRST_HUNT, FIRST_HUNT_MARK, FIRST_SMALL, TEACHER, TEACHER_HOME};
use sim::breed::world::{self, FirstHunt};
use sim::class::MOVERS;
use sim::valley::ranges::{self, Temperament};
use sim::{Class, Fx, Input, V3, World, tuning};

const PAIR: [Class; 2] = [Class::Champion; 2];

#[test]
fn harrowgate_hunt_is_quarry_marked_and_activates_the_pool() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    assert!(!w.bred.on);
    assert!(!w.harrow_hunt_laid());
    let mut elsewhere = World::first_hunt(PAIR);
    assert!(!elsewhere.begin_harrow_hunt());
    assert!(w.begin_harrow_hunt());
    assert!(w.bred.on);
    assert!(w.harrow_hunt_laid());
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
    let (mx, mz) = homes::HARROW_HUNT_MARK;
    stand(&mut w, mx as f32 + 10., mz as f32);
    idle(&mut w, 1);
    let slot = w
        .bred
        .slot_of(FIRST_HUNT)
        .expect("quarry wakes near the mark");
    let quarry = w.bred.live[slot].pos();
    assert!((quarry.x.sub(Fx::from_int(mx))).abs() < Fx::from_int(2));
    assert!((quarry.z.sub(Fx::from_int(mz))).abs() < Fx::from_int(2));
    let ground = w.terrain();
    let at = ground.over_the_lower(quarry.x, quarry.z);
    assert_eq!(quarry.y, ground.still_at(at));
    let mut body = [world::PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    }; sim::beast::MAX_PARTS];
    let live = w.bred.live[slot];
    let n = world::boxes(&live, w.frame as i32, w.map_origin(), &mut body);
    assert!(n > 0);
    assert!(
        body[..n]
            .iter()
            .any(|part| part.centre.sub(quarry).flat_len() < Fx::from_int(8)),
        "the Harrow body pose stays anchored at its own mark"
    );
}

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

/// **The quarry's body is the generator's own** (`breed::first_hunt`: fresh
/// seed 33:5): the kit is what its genes give, it has no flash (the cavern
/// teacher's one move), and the small ones are still the teacher's body.
#[test]
fn its_body_is_the_generators_and_the_small_ones_the_teachers() {
    let q = world::genome_of(FIRST_HUNT);
    assert_eq!(*q, sim::breed::first_hunt::GENOME);
    assert!(q.menace.flesh && q.minors.crown == sim::breed::Crown::Frill);
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let built = Actor::new(q, V3::ZERO, Fx::ZERO);
    assert_eq!(n, built.kit_len, "its kit is trimmed");
    assert!(n >= 1);
    assert!(
        moves[..n]
            .iter()
            .flatten()
            .all(|m| m.kind != MoveKind::Conjure),
        "no flash: {moves:?}"
    );
    let t = world::genome_of(TEACHER);
    for small in FIRST_SMALL {
        assert_eq!(world::genome_of(small), t);
    }
}

/// **The quarry is the big one and the small ones are the teacher's size.**
#[test]
fn the_quarry_is_big_and_the_small_ones_are_the_teachers_size() {
    let m = |v: Fx| f(v);
    let (len, high) = world::size_of(FIRST_HUNT);
    assert!((4.9..=5.1).contains(&m(len)), "{} m long", m(len));
    assert!((2.5..=4.5).contains(&m(high)), "{} m high", m(high));
    let (tl, th) = world::size_of(TEACHER);
    for small in FIRST_SMALL {
        let (l, h) = world::size_of(small);
        assert_eq!((l, h), (tl, th));
        assert!((1.9..=2.3).contains(&m(l)), "{} m long", m(l));
        assert!(world::health_of(small) * 3 < world::health_of(FIRST_HUNT));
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

#[test]
fn a_grazer_survives_one_sword_chain_but_two_give_no_hunt_credit() {
    use sim::moves::champion::{BACKCUT, SWORD_GROUND, UPCUT};
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    assert!(w.begin_harrow_hunt());
    let (x, z) = homes::HARROW_HUNT_MARK;
    stand(&mut w, x as f32 + 10., z as f32);
    idle(&mut w, 1);
    let loose = w.loose;
    // Compare ordinary connected cuts. Catching a fleeing animal is separate.
    let cuts = [SWORD_GROUND, BACKCUT, UPCUT].map(|move_id| {
        let damage = sim::moves::get(Class::Champion, move_id).damage;
        tuning::creature_worth(Class::Champion, damage)
    });
    for kind in FIRST_SMALL {
        let slot = w.bred.slot_of(kind).unwrap();
        for chain in 1..=2 {
            for damage in cuts {
                w.bred.hurt(slot, damage);
            }
            assert_eq!(w.bred.is_slain(kind), chain == 2);
        }
    }
    idle(&mut w, 1);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
    assert!(w.harrow_plate().is_none());
    assert_eq!(w.loose, loose);
    assert!(w.picked[0].is_none());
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
    assert_eq!(
        world::health_of(TEACHER),
        Fx::from_int(health)
            .mul(tuning::underfall_health_share())
            .to_int()
    );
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

/// A guarded breath separates one complete recovery from the next attack.
#[test]
fn it_takes_a_short_breath_after_each_recovery() {
    let mut w = met(Class::Champion, 3.0);
    let (mut ended, mut gaps, mut was_flashing) = (None, Vec::new(), false);
    for _ in 0..6000 {
        w.players[0].health = 1000;
        let at = body_at(&w);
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

/// Harrowgate's arrival on the road can be walked to the quarry's road mark.
#[test]
fn every_mover_can_walk_from_harrow_arrival_to_quarry() {
    let (mx, mz) = homes::HARROW_HUNT_MARK;
    for class in MOVERS {
        let mut w = World::versus_in([class; 2], sim::arena::ArenaId::YARD).seated(1);
        w.players[0] = sim::state::Player::new(class);
        w.begin_harrow_hunt();
        stand(
            &mut w,
            sim::harrow::ROAD.x as f32 / 100.,
            sim::harrow::ROAD.z as f32 / 100.,
        );
        let mut there = false;
        for _ in 0..2400 {
            let feet = w.players[0].pos.add(w.map_origin());
            let (dx, dz) = (mx as f32 - f(feet.x), mz as f32 - f(feet.z));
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

/// Simply being seen from the road must not spend the quarry's chase
/// before the fighter has even reached its lane.
#[test]
fn harrowgate_warns_on_approach_from_the_road() {
    let mut w = World::versus_in([Class::Champion; 2], sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    stand(
        &mut w,
        sim::harrow::ROAD.x as f32 / 100.,
        sim::harrow::ROAD.z as f32 / 100.,
    );
    let (mx, mz) = homes::HARROW_HUNT_MARK;
    let mark = V3::new(Fx::from_int(mx), Fx::ZERO, Fx::from_int(mz));
    let (moves, _) = world::moves_of(homes::FIRST_HUNT);
    for _ in 0..2400 {
        let d = mark.sub(w.players[0].pos.add(w.map_origin()));
        let keys = if f(d.flat_len()) > 11. { Input::W } else { 0 };
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        w.advance([Input::looking_at(keys, aim, 0), Input::default()]);
        if let Some(l) = animal(&w)
            && l.act == 3
        {
            assert_eq!(moves[l.index as usize].unwrap().kind, MoveKind::Charge);
            return;
        }
    }
    panic!(
        "no attack from the road, pursuit {:?}",
        animal(&w).map(|l| l.brain.pursuit)
    );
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
    let mut w = met(Class::Champion, 5.0);
    let full = world::health_of(FIRST_HUNT) as i16;
    // Sprung at six metres, it comes off its mark after her, and she hurts it.
    for _ in 0..1200 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 5.0);
        idle(&mut w, 1);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, i32::from(full) / 2);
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
        off(gate) > f(tuning::first_hunt_leash()),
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

/// **A hunter who only walks away does not launder the fight** (the owner's
/// Dark Souls lean, 2027-01-02): away beyond its mark's reach,
/// it regains only `FirstMendHp` a second, and only when no hunter is within
/// `FirstMendLeft` of its mark; nothing but the fire or
/// a defeat makes it whole (`it_is_whole_and_home_again_after_a_knock_out`).
#[test]
fn a_hunter_who_walks_away_alive_gives_it_back_only_a_little() {
    let mut w = met(Class::Champion, 5.0);
    let full = world::health_of(FIRST_HUNT) as i16;
    for _ in 0..1200 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 5.0);
        idle(&mut w, 1);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, i32::from(full) * 8 / 10);
    let hurt = animal(&w).expect("awake").health;
    // Circling at 45 m (off the leash, inside the mend's reach): nothing.
    for _ in 0..600 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 45.0);
        idle(&mut w, 1);
    }
    assert_eq!(
        animal(&w).map_or(full, |l| l.health),
        hurt,
        "it mended with a hunter still circling at 45 m"
    );
    // Really gone: 80 m off its mark, alive, for 20 s.
    for _ in 0..1200 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 80.0);
        idle(&mut w, 1);
    }
    let after = animal(&w).map_or(full, |l| l.health);
    let mended = i32::from(after) - i32::from(hurt);
    assert!(
        (30..=50).contains(&mended),
        "20 s away at 2 a second: {mended} regained ({hurt} -> {after} of {full})"
    );
    // Far beyond any camp it is still only mending (no distance resets it).
    for _ in 0..300 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 150.0);
        idle(&mut w, 1);
    }
    let far = animal(&w).map_or(full, |l| l.health);
    assert!(far < full, "a distance made it whole");
    assert!(
        i32::from(far) - i32::from(after) >= 10,
        "it kept mending: {after} -> {far}"
    );
}

/// **A small wound is not laundered by being left** (the fights lead,
/// 2027-01-02): at 100 m (past the 70 m where a creature is put to rest, inside
/// the 120 m where it is whole at once) a loss of 50 HP, under an eighth of its
/// health, used to round to nothing in the rest and it woke whole. Now it stays
/// awake and regains only `FirstMendHp` a second.
#[test]
fn a_small_wound_is_mended_a_little_at_a_time_and_not_rounded_away() {
    let mut w = met(Class::Champion, 5.0);
    for _ in 0..1200 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 5.0);
        idle(&mut w, 1);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, 50);
    let hurt = animal(&w).expect("awake").health;
    for _ in 0..300 {
        w.players[0].health = 1000;
        stand(&mut w, mark().0, mark().1 + 100.0);
        idle(&mut w, 1);
    }
    let after = animal(&w).expect("it was put to rest with its wound rounded away");
    let mended = i32::from(after.health) - i32::from(hurt);
    assert!(
        (6..=14).contains(&mended),
        "5 s away at 2 a second: {mended} regained ({hurt} -> {})",
        after.health
    );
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

/// **The quarry's dressing is its own**: a brow pair of horns and a jaw, by the
/// collar rule of a frilled body that wears flesh, and the flesh gene as its only
/// menace gene; no other body (the teacher's, the small ones', every baked row)
/// has any: the menace pass is off for all of them.
#[test]
fn only_the_quarry_wears_the_menace() {
    let count = |kind: usize, name: &str| {
        let g = world::genome_of(kind);
        let mut a = Actor::new(g, V3::ZERO, Fx::ZERO);
        let body = a.body();
        assert!(body.part_count <= sim::beast::MAX_PARTS);
        body.parts().iter().filter(|p| p.name == name).count()
    };
    assert_eq!(count(FIRST_HUNT, "horn"), 2);
    assert_eq!(count(FIRST_HUNT, "frill"), 1);
    assert_eq!(count(FIRST_HUNT, "jaw"), 1);
    for none in ["tusk", "spine", "beak"] {
        assert_eq!(count(FIRST_HUNT, none), 0, "{none}");
    }
    assert_eq!(
        world::genome_of(FIRST_HUNT).menace,
        sim::breed::Menace {
            flesh: true,
            ..sim::breed::Menace::NONE
        }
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

/// **It opens with one big charge** (`breed::homes::is_first_quarry`): its
/// warning, run, damage and length are the knobs', it is in its kit once, and
/// a fighter who waits in the lane is hit by it.
#[test]
fn it_opens_with_one_long_charge() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let charges: Vec<_> = moves[..n]
        .iter()
        .flatten()
        .filter(|m| m.kind == MoveKind::Charge)
        .collect();
    assert_eq!(charges.len(), 1, "{moves:?}");
    let c = charges[0];
    assert_eq!(c.startup, tuning::first_charge_warning());
    assert_eq!(c.damage, tuning::first_charge_damage());
    assert_eq!(c.reach, tuning::first_charge_length());
    assert!(
        c.startup >= 60,
        "a warning of {} frames is not readable",
        c.startup
    );
    let mut w = met(Class::Champion, 14.0);
    let (x, z) = mark();
    let (mut began, mut lost) = (None, 0);
    let start = animal(&w).expect("awake").pos().add(w.map_origin());
    let mut farthest = 0.0f32;
    for _ in 0..600 {
        w.players[0].health = 3000;
        stand(&mut w, x, z + 14.0);
        w.advance([Input::default(); 2]);
        let l = animal(&w).expect("awake");
        if l.act == 3 && began.is_none() {
            began = Some(l.index as usize);
        }
        let at = l.pos().add(w.map_origin());
        farthest =
            farthest.max(((f(at.x) - f(start.x)).powi(2) + (f(at.z) - f(start.z)).powi(2)).sqrt());
        lost = lost.max(3000 - w.players[0].health);
    }
    let first = began.expect("it never moved");
    assert_eq!(
        moves[first].map(|m| m.kind),
        Some(MoveKind::Charge),
        "{first}"
    );
    assert!(farthest > 8.0, "it ran only {farthest} m");
    assert!(
        lost >= tuning::first_charge_damage() / 2,
        "the lane cost {lost}"
    );
}

/// **The charge follows the fighter through the first third of its warning,
/// then its lane is fixed** (the coordinator, 2027-01-02): a sidestep made
/// early is followed and is hit; one made after the lane has frozen is not.
/// What the floor mark draws is the lane it runs (`the_warning_marks_its_lane`).
#[test]
fn the_charge_follows_an_early_sidestep_and_not_a_late_one() {
    let moves = world::moves_of(FIRST_HUNT).0;
    let hit_after_a_step_at = |frame: i16| -> i32 {
        let mut w = met(Class::Champion, 9.0);
        let (x, z) = mark();
        let mut stepped = false;
        let mut lost = 0;
        for _ in 0..900 {
            w.players[0].health = 3000;
            let l = animal(&w).expect("awake");
            let charging =
                l.act == 3 && moves[l.index as usize].is_some_and(|m| m.kind == MoveKind::Charge);
            if charging && l.act_a >= frame {
                stepped = true;
            }
            stand(&mut w, x + if stepped { 4.0 } else { 0.0 }, z + 9.0);
            // A fighter who is still is not seen: he has just moved.
            if stepped {
                w.players[0].vel = V3::new(Fx::from_int(7), Fx::ZERO, Fx::ZERO);
            }
            w.advance([Input::default(); 2]);
            lost = lost.max(3000 - w.players[0].health);
            if stepped && l.act == 0 && lost > 0 {
                break;
            }
        }
        lost
    };
    let third = tuning::first_charge_warning() / 3;
    let early = hit_after_a_step_at(2);
    let late = hit_after_a_step_at((tuning::first_charge_warning() * 2 / 3) as i16);
    assert!(third > 2);
    assert!(early > 0, "an early sidestep was not followed");
    assert_eq!(late, 0, "a late sidestep was still hit for {late}");
}

/// A heavy hit can stop a charge before it launches. The animal should
/// flinch, then show a fresh complete warning even under repeated blows.
#[test]
fn interrupting_a_charge_wins_a_flinch_without_locking_the_quarry() {
    let mut w = met(Class::Champion, 14.0);
    let slot = w.bred.slot_of(FIRST_HUNT).unwrap();
    while w.bred.live[slot].act != 3 {
        assert!(w.frame < 100, "no warning");
        idle(&mut w, 1);
    }
    let first = w.bred.live[slot];
    let moves = world::moves_of(FIRST_HUNT).0;
    assert_eq!(moves[first.index as usize].unwrap().kind, MoveKind::Charge);
    w.bred.hurt(slot, 100);
    let stun = w.bred.live[slot].stun;
    assert!(stun > 0);
    let start = w.frame;
    idle(&mut w, u32::from(stun));
    assert_eq!(w.bred.live[slot].act, 0);
    let mut warned = 0;
    loop {
        idle(&mut w, 1);
        let l = w.bred.live[slot];
        if l.act == 3 {
            let spec = moves[l.index as usize].unwrap();
            if i32::from(l.act_a) >= spec.startup {
                assert_eq!(warned, spec.startup - 1);
                break;
            }
            warned += 1;
        }
        w.bred.hurt(slot, 30);
        w.bred.live[slot].health = first.health;
        assert_eq!(w.bred.live[slot].stun, 0);
        assert!(
            w.frame - start < u32::from(first.brain.rest),
            "phantom recovery"
        );
    }
}

/// A sidestep beats the entire first charge. A hunter who then stands
/// still for ten seconds is a valid target again, but only after a fresh tell.
#[test]
fn a_fighter_out_of_the_lane_is_not_hit() {
    let mut w = met(Class::Champion, 14.0);
    let (x, z) = mark();
    let moves = world::moves_of(FIRST_HUNT).0;
    let mut warned = false;
    let mut ran = false;
    let mut recovered = false;
    let mut next = false;
    for _ in 0..600 {
        let l = animal(&w).expect("awake");
        if l.act == 3 {
            let spec = moves[l.index as usize].unwrap();
            let tick = i32::from(l.act_a);
            if recovered && tick < spec.startup {
                assert!(spec.startup >= sim::tuning::HUMAN_REACTION_FRAMES as i32);
                next = true;
                break;
            }
            assert_eq!(spec.kind, MoveKind::Charge);
            warned = true;
            ran |= tick >= spec.startup && tick < spec.startup + spec.active;
            recovered |= world::open(&l);
        }
        w.players[0].health = 3000;
        stand(&mut w, x + if warned { 7.0 } else { 0.0 }, z + 14.0);
        w.advance([Input::default(); 2]);
        assert_eq!(
            w.players[0].health, 3000,
            "unwarned hit while clear at {}",
            w.frame
        );
    }
    assert!(
        ran && recovered && next,
        "charge, recovery and fresh warning required"
    );
}

/// **The warning marks the lane on the floor** (`breed::stone::charge_cue`,
/// drawn by the same floor markers a stone creature's crack is): from the
/// first frame of the windup, filling through it, red while it runs, and the
/// lane is as long as the charge goes.
#[test]
fn the_warning_marks_its_lane() {
    let mut w = met(Class::Champion, 14.0);
    let (x, z) = mark();
    let (mut told, mut live, mut last) = (0, 0, Fx::ZERO);
    for _ in 0..400 {
        w.players[0].health = 3000;
        stand(&mut w, x, z + 14.0);
        w.advance([Input::default(); 2]);
        let ground = w.terrain();
        let l = animal(&w).expect("awake");
        if let Some(c) = world::stone_cue(&l, w.frame as i32, w.map_origin(), &ground) {
            // The other heavy moves are told by a disc, not a lane.
            let Some(line) = c.line else {
                assert!(c.field.is_some());
                continue;
            };
            assert!(c.progress >= last || c.live, "the fill went back");
            last = c.progress;
            assert!(line.length <= tuning::first_charge_length());
            if c.live {
                live += 1;
            } else {
                told += 1;
                assert!(
                    line.length > Fx::from_int(2),
                    "a lane of {}",
                    f(line.length)
                );
            }
        }
    }
    let warning = tuning::first_charge_warning();
    assert!(told >= warning - 5, "told for {told} of {warning} frames");
    assert!(live >= 30, "red for {live} frames");
}

/// Run a fight at 14 m, the fighter held in its lane, until the animal is
/// spent after its opening charge; returns the world and the kit.
fn spent_after_charge() -> World {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let mut w = met(Class::Champion, 14.0);
    let (x, z) = mark();
    let c = moves[..n]
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == MoveKind::Charge))
        .expect("a charge");
    for _ in 0..400 {
        w.players[0].health = 3000;
        stand(&mut w, x, z + 14.0);
        w.advance([Input::default(); 2]);
        let l = animal(&w).expect("awake");
        let spec = moves[c].expect("charge");
        if l.act == 3 && l.index as usize == c && i32::from(l.act_a) >= spec.startup + spec.active {
            return w;
        }
    }
    panic!("it never charged");
}

/// Where its body really is (mid-move the record's place is where the move
/// began), in map coordinates.
fn body_at(w: &World) -> V3 {
    let ground = w.terrain();
    w.bred
        .body_of(FIRST_HUNT, w.frame as i32, w.map_origin(), &ground, false)
        .expect("awake")
        .pos()
        .add(w.map_origin())
}

/// Hurt it `share` of its health, then watch `frames`: which moves it begins.
fn begun_after(w: &mut World, hurt: i32, frames: i32, off: f32) -> Vec<usize> {
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    // Give the first blow time to be seen. Repeated blows in this
    // same recovery must not each silently advance another forty frames.
    let fresh = world::spent_cue(&animal(w).expect("awake")).is_some_and(|s| s.since == 0);
    for _ in 0..if fresh { 40 } else { 0 } {
        w.players[0].health = 3000;
        let at = body_at(w);
        stand(w, f(at.x), f(at.z) + off);
        w.advance([Input::default(); 2]);
    }
    // (A blow on a guarded animal is a share of itself: ask for what is meant.)
    let meant = if world::open(&animal(w).expect("awake")) {
        hurt
    } else {
        Fx::from_int(hurt).div(tuning::first_guard_share()).to_int()
    };
    w.bred.hurt(slot, meant);
    let (mut began, mut was) = (Vec::new(), None);
    for _ in 0..frames {
        w.players[0].health = 3000;
        let at = body_at(w);
        stand(w, f(at.x), f(at.z) + off);
        w.advance([Input::default(); 2]);
        let l = animal(w).expect("awake");
        let now = (l.act == 3).then_some((l.index, l.act_a));
        if let Some((i, a)) = now
            && a <= 1
            && was.is_none_or(|(j, b)| j != i || b > a)
        {
            began.push(i as usize);
        }
        was = now;
    }
    began
}

/// **A hurt animal does not lie still, and says so first**
/// (`Brain::rouse`): short of the share lost in one rest it lies as it did;
/// past it, it shakes, and answers.
#[test]
fn it_rouses_only_when_hurt_enough_and_shakes_first() {
    let full = world::health_of(FIRST_HUNT);
    let share = tuning::first_rouse_share();
    let small = Fx::from_int(full).mul(share).to_int() / 2;
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let at = |k: MoveKind| {
        moves[..n]
            .iter()
            .position(|m| m.is_some_and(|m| m.kind == k))
    };
    let shake = at(MoveKind::Shake).expect("a shake");
    let answers: Vec<usize> = [
        MoveKind::Charge,
        MoveKind::RearSlam,
        MoveKind::SpikeSpray,
        MoveKind::Stomp,
        MoveKind::TailSweep,
    ]
    .into_iter()
    .filter_map(at)
    .collect();
    // Not enough: nothing is begun through the rest, though it is hurt.
    let mut w = spent_after_charge();
    let quiet = begun_after(&mut w, small, 200, 3.0);
    assert!(
        !quiet.contains(&shake),
        "roused short of the share: {quiet:?}"
    );
    // Enough over two blows in one rest: it shakes, and then answers.
    let mut w = spent_after_charge();
    let mut moves_begun = begun_after(&mut w, small, 20, 3.0);
    moves_begun.extend(begun_after(&mut w, small, 5, 3.0));
    moves_begun.extend(begun_after(&mut w, 10, 700, 3.0));
    let first = moves_begun
        .iter()
        .position(|&m| m == shake)
        .expect("it never roused");
    let next = moves_begun.get(first + 1).copied();
    assert!(
        next.is_some_and(|m| answers.contains(&m)),
        "the shake was not followed by an answer: {moves_begun:?}"
    );
    assert!(
        !moves_begun[..first].iter().any(|m| answers.contains(m)),
        "it answered before it shook: {moves_begun:?}"
    );
}

/// **It notices a fighter standing still beside it** (`senses::sample`): 3 m
/// off and motionless it comes for them, where before it stood for ever.
#[test]
fn it_notices_a_fighter_standing_still_close_by() {
    let mut w = met(Class::Champion, 6.0);
    let (x, z) = mark();
    let (mut begun, mut was) = (0, false);
    stand(&mut w, x, z + 6.0);
    for _ in 0..3000 {
        w.players[0].health = 3000;
        w.advance([Input::default(); 2]);
        let now = animal(&w).is_some_and(|l| l.act == 3);
        begun += (now && !was) as i32;
        was = now;
    }
    assert!(
        begun >= 3,
        "it began {begun} moves in 50 s with a fighter 6 m off standing still"
    );
}

/// **Roused, it stands through its blows** (`Lean::steady`): hit on every
/// frame from the first of its Shake, it still shakes and then answers; while
/// it is merely spent, the same blows flinch it as before.
#[test]
fn a_roused_animal_is_not_interrupted() {
    let full = world::health_of(FIRST_HUNT);
    let share = Fx::from_int(full).mul(tuning::first_rouse_share()).to_int();
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let at = |k: MoveKind| {
        moves[..n]
            .iter()
            .position(|m| m.is_some_and(|m| m.kind == k))
    };
    let shake = at(MoveKind::Shake).expect("a shake");
    let answers: Vec<usize> = [
        MoveKind::Charge,
        MoveKind::RearSlam,
        MoveKind::SpikeSpray,
        MoveKind::Stomp,
        MoveKind::TailSweep,
    ]
    .into_iter()
    .filter_map(at)
    .collect();
    let mut w = spent_after_charge();
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    w.bred.hurt(slot, share + 20);
    let (mut began, mut was, mut stunned) = (Vec::new(), None, false);
    for _ in 0..400 {
        w.players[0].health = 3000;
        let at = animal(&w).expect("awake").pos().add(w.map_origin());
        stand(&mut w, f(at.x), f(at.z) + 3.0);
        w.advance([Input::default(); 2]);
        let l = animal(&w).expect("awake");
        // Every frame, a blow that would flinch it, and health put back.
        w.bred.live[slot].health = 700;
        w.bred.hurt(slot, 150);
        stunned |= l.brain.steady() && animal(&w).is_some_and(|l| l.stun > 0);
        let now = (l.act == 3).then_some((l.index, l.act_a));
        if let Some((i, a)) = now
            && a <= 1
            && was.is_none_or(|(j, b)| j != i || b > a)
        {
            began.push(i as usize);
        }
        was = now;
    }
    let first = began
        .iter()
        .position(|&m| m == shake)
        .expect("it never shook");
    assert!(
        began.get(first + 1).is_some_and(|m| answers.contains(m)),
        "the shake was not followed by an answer: {began:?}"
    );
    assert!(!stunned, "it flinched while roused: {began:?}");
}

/// **A fall says why** (`world::downed_by`): the fighter who stays in the
/// charge's lane is stood up at the gate, whole, and on that one frame is told
/// of the charge; no frame before it says anything.
#[test]
fn a_fall_says_why_once() {
    let mut w = met(Class::Champion, 14.0);
    let (x, z) = mark();
    let (mut told, mut said) = (0, String::new());
    for _ in 0..600 {
        w.players[0].health = w.players[0].health.min(60);
        let before = w.clone();
        w.advance([Input::default(); 2]);
        if let Some(why) = world::downed_by(&before, &w, 0) {
            told += 1;
            said = why.to_string();
        }
        if w.players[0].health > 60 {
            break;
        }
        if told == 0 && w.players[0].health > 0 {
            let near = f(w.players[0].pos.add(w.map_origin()).z) - z;
            if near.abs() > 20.0 {
                stand(&mut w, x, z + 14.0);
            }
        }
    }
    assert_eq!(told, 1, "told {told} times");
    assert!(said.contains("purple lane"), "{said}");
}

/// **Going somewhere whole is not a fall** (the captain round's walk 4,
/// 2027-01-02): `take` at the teacher starts the practice course, which stands
/// the wounded fighter whole somewhere else; that was read as a defeat ("you
/// died") because health rose and the fighter moved in one frame. A defeat
/// stays in the same place; a change of place is not one.
#[test]
fn starting_the_practice_course_is_not_a_fall() {
    let mut w = met(Class::Champion, 14.0);
    w.players[0].health = 500;
    let before = w.clone();
    let mut after = before.clone();
    after.players[0].health = 1000;
    after.players[0].pos = after.players[0]
        .pos
        .add(V3::new(Fx::from_int(5), Fx::ZERO, Fx::ZERO));
    assert!(
        world::downed_by(&before, &after, 0).is_some(),
        "in the same place it is the stand-up of a defeat"
    );
    after.arena = sim::arena::ArenaId::YARD;
    assert_eq!(
        world::downed_by(&before, &after, 0),
        None,
        "another place is not"
    );
    w.players[0].health = 500;
}

/// **Hurt from afar, it spits at once** (`FirstRouseRange`): roused with the
/// fighter further off than that, it does not shake first; it answers.
#[test]
fn hurt_from_afar_it_spits_without_shaking() {
    let full = world::health_of(FIRST_HUNT);
    let share = Fx::from_int(full).mul(tuning::first_rouse_share()).to_int();
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let at = |k: MoveKind| {
        moves[..n]
            .iter()
            .position(|m| m.is_some_and(|m| m.kind == k))
    };
    let shake = at(MoveKind::Shake).expect("a shake");
    let mut w = spent_after_charge();
    let began = begun_after(&mut w, share + 20, 400, 9.0);
    assert!(
        !began.contains(&shake),
        "it shook for somebody 9 m off: {began:?}"
    );
    assert!(!began.is_empty(), "it never answered: {began:?}");
}

/// The guard closes on the first tell and drops on the first frame
/// of recovery. The winding and active frames take the same share.

#[test]
fn it_takes_a_blow_in_full_only_in_the_recovery_of_its_own_move() {
    let mut w = met(Class::Champion, 14.0);
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    let guarded = w.clone().bred.hurt(slot, 100);
    let want = Fx::from_int(100).mul(tuning::first_guard_share()).to_int();
    assert_eq!(guarded, want, "a standing animal took {guarded} of 100");
    let braced = Fx::from_int(100).mul(tuning::first_brace_share()).to_int();
    assert!(braced > 0 && braced <= guarded);
    let mut sampled = [false; 2];
    for _ in 0..180 {
        idle(&mut w, 1);
        let l = w.bred.live[slot];
        if l.act != 3 {
            continue;
        }
        let spec = world::moves_of(FIRST_HUNT).0[l.index as usize].unwrap();
        assert_eq!(spec.kind, MoveKind::Charge);
        let frame = i32::from(l.act_a);
        if frame == 1 || frame == spec.startup + spec.active - 1 {
            assert_eq!(w.clone().bred.hurt(slot, 100), braced);
            assert_eq!(w.clone().bred.hurt(slot, 1), 1, "small hits still register");
            sampled[usize::from(frame != 1)] = true;
        }
        if world::open(&l) {
            break;
        }
    }
    assert_eq!(sampled, [true, true]);
    let mut w = spent_after_charge();
    let slot = w.bred.slot_of(FIRST_HUNT).expect("awake");
    assert!(world::open(&animal(&w).expect("awake")));
    assert_eq!(
        w.bred.hurt(slot, 100),
        100 * tuning::first_opening_bonus() / 100,
        "in its recovery a blow is worth the window's bonus"
    );
}

/// Once the quarry has walked back from a lost chase it should face its
/// gate again. A caster waiting in the lane can be out of hearing range.
#[test]
fn retry_at_bolt_distance_draws_another_warning() {
    use sim::{arena::ArenaId, input::Travel, salvage::Carry};
    let mut w = World::versus_in([Class::Elementalist; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::MORPH)]);
    w.players[0].kit = Carry::GRADUATED;
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    let mut retry = None;
    let mut approach = None;
    let mut held = false;
    for _ in 0..180 * 60 {
        let p = w.players[0];
        // A returning animal can remain awake after defeat. Count the
        // hike to the crest separately from waiting in its attack lane.
        if let Some(back) = retry {
            if p.pos.x <= w.harrow_saddle().x {
                approach.get_or_insert(w.frame);
            }
            assert!(
                approach.is_some() || w.frame - back < 20 * 60,
                "never reached the pasture"
            );
        }
        let Some(l) = animal(&w) else {
            // Both first arrival and defeat put us at the safe camp.
            // Follow the road while the herd is still beyond sight.
            let to = w.harrow_saddle().sub(p.pos);
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            w.advance([Input::looking_at(Input::W, yaw, 0)]);
            continue;
        };
        let d = l.pos().sub(p.pos);
        if let Some(back) = retry {
            held |= d.flat_len() <= Fx::from_int(14);
            assert!(
                approach.is_none_or(|at| w.frame - at < 20 * 60),
                "no warning after returning. distance {:?}, facing {:?}, pursuit {:?}",
                d.flat_len(),
                l.facing(),
                l.brain.pursuit
            );
            if l.act == 3 && l.act_a == 1 && held {
                println!("new attack {} frames after defeat", w.frame - back);
                return;
            }
        }
        let reach = if retry.is_some() { 14 } else { 4 };
        let keys = if d.flat_len() > Fx::from_int(reach) {
            Input::W
        } else {
            0
        };
        let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        w.advance([Input::looking_at(keys, yaw, 0)]);
        if w.players[0].health > p.health
            && w.players[0].pos.sub(p.pos).flat_len() > Fx::from_int(4)
        {
            assert!(retry.is_none());
            retry = Some(w.frame);
        }
    }
    panic!("did not exercise defeat and return");
}

#[test]
fn the_road_crests_before_the_herd_and_you_can_watch_it_feed() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    let (mx, mz) = homes::HARROW_HUNT_MARK;
    // Camp and the outbound watch are places to stop, not combat zones.
    for spot in [sim::harrow::ROAD, sim::harrow::proof::WATCH] {
        stand(&mut w, spot.x as f32 / 100., spot.z as f32 / 100.);
        idle(&mut w, 180);
        assert!(animal(&w).is_none());
        // Even a camera five metres above the road cannot see a six metre
        // silhouette in the pasture through the shoulder of the hill.
        let land = sim::atlas::of(sim::arena::ArenaId::YARD)
            .land
            .as_ref()
            .unwrap();
        let start = w.players[0].pos.add(w.map_origin());
        let ground = land.height(Fx::from_int(mx), Fx::from_int(mz));
        let end = V3::new(Fx::from_int(mx), ground, Fx::from_int(mz));
        assert!((1..100).any(|i| {
            let point = start.add(end.sub(start).scale(Fx::ratio(i, 100)));
            land.height(point.x, point.z) > point.y.add(Fx::from_int(6))
        }));
    }
    let (x, z) = homes::HARROW_HUNT_GATE;
    stand(&mut w, x as f32, z as f32);
    idle(&mut w, 1);
    let start = animal(&w).unwrap().pos();
    let mut far = Fx::ZERO;
    let mut bites = 0;
    for _ in 0..900 {
        idle(&mut w, 1);
        let l = animal(&w).unwrap();
        assert_ne!(l.act, 3);
        far = far.max(l.pos().sub(start).flat_len());
        bites += usize::from(l.act == 0 && l.act_a > 15);
    }
    assert!(far > Fx::from_int(2), "movement {far:?}");
    assert!(bites > 30, "{bites} frames feeding");
}

#[test]
fn harrowgate_retreat_from_a_charge_back_to_the_outbound_hunter() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    let (x, z) = homes::HARROW_HUNT_GATE;
    stand(&mut w, x as f32, z as f32);
    let walk = |w: &mut World, target: V3| {
        let d = target.sub(w.players[0].pos);
        let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::default()]);
    };
    idle(&mut w, 1);
    for _ in 0..900 {
        let l = animal(&w).unwrap();
        if l.act == 3 {
            break;
        }
        walk(&mut w, l.pos());
    }
    assert_eq!(animal(&w).unwrap().act, 3);
    let watch = w.harrow_witness();
    for goal in [w.harrow_saddle(), watch] {
        for _ in 0..1400 {
            if let Some(l) = animal(&w) {
                assert!(l.pos().sub(watch).flat_len() > Fx::from_int(60));
            }
            if w.players[0].pos.sub(goal).flat_len() < Fx::from_int(2) {
                break;
            }
            walk(&mut w, goal);
        }
        assert!(
            w.players[0].pos.sub(goal).flat_len() < Fx::from_int(2),
            "stopped at {:?} before {:?}",
            w.players[0].pos,
            goal
        );
    }
    let health = w.players[0].health;
    assert!(health > 0);
    idle(&mut w, 600);
    assert_eq!(w.players[0].health, health);
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowLaid);
}

#[test]
fn follow_the_wheel_tracks_to_water_without_taking_the_hunt() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    let (x, z) = homes::HARROW_HUNT_GATE;
    stand(&mut w, x as f32, z as f32);
    for (x, z) in sim::harrow::land::TO_WATER {
        let goal = V3::new(Fx::ratio(x, 100), Fx::ZERO, Fx::ratio(z, 100));
        for _ in 0..600 {
            let d = goal.sub(w.players[0].pos.add(w.map_origin()));
            if d.flat_len() < Fx::ratio(3, 2) {
                break;
            }
            let yaw = sim::math::atan2_turns(d.z, d.x).raw() as u16;
            w.advance([Input::looking_at(Input::W, yaw, 0), Input::default()]);
            let herd = animal(&w).expect("watch the herd from the road");
            assert_ne!(herd.act, 3);
            assert!(herd.pos().sub(w.players[0].pos).flat_len() > sim::tuning::first_hunt_leash());
        }
        assert!(
            goal.sub(w.players[0].pos.add(w.map_origin())).flat_len() < Fx::ratio(3, 2),
            "blocked before {goal:?}"
        );
    }
}

/// Let it see a stationary hunter from the same pose and delayed glance
/// on either side. Each answer must use a part on that side. An immediate
/// second challenge in front should draw out the longer commitment.
#[test]
fn its_answer_depends_on_where_the_hunter_stands() {
    use MoveKind::{Bite, Charge, RearSlam, SpikeSpray, Stomp, TailSweep};
    use sim::breed::brain::{Brain, Choice};
    let a = Actor::new(world::genome_of(FIRST_HUNT), V3::ZERO, Fx::ZERO);
    let challenge = |x: i32, z: i32, last: Option<MoveKind>| {
        let mut brain = Brain::new(&a, 42).lean();
        if let Some(kind) = last {
            let mut l = brain.keep(0, V3::ZERO);
            l.last = a.kind_at(kind).unwrap() as u8;
            brain.resume(&l, 0, V3::ZERO, None);
        }
        let target = V3::new(Fx::ratio(x, 10), Fx::ZERO, Fx::ratio(z, 10));
        for i in 0..60 {
            brain.glance(i, target, V3::ZERO);
            if let Choice::Strike {
                index,
                bearing,
                distance,
            } = brain.think(&a, i)
            {
                let (spec, motion) = a.kit[index].unwrap();
                if spec.kind == Stomp {
                    let aimed = sim::breed::strike::aimed(&motion, bearing, distance);
                    let stamp = sim::breed::strike::hit_at(
                        &a.genome,
                        &a.posture,
                        &aimed,
                        &spec,
                        spec.startup + spec.active - 1,
                    );
                    assert!(
                        stamp.iter().any(|h| world::reaches(
                            h,
                            target,
                            tuning::body_height(),
                            tuning::body_radius()
                        )),
                        "wrong forefoot at {x},{z}"
                    );
                }
                return Some(spec.kind);
            }
        }
        None
    };
    for side in [-1, 1] {
        assert_eq!(challenge(-28, side * 5, None), Some(TailSweep));
        assert_eq!(challenge(10, side * 19, None), Some(Stomp));
        assert_eq!(challenge(13, side * 3, None), Some(Stomp));
        assert_eq!(challenge(13, side * 3, Some(Stomp)), Some(RearSlam));
        assert_eq!(
            challenge(-11, side * 5, Some(Stomp)),
            Some(MoveKind::BackKick)
        );
        assert_eq!(challenge(-19, side * 5, Some(Stomp)), Some(TailSweep));
        // Pass the club or the shake and crowd the flank. Move round
        // to the face or stay wide and the kick would not reach.
        for last in [TailSweep, MoveKind::Shake] {
            assert_eq!(
                challenge(5, side * 11, Some(last)),
                Some(MoveKind::BackKick)
            );
            assert_eq!(challenge(20, side * 3, Some(last)), Some(Stomp));
            assert_eq!(challenge(10, side * 19, Some(last)), Some(Stomp));
        }
        assert_eq!(
            challenge(13, side * 3, Some(MoveKind::BackKick)),
            Some(Stomp)
        );
        assert_eq!(challenge(32, side * 3, None), Some(Bite));
        assert_eq!(challenge(32, side * 3, Some(Bite)), Some(RearSlam));
        assert_eq!(challenge(44, side * 3, None), Some(RearSlam));
        assert_eq!(challenge(95, side * 5, None), Some(Charge));
        assert_eq!(challenge(95, side * 5, Some(Charge)), Some(SpikeSpray));
        // Hold its orientation fixed. A different answer here requires
        // a turn, which must precede any further strike from this pose.
        assert_eq!(challenge(-28, side * 5, Some(TailSweep)), None);
        assert_eq!(challenge(10, side * 19, Some(Stomp)), None);
    }
}

/// A slash into the ribs stops there. Its velocity would carry a
/// straight-line prediction right through the animal to the other side.
/// A later sidestep is too recent to see and still beats the kick.
#[test]
fn after_a_stamp_it_kicks_toward_the_last_seen_flank() {
    use sim::breed::{
        brain::{Brain, Choice},
        strike,
    };
    let a = Actor::new(world::genome_of(FIRST_HUNT), V3::ZERO, Fx::ZERO);
    for side in [-1, 1] {
        let mut brain = Brain::new(&a, 42).lean();
        let mut l = brain.keep(0, V3::ZERO);
        l.last = a.kind_at(MoveKind::Stomp).unwrap() as u8;
        brain.resume(&l, 0, V3::ZERO, None);
        let target = V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(side * 11, 10));
        let escaped = target.add(V3::new(Fx::ratio(3, 2), Fx::ZERO, Fx::ZERO));
        let lag = i32::from(tuning::HUMAN_REACTION_FRAMES);
        brain.glance(0, target, V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(-side, 5)));
        brain.glance(lag - 1, escaped, V3::ZERO);
        assert!(!matches!(brain.think(&a, lag - 1), Choice::Strike { .. }));
        let Choice::Strike {
            index,
            bearing,
            distance,
        } = brain.think(&a, lag)
        else {
            panic!("left turning against the ribs");
        };
        let (spec, motion) = a.kit[index].unwrap();
        assert_eq!(spec.kind, MoveKind::BackKick);
        assert_eq!(
            bearing.raw().signum(),
            -side,
            "turn the hind feet toward the attack"
        );
        let aimed = strike::aimed(&motion, bearing, distance);
        let reaches = |point| {
            (spec.startup..spec.startup + spec.active).any(|frame| {
                strike::hit_at(&a.genome, &a.posture, &aimed, &spec, frame)
                    .iter()
                    .any(|s| world::reaches(s, point, tuning::body_height(), tuning::body_radius()))
            })
        };
        assert!(reaches(target));
        assert!(!reaches(escaped));
    }
}

/// The old moving pivot kept tracing a circle around a stationary
/// hunter after a stamp. Turn on the planted foot first, then answer.
#[test]
fn a_hunter_under_its_ribs_cannot_make_it_orbit() {
    use sim::breed::brain::{Brain, Choice};
    for side in [-1, 1] {
        let mut a = Actor::new(world::genome_of(FIRST_HUNT), V3::ZERO, Fx::ZERO);
        let mut brain = Brain::new(&a, 42).lean();
        let mut l = brain.keep(0, V3::ZERO);
        l.last = a.kind_at(MoveKind::Stomp).unwrap() as u8;
        brain.resume(&l, 0, V3::ZERO, None);
        // Beside the shoulder, out of reach of the kicking feet.
        let target = V3::new(Fx::ratio(7, 10), Fx::ZERO, Fx::ratio(side * 13, 10));
        let mut answer = None;
        for i in 0..180 {
            brain.glance(i, target, V3::ZERO);
            let choice = brain.think(&a, i);
            if let Choice::Strike { index, .. } = choice {
                answer = Some(a.kit[index].unwrap().0.kind);
                break;
            }
            Brain::act(choice, &mut a);
            a.step();
        }
        assert_eq!(answer, Some(MoveKind::RearSlam));
        assert!(a.at.flat_len() < Fx::ratio(1, 4), "moved while turning");
    }
}

/// Same grounded blade, first just before the hoof falls, then after.
/// A raised plate catches the blow. The dropped one gives the full hit.
#[test]
fn a_plate_turns_the_blade_until_the_hoof_lands() {
    let hit = |open| {
        let mut w = met(Class::Champion, 3.0);
        let slot = w.bred.slot_of(FIRST_HUNT).unwrap();
        let moves = world::moves_of(FIRST_HUNT).0;
        let hoof = moves
            .iter()
            .position(|s| s.is_some_and(|m| m.kind == MoveKind::Stomp))
            .unwrap();
        let spec = moves[hoof].unwrap();
        let l = &mut w.bred.live[slot];
        let hp = l.health;
        l.act = 3;
        l.index = hoof as u8;
        l.act_a = if open {
            (spec.startup + spec.active) as i16
        } else {
            1
        };
        l.grace = 100;
        l.facing = 16384;
        for i in 0..28 {
            let hand = Input::looking_at(if i == 0 { Input::LEFT } else { 0 }, 49152, 0);
            w.advance([hand, Input::default()]);
            let l = w.bred.live[slot];
            if l.health < hp {
                assert_eq!(world::open(&l), open);
                return (hp - l.health, w.players[0].frozen);
            }
        }
        panic!("sword missed (open={open})");
    };
    let guarded = hit(false);
    let clean = hit(true);
    assert!(
        guarded.0 > 0 && guarded.0 < clean.0,
        "{guarded:?} vs {clean:?}"
    );
    assert!(guarded.1 > clean.1, "{guarded:?} vs {clean:?}");
}

#[test]
fn harrowgate_grazers_part_for_the_charge_before_it_reaches_them() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    let (x, z) = homes::HARROW_HUNT_MARK;
    stand(&mut w, x as f32 + 14., z as f32);
    let lane = (0..400)
        .find_map(|_| {
            idle(&mut w, 1);
            let l = animal(&w)?;
            world::stone_cue(&l, w.frame as i32, w.map_origin(), &w.terrain())?.line
        })
        .expect("first charge");
    let side = V3::new(lane.dir.z.neg(), Fx::ZERO, lane.dir.x);
    let mid = lane
        .from
        .add(lane.dir.scale(lane.length.mul(Fx::ratio(1, 2))));
    // One on the centre line and one to each side, all in the path of the run.
    let slots = FIRST_SMALL.map(|k| w.bred.slot_of(k).unwrap());
    for (i, s) in slots.into_iter().enumerate() {
        let offset = Fx::from_int(i as i32 - 1);
        let p = mid.add(side.add(lane.dir.scale(Fx::from_int(3))).scale(offset));
        let y = w
            .terrain()
            .floor_below(w.terrain().over_the_lower(p.x, p.z));
        let l = &mut w.bred.live[s];
        l.x = p.x.raw();
        l.y = y.raw();
        l.z = p.z.raw();
        l.facing = sim::math::atan2_turns(lane.dir.z, lane.dir.x).raw() as i16;
    }
    idle(&mut w, (tuning::first_charge_warning() - 1) as u32);
    for (i, s) in slots.into_iter().enumerate() {
        let l = w.bred.live[s];
        let off = l.pos().sub(mid).dot(side);
        assert!(
            off.abs() > lane.half.add(Fx::ONE),
            "grazer {i} at {off:?} m"
        );
        if i != 1 {
            assert_eq!(off < Fx::ZERO, i == 0);
        }
    }
}

#[test]
fn a_hit_after_harrowgate_victory_scatters_small_grazers_and_they_can_still_be_hurt() {
    let mut w = World::versus_in(PAIR, sim::arena::ArenaId::YARD).seated(1);
    w.begin_harrow_hunt();
    let (x, z) = homes::HARROW_HUNT_MARK;
    stand(&mut w, x as f32 + 10., z as f32);
    idle(&mut w, 1);
    let q = w.bred.slot_of(FIRST_HUNT).unwrap();
    w.bred.hurt(q, 100_000);
    assert!(w.first_hunt_won());
    idle(&mut w, 160);
    let small = FIRST_SMALL.map(|k| w.bred.slot_of(k).unwrap());
    let victim = small[1];
    let before = small.map(|s| w.bred.live[s].pos().add(w.map_origin()));
    // Outside their personal space. The blow alone causes the flight.
    stand(&mut w, f(before[1].x) + 4., f(before[1].z));
    assert_eq!(w.bred.hurt(victim, 1), 1);
    idle(&mut w, 30);
    let mut again = w.clone();
    idle(&mut w, 60);
    idle(&mut again, 60);
    assert_eq!(w.bred.live, again.bred.live);
    let mut moved = 0;
    for (i, s) in small.into_iter().enumerate() {
        let after = w.bred.live[s].pos().add(w.map_origin());
        let shift = after.sub(before[i]);
        if i == 1 {
            assert!(shift.x < Fx::from_int(-3), "victim moved {shift:?}");
        }
        if before[i].sub(before[1]).flat_len() < tuning::herd_burst_reach() {
            assert!(
                shift.flat_len() > Fx::from_int(3),
                "grazer {i} moved {shift:?}"
            );
            moved += 1;
        }
    }
    assert!(moved >= 2);
    // No immunity during flight. Let them settle and check they watch
    // from a distance instead of following their teacher back into reach.
    assert_eq!(w.bred.hurt(victim, 1), 1);
    idle(&mut w, 480);
    let l = w.bred.live[victim];
    assert_eq!(l.act, 0);
    assert!(l.pos().sub(w.players[0].pos).flat_len() > Fx::from_int(8));
    w.bred.hurt(victim, 100_000);
    assert!(w.bred.is_slain(FIRST_SMALL[1]));
    assert_eq!(w.bred.first_hunt, FirstHunt::HarrowWon);
}

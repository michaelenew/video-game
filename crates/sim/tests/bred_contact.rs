//! Contact audits in simulation time. Run with --nocapture for the first and
//! last dangerous frame, by move, and exact damage in the live charge.
use sim::beast::MAX_PARTS;
use sim::breed::{
    build::{self, MoveKind},
    homes::FIRST_HUNT,
    strike::{self, Sphere},
    world::{
        self, Live, PartBox,
        contact::{self, Target},
    },
};
use sim::{Class, Fx, Input, V3, World};

const BLANK: PartBox = PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};
const UP: V3 = V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);

fn target(feet: V3) -> Target {
    Target {
        feet,
        height: sim::tuning::body_height(),
        radius: sim::tuning::body_radius(),
        untouchable: false,
    }
}

#[test]
fn the_upper_corner_of_a_sphere_is_air_but_a_shock_stays_square() {
    let s = Sphere {
        at: V3::ZERO,
        radius: Fx::ONE,
        height: Fx::ZERO,
    };
    let t = target(V3::new(Fx::ratio(14, 10), Fx::ratio(9, 10), Fx::ZERO));
    let hit = |s: &Sphere| world::reaches(s, t.feet, t.height, t.radius);
    assert!(!hit(&s));
    assert!(hit(&Sphere {
        height: Fx::ONE,
        ..s
    }));
    assert!(hit(&Sphere {
        at: UP.scale(Fx::ratio(8, 10)),
        ..s
    }));
}

#[test]
fn a_thin_rotated_limb_has_no_invisible_skirt_or_gaps_between_balls() {
    let along = V3::from_turns(Fx::ratio(1, 8));
    let across = UP.cross(along);
    let p = PartBox {
        axes: [along, across, UP],
        half: V3::new(Fx::from_int(3), Fx::ratio(1, 20), Fx::ratio(1, 2)),
        ..BLANK
    };
    let thin = Fx::ratio(1, 100);
    let cut = |at: V3| p.touches(at.sub(UP), at.add(UP), thin);
    let mid = along.scale(Fx::ratio(3, 2));
    assert!(cut(mid));
    assert!(!cut(mid.add(across.scale(Fx::ratio(1, 10)))));
    assert!(!cut(along.scale(Fx::ratio(31, 10))));
}

fn striking(kind: usize, index: usize, frame: i32, reach: Fx) -> Live {
    Live {
        kind: kind as u8,
        health: 100,
        act: 3,
        index: index as u8,
        act_a: frame as i16,
        dist: reach.raw(),
        ..Live::EMPTY
    }
}

#[test]
fn a_charge_hurts_only_as_its_drawn_anatomy_passes_through() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Charge).map(|s| (i, s)))
        .unwrap();
    let sample = |f| striking(FIRST_HUNT, index, f, m.reach);
    let mut seen = 0;
    for frame in 0..strike::frames(&m) {
        let live = sample(frame);
        let active = contact::strikers(&live);
        assert_eq!(
            active.is_some(),
            (m.startup..m.startup + m.active).contains(&frame)
        );
        let Some(active) = active else { continue };
        let prev = sample(frame - 1);
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(&live, frame, V3::ZERO, &mut parts);
        // Probe around the muzzle. This also tests for false positives
        // above the shoulders and on either side of its lane.
        let head = parts[..n].iter().find(|p| p.name == "head").unwrap();
        let probe = |feet| {
            let t = target(feet);
            contact::limb(&live, frame, V3::ZERO, &active, t, (&prev, t))
        };
        let here = head.centre.sub(UP.scale(Fx::ratio(9, 10)));
        assert!(probe(here).is_some(), "frame {frame}");
        assert_eq!(probe(here.add(UP.scale(Fx::from_int(14)))), None);
        for side in [-1, 1] {
            assert_eq!(
                probe(here.add(V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(14 * side)))),
                None
            );
        }
        let lane = target(V3::new(Fx::from_int(10), Fx::ZERO, Fx::ZERO));
        let touched = probe(lane.feet);
        println!("charge frame {frame} at 10 m: {touched:?}");
        seen += usize::from(touched.is_some());
    }
    assert!(seen > 0 && seen < m.active as usize);
}

#[test]
fn a_stamp_hits_with_the_falling_hoof_then_the_floor() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Stomp).map(|s| (i, s)))
        .unwrap();
    let sample = |f| striking(FIRST_HUNT, index, f, m.reach);
    let floor = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD).terrain();
    let sole = |l: &Live| {
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(l, i32::from(l.act_a), V3::ZERO, &mut parts);
        *parts[..n].iter().find(|p| p.name == "fore.l.foot").unwrap()
    };
    let landing = m.startup + m.active - 1;
    let mut falling = 0;
    for frame in 0..strike::frames(&m) {
        let l = sample(frame);
        let hit = world::blow_out(&l, frame, V3::ZERO, &floor);
        let active = contact::strikers(&l);
        if !(m.startup..=landing).contains(&frame) {
            assert!(active.is_none() && hit.count == 0, "contact at {frame}");
            continue;
        }
        let foot = sole(&l);
        if frame == landing {
            assert!(active.is_none());
            assert_eq!(hit.count, 1);
            let wave = hit.spheres[0];
            assert_eq!(wave.height, strike::SHOCK_HEIGHT);
            assert!(wave.at.sub(foot.centre).flat_len() < Fx::ratio(1, 100));
            continue;
        }
        let was = sample(frame - 1);
        let prev = sole(&was);
        let drop = prev.centre.y.sub(foot.centre.y);
        println!(
            "stamp frame {frame}, hoof dropped {:.3} m",
            drop.to_f32_for_render()
        );
        assert!(drop > Fx::ratio(1, 20), "hit from a held leg at {frame}");
        let active = active.unwrap();
        assert_eq!(active, [foot.name, "", "", ""]);
        let probe = |now, last| contact::limb(&l, frame, V3::ZERO, &active, now, (&was, last));
        let here = target(foot.centre.sub(UP));
        assert_eq!(probe(here, here), Some(foot.name));
        // Crossing the foot between samples counts only when both
        // samples were dangerous. Never sweep in from the warning.
        let side = V3::new(Fx::ZERO, Fx::ZERO, Fx::ratio(3, 2));
        let left = target(prev.centre.sub(UP).sub(side));
        let right = target(here.feet.add(side));
        assert_eq!(probe(right, left), (frame > m.startup).then_some(foot.name));
        falling += 1;
    }
    assert!(falling >= 2, "no live descent to sweep");
}

#[test]
fn each_generated_melee_frame_has_a_visible_striker_and_a_hittable_body() {
    let mut checked = 0;
    for kind in (0..world::KINDS).chain([FIRST_HUNT]) {
        let (moves, n) = world::moves_of(kind);
        for (index, m) in moves[..n].iter().enumerate() {
            let Some(m) = m.filter(|m| m.damage > 0) else {
                continue;
            };
            let mut live_frames = 0;
            for frame in m.startup..m.startup + m.active {
                let l = striking(kind, index, frame, m.reach);
                let Some(active) = contact::strikers(&l) else {
                    continue;
                };
                let mut parts = [BLANK; MAX_PARTS];
                let len = world::boxes(&l, frame, V3::ZERO, &mut parts);
                let striker = parts[..len]
                    .iter()
                    .find(|p| strike::struck_by(p.name, &active) && !build::flesh::is_root(p.name));
                let Some(p) = striker else {
                    panic!("{kind} {:?} frame {frame}: {active:?} missing", m.kind)
                };
                assert!(
                    contact::blade(&l, frame, V3::ZERO, p.centre, p.centre, Fx::ratio(1, 100))
                        .is_some(),
                    "{kind} {:?} {} frame {frame}",
                    m.kind,
                    p.name
                );
                live_frames += 1;
            }
            if live_frames > 0 {
                println!(
                    "row {kind} {:?}: contact begins {}, body frames {live_frames}",
                    m.kind, m.startup
                );
                checked += live_frames;
            }
        }
    }
    assert!(checked > 100);
}

#[test]
fn the_actual_hunter_takes_one_contact_on_the_charge() {
    use sim::breed::homes::HARROW_HUNT_MARK;
    let mut w = World::versus_in([Class::Champion; 2], sim::arena::ArenaId::YARD).seated(1);
    w.players[0].kit = sim::salvage::Carry::GRADUATED;
    assert!(w.begin_harrow_hunt());
    // A raw Yard starts a lesson and restores health each frame.
    // Starting a real save puts away those targets.
    let mut w = sim::replay::Camp::arrival(&w, &[]).unwrap().world();
    assert!(w.standing_course().is_none());
    let (x, z) = HARROW_HUNT_MARK;
    let at = V3::new(Fx::from_int(x + 10), Fx::ZERO, Fx::from_int(z)).sub(w.map_origin());
    let terrain = w.terrain();
    w.players[0].pos = V3::new(
        at.x,
        terrain.floor_below(terrain.over_the_lower(at.x, at.z)),
        at.z,
    );
    let mut contacts = 0;
    let mut damage = 0;
    let mut warned = None;
    for _ in 0..500 {
        let before = w.bred.live;
        let player = w.players[0];
        w.advance([Input::default(); 2]);
        let Some(slot) = w.bred.slot_of(FIRST_HUNT) else {
            continue;
        };
        let l = w.bred.live[slot];
        let charging = l.act == 3
            && world::moves_of(FIRST_HUNT).0[l.index as usize]
                .is_some_and(|s| s.kind == MoveKind::Charge);
        if !charging && warned.is_some() {
            break;
        }
        if !charging {
            continue;
        }
        let now = w.frame as i32;
        let start = *warned.get_or_insert(now);
        let first = contact::strikers(&l).and_then(|active| {
            contact::limb(
                &l,
                now,
                w.map_origin(),
                &active,
                target(w.players[0].pos),
                (&before[slot], target(player.pos)),
            )
        });
        if first.is_some() {
            contacts += 1;
        }
        if w.players[0].health < player.health {
            println!("charge f{now} ({start} first warning) hit by {first:?}");
            assert!(first.is_some());
            damage += 1;
        }
    }
    assert!(contacts > 0);
    assert_eq!(damage, 1);
}

#[test]
fn lowered_head_moves_the_hurt_volume_and_aim_proxy_with_the_skin() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Charge).map(|s| (i, s)))
        .unwrap();
    let mut frames = 0;
    for f in m.startup + m.active..strike::frames(&m) {
        let l = striking(FIRST_HUNT, index, f, m.reach);
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(&l, f, V3::ZERO, &mut parts);
        let head = parts[..n].iter().find(|p| p.name == "head").unwrap().centre;
        let mut balls = [(V3::ZERO, Fx::ZERO); world::MAX_BALLS];
        let count = world::balls(&l, f, V3::ZERO, &mut balls);
        assert!(
            balls[..count].iter().any(|(p, _)| *p == head),
            "head missing at {f}"
        );
        assert!(contact::blade(&l, f, V3::ZERO, head, head, Fx::ratio(1, 100)).is_some());
        let mut original = [BLANK; MAX_PARTS];
        let n = world::unspent_boxes(&l, f, V3::ZERO, &mut original);
        if !original[..n]
            .iter()
            .any(|p| p.touches(head, head, Fx::ratio(1, 100)))
        {
            frames += 1;
        }
    }
    println!("{frames} recovery frames expose the head where the original body would miss");
    assert!(frames > 0);
}

#[test]
fn a_back_kick_drives_the_feet_rearward_over_a_planted_front_pair() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::BackKick).map(|s| (i, s)))
        .unwrap();
    let sample = |f| striking(FIRST_HUNT, index, f, m.reach);
    let mut parts = [BLANK; MAX_PARTS];
    let mut start = None;
    let mut landed = false;
    let mut previous = [V3::ZERO; 4];
    let legs = ["hind.l.lower", "hind.l.foot", "hind.r.lower", "hind.r.foot"];
    assert!(m.startup >= i32::from(sim::tuning::HUMAN_REACTION_FRAMES));
    assert!(m.active >= 2);
    for f in m.startup - 1..m.startup + m.active {
        let l = sample(f);
        let n = world::boxes(&l, f, V3::ZERO, &mut parts);
        let hoof = |name| parts[..n].iter().find(|b| b.name == name).unwrap().centre;
        let front = hoof("fore.l.foot");
        let back = hoof("hind.l.foot");
        let (planted, tucked) = *start.get_or_insert((front, back));
        assert!(
            sim::math::wide_len(front.sub(planted)) < Fx::ratio(1, 10),
            "support slid at {f}"
        );
        let now = legs.map(hoof);
        let was = std::mem::replace(&mut previous, now);
        let active = contact::strikers(&l);
        if f < m.startup {
            assert!(active.is_none(), "early kick at {f}");
            continue;
        }
        let active = active.unwrap();
        assert_eq!(active, legs, "a thigh must not strike");
        for ((name, part), prev) in legs.into_iter().zip(now).zip(was) {
            let travel = prev.x.sub(part.x);
            assert!(travel > Fx::ratio(1, 10), "held {name} at {f}");
            if f == m.startup {
                // Clear a shin's width on the first hit beside the hip.
                assert!(travel > Fx::ratio(1, 4), "tucked {name} at release");
            }
        }
        // Start behind the haunch, clear of the gathered hind feet.
        let t = target(V3::new(Fx::ratio(-17, 10), Fx::ZERO, tucked.z));
        let touches = contact::limb(&l, f, V3::ZERO, &active, t, (&sample(f - 1), t)).is_some();
        if f == m.startup {
            assert!(!touches);
        }
        landed |= touches;
        if f == m.startup + m.active - 1 {
            assert!(
                tucked.x.sub(back.x) > Fx::ratio(13, 10),
                "rear hoof barely moved"
            );
        }
        println!("BackKick {f} front {front:?}, rear {back:?}, hits behind {touches}");
    }
    assert!(landed);
}

#[test]
fn a_dodge_ending_clear_of_the_sweeping_tail_is_safe() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::TailSweep).map(|s| (i, s)))
        .unwrap();
    let sample = |f| striking(FIRST_HUNT, index, f, m.reach);
    let mut escaped = 0;
    for frame in m.startup + 1..m.startup + m.active {
        let last = sample(frame - 1);
        let now = sample(frame);
        let active = contact::strikers(&now).unwrap();
        let mut b = [BLANK; MAX_PARTS];
        let n = world::boxes(&last, frame - 1, V3::ZERO, &mut b);
        let tip = b[..n].iter().find(|p| p.name == "tail tip").unwrap().centre;
        let t = target(tip.sub(UP));
        let immune = Target {
            untouchable: true,
            ..t
        };
        let hit = |t, previous| contact::limb(&now, frame, V3::ZERO, &active, t, (&last, previous));
        assert_eq!(hit(immune, t), None);
        let previous = hit(t, t);
        let exposed = hit(t, immune);
        if previous.is_some() && exposed.is_none() {
            escaped += 1;
            println!("escaped the swept tip at f{frame}");
        }
        let static_contact = contact::limb(&now, frame, V3::ZERO, &active, t, (&Live::EMPTY, t));
        assert_eq!(exposed, static_contact);
    }
    assert!(escaped > 0, "tail never swung clear in one frame");
}

#[test]
fn the_club_coils_high_but_sweeps_low_and_settles_safely() {
    let (moves, _) = world::moves_of(FIRST_HUNT);
    let (index, m) = moves
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::TailSweep).map(|s| (i, s)))
        .unwrap();
    let release = m.startup;
    let end = release + m.active;
    let mut high = 0;
    let mut previous = None;
    for frame in 0..strike::frames(&m) {
        let live = striking(FIRST_HUNT, index, frame, m.reach);
        let active = (release..end).contains(&frame);
        assert_eq!(contact::strikers(&live).is_some(), active);
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(&live, frame, V3::ZERO, &mut parts);
        let club = parts[..n].iter().find(|p| p.name == "tail tip").unwrap();
        let tip = club.centre.add(club.axes[0].scale(club.half.x));
        if frame < release && tip.y > Fx::ratio(5, 2) {
            high += 1;
        }
        if active {
            assert!(tip.y < Fx::ratio(13, 10), "high swing at {frame}");
        } else if let Some(last) = previous {
            assert!(tip.sub(last).len() < Fx::ratio(2, 5), "snap at {frame}");
        }
        previous = Some(tip);
    }
    assert!(high >= release / 4, "no sustained windup above the back");
}

#[test]
fn a_rush_plants_the_forefeet_then_drives_the_head_low() {
    // The ford hunter, den scavenger and long-necked filter feeder.
    for kind in [4, 7, 15] {
        let (index, m) = world::moves_of(kind)
            .0
            .into_iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Rush).map(|s| (i, s)))
            .unwrap();
        let mut crest = Fx::ZERO;
        let mut lifted = [false; 2];
        for f in 0..=m.startup {
            let l = striking(kind, index, f, m.reach);
            assert_eq!(contact::strikers(&l).is_some(), f == m.startup);
            let mut parts = [BLANK; MAX_PARTS];
            let n = world::boxes(&l, f, V3::ZERO, &mut parts);
            let part = |name: &str| parts[..n].iter().find(|p| p.name == name).unwrap();
            let head = part("head");
            assert!(
                head.axes[0].x > Fx::ZERO,
                "neck folded back on {kind} at {f}"
            );
            if f < m.startup / 2 {
                crest = crest.max(head.centre.y);
            }
            for (side, name) in ["fore.l.foot", "fore.r.foot"].iter().enumerate() {
                let height = part(name).centre.y;
                lifted[side] |= height > Fx::ratio(1, 8);
                if f == m.startup - 1 {
                    assert!(lifted[side] && height < Fx::ratio(1, 10));
                }
            }
            if f == m.startup - 1 {
                assert!(
                    head.centre.y < crest.mul(Fx::ratio(4, 5)),
                    "head barely moved on {kind}"
                );
            }
        }
    }
}

#[test]
fn the_frill_clears_the_stamp_and_the_shove_starts_at_contact() {
    let sample = |kind, part: &str, offset| {
        let (moves, _) = world::moves_of(FIRST_HUNT);
        let (i, m) = moves
            .iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == kind).map(|m| (i, m)))
            .unwrap();
        let f = m.startup + offset;
        let l = striking(FIRST_HUNT, i, f, m.reach);
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(&l, f, V3::ZERO, &mut parts);
        parts[..n].iter().find(|p| p.name == part).unwrap().centre
    };
    for offset in -23..-6 {
        let head = sample(MoveKind::Stomp, "head", offset);
        let hoof = sample(MoveKind::Stomp, "fore.l.foot", offset);
        assert!(
            head.z.sub(hoof.z) > Fx::ratio(4, 5),
            "at {offset}: {head:?} {hoof:?}"
        );
    }
    let rise = sample(MoveKind::Shake, "shoulders", 0)
        .y
        .sub(sample(MoveKind::Shake, "shoulders", -1).y);
    assert!(rise > Fx::ratio(1, 20), "first frame rise {rise:?}");
}

/// The quarry gets one delayed look, then swings past the side the
/// hunter chose. Moving to the shoulder during the warning still works.
#[test]
fn after_the_kick_the_club_can_reach_both_hips() {
    use sim::breed::actor::Actor;
    use sim::breed::brain::{Brain, Choice};
    let a = Actor::new(world::genome_of(FIRST_HUNT), V3::ZERO, Fx::ZERO);
    for side in [-1, 1] {
        let mut brain = Brain::new(&a, 42).lean();
        let mut memory = brain.keep(0, V3::ZERO);
        memory.last = a.kind_at(MoveKind::BackKick).unwrap() as u8;
        brain.resume(&memory, 0, V3::ZERO, None);
        let hip = V3::new(Fx::ratio(-7, 10), Fx::ZERO, Fx::from_int(side));
        let shoulder = hip.add(V3::new(Fx::from_int(2), Fx::ZERO, Fx::ZERO));
        let lag = i32::from(sim::tuning::HUMAN_REACTION_FRAMES);
        brain.glance(0, hip, V3::ZERO);
        brain.glance(lag - 1, shoulder, V3::ZERO);
        let Choice::Strike {
            index,
            bearing,
            distance,
        } = brain.think(&a, lag)
        else {
            panic!("no answer at the hip");
        };
        let spec = a.kit[index].unwrap().0;
        assert_eq!(spec.kind, MoveKind::TailSweep);
        let pose = |f| Live {
            act_b: bearing.raw() as i16,
            ..striking(FIRST_HUNT, index, f, distance)
        };
        let sweep = |t| {
            (spec.startup..spec.startup + spec.active).find_map(|f| {
                let l = pose(f);
                contact::limb(
                    &l,
                    f,
                    V3::ZERO,
                    &contact::strikers(&l)?,
                    t,
                    (&pose(f - 1), t),
                )
            })
        };
        assert!(sweep(target(hip)).is_some_and(|name| name.starts_with("tail")));
        // Same position on either side at the end of a Reaver lunge.
        // A one-way swing wound past the right side before going live.
        let flank = V3::new(Fx::ratio(97, 100), Fx::ZERO, Fx::ratio(side * 155, 100));
        assert!(sweep(target(flank)).is_some(), "missed side {side}");
        assert!(sweep(target(shoulder)).is_none());
    }
}

/// Once the club has passed, a hunter running after it used to keep
/// both turning in a circle for the rest of the chase.
#[test]
fn chasing_the_club_after_a_sweep_exposes_the_hunter_again() {
    use sim::breed::actor::Actor;
    use sim::breed::brain::{Brain, Choice};
    for side in [-1, 1] {
        let mut a = Actor::new(world::genome_of(FIRST_HUNT), V3::ZERO, Fx::ZERO);
        let mut brain = Brain::new(&a, 42).lean();
        let mut memory = brain.keep(0, V3::ZERO);
        memory.last = a.kind_at(MoveKind::TailSweep).unwrap() as u8;
        brain.resume(&memory, 0, V3::ZERO, None);
        let mut hunter = V3::new(Fx::ratio(-35, 10), Fx::ZERO, Fx::ratio(side * 11, 10));
        let mut answer = None;
        for i in 0..180 {
            // Run at up to 6 m/s, keeping just over a metre off the club.
            let club = a.at.sub(V3::from_turns(a.facing).scale(Fx::ratio(34, 10)));
            let follow = club.sub(hunter);
            let pace = follow
                .flat_len()
                .sub(Fx::ratio(5, 4))
                .max(Fx::ZERO)
                .min(Fx::ratio(1, 10));
            let step = follow.normalized().scale(pace);
            hunter = hunter.add(step);
            brain.glance(i, hunter, step);
            let choice = brain.think(&a, i);
            if let Choice::Strike {
                index,
                bearing,
                distance,
            } = choice
            {
                answer = Some((index, bearing, distance));
                break;
            }
            Brain::act(choice, &mut a);
            a.step();
        }
        let (index, bearing, distance) =
            answer.expect("still following the club after half a turn");
        let spec = a.kit[index].unwrap().0;
        assert_eq!(spec.kind, MoveKind::TailSweep);
        let t = target(a.to_own(hunter));
        let pose = |f| Live {
            act_b: bearing.raw() as i16,
            ..striking(FIRST_HUNT, index, f, distance)
        };
        let hit = (spec.startup..spec.startup + spec.active).find_map(|f| {
            let l = pose(f);
            contact::limb(
                &l,
                f,
                V3::ZERO,
                &contact::strikers(&l)?,
                t,
                (&pose(f - 1), t),
            )
        });
        assert!(
            hit.is_some_and(|name| name.starts_with("tail")),
            "club missed on side {side}"
        );
    }
}

#[test]
fn the_ford_hunter_dives_between_its_rakes_but_stands_tall_to_stamp() {
    // The ford hunter and its six-legged relative in the wood.
    for kind in [4, 37] {
        let sample = |move_kind, at: Fx| {
            let (index, m) = world::moves_of(kind)
                .0
                .into_iter()
                .enumerate()
                .find_map(|(i, m)| m.filter(|s| s.kind == move_kind).map(|s| (i, s)))
                .unwrap();
            let f = Fx::from_int(m.startup).mul(at).to_int();
            let l = striking(kind, index, f, m.reach);
            assert!(contact::strikers(&l).is_none());
            let mut parts = [BLANK; MAX_PARTS];
            let n = world::boxes(&l, f, V3::ZERO, &mut parts);
            ["head", "shoulders", "fore.l.foot", "fore.r.foot"]
                .map(|name| parts[..n].iter().find(|b| b.name == name).unwrap().centre)
        };
        let [high, up, left, right] = sample(MoveKind::Rush, Fx::ratio(1, 5));
        let [low, down, planted, lifting] = sample(MoveKind::Rush, Fx::ratio(1, 2));
        let [_, _, a, b] = sample(MoveKind::Rush, Fx::ratio(7, 10));
        let [head, shoulder, hoof, support] = sample(MoveKind::Stomp, Fx::ratio(1, 2));
        let ground = Fx::ratio(1, 10);
        assert!(left.y > Fx::ratio(1, 2) && right.y < ground);
        assert!(planted.y < ground && lifting.y > Fx::ratio(1, 3));
        assert!(a.y < ground && b.y < ground);
        assert!(high.y.sub(low.y) > Fx::ONE && up.y.sub(down.y) > Fx::ratio(1, 2));
        assert!(shoulder.y > down.y.add(Fx::ratio(1, 2)) && head.z > Fx::ratio(1, 5));
        assert!(hoof.y > Fx::ratio(19, 20) && support.y < ground);
        assert!(hoof.x.sub(support.x) > Fx::ONE);
    }
}

#[test]
fn a_turning_stamp_brings_the_shin_round_with_the_downswing() {
    for kind in [4, 37] {
        let (index, m) = world::moves_of(kind)
            .0
            .into_iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::Stomp).map(|s| (i, s)))
            .unwrap();
        let sample = |f| {
            let mut l = striking(kind, index, f, m.reach);
            l.act_b = Fx::ratio(-1, 8).raw() as i16;
            assert_eq!(contact::strikers(&l).is_some(), f == m.startup);
            let mut parts = [BLANK; MAX_PARTS];
            let n = world::boxes(&l, f, V3::ZERO, &mut parts);
            ["fore.l", "fore.l.lower", "fore.l.foot"]
                .map(|name| *parts[..n].iter().find(|p| p.name == name).unwrap())
        };
        // Stand where the shin hits at release.
        let hit = sample(m.startup)[1].centre;
        let t = target(V3::new(hit.x, Fx::ZERO, hit.z));
        let bottom = t.feet.add(UP.scale(t.radius));
        let top = t.feet.add(UP.scale(t.height.sub(t.radius)));
        let mut last = sample(0);
        for f in 1..=m.startup {
            let leg = sample(f);
            for (part, previous) in leg.iter().zip(last) {
                let travel = part.centre.sub(previous.centre).len();
                assert!(travel < Fx::ratio(3, 10), "snap at {f}");
                if f <= m.startup * 3 / 4 {
                    assert!(
                        !part.touches(bottom, top, t.radius),
                        "{} in hold at {f}",
                        part.name
                    );
                }
                if f == m.startup && part.name == "fore.l.lower" {
                    assert!(travel > Fx::ratio(1, 10));
                }
            }
            last = leg;
        }
    }
}

#[test]
fn a_sprawling_flop_loads_the_back_legs_before_the_belly_falls() {
    for kind in [7, 47] {
        let (index, m) = world::moves_of(kind)
            .0
            .into_iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::BellyFlop).map(|s| (i, s)))
            .unwrap();
        let mut low = Fx::ZERO;
        let mut previous = None;
        for f in 0..=m.startup {
            let l = striking(kind, index, f, m.reach);
            assert_eq!(contact::strikers(&l).is_some(), f == m.startup);
            let mut parts = [BLANK; MAX_PARTS];
            let n = world::boxes(&l, f, V3::ZERO, &mut parts);
            let at = |name: &str| parts[..n].iter().find(|b| b.name == name).unwrap().centre;
            let chest = at("shoulders");
            let left = at("fore.l.foot");
            let right = at("fore.r.foot");
            if f == m.startup / 5 {
                low = chest.y;
            }
            if (m.startup / 2..=m.startup * 3 / 4).contains(&f) {
                assert!(chest.y > low.add(Fx::ONE));
                assert!(left.y.min(right.y) > Fx::ONE);
            }
            for foot in [
                "midhind.l.foot",
                "midhind.r.foot",
                "hind.l.foot",
                "hind.r.foot",
            ] {
                assert!(at(foot).y.abs() < Fx::ratio(1, 10), "lost support at {f}");
            }
            if let Some((shoulder, toe)) = previous {
                assert!(chest.sub(shoulder).len() < Fx::ratio(1, 5));
                assert!(left.sub(toe).len() < Fx::ratio(1, 5));
            }
            previous = Some((chest, left));
        }
    }
}

#[test]
fn the_rear_slam_lands_between_two_falling_feet() {
    let (index, m) = world::moves_of(FIRST_HUNT)
        .0
        .into_iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::RearSlam).map(|s| (i, s)))
        .unwrap();
    let sample = |f| striking(FIRST_HUNT, index, f, m.reach);
    let floor = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD).terrain();
    let feet = |frame| {
        let mut parts = [BLANK; MAX_PARTS];
        let n = world::boxes(&sample(frame), frame, V3::ZERO, &mut parts);
        ["fore.l.foot", "fore.r.foot"]
            .map(|name| parts[..n].iter().find(|p| p.name == name).unwrap().centre)
    };
    let landing = m.startup + m.active - 1;
    assert!(landing > m.startup);
    for frame in 0..=landing {
        let l = sample(frame);
        let hit = world::blow_out(&l, frame, V3::ZERO, &floor);
        let active = contact::strikers(&l);
        if frame < m.startup {
            assert!(active.is_none() && hit.count == 0);
        } else if frame < landing {
            assert_eq!(active.unwrap(), ["fore.l.foot", "fore.r.foot", "", ""]);
            for (prev, now) in feet(frame - 1).into_iter().zip(feet(frame)) {
                assert!(
                    prev.y.sub(now.y) > Fx::ratio(1, 20),
                    "resting strike at {frame}"
                );
            }
        } else {
            assert!(active.is_none());
            assert_eq!(hit.count, 1);
            let wave = hit.spheres[0];
            assert_eq!(wave.height, strike::SHOCK_HEIGHT);
            let [left, right] = feet(frame);
            let centre = left.add(right).scale(Fx::ratio(1, 2));
            assert!(wave.at.sub(centre).flat_len() < Fx::ratio(1, 100));
        }
    }
}

/// **The overlay draws what the hit test uses** (CLAUDE.md, the overlay rule):
/// for each heavy move of the first quarry, told on the floor as a disc
/// (`world::blow_area`, violet then red), a fighter standing outside the disc
/// is struck by none of the move's live frames, and one standing inside it is
/// struck by some. The ground is sampled round the animal on a grid.
#[test]
fn the_floor_disc_of_each_heavy_move_is_the_ground_its_blow_can_reach() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let floor = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD).terrain();
    for kind in [
        MoveKind::Stomp,
        MoveKind::RearSlam,
        MoveKind::TailSweep,
        MoveKind::BackKick,
    ] {
        let (index, m) = moves[..n]
            .iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == kind).map(|s| (i, s)))
            .unwrap();
        // The disc as it is told from the first frame of the windup.
        let early = striking(FIRST_HUNT, index, 1, m.reach);
        let (centre, radius) = world::blow_area(&early, 1, V3::ZERO, &floor)
            .unwrap_or_else(|| panic!("{kind:?} tells no ground"));
        let (mut struck_inside, mut struck_outside, mut inside_cells) = (0, 0, 0);
        for gx in -40..=40 {
            for gz in -40..=40 {
                let feet = V3::new(Fx::ratio(gx, 4), Fx::ZERO, Fx::ratio(gz, 4));
                let inside = V3::new(feet.x.sub(centre.x), Fx::ZERO, feet.z.sub(centre.z))
                    .flat_len()
                    <= radius;
                inside_cells += inside as i32;
                let t = target(feet);
                let struck = (m.startup..m.startup + m.active).any(|f| {
                    let l = striking(FIRST_HUNT, index, f, m.reach);
                    let hit = world::blow_out(&l, f, V3::ZERO, &floor);
                    hit.spheres[..hit.count]
                        .iter()
                        .any(|s| world::reaches(s, t.feet, t.height, t.radius))
                });
                match (inside, struck) {
                    (true, true) => struck_inside += 1,
                    (false, true) => struck_outside += 1,
                    _ => {}
                }
            }
        }
        println!(
            "{kind:?}: disc radius {:.2} m at {:.2},{:.2}; {struck_inside} of {inside_cells} cells inside are struck",
            radius.raw() as f32 / 65536.0,
            centre.x.raw() as f32 / 65536.0,
            centre.z.raw() as f32 / 65536.0
        );
        assert_eq!(
            struck_outside, 0,
            "{kind:?}: {struck_outside} places outside its disc are struck"
        );
        assert!(
            struck_inside > 0,
            "{kind:?}: nobody inside its disc is struck"
        );
    }
}

/// The tail's sweep is told as the wedge it is: nobody outside the wedge is
/// struck by any live frame, and somebody inside is (`world::blow_wedge`).
#[test]
fn the_tail_sweeps_a_wedge_and_the_wedge_is_the_ground_it_reaches() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let floor = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD).terrain();
    let (index, m) = moves[..n]
        .iter()
        .enumerate()
        .find_map(|(i, m)| m.filter(|s| s.kind == MoveKind::TailSweep).map(|s| (i, s)))
        .unwrap();
    let early = striking(FIRST_HUNT, index, 1, m.reach);
    let (pivot, reach, start, span, inner) =
        world::blow_wedge(&early, 1, V3::ZERO, &floor).expect("a wedge");
    let rear = early.facing().add(Fx::from_raw(Fx::ONE.raw() >> 1));
    let (mut inside_struck, mut outside_struck, mut cells) = (0, 0, 0);
    for gx in -40..=40 {
        for gz in -40..=40 {
            let feet = V3::new(Fx::ratio(gx, 4), Fx::ZERO, Fx::ratio(gz, 4));
            let d = V3::new(feet.x.sub(pivot.x), Fx::ZERO, feet.z.sub(pivot.z));
            let turn = sim::math::wrap_turns(sim::math::atan2_turns(d.z, d.x).sub(start));
            let inside = d.flat_len() <= inner || d.flat_len() <= reach && turn <= span;
            let _ = rear;
            cells += inside as i32;
            let t = target(feet);
            let struck = (m.startup..m.startup + m.active).any(|f| {
                let l = striking(FIRST_HUNT, index, f, m.reach);
                let hit = world::blow_out(&l, f, V3::ZERO, &floor);
                hit.spheres[..hit.count]
                    .iter()
                    .any(|s| world::reaches(s, t.feet, t.height, t.radius))
            });
            match (inside, struck) {
                (true, true) => inside_struck += 1,
                (false, true) => outside_struck += 1,
                _ => {}
            }
        }
    }
    println!(
        "tail wedge: {:.2} m out, span {:.3} turns; {inside_struck} of {cells} cells inside are struck",
        reach.raw() as f32 / 65536.0,
        span.raw() as f32 / 65536.0
    );
    assert_eq!(
        outside_struck, 0,
        "{outside_struck} places outside the wedge are struck"
    );
    assert!(inside_struck > 0);
}

/// **One rule for every floor mark** (the fights lead, 2027-01-02, the
/// coordinator's ask): a mark is violet through the windup and red from the
/// move's first live frame to its last, and red is exactly when the blow is
/// out: the same for the charge's lane, the discs and the tail's wedge. Red
/// means *the blow is live: anywhere in the mark you can be struck at any
/// frame of it* -- the tail's fan goes red at frame 1769 and the blow reaches
/// a fighter who stands at its end at 1781; a dodge begun inside it, or the
/// step out, is what answers. It never shows before the live frames, and it
/// is gone when they are.
#[test]
fn every_floor_mark_is_violet_until_the_blow_is_out_and_red_exactly_while_it_is() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    let floor = World::versus_in([Class::Champion], sim::arena::ArenaId::YARD).terrain();
    let mut seen = 0;
    for kind in [
        MoveKind::Charge,
        MoveKind::Stomp,
        MoveKind::RearSlam,
        MoveKind::TailSweep,
        MoveKind::BackKick,
    ] {
        let (index, m) = moves[..n]
            .iter()
            .enumerate()
            .find_map(|(i, m)| m.filter(|s| s.kind == kind).map(|s| (i, s)))
            .unwrap();
        let out = m.startup..m.startup + m.active;
        for f in 1..m.startup + m.active + 4 {
            let l = striking(FIRST_HUNT, index, f, m.reach);
            let struck = world::blow_out(&l, f, V3::ZERO, &floor).count > 0;
            assert!(
                out.contains(&f) || !struck,
                "{kind:?}: a blow is out at frame {f}, outside its live frames"
            );
            if let Some(cue) = world::stone_cue(&l, f, V3::ZERO, &floor) {
                seen += 1;
                assert_eq!(
                    cue.live,
                    out.contains(&f),
                    "{kind:?}: at frame {f} of startup {} active {} the mark is {} but the blow is {}",
                    m.startup,
                    m.active,
                    if cue.live { "red" } else { "violet" },
                    if out.contains(&f) { "out" } else { "not out" }
                );
            }
        }
    }
    assert!(seen > 0, "no mark was told at all");
}

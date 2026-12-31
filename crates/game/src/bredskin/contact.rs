//! Use actual weights and vertices at fighting distance. This check catches a
//! skin with the right number of joints attached to the wrong geometry.
//! Run with --nocapture to inspect when each weapon first reaches the body.
use super::{BLANK, BredFile, decode};
use sim::breed::{
    homes::{FIRST_HUNT, HARROW_HUNT_MARK},
    world,
};
use sim::{Class, Fx, Input, V3, World};
use view::{arms, bred::Frame, math, skeleton};

fn v(p: V3) -> [f32; 3] {
    [
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    ]
}

fn quarry(metres: i32) -> (World, usize) {
    let mut w = World::versus_in([Class::Champion; 2], sim::arena::ArenaId::YARD).seated(1);
    w.players[0].kit = sim::salvage::Carry::GRADUATED;
    assert!(w.begin_harrow_hunt());
    // A raw Yard starts a lesson and restores health each frame.
    // Starting a real save puts away those targets.
    let mut w = sim::replay::Camp::arrival(&w, &[]).unwrap().world();
    assert!(w.standing_course().is_none());
    let (x, z) = HARROW_HUNT_MARK;
    let at = V3::new(Fx::from_int(x + metres), Fx::ZERO, Fx::from_int(z)).sub(w.map_origin());
    let t = w.terrain();
    let y = t.floor_below(t.over_the_lower(at.x, at.z));
    w.players[0].pos = V3::new(at.x, y, at.z);
    for _ in 0..3 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("quarry awake");
    (w, slot)
}

/// Distance to the nearest skin vertex bounds distance to the actual triangle
/// surface from above. Include the four weights, as the shader does.
fn distance(file: &BredFile, w: &World, slot: usize, from: [f32; 3], to: [f32; 3]) -> f32 {
    let mut boxes = [BLANK; sim::beast::MAX_PARTS];
    let n = world::boxes(
        &w.bred.live[slot],
        w.frame as i32,
        w.map_origin(),
        &mut boxes,
    );
    assert_eq!(n, file.rest.len());
    let line = math::sub(to, from);
    let sq = math::dot(line, line).max(1e-8);
    let mut best = f32::INFINITY;
    skin(file, &boxes[..n], |_, point| {
        let rel = math::sub(point, from);
        let t = (math::dot(line, rel) / sq).clamp(0., 1.);
        let d = math::sub(rel, line.map(|x| x * t));
        best = best.min(math::dot(d, d));
    });
    best.sqrt()
}

fn skin(file: &BredFile, boxes: &[world::PartBox], mut visit: impl FnMut(usize, [f32; 3])) {
    let mut boxes = boxes.to_vec();
    view::bred::align_legs(&mut boxes, &file.rest);
    let joints: Vec<_> = boxes
        .iter()
        .zip(&file.rest)
        .map(|(b, r)| Frame::of(b).unwrap_or(*r).joint(r))
        .collect();
    let g = &file.grids[0];
    for (i, &p) in g.at.iter().enumerate() {
        let mut point = [0.; 3];
        for k in 0..4 {
            let joint = g.joints[i][k] as usize;
            let weight = g.weights[i][k];
            if weight > 0.0 {
                let moved = view::bred::carried(&joints[joint], &file.rest[joint], p);
                for d in 0..3 {
                    point[d] += moved[d] * weight;
                }
            }
        }
        visit(i, point);
    }
}

fn drawn_weapon(p: &sim::state::Player) -> arms::Weapon {
    let sim::state::Action::Active { kind, left } = p.action else {
        panic!("damage outside swing")
    };
    let (startup, active, _) = sim::moves::frames(p.class, kind);
    let frame = startup + active.saturating_sub(left);
    let clip = view::play::move_clip(p.class, kind);
    let skel = skeleton::skeleton_for(p.class);
    let skin = skeleton::solve(&skel, &clip.at(u32::from(frame)));
    let [x, _, z] = v(p.facing);
    let hand = |side| {
        view::into_world(
            skin.origin[view::hand_joint(side).index()],
            v(p.pos),
            [x, z],
        )
    };
    // The torso only places idle drops. The weapon must have formed already.
    let torso = arms::Torso {
        chest: v(p.pos),
        hips: v(p.pos),
        shoulder: hand(false),
        elbow: hand(false),
        chest_turn: view::body_turn([x, z]),
        hips_turn: view::body_turn([x, z]),
    };
    let drawn = arms::champion_arms(p, hand(true), hand(false), &torso).expect("armed");
    assert!(drawn.whole());
    drawn.weapons[drawn.held as usize]
}

#[test]
fn first_hunt_swing_contacts_reach_the_grown_skin() {
    let file = decode(include_bytes!("../../assets/bred/65.bred")).unwrap();
    for button in [Input::LEFT, Input::MIDDLE, Input::RIGHT] {
        let (mut w, slot) = quarry(-3);
        let mut landed = false;
        for frame in 0..90 {
            let prev = w.bred.live[slot].health;
            w.bred.live[slot].stun = 100;
            let input = Input::new(if frame == 0 { button } else { 0 }).player_controls();
            w.advance([input, Input::default()]);
            let p = &w.players[0];
            let hurt = w.bred.live[slot].health < prev;
            let Some(swing) = sim::state::hitbox(p) else {
                assert!(!hurt, "damage outside active window at frame {frame}");
                continue;
            };
            let weapon = drawn_weapon(p);
            let gap = distance(&file, &w, slot, weapon.butt, weapon.tip);
            let thickness = swing.radius.to_f32_for_render();
            let missed = distance(&file, &w, slot, v(swing.from), v(swing.to));
            println!(
                "f{frame} {button} swing {missed:.3}, steel {gap:.3}, radius {thickness:.3}, damage {hurt}"
            );
            if !hurt {
                assert!(
                    gap + 0.12 >= thickness,
                    "blade through skin without contact"
                );
                continue;
            }
            // Allow the skin's rounding and a sampling interval. The glowing
            // edge occupies the move's own radius.
            assert!(
                gap <= thickness + 0.12,
                "hit with empty space between blade and body"
            );
            landed = true;
            break;
        }
        assert!(landed, "weapon {button} never met the animal");
    }
}

#[test]
fn first_charge_contacts_reach_the_grown_skin() {
    let file = decode(include_bytes!("../../assets/bred/65.bred")).unwrap();
    let (mut w, slot) = quarry(10);
    for frame in 0..450 {
        let hp = w.players[0].health;
        w.advance([Input::default(); 2]);
        let p = &w.players[0];
        let l = &w.bred.live[slot];
        let charge = l.act == 3
            && world::moves_of(FIRST_HUNT).0[l.index as usize].is_some_and(|m| {
                m.kind == sim::breed::build::MoveKind::Charge
                    && sim::breed::strike::beat(&m, i32::from(l.act_a))
                        == sim::breed::strike::Beat::Strike
            });
        if !charge {
            assert_eq!(p.health, hp, "damage outside charge");
            continue;
        }
        let radius = sim::tuning::body_radius();
        let at = |y: Fx| v(p.pos.add(V3::new(Fx::ZERO, y, Fx::ZERO)));
        let gap = distance(&file, &w, slot, at(radius), at(p.hurt_height().sub(radius)));
        let hurt = p.health < hp;
        println!("f{frame} body to nearest grown vertex {gap:.3} m, damage {hurt}");
        if !hurt {
            assert!(
                gap + 0.12 >= radius.to_f32_for_render(),
                "animal through hunter without contact"
            );
            continue;
        }
        assert!(gap <= radius.to_f32_for_render() + 0.12);
        return;
    }
    panic!("no contact");
}

#[test]
fn active_head_feet_and_tail_carry_the_skin_through_their_whole_arc() {
    let quarry = decode(include_bytes!("../../assets/bred/65.bred")).unwrap();
    let stalker = decode(include_bytes!("../../assets/bred/17.bred")).unwrap();
    assert_eq!(arcs(&quarry, FIRST_HUNT), 3);
    assert_eq!(arcs(&stalker, 17), 3);
}

fn arcs(file: &BredFile, kind: usize) -> usize {
    use sim::breed::{build::MoveKind, strike, world::contact};
    let (kit, n) = world::moves_of(kind);
    let mut families = 0;
    for (index, m) in kit[..n].iter().enumerate() {
        let Some(m) = m else { continue };
        let prefix = match m.kind {
            MoveKind::Bite => "head",
            MoveKind::BackKick => "hind",
            MoveKind::TailSweep | MoveKind::TailTrip => "tail",
            MoveKind::Pounce => "fore",
            _ => continue,
        };
        families += 1;
        let sample = |frame| world::Live {
            kind: kind as u8,
            health: 100,
            act: 3,
            index: index as u8,
            act_a: frame as i16,
            dist: m.reach.raw(),
            ..world::Live::EMPTY
        };
        for frame in m.startup..m.startup + m.active {
            let l = sample(frame);
            let active = contact::strikers(&l).unwrap();
            let mut boxes = [BLANK; sim::beast::MAX_PARTS];
            let n = world::boxes(&l, frame, V3::ZERO, &mut boxes);
            // Probe a visible point at the far end of the leading anatomy,
            // including changes of direction and the very last live frame.
            let g = &file.grids[0];
            let root = v(world::stands(&l));
            let mut edge = None;
            let mut far = 0.;
            skin(file, &boxes[..n], |i, point| {
                let d = math::sub(point, root);
                let sq = math::dot(d, d);
                if sq > far
                    && (0..4).any(|k| {
                        let name = boxes[g.joints[i][k] as usize].name;
                        g.weights[i][k] > 0.5
                            && name.starts_with(prefix)
                            && (prefix != "hind" || name.ends_with(".foot"))
                            && strike::struck_by(name, &active)
                    })
                {
                    far = sq;
                    edge = Some(point);
                }
            });
            let [x, y, z] = edge.unwrap_or_else(|| panic!("missing {prefix} skin {active:?}"));
            let q = |x: f32| Fx::from_raw((x * 65536.).round() as i32);
            let point = V3::new(q(x), q(y), q(z));
            let radius = sim::tuning::body_radius();
            let t = contact::Target {
                feet: point.sub(V3::new(Fx::ZERO, radius, Fx::ZERO)),
                radius,
                untouchable: false,
                height: sim::tuning::body_height(),
            };
            let hit = contact::limb(&l, frame, V3::ZERO, &active, t, (&sample(frame - 1), t));
            println!("f{frame} {prefix} far skin {x:.2} {y:.2} {z:.2} reaches {hit:?}");
            assert!(hit.is_some(), "missed {prefix} at f{frame}");
        }
    }
    families
}

/// Look for hits on empty corners from all around, not only on the centre
/// line. Walk a hunter-sized probe inwards in 5 cm steps until the first
/// touch, then measure to the closest actual vertex in that same pose.
#[test]
fn circling_the_quarry_does_not_find_a_square_collar() {
    use sim::breed::{strike, world::Live};
    let file = decode(include_bytes!("../../assets/bred/65.bred")).unwrap();
    let (mut tested, mut wide) = (0, 0);
    let radius = sim::tuning::body_radius();
    for (index, m) in world::moves_of(FIRST_HUNT).0.into_iter().enumerate() {
        let Some(m) = m.filter(|m| m.damage > 0) else {
            continue;
        };
        for frame in [
            m.startup - 1,
            m.startup + m.active - 1,
            m.startup + m.active + 12,
        ] {
            let l = Live {
                kind: FIRST_HUNT as u8,
                health: 100,
                act: 3,
                index: index as u8,
                act_a: frame as i16,
                dist: m.reach.raw(),
                ..Live::EMPTY
            };
            let mut b = [BLANK; sim::beast::MAX_PARTS];
            let n = world::boxes(&l, frame, V3::ZERO, &mut b);
            let mut vertices = Vec::with_capacity(file.grids[0].at.len());
            skin(&file, &b[..n], |_, p| vertices.push(p));
            let root = world::stands(&l);
            let mut worst = 0_f32;
            let mut culprit = "";
            for az in 0..16 {
                let dir = V3::from_turns(Fx::ratio(az, 16));
                let touch = (0..120).rev().find_map(|t| {
                    let p = root.add(dir.scale(Fx::ratio(t, 20)));
                    let at = |y| p.add(V3::new(Fx::ZERO, y, Fx::ZERO));
                    let a = at(radius);
                    let z = at(sim::tuning::body_height().sub(radius));
                    b[..n]
                        .iter()
                        .find(|p| !strike::decoration(p.name) && p.touches(a, z, radius))
                        .map(|part| (v(a), v(z), part.name))
                });
                let Some((a, z, name)) = touch else { continue };
                let mut sq = f32::INFINITY;
                for p in &vertices {
                    let dy = p[1] - p[1].clamp(a[1], z[1]);
                    sq = sq.min((p[0] - a[0]).powi(2) + (p[2] - a[2]).powi(2) + dy * dy);
                }
                let extra = sq.sqrt() - radius.to_f32_for_render();
                if extra > worst {
                    worst = extra;
                    culprit = name;
                }
                tested += 1;
                if extra > 0.12 {
                    wide += 1;
                }
            }
            println!("{:?} f{frame} widest gap {worst:.3} at {culprit}", m.kind);
            assert!(worst < 0.25, "{:?} f{frame} {culprit} gap {worst}", m.kind);
        }
    }
    // Vertex samples are an upper bound. Never tolerate the previous
    // half-metre gaps or routinely miss the 12 cm sampling allowance.
    assert!(
        tested >= 300 && wide * 10 < tested,
        "{wide} of {tested} wide"
    );
}

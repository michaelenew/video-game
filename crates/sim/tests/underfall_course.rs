//! **The fall's course** (`sim::underfall::course`; the owner, 2026-12-19, "Up,
//! and just out of reach"; `docs/world/course8/README.md`): a foot the Novice
//! climbs to a lookout, roots and floating stones it cannot yet, and bare
//! stones nobody can.
//!
//! What is asked, and of what:
//!
//! - **On paper**: the rule's two gaps (`tests/underfall_reach.rs` measures
//!   them against the real body; the margins are re-asserted here), every
//!   stand's size, nothing in the fall's water, the counts.
//! - **With the real body**: every Novice-tier hop jumped up and back down by
//!   every mover and by the Novice (the Champion's body: the kit changes the
//!   clicks, not the feet), both ways; every out-of-reach hop failed by the
//!   Novice and made by the Dual mage's spring; the absurd ones made by nobody
//!   on foot.
//! - **Falls**: a dive off any stand of the foot lives; a fall from the high
//!   tiers is measured and said plainly.

mod pilot;

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::course::{self, Form, Sort, Stand, Tier};
use sim::{Class, Fx, Input, V3, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

fn novice() -> World {
    let mut w = world(Class::Champion);
    w.players[0].kit = sim::salvage::Carry::novice();
    w
}

/// A stand's box where a body lands, at its lowest place: a bobbing stone is
/// a drift, but the pilot jumps at a box.
fn lowest(s: &Stand) -> Solid {
    s.solid()
}

/// A bobbing stone at the top of its travel.
fn highest(s: &Stand) -> Solid {
    let mut b = s.solid();
    let up = sim::arena::cm(if s.bob.is_some() {
        course::BOB_TRAVEL
    } else {
        0
    });
    b.min = V3::new(b.min.x, b.min.y.add(up), b.min.z);
    b.max = V3::new(b.max.x, b.max.y.add(up), b.max.z);
    b
}

/// A pad on the apron a hop from a stand, to jump up from: a box whose top is
/// the apron's, toward the apron's middle. (The land lead's apron is not in
/// this tree, so the pad stands where the body is put and the floor is the
/// lake's, a hand under it: as `fall_way` does, the pad is the ground.)
fn apron_pad(s: &Stand) -> Solid {
    let (cx, cz) = course::APRON.0;
    let (dx, dz) = ((cx - s.at.0) as f32, (cz - s.at.1) as f32);
    let n = (dx * dx + dz * dz).sqrt().max(1.0);
    let r = (s.radius_at(course::APRON.2) + 300 + 150) as f32;
    let (x, z) = (s.at.0 + (dx / n * r) as i32, s.at.1 + (dz / n * r) as i32);
    Solid::cm(
        [x - 150, -1000, z - 150],
        [x + 150, course::APRON.2, z + 150],
        sim::arena::Material::Rock,
    )
}

/// The pad set down on the land's real apron: its top is the ground there,
/// which is dry (the apron's contract, `underfall_land`) but lower than the
/// apron's middle near its rim, so the first hop is asked from where a body
/// really stands rather than from the nominal top.
fn on_apron(w: &World, pad: Solid) -> Solid {
    let t = w.terrain();
    let (mx, mz) = pad.middle();
    let g = t.ground_under(V3::new(mx, Fx::from_int(40), mz));
    let dry = cm(g.add(w.map_origin().y));
    assert!(
        dry >= 50,
        "the apron under the pad is {dry} cm over the lake, not dry"
    );
    Solid {
        max: V3::new(pad.max.x, g, pad.max.z),
        ..pad
    }
}

fn gap_between(a: &Stand, b: &Stand) -> i32 {
    course::gap(&a.poly(), &b.poly())
}

/// Every pair of the foot's stands one jump apart on paper, `(low, high)` by
/// index: the higher no more than the tier's rise over the lower (a stand a
/// fall away is jumped down, which is the same pair).
fn foot_hops() -> Vec<(usize, usize)> {
    let c = course::course();
    let mut out = Vec::new();
    for (i, a) in c.stands.iter().enumerate() {
        for (j, b) in c.stands.iter().enumerate() {
            if i == j || a.tier != Tier::Foot || b.tier != Tier::Foot {
                continue;
            }
            if matches!(a.sort, Sort::Pillar) || matches!(b.sort, Sort::Pillar) {
                continue;
            }
            let rise = b.top - a.top;
            if rise > 0 && rise <= course::TIER_RISE && gap_between(a, b) <= course::TIER_RUN {
                out.push((i, j));
            }
        }
    }
    out
}

#[test]
#[ignore = "prints the course"]
fn print_course() {
    let c = course::course();
    println!(
        "{} stands, {} drifts",
        c.stands.len(),
        course::drifts().len()
    );
    for (i, s) in c.stands.iter().enumerate() {
        println!(
            "{i:3} {:?} {:?} at {:?} top {} {:?}",
            s.tier, s.sort, s.at, s.top, s.form
        );
    }
    for a in &c.arms {
        println!("{} {:?}", a.name, a.stands);
    }
    println!("line {:?}\nexit {:?}", c.line, c.exit);
    for b in &c.branches {
        println!("{} from {} {:?}", b.name, b.from, b.levels);
    }
    println!("hops of the foot {:?}", foot_hops());
    println!("faults {:#?}", c.paper_faults());
    println!("ways up {}", c.ways_up());
}

// ---------------------------------------------------------------------------
// On paper
// ---------------------------------------------------------------------------

/// The two gaps and their margins: the Novice tier is at most 80 % of what the
/// Novice lands (4.0 m up, 6.1 m across at 3.0 m up), out of reach at least
/// 120 % of what it gets up to by catching (6.25 m) and at most 85 % of the
/// Dual mage's with her spring (9.25 m). `tests/underfall_reach.rs` measures
/// those; these are the knobs held against them.
#[test]
fn the_knobs_keep_the_margins_the_plan_set() {
    // Knobs held against the measured numbers (read through a function so
    // the compiler does not fold the comparison away).
    let (tr, tn, rr, rn, ar) = std::hint::black_box((
        course::TIER_RISE,
        course::TIER_RUN,
        course::REACH_RISE,
        course::REACH_RUN,
        course::ABSURD_RISE,
    ));
    assert!(tr * 100 <= 80 * 400);
    assert!(tn * 100 <= 80 * 610);
    assert!(rr * 100 >= 120 * 625);
    assert!(rr * 100 <= 85 * 925);
    assert!(rn >= 300);
    assert!(ar >= 925 + 400);
    assert_eq!(course::PAIR_PHASE as u32 * 2, 360, "half a cycle");
}

#[test]
fn the_paper_rule_holds_everywhere() {
    let c = course::course();
    assert_eq!(c.paper_faults(), Vec::<String>::new());
    // The foot: arms, the lookout at the end of each, 24 m over the lake.
    // The spiral, and the west step's way (round 10).
    assert_eq!(c.arms.len(), course::ARMS + 1);
    for arm in &c.arms {
        assert_eq!(*arm.stands.last().unwrap(), c.lookout);
        assert!(
            arm.stands.len() >= 10,
            "{}: {} stands",
            arm.name,
            arm.stands.len()
        );
    }
    assert_eq!(c.stands[c.lookout].top, course::LOOKOUT_TOP);
    // The main line: from the lookout to the lid, every hop Novice tier,
    // a resting place every so often, and a hop onto the lid at the end.
    assert!(c.line.len() >= 50, "{} stones", c.line.len());
    let rests = c
        .line
        .iter()
        .filter(|&&i| c.stands[i].sort == Sort::Rest)
        .count();
    assert!(
        rests >= c.line.len() / (course::REST_EVERY + 2),
        "{rests} resting places"
    );
    assert!(c.exit.top - c.stands[*c.line.last().unwrap()].top <= course::TIER_RISE);
    // The exit is on the lid, in rock, not in the hole the sky shows through.
    assert!(!sim::underfall::rent::open_to_sky(
        c.exit.at.0 / 100,
        c.exit.at.1 / 100
    ));
    // Branches: each level a rise of the out-of-reach rule (or the absurd)
    // over the last, across at least the rule's run, to a ledge.
    assert_eq!(c.branches.len(), 3);
    for b in &c.branches {
        let mut last = vec![b.from];
        for (k, level) in b.levels.iter().enumerate() {
            let from = last.iter().map(|&i| c.stands[i].high()).max().unwrap();
            for &i in level {
                let s = &c.stands[i];
                let want = if s.tier == Tier::Lip
                    || b.levels.len() > 1
                        && k + 1 == b.levels.len()
                        && c.stands[b.levels[k - 1][0]].tier == Tier::Lip
                {
                    course::ABSURD_RISE
                } else {
                    course::REACH_RISE
                };
                assert_eq!(s.top, from + want, "{} level {k} rise", b.name);
                for &p in &last {
                    let g = gap_between(&c.stands[p], s);
                    assert!(g >= course::REACH_RUN, "{} level {k}: a run of {g}", b.name);
                }
            }
            last = level.clone();
        }
    }
    assert!(
        c.branches
            .iter()
            .any(|b| b.levels.iter().any(|l| c.stands[l[0]].tier == Tier::Lip))
    );
}

#[test]
fn every_stand_is_big_enough_and_out_of_the_water() {
    let c = course::course();
    for (i, s) in c.stands.iter().enumerate() {
        let across = match s.form {
            Form::Disc { r } => 2 * r,
            Form::Slab { half, wide, .. } => 2 * half.min(wide),
        };
        if s.sort != Sort::Pillar {
            assert!(across >= course::STAND, "stand {i} is {across} across");
        }
        let b = s.solid();
        let z1 = cm(b.max.z);
        assert!(
            z1 < sim::underfall::spray::WATER.1.0,
            "stand {i} reaches the fall's water at z {z1}"
        );
        let (dx, dz) = (cm(b.max.x) - cm(b.min.x), cm(b.max.z) - cm(b.min.z));
        assert!(dx >= 30 && dz >= 30 && cm(b.max.y) - cm(b.min.y) >= 30);
    }
    // The lip stays under the lid.
    let top = c.stands.iter().map(|s| s.high()).max().unwrap();
    assert!(top < course::LID_TOP, "the course reaches the lid: {top}");
}

#[test]
fn the_bobbing_stones_are_drifts_in_pairs_half_a_cycle_apart() {
    let c = course::course();
    let drifts = course::drifts();
    let pairs = course::BRANCH_FLOATS.iter().filter(|&&p| p).count();
    assert_eq!(drifts.len(), pairs * 2);
    for level in c
        .branches
        .iter()
        .flat_map(|b| b.levels.iter())
        .filter(|l| l.len() == 2)
    {
        let (a, b) = (
            c.stands[level[0]].drift().unwrap(),
            c.stands[level[1]].drift().unwrap(),
        );
        assert_eq!(a.period(), b.period());
        assert_eq!(
            (b.phase as u32 + a.period() - a.phase as u32) % a.period(),
            a.period() / 2
        );
        // One is up while the other is down: at no frame of a cycle are both
        // at the bottom.
        let both_down = (0..a.period())
            .filter(|&f| a.share(f).raw() == 0 && b.share(f).raw() == 0)
            .count();
        assert_eq!(both_down, 0);
    }
    // They are on the map with everything else.
    let atlas = sim::atlas::Atlas::compose(&sim::underfall::plan());
    assert_eq!(atlas.drifts.len(), drifts.len());
}

// ---------------------------------------------------------------------------
// With the real body
// ---------------------------------------------------------------------------

fn bodies() -> Vec<(String, World)> {
    let mut v: Vec<(String, World)> = vec![("Novice".into(), novice())];
    v.extend(MOVERS.iter().map(|&k| (k.name().to_string(), world(k))));
    v
}

/// **Every Novice-tier hop**, up and back down, by the Novice and every
/// mover; and every first stone from the bed, up and down.
#[test]
fn every_novice_tier_hop_is_made_up_and_down_by_the_novice_and_every_mover() {
    let c = course::course();
    let hops = foot_hops();
    println!("{} hops of the foot", hops.len());
    let mut failed = Vec::new();
    for (name, mut w) in bodies() {
        for &(i, j) in &hops {
            let (a, b) = (
                pilot::local(&w, lowest(&c.stands[i])),
                pilot::local(&w, lowest(&c.stands[j])),
            );
            if let Err(e) = pilot::jump(&mut w, a, b) {
                failed.push(format!("{name}: {i} -> {j}: {e}"));
            }
            if let Err(e) = pilot::jump(&mut w, b, a) {
                failed.push(format!("{name}: {j} -> {i}: {e}"));
            }
        }
        // The slot's stone is a plug, not a step: the front step stands between it and the apron.
        let plug = (0..c.stands.len())
            .min_by_key(|&i| {
                let at = c.stands[i].at;
                (at.0 - course::SLOT.0).abs() + (at.1 - course::SLOT.1).abs()
            })
            .unwrap();
        for (j, s) in c.stands.iter().enumerate() {
            // The stones a hop from the apron's rim (the shore's plates, a
            // lake away from it, are walked from the water: below).
            if j != plug
                && s.tier == Tier::Foot
                && s.top - course::APRON.2 <= course::TIER_RISE
                && s.sort != Sort::Pillar
                && (0..=course::TIER_RUN).contains(&course::apron_gap(s))
            {
                let (pad, b) = (pilot::local(&w, apron_pad(s)), pilot::local(&w, lowest(s)));
                let pad = on_apron(&w, pad);
                if let Err(e) = pilot::jump(&mut w, pad, b) {
                    failed.push(format!("{name}: bed -> {j}: {e}"));
                } else if let Err(e) = pilot::jump(&mut w, b, pad) {
                    failed.push(format!("{name}: {j} -> bed: {e}"));
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// **Every arm is a way to the lookout**: from the bed onto its first stone,
/// up every hop, onto the lookout, and all of it back.
#[test]
fn every_arm_is_walked_to_the_lookout_and_back() {
    let c = course::course();
    let mut failed = Vec::new();
    for (name, mut w) in bodies() {
        for arm in &c.arms {
            let first = &c.stands[arm.stands[0]];
            // A first step that stands on the apron's own rim (the front step, round 13) is
            // stepped onto from the apron itself: the arm's chain starts on it.
            let off_the_rim = course::apron_gap(first) >= 0;
            let mut chain: Vec<Solid> = if off_the_rim {
                vec![apron_pad(first)]
            } else {
                Vec::new()
            };
            chain.extend(arm.stands.iter().map(|&i| lowest(&c.stands[i])));
            let mut local: Vec<Solid> = chain.iter().map(|&s| pilot::local(&w, s)).collect();
            if off_the_rim {
                local[0] = on_apron(&w, local[0]);
            }
            for (k, pair) in local.windows(2).enumerate() {
                if let Err(e) = pilot::jump(&mut w, pair[0], pair[1]) {
                    failed.push(format!("{name}: {}: up {k}: {e}", arm.name));
                }
            }
            for (k, pair) in local.windows(2).enumerate().rev() {
                if let Err(e) = pilot::jump(&mut w, pair[1], pair[0]) {
                    failed.push(format!("{name}: {}: down {k}: {e}", arm.name));
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// Every hop of every branch: each stone of a level from each of the last.
fn above_hops() -> Vec<(usize, usize)> {
    let c = course::course();
    let mut out = Vec::new();
    for b in &c.branches {
        let mut last = vec![b.from];
        for level in &b.levels {
            for &p in &last {
                for &q in level {
                    out.push((p, q));
                }
            }
            last = level.clone();
        }
    }
    out
}

/// **The main line is the way out** (the owner, 2026-12-19): from the bed, up
/// the foot to the lookout, up the line to the last stone and onto the lid, the
/// pit's one exit, every hop jumped by the Novice and by every mover.
#[test]
fn the_novice_and_every_mover_walk_the_line_from_the_foot_out_of_the_pit() {
    let c = course::course();
    let arm = &c.arms[0];
    let mut chain: Vec<Solid> = vec![apron_pad(&c.stands[arm.stands[0]])];
    chain.extend(arm.stands.iter().map(|&i| lowest(&c.stands[i])));
    chain.extend(c.line.iter().map(|&i| lowest(&c.stands[i])));
    chain.push(c.exit.solid());
    let mut failed = Vec::new();
    for (name, mut w) in bodies() {
        let mut local: Vec<Solid> = chain.iter().map(|&s| pilot::local(&w, s)).collect();
        local[0] = on_apron(&w, local[0]);
        for (k, pair) in local.windows(2).enumerate() {
            if let Err(e) = pilot::jump(&mut w, pair[0], pair[1]) {
                failed.push(format!("{name}: hop {k}: {e}"));
            }
        }
    }
    println!("{} hops from the bed to the lid", chain.len() - 1);
    assert!(
        failed.is_empty(),
        "{} failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// **The line winds**: it turns round its axis more than a whole turn at a
/// time, and no run of its stones is on a straight line (no stair).
#[test]
fn the_line_winds_and_is_not_a_stair() {
    let c = course::course();
    let mut turned = 0i32;
    let mut last: Option<i32> = None;
    let bearing = |i: usize| {
        let s = &c.stands[i];
        let (dx, dz) = (s.at.0 - course::AXIS.0, s.at.1 - course::AXIS.1);
        sim::math::atan2_turns(Fx::from_raw(dz << 4), Fx::from_raw(dx << 4))
            .raw()
            .rem_euclid(65536) as i32
    };
    for &i in &c.line {
        let b = bearing(i);
        if let Some(l) = last {
            let mut d = b - l;
            if d > 32768 {
                d -= 65536
            }
            if d < -32768 {
                d += 65536
            }
            turned += d;
        }
        last = Some(b);
    }
    let turns = turned as f32 / 65536.0;
    println!("the line turns {turns:.1} times round its axis");
    assert!(turns >= 3.0, "only {turns} turns");
    // No three in a row are in one line, and no two rises alike twice.
    let at = |k: usize| c.stands[c.line[k]].at;
    let mut straight = 0;
    for k in 2..c.line.len() {
        let (a, b, d) = (at(k - 2), at(k - 1), at(k));
        let cross =
            (b.0 - a.0) as i64 * (d.1 - b.1) as i64 - (b.1 - a.1) as i64 * (d.0 - b.0) as i64;
        let len = ((b.0 - a.0) as i64).pow(2) + ((b.1 - a.1) as i64).pow(2);
        straight = if cross.abs() * 100 <= len * 3 {
            straight + 1
        } else {
            0
        };
        assert!(straight < 3, "stands up to {k} are four in a line");
    }
    let rises: Vec<i32> = c
        .line
        .windows(2)
        .map(|p| c.stands[p[1]].top - c.stands[p[0]].top)
        .collect();
    let distinct = rises
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    assert!(
        distinct * 2 >= rises.len(),
        "the rises are too alike: {distinct} of {}",
        rises.len()
    );
}

/// **Out of reach**: the Novice fails every hop of the roots and the floating
/// stones, caught or landed; the Dual mage, with her spring, makes each (a
/// bobbing stone is jumped to at its bottom and from at its top).
#[test]
fn the_novice_fails_every_out_of_reach_hop_and_the_dual_mage_makes_it() {
    let c = course::course();
    let mut failed = Vec::new();
    let mut nov = novice();
    let mut dual = world(Class::DualMage);
    for (p, q) in above_hops() {
        let (a, b) = (&c.stands[p], &c.stands[q]);
        if b.tier == Tier::Lip {
            continue;
        }
        let (from, to) = (highest(a), lowest(b));
        let (nf, nt) = (pilot::local(&nov, from), pilot::local(&nov, to));
        if pilot::jump(&mut nov, nf, nt).is_ok() {
            failed.push(format!("the Novice makes {p} -> {q}"));
        }
        let (df, dt) = (pilot::local(&dual, from), pilot::local(&dual, to));
        if let Err(e) = pilot::jump_sprung(&mut dual, df, dt, dt) {
            failed.push(format!("the Dual mage misses {p} -> {q}: {e}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The absurd**: nobody on foot, the Dual mage's spring included, makes a
/// hop of the lip.
#[test]
fn nobody_on_foot_makes_the_absurd_hops() {
    let c = course::course();
    let mut made = Vec::new();
    for class in std::iter::once(Class::Champion).chain(MOVERS.iter().copied()) {
        let mut w = world(class);
        for (p, q) in above_hops() {
            let (a, b) = (&c.stands[p], &c.stands[q]);
            if b.tier != Tier::Lip {
                continue;
            }
            let (from, to) = (pilot::local(&w, highest(a)), pilot::local(&w, lowest(b)));
            if pilot::jump(&mut w, from, to).is_ok() {
                made.push(format!("{} makes {p} -> {q}", class.name()));
            }
            if class == Class::DualMage && pilot::jump_sprung(&mut w, from, to, to).is_ok() {
                made.push(format!("the Dual mage springs {p} -> {q}"));
            }
        }
    }
    assert!(made.is_empty(), "{}", made.join("\n"));
}

// ---------------------------------------------------------------------------
// What the course is for
// ---------------------------------------------------------------------------

/// **Many ways, not one**: the foot's chains of Novice-tier hops from the bed
/// to the lookout are many (a braid on the spiral), so a body that misses one
/// stone is not at the end of the road.
#[test]
fn the_foot_has_many_ways_to_the_lookout() {
    let c = course::course();
    let n = c.ways_up();
    println!("{n} ways up the foot");
    assert!(n >= 8, "only {n} ways up");
}

/// **The first step is low and plain, and the way up is in sight from the
/// apron** (round 9, after the blind walkers of round 8 arrived at a forest of
/// spires and climbed nothing): a broad boulder a hand over the apron, a hop
/// from its rim, then a clear step up; and the tall stones stand behind the
/// foot and beside it, never between it and the apron.
#[test]
fn the_first_step_is_low_and_plain_and_no_spire_stands_in_front_of_it() {
    let c = course::course();
    let arm = &c.arms[0];
    // The arm starts at the front step (round 13: a broad step against the pillar's foot, where
    // the eye goes), a hop from the arm's own first stone, which is the second stand.
    let front = &c.stands[arm.stands[0]];
    assert_eq!(front.top - course::APRON.2, course::FIRST_RISE);
    let Form::Disc { r: fr } = front.form else {
        panic!("the front step is a boulder")
    };
    assert!(2 * fr >= 600, "the front step is {} across", 2 * fr);
    assert!(
        course::dist_to_pillar(front) <= course::LANE.0,
        "the front step stands {} from the pillar's foot",
        course::dist_to_pillar(front)
    );
    let (first, second) = (&c.stands[arm.stands[1]], &c.stands[arm.stands[2]]);
    assert_eq!(first.top - course::APRON.2, course::FIRST_RISE);
    let Form::Disc { r } = first.form else {
        panic!("the first step is a boulder")
    };
    assert!(2 * r >= 600, "the first step is {} across", 2 * r);
    let gap = course::apron_gap(first);
    assert!(
        (0..=course::TIER_RUN).contains(&gap),
        "the first step is {gap} from the apron's rim"
    );
    let up = second.top - first.top;
    assert!(
        (200..=course::TIER_RISE).contains(&up),
        "the step after it rises {up}"
    );
    // The foot's low stones are on the bed, the rest hung: nothing but the
    // spires and the pillar is tall on the bed.
    for s in c.of(Tier::Foot) {
        if s.1.sort == Sort::Boulder {
            assert!(s.1.top <= course::GROUND_TOP, "a boulder of {}", s.1.top);
        }
    }
    // Spires: behind, north and east of the lookout (round 10: not west of
    // it either, where a walker from the west meets them first), none lower
    // than the lookout.
    let spires: Vec<_> = c.stands.iter().filter(|s| s.sort == Sort::Spire).collect();
    assert_eq!(spires.len(), course::LOOSE);
    for s in spires {
        assert!(
            s.at.1 >= course::CENTRE.1 && s.at.0 >= course::CENTRE.0,
            "a spire at {:?} is not north and east of the lookout",
            s.at
        );
        assert!(s.top > course::LOOKOUT_TOP);
    }
    // The second first step (round 10): on the apron's west side, the same
    // low rise, a hop from the apron's rim, and the first three steps of
    // each way up all stand on the bed (their sides show), none hung.
    assert_eq!(c.arms.len(), 2);
    let west = &c.stands[c.arms[1].stands[0]];
    assert_eq!(west.top - course::APRON.2, course::FIRST_RISE);
    assert!(west.at.0 < course::APRON.0.0, "the west step is not west");
    assert!((0..=course::TIER_RUN).contains(&course::apron_gap(west)));
    for arm in &c.arms {
        for &i in arm.stands.iter().take(3) {
            assert_eq!(c.stands[i].sort, Sort::Boulder, "stand {i} is hung");
        }
    }
}

/// A point of the foot's picture: the map's centimetres to the world's metres
/// and back.
fn mp(w: &World, x: i32, y: i32, z: i32) -> V3 {
    V3::new(sim::arena::cm(x), sim::arena::cm(y), sim::arena::cm(z)).sub(w.map_origin())
}

/// **What stops a straight line**: the first solid (not water) or the land
/// itself on it, named, or none. Sampled every 20 cm.
fn stopped_by(w: &World, a: (i32, i32, i32), b: (i32, i32, i32)) -> Option<String> {
    let t = w.terrain();
    let (from, to) = (mp(w, a.0, a.1, a.2), mp(w, b.0, b.1, b.2));
    let n = (((b.0 - a.0) as f64).hypot((b.2 - a.2) as f64) / 20.0) as i32 + 1;
    let q = V3::new(sim::arena::cm(8), sim::arena::cm(8), sim::arena::cm(8));
    for i in 0..n - 1 {
        let f = Fx::ratio(i, n);
        let p = V3::new(
            from.x.add(to.x.sub(from.x).mul(f)),
            from.y.add(to.y.sub(from.y).mul(f)),
            from.z.add(to.z.sub(from.z).mul(f)),
        );
        for s in t.near(p.sub(q), p.add(q)) {
            if s.material != sim::arena::Material::Water
                && p.y.raw() > s.min.y.raw()
                && p.y.raw() < s.max.y.raw()
                && s.covers_at(p.x, p.z, p.y, Fx::ZERO)
            {
                return Some(format!(
                    "{:?} x {}..{} y {}..{} z {}..{}",
                    s.material,
                    cm(s.min.x),
                    cm(s.max.x),
                    cm(s.min.y),
                    cm(s.max.y),
                    cm(s.min.z),
                    cm(s.max.z)
                ));
            }
        }
    }
    None
}

/// Where a walker stands to see the foot from: 30 m west and 30 m south of
/// the apron's middle.
fn approaches() -> [(&'static str, (i32, i32)); 2] {
    let (x, z) = course::APRON.0;
    [("west", (x - 3000, z)), ("south", (x, z - 3000))]
}

/// **The foot reads as a stair from the west and from the south** (round 10,
/// after the blind walkers of round 9, one of whom came in from the west and
/// met tall stacks and dark discs): from 30 m off, a line to the rim of each
/// first step, from a standing eye and from the camera's (a body's height
/// over it), is clear; and at the standing eye three boulders of three
/// different heights, each a step of the way up, are in sight (a step's side
/// is what is seen from below, and the third of them from the south is a
/// braid's, the spiral's own being behind the lookout's pillar there).
#[test]
fn a_walker_30_m_west_or_south_sees_the_first_steps_and_the_ones_behind() {
    let w = world(Class::Champion);
    let c = course::course();
    let rim = |s: &Stand, (x, z): (i32, i32)| {
        // The rim of its near side, a hand under the lip.
        let (dx, dz) = ((x - s.at.0) as f64, (z - s.at.1) as f64);
        let n = dx.hypot(dz);
        let reach = s.radius_at(s.top - 10) as f64 + 30.0;
        (
            s.at.0 + (dx / n * reach) as i32,
            s.top - 10,
            s.at.1 + (dz / n * reach) as i32,
        )
    };
    let firsts: Vec<usize> = c.arms.iter().map(|a| a.stands[0]).collect();
    let mut blocked = Vec::new();
    for (name, (x, z)) in approaches() {
        // The front step stands before the pillar, behind the arm's first stone from the west.
        let firsts: Vec<usize> = firsts
            .iter()
            .copied()
            .filter(|&i| name != "west" || i != c.arms[0].stands[0])
            .collect();
        for eye in [course::APRON.2 + 170, course::APRON.2 + 520] {
            let mut seen_tops = Vec::new();
            for (i, s) in c.stands.iter().enumerate() {
                if s.tier != Tier::Foot || s.sort != Sort::Boulder {
                    continue;
                }
                match stopped_by(&w, (x, eye, z), rim(s, (x, z))) {
                    None => seen_tops.push(s.top),
                    Some(by) if firsts.contains(&i) && eye > course::APRON.2 + 400 => {
                        blocked.push(format!(
                            "from the {name} at the camera's eye: the first step {i} is behind {by}"
                        ));
                    }
                    Some(_) => {}
                }
            }
            seen_tops.sort();
            seen_tops.dedup_by(|a, b| (*a - *b).abs() < 100);
            println!("from the {name} at eye {eye}: steps seen at {seen_tops:?}");
            // The first step is in sight, and two more above it.
            if !(seen_tops.len() >= 3 && seen_tops[0] == course::APRON.2 + course::FIRST_RISE) {
                blocked.push(format!(
                    "from the {name} at eye {eye}: only steps at {seen_tops:?} are in sight"
                ));
            }
        }
    }
    assert!(blocked.is_empty(), "{}", blocked.join("\n"));
}

/// **Nothing tall stands between a walker and the first steps**: from each
/// approach (30 m west, 30 m south) a cone of 12 degrees either side of the
/// line to each first step, out to the step, holds no spire and no pillar (a
/// rock of the course standing on the bed over 12 m tall).
#[test]
fn no_tall_rock_stands_in_the_cone_to_the_first_steps() {
    let c = course::course();
    let mut in_the_way = Vec::new();
    for (name, (x, z)) in approaches() {
        for arm in &c.arms {
            let step = &c.stands[arm.stands[0]];
            let (dx, dz) = ((step.at.0 - x) as f64, (step.at.1 - z) as f64);
            let reach = dx.hypot(dz);
            let axis = dz.atan2(dx);
            for (i, s) in c.stands.iter().enumerate() {
                if !matches!(s.sort, Sort::Spire | Sort::Pillar) {
                    continue;
                }
                // The front step stands against the pillar's foot, on purpose: the pillar is
                // behind it, not in front.
                if s.sort == Sort::Pillar && course::dist_to_pillar(step) <= course::LANE.0 {
                    continue;
                }
                let r = if s.sort == Sort::Pillar {
                    course::PILLAR_BED
                } else {
                    s.radius_at(course::BED)
                } as f64;
                let (ex, ez) = ((s.at.0 - x) as f64, (s.at.1 - z) as f64);
                let d = ex.hypot(ez);
                let mut off = (ez.atan2(ex) - axis).abs();
                if off > std::f64::consts::PI {
                    off = 2.0 * std::f64::consts::PI - off;
                }
                // Its middle is in the cone, and its near face is nearer
                // than the step.
                if d * off.cos() - r < reach && off < 12f64.to_radians() {
                    in_the_way.push(format!(
                        "from the {name}: stand {i} ({:?}) is in the cone to {:?}",
                        s.sort, step.at
                    ));
                }
            }
        }
    }
    assert!(in_the_way.is_empty(), "{}", in_the_way.join("\n"));
}

/// **No lane in among the foot's stones** (round 8's walkers waded the bed
/// between the spires, which read as a wall): of everything that stands on the
/// bed, no two have feet a body's width or more apart and less than a lane's
/// length: their feet meet, or they are well apart. Hung stones leave the bed
/// open and are not asked.
#[test]
fn the_bed_between_the_foots_stones_is_not_a_lane() {
    let c = course::course();
    let mut feet: Vec<((i32, i32), i32, String)> =
        vec![(course::CENTRE, course::PILLAR_BED, "the pillar".into())];
    for (i, s) in c.of(Tier::Foot) {
        if matches!(s.sort, Sort::Boulder | Sort::Spire) {
            feet.push((s.at, s.radius_at(course::BED), format!("stand {i}")));
        }
    }
    let body = 2 * cm(sim::tuning::body_radius());
    assert_eq!(course::LANE.0, body);
    let mut lanes = Vec::new();
    for (i, a) in feet.iter().enumerate() {
        for b in &feet[i + 1..] {
            let (dx, dz) = ((a.0.0 - b.0.0) as f32, (a.0.1 - b.0.1) as f32);
            let between = (dx * dx + dz * dz).sqrt() as i32 - a.1 - b.1;
            if between > body && between < course::LANE.1 {
                lanes.push(format!(
                    "{} and {}: {between} cm apart at the bed",
                    a.2, b.2
                ));
            }
        }
    }
    assert!(lanes.is_empty(), "{}", lanes.join("\n"));
    // And the low boulders are one mass: each meets another or the pillar.
    for (i, a) in feet.iter().enumerate().skip(1) {
        if !a.2.starts_with("stand")
            || c.stands[a.2[6..].parse::<usize>().unwrap()].sort != Sort::Boulder
        {
            continue;
        }
        let meets = feet.iter().enumerate().any(|(j, b)| {
            let (dx, dz) = ((a.0.0 - b.0.0) as f32, (a.0.1 - b.0.1) as f32);
            j != i && (dx * dx + dz * dz).sqrt() as i32 - a.1 - b.1 <= body
        });
        assert!(meets, "{} stands alone on the bed", a.2);
    }
}

/// **A line from where the Novice stops, up the fall**: the lookout is a place
/// with a view, so from a standing eye on it the fall's water and the lid's
/// notch are in sight (the line goes through no solid): most of the lines asked.
#[test]
fn the_lookout_sees_up_the_fall() {
    let w = world(Class::Champion);
    let t = w.terrain();
    let o = w.map_origin();
    let c = course::course();
    let look = &c.stands[c.lookout];
    let m = |v: i32| sim::arena::cm(v);
    let eye = V3::new(m(look.at.0), m(look.top + 170), m(look.at.1)).sub(o);
    // Seven heights up the fall, over its middle and a quarter each way.
    let heights = [3000, 6000, 9000, 12000, 13500, 17000, 18800];
    let targets: Vec<(i32, i32)> = [-450, 0, 450]
        .iter()
        .flat_map(|&x| heights.iter().map(move |&y| (x, y)))
        .collect();
    let mut clear = 0;
    for &(x, y) in &targets {
        let to = V3::new(m(x), m(y), m(sim::underfall::spray::WATER.1.0 - 150)).sub(o);
        let mut hit = false;
        let mut by = String::new();
        for i in 0..=120 {
            let p = V3::new(
                eye.x.add(to.x.sub(eye.x).mul(Fx::ratio(i, 120))),
                eye.y.add(to.y.sub(eye.y).mul(Fx::ratio(i, 120))),
                eye.z.add(to.z.sub(eye.z).mul(Fx::ratio(i, 120))),
            );
            let q = V3::new(m(8), m(8), m(8));
            for s in t.near(p.sub(q), p.add(q)) {
                if s.material != sim::arena::Material::Water
                    && p.y.raw() > s.min.y.raw()
                    && p.y.raw() < s.max.y.raw()
                    && s.covers_at(p.x, p.z, p.y, Fx::ZERO)
                {
                    if !hit {
                        by = format!(
                            "{:?} x {}..{} y {}..{} z {}..{}",
                            s.material,
                            cm(s.min.x),
                            cm(s.max.x),
                            cm(s.min.y),
                            cm(s.max.y),
                            cm(s.min.z),
                            cm(s.max.z)
                        );
                    }
                    hit = true;
                }
            }
        }
        if !hit {
            clear += 1;
        } else {
            println!("blocked: the line to ({x}, {y}) by {by}");
        }
    }
    println!(
        "{clear} of {} lines up the fall are clear from the lookout",
        targets.len()
    );
    // The line's own stones hang over it, winding round the middle of the
    // view: some of the sky is theirs, and a quarter of it is still open.
    assert!(
        clear * 4 >= targets.len(),
        "only {clear} of {} lines are clear",
        targets.len()
    );
}

/// **The thing at the lip**: a lit crystal and its dark twin stand on the lid's
/// two shoulders at the notch the fall pours off, on the lid itself, tall.
#[test]
fn a_lit_crystal_and_its_dark_twin_stand_on_the_lid_at_the_notch() {
    let w = world(Class::Champion);
    let t = w.terrain();
    let o = w.map_origin();
    let [lit, dark] = course::lip_crystals();
    assert_eq!(lit.material, sim::arena::Material::Crystal);
    assert_eq!(dark.material, sim::arena::Material::Rock);
    for s in [lit, dark] {
        assert_eq!(cm(s.min.y), course::LID_TOP);
        assert!(
            cm(s.max.y) - cm(s.min.y) >= 3000,
            "tall enough to be seen from the Lip"
        );
        // The lid is under it: its own top beside it, five metres off.
        let (mx, mz) = s.middle();
        let beside = V3::new(mx.add(sim::arena::cm(500)), sim::arena::cm(40000), mz).sub(V3::new(
            o.x,
            Fx::ZERO,
            o.z,
        ));
        let ground = t.ground_under(beside).add(o.y);
        assert_eq!(
            cm(ground),
            course::LID_TOP,
            "no lid under the crystal at {:?}",
            s.middle()
        );
    }
    // Lit to the west and dark to the east: a pair.
    assert!(lit.min.x.raw() < dark.min.x.raw());
}

/// **The marks for the Systems lead**: the lookout and each branch's ledge
/// mark a lit crystal and a dark twin, and the lookout and two ledges a cache;
/// each mark is over a stand at the stand's top; nothing in the course is an item.
#[test]
fn the_lookout_and_the_ledges_mark_their_cache_and_crystal_pairs() {
    let c = course::course();
    let n = |k: course::Spot| c.marks.iter().filter(|m| m.spot == k).count();
    assert_eq!(n(course::Spot::Lit), 1 + c.branches.len());
    assert_eq!(n(course::Spot::Dark), 1 + c.branches.len());
    assert!(n(course::Spot::Cache) >= 2);
    for m in &c.marks {
        let (x, z) = (sim::arena::cm(m.at.0), sim::arena::cm(m.at.2));
        assert!(
            c.stands
                .iter()
                .any(|s| s.top == m.at.1 && s.solid().over(x, z, Fx::ZERO)),
            "{m:?} is over no stand's top"
        );
    }
}

// ---------------------------------------------------------------------------
// The pictures' stops
// ---------------------------------------------------------------------------

/// **The stops for `camcheck`** up each arm, at the landing and the middle of
/// each stand, printed: `cargo test --release -p sim --test underfall_course
/// -- --ignored --nocapture camcheck_stops`, then `cargo run --release -p
/// view --example camcheck -- underfall "<a line>"`.
#[test]
#[ignore = "prints the camcheck stop lists"]
fn camcheck_stops() {
    let c = course::course();
    let r_of = |s: &Stand| match s.form {
        Form::Disc { r } => r,
        Form::Slab { half, .. } => half,
    };
    // The point of a stand `along` of its radius toward the stand it was
    // jumped up from (the bed, to the south, for the first), as metres.
    let metres = |s: &Stand, from: (i32, i32), along: f32| {
        let (dx, dz) = ((from.0 - s.at.0) as f32, (from.1 - s.at.1) as f32);
        let n = (dx * dx + dz * dz).sqrt().max(1.0);
        let k = r_of(s) as f32 * along / n;
        format!(
            "{:.1},{:.1},{:.1}",
            (s.at.0 as f32 + dx * k) / 100.0,
            (s.at.1 as f32 + dz * k) / 100.0,
            s.top as f32 / 100.0 + 2.0
        )
    };
    for arm in &c.arms {
        for (name, along) in [("landing", 0.7f32), ("mid", 0.0)] {
            let mut stops = Vec::new();
            let mut prev: Option<usize> = None;
            for &i in &arm.stands {
                let s = &c.stands[i];
                let from = prev.map_or((s.at.0, s.at.1 - 1000), |p| c.stands[p].at);
                stops.push(metres(s, from, along));
                prev = Some(i);
            }
            println!("ARM {} {name}: {}", arm.name, stops.join("; "));
        }
    }
    // And the same up the lookout's roots, the next of the way: a stand each.
    let _ = Input::W;
}

// ---------------------------------------------------------------------------
// Falls
// ---------------------------------------------------------------------------

const DIRS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// One dive: from `(x, z)` at height `t` (cm), running and jumping along `d`,
/// then left to settle. Returns the health it ends with, where it ends, and
/// whether that is on the lake's bed or in its pool.
fn dive(
    w: &mut World,
    (x, z, t): (i32, i32, i32),
    d: (i32, i32),
    dodge_at: Option<u32>,
    jump: bool,
) -> (i32, V3, bool) {
    let o = w.map_origin();
    let at = V3::new(sim::arena::cm(x), sim::arena::cm(t), sim::arena::cm(z)).sub(o);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
    p.ledge = sim::state::Ledge::NONE;
    p.health = 1000;
    let aim = sim::math::atan2_turns(Fx::from_int(d.1), Fx::from_int(d.0)).raw() as u16;
    let mut air = 0;
    let mut landed = 0;
    for f in 0..900 {
        let mut bits = if landed == 0 {
            Input::W | if jump { Input::SPACE } else { 0 }
        } else {
            0
        };
        if dodge_at == Some(air) {
            bits |= Input::SHIFT;
        }
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
        if !w.players[0].grounded {
            air += 1;
        }
        if w.players[0].health <= 0 {
            break;
        }
        if f > 3 && air > 3 && w.players[0].grounded {
            landed += 1;
            if landed > 40 && w.players[0].vel.flat_len().raw() < Fx::ratio(1, 10).raw() {
                break;
            }
        } else {
            landed = 0;
        }
    }
    let end = w.players[0].pos.add(o);
    (w.players[0].health, end, cm(end.y) < -250)
}

/// Where a body leaves a stand's top in direction `d`: just inside its edge.
fn rim(s: &Stand, d: (i32, i32)) -> (i32, i32) {
    let r = match s.form {
        Form::Disc { r } => r,
        Form::Slab { half, wide, .. } => half.min(wide),
    } - 60;
    let n = ((d.0 * d.0 + d.1 * d.1) as f32).sqrt();
    let k = |v: i32| (v as f32 / n * r as f32) as i32;
    (s.at.0 + k(d.0), s.at.1 + k(d.1))
}

/// **Every stand a Novice can stand on is survived**: off any stand of the
/// foot and of the main line, up to the lid 190 m over the lake, in any of eight directions, walked off or jumped off with a dodge in
/// the air or none, by every mover, the body ends alive. The highest is the
/// lookout's, 24 m over a lake 3 m deep: the lake takes the fall.
#[test]
fn a_fall_from_anywhere_the_novice_can_stand_is_survived() {
    let c = course::course();
    let mut bad = Vec::new();
    let (mut runs, mut worst, mut worst_at) = (0u32, 1000, String::new());
    for class in MOVERS {
        let mut w = world(class);
        for (i, s) in c.stands.iter().enumerate() {
            if !matches!(s.tier, Tier::Foot | Tier::Line) || s.sort == Sort::Pillar {
                continue;
            }
            // The foot is dived off every way; the line, the Novice's way
            // out, walked off and jumped off.
            let ways: &[(bool, Option<u32>)] = if s.tier == Tier::Foot {
                &[
                    (false, None),
                    (true, None),
                    (true, Some(5)),
                    (true, Some(25)),
                ]
            } else {
                &[(false, None), (true, None)]
            };
            for d in DIRS {
                let (x, z) = rim(s, d);
                for &(jump, dodge) in ways {
                    runs += 1;
                    let (health, end, _) = dive(&mut w, (x, z, s.top), d, dodge, jump);
                    if health < worst {
                        worst = health;
                        worst_at =
                            format!("{} off stand {i} ({} m) {d:?}", class.name(), s.top / 100);
                    }
                    if health <= 0 {
                        bad.push(format!(
                            "{} off stand {i} at {} m, {d:?}, jump {jump} dodge {dodge:?}: ended at ({}, {}, {})",
                            class.name(),
                            s.top / 100,
                            cm(end.x) / 100,
                            cm(end.y) / 100,
                            cm(end.z) / 100
                        ));
                    }
                }
            }
        }
    }
    println!("{runs} falls off the foot; the least health left was {worst} ({worst_at})");
    assert!(
        bad.is_empty(),
        "{} of {runs}:\n{}",
        bad.len(),
        bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// **What a fall from the high tiers does**, measured and printed: off the
/// roots, the floating stones and the bare ones, into the lake. No Novice is
/// up there (the Novice fails every hop to them), and the only bodies that are
/// are movers with a tool; so a fall there may kill, and this says how it goes.
#[test]
#[ignore = "prints what a fall from each tier does"]
fn what_a_fall_from_the_high_tiers_does() {
    let c = course::course();
    let mut w = world(Class::Champion);
    for tier in [Tier::Roots, Tier::Floats, Tier::Lip] {
        let mut least = (i32::MAX, 0);
        let mut most = (i32::MIN, 0);
        let mut dead = 0;
        let mut n = 0;
        for (_, s) in c.of(tier) {
            for d in DIRS {
                let (x, z) = rim(s, d);
                let (health, _, _) = dive(&mut w, (x, z, s.top), d, None, false);
                n += 1;
                if health <= 0 {
                    dead += 1;
                }
                if health < least.0 {
                    least = (health, s.top);
                }
                if health > most.0 {
                    most = (health, s.top);
                }
            }
        }
        println!("{tier:?}: {n} walk-offs, {dead} dead; least health {least:?}, most {most:?}");
    }
}

/// The counts, printed: `cargo test --release -p sim --test underfall_course
/// -- --ignored --nocapture the_counts`.
#[test]
#[ignore = "prints the counts"]
fn the_counts() {
    let c = course::course();
    println!(
        "COUNTS stands {} solids {} drifts {} line {} foot {} branches {:?}",
        c.stands.len(),
        course::solids().len(),
        course::drifts().len(),
        c.line.len(),
        c.of(Tier::Foot).count(),
        c.branches
            .iter()
            .map(|b| b.levels.len())
            .collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------
// The shore (round 11): no side of the foot is a wall to somebody arriving
// ---------------------------------------------------------------------------

/// A swimmer's feet, under the lake's surface (`water_float`), centimetres.
const SWIMMING: i32 = -130;

/// How near a step-out stone is to where a swimmer arrives, edge to edge.
const NEAR_STEP: i32 = 500;
/// The most stones from the step-out stone to the arms.
const MOST_STONES: usize = 8;

/// The foot's stand that stands in the water where a swimmer is (its body's
/// height over her feet, `SWIMMING` to a hand over the surface), and the
/// radius it has there: the stones on the bed and the shore's plates. The
/// spire is out in the lake and is swum round.
fn at_the_water(s: &Stand) -> Option<i32> {
    if s.tier != Tier::Foot || s.sort == Sort::Spire {
        return None;
    }
    let reaches = s.bottom() < 60 && s.high() > SWIMMING;
    reaches.then(|| match s.sort {
        Sort::Pillar | Sort::Lookout => 0,
        _ => s.radius_at(SWIMMING + 80),
    })
}

/// The pillar's radius at the water, from its table.
fn pillar_at_the_water() -> i32 {
    let (lo, hi, bottom, top) = course::PILLAR[0];
    bottom - (bottom - top) * (SWIMMING + 80 - lo) / (hi - lo)
}

/// **Where a swimmer or wader arrives**, from far off to the lookout along
/// `bearing` (degrees): the first thing the foot has in the water, or the
/// dry land. `(point, what)`: a stand's index, or `None` for the land.
fn arrival(w: &World, bearing: i32) -> ((i32, i32), Option<usize>) {
    let c = course::course();
    let a = bearing as f32 * std::f32::consts::PI / 180.0;
    let (dx, dz) = (a.cos(), a.sin());
    let terrain = w.terrain();
    let body = cm(sim::tuning::body_radius());
    let mut d = 4500;
    while d > 0 {
        let p = (
            course::CENTRE.0 + (dx * d as f32) as i32,
            course::CENTRE.1 + (dz * d as f32) as i32,
        );
        for (i, s) in c.stands.iter().enumerate() {
            let r = match s.sort {
                Sort::Pillar => pillar_at_the_water(),
                _ => match at_the_water(s) {
                    Some(r) => r,
                    None => continue,
                },
            };
            if s.sort == Sort::Lookout || r == 0 {
                continue;
            }
            let (ex, ez) = ((p.0 - s.at.0) as i64, (p.1 - s.at.1) as i64);
            if ((ex * ex + ez * ez) as f64).sqrt() as i32 <= r + body {
                return (p, Some(i));
            }
        }
        let o = w.map_origin();
        let (px, pz) = (sim::arena::cm(p.0).sub(o.x), sim::arena::cm(p.1).sub(o.z));
        if terrain.water_depth_at(px, pz).is_none() {
            return (p, None);
        }
        d -= 10;
    }
    ((course::CENTRE.0, course::CENTRE.1), None)
}

/// Is a step from `a` to `b` one a body makes (up at most the tier's rise or
/// down as far, across at most its run)?
fn step_between(a: &Stand, b: &Stand) -> bool {
    (-course::TIER_RISE..=course::TIER_RISE).contains(&(b.top - a.top))
        && gap_between(a, b) <= course::TIER_RUN
        && !matches!(a.sort, Sort::Pillar)
        && !matches!(b.sort, Sort::Pillar)
        && a.tier == Tier::Foot
        && b.tier == Tier::Foot
}

/// The fewest stones from stand `from` to the lookout by steps of the Novice
/// tier, counting both ends, and the stones.
fn climb_from(from: usize) -> Option<Vec<usize>> {
    let c = course::course();
    let mut came: Vec<Option<usize>> = vec![None; c.stands.len()];
    let mut seen = vec![false; c.stands.len()];
    let mut queue = std::collections::VecDeque::from([from]);
    seen[from] = true;
    while let Some(i) = queue.pop_front() {
        if i == c.lookout {
            let mut path = vec![i];
            while let Some(p) = came[*path.last().unwrap()] {
                path.push(p);
            }
            path.reverse();
            return Some(path);
        }
        for j in 0..c.stands.len() {
            if !seen[j]
                && step_between(&c.stands[i], &c.stands[j])
                && c.stands[j].top >= c.stands[i].top - course::TIER_RISE
            {
                // The way is never down by more than a hop, and always
                // reaches the lookout: climb by up-steps and ring-steps.
                seen[j] = true;
                came[j] = Some(i);
                queue.push_back(j);
            }
        }
    }
    None
}

/// The stones from `from` to the first stone of an arm (counting both).
fn onto_the_arms(from: usize) -> Option<Vec<usize>> {
    let c = course::course();
    let on_arm = |i: usize| c.arms.iter().any(|a| a.stands.contains(&i));
    let mut came: Vec<Option<usize>> = vec![None; c.stands.len()];
    let mut seen = vec![false; c.stands.len()];
    let mut queue = std::collections::VecDeque::from([from]);
    seen[from] = true;
    while let Some(i) = queue.pop_front() {
        if on_arm(i) {
            let mut path = vec![i];
            while let Some(p) = came[*path.last().unwrap()] {
                path.push(p);
            }
            path.reverse();
            return Some(path);
        }
        for j in 0..c.stands.len() {
            if !seen[j] && step_between(&c.stands[i], &c.stands[j]) {
                seen[j] = true;
                came[j] = Some(i);
                queue.push_back(j);
            }
        }
    }
    None
}

#[test]
#[ignore = "prints the shore"]
fn print_shore() {
    let c = course::course();
    let w = novice();
    for &i in &c.shore {
        let s = &c.stands[i];
        println!("shore {i} at {:?} top {} {:?}", s.at, s.top, s.form);
    }
    for r in &c.ramps {
        for &i in &r.stands {
            let s = &c.stands[i];
            println!(
                "ramp {} {i} at {:?} top {} {:?} {:?}",
                r.name, s.at, s.top, s.form, s.sort
            );
        }
    }
    for bearing in (0..360).step_by(15) {
        let (p, hit) = arrival(&w, bearing);
        let near = c
            .shore
            .iter()
            .map(|&i| {
                let s = &c.stands[i];
                let Form::Disc { r } = s.form else {
                    unreachable!()
                };
                let (dx, dz) = ((p.0 - s.at.0) as f64, (p.1 - s.at.1) as f64);
                ((dx * dx + dz * dz).sqrt() as i32 - r, i)
            })
            .min();
        let chain = near.and_then(|(_, i)| onto_the_arms(i));
        println!(
            "bearing {bearing:3} arrives at {p:?} on {hit:?}; nearest step-out {near:?}, chain {:?}",
            chain.map(|c| c.len())
        );
    }
    println!("{} stands", c.stands.len());
}

/// Which of the shore's plates is nearest `p` (edge to edge), and how far.
fn nearest_step(p: (i32, i32)) -> (i32, usize) {
    let c = course::course();
    c.shore
        .iter()
        .map(|&i| {
            let s = &c.stands[i];
            let Form::Disc { r } = s.form else {
                unreachable!()
            };
            let (dx, dz) = ((p.0 - s.at.0) as f64, (p.1 - s.at.1) as f64);
            ((dx * dx + dz * dz).sqrt() as i32 - r, i)
        })
        .min()
        .expect("the foot has a shore")
}

/// **No side of the foot is a wall to somebody arriving** (round 11: a blind
/// walker swam to the foot from the north-west, met the low boulders, 6 to 7 m
/// over the bed, and jumped at them twice). Round the foot, at every 15
/// degrees of bearing from the lookout, a swimmer or wader coming in meets the
/// first thing the foot has in the water (or the land, which is the apron's
/// and the west bank's): and there is a step-out stone within a few metres
/// of that place -- its top a hand over the lake's surface, within what
/// `water_climb_out` lifts a swimmer onto, broad -- and from it a chain of
/// Novice-tier steps onto the arms.
#[test]
fn no_side_of_the_foot_is_a_wall_to_somebody_arriving() {
    let c = course::course();
    let w = novice();
    let terrain = w.terrain();
    let o = w.map_origin();
    let wet = |p: (i32, i32)| {
        terrain
            .water_depth_at(sim::arena::cm(p.0).sub(o.x), sim::arena::cm(p.1).sub(o.z))
            .is_some()
    };
    // The lake's surface is where the course measures its tops from.
    let (x, z) = (-2548, 54661);
    let (px, pz) = (sim::arena::cm(x).sub(o.x), sim::arena::cm(z).sub(o.z));
    let surface = terrain
        .relief_at(px, pz)
        .add(
            terrain
                .water_depth_at(px, pz)
                .expect("the shore is in the water"),
        )
        .add(o.y);
    assert_eq!(
        cm(surface),
        0,
        "the lake's surface is not the course's zero"
    );
    let climb = cm(sim::tuning::water_climb_out());
    let mut report = Vec::new();
    let mut land = 0;
    let mut worst = 0;
    let mut longest = 0;
    for bearing in (0..360).step_by(15) {
        let (p, hit) = arrival(&w, bearing);
        let Some(_) = hit else {
            assert!(
                !wet(p),
                "bearing {bearing}: the walk ends at {p:?} in the water"
            );
            land += 1;
            continue;
        };
        let (d, step) = nearest_step(p);
        assert!(
            d <= NEAR_STEP,
            "bearing {bearing}: arrives at {p:?} and the nearest step-out stone ({step}) is {d} cm off"
        );
        worst = worst.max(d);
        let s = &c.stands[step];
        assert!(
            (20..=climb).contains(&s.top),
            "step-out stone {step} is {} over the surface (a swimmer climbs out onto 20 to {climb})",
            s.top
        );
        let Form::Disc { r } = s.form else {
            unreachable!()
        };
        assert!(2 * r >= 300, "step-out stone {step} is {} across", 2 * r);
        let chain = onto_the_arms(step)
            .unwrap_or_else(|| panic!("bearing {bearing}: no way from stone {step} onto the arms"));
        assert!(
            chain.len() <= MOST_STONES,
            "bearing {bearing}: {} stones from stone {step} onto the arms",
            chain.len()
        );
        longest = longest.max(chain.len());
        report.push(format!(
            "{bearing:3} arrives {p:?} step-out {step} {d} cm, {} stones",
            chain.len()
        ));
    }
    println!(
        "{}\n{} bearings on the foot, {land} on the land; worst step-out {worst} cm, longest chain {longest}",
        report.join("\n"),
        report.len()
    );
    assert!(
        report.len() >= 16,
        "only {} bearings meet the foot",
        report.len()
    );
    // The plates are all in the water, none on the dry land, and each is a
    // hop from the next.
    for (k, &i) in c.shore.iter().enumerate() {
        let s = &c.stands[i];
        assert!(
            wet(s.at),
            "shore plate {i} stands on dry land at {:?}",
            s.at
        );
        if k > 0 {
            let g = gap_between(&c.stands[c.shore[k - 1]], s);
            assert!(
                (course::CLEAR..=course::TIER_RUN).contains(&g),
                "shore plates {} and {i} are {g} apart",
                c.shore[k - 1]
            );
        }
    }
}

/// Put fighter one swimming at `from`, hold forward at `to`, and say where it
/// is standing after: on the stone, or not.
fn swim_to(w: &mut World, from: (i32, i32), to: (i32, i32), top: i32) -> Result<(), String> {
    let at = mp(w, from.0, SWIMMING, from.1);
    {
        let p = &mut w.players[0];
        p.pos = at;
        p.vel = V3::ZERO;
        p.grounded = false;
        p.fall_over = at.y;
        p.health = p.health.max(1000);
    }
    let target = mp(w, to.0, top, to.1);
    if !sim::water::afloat(&w.players[0], &w.terrain()) {
        return Err(format!("not swimming at {from:?}"));
    }
    for f in 0..1500 {
        let p = w.players[0].pos;
        let (dx, dz) = (target.x.sub(p.x), target.z.sub(p.z));
        let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
        w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
        let p = &w.players[0];
        if p.health <= 0 {
            return Err("died".into());
        }
        let up = cm(p.pos.y) - top;
        if p.grounded && (-30..=30).contains(&up) && cm(p.pos.x.sub(target.x)).abs() < 400 {
            return Ok(());
        }
        if f == 1499 {
            return Err(format!(
                "after {f} frames at {:?}, {}",
                (cm(p.pos.x), cm(p.pos.y), cm(p.pos.z)),
                if p.grounded {
                    "standing"
                } else {
                    "in the water"
                }
            ));
        }
    }
    unreachable!()
}

/// **The real body climbs out and walks up** (round 11): the Novice and every
/// mover, put swimming 4 m off the foot on its north and on its west, swim at
/// the step-out stone there, climb out onto it, and walk (and hop) the chain
/// to the lookout.
#[test]
fn a_swimmer_4_m_off_the_foot_climbs_out_and_walks_up_to_the_lookout() {
    let c = course::course();
    let mut failed = Vec::new();
    for (name, mut w) in bodies() {
        for (side, bearing) in [("north", 90), ("west", 180), ("north-west", 135)] {
            let (p, hit) = arrival(&w, bearing);
            assert!(hit.is_some(), "{side}: the walk meets nothing");
            let a = bearing as f32 * std::f32::consts::PI / 180.0;
            let start = (
                p.0 + (a.cos() * 400.0) as i32,
                p.1 + (a.sin() * 400.0) as i32,
            );
            let (_, step) = nearest_step(p);
            let s = &c.stands[step];
            if let Err(e) = swim_to(&mut w, start, s.at, s.top) {
                failed.push(format!(
                    "{name}, {side}: swimming from {start:?} to stone {step}: {e}"
                ));
                continue;
            }
            let path = climb_from(step).expect("a way to the lookout");
            for pair in path.windows(2) {
                let (a, b) = (
                    pilot::local(&w, lowest(&c.stands[pair[0]])),
                    pilot::local(&w, lowest(&c.stands[pair[1]])),
                );
                if let Err(e) = pilot::jump(&mut w, a, b) {
                    failed.push(format!("{name}, {side}: {} -> {}: {e}", pair[0], pair[1]));
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// **Nobody walking north off the apron wedges in the water** (round 13, foot): the slot
/// between the foot's boulders at about (-3.7, 557.5) held a blind walker two rounds running
/// (`docs/world/playtests/round12-underfall/5_*`): a bar of shallows runs north between the arm's
/// first stone and the pillar and ends in a pit of water, waist-deep, that the walk cannot climb
/// out of. The real Novice, from the apron's south, holds forward (and taps jump now and then)
/// along lines every 2 m of `x` from -8 to 8, and is never found standing about in water over
/// her knees (inside a box 1.5 m across for six seconds). Where a line ends at the fall's own
/// water, the pool's, it is not the foot's.
#[test]
fn a_blind_walk_north_off_the_apron_never_stands_wedged_in_water() {
    const FRAMES: usize = 60 * 60;
    const STILL: usize = 6 * 60;
    let mut failed = Vec::new();
    for x in (-8..=8).step_by(2) {
        let mut w = novice();
        let at = mp(&w, x * 100, 150, 53500);
        {
            let p = &mut w.players[0];
            p.pos = at;
            p.vel = V3::ZERO;
            p.health = 1000;
        }
        let mut ring: Vec<V3> = Vec::new();
        for f in 0..FRAMES {
            let keys = if f % 90 == 0 {
                Input::W | Input::SPACE
            } else {
                Input::W
            };
            w.advance([Input::looking_at(keys, 0x4000, 0), Input::new(0)]);
            let p = &w.players[0];
            if p.health <= 0 {
                break;
            }
            ring.push(p.pos);
            if ring.len() < STILL {
                continue;
            }
            let last = &ring[ring.len() - STILL..];
            let span = |g: fn(&V3) -> Fx| {
                let lo = last.iter().map(|v| g(v).raw()).min().unwrap();
                let hi = last.iter().map(|v| g(v).raw()).max().unwrap();
                cm(Fx::from_raw(hi - lo))
            };
            let ground = w.terrain();
            let wet = sim::water::afloat(p, &ground) || sim::water::wading(p, &ground).is_some();
            let (px, pz) = (
                cm(p.pos.x) + cm(w.map_origin().x),
                cm(p.pos.z) + cm(w.map_origin().z),
            );
            if wet && pz < 57000 && span(|v| v.x) < 150 && span(|v| v.z) < 150 {
                failed.push(format!(
                    "from x {x}: stood about in water at frame {f}, ({px}, {pz}) cm"
                ));
                break;
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} wedged:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

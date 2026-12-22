//! The body-route-2 spike: cuts of one family, built, walked and measured.
//! Nothing here is registered; a cut is data, and these are the properties a
//! cut has to keep whatever its numbers (`sim::family`).

use sim::DT;
use sim::beast::{MAX_BONES, MAX_BREAKABLE, MAX_PARTS, NO_PARENT, Pose, Rig};
use sim::family::entries::*;
use sim::family::{self, Cut, b, p};
use sim::fixed::Fx;
use sim::math::V3;
use sim::species::Species;

fn kinds() -> [(&'static Species, &'static Cut); 3] {
    [
        (&LAKESTILT_SPECIES, &LAKESTILT),
        (&LAKESTILT_YOUNG_SPECIES, &LAKESTILT_YOUNG),
        (&REEDGRAZER_SPECIES, &REEDGRAZER),
    ]
}

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// The highest corner of any box, standing.
fn top(sp: &'static Species, c: &Cut) -> f32 {
    let rig = Rig::build(sp, V3::ZERO, Fx::ZERO, &family::stand(c));
    let mut hi = 0.0f32;
    for i in 0..sp.parts.len() {
        let s = sp.shape(i);
        for &x in &[s.min.x, s.max.x] {
            for &y in &[s.min.y, s.max.y] {
                for &z in &[s.min.z, s.max.z] {
                    hi = hi.max(m(rig.part_to_world(i, V3::new(x, y, z)).y));
                }
            }
        }
    }
    hi
}

#[test]
fn every_cut_is_a_well_formed_body() {
    for (sp, c) in kinds() {
        assert!(
            sp.bones.len() <= MAX_BONES && sp.parts.len() <= MAX_PARTS,
            "{}",
            c.name
        );
        assert!(sp.breakable.1 <= MAX_BREAKABLE);
        assert_eq!(sp.bones.len(), b::COUNT);
        assert_eq!(sp.parts.len(), p::COUNT);
        for (i, bone) in sp.bones.iter().enumerate() {
            assert!(
                bone.parent == NO_PARENT || bone.parent < i,
                "{} bone {i}",
                c.name
            );
        }
        for part in sp.parts {
            assert!(part.shape.bone < sp.bones.len());
            assert!(
                part.shape.min.x.raw() < part.shape.max.x.raw(),
                "{} {}",
                c.name,
                part.name
            );
            assert!(
                part.shape.min.y.raw() < part.shape.max.y.raw(),
                "{} {}",
                c.name,
                part.name
            );
            assert!(
                part.shape.min.z.raw() < part.shape.max.z.raw(),
                "{} {}",
                c.name,
                part.name
            );
        }
        for leg in sp.legs {
            assert!(sp.bones[leg.knee].parent == leg.hip);
        }
        // Two shanks break, and nothing else.
        assert_eq!(sp.breakable.1, 2);
    }
}

#[test]
fn a_cut_is_the_size_its_page_says() {
    // Page: adult head at 5.2 m, belly at 3.0, body riding 3.0-3.9.
    let adult = top(&LAKESTILT_SPECIES, &LAKESTILT);
    assert!((adult - 5.2).abs() < 0.25, "adult {adult}");
    assert!((LAKESTILT.belly() as f32 / 100.0 - 3.0).abs() < 0.15);
    assert!(((LAKESTILT.belly() + LAKESTILT.body_deep) as f32 / 100.0 - 3.9).abs() < 0.15);
    // Young: head at 2.4, legs 1.3.
    let young = top(&LAKESTILT_YOUNG_SPECIES, &LAKESTILT_YOUNG);
    assert!((young - 2.4).abs() < 0.2, "young {young}");
    assert!((LAKESTILT_YOUNG.belly() as f32 / 100.0 - 1.3).abs() < 0.1);
    // The invented grazer: about 2.5 m.
    let grazer = top(&REEDGRAZER_SPECIES, &REEDGRAZER);
    assert!((grazer - 2.5).abs() < 0.25, "grazer {grazer}");
}

/// Walk a cut four cycles at a pace and say how its feet behave.
fn walked(sp: &'static Species, c: &Cut, pace: Fx) -> (f32, f32, f32, f32) {
    let cycle = Fx::ratio(c.cycle, 100);
    let duty = Fx::ratio(c.duty, 100);
    let mut pos = V3::ZERO;
    let mut phase = Fx::ZERO;
    let ankle = c.ankle as f32 / 100.0;
    let (mut skate, mut sunk, mut gap, mut lifted) = (0.0f32, 0.0f32, 9.0f32, 0.0f32);
    // Where each foot was planted, per foot.
    let mut planted: [Option<f32>; 2] = [None, None];
    for _ in 0..(4.0 * m(cycle) / (m(pace) * m(DT))) as usize {
        phase = sim::math::wrap_unit(phase.add(pace.mul(DT).div(cycle)));
        let pose = family::walk(c, phase, cycle);
        pos.x = pos.x.add(pace.mul(DT));
        let rig = Rig::build(sp, pos, Fx::ZERO, &pose);
        for (foot, bone, offset) in [(0, b::PAW_L, Fx::ZERO), (1, b::PAW_R, Fx::ratio(1, 2))] {
            let at = rig.bone[bone].at;
            let u = sim::math::wrap_unit(phase.add(offset));
            let height = m(at.y) - ankle;
            sunk = sunk.min(height);
            if u.raw() < duty.raw() {
                // On the ground: the same place in the world, and flat on it.
                let held = *planted[foot].get_or_insert(m(at.x));
                skate = skate.max((m(at.x) - held).abs());
                sunk = sunk.min(-height.abs());
            } else {
                planted[foot] = None;
                lifted = lifted.max(height);
            }
        }
        let (l, r) = (rig.bone[b::PAW_L].at.z, rig.bone[b::PAW_R].at.z);
        gap = gap.min(m(r) - m(l));
    }
    (skate, -sunk, gap, lifted)
}

#[test]
fn a_planted_foot_stays_planted_and_a_lifted_one_clears() {
    for (sp, c) in kinds() {
        let (skate, sunk, gap, lifted) = walked(sp, c, Fx::ratio(c.cycle / 2, 100));
        // A foot on the floor moves under a centimetre or two (the stride is
        // 16.16 and the pace is not an exact share of it); none is in it.
        assert!(skate < 0.04, "{} skates {skate} m", c.name);
        assert!(sunk < 0.03, "{} sinks {sunk} m", c.name);
        // The feet never cross, and a swing lifts most of what it is told to.
        assert!(gap > 0.05, "{} feet {gap} m apart", c.name);
        assert!(
            lifted > c.lift as f32 / 100.0 * 0.7,
            "{} lifts {lifted}",
            c.name
        );
    }
}

#[test]
fn a_walk_is_a_pure_function_of_the_cut_and_the_phase() {
    for (_, c) in kinds() {
        let cycle = Fx::ratio(c.cycle, 100);
        for k in 0..32 {
            let phase = Fx::ratio(k, 32);
            let a: Pose = family::walk(c, phase, cycle);
            assert!(a == family::walk(c, phase, cycle));
        }
        // And it closes on itself: phase one is phase nought.
        assert!(family::walk(c, Fx::ZERO, cycle) == family::walk(c, Fx::ONE, cycle));
    }
}

#[test]
fn the_neck_reaches_what_the_page_asks_of_it() {
    // The wader dips to the water it wades in (0.8 m); the young to its own.
    let (_, got) = family::reach(&LAKESTILT_SPECIES, &LAKESTILT, Fx::ratio(80, 100));
    assert!((m(got) - 0.8).abs() < 0.06, "adult tip {}", m(got));
    let (_, got) = family::reach(
        &LAKESTILT_YOUNG_SPECIES,
        &LAKESTILT_YOUNG,
        Fx::ratio(40, 100),
    );
    assert!((m(got) - 0.4).abs() < 0.06, "young tip {}", m(got));
    // The short-necked grazer browses reeds at a metre and a half and cannot
    // put its bill on the floor.
    let (_, got) = family::reach(&REEDGRAZER_SPECIES, &REEDGRAZER, Fx::ratio(140, 100));
    assert!((m(got) - 1.4).abs() < 0.06, "grazer tip {}", m(got));
    let (_, low) = family::reach(&REEDGRAZER_SPECIES, &REEDGRAZER, Fx::ZERO);
    assert!(m(low) > 0.5, "grazer reaches {}", m(low));
}

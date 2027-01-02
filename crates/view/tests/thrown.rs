//! **A thrown small animal is drawn as a pure function of its record**
//! (`view::wild::fall`, the tumble's three phases): continuous where Air meets
//! Floor and Floor meets Rise, and exactly standing where the rise ends.

use sim::beast::MAX_PARTS;
use sim::breed::world::{self, PartBox, THROWN, Tumble};
use sim::oven::{self, Scalar};
use sim::{Class, Fx, Input, V3, World};
use view::wild::{fall, lying_frames, rising_frames};

fn f(x: Fx) -> f32 {
    x.raw() as f32 / 65536.0
}

const BLANK: PartBox = PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};

/// Every box's middle, relative to where the record stands.
fn pose(w: &World, l: &world::Live, dressed: bool) -> Vec<[f32; 3]> {
    let mut boxes = [BLANK; MAX_PARTS];
    let n = world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    if dressed {
        fall(l, &w.terrain(), &mut boxes[..n]);
    }
    let at = l.pos();
    boxes[..n]
        .iter()
        .map(|b| {
            [
                f(b.centre.x) - f(at.x),
                f(b.centre.y) - f(at.y),
                f(b.centre.z) - f(at.z),
            ]
        })
        .collect()
}

fn gap(a: &[[f32; 3]], b: &[[f32; 3]]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(p, q)| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>().sqrt())
        .fold(0.0, f32::max)
}

fn awake(kind: usize) -> (World, usize) {
    let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
    }
    let slot = w.bred.slot_of(kind).expect("awake");
    (w, slot)
}

#[test]
fn a_thrown_pose_is_continuous_and_ends_exactly_standing() {
    let mut thrown_kinds = 0;
    for kind in [22usize, 17, 13, 21] {
        let (mut w, slot) = awake(kind);
        let m = sim::moves::get(Class::Champion, sim::moves::champion::HAMMER_GROUND);
        let from = w.bred.live[slot]
            .pos()
            .sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
        if !w.bred.throw(slot, from, m.knockback, m.launch, m.hitstun) {
            continue;
        }
        thrown_kinds += 1;
        let strength = w.bred.live[slot].tumble_strength();
        let (mut last, mut was): (Option<Vec<[f32; 3]>>, Option<Tumble>) = (None, None);
        let mut first_floor = None;
        let mut biggest: f32 = 0.0;
        for _ in 0..600 {
            let l = w.bred.live[slot];
            let Some(now) = l.tumble() else { break };
            if let (Tumble::Floor(left), None) = (now, first_floor) {
                first_floor = Some(left);
            }
            let at = pose(&w, &l, true);
            if let Some(before) = &last {
                let step = gap(before, &at);
                let edge =
                    was.is_some_and(|p| std::mem::discriminant(&p) != std::mem::discriminant(&now));
                // An edge between phases moves no more than a frame inside one.
                assert!(
                    step < 0.25,
                    "kind {kind}: {was:?} -> {now:?} moved {step} m"
                );
                if edge {
                    assert!(
                        step < 0.12,
                        "kind {kind}: {was:?} -> {now:?} popped {step} m"
                    );
                }
                biggest = biggest.max(step);
            }
            last = Some(at);
            was = Some(now);
            w.advance([Input::default(); 2]);
        }
        // The view's lying window is the simulation's.
        assert_eq!(
            first_floor.map(f32::from),
            Some(lying_frames(strength)),
            "kind {kind}"
        );
        assert_eq!(rising_frames(), oven::scalar(Scalar::ImpactRise) as f32);
        // Back up: the last frame of the rise leads to an ordinary creature
        // with nothing to add, and the record's end is exactly standing.
        let l = w.bred.live[slot];
        assert_eq!(l.act, 0, "kind {kind} never got up");
        let stood = pose(&w, &l, true);
        let plain = pose(&w, &l, false);
        assert!(gap(&stood, &plain) < 1e-4);
        let mut rising = l;
        (rising.act, rising.index, rising.act_a) = (THROWN, 3, 0);
        let end = pose(&w, &rising, true);
        assert!(
            gap(&end, &plain) < 2e-3,
            "kind {kind}: rise ends {} off",
            gap(&end, &plain)
        );
        let mut lands = l;
        (lands.act, lands.index, lands.act_a) =
            (THROWN, strength << 2 | 2, lying_frames(strength) as i16);
        let start = pose(&w, &lands, true);
        assert!(
            gap(&start, &plain) < 2e-3,
            "kind {kind}: floor starts {} off",
            gap(&start, &plain)
        );
        println!("kind {kind}: biggest step {biggest:.3} m");
    }
    assert!(
        thrown_kinds >= 2,
        "only {thrown_kinds} kinds could be thrown"
    );
}

/// Lying, it is the death's lay-down, but whole and alive: with its health,
/// its parts, and not a death (`died` is none).
#[test]
fn lying_thrown_is_laid_down_and_alive() {
    let (mut w, slot) = awake(22);
    let m = sim::moves::get(Class::Champion, sim::moves::champion::HAMMER_GROUND);
    let from = w.bred.live[slot]
        .pos()
        .sub(V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO));
    assert!(w.bred.throw(slot, from, m.knockback, m.launch, m.hitstun));
    let standing = pose(&w, &w.bred.live[slot], false);
    for _ in 0..600 {
        w.advance([Input::default(); 2]);
        let l = w.bred.live[slot];
        if matches!(l.tumble(), Some(Tumble::Floor(n)) if n < 10) {
            let lying = pose(&w, &l, true);
            assert_eq!(lying.len(), standing.len());
            assert!(l.alive() && l.died().is_none());
            assert!(gap(&lying, &standing) > 0.2, "it did not lie down");
            return;
        }
    }
    panic!("never lay");
}

//! **The first hunt's animal reads as spent** while it takes full damage
//! in recovery, and at no other time; no other creature is posed by it.

use sim::beast::MAX_PARTS;
use sim::breed::homes::{FIRST_HUNT, FIRST_HUNT_MARK, TEACHER};
use sim::breed::world::{self, Live, PartBox};
use sim::{Class, Fx, Input, V3, World};

const BLANK: PartBox = PartBox {
    centre: V3::ZERO,
    axes: [V3::ZERO; 3],
    half: V3::ZERO,
    name: "",
};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// The drawn boxes of a record, as the simulation poses them and as the
/// spent pose leaves them.
fn posed(w: &World, l: &Live) -> (Vec<PartBox>, Vec<PartBox>) {
    let mut boxes = [BLANK; MAX_PARTS];
    let n = world::unspent_boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let stood = boxes[..n].to_vec();
    assert_eq!(
        world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes),
        n
    );
    (stood, boxes[..n].to_vec())
}

fn head(boxes: &[PartBox]) -> f32 {
    f(boxes
        .iter()
        .find(|b| b.name == "head")
        .expect("a head")
        .centre
        .y)
}

fn same(a: &[PartBox], b: &[PartBox]) -> bool {
    a.iter()
        .zip(b)
        .all(|(a, b)| a.centre == b.centre && a.axes == b.axes && a.half == b.half)
}

#[test]
fn only_the_full_damage_window_drops_the_frill() {
    let mut w = World::first_hunt([Class::Champion]);
    let (x, z) = FIRST_HUNT_MARK;
    let at = |w: &World| {
        let t = w.terrain();
        let (x, z) = (Fx::from_int(x), Fx::from_int(z + 4));
        V3::new(x, t.floor_below(t.over_the_lower(x, z)), z)
    };
    let (mut rests, mut deep, mut up, mut guarded_pause) = (0, 0, 0, 0);
    let kit = world::moves_of(FIRST_HUNT).0;
    // At close range a slow forward turn once became an endless circle.
    // A planted turn should lead to a fresh tell long before pursuit expires.
    let mut circling = 0;
    for _ in 0..3000 {
        w.players[0].health = 1000;
        w.players[0].pos = at(&w);
        w.advance([Input::default()]);
        let Some(s) = w.bred.slot_of(FIRST_HUNT) else {
            continue;
        };
        let l = w.bred.live[s];
        if l.act == 1
            && l.brain.rest == 0
            && l.brain.pursuit.chasing()
            && sim::math::wide_flat_dist(w.players[0].pos, world::stands(&l)) < Fx::from_int(2)
        {
            circling += 1;
            assert!(
                circling < 180,
                "three seconds circling in reach at frame {}",
                w.frame
            );
        } else {
            circling = 0;
        }
        if l.act == 3 {
            let m = kit[l.index as usize].unwrap();
            let tick = i32::from(l.act_a);
            if (m.startup..m.startup + m.active).contains(&tick) {
                assert_eq!(view::hits::recoil(&l, 0.0), 0.0);
                assert_eq!(view::hits::recoil(&l, 4.0), 0.0);
            } else if tick == m.startup + m.active {
                assert_eq!(view::hits::recoil(&l, 1.0), 0.0);
                assert_eq!(view::hits::recoil(&l, 0.8), 1.0);
            }
        }
        let recovering = l.act == 3
            && kit[l.index as usize].is_some_and(|m| i32::from(l.act_a) >= m.startup + m.active);
        if l.act != 3 && l.brain.rest > 0 {
            guarded_pause += 1;
        }
        let (stood, drawn) = posed(&w, &l);
        let cue = world::spent_cue(&l);
        assert_eq!(cue.is_some(), recovering, "{cue:?} {l:?}");
        // Test the blow against a copy so the next pose is still the live fight.
        let mut struck = w.bred;
        assert_eq!(struck.hurt(s, 100) == 100, cue.is_some(), "{l:?}");
        if !recovering {
            assert!(same(&stood, &drawn), "posed under guard");
            continue;
        }
        let cue = cue.expect("recovering");
        let left = f32::from(cue.left);
        if f32::from(cue.since) >= sim::tuning::first_sag() as f32
            && left >= sim::tuning::first_gather() as f32
        {
            assert!(head(&stood) - head(&drawn) > 0.4, "its head is up: {cue:?}");
            deep += 1;
        } else if left < sim::tuning::first_gather() as f32 * 0.2 {
            // Gathering: its head is up off the ground, though its trunk
            // is still coming up under it.
            assert!(head(&stood) - head(&drawn) < 0.3, "{cue:?}");
            up += 1;
        }
        rests += 1;
    }
    println!(
        "{rests} frames of recovery, {deep} slack, {up} with the head back up, {guarded_pause} guarded"
    );
    assert!(rests > 400 && deep > 200 && up > 0 && guarded_pause > 400);
}

#[test]
fn the_caverns_teacher_is_drawn_as_it_was() {
    let mut w = World::bred_hunt([Class::Champion], TEACHER, 3);
    let mut resting = 0;
    for _ in 0..3000 {
        w.players[0].health = 1000;
        w.advance([Input::default()]);
        let Some(s) = w.bred.slot_of(TEACHER) else {
            continue;
        };
        let l = w.bred.live[s];
        resting += world::light_spent(&l) as u32;
        assert_eq!(world::spent_cue(&l), None);
        let (stood, drawn) = posed(&w, &l);
        assert!(same(&stood, &drawn));
    }
    assert!(resting > 0, "it never rested from a flash");
}

#[test]
fn each_move_has_a_readable_hold_and_closes_before_idle() {
    let kit = world::moves_of(FIRST_HUNT).0;
    for (i, slot) in kit.iter().enumerate() {
        let Some(spec) = slot else { continue };
        let mut l = Live {
            kind: FIRST_HUNT as u8,
            health: 100,
            act: 3,
            index: i as u8,
            ..Live::EMPTY
        };
        let mut low = 0;
        for tick in -1..spec.recovery {
            l.act_a = (spec.startup + spec.active + tick) as i16;
            if tick < 0 {
                assert!(world::spent_cue(&l).is_none());
                continue;
            }
            let cue = world::spent_cue(&l).unwrap();
            assert_eq!(i32::from(cue.since), tick);
            assert_eq!(i32::from(cue.left), spec.recovery - tick);
            let (body, head) = view::wild::slackness(cue);
            if spec.kind == sim::breed::build::MoveKind::Charge && cue.left == 7 {
                assert!(head > 0.99, "frill already up on the third cut");
            }
            low += usize::from(head > 0.99 && body > 0.99);
            if tick > 0 {
                // A deep bow on a flat pitch should leave a muzzle to hit.
                // Check the corners as well as the bone centres.
                let mut boxes = [BLANK; MAX_PARTS];
                let n = world::boxes(&l, tick, V3::ZERO, &mut boxes);
                let mut muzzle = false;
                for b in &boxes[..n] {
                    if !matches!(b.name, "horn" | "jaw" | "head" | "head, muzzle" | "frill") {
                        continue;
                    }
                    muzzle |= b.name == "head, muzzle";
                    let reach = b.axes[0]
                        .y
                        .abs()
                        .mul(b.half.x)
                        .add(b.axes[1].y.abs().mul(b.half.y))
                        .add(b.axes[2].y.abs().mul(b.half.z));
                    let bottom = b.centre.y.sub(reach);
                    assert!(
                        bottom >= l.pos().y,
                        "{:?} +{tick}: {} at {bottom:?}",
                        spec.kind,
                        b.name
                    );
                }
                assert!(muzzle);
            }
            if tick == spec.recovery - 1 {
                assert!(head < 0.01 && body < 0.03);
            }
        }
        assert!(low >= 8, "{:?} held for only {low} frames", spec.kind);
        l.act = 0;
        l.brain.rest = 150;
        l.brain.last = i as u8;
        assert!(world::spent_cue(&l).is_none());
    }
}

#[test]
fn glancing_cut_uses_the_plate_before_contact_even_if_drawn_late() {
    let mut w = World::first_hunt([Class::Champion]);
    let (x, z) = FIRST_HUNT_MARK;
    let (x, z) = (Fx::from_int(x), Fx::from_int(z + 4));
    for _ in 0..600 {
        w.players[0].pos = w.terrain().over_the_lower(x, z);
        w.players[0].pos.y = w.terrain().floor_below(w.players[0].pos);
        w.advance([Input::default()]);
        let Some(s) = w.bred.slot_of(FIRST_HUNT) else {
            continue;
        };
        let Some(cue) = world::spent_cue(&w.bred.live[s]) else {
            continue;
        };
        if cue.since != 0 {
            continue;
        }
        let mut hits = view::hits::Hits::default();
        let slot = view::bars::BRED_AT + s;
        // Same two poses either side of release. Compare strikes of
        // equal size so the sign can never be inferred from damage.
        w.bred.live[s].act_a -= 1;
        assert!(!world::open(&w.bred.live[s]));
        hits.frame(&w, 0, 100);
        let chip = w.bred.hurt(s, 12);
        assert!((1..12).contains(&chip));
        w.bred.live[s].act_a += 1;
        w.frame += 1;
        hits.frame(&w, 0, 100);
        w.frame += 1;
        hits.frame(&w, 0, 100);
        let hit = hits.struck(slot).unwrap();
        assert!(hit.glanced && hit.ago == 1);
        assert_eq!(w.bred.hurt(s, chip), chip);
        w.frame += 1;
        hits.frame(&w, 0, 100);
        let hit = hits.struck(slot).unwrap();
        assert!(!hit.glanced && hit.ago == 0);
        return;
    }
    panic!("never saw the start of recovery");
}

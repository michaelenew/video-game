//! **The first hunt's animal reads as spent** for the whole of its rest after
//! a move, and at no other time; no other creature is posed by it.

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
    let n = world::boxes(l, w.frame as i32, w.map_origin(), &mut boxes);
    let stood = boxes[..n].to_vec();
    view::wild::spent(l, &mut boxes[..n]);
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
fn spent_for_the_whole_rest_and_never_outside_it() {
    let mut w = World::first_hunt([Class::Champion]);
    let (x, z) = FIRST_HUNT_MARK;
    let at = |w: &World| {
        let t = w.terrain();
        let (x, z) = (Fx::from_int(x), Fx::from_int(z + 4));
        V3::new(x, t.floor_below(t.over_the_lower(x, z)), z)
    };
    // Its rest is from the last frame of the flash to the brain's own end of
    // it, worked out here from the record.
    let (mut flashed, mut rests, mut deep, mut up) = (false, 0, 0, 0);
    let kit = world::moves_of(FIRST_HUNT).0;
    for _ in 0..3000 {
        w.players[0].health = 1000;
        w.players[0].pos = at(&w);
        w.advance([Input::default()]);
        let Some(s) = w.bred.slot_of(FIRST_HUNT) else {
            continue;
        };
        let l = w.bred.live[s];
        let gathering = l.act == 3
            && kit[l.index as usize].is_some_and(|m| i32::from(l.act_a) < m.startup + m.active);
        if gathering {
            flashed = true;
        }
        let resting = flashed && !gathering && l.brain.rest > 0;
        let (stood, drawn) = posed(&w, &l);
        let cue = world::spent_cue(&l);
        assert_eq!(cue.is_some(), resting, "{cue:?} {l:?}");
        if !resting {
            assert!(same(&stood, &drawn), "posed outside its rest");
            continue;
        }
        let cue = cue.expect("resting");
        let left = f32::from(cue.left);
        if f32::from(cue.since) >= view::wild::SAG && left >= view::wild::GATHER {
            assert!(head(&stood) - head(&drawn) > 0.4, "its head is up: {cue:?}");
            deep += 1;
        } else if left < view::wild::GATHER * 0.4 {
            // Gathering: its head is up off the ground, though its trunk
            // is still coming up under it.
            assert!(head(&stood) - head(&drawn) < 0.3, "{cue:?}");
            up += 1;
        }
        rests += 1;
    }
    println!("{rests} frames of rest, {deep} slack, {up} with the head back up");
    assert!(rests > 400 && deep > 300 && up > 0);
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

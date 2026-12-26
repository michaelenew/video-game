//! **A dead bred creature falls** (`view::wild::fall`): from standing to lying
//! on its side on the ground, never through it, smoothly, and stays there.

use sim::beast::MAX_PARTS;
use sim::breed::place::Place;
use sim::breed::world::{self, KINDS, PartBox};
use sim::{Class, Fx, Input, V3, World};
use view::wild::{fall, trunk_box};

fn f(x: Fx) -> f32 {
    x.raw() as f32 / 65536.0
}

fn span(boxes: &[PartBox]) -> (f32, f32) {
    boxes.iter().fold((f32::MAX, f32::MIN), |(lo, hi), b| {
        let r = f(b.axes[0].y).abs() * f(b.half.x)
            + f(b.axes[1].y).abs() * f(b.half.y)
            + f(b.axes[2].y).abs() * f(b.half.z);
        (lo.min(f(b.centre.y) - r), hi.max(f(b.centre.y) + r))
    })
}

#[test]
fn every_kind_falls_on_to_its_side_and_lies_on_the_ground() {
    let blank = PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut lower = 0;
    for kind in 0..KINDS {
        if world::is_swarm(kind) {
            continue;
        }
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        let slot = w.bred.slot_of(kind).expect("awake");
        w.bred.hurt(slot, 100_000);
        let mut boxes = [blank; MAX_PARTS];
        let mut last: Option<Vec<[f32; 3]>> = None;
        let (mut stood, mut lay) = (0.0, 0.0);
        for n in 0..240 {
            let ground = w.terrain();
            let l = w.bred.live[slot];
            let count = world::boxes(&l, w.frame as i32, w.map_origin(), &mut boxes);
            let upright = span(&boxes[..count]);
            fall(&l, &ground, &mut boxes[..count]);
            let (lo, hi) = span(&boxes[..count]);
            if n == 0 {
                stood = upright.1 - upright.0;
                assert!((lo - upright.0).abs() < 0.02 && (hi - upright.1).abs() < 0.02);
            }
            // Never lower than it stood, or than the ground under it.
            let under = f(ground.floor_below(l.pos()));
            assert!(lo > upright.0.min(under) - 0.05, "kind {kind} at {n}: {lo}");
            let at: Vec<[f32; 3]> = boxes[..count]
                .iter()
                .map(|b| [f(b.centre.x), f(b.centre.y), f(b.centre.z)])
                .collect();
            if let Some(was) = &last {
                let step = was
                    .iter()
                    .zip(&at)
                    .map(|(a, b)| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt())
                    .fold(0.0, f32::max);
                for (i, (a, b)) in was.iter().zip(&at).enumerate() {
                    let d = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
                    if d > 0.55 {
                        println!("JUMP {kind} {n} {} {a:?} {b:?}", boxes[i].name);
                    }
                }
                assert!(step < 0.6, "kind {kind} at {n}: a part jumped {step} m");
            }
            last = Some(at);
            lay = hi - lo;
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
        }
        let ground = w.terrain();
        let l = w.bred.live[slot];
        let water = ground
            .water_column(sim::atlas::lower_land(l.pos().x, l.pos().z))
            .map(|(top, bed)| (f(top), f(bed)));
        println!(
            "U{kind:02}: stood {stood:.2} m, lies {lay:.2} m, water {water:?} at {:.2}",
            f(l.pos().y)
        );
        lower += u32::from(lay < stood * 0.95);
    }
    println!("{lower} lie lower than they stood");
    assert!(lower >= 24, "{lower} lie lower than they stood");
}

/// How much of its height over the floor the trunk, and the head, must have
/// come down by the eighth frame after the blow, to be seen at eleven metres.
const TRUNK_BY_8: f32 = 0.1;

/// The kinds with a grown body (`game::bredskin::BAKED`).
const BAKED: [usize; 6] = [4, 7, 17, 24, 29, 31];

/// **A dying body only ever comes down.** No box of the trunk rises from one
/// frame to the next, but for the short bounce as it lands; the trunk ends on
/// the floor, the head with it; the buckle is seen by the eighth frame; and no
/// box changes its size.
#[test]
fn a_dying_body_only_comes_down() {
    let blank = PartBox {
        centre: V3::ZERO,
        axes: [V3::ZERO; 3],
        half: V3::ZERO,
        name: "",
    };
    let mut wrong = Vec::new();
    for kind in BAKED {
        let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        let slot = w.bred.slot_of(kind).expect("awake");
        w.bred.hurt(slot, 100_000);
        let mut boxes = [blank; MAX_PARTS];
        let mut standing = [blank; MAX_PARTS];
        let mut was = [0.0f32; MAX_PARTS];
        // How far each has come down in all, and risen since it was lowest.
        let mut lowest = [f32::MAX; MAX_PARTS];
        let (mut moved, mut of, mut nod, mut head_of) = (0.0f32, 0.0, 0.0, 0.0);
        let (mut floor, mut n, mut swims) = (0.0, 0, false);
        for frame in 0..400 {
            let ground = w.terrain();
            let l = w.bred.live[slot];
            n = world::boxes(&l, w.frame as i32, w.map_origin(), &mut boxes);
            standing = boxes;
            if frame == 0 {
                floor = span(&boxes[..n]).0;
                swims = ground
                    .water_column(sim::atlas::lower_land(l.pos().x, l.pos().z))
                    .is_some_and(|(top, _)| f(top) > (floor + span(&boxes[..n]).1) * 0.5);
                for i in 0..n {
                    was[i] = f(boxes[i].centre.y);
                }
            }
            fall(&l, &ground, &mut boxes[..n]);
            for i in 0..n {
                assert_eq!(
                    boxes[i].half, standing[i].half,
                    "kind {kind}: a box squashed"
                );
                let y = f(boxes[i].centre.y);
                if l.died() == Some(8) && trunk_box(boxes[i].name) {
                    moved += f(standing[i].centre.y) - y;
                    of += f(standing[i].centre.y) - floor;
                }
                if l.died() == Some(8) && boxes[i].name == "head" {
                    nod = f(standing[i].centre.y) - y;
                    head_of = f(standing[i].centre.y) - floor;
                }
                if !swims && trunk_box(boxes[i].name) {
                    let fallen = f(standing[i].centre.y) - lowest[i].min(y);
                    lowest[i] = lowest[i].min(y);
                    if y - lowest[i] > 0.07 * fallen + 0.02 {
                        wrong.push(format!(
                            "kind {kind} frame {frame}: {} rose {:.2} m of {fallen:.2}",
                            boxes[i].name,
                            y - lowest[i]
                        ));
                    }
                }
            }
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
        }
        let trunk_low = (0..n)
            .filter(|&i| trunk_box(boxes[i].name))
            .map(|i| span(&boxes[i..=i]).0)
            .fold(f32::MAX, f32::min);
        let head_low = (0..n)
            .filter(|&i| boxes[i].name.starts_with("head"))
            .map(|i| span(&boxes[i..=i]).0)
            .fold(f32::MAX, f32::min);
        let (sunk, nodded) = (moved / of.max(0.01), nod / head_of.max(0.01));
        println!(
            "U{kind:02}: by frame 8 the trunk is down {sunk:.2} of its height, the head {nodded:.2}"
        );
        println!(
            "U{kind:02}: swims {swims}, trunk {:.2} and head {:.2} over the floor,  sunk {sunk:.2} by frame 8",
            trunk_low - floor,
            head_low - floor
        );
        if !swims && (sunk < TRUNK_BY_8 || nodded < TRUNK_BY_8) {
            wrong.push(format!(
                "kind {kind}: by frame 8 the trunk is down {sunk:.2} of its height and the head {nodded:.2}"
            ));
        }
        if !swims && (trunk_low - floor).abs() > 0.06 {
            wrong.push(format!(
                "kind {kind}: its trunk lies {:.2} m off the floor",
                trunk_low - floor
            ));
        }
        let _ = standing;
    }
    wrong.truncate(30);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

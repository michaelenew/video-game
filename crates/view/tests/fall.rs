//! **A dead bred creature falls** (`view::wild::fall`): from standing to lying
//! on its side on the ground, never through it, smoothly, and stays there.

use sim::beast::MAX_PARTS;
use sim::breed::world::{self, KINDS, PartBox};
use sim::{Class, Fx, Input, V3, World};
use view::wild::fall;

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
                assert!(step < 0.6, "kind {kind} at {n}: a part jumped {step} m");
            }
            last = Some(at);
            lay = hi - lo;
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
        }
        println!("U{kind:02}: stood {stood:.2} m, lies {lay:.2} m");
        lower += u32::from(lay < stood * 0.95);
    }
    // Some are as wide as they are tall and lie as high as they stood.
    assert!(lower >= 12, "{lower} lie lower than they stood");
}

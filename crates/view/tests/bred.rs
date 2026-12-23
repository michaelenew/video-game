//! A bred creature's joints (`view::bred`): they carry a box onto where it is
//! now, and a frame of four bodies never touches the heap.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::beast::MAX_PARTS;
use sim::breed::world::{self, LIVE, Live, PartBox};
use view::bred::{Frame, Joint, carried, grid};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const BLANK: PartBox = PartBox {
    centre: sim::V3::ZERO,
    axes: [sim::V3::ZERO; 3],
    half: sim::V3::ZERO,
    name: "",
};

fn standing(kind: usize, facing: i16) -> Live {
    Live {
        kind: kind as u8,
        health: 100,
        facing,
        x: 5 << 16,
        z: -(7 << 16),
        ..Live::EMPTY
    }
}

/// A joint carries every corner of its box at rest to the same corner of the
/// box now.
#[test]
fn a_joint_carries_its_box_to_where_it_is() {
    let origin = sim::V3::ZERO;
    for kind in [0, 3, 7] {
        let (mut rest, mut now) = ([BLANK; MAX_PARTS], [BLANK; MAX_PARTS]);
        let n = world::boxes(&standing(kind, 0), 0, origin, &mut rest);
        assert_eq!(
            n,
            world::boxes(&standing(kind, 21_000), 40, origin, &mut now)
        );
        for i in 0..n {
            let (Some(a), Some(b)) = (Frame::of(&rest[i]), Frame::of(&now[i])) else {
                continue;
            };
            let joint: Joint = b.joint(&a);
            for c in 0..8 {
                let corner = |f: &Frame| -> [f32; 3] {
                    std::array::from_fn(|k| {
                        f.at[k]
                            + (0..3)
                                .map(|j| {
                                    let s = if c & (1 << j) == 0 { -1.0 } else { 1.0 };
                                    f.turn[j][k] * f.half[j] * s
                                })
                                .sum::<f32>()
                    })
                };
                let got = carried(&joint, &a, corner(&a));
                let want = corner(&b);
                for k in 0..3 {
                    assert!(
                        (got[k] - want[k]).abs() < 2e-2,
                        "kind {kind} part {i}: {got:?} for {want:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn four_bred_bodies_posed_never_touch_the_heap() {
    let origin = sim::V3::ZERO;
    // Built here, as the place does when it is stocked.
    world::warm();
    let mut rest = [[BLANK; MAX_PARTS]; LIVE];
    for (slot, r) in rest.iter_mut().enumerate() {
        world::boxes(&standing(slot * 3, 0), 0, origin, r);
    }
    let before = ALLOCATIONS.with(Cell::get);
    let mut sum = 0.0f32;
    let mut lod = [0; LIVE];
    for frame in 0..300 {
        for slot in 0..LIVE {
            let mut now = [BLANK; MAX_PARTS];
            let live = standing(slot * 3, (frame * 97) as i16);
            let n = world::boxes(&live, frame, origin, &mut now);
            lod[slot] = grid(lod[slot], frame as f32 * 0.3, 6.0);
            for i in 0..n {
                if let (Some(a), Some(b)) = (Frame::of(&rest[slot][i]), Frame::of(&now[i])) {
                    sum += b.joint(&a).turn[3];
                }
            }
        }
    }
    let after = ALLOCATIONS.with(Cell::get);
    assert!(sum.is_finite());
    assert_eq!(after - before, 0, "posing bred bodies went to the heap");
}

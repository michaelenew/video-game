//! The wounded hunter's thread (`view::thread`): writing a mark touches no
//! heap, thirty-two at once are spread over frames, and a change of the
//! world's frame leaves every mark where it was on the map.

use sim::arena::ArenaId;
use sim::underfall::trail::{Kind, MARKS, Mark, marks};
use sim::{Fx, V3, World};
use view::thread::{self, BUILDS_A_FRAME, Ground, Pool, VERTS};

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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

fn arrive(arena: ArenaId) -> World {
    World::arrive(
        [sim::Class::Champion; 2],
        sim::valley::Journey::default(),
        arena,
        None,
        1,
    )
}

/// Lay the `i`th mark of a walk four metres a step from player one.
fn lay(w: &mut World, i: usize) {
    let at = w.players[0]
        .pos
        .add(V3::new(Fx::from_int(4 * i as i32), Fx::ZERO, Fx::ZERO));
    let kind = if i % 2 == 0 { Kind::Blood } else { Kind::Drag };
    w.trail
        .lay(kind, at, Fx::ZERO, Fx::ratio(6 + 6 * (i % 2) as i32, 10));
}

/// The renderer's mesh buffers, made once.
struct Buffers {
    at: [[f32; 3]; VERTS],
    normal: [[f32; 3]; VERTS],
    colour: [[f32; 4]; VERTS],
}

/// One frame of the renderer's own work: how many marks were written, and
/// how many of those were new.
fn frame(w: &World, pool: &mut Pool, buffers: &mut Buffers) -> (usize, usize) {
    let mut held: [Option<Mark>; MARKS] = [None; MARKS];
    let mut n = 0;
    for (into, mark) in held.iter_mut().zip(marks(w)) {
        *into = Some(mark);
        n += 1;
    }
    let (mut written, mut new) = (0, 0);
    for step in pool.step(&held, n).into_iter().flatten() {
        let (mut base, mut wet) = (0.0, false);
        if let Some(h) = pool.held(step.slot) {
            (base, wet) = (h.base, h.wet);
        }
        if step.shape {
            let ground = Ground::under(w, &step.mark, |_| true);
            let [x, z] = thread::place(&step.mark);
            base = ground.at(x, z).0;
            wet = ground.water.is_some();
            thread::write(
                &step.mark,
                &ground,
                base,
                &mut buffers.at,
                &mut buffers.normal,
            );
            new += 1;
        }
        thread::dye(&step.mark, wet, step.age, &mut buffers.colour, |_, _| {
            [1.0; 4]
        });
        pool.done(step, base, wet);
        written += 1;
    }
    for (i, mark) in held.iter().take(n).enumerate() {
        if let Some(mark) = mark {
            std::hint::black_box(thread::press(mark, thread::age(i, n)));
        }
    }
    (written, new)
}

fn buffers() -> Buffers {
    Buffers {
        at: [[0.0; 3]; VERTS],
        normal: [[0.0; 3]; VERTS],
        colour: [[0.0; 4]; VERTS],
    }
}

#[test]
fn marks_appearing_ageing_and_all_at_once_allocate_nothing() {
    let mut w = arrive(ArenaId::UNDERFALL);
    let mut buffers = buffers();
    let mut pool = Pool::default();
    // What is built on first asking is built at load, not mid-fight.
    lay(&mut w, 0);
    let first = marks(&w).next().expect("a mark");
    let _ = Ground::under(&w, &first, |_| true).at(0.0, 0.0);
    frame(&w, &mut Pool::default(), &mut buffers);

    let before = ALLOCATIONS.with(Cell::get);
    // One appears; then each new one ages those before it.
    for i in 1..20 {
        lay(&mut w, i);
        let (written, new) = frame(&w, &mut pool, &mut buffers);
        assert!(written >= 1 && new >= 1 && written <= BUILDS_A_FRAME);
    }
    while frame(&w, &mut pool, &mut buffers).0 > 0 {}
    // All thirty-two at once, as a restart or a crossing brings them.
    for i in 20..MARKS {
        lay(&mut w, i);
    }
    let mut pool = Pool::default();
    let (mut frames, mut new) = (0, 0);
    loop {
        let (written, built) = frame(&w, &mut pool, &mut buffers);
        assert!(written <= BUILDS_A_FRAME);
        if written == 0 {
            break;
        }
        frames += 1;
        new += built;
    }
    assert_eq!((frames, new), (MARKS.div_ceil(BUILDS_A_FRAME), MARKS));
    // And the ring turning: the oldest dropped, the rest aged.
    lay(&mut w, MARKS);
    let (written, new) = frame(&w, &mut pool, &mut buffers);
    assert!(new == 1 && written > 1);
    assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
}

#[test]
fn a_change_of_frame_leaves_every_drawn_mark_where_it_was_on_the_map() {
    let atlas = sim::atlas::valley();
    let bank = atlas.placed(ArenaId::BANK).unwrap().at;
    let range = sim::valley::ranges::RANGES
        .iter()
        .find(|r| r.name == "Hillside")
        .unwrap()
        .arena;
    let den = atlas.placed(range).unwrap().at;
    assert!(bank != den, "two frames");
    let mut w = arrive(ArenaId::BANK);
    for i in 0..5 {
        lay(&mut w, i);
    }
    let mut buffers = buffers();
    let mut pool = Pool::default();
    while frame(&w, &mut pool, &mut buffers).0 > 0 {}
    let on_the_map = |w: &World, pool: &Pool| {
        let o = w.map_origin();
        let origin = [
            o.x.to_f32_for_render(),
            o.y.to_f32_for_render(),
            o.z.to_f32_for_render(),
        ];
        std::array::from_fn::<_, MARKS, _>(|s| {
            pool.held(s).map(|h| {
                let at = thread::drawn(&h.mark, h.base, origin);
                std::array::from_fn::<_, 3, _>(|i| at[i] + origin[i])
            })
        })
    };
    let before = on_the_map(&w, &pool);
    let origin = w.map_origin();

    w.shift(bank.sub(den));
    w.arena = range;
    assert!(w.map_origin() != origin, "the frame did not change");
    let (written, _) = frame(&w, &mut pool, &mut buffers);
    assert_eq!(written, 0, "a mark was written again after a crossing");
    let after = on_the_map(&w, &pool);
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a.is_some(), b.is_some());
        if let (Some(a), Some(b)) = (a, b) {
            assert!((0..3).all(|i| (a[i] - b[i]).abs() < 0.005), "{a:?} {b:?}");
        }
    }
}

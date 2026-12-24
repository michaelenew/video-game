//! **The Brackenmaw's pose keeps its promises** (`view::brackenmaw`): it is a
//! function of the monster and nothing else, a wind-up lifts the fan, a dead
//! body lies low, and posing it touches the heap not once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::Fx;
use sim::beast::Rig;
use sim::family::hound::b;
use sim::monster::{Doing, Monster};
use sim::species::SpeciesId;
use view::brackenmaw as bm;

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

fn monster() -> Monster {
    let mut m = Monster::new(SpeciesId::BRACKENMAW);
    m.own[0] = 1;
    m
}

fn top(m: &Monster) -> f32 {
    let sp = m.sp();
    let rig = Rig::build(sp, sim::V3::ZERO, Fx::ZERO, &bm::pose(m));
    let mut top = f32::MIN;
    for part in 0..sp.parts.len() {
        let s = sp.shape(part);
        for y in [s.min.y, s.max.y] {
            let w = rig.part_to_world(part, sim::V3::new(s.min.x, y, s.min.z));
            top = top.max(w.y.to_f32_for_render());
        }
    }
    top
}

#[test]
fn a_pose_is_a_function_of_its_monster() {
    let mut m = monster();
    m.speed = Fx::from_int(3);
    m.stride = 12345;
    m.beat = 777;
    assert_eq!(bm::pose(&m), bm::pose(&m));
}

#[test]
fn the_end_of_a_wind_up_has_the_fan_further_forward_than_its_start() {
    let kind = sim::species::brackenmaw::SNAP;
    let startup = monster().sp().attack(kind).startup;
    let at = |left: u16| {
        let mut m = monster();
        m.doing = Doing::Startup { kind, left };
        let c = bm::cue(&m);
        bm::pose_of(sim::beast::Pose::rest(b::COUNT), &c).bone[b::FAN]
            .x
            .raw()
    };
    assert!(at(1) > at(startup), "{} against {}", at(1), at(startup));
}

#[test]
fn a_dead_body_lies_lower_than_a_standing_one() {
    let stand = top(&monster());
    let mut dead = monster();
    dead.doing = Doing::Dead;
    // On the frame it dies it still stands, and it goes over from there.
    assert!(top(&dead) > stand * 0.95, "it was down at once");
    dead.brain.think_left = sim::monster::LAIN;
    assert!(
        top(&dead) < stand * 0.5,
        "dead {} standing {stand}",
        top(&dead)
    );
}

#[test]
fn posing_the_hunter_never_touches_the_heap() {
    let mut ms = Vec::new();
    for i in 0..8u16 {
        let mut m = monster();
        m.speed = Fx::from_int(i as i32);
        m.beat = i * 977;
        m.stride = i * 4000;
        if i % 3 == 1 {
            m.doing = Doing::Startup {
                kind: i as u8 % 8,
                left: 10,
            };
        }
        ms.push(m);
    }
    let before = ALLOCATIONS.with(Cell::get);
    let mut sum = 0.0f32;
    for frame in 0..300u16 {
        for m in &ms {
            let m = Monster {
                beat: m.beat.wrapping_add(frame),
                ..*m
            };
            let c = bm::cue(&m);
            let _ = bm::far(&c);
            let rig = Rig::build(m.sp(), sim::V3::ZERO, Fx::ZERO, &bm::pose(&m));
            sum += rig.bone[0].at.y.to_f32_for_render();
        }
    }
    let after = ALLOCATIONS.with(Cell::get);
    assert!(sum.is_finite());
    assert_eq!(after - before, 0, "posing the hunter went to the heap");
}

/// **The words the drawing reads the take by** (`cue` matches
/// `species::brackenmaw::looks`): drive every phase of the take and check
/// each string `cue` listens for is one the simulation really says, and means
/// what the drawing takes it to. Fails if the sim rewords one.
#[test]
fn the_words_the_cue_reads_are_the_words_the_sim_says() {
    let said = |phase: i32, frozen: bool| {
        let mut m = monster();
        m.own[3] = phase | if frozen { 1 << 11 } else { 0 };
        (sim::species::brackenmaw::looks(&m), bm::cue(&m))
    };
    // 1 stalk, 2 rush, 5 feed, 6 bluff: the take's own numbers.
    assert_eq!(said(1, true).0, Some("frozen flat"));
    assert!(said(1, true).1.flat, "frozen is flat to the ground");
    assert_eq!(said(2, false).0, Some("rushing"));
    assert!(said(2, false).1.loud, "the rush is loud");
    assert_eq!(said(5, false).0, Some("feeding"));
    assert!(said(5, false).1.flat, "feeding is flat");
    assert_eq!(said(6, false).0, Some("head up, facing you"));
    assert!(said(6, false).1.loud, "the bluff is loud");
    // And creeping is none of them.
    assert_eq!(said(1, false).0, Some("stalking low"));
    let creep = said(1, false).1;
    assert!(!creep.flat && !creep.loud);
}

//! **The Lakestilts' poses keep their promises** (`view::waders`): the head
//! is where the hit box says it is at both ends of a rise, an alert head is
//! the tallest thing at the lake and a bolting one the lowest, a pose is a
//! function of its cue and nothing else, and drawing a whole herd of them
//! touches the heap not once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sim::beast::Rig;
use sim::family::p;
use sim::math::V3;
use sim::species::lakestilts::Mood;
use view::waders::{self, Answer, Cue, Defence, Stage};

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

fn base(young: bool) -> Cue {
    Cue {
        young,
        mood: Mood::Calm,
        speed: 0.0,
        clock: 0.0,
        head: 1.0,
        flinch: 0.0,
        down: 0.0,
        sentinel: false,
        slot: 0,
        defence: Defence::NONE,
    }
}

/// The highest point of the head and its bill, metres over the floor.
fn crown(cue: &Cue) -> f32 {
    let (sp, _) = waders::of(cue.young);
    let rig = Rig::build(sp, V3::ZERO, sim::Fx::ZERO, &waders::pose(cue));
    let mut top = f32::MIN;
    for part in [p::HEAD, p::BILL] {
        let s = sp.shape(part);
        for x in [s.min.x, s.max.x] {
            for y in [s.min.y, s.max.y] {
                for z in [s.min.z, s.max.z] {
                    let w = rig.part_to_world(part, V3::new(x, y, z));
                    top = top.max(w.y.to_f32_for_render());
                }
            }
        }
    }
    top
}

#[test]
fn the_head_up_is_the_top_of_the_box_and_no_more() {
    // The box's own tops: an adult 3.6 m, a young one 1.8 m.
    for (young, box_top) in [(false, 3.6), (true, 1.8)] {
        for mood in [Mood::Calm, Mood::Uneasy, Mood::Alert] {
            let c = Cue {
                mood,
                ..base(young)
            };
            let up = crown(&c);
            assert!(
                up <= box_top + 0.05 && up >= box_top - 0.3,
                "young {young} {mood:?}: head up reaches {up:.2} m, the box is {box_top} m"
            );
        }
    }
}

#[test]
fn a_noticing_head_is_taller_than_a_resting_one_and_a_bolting_head_the_lowest() {
    for young in [false, true] {
        let calm = crown(&base(young));
        let alert = crown(&Cue {
            mood: Mood::Alert,
            ..base(young)
        });
        let bolt = crown(&Cue {
            mood: Mood::Bolting,
            speed: 8.0,
            ..base(young)
        });
        let drink = crown(&Cue {
            head: 0.0,
            ..base(young)
        });
        assert!(alert > calm, "alert {alert} calm {calm}");
        assert!(bolt < calm * 0.7, "a bolt runs low: {bolt} against {calm}");
        assert!(
            drink < bolt,
            "a drinking head is lowest: {drink} against {bolt}"
        );
    }
}

#[test]
fn a_pose_is_a_function_of_its_cue() {
    let cue = Cue {
        mood: Mood::Bolting,
        speed: 6.5,
        clock: 1234.5,
        flinch: 0.3,
        slot: 4,
        ..base(false)
    };
    assert_eq!(waders::pose(&cue), waders::pose(&cue));
    // And the clock's wrap at 65536 is a whole number of strides, so a body
    // that has been alive for eighteen minutes does not jump.
    let a = Cue {
        clock: 0.0,
        speed: 1.0,
        ..base(false)
    };
    let b = Cue {
        clock: 65536.0,
        ..a
    };
    assert_eq!(waders::pose(&a), waders::pose(&b));
}

#[test]
fn a_herd_posed_and_placed_never_touches_the_heap() {
    let cues: Vec<Cue> = (0..10)
        .map(|i| Cue {
            young: i >= 7,
            mood: [Mood::Calm, Mood::Uneasy, Mood::Alert, Mood::Bolting][i % 4],
            speed: i as f32,
            head: (i % 3) as f32 / 2.0,
            sentinel: i == 0,
            slot: i,
            ..base(false)
        })
        .collect();
    let before = ALLOCATIONS.with(Cell::get);
    let mut sum = 0.0f32;
    for frame in 0..600 {
        for cue in &cues {
            let cue = Cue {
                clock: frame as f32,
                ..*cue
            };
            let (sp, _) = waders::of(cue.young);
            let rig = Rig::build(sp, V3::ZERO, sim::Fx::ZERO, &waders::pose(&cue));
            sum += rig.bone[0].at.y.to_f32_for_render();
        }
    }
    let after = ALLOCATIONS.with(Cell::get);
    assert!(sum.is_finite());
    assert_eq!(after - before, 0, "posing a herd went to the heap");
}

#[test]
fn a_young_one_is_not_a_scaled_adult() {
    // A bigger head for its height, a shorter leg and a shorter neck, a
    // blunter bill: the proportions that say young from forty metres.
    let (_, adult) = waders::of(false);
    let (_, young) = waders::of(true);
    let (ac, yc) = (crown(&base(false)), crown(&base(true)));
    assert!(yc < ac * 0.55, "young {yc} against adult {ac}");
    let share = |n: i32, c: f32| n as f32 / (c * 100.0);
    assert!(share(young.head, yc) > share(adult.head, ac) * 1.25, "head");
    assert!(
        share(young.thigh + young.shank, yc) < share(adult.thigh + adult.shank, ac) * 0.95,
        "leg"
    );
    // The neck against the body it grows from.
    let long = |c: &sim::family::Cut| c.neck.iter().sum::<i32>() as f32 / c.body_len as f32;
    assert!(long(young) < long(adult) * 0.98, "neck");
    assert!(share(young.bill, yc) < share(adult.bill, ac) * 0.5, "bill");
}

#[test]
fn a_killed_bird_lies_at_range_too() {
    use waders::Far;
    for young in [false, true] {
        let c = Cue {
            down: 1.0,
            ..base(young)
        };
        assert_eq!(waders::far(&c), Far::Down);
        // And not when it only has its head down.
        let drinking = Cue {
            head: 0.0,
            ..base(young)
        };
        assert_eq!(waders::far(&drinking), Far::Drink);
    }
}

fn winding(answer: Answer, t: f32) -> Cue {
    Cue {
        defence: Defence {
            answer,
            stage: Stage::Wind,
            t,
            closing: false,
        },
        ..base(false)
    }
}

/// **A wind-up is a warning**: from the wind-up's first frame the pose differs
/// from the calm one, the full pose is reached well before the startup ends
/// and held to its last frame, and the blow and the recovery are not it.
#[test]
fn each_answers_wind_up_is_on_the_body_for_its_whole_startup() {
    for answer in [Answer::Kick, Answer::Jab, Answer::Charge] {
        let calm = waders::pose(&base(false));
        let early = waders::pose(&winding(answer, 0.3));
        let last = waders::pose(&winding(answer, 1.0));
        assert_ne!(
            calm, early,
            "{answer:?}: nothing shows by a third of the startup"
        );
        assert_eq!(
            early, last,
            "{answer:?}: the pose is held to the last frame"
        );
        let (w, thrust) = Defence {
            answer,
            stage: Stage::Wind,
            t: 1.0,
            closing: false,
        }
        .weights();
        assert!((w - 1.0).abs() < 1e-6 && thrust == 0.0);
        let (w_after, _) = Defence {
            answer,
            stage: Stage::Recover,
            t: 1.0,
            closing: false,
        }
        .weights();
        assert!(
            w_after < 1e-6,
            "{answer:?}: the recovery ends in the calm pose"
        );
    }
}

/// No wind-up draws a head above the box it is hit in.
#[test]
fn no_wind_up_lifts_the_head_past_the_box() {
    for answer in [Answer::Kick, Answer::Jab, Answer::Charge] {
        let up = crown(&winding(answer, 1.0));
        assert!(
            up <= 3.65,
            "{answer:?}: head at {up:.2} m, the box is 3.6 m"
        );
    }
}

/// The highest point of anything in the body, head, bill, legs and wings
/// included, metres over the floor.
fn top(cue: &Cue) -> f32 {
    let (sp, _) = waders::of(cue.young);
    let rig = Rig::build(sp, V3::ZERO, sim::Fx::ZERO, &waders::pose(cue));
    let mut top = f32::MIN;
    for part in 0..sp.parts.len() {
        let s = sp.shape(part);
        for x in [s.min.x, s.max.x] {
            for y in [s.min.y, s.max.y] {
                for z in [s.min.z, s.max.z] {
                    let w = rig.part_to_world(part, V3::new(x, y, z));
                    top = top.max(w.y.to_f32_for_render());
                }
            }
        }
    }
    top
}

/// **A young one the hunter has taken lies on the ground**: dead, nothing of
/// it stands -- head, bill, legs and wings all within a young one's own
/// body's depth of the floor -- whatever its mood was or its head was doing
/// when it fell, and the same dragged along as lying still.
#[test]
fn a_dead_young_one_lies_low() {
    let standing = top(&base(true));
    for mood in [Mood::Calm, Mood::Alert, Mood::Bolting, Mood::Mourning] {
        for head in [0.0, 1.0] {
            let dead = Cue {
                mood,
                head,
                down: 1.0,
                ..base(true)
            };
            let lying = top(&dead);
            println!("young dead {mood:?} head {head}: {lying:.2} m (standing {standing:.2})");
            assert!(
                lying <= 0.6,
                "{mood:?} head {head}: dead it still reaches {lying:.2} m"
            );
        }
    }
}

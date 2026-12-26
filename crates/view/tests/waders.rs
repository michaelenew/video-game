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
        sunk: 0.0,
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
            ..Defence::NONE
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
        let w = Defence {
            answer,
            stage: Stage::Wind,
            t: 1.0,
            ..Defence::NONE
        }
        .weights();
        assert!((w.wind - 1.0).abs() < 1e-6 && w.thrust == 0.0);
        let w_after = Defence {
            answer,
            stage: Stage::Recover,
            t: 1.0,
            done: 70.0,
            ..Defence::NONE
        }
        .weights()
        .wind;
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

// ---------------------------------------------------------------------------
// The real herd, stepped through `cue`
// ---------------------------------------------------------------------------

mod stepped {
    use super::*;
    use sim::arena::ArenaId;
    use sim::critter::{MAX_CRITTERS, flag, is};
    use sim::fixed::Fx;
    use sim::species::SpeciesId;
    use sim::species::lakestilts as l;
    use sim::{Class, Input, World};
    use view::waders::Weights;

    /// The most a wind-up, a closing stance or a run-up may change in one
    /// frame (the blow itself is allowed [`MOST_BLOW`]). Sampled twice a frame:
    /// the steepest is the run-up's smoothstep over six frames, 0.125 a half
    /// frame; the wind-up's over 30% of the shortest startup is 0.07.
    const MOST_STEP: f32 = 0.15;
    /// The blow goes out in the first half of its active frames, and the
    /// shortest is eight: 1.5 / 4 = 0.375 a frame, which is the point of a
    /// blow.
    const MOST_BLOW: f32 = 0.20;

    fn herd() -> World {
        let mut w = World::hunt_in(
            [Class::Champion; 2],
            [Some(SpeciesId::LAKESTILTS), None],
            ArenaId::HORNBACK,
        );
        w.players[1].health = 0;
        for _ in 0..60 {
            w.advance([Input::default(); 2]);
        }
        w
    }

    fn stand_at(w: &mut World, at: sim::V3) {
        w.players[0].pos = sim::V3::new(at.x, Fx::ZERO, at.z);
        w.players[0].vel = sim::V3::ZERO;
        w.players[0].health = w.players[0].full_health();
    }

    /// One body's frames: the sim's own state, and what `cue` makes of it at
    /// the start of the frame and half way to the next.
    struct Frame {
        state: u8,
        act: u8,
        at: [Weights; 2],
    }

    fn nearest_young_edge(w: &World) -> sim::V3 {
        let young = (0..MAX_CRITTERS)
            .find(|i| w.critters[*i].alive() && w.critters[*i].kind == l::YOUNG)
            .unwrap();
        let mid = (0..MAX_CRITTERS)
            .filter(|i| w.critters[*i].alive())
            .fold(sim::V3::ZERO, |a, i| a.add(w.critters[i].pos))
            .scale(Fx::ratio(1, 10));
        let off = w.critters[young].pos.sub(mid);
        let dir = sim::V3::new(off.x, Fx::ZERO, off.z).normalized();
        w.critters[young].pos.add(dir.scale(Fx::from_int(5)))
    }

    /// Every frame-to-frame step of every weight, over the whole trace
    /// (including the half-frame between), against `MOST_STEP`.
    fn check(name: &str, trace: &[Frame], act: u8, startup: u32) {
        let mut winding = 0;
        let mut began = None;
        let mut over = false;
        let mut prev: Option<Weights> = None;
        let mut worst = [0.0f32; 4];
        for (f, fr) in trace.iter().enumerate() {
            for w in fr.at {
                if let Some(p) = prev {
                    for (k, (what, a, b, most)) in [
                        ("closing", p.lead, w.lead, MOST_STEP),
                        ("wind-up", p.wind, w.wind, MOST_STEP),
                        ("run-up", p.run, w.run, MOST_STEP),
                        ("blow", p.thrust, w.thrust, MOST_BLOW),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        worst[k] = worst[k].max((a - b).abs());
                        assert!(
                            (a - b).abs() <= most,
                            "{name}: {what} jumps {a} -> {b} at frame {f} (state {}, act {})",
                            fr.state,
                            fr.act
                        );
                    }
                }
                prev = Some(w);
            }
            // The first wind-up only: a body that throws again is another's.
            if fr.state == is::STARTUP && fr.act == act && !over {
                winding += 1;
                began.get_or_insert(f);
            } else if began.is_some() {
                over = true;
            }
        }
        let closed = trace
            .iter()
            .flat_map(|f| f.at)
            .map(|w| w.lead)
            .fold(0.0, f32::max);
        if act != l::KICK {
            assert!(
                closed > 0.9,
                "{name}: it closed in earnest first ({closed})"
            );
        }
        eprintln!(
            "{name}: widest step per frame (half frames too): closing {:.3}, wind-up {:.3}, run-up {:.3}, blow {:.3}",
            worst[0], worst[1], worst[2], worst[3]
        );
        let first = began.unwrap_or_else(|| panic!("{name}: never wound up"));
        assert_eq!(
            winding, startup,
            "{name}: the wind-up is on the body for the startup's frames"
        );
        // It is on the body from the startup's first frame to its last, and
        // gone from the frame the blow begins: the weight is nought on the
        // frame before, the stage is Wind through, and it has risen by then.
        let at = |f: usize| trace[f].at[0];
        if first > 0 {
            assert!(at(first - 1).wind < 1e-6, "{name}: nothing before the tell");
        }
        assert!(at(first + 1).wind > 0.0, "{name}: the tell begins at once");
        let last = first + startup as usize - 1;
        assert!(
            (at(last).wind - 1.0).abs() < 1e-6,
            "{name}: the full wind-up is held to the last frame ({})",
            at(last).wind
        );
        assert_eq!(trace[last + 1].state, is::ACTIVE, "{name}: then the blow");
    }

    /// Follow every adult for `frames`, with the fighter put where `place`
    /// says each frame.
    fn follow(w: &mut World, frames: u32, place: impl Fn(&mut World)) -> Vec<Vec<Frame>> {
        let mut all: Vec<Vec<Frame>> = (0..MAX_CRITTERS).map(|_| Vec::new()).collect();
        for _ in 0..frames {
            place(w);
            w.advance([Input::default(); 2]);
            let sp = w.critters.sp();
            let mood = l::mood(&w.pack.expect("a herd"));
            for (i, one) in all.iter_mut().enumerate() {
                let c = &w.critters[i];
                if !c.alive() || c.kind != l::ADULT {
                    continue;
                }
                one.push(Frame {
                    state: c.state,
                    act: c.act,
                    at: [0.0, 0.5].map(|a| waders::cue(c, sp, mood, a, i).defence.weights()),
                });
            }
        }
        all
    }

    /// The trace of whichever adult was seen to begin `act`.
    fn who_threw(all: &[Vec<Frame>], act: u8) -> &[Frame] {
        all.iter()
            .find(|t| t.iter().any(|f| f.state == is::STARTUP && f.act == act))
            .unwrap_or_else(|| panic!("nobody wound up act {act}"))
    }

    #[test]
    fn the_jab_the_charge_and_the_kick_come_in_without_a_pop_and_last_the_whole_startup() {
        let startup = |w: &World, act| w.critters.sp().attack(act).startup as u32;

        // The jab: a fighter who stays by a young.
        let mut w = herd();
        let at = nearest_young_edge(&w);
        let all = follow(&mut w, 500, |w| stand_at(w, at));
        check("jab", who_threw(&all, l::JAB), l::JAB, startup(&w, l::JAB));

        // The charge: the sentinel, at a fighter who stays near the young.
        let mut w = herd();
        let at = nearest_young_edge(&w);
        let all = follow(&mut w, 600, |w| stand_at(w, at));
        check(
            "charge",
            who_threw(&all, l::CHARGE),
            l::CHARGE,
            startup(&w, l::CHARGE),
        );

        // The kick: an adult against the east wall, a fighter two metres in.
        let mut w = herd();
        let b = w.arena.get().bounds;
        let a = (0..MAX_CRITTERS)
            .find(|i| {
                w.critters[*i].alive()
                    && w.critters[*i].kind == l::ADULT
                    && !w.critters[*i].has(flag::LEADER)
            })
            .unwrap();
        let z = b.hi_z.sub(Fx::from_int(8));
        let corner = sim::V3::new(b.hi_x.sub(Fx::ONE), Fx::ZERO, z);
        w.critters[a].pos = corner;
        w.critters[a].vel = sim::V3::ZERO;
        let me = sim::V3::new(corner.x.sub(Fx::from_int(2)), Fx::ZERO, z);
        let all = follow(&mut w, 240, |w| stand_at(w, me));
        check(
            "kick",
            who_threw(&all, l::KICK),
            l::KICK,
            startup(&w, l::KICK),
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

/// **A killed one falls**: over from as it stood, never in one frame, and down
/// for good; one fed on and left lying does not get up and fall again; and at
/// the end of its time it is in the ground before it stops being drawn.
#[test]
fn a_killed_one_goes_over_and_does_not_get_up() {
    use sim::critter::{Critter, CritterField, is, stat};
    let sp = &sim::species::lakestilts::SPECIES;
    for kind in [0u8, sim::species::lakestilts::YOUNG] {
        let mut c = Critter::new(sp, kind, V3::ZERO, 0);
        let standing = top(&waders::cue(&c, sp, Mood::Calm, 0.0, 0));
        c.state = is::DEAD;
        c.health = 0;
        c.timer = stat(sp, kind, CritterField::Corpse) as u16;
        let lies = c.timer;
        let (mut last, mut step, mut half) = (standing, 0.0f32, None);
        for n in 0..180 {
            let now = top(&waders::cue(&c, sp, Mood::Calm, 0.0, 0));
            step = step.max((now - last).abs());
            last = now;
            if now < standing * 0.5 && half.is_none() {
                half = Some(n);
            }
            c.timer -= 1;
        }
        let half = half.expect("it goes down");
        println!(
            "kind {kind}: {standing:.2} m, half down at {half}, most a frame {step:.2}, lies {last:.2}"
        );
        assert!((8..120).contains(&half), "half down at frame {half}");
        assert!(step < standing * 0.12, "{step} m in a frame");
        // Gone into the ground by the frame it goes.
        c.timer = 1;
        let end = waders::cue(&c, sp, Mood::Calm, 0.0, 0);
        assert!(end.sunk > 0.99);
        assert!(top(&end) < last, "sunk");
        // Left lying past its own time: down on every frame of it.
        sim::critter::leave_lying(&mut c, lies + 100);
        while c.timer > 1 {
            assert!(
                waders::cue(&c, sp, Mood::Calm, 0.0, 0).down > 0.9,
                "up at {}",
                c.timer
            );
            c.timer -= 1;
        }
    }
}

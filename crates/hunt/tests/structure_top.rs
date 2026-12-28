//! **The structure jump's top is out of every other way's reach**: a tower
//! 28 m high (`sim::arena::yard`), landed on by the double stone jump's good
//! timings and by nothing else the Elementalist has. Measured on the real
//! simulation: the apex of each way of getting height, the margin to the top,
//! every blow from the floor at the target, and a seeded sweep of
//! random presses that must not stand on it without two stones.

use hunt::course_plans::{Step, play};
use sim::input::Input;

const TOP: f32 = 28.0;
const L: u16 = Input::LEFT;
const M: u16 = Input::MIDDLE;
const R: u16 = Input::RIGHT;
const S: u16 = Input::SPACE;
const W: u16 = Input::W;
/// The floor under her feet at the start, and the target's foot on the top.
const F: [i32; 3] = [1970, 0, 1275];
const T: [i32; 3] = [2400, 2800, 1275];

fn world() -> (sim::World, usize) {
    let n = sim::targets::named("structure").unwrap();
    let c = sim::targets::course(n);
    (sim::World::yard([c.class], n), n)
}

/// Run a script `frames` long: the highest her feet got, whether she ended
/// standing on the tower, and whether the target is broken.
fn run(script: &[Step], frames: u32) -> (f32, bool, bool) {
    let (mut w, _) = world();
    let mut best = 0f32;
    let mut stood = false;
    for f in 0..frames {
        let input = play(script, f, &w, 0);
        w.advance([input]);
        let p = w.players[0].pos;
        best = best.max(p.y.to_f32_for_render());
        let (x, z) = (p.x.to_f32_for_render(), p.z.to_f32_for_render());
        stood |= p.y.to_f32_for_render() >= TOP - 0.05
            && (21.5..25.4).contains(&x)
            && (10.0..15.5).contains(&z);
    }
    let broken = !w.critters[0].alive();
    (best, stood, broken)
}

fn stones(gap: u16, wait: u16, rise: u16) -> Vec<Step> {
    vec![
        Step(10, 0, F),
        Step(2, L, F),
        Step(gap, 0, F),
        Step(2, L, F),
        Step(wait, 0, F),
        Step(rise, S, F),
        Step(100, S | W, T),
    ]
}

#[test]
fn the_doubles_good_timings_land_on_the_top_and_nothing_else_comes_close() {
    // Every other way of getting height, swept over its timings.
    let mut ceiling = ("plain jump", 0f32);
    let mut note = |name: &'static str, a: f32| {
        if a > ceiling.1 {
            ceiling = (name, a);
        }
    };
    note("plain jump", run(&[Step(10, 0, F), Step(100, S, F)], 120).0);
    for run_in in [0u16, W] {
        for lead in 0..20u16 {
            for hold in [10u16, 20, 36, 60] {
                let s = [
                    Step(10, run_in, F),
                    Step(lead, run_in, F),
                    Step(2, S | run_in, F),
                    Step(hold, S | R | run_in, F),
                    Step(60, run_in, F),
                ];
                note("updraft", run(&s, 140).0);
            }
        }
    }
    for lead in 0..30u16 {
        for hold in [10u16, 30, 60] {
            note(
                "ball then jump",
                run(
                    &[
                        Step(10, 0, F),
                        Step(hold, R, F),
                        Step(lead, 0, F),
                        Step(60, S, F),
                    ],
                    140,
                )
                .0,
            );
        }
    }
    let mut single = 0f32;
    for wait in 0..40u16 {
        let a = run(
            &[
                Step(10, 0, F),
                Step(2, L, F),
                Step(wait, 0, F),
                Step(80, S, F),
            ],
            140,
        )
        .0;
        single = single.max(a);
    }
    // The second stone, swept over the gap and the wait: the apexes, and the
    // timings that stand her on the tower.
    let (mut lands, mut total, mut best) = (0, 0, 0f32);
    for gap in 0..14u16 {
        for wait in 0..40u16 {
            let (a, stood, _) = run(&stones(gap, wait, 36), 190);
            total += 1;
            lands += stood as u32;
            best = best.max(a);
        }
    }
    println!(
        "ceilings: {} {:.1} m, single stone {:.1} m (best of 40 timings), double {:.1} m best; {lands} of {total} double timings stand on the {TOP} m top",
        ceiling.0, ceiling.1, single, best
    );
    // A margin of two metres under the top for everything but the double.
    assert!(
        ceiling.1 <= TOP - 2.0,
        "{} reaches {:.1} m",
        ceiling.0,
        ceiling.1
    );
    assert!(single <= TOP - 2.0, "one stone reaches {single:.1} m");
    assert!(best >= TOP + 10.0, "the double's best is {best:.1} m");
    assert!(lands >= 4, "{lands} double timings land");
    // The course's own script lands her on it, with a stated cushion.
    let (apex, stood, broken) = run(&hunt_script(), 200);
    assert!(
        stood && broken,
        "the script stands on the top ({apex:.1} m) and breaks the target"
    );
}

fn hunt_script() -> Vec<Step> {
    hunt::course_plans::script("structure").unwrap().to_vec()
}

#[test]
fn no_blow_from_the_floor_breaks_the_target() {
    // Every button, held and tapped, aimed from the floor at the tower's foot,
    // its face, the top's lip and the target itself; and from beside the
    // tower's foot.
    let aims: Vec<[i32; 3]> = [0, 500, 1500, 2800, 3500, 5000]
        .iter()
        .flat_map(|y| [[2150, *y, 1275], [2400, *y, 1275], [2400, *y, 1000]])
        .collect();
    for button in [L, M, R] {
        for hold in [2u16, 30, 70] {
            for aim in &aims {
                // Standing, and from a jump at its height.
                let standing = [Step(10, 0, F), Step(hold, button, *aim), Step(60, 0, *aim)];
                let jumping = [
                    Step(10, 0, F),
                    Step(8, S, *aim),
                    Step(hold, S | button, *aim),
                    Step(60, 0, *aim),
                ];
                for (how, s) in [("standing", &standing[..]), ("jumping", &jumping[..])] {
                    let (_, stood, broken) = run(s, 160);
                    assert!(
                        !stood && !broken,
                        "button {button} held {hold} at {aim:?} ({how}) breaks the target"
                    );
                }
            }
        }
    }
}

#[test]
fn a_seeded_sweep_of_random_presses_does_not_stand_on_the_top_without_two_stones() {
    let mut seed = 0x2545_f491u32;
    let mut next = move |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    let buttons = [
        0,
        L,
        M,
        R,
        S,
        W,
        S | W,
        S | R,
        S | M,
        S | L,
        W | R,
        W | L,
        S | W | R,
    ];
    let aims = [
        F,
        T,
        [2150, 1400, 1275],
        [2300, 0, 1275],
        [1970, 3000, 1275],
    ];
    let (mut on, mut two) = (0, 0);
    for _ in 0..700 {
        let mut script: Vec<Step> = vec![Step(10, 0, F)];
        let mut clicks = 0;
        for _ in 0..(3 + next(5)) {
            let bits = buttons[next(buttons.len() as u32) as usize];
            let frames = [2u16, 2, 4, 8, 20, 40][next(6) as usize];
            clicks += (bits & L != 0 && frames == 2) as u32;
            script.push(Step(frames, bits, aims[next(aims.len() as u32) as usize]));
        }
        let (_, stood, broken) = run(&script, 200);
        if stood || broken {
            on += 1;
            if clicks >= 2 {
                two += 1;
            }
            assert!(
                clicks >= 2,
                "{script:?} stands on the top with {clicks} stone clicks"
            );
        }
    }
    println!("random sweep: {on} of 700 reached the top, {two} of them with two stone clicks");
}

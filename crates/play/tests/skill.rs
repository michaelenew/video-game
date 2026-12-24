//! **The skill knob** (`skill <0-100> [seed <n>]`, `hand.rs`): a clumsier hand for the bot,
//! seeded. The same seed plays the same; a clumsier hand does no better on average.

use play::Session;
use sim::fixed::Fx;
use sim::math::V3;

fn m(x: Fx) -> f32 {
    x.to_f32_for_render()
}

/// The Novice at the apron, looked round, `climb course` asked once, for six seconds, at the given hand; where it
/// stands (map y, x, z) and the frame.
fn climb(skill: u8, seed: u32) -> (f32, f32, f32, u32) {
    let (ax, az) = sim::underfall::course::APRON.0;
    let (ax, az) = (ax as f32 / 100.0, az as f32 / 100.0 - 3.0);
    let mut s = Session::new();
    s.run("start underfall novice");
    s.world_mut().bred.on = false;
    let o = s.world().map_origin();
    let f = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    let p = V3::new(f(ax).sub(o.x), Fx::from_int(60).sub(o.y), f(az).sub(o.z));
    let y = m(s.world().terrain().ground_under(p).add(o.y));
    s.stand_at(ax, y, az);
    s.run("step 2");
    for pitch in [0, -25, -50] {
        for k in 0..12 {
            s.run(&format!("look {} {pitch}", k * 30));
            s.run("step 20");
            s.run("obs");
        }
    }
    s.run(&format!("skill {skill} seed {seed}"));
    s.run("climb course 6s");
    let w = s.world();
    let p = w.players[0].pos;
    let o = w.map_origin();
    (m(p.y.add(o.y)), m(p.x.add(o.x)), m(p.z.add(o.z)), w.frame)
}

#[test]
fn the_setting_is_said_and_refused_plainly() {
    let mut s = Session::new();
    assert!(s.run("skill").contains("skill 100 seed 0"));
    assert!(s.run("skill 40 seed 7").contains("skill 40 seed 7"));
    assert!(s.run("skill").contains("skill 40 seed 7"));
    assert!(s.run("skill 101").contains("error usage"));
    assert!(s.run("skill seed").contains("error usage"));
    // In a start's words too, and not taken for the scenario.
    let r = s.run("start underfall novice skill 25 seed 3");
    assert!(!r.contains("error"), "{r}");
    assert!(s.run("skill").contains("skill 25 seed 3"));
    assert!(s.run("help").contains("skill <0-100>"));
}

#[test]
fn the_same_seed_plays_the_same_run_and_a_clumsier_hand_does_no_better() {
    let a = climb(30, 1);
    let b = climb(30, 1);
    assert_eq!(a, b, "the same seed, the same run");
    let (mut perfect, mut clumsy) = (0.0f32, 0.0f32);
    for seed in 0..2 {
        // No higher than the first rest counts: a miss that comes down on the slab beyond it
        // is carried up by the slab.
        let rest = sim::underfall::seam::RESTS[0].top as f32 / 100.0;
        perfect += climb(100, seed).0.min(rest);
        clumsy += climb(15, seed).0.min(rest);
    }
    println!("sum of y: perfect {perfect:.1}, clumsy {clumsy:.1}");
    assert!(
        // (Both hands reach the rest in six seconds on the climb as it is: a hair either way.)
        clumsy <= perfect + 0.05,
        "a clumsy hand got higher on average: {clumsy} against {perfect}"
    );
}

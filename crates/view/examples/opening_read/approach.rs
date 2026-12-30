//! The approach has no active quarry. Look for a change of formation,
//! an unsafe crossing, or a visible cue explaining why the Recruit runs.
use sim::{
    Fx, V3, World, aim, cart_shape,
    math::{wide_flat_dist, wide_normalized},
    replay::{Tape, Unfed},
    scene::{DACE, GUNNERS, NAMES, RECRUIT, SHOWN},
    stones,
};

pub fn read(tape: &Tape, track: Option<&[(V3, V3)]>) -> Result<(), String> {
    let mut closest = (Fx::from_int(100), 0);
    let mut danger = 0;
    let mut idle = 0;
    let mut wait = 0;
    let mut heaved = [false; 2];
    let mut near = false;
    let mut passed = false;
    let mut shoulder = 0;
    let mut lead = 0;
    let mut together = 0;
    let end = tape.play(&mut Unfed, |before, inputs, w| {
        let f = w.frame;
        let land = w.terrain();
        let fields = stones::gather(&w.players);
        let scene = w.scene(&fields, &land);
        let angle = Fx::ratio(29, 360);
        let framed = |seat: usize| {
            let chest = w.players[seat]
                .pos
                .add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
            if let Some(rows) = track {
                let (eye, at) = rows[f as usize];
                aim::in_view_of(eye, wide_normalized(at.sub(eye)), chest, angle, &scene)
            } else {
                aim::in_view_all(RECRUIT, inputs[RECRUIT], angle, &scene)(chest)
            }
        };
        let say = |seat, what: &str| {
            println!(
                "{:05.2}s  {}  {what}",
                f as f32 / 60.,
                if framed(seat) { "In view" } else { "Audit" }
            )
        };
        let cart = w.cart;
        let you = w.players[RECRUIT].pos;
        let d = wide_flat_dist(cart.at(cart_shape::NOSE), w.players[DACE].pos);
        if d < closest.0 {
            closest = (d, f);
        }
        if d < Fx::from_int(2) {
            danger += 1;
        }
        if !near && wide_flat_dist(cart.pos, you) < Fx::from_int(8) {
            say(RECRUIT, "You draw alongside the cart.");
            near = true;
        }
        if !passed && cart.local(you).x > cart_shape::NOSE.x {
            say(RECRUIT, "You pass the prow.");
            passed = true;
        }
        if (179..=345).contains(&f) && framed(DACE) {
            shoulder += 1;
        }
        if f >= 656 {
            if framed(RECRUIT) {
                lead += 1;
                if framed(DACE) {
                    together += 1;
                }
            }
            for (k, &i) in GUNNERS.iter().enumerate() {
                if !heaved[k]
                    && cart.hauling & (1 << i) != 0
                    && w.players[i].pos.x < Fx::from_int(-79)
                    && w.players[i].pos.x < before.players[i].pos.x
                {
                    say(
                        i,
                        &format!("{} pulls the hauling line beyond the bend.", NAMES[i]),
                    );
                    heaved[k] = true;
                }
            }
            let walking = |i: usize| {
                wide_flat_dist(w.players[i].pos, before.players[i].pos) > Fx::ratio(1, 100)
            };
            if walking(RECRUIT) && !(0..w.players.len()).any(|i| i != RECRUIT && walking(i)) {
                wait += 1;
                idle = idle.max(wait);
            } else {
                wait = 0;
            }
        }
    })?;
    if tape.matched(&end) != Some(true) {
        return Err("approach replay checksum mismatch".into());
    }
    let attack = World::bowl_intro(SHOWN);
    println!(
        "Audit • Dace came within {:.2} m of the nose at {}. {danger} ticks inside 2 m.",
        closest.0.to_f32_for_render(),
        closest.1
    );
    println!(
        "Dace in view {shoulder}/167 ticks during his line. Final run in view {lead} ticks, {together} with Dace. Longest run with all seven hunters standing still {:.2} s.",
        idle as f32 / 60.
    );
    println!(
        "Across the cut the cart moves {:.2} m.",
        wide_flat_dist(end.cart.pos, attack.cart.pos).to_f32_for_render()
    );
    for (i, name) in NAMES.iter().enumerate() {
        println!(
            "  {name} shifts {:.2} m.",
            wide_flat_dist(end.players[i].pos, attack.players[i].pos).to_f32_for_render()
        );
    }
    println!(
        "Replay matched. Sight checks chest rays against terrain and solids. Inspect limbs, rails and foliage in motion."
    );
    Ok(())
}

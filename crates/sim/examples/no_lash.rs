//! Remove the Recruit's lash command from the same eight input streams.
//! cargo run --release -p sim --example no_lash -- bowl.replay loose.replay
use sim::{
    Fx,
    input::{CrewWord, Travel},
    math::wide_flat_dist,
    replay::{Scene, Tape, Unfed},
    scene::RECRUIT,
};
use std::{env, fs};

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let source = args.next().ok_or("expected the bowl recording")?;
    let target = args.next().ok_or("expected a new control path")?;
    let text = fs::read_to_string(source).map_err(|e| e.to_string())?;
    let mut tape = Tape::from_text(&text)?;
    if !matches!(tape.start.scene, Some(Scene::Opening(_))) || !tape.events.is_empty() {
        return Err("expected the offline eight-hunter bowl take".into());
    }
    let original = tape.play(&mut Unfed, |_, _, _| {})?;
    if tape.matched(&original) != Some(true) || original.cart.lashed & (1 << RECRUIT) == 0 {
        return Err("expected a matching lashed recording".into());
    }
    let mut lash = None;
    for (frame, inputs) in tape.frames.iter_mut().enumerate() {
        if inputs[RECRUIT].travel == Travel::crew(CrewWord::Lash) {
            println!("Removed lash command at tick {}", frame + 1);
            inputs[RECRUIT].travel = Travel::NONE;
            if lash.replace(frame as u32 + 1).is_some() {
                return Err("expected a single lash command".into());
            }
        }
    }
    let lash = lash.ok_or("missing lash command")?;
    let mut thrown = false;
    let mut landed = false;
    let end = tape.play(&mut Unfed, |before, _, w| {
        let was = &before.players[RECRUIT];
        let p = &w.players[RECRUIT];
        if !thrown
            && w.frame > lash
            && was.grounded
            && before.cart.under_foot(was)
            && !p.grounded
            && p.vel.y > Fx::ZERO
        {
            println!("Airborne from the deck at {}", w.frame);
            thrown = true;
        }
        if thrown && !landed && p.grounded && !w.cart.under_foot(p) {
            println!(
                "Landed off deck at {}, {:.1} m from cart centre",
                w.frame,
                wide_flat_dist(w.cart.pos, p.pos).to_f32_for_render()
            );
            landed = true;
        }
    })?;
    if !landed || end.cart.lashed & (1 << RECRUIT) != 0 {
        return Err("no unlashed landing off the cart".into());
    }
    tape.finish(&end);
    let text = tape.to_text();
    let check = Tape::from_text(&text)?;
    let replay = check.play(&mut Unfed, |_, _, _| {})?;
    if check.matched(&replay) != Some(true) {
        return Err("control replay diverged".into());
    }
    println!(
        "Both matched at tick {}, final Recruit heights {:.2} m lashed and {:.2} m loose",
        replay.frame,
        original.players[RECRUIT].pos.y.to_f32_for_render(),
        replay.players[RECRUIT].pos.y.to_f32_for_render()
    );
    use std::io::Write;
    fs::File::create_new(target)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|e| e.to_string())
}

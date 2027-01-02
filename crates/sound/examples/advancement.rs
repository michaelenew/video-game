//! **The advancement film's track** (`scripts/advancement-film.sh`): writes
//! the chime the game plays on `World::became` (`cue::Patch::Ascend`, the same
//! one `cue.rs` pushes), as a mono WAV at the game's rate, and prints the
//! camp Start line a picture of the hand-over is taken from.
//!
//!   cargo run -p sound --example advancement -- <class> <out.wav> <out.start>
//!
//! `<class>` is `champion`, `reaver`, `elementalist`, `dual` or `blood`
//! (`sim::class::MOVERS`); the line is
//! `sim::harrow::start::recruit_with_plate_start(class).to_line()`.
use sound::patch::{Ascend, Patch};
use sound::wav;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(name), Some(wav_path), Some(start_path)) = (args.next(), args.next(), args.next())
    else {
        eprintln!("usage: advancement <class> <out.wav> <out.start>");
        std::process::exit(2);
    };
    let class = sim::class::MOVERS
        .iter()
        .copied()
        .find(|c| {
            format!("{c:?}")
                .to_lowercase()
                .contains(&name.to_lowercase())
        })
        .unwrap_or_else(|| panic!("no mover named {name}"));
    let samples = Patch::Ascend(Ascend).render();
    std::fs::write(&wav_path, wav::encode(&samples)).expect("wav written");
    let line = sim::harrow::start::recruit_with_plate_start(class).to_line();
    std::fs::write(&start_path, line).expect("start line written");
    println!(
        "{class:?}: chime {:.2} s at {} Hz",
        samples.len() as f32 / sound::synth::RATE as f32,
        sound::synth::RATE
    );
}

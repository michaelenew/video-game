//! Render simulation cues along an opening camera track. Mono review mix,
//! without engine panning, the continuous waterfall bed or dialogue.
//! cargo run -p sound --release --example opening_fx -- bowl bowl.wav
use sim::replay::{Tape, Unfed};
use sound::{Cues, cues, synth::RATE, wav};
use std::{env, fs, path::Path};

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let name = args.next().ok_or("expected column or bowl")?;
    let output = args.next().ok_or("expected output WAV")?;
    if !matches!(name.as_str(), "column" | "bowl") {
        return Err("expected column or bowl".into());
    }
    let stem = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/world/intro/scene")
        .join(name);
    let read = |ext| fs::read_to_string(stem.with_extension(ext)).map_err(|e| e.to_string());
    let tape = Tape::from_text(&read("replay")?)?;
    let mut ears = vec![];
    for row in read("track")?.lines() {
        let mut parts = row.split_whitespace();
        let mut coord = || {
            parts
                .next()
                .and_then(|x| x.parse::<f32>().ok())
                .filter(|x| x.is_finite())
                .ok_or("bad camera position")
        };
        ears.push([coord()?, coord()?, coord()?]);
    }
    if ears.len() != tape.len() + 1 {
        return Err("camera and recording lengths disagree".into());
    }
    let mut mix = vec![0f32; tape.len() * RATE as usize / 60];
    let mut pending = Cues::default();
    let mut count = 0;
    let end = tape.play(&mut Unfed, |before, _, after| {
        pending.clear();
        cues(before, after, &mut pending);
        let at = after.frame as usize;
        let start = before.frame as usize * RATE as usize / 60;
        for cue in pending.iter().take(12) {
            // Follow game/src/sound.rs's distance falloff before panning.
            let d = (0..3)
                .map(|i| (ears[at][i] - cue.at[i]).powi(2))
                .sum::<f32>()
                .sqrt();
            let gain = (1. - (d - 8.) / 32. * 0.75).clamp(0.25, 1.);
            for (dst, sample) in mix[start..].iter_mut().zip(cue.patch.render()) {
                *dst += gain * sample;
            }
            count += 1;
        }
    })?;
    if tape.matched(&end) != Some(true) {
        return Err("replay checksum mismatch".into());
    }
    let peak = mix.iter().fold(0f32, |a, &b| a.max(b.abs()));
    if !peak.is_finite() || peak <= 0. {
        return Err("invalid or silent mix".into());
    }
    for x in &mut mix {
        *x = (*x * 1.5 / peak).tanh();
    }
    fs::write(&output, wav::encode(&mix)).map_err(|e| e.to_string())?;
    println!(
        "{output} • {count} cues over {} frames • checksum matched",
        tape.len()
    );
    Ok(())
}

//! Render simulation cues along an opening camera track. Stereo review mix,
//! approximating the spatial sink, without the continuous waterfall bed or dialogue.
//! SOUND_TRACE=1 reports every event, SOUND_SOLO=740 isolates one simulation tick.
//! cargo run -p sound --release --example opening_fx -- bowl bowl.wav
use sim::replay::{Tape, Unfed};
use sound::{Cues, cues, synth::RATE, wav};
use std::{env, fs, path::Path};

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let name = args
        .next()
        .ok_or("expected column, approach, bowl or ambush")?;
    let output = args.next().ok_or("expected output WAV")?;
    if !matches!(name.as_str(), "column" | "approach" | "bowl" | "ambush") {
        return Err("expected column, approach, bowl or ambush".into());
    }
    let follow = name == "ambush";
    let stem = args
        .next()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/world/intro/scene")
        })
        .join(name);
    let solo = env::var("SOUND_SOLO")
        .ok()
        .map(|t| t.parse::<usize>().map_err(|_| "expected a tick number"))
        .transpose()?;
    let read = |ext| fs::read_to_string(stem.with_extension(ext)).map_err(|e| e.to_string());
    let tape = Tape::from_text(&read("replay")?)?;
    let mut ears = vec![];
    let track = if follow {
        String::new()
    } else {
        read("track")?
    };
    for row in track.lines() {
        let mut parts = row.split_whitespace();
        let mut coord = || {
            parts
                .next()
                .and_then(|x| x.parse::<f32>().ok())
                .filter(|x| x.is_finite())
                .ok_or("bad camera position")
        };
        let eye = [coord()?, coord()?, coord()?];
        let dx = coord()? - eye[0];
        let _dy = coord()? - eye[1];
        let dz = coord()? - eye[2];
        let norm = dx.hypot(dz).max(0.001);
        ears.push((eye, [-dz / norm, dx / norm]));
    }
    if !follow && ears.len() != tape.len() + 1 {
        return Err("camera and recording lengths disagree".into());
    }
    let mut mix = vec![0f32; 2 * tape.len() * RATE as usize / 60];
    let mut pending = Cues::default();
    let mut count = 0;
    let mut dropped = 0;
    let mut live = Vec::new();
    let mut voices = 0;
    let mut per_tick = 0;
    let trace = std::env::var_os("SOUND_TRACE").is_some();
    let end = tape.play(&mut Unfed, |before, inputs, after| {
        pending.clear();
        cues(before, after, &mut pending);
        let at = after.frame as usize;
        if solo.is_some_and(|tick| tick != at) {
            return;
        }
        let start = before.frame as usize * RATE as usize / 60;
        // No prescribed camera in live hunts. Follow the first hunter's
        // simulated eye and aim, without the renderer's shake or smoothing.
        let (eye, right) = if follow {
            let p = &after.players[0];
            let look = inputs[0];
            let e = sim::camera::eye_for_drawing(
                p.pos,
                look,
                p.aloft,
                p.clear,
                p.over,
                &after.terrain(),
            );
            let dir = look.look_dir();
            let dx = dir.x.to_f32_for_render();
            let dz = dir.z.to_f32_for_render();
            let n = dx.hypot(dz).max(0.001);
            (
                [e.x, e.y, e.z].map(sim::Fx::to_f32_for_render),
                [-dz / n, dx / n],
            )
        } else {
            ears[at]
        };
        live.retain(|&end| end > start);
        dropped += pending.len().saturating_sub(12);
        per_tick = per_tick.max(pending.len());
        for cue in pending.iter().take(12) {
            let delta: [f32; 3] = std::array::from_fn(|i| cue.at[i] - eye[i]);
            let distance = delta.iter().map(|v| v * v).sum::<f32>().sqrt();
            let pan = (delta[0] * right[0] + delta[2] * right[1]) / distance.max(0.001);
            let gain = cue.gain(distance);
            let clip = cue.patch.render();
            live.push(start + clip.len());
            voices = voices.max(live.len());
            if trace {
                println!(
                    "{at} {} d={distance:.1}m gain={gain:.2} pan={pan:.2}",
                    cue.patch.name()
                );
            }
            for (dst, sample) in mix[2 * start..].chunks_exact_mut(2).zip(clip) {
                dst[0] += gain * sample * (1. - 0.45 * pan);
                dst[1] += gain * sample * (1. + 0.45 * pan);
            }
            count += 1;
        }
    })?;
    if tape.matched(&end) != Some(true) {
        return Err("replay checksum mismatch".into());
    }
    let mix = if let Some(tick) = solo {
        let first = 2 * tick.saturating_sub(1) * RATE as usize / 60;
        let last = (2 * live.iter().max().copied().unwrap_or(0)).min(mix.len());
        mix.get_mut(first..last)
            .ok_or("no audio on selected tick")?
    } else {
        mix.as_mut_slice()
    };
    let peak = mix.iter().fold(0f32, |a, &b| a.max(b.abs()));
    if !peak.is_finite() || peak <= 0. {
        return Err("invalid or silent mix".into());
    }
    println!("max {per_tick} starts/tick, {voices} voices, {dropped} dropped, raw peak {peak:.3}");
    for x in mix.iter_mut() {
        *x = 0.87 * (*x * 1.33).tanh();
    }
    fs::write(&output, wav::stereo(mix)).map_err(|e| e.to_string())?;
    println!(
        "{output} • {count} cues over {} frames • checksum matched",
        tape.len()
    );
    Ok(())
}

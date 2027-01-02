//! Every sound the game makes, on one sheet, without starting the game.
//!
//! ```text
//! cargo run -p sound --example sheet          # target/sound-sheet/
//! ```
//!
//! Writes a WAV per cell and one picture: each cell a spectrogram (time
//! across, pitch up on a log scale, loudness as brightness) with the
//! patch's name under it. The rows are the instruments and the columns walk
//! one parameter each -- a blow by weight, by material, by the size of what
//! it struck; a telegraph by startup; a growl by throat; the rest by what
//! they have. **This is the loop**: listen to the WAVs, look at the sheet,
//! change a number in `patch.rs`, run it again -- the same loop the skies
//! have, for the same reason: there will not be a developer for this game
//! forever, and a sound that needs the game running to be judged is a sound
//! nobody tunes.

use look::sheet::{text, write};
use sound::patch::{
    Ascend, Crackle, FIGHTER, Growl, Gust, Hauls, Material, Patch, Plough, Ring, Roar, Rumble,
    Scrape, Splash, SplashKind, Step, Strain, Strike, Tumble, Wet, Whoosh,
};
use sound::{spectrum, wav};

const CELL_W: usize = 180;
const CELL_H: usize = 110;
const LABEL_H: usize = 12;
const COLS: usize = 6;

fn strike(weight: f32, sharp: f32, material: Material, size: f32) -> Patch {
    Patch::Strike(Strike {
        weight,
        sharp,
        material,
        size,
    })
}

fn step(weight: f32, material: Material) -> Patch {
    Patch::Step(Step {
        weight,
        material,
        size: FIGHTER,
        seed: 1,
    })
}

fn tumble(frames: u16, weight: f32) -> Patch {
    Patch::Tumble(Tumble { frames, weight })
}

fn plough(speed: f32) -> Patch {
    Patch::Plough(Plough {
        speed,
        frames: 18,
        seed: 1,
    })
}

const REAR: Hauls = Hauls::Rear { fall: 13 };

fn warning(hauls: Hauls, frames: u16) -> Patch {
    Patch::Strain(Strain { frames, hauls })
}

/// The sheet's rows: a title, and up to `COLS` patches.
fn rows() -> Vec<(&'static str, Vec<Patch>)> {
    vec![
        (
            "a blow on a body, by weight",
            [0.15, 0.3, 0.5, 0.7, 0.85, 1.0]
                .iter()
                .map(|w| strike(*w, 0.3, Material::Flesh, FIGHTER))
                .collect(),
        ),
        (
            "a blow on a body, by edge",
            [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]
                .iter()
                .map(|s| strike(0.5, *s, Material::Flesh, FIGHTER))
                .collect(),
        ),
        (
            "what was struck",
            [
                Material::Flesh,
                Material::Hide,
                Material::Plate,
                Material::Shield,
                Material::Stone,
                Material::Wood,
            ]
            .iter()
            .map(|m| strike(0.6, 0.4, *m, FIGHTER))
            .collect(),
        ),
        (
            "hide, by the size of the animal",
            [0.6, 1.2, 1.8, 3.0, 6.0, 12.0]
                .iter()
                .map(|s| strike(0.6, 0.3, Material::Hide, *s))
                .collect(),
        ),
        (
            "a footfall, by floor",
            [
                Material::Earth,
                Material::Grass,
                Material::Rock,
                Material::Sand,
                Material::Snow,
                Material::Water,
            ]
            .iter()
            .map(|m| step(0.3, *m))
            .collect(),
        ),
        (
            "into water: a shot, a dive, bubbles by depth; a wading step",
            [
                (SplashKind::Shot, 0.0),
                (SplashKind::Dive, 0.0),
                (SplashKind::Spent, 0.3),
                (SplashKind::Spent, 3.0),
            ]
            .iter()
            .map(|&(kind, depth)| {
                Patch::Splash(Splash {
                    kind,
                    depth,
                    travel: [0.0; 2],
                })
            })
            .chain([step(0.3, Material::Water)])
            .collect(),
        ),
        (
            "a footfall, more floors; landings on stone",
            vec![
                step(0.3, Material::Ash),
                step(0.3, Material::Peat),
                step(0.3, Material::Wood),
                step(0.3, Material::Stone),
                step(0.6, Material::Stone),
                step(1.0, Material::Stone),
            ],
        ),
        (
            "a telegraph, by startup",
            [4u16, 9, 14, 20, 30, 45]
                .iter()
                .map(|f| {
                    Patch::Whoosh(Whoosh {
                        frames: *f,
                        size: FIGHTER,
                        rising: true,
                        weight: 0.6,
                    })
                })
                .collect(),
        ),
        (
            "a swing, by length; a dodge; a thrown shield",
            vec![
                Patch::Whoosh(Whoosh {
                    frames: 6,
                    size: FIGHTER,
                    rising: false,
                    weight: 0.3,
                }),
                Patch::Whoosh(Whoosh {
                    frames: 8,
                    size: FIGHTER,
                    rising: false,
                    weight: 0.6,
                }),
                Patch::Whoosh(Whoosh {
                    frames: 12,
                    size: FIGHTER,
                    rising: false,
                    weight: 1.0,
                }),
                Patch::Whoosh(Whoosh {
                    frames: 14,
                    size: 9.0,
                    rising: false,
                    weight: 1.0,
                }),
                Patch::Whoosh(Whoosh {
                    frames: 10,
                    size: FIGHTER,
                    rising: false,
                    weight: 0.2,
                }),
                Patch::Whoosh(Whoosh {
                    frames: 10,
                    size: 1.0,
                    rising: false,
                    weight: 0.6,
                }),
            ],
        ),
        (
            "a growl, by the animal",
            [0.6, 1.8, 3.0, 5.0, 9.0, 40.0]
                .iter()
                .map(|s| {
                    Patch::Growl(Growl {
                        frames: 30,
                        size: *s,
                    })
                })
                .collect(),
        ),
        (
            "a growl, by startup",
            [8u16, 14, 20, 30, 45, 60]
                .iter()
                .map(|f| {
                    Patch::Growl(Growl {
                        frames: *f,
                        size: 5.0,
                    })
                })
                .collect(),
        ),
        (
            "a wall slide's scrape on stone, by speed down it",
            [0.5, 1.5, 3.0, 4.5, 6.0, 9.0]
                .iter()
                .map(|v| {
                    Patch::Scrape(Scrape {
                        speed: *v,
                        material: Material::Stone,
                        frames: 8,
                        seed: 1,
                    })
                })
                .collect(),
        ),
        (
            "a scrape by face; a kick off stone and wood",
            vec![
                Patch::Scrape(Scrape {
                    speed: 4.0,
                    material: Material::Rock,
                    frames: 8,
                    seed: 1,
                }),
                Patch::Scrape(Scrape {
                    speed: 4.0,
                    material: Material::Wood,
                    frames: 8,
                    seed: 1,
                }),
                Patch::Scrape(Scrape {
                    speed: 4.0,
                    material: Material::Earth,
                    frames: 8,
                    seed: 1,
                }),
                Patch::Scrape(Scrape {
                    speed: 4.0,
                    material: Material::Snow,
                    frames: 8,
                    seed: 1,
                }),
                step(0.75, Material::Stone),
                step(0.75, Material::Wood),
            ],
        ),
        (
            "parry; stone up; stone broken; fire; blood; wind",
            vec![
                Patch::Ring(Ring { pitch: 1760.0 }),
                Patch::Rumble(Rumble {
                    frames: 12,
                    size: 2.0,
                }),
                strike(0.8, 0.3, Material::Stone, 2.0),
                Patch::Crackle(Crackle { seconds: 0.5 }),
                Patch::Wet(Wet { weight: 0.6 }),
                Patch::Gust(Gust {
                    frames: 24,
                    weight: 0.7,
                }),
            ],
        ),
        (
            "a class taken (the advancement chime, once for every class)",
            vec![Patch::Ascend(Ascend)],
        ),
        (
            "the quarry's tail: warnings (roll, slam, sweep); crossing, landing, tearing loose",
            vec![
                warning(Hauls::Turn, 75),
                warning(REAR, 73),
                warning(Hauls::Draw, 50),
                tumble(30, 1.0),
                tumble(10, 0.7),
                tumble(20, 0.6),
            ],
        ),
        (
            "its ploughing by speed; beside it a creature's telegraph and a heavy landing",
            vec![
                plough(4.0),
                plough(12.0),
                plough(21.0),
                Patch::Growl(Growl {
                    frames: 75,
                    size: 9.0,
                }),
                step(1.0, Material::Earth),
                strike(1.0, 0.3, Material::Flesh, FIGHTER),
            ],
        ),
        (
            "a waterfall's roar (a 12 s loop), near and far; the great fall, then the small",
            [(36.0, false), (36.0, true), (8.0, false), (8.0, true)]
                .iter()
                .map(|(width, far)| {
                    Patch::Roar(Roar {
                        width: *width,
                        far: *far,
                    })
                })
                .collect(),
        ),
    ]
}

fn main() {
    let out_dir = std::path::Path::new("target/sound-sheet");
    std::fs::create_dir_all(out_dir).expect("target is writable");
    let rows = rows();
    let w = COLS * CELL_W;
    let h = rows.len() * (CELL_H + LABEL_H);
    let mut px = vec![[12u8, 12, 14]; w * h];
    let win = 1024;
    let mut longest = 0.0f32;
    for (r, (title, patches)) in rows.iter().enumerate() {
        let y0 = r * (CELL_H + LABEL_H);
        for (c, patch) in patches.iter().enumerate().take(COLS) {
            let samples = patch.render();
            let seconds = samples.len() as f32 / sound::synth::RATE as f32;
            longest = longest.max(seconds);
            let name = patch.name();
            let file = out_dir.join(format!(
                "{:02}-{:02}-{}.wav",
                r,
                c,
                name.replace([' ', '.'], "_")
            ));
            std::fs::write(&file, wav::encode(&samples)).expect("wav written");
            // The spectrogram: one column of pixels per hop, so every cell
            // is on the same time scale -- a long sound is a wide one.
            // A bed is a long loop: the whole of it across the cell, not the
            // first half second.
            let long = matches!(patch, Patch::Roar(_));
            let px_per_s = if long { CELL_W as f32 / seconds } else { 400.0 };
            let hop = (sound::synth::RATE as f32 / px_per_s) as usize;
            let frames = spectrum::spectrogram(&samples, win, hop);
            let x0 = c * CELL_W;
            for (fx, frame) in frames.iter().enumerate().take(CELL_W) {
                for py in 0..CELL_H {
                    // Log frequency axis, 40 Hz at the bottom to 12 kHz at the top.
                    let u = 1.0 - py as f32 / CELL_H as f32;
                    let hz = 40.0 * (12_000.0f32 / 40.0).powf(u);
                    let bin = (hz * win as f32 / sound::synth::RATE as f32) as usize;
                    let m = frame.get(bin.min(win / 2 - 1)).copied().unwrap_or(0.0);
                    let db = 20.0 * (m.max(1e-6)).log10();
                    // -60 dB black to 0 dB white, through amber.
                    let v = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
                    let colour = [
                        (v.powf(0.7) * 255.0) as u8,
                        (v.powf(1.2) * 200.0) as u8,
                        (v.powf(2.5) * 120.0) as u8,
                    ];
                    px[(y0 + py) * w + x0 + fx] = colour;
                }
            }
            // The seconds, as a tick every 100 ms along the bottom edge.
            let mut t = 0.0;
            while t < seconds {
                let x = x0 + (t * px_per_s) as usize;
                if x < x0 + CELL_W {
                    for py in CELL_H - 4..CELL_H {
                        px[(y0 + py) * w + x] = [120, 120, 130];
                    }
                }
                t += if long { 1.0 } else { 0.1 };
            }
            text(&mut px, w, x0 + 2, y0 + CELL_H + 2, &name);
        }
        text(&mut px, w, 2, y0 + 2, title);
    }
    roar_report();
    tail_report(out_dir);
    let picture = out_dir.join("sheet.ppm");
    write(picture.to_str().unwrap(), w, h, &px);
    println!(
        "{} rows, {} sounds, the longest {:.2} s. {}",
        rows.len(),
        rows.iter().map(|(_, p)| p.len().min(COLS)).sum::<usize>(),
        longest,
        picture.display()
    );
}

/// The roar's cost to make and what it does with distance, for the report.
fn roar_report() {
    use sound::cue::{ROAR_REACH, roar_bed};
    let started = std::time::Instant::now();
    sound::patch::roar_loops(36.0);
    println!(
        "roar: both loops rendered in {:.0} ms; reach {ROAR_REACH} m",
        started.elapsed().as_secs_f32() * 1000.0
    );
    let w = sim::World::arrive(
        [sim::Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    for (what, at) in [
        ("the wake spot", [-21.0, 45.0, 24.0]),
        ("halfway", [0.0, 2.0, 305.0]),
        ("the foot of the fall", [0.0, 2.0, 575.0]),
    ] {
        let b = roar_bed(&w, at);
        println!(
            "roar at {what}: gain {:.3}, whole share {:.2}",
            b.gain, b.bright
        );
    }
}

/// The levels of a sound: its peak, its loudest 50 ms, its energy-weighted
/// middle and the share of its energy in four bands.
fn levels(what: &str, v: &[f32]) {
    let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    let n = sound::synth::samples(0.05);
    let loud = v
        .windows(n)
        .step_by(n / 10)
        .map(|w| (w.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt())
        .fold(0.0, f32::max);
    let mut bands = [0.0f32; 4];
    for frame in spectrum::spectrogram(v, 1024, 512) {
        for (bin, m) in frame.iter().enumerate() {
            let hz = spectrum::bin_hz(bin, 1024);
            let band = [250.0, 1000.0, 3500.0]
                .iter()
                .filter(|&&edge| hz >= edge)
                .count();
            bands[band] += m * m;
        }
    }
    let all = bands.iter().sum::<f32>().max(1e-12);
    let share = bands.map(|b| (100.0 * b / all).round());
    println!(
        "{what:<34} peak {peak:.2}  loudest {loud:.3}  centroid {:5.0} Hz  \
         <250 {:3}%  <1k {:3}%  <3.5k {:3}%  above {:3}%",
        spectrum::centroid(v),
        share[0],
        share[1],
        share[2],
        share[3]
    );
}

/// **A stretch of a real world as the cues mix it**: every cue at its frame,
/// quieter with its distance from player one as the game's fall-off has it
/// (`game::sound`), at the game's own first volume of 0.8, in one channel.
/// The mixer's panning is left out. And how many samples would clip.
fn mixed(w: sim::World, frames: u32, drive: impl Fn(&mut sim::World)) -> (Vec<f32>, usize, u32) {
    mixed_of(w, frames, drive, |_| true)
}

/// [`mixed`], of the cues `wanted` alone.
fn mixed_of(
    mut w: sim::World,
    frames: u32,
    drive: impl Fn(&mut sim::World),
    wanted: impl Fn(&Patch) -> bool,
) -> (Vec<f32>, usize, u32) {
    let per = sound::synth::RATE as usize / 60;
    let mut out = vec![0.0f32; per * frames as usize + sound::synth::RATE as usize];
    let mut cues = sound::Cues::default();
    let mut end = 0;
    for k in 0..frames {
        let before = w.clone();
        drive(&mut w);
        sound::cues(&before, &w, &mut cues);
        let ears = w.players[0].pos;
        let ears = [ears.x, ears.y, ears.z].map(|v| v.to_f32_for_render());
        for cue in cues.iter().filter(|c| wanted(&c.patch)) {
            let d = (0..3)
                .map(|i| (cue.at[i] - ears[i]).powi(2))
                .sum::<f32>()
                .sqrt();
            let gain = 0.8 * (1.0 - (d - 8.0).max(0.0) / 32.0 * 0.75).max(0.25);
            let at = per * k as usize;
            for (i, x) in cue.patch.render().iter().enumerate() {
                if at + i < out.len() {
                    out[at + i] += x * gain;
                    end = end.max(at + i + 1);
                }
            }
        }
    }
    out.truncate(end);
    let clipped = out.iter().filter(|x| x.abs() > 1.0).count();
    (out, clipped, frames)
}

/// **A whole roll and a whole run**, to a WAV each, and the levels of the
/// tail's sounds beside a fight's.
fn tail_report(out_dir: &std::path::Path) {
    use sim::breed::quarry::{self, Doing, Tail};
    use sim::{Input, V3, World};
    for (what, patch) in [
        ("the roll's warning", warning(Hauls::Turn, 75)),
        ("the slam's warning", warning(REAR, 73)),
        ("the sweep's warning", warning(Hauls::Draw, 50)),
        ("the crossing", tumble(30, 1.0)),
        ("a slam landing", tumble(10, 0.7)),
        ("ploughing at 21 m/s", plough(21.0)),
        (
            "a creature's growl, 9 m",
            Patch::Growl(Growl {
                frames: 75,
                size: 9.0,
            }),
        ),
        ("a body landing hard on earth", step(1.0, Material::Earth)),
        (
            "a hammer blow on a body",
            strike(1.0, 0.3, Material::Flesh, FIGHTER),
        ),
        (
            "a fighter's swing",
            Patch::Whoosh(Whoosh {
                frames: 12,
                size: FIGHTER,
                rising: false,
                weight: 1.0,
            }),
        ),
    ] {
        let v = patch.render();
        levels(what, &v);
        if let Patch::Strain(w) = patch {
            let third = sound::synth::frames(w.frames) / 3.0;
            levels("  its first third", &v[..sound::synth::samples(third)]);
        }
    }

    // The roll: a crew lain against it where it falls, up to half a second
    // before it goes.
    let drive = |w: &mut World| {
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let lying = tail.doing() == Doing::Slam && tail.frame() > quarry::lands_at() + 8;
        let at = quarry::pieces(&l)[quarry::PLATES - 4].at;
        for p in w.players.iter_mut().take(3) {
            p.health = 1000;
            if lying {
                p.pos = V3::new(at.x, l.pos().y, at.z);
                p.vel = V3::ZERO;
            }
        }
        w.advance([Input::default(); 3]);
    };
    let mut w = World::quarry_hunt([sim::Class::Champion; 3], 20, 1);
    let mut recent = std::collections::VecDeque::new();
    while Tail::of(&w.bred.live[0]).doing().rolls().is_none() {
        recent.push_back(w.clone());
        if recent.len() > 30 {
            recent.pop_front();
        }
        drive(&mut w);
    }
    let from = recent.pop_front().expect("frames before it");
    save(
        out_dir,
        "quarry_roll",
        mixed(from, 30 + 75 + 30 + 60, drive),
    );

    // The run: from the first iron to the last of its ploughing.
    let drive = |w: &mut World| {
        for p in w.players.iter_mut() {
            p.health = 1000;
        }
        w.advance([Input::default(); 5]);
    };
    let start = World::quarry_ride(sim::class::MOVERS, 1);
    let mut w = start.clone();
    let (mut frames, mut last) = (0, 0);
    while frames < 6000 && (last == 0 || frames < last + 90) {
        drive(&mut w);
        frames += 1;
        if Tail::of(&w.bred.live[0]).ploughing().is_some() {
            last = frames;
        }
    }
    plough_under(start.clone(), frames, drive);
    save(out_dir, "quarry_run", mixed(start, frames, drive));
}

fn save(out_dir: &std::path::Path, name: &str, mix: (Vec<f32>, usize, u32)) {
    let (mut v, clipped, frames) = mix;
    let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    // The file alone is brought under full scale, so it can be listened to.
    if peak > 0.97 {
        println!(
            "{name}: mix peaks at {peak:.2}; the file is scaled by {:.2}",
            0.97 / peak
        );
        v.iter_mut().for_each(|x| *x *= 0.97 / peak);
    }
    let file = out_dir.join(format!("{name}.wav"));
    std::fs::write(&file, wav::encode(&v)).expect("wav written");
    levels(name, &v);
    println!(
        "{name}: {frames} frames, {:.1} s, {clipped} samples past full scale, {}",
        v.len() as f32 / sound::synth::RATE as f32,
        file.display()
    );
}

/// **The plough as the riders hear it**: how far off its root is, and in how
/// much of the ride it is louder than everything else sounding, a tenth of a
/// second at a time.
fn plough_under(start: sim::World, frames: u32, drive: impl Fn(&mut sim::World) + Copy) {
    let only = |plough: bool| {
        mixed_of(start.clone(), frames, drive, |p| {
            matches!(p, Patch::Plough(_)) == plough
        })
        .0
    };
    let (plough, rest) = (only(true), only(false));
    let n = sound::synth::RATE as usize / 10;
    let rms = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
    let (mut over, mut all, mut mine, mut theirs) = (0, 0, 0.0, 0.0);
    for (p, r) in plough.chunks_exact(n).zip(rest.chunks_exact(n)) {
        let (p, r) = (rms(p), rms(r));
        if p > 0.001 {
            all += 1;
            over += (p > r) as u32;
            (mine, theirs) = (mine + p, theirs + r);
        }
    }
    let (mut w, mut near, mut far) = (start, f32::MAX, 0.0f32);
    for _ in 0..frames {
        drive(&mut w);
        if sim::breed::quarry::Tail::of(&w.bred.live[0])
            .ploughing()
            .is_some()
        {
            let d = w.bred.live[0].pos().sub(w.players[0].pos);
            let d = [d.x, d.y, d.z]
                .map(|v| v.to_f32_for_render().powi(2))
                .iter()
                .sum::<f32>()
                .sqrt();
            (near, far) = (near.min(d), far.max(d));
        }
    }
    println!(
        "the plough on the ride: {near:.0} to {far:.0} m off; louder than the rest in \
         {over} of {all} tenths; mean level {:.3} against {:.3}",
        mine / all as f32,
        theirs / all as f32
    );
}

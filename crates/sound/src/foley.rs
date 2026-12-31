//! Contact, strain and fracture. All original synthesis. Each source is a
//! compound object, with one onset, location and voice in the live mixer.
//! Seconds and Hz here, simulation measurements in cue.rs.

use crate::patch::Hauls;
use crate::synth::{HighPass, LowPass, Noise, RATE, Resonator, finish, frames, rise, samples};

pub(crate) const RUSH_EVERY: u16 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Drive,
    Lift,
    Whip,
    Kick,
    Rattle,
    Snap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gather {
        motion: Motion,
        ticks: u16,
        first: bool,
    },
    Release {
        motion: Motion,
        ticks: u16,
    },
    Intake {
        ticks: u16,
    },
    Spurt {
        ticks: u16,
    },
    Exhale {
        ticks: u16,
    },
    BiteHide,
    Hoof {
        surface: crate::patch::Material,
    },
    Load {
        ticks: u16,
        direction: Hauls,
    },
    Rustle,
    Wrench,
    Boot,
    Meadow,
    Roll {
        ticks: u16,
    },
    Vise,
    Lever,
    Thorn,
    Runners,
    Rig,
    Rush,
    Lash,
    Belt,
    Slip,
    RearBear {
        ticks: u16,
        swing: u16,
    },
    Paw,
    Launch,
    Catch,
    Taut,
    Part,
    Payout,
    EndStop,
    SkidOff,
    Clash,
    Blow,
    Gravel,
    Burrow,
    Ridge,
    Splinter,
    Crown,
    Shelf,
    Erupt,
    Slam,
    Collapse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foley {
    pub kind: Kind,
    pub seed: u32,
    /// Fraction of full load (pace, impact strength, tension).
    pub load: f32,
}

struct Body {
    mix: Vec<f32>,
    rng: Noise,
    noise: Noise,
}

impl Body {
    fn unit(&mut self) -> f32 {
        0.5 + 0.5 * self.rng.sample()
    }

    // Band-limited turbulence. Specify attack and decay time constants
    // separately to layer a hard leading edge over a much slower body.
    fn burst(&mut self, at: f32, band: [f32; 2], attack: f32, tau: f32, gain: f32) {
        let mut high = HighPass::new(band[0]);
        let mut lo = LowPass::new(band[1]);
        let mut dull = lo;
        let start = samples(at).min(self.mix.len());
        let n = samples(attack + 5. * tau).min(self.mix.len() - start);
        let scale = gain * (RATE as f32 / band[1]).sqrt();
        let fade = (-1. / (tau * RATE as f32)).exp();
        let mut level = scale;
        for (i, x) in self.mix[start..][..n].iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            *x += dull.tick(lo.tick(high.tick(self.noise.sample()))) * level * rise(t, attack);
            if t >= attack {
                level *= fade;
            }
        }
    }

    // An irregular cloud of particles, each smaller and brighter as it
    // breaks up. Slow ones fall again below the first contact.
    fn scatter(&mut self, time: [f32; 2], count: usize, hz: f32, gain: f32) {
        for _ in 0..count {
            let u = self.unit();
            let at = time[0] + time[1] * u * u;
            let ratio = 0.45 + 2.4 * self.unit().powi(2) + u;
            let top = (hz * ratio).min(13000.);
            let a = gain * (0.12 + 0.88 * self.unit().powi(2)) * (1. - u * 0.73);
            let tau = (22. / top).clamp(0.002, 0.13);
            self.burst(at, [0.23 * top, top], 0.0003, tau, a);
        }
    }

    // A single short excitation driving several inharmonic modes. Wood
    // damps almost immediately. Steel can carry over the next collision.
    fn ring(&mut self, at: f32, hz: f32, life: f32, gain: f32) {
        for (m, w) in [
            (1., 1.),
            (1.71, 0.74),
            (2.87, 0.47),
            (4.22, 0.29),
            (6.34, 0.18),
        ] {
            let f = hz * m * (0.97 + 0.06 * self.unit());
            let tau = life / m.sqrt();
            let mut r = Resonator::new(f, std::f32::consts::PI * f * tau);
            let mut hit = gain * w * r.impulse_gain();
            let start = samples(at).min(self.mix.len());
            for x in self.mix[start..].iter_mut().take(samples(tau * 5.)) {
                *x += r.tick(hit);
                hit = 0.;
            }
        }
    }

    fn crack(&mut self, at: f32, gain: f32) {
        self.burst(at, [800., 8500.], 0.0004, 0.012, gain * 0.53);
        self.burst(at + 0.003, [140., 1200.], 0.001, 0.041, gain * 0.75);
        self.burst(at + 0.009, [42., 175.], 0.006, 0.082, gain);
    }
}

// The long debris beds belong to a specific patch of ground. Warm them
// once at load. No live frame should have to synthesize hundreds of stones.
static ROOF: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
static BREAKOUT: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();

fn bed(kind: Kind) -> Option<&'static [f32]> {
    let cache = match kind {
        Kind::Collapse => &ROOF,
        Kind::Erupt => &BREAKOUT,
        _ => return None,
    };
    Some(cache.get_or_init(|| {
        Foley {
            kind,
            seed: sim::underfall::bowl::DATUM as u32,
            load: 1.,
        }
        .synthesize()
    }))
}

pub fn prepare() {
    bed(Kind::Collapse);
    bed(Kind::Erupt);
}

impl Foley {
    pub fn render(self) -> Vec<f32> {
        if let Some(ground) = bed(self.kind) {
            return ground.to_vec();
        }
        self.synthesize()
    }

    fn synthesize(self) -> Vec<f32> {
        use Kind::*;
        let load = self.load.clamp(0., 1.);
        let length = match self.kind {
            Gather { ticks, .. }
            | Release { ticks, .. }
            | Intake { ticks }
            | Spurt { ticks }
            | Exhale { ticks }
            | Load { ticks, .. }
            | RearBear { ticks, .. } => frames(ticks),
            Rustle | BiteHide | Hoof { .. } => 0.34,
            Boot => 0.28,
            Meadow => 3.,
            Roll { ticks } => frames(ticks),
            Runners | Gravel => 0.36,
            Rush => frames(2 * RUSH_EVERY),
            Burrow | EndStop | SkidOff => 1.36,
            Payout => 0.32,
            Erupt => 2.35,
            Slam | Clash => 1.4,
            Collapse => 4.4,
            Ridge => 1.22,
            Crown | Shelf => 1.08,
            _ => 0.78,
        };
        let mut b = Body {
            mix: vec![0.; samples(length)],
            rng: Noise::new(self.seed.wrapping_mul(0x9e3779b9).rotate_left(11)),
            noise: Noise::new(self.seed ^ 0x984012bd),
        };
        let tone = 0.8 + 0.4 * b.unit();
        let peak = match self.kind {
            Gather { motion, first, .. } => {
                // A rasp in the throat under the part that takes the load.
                // Successive short pulls follow the body and stop on flinch.
                let pitch = (1.35 - 0.62 * load) * tone;
                // Air moving through the throat, modulated by an uneven
                // flutter of the folds. The two cavities brighten together.
                let mut throat = Resonator::new(280. * pitch, 5.);
                let mut muzzle = Resonator::new(950. * pitch, 7.);
                let mut fold = crate::synth::Sine::default();
                let mut uneven = LowPass::new(22.);
                let n = b.mix.len() as f32;
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let flutter = uneven.tick(b.rng.sample());
                    let pressure = fold.tick((53. + 120. * flutter) * pitch);
                    let air = b.noise.sample() * (1. + 0.81 * pressure);
                    *x = (throat.tick(air) + 0.32 * muzzle.tick(air)) * 7.5;
                    *x *= (std::f32::consts::PI * i as f32 / n).sin();
                }
                match motion {
                    Motion::Drive => {
                        // The leading foot scraping back, grit trailing it.
                        b.burst(0., [260., 1660.], 0.070, 0.077, 0.18);
                        b.scatter([0., length * 0.88], 10, 1140., 0.29);
                    }
                    Motion::Lift => {
                        // Plates press past each other as the shoulders rise.
                        b.ring(0.01, 166. * pitch, 0.032, 0.41);
                        b.burst(0., [165., 1120.], 0.042, 0.058, 0.61);
                    }
                    Motion::Rattle => {
                        // Loose plates chitter against one another, without
                        // the chest resonance of a heavy blow.
                        for x in &mut b.mix {
                            *x *= 0.22;
                        }
                        for i in 0..6 {
                            let at = (i as f32 + b.unit()) * length / 6.;
                            let hz = (380. + 490. * b.unit()) * pitch;
                            b.ring(at, hz, 0.011, 0.32);
                            b.burst(at, [1100., 4180.], 0.003, 0.010, 0.44);
                        }
                        b.scatter([0., length], 16, 2250., 0.53);
                    }
                    Motion::Whip => {
                        let hz = 850.;
                        b.scatter([0., length], 16, hz, 0.67);
                        b.ring(0.013, hz * 0.24 * pitch, 0.014, 0.31);
                    }
                    Motion::Kick => {
                        for at in [0., 0.055] {
                            b.burst(at, [480., 2310.], 0.002, 0.025, 1.12);
                            b.ring(at, 215. * pitch, 0.022, 0.56);
                        }
                    }
                    Motion::Snap => b.burst(0., [394., 1460.], 0.027, 0.061, 0.72),
                }
                if first && motion != Motion::Rattle {
                    b.burst(0., [102., 776.], 0.018, 0.039, 0.49);
                }
                if motion == Motion::Rattle {
                    0.145
                } else {
                    0.113 + 0.24 * load
                }
            }
            Release { motion, .. } => {
                // Air leaving the body. Contact with the floor or a hunter
                // has its own clock and can be absent altogether.
                let top = match motion {
                    Motion::Drive | Motion::Lift => 740.,
                    Motion::Whip | Motion::Kick => 1770.,
                    Motion::Rattle | Motion::Snap => 2860.,
                };
                b.burst(0., [190., top * tone], length * 0.26, length * 0.24, 0.91);
                if motion != Motion::Rattle {
                    b.burst(
                        length * 0.12,
                        [68., 302.],
                        length * 0.26,
                        length * 0.32,
                        0.51,
                    );
                }
                if motion == Motion::Rattle {
                    b.scatter([0., length * 0.72], 17, 2710., 1.03);
                }
                match motion {
                    Motion::Drive => 0.081 + 0.083 * load,
                    Motion::Rattle => 0.14,
                    _ => 0.125 + 0.15 * load,
                }
            }
            Intake { .. } => {
                // The lips narrow as the bead fills. Draw the air up
                // out of the guard's register. Cluster little bubbles
                // around a different catch in each breath.
                let catch = 0.22 + 0.53 * b.unit();
                let depth = 0.22 + 0.64 * b.unit();
                let high = 740. + 1100. * b.unit();
                let open = 1150. + 530. * b.unit();
                let attack = 0.035 + 0.15 * b.unit();
                let weight = 0.52 + 0.91 * b.unit();
                let mut lips = Resonator::new(920., 4.);
                let mut throat = Resonator::new(610. * tone, 3.);
                let mut pressure = LowPass::new(45.);
                let n = b.mix.len() as f32;
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let u = i as f32 / n;
                    let pinch = (1. - 5. * (u - catch).abs()).max(0.);
                    let flow = 1. - depth * pinch * pinch;
                    if i % 32 == 0 {
                        let hz = open + high * (u * flow);
                        lips.set(hz * tone, 2.3 + flow);
                    }
                    let breath = b.noise.sample();
                    let surge = (1. + 13. * pressure.tick(b.rng.sample())).clamp(0.08, 1.92);
                    *x = (lips.tick(breath) + weight * throat.tick(breath))
                        * rise(u, attack)
                        * (1.5 - u * weight * 0.76)
                        * flow
                        * surge;
                }
                let drops = 7 + (8. * b.unit()) as usize;
                for _ in 0..drops {
                    let at = length * (0.53 * b.unit() + 0.47 * catch);
                    let hz = (530. + 1120. * b.unit()) * tone;
                    b.burst(at, [hz, 2.8 * hz], 0.001, 0.004, 0.28);
                    let mut air = crate::synth::Sine::default();
                    for (j, x) in b
                        .mix
                        .iter_mut()
                        .skip(samples(at))
                        .take(samples(0.018))
                        .enumerate()
                    {
                        let t = j as f32 / RATE as f32;
                        *x += air.tick(hz * (1. + 43. * t)) * crate::synth::decay(t, 0.005) * 0.57;
                    }
                }
                0.233 + 0.075 * load
            }
            Spurt { .. } => {
                // The seal breaks in a single soft pop. Spray disperses
                // quickly so the hunter's own hit can be heard separately.
                let mut lip = crate::synth::Sine::default();
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    *x = lip.tick(crate::synth::glide(t, 0.016, 720., 235.) * tone)
                        * crate::synth::decay(t, 0.010)
                        * 1.4;
                }
                b.burst(0., [340., 1310. * tone], 0.002, 0.010, 0.73);
                b.burst(0., [1800., 5330.], 0.004, 0.013, 0.45);
                b.scatter([0., length * 0.83], 11, 2370., 0.64);
                0.17 + 0.07 * load
            }
            Exhale { .. } => {
                // One falling breath as the frill drops, never a new rise.
                let mut throat = Resonator::new(465. * tone, 4.5);
                let mut air = Resonator::new(1310. * tone, 3.5);
                let mut fold = crate::synth::Pulse::default();
                let n = b.mix.len() as f32;
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let t = i as f32 / n;
                    let voiced = fold.tick((78. - 28. * t) * tone) * (1. - t);
                    let wind = b.noise.sample();
                    let source = voiced + 0.21 * wind;
                    let envelope = rise(t, 0.20) * (1. - t).powi(2);
                    *x = (throat.tick(source) + 0.28 * air.tick(wind * 0.21)) * envelope;
                }
                0.115 + 0.080 * load
            }
            Hoof { surface } => {
                use crate::patch::Material::*;
                // The low heel compresses the ground below the surface.
                // Grass bends above it, hard floors answer much sooner.
                let mut heel = crate::synth::Sine::default();
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    let f = crate::synth::glide(t, 0.048, 128., 57.) * tone;
                    *x = heel.tick(f) * rise(t, 0.007) * crate::synth::decay(t, 0.069);
                }
                b.burst(0., [86., 325.], 0.008, 0.033, 0.61);
                b.ring(0.008, 142. * tone, 0.014, 0.17);
                match surface {
                    Grass | Earth | Peat => {
                        b.burst(0., [320., 1350.], 0.009, 0.026, 0.27);
                        b.scatter([0.007, 0.064], 9, 1570., 0.21);
                    }
                    _ => {
                        b.burst(0., [735., 3450.], 0.002, 0.020, 0.43);
                        b.scatter([0., 0.072], 14, 2410., 0.34);
                    }
                }
                0.15 + 0.42 * load
            }
            BiteHide => {
                // A small nick skips off quickly. Deeper cuts drag,
                // close around the edge and shake the mass behind it.
                let depth = load.powi(3);
                let drag = 0.006 + 0.070 * depth;
                let edge = 2800. + 2800. * tone;
                b.burst(0., [620., edge], 0.001, 0.014, 1.2 - depth);
                b.burst(drag, [133., 815.], 0.003, 0.021 + drag, 0.69);
                b.burst(drag, [43., 202.], 0.006, 0.054, 0.51 + 2.77 * depth);
                b.ring(drag, (180. - 86. * load) * tone, 0.041, 0.57);
                b.scatter([0.005, 0.051 + drag], 8, 1260., 0.63);
                0.33 + 0.43 * load
            }
            Load { direction, .. } => {
                // Preserve the whole tell, including the breath at the top.
                match direction {
                    Hauls::Rear { fall } => {
                        let lift = (length - frames(fall)).max(0.);
                        b.burst(0., [43., 177.], lift * 0.38, lift * 0.23, 1.);
                        // Plates binding in succession as the tip lifts.
                        // A smooth rise in friction, then air before the fall.
                        b.burst(0., [133., 674. * tone], lift * 0.54, lift * 0.078, 0.69);
                        for i in 0..9 {
                            let u = (i as f32 + b.unit()) / 9.;
                            let at = lift * (0.11 + u * 0.54);
                            b.burst(at, [230., 680. + 1410. * u], 0.002, 0.021, 0.19 + 0.21 * u);
                            b.ring(at, (92. + 61. * u) * tone, 0.017, 0.089);
                        }
                        b.scatter([0., lift * 0.56], 22, 450., 0.51);
                        b.burst(lift, [47., 365.], frames(fall) * 0.83, 0.11, 1.4);
                        b.burst(lift, [193., 1870.], frames(fall) * 0.68, 0.13, 0.65);
                    }
                    Hauls::Draw => {
                        b.burst(0., [183., 1290.], length * 0.21, length * 0.16, 0.61);
                        b.burst(
                            0.02,
                            [290., 2130. * tone],
                            length * 0.41,
                            length * 0.074,
                            0.52,
                        );
                        b.scatter([0., length * 0.54], 21, 1680., 0.41);
                    }
                    Hauls::Turn => {
                        b.burst(0., [40., 141.], length * 0.45, length * 0.26, 1.);
                        b.burst(0., [180., 841. * tone], length * 0.61, length * 0.16, 0.43);
                        for i in 0..5 {
                            let u = i as f32 / 5.;
                            let at = length * (1. - (1. - u).powi(2));
                            b.ring(at, (127. - 41. * u) * tone, 0.042, 0.24 + 0.2 * u);
                            b.burst(at, [127., 734.], 0.009, 0.049, 0.39 + u * 0.33);
                        }
                    }
                }
                0.32
            }
            Lever => {
                // The haft flexes as the edge prises under the plate.
                // The plate coming off has its own sound at the target.
                let mut at = 0.;
                while at < 0.168 {
                    let u = at / 0.168;
                    b.ring(at, (193. + 109. * u) * tone, 0.017, 0.22 - 0.18 * u);
                    at += 0.008 + 0.021 * u + 0.009 * b.unit();
                }
                b.burst(0., [229., 1670.], 0.041, 0.065, 0.6);
                b.ring(0.134, 555. * tone, 0.062, 0.15);
                0.264
            }
            Wrench => {
                // The separated shell clatters in two hollow voices.
                b.burst(0., [210., 1240.], 0.003, 0.038, 0.84);
                b.ring(0.007, 153. * tone, 0.052, 0.42);
                b.scatter([0.026, 0.172], 21, 1730., 0.53);
                let hop = 0.164 + 0.053 * b.unit();
                b.ring(hop, 296. * tone, 0.032, 0.31);
                b.ring(hop + 0.018, 413. * tone, 0.02, 0.13);
                b.burst(hop, [90., 610.], 0.002, 0.049, 0.61);
                0.38
            }
            Thorn => {
                // Tension running out along splintering fibres, then
                // a wet snap. Each branching step is smaller and finer.
                let hz = (642. - 299. * load) * tone;
                b.burst(0., [950., 4360.], 0.001, 0.017, 0.87);
                b.ring(0.005, hz, 0.013, 0.53);
                b.burst(0.012, [373., 1090.], 0.009, 0.032, 0.64);
                b.scatter([0.018, 0.139], 19, 2310., 0.42);
                0.154 + 0.23 * load
            }
            Rustle => {
                // A handful of dry stems bending apart, without the mass
                // or pitched creak of the thing beneath them.
                b.burst(0., [720., 3650. * tone], 0.046, 0.047, 0.46);
                b.scatter([0.02, 0.147], 19, 2400., 0.61);
                b.burst(0.11, [510., 2240. * tone], 0.034, 0.049, 0.31);
                0.044 + 0.053 * load
            }
            Meadow => {
                // A gust bending high stems. Let separate straw tips
                // and a distant insect rasp ride above the air.
                b.burst(0., [232., 1290. * tone], 0.82, 1.19, 0.46);
                b.burst(0.43, [1190., 4430.], 0.64 * tone, 1.23, 0.32);
                for _ in 0..42 {
                    let at = 0.19 + 2.12 * b.unit();
                    let weight = 0.04 + 0.26 * b.unit().powi(3);
                    b.burst(at, [1320., 7200.], 0.004, 0.036, weight);
                }
                if b.unit() < 0.54 {
                    let at = 0.3 + 1.34 * b.unit();
                    let hz = 2710. * tone;
                    for k in 0..(2. + 2. * b.unit()) as u32 {
                        let offset = at + k as f32 * 0.154 * tone;
                        for i in 0..6 {
                            b.ring(offset + i as f32 * 0.008, hz, 0.0026, 0.11);
                        }
                    }
                }
                0.049
            }
            Boot => {
                // Softer heel in sod, weight rolling onto the ball.
                // An uneven toe brush separates strides in long grass.
                let toe = 0.048 + b.unit() * 0.059;
                let dirt = b.unit();
                b.burst(0., [90., 242. * tone], 0.019, 0.042, 0.23 + 0.31 * dirt);
                b.burst(0.004, [270., 1360. * tone], 0.006, 0.014, 0.19);
                b.burst(toe, [810., 3440. * tone], 0.015, 0.049, 0.56 - 0.25 * dirt);
                b.scatter([toe * 0.55, 0.112], 9, 2650., 0.105);
                (0.098 * load) * (0.42 + 0.56 * b.unit())
            }
            Runners => {
                // Long wood bearing on turf. Only occasional grit
                // in a glide. Heavier rattles belong to the frame.
                b.burst(0., [146., 461. * tone], 0.102, 0.4, 0.62);
                b.burst(0.008, [565., 1760. * tone], 0.139, 0.27, 0.38);
                b.scatter([0.067, 0.2], 7, 2100., 0.23);
                0.010 + 0.028 * load
            }
            Gravel => {
                // A continuous shear under the tail. Peaks of speed
                // alone carry a spray of small stones.
                b.burst(0., [45., 116.], 0.154, 0.44, 0.83);
                b.burst(0.013, [166., 641. * tone], 0.161, 0.39, 0.46);
                if load > 0.55 {
                    b.scatter([0.077, 0.23], 15, 1350., 0.29 * load);
                }
                0.022 + 0.077 * load
            }
            Rig => {
                // Longer, irregular groan as two surfaces grab and
                // slip. Short dull stop as a crosspiece takes the load.
                let knock = 0.092 + 0.184 * b.unit();
                let hz = 149. * tone;
                b.burst(0., [170., 751. * tone], knock * 0.71, 0.072, 0.19);
                let mut pos = 0.;
                while pos < knock {
                    let u = pos / knock;
                    let pitch = hz * (1.64 + 0.42 * b.unit() - 0.31 * u);
                    let gain = 0.045 + 0.18 * b.unit();
                    b.ring(pos, pitch, 0.014, gain);
                    b.burst(pos, [144., 1260. * tone], 0.002, 0.013, gain * 1.8);
                    pos += 0.004 + 0.011 * u + 0.018 * b.unit();
                }
                b.ring(knock, hz, 0.039, 0.58);
                b.ring(knock + 0.012, hz * 1.7, 0.026, 0.21);
                b.burst(knock, [74., 540.], 0.003, 0.032, 0.93);
                b.scatter([knock + 0.004, 0.099], 17, 1200., 0.63);
                // Loose iron fitting answering the wood.
                if b.unit() < 0.61 {
                    let t = knock + 0.046 + 0.079 * b.unit();
                    b.burst(t, [280., 1830.], 0.002, 0.022, 0.43);
                    b.ring(t, 1048. * tone, 0.045, 0.128);
                    b.ring(t + 0.018, 876. * tone, 0.023, 0.092);
                }
                (0.126 + 0.203 * load) * (0.76 + 0.32 * b.unit())
            }
            Rush => {
                // Two independent streams overlap by half. Sine and
                // cosine have constant summed power, so a long fall
                // does not pump once per grain.
                let mut cut = HighPass::new(33.);
                let mut bass = LowPass::new(124. + 76. * load);
                let mut soft = bass;
                let mut edge = LowPass::new((770. + 790. * load) * tone);
                let mut high = HighPass::new(318.);
                let step = std::f32::consts::PI / b.mix.len() as f32;
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let n = cut.tick(b.noise.sample());
                    let low = soft.tick(bass.tick(n));
                    let hiss = edge.tick(high.tick(n));
                    *x = (i as f32 * step).sin() * (low + hiss * 0.092);
                }
                0.029 + 0.119 * load
            }
            Burrow => {
                b.burst(0., [29., 87.], 0.31, 0.83, 1.);
                b.burst(0.16, [66., 87. * tone * 1.8], 0.54, 0.62, 0.74);
                b.scatter([0.18, 1.], 23, 148., 0.6);
                0.056 + 0.17 * load
            }
            RearBear { ticks, swing } => {
                // A single breath gathers behind the hammer. Rough
                // air through a broad throat, no extra pitched call.
                let gather = frames(ticks.saturating_sub(swing));
                let fall = length - gather;
                b.burst(0., [88., 331.], gather * 0.69, 0.061, 0.58);
                b.burst(0., [420., 1830.], gather * 0.41, 0.059, 0.24);
                let mut low = Resonator::new(276. * tone, 3.2);
                let mut throat = Resonator::new(690. * tone, 4.1);
                let mut cycle = 0.;
                let mut hz = 51.;
                for (i, x) in b.mix.iter_mut().enumerate() {
                    let t = i as f32 / RATE as f32;
                    let u = (t / gather.max(0.001)).min(1.);
                    cycle += hz / RATE as f32;
                    if cycle >= 1. {
                        cycle -= 1.;
                        hz = (41. + u * 24.) * (1. + 0.23 * b.rng.sample());
                    }
                    let air =
                        (1. + 0.78 * (cycle * std::f32::consts::TAU).sin()) * b.noise.sample();
                    let gain =
                        rise(t, gather * 0.74) * (-((t - gather * 0.81).max(0.)) / 0.071).exp();
                    *x += (low.tick(air) + throat.tick(air) * 0.46) * gain * 7.2;
                }
                b.burst(gather, [133., 776.], fall * 0.81, 0.073, 1.16);
                0.38
            }
            Paw => {
                // Air pressed out under the paw. A body struck by the
                // foreleg adds its own contact, a miss gets no hit.
                b.burst(0., [36., 158.], 0.018, 0.117, 1.24);
                b.burst(0., [148., 553.], 0.022, 0.068, 0.86);
                b.burst(0.049, [262., 1360.], 0.061, 0.108, 0.28);
                let mut t = 0.012;
                while t < 0.32 {
                    let hz = (93. - 106. * t) * tone;
                    let a = 1. - t / 0.32;
                    b.ring(t, hz, 0.021, 0.19 * a);
                    b.burst(t, [169., 571.], 0.002, 0.009, 0.64 * a);
                    t += (0.013 + 0.008 * b.unit()) * (1. + t * 1.65);
                }
                0.57
            }
            Belt => {
                // A stretched weave arrests on the post. Hardware
                // shifts once under the tug. Keep it close and short.
                b.burst(0.017, [470., 2420.], 0.045, 0.022, 0.85);
                b.scatter([0.02, 0.064], 17, 1380., 0.29);
                b.ring(0.078, 172. * tone, 0.029, 0.39);
                b.burst(0.075, [110., 675.], 0.003, 0.034, 0.88);
                b.ring(0.097, 765. * tone, 0.008, 0.13);
                b.burst(0.119, [640., 3140.], 0.001, 0.008, 0.42);
                0.21 + 0.09 * load
            }
            Slip => {
                // A heel skates along a board, the other foot clips
                // the rail. Cloth trails off into air beyond the cart.
                b.burst(0.018, [310., 1880.], 0.086, 0.048, 0.82);
                b.scatter([0.028, 0.153], 29, 1170., 0.47);
                b.ring(0.161, 149. * tone, 0.034, 0.44);
                b.burst(0.16, [80., 482.], 0.008, 0.062, 0.87);
                b.burst(0.136, [264., 2700.], 0.082, 0.071, 0.53);
                0.47
            }
            Lash => {
                // Belt through the eye, a catch and a last short tug.
                let draw = 0.07 + 0.13 * b.unit();
                let tug = draw + 0.035 + 0.059 * b.unit();
                b.burst(0., [320., 2110. * tone], draw * 0.67, draw * 0.20, 0.71);
                b.scatter([0.02, draw], 13, 2180., 0.23);
                b.ring(draw, 703. * tone, 0.008, 0.23);
                b.burst(draw, [680., 5340.], 0.001, 0.007, 0.78);
                b.burst(draw, [153., 630.], 0.004, 0.032, 0.71);
                b.ring(tug, 910. * tone, 0.009, 0.193);
                b.burst(tug, [370., 2030.], 0.002, 0.024, 0.44);
                0.16 + 0.12 * load
            }
            Taut => {
                // The loaded hawser stops hard, then settles in the drum.
                b.burst(0., [170., 1210.], 0.017, 0.046, 0.78);
                b.ring(0.018, 112. * tone, 0.056, 0.29);
                b.burst(0.059, [57., 172.], 0.096, 0.137, 0.61);
                b.scatter([0.09, 0.24], 13, 1120., 0.24);
                b.burst(0.13, [182., 938. * tone], 0.072, 0.071, 0.42);
                b.ring(0.244, 165. * tone, 0.024, 0.16);
                0.22 + 0.15 * load
            }
            Launch => {
                b.crack(0., 1.);
                b.scatter([0.003, 0.105], 19, 2200., 0.65);
                b.burst(0.018, [340., 2650.], 0.036, 0.086, 0.59);
                b.ring(0.01, 143. * tone, 0.052, 0.63);
                b.burst(0.018, [310., 3200. * tone], 0.068, 0.072, 0.53);
                0.76
            }
            Payout => {
                // Slipping drum, one pin catching, hemp dragging over the eye.
                // As the turns run together the pin chatter is buried
                // under sliding rope. Keep separate knocks at low speed.
                let pin = (1. - load * 2.).clamp(0.09, 1.);
                let drag = (0.038 + 0.037 * b.unit()) * (1. + 0.45 * load);
                b.ring(0., 152. * tone, 0.021, 0.32 * pin);
                b.ring(0.008, 430. * tone, 0.012, 0.12 * pin);
                b.burst(0., [152., 611.], 0.005, 0.023, 0.59 * pin);
                b.burst(0., [215., 1430. * tone], drag, 0.084, 0.69);
                b.scatter([0.022, 0.21], 15, 1800., 0.19);
                0.113 - load * 0.043
            }
            EndStop => {
                // Last wrap taken up. The housing kicks, the axle rattles
                // once more and strain travels through the timbers.
                b.ring(0., 100. * tone, 0.062, 0.69);
                b.burst(0., [87., 610.], 0.003, 0.074, 1.21);
                b.ring(0.004, 479. * tone, 0.041, 0.34);
                b.ring(0.017, 693. * tone, 0.036, 0.21);
                b.burst(0.026, [38., 177.], 0.06, 0.14, 0.85);
                b.ring(0.09, 144. * tone, 0.032, 0.42);
                b.scatter([0.11, 0.34], 19, 1840., 0.32);
                b.burst(0.139, [132., 621.], 0.19, 0.19, 0.51);
                for _ in 0..17 {
                    let u = b.unit();
                    b.ring(
                        0.16 + u * 0.51,
                        112. * tone * (1. + u * 0.34),
                        0.022,
                        0.13 * (1. - u),
                    );
                }
                0.65
            }
            SkidOff => {
                // Trailing shoe breaks soil free as the bed tips out.
                b.burst(0., [84., 450.], 0.021, 0.087, 0.78);
                b.ring(0.004, 117. * tone, 0.041, 0.35);
                b.scatter([0.01, 0.36], 32, 810., 0.61);
                b.scatter([0.07, 0.59], 57, 2110., 0.32);
                b.burst(0.086, [44., 318.], 0.11, 0.27, 0.84);
                0.26 + 0.32 * load
            }
            Part => {
                // Rope against a wood drum. Under tension the free end
                // whips past, followed by the drum jumping in its mount.
                b.burst(0., [851., 4210.], 0.0008, 0.009, 0.68);
                b.ring(0.001, 181. * tone, 0.033, 0.6);
                b.ring(0.006, 326. * tone, 0.018, 0.21);
                b.burst(0.003, [82., 453.], 0.003, 0.029, 0.89);
                b.scatter([0.008, 0.077], 21, 1720., 0.31);
                // Recoil draws out into a hiss. A second wideband hit
                // here sounds like a second weapon being fired.
                b.burst(0.027, [450., 2820.], 0.042, 0.031, 0.51 * load);
                b.burst(0.063, [166., 910.], 0.072, 0.063, 0.64 * load);
                b.burst(0.098, [670., 5190.], 0.05, 0.048, 0.43 * load);
                b.burst(0.148, [322., 1750.], 0.027, 0.093, 0.28 * load);
                b.ring(0.298, 112. * tone, 0.029, 0.15 * load);
                b.ring(0.339, 305. * tone, 0.013, 0.084 * load);
                0.27 + 0.39 * load
            }
            Ridge => {
                // Pressure from below, then the rasp of scales shearing
                // through loose earth. Keep the attack clear for trees.
                b.burst(0., [31., 105.], 0.25 * tone, 0.46, 1.25);
                b.burst(0.14, [82., 312.], 0.29 * tone, 0.31, 0.84);
                b.scatter([0.24, 0.85], 44, 392., 0.27);
                b.scatter([0.27, 0.51], 40, 1940., 0.16);
                0.094 + 0.31 * load
            }
            Splinter => {
                let wood = (231. - 127. * load) * tone;
                let split = 0.16 + 0.34 * b.unit();
                let mut t = 0.;
                while t < split {
                    let u = t / split;
                    b.ring(t, wood * (1.1 - u * 0.4), 0.019, 0.095 + 0.19 * u);
                    t += (0.007 + 0.01 * b.unit()) * (1.4 - u);
                }
                b.burst(0., [129., 845.], split * 0.81, 0.082, 0.47);
                // Ripping fibres skip, bunch, then tear out in one snap.
                for _ in 0..16 {
                    let at = split * (1. - b.unit().powi(2));
                    let f = wood * (1. + 3. * b.unit());
                    b.ring(at, f, 0.009, 0.19 * at / split);
                    b.burst(at, [720., 4900.], 0.0004, 0.005, 0.31);
                }
                b.ring(split, wood, 0.032, 0.41);
                b.burst(split, [530., 5800.], 0.0004, 0.019, 1.21);
                b.burst(split + 0.008, [101., 710.], 0.004, 0.062, 0.96);
                b.scatter([split + 0.01, 0.29], 28, 1910., 0.67);
                0.23 + 0.45 * load
            }
            Crown => {
                b.burst(0., [43., 225.], 0.022, 0.12, 1.);
                b.ring(0.009, 77. * tone, 0.044, 0.52);
                b.scatter([0., 0.21], 13, 799., 0.57);
                b.burst(0.014, [310., 3150.], 0.083, 0.13, 0.43);
                b.scatter([0.035, 0.72], 77, 3310., 0.38);
                0.15 + 0.25 * load
            }
            Shelf => {
                // A slab tips and grinds, followed by smaller, brighter
                // pieces skidding and bouncing free of the main mass.
                let turn = 0.062 + 0.122 * b.unit();
                b.burst(0., [75., 460. * tone], turn, 0.16, 0.94);
                b.burst(0.02, [36., 124.], turn + 0.07, 0.18, 0.65);
                b.burst(turn, [258., 1690. * tone], 0.08, 0.15, 0.41);
                b.scatter([turn, 0.65], 37, 1560., 0.31);
                let at = turn + 0.3 * b.unit();
                b.ring(at, 315. * tone, 0.009, 0.12);
                b.burst(at, [200., 1080.], 0.005, 0.033, 0.43);
                b.burst(at + 0.19, [240., 1320.], 0.005, 0.024, 0.24);
                0.15 + 0.092 * load
            }
            Catch => {
                // A barb lodging in a yielding target, not a free blade.
                // Two irons can bite in the same instant.
                b.burst(0., [413., 3070.], 0.001, 0.019, 0.95);
                b.burst(0.009, [73., 385.], 0.009, 0.058, 1.1);
                b.ring(0.005, 273. * tone, 0.014, 0.29);
                b.ring(0.021, 183. * tone, 0.027, 0.21);
                b.scatter([0.029, 0.16], 21, 1790., 0.37);
                b.burst(0.076, [294., 1370.], 0.025, 0.044, 0.44);
                0.19 + 0.27 * load
            }
            Blow => {
                // A glancing hit skims the shell. Full force brings
                // out the hollow, short-lived note of the plate.
                b.burst(0., [510., 2380.], 0.002, 0.021, 0.81);
                b.ring(0.003, 349. * tone, 0.024, 0.54);
                b.ring(0.008, 140. * tone, 0.038, 0.63 * load);
                b.burst(0.008, [91., 412.], 0.007, 0.061, 0.81 * load);
                b.scatter([0.021, 0.133], 9, 1170., 0.28 * load);
                0.052 + 0.31 * load
            }
            Clash => {
                b.crack(0., 1.);
                b.ring(0.007, 117. * tone, 0.039, 0.39);
                b.scatter([0.003, 0.167], 17, 1800., 0.36);
                b.ring(0., 531. * tone, 0.088, 0.62);
                b.ring(0.012, 975. * tone, 0.098, 0.41);
                b.ring(0.029, 1275. * tone, 0.104, 0.41);
                b.burst(0.018, [680., 5300.], 0.042, 0.083, 0.62);
                b.burst(0.018, [44., 115.], 0.032, 0.23, 0.86);
                0.67
            }
            Collapse => {
                // The beating plate already voices the slam. Let the
                // seam answer underneath it, then run out into the banks.
                b.burst(0.007, [29., 108.], 0.032, 0.24, 1.56);
                b.burst(0.031, [74., 319.], 0.074, 0.21, 0.91);
                b.scatter([0.041, 0.32], 27, 580., 0.61);
                b.crack(0.098, 0.79);
                b.burst(0.182, [89., 571.], 0.084, 0.172, 0.53);
                b.burst(0.23, [41., 189.], 0.17, 0.33, 0.67);
                b.scatter([0.33, 1.22], 46, 1580., 0.36);
                // Fragments knocked loose at contact skip down ledges
                // in the shaft. A thin, distant tail leaves the deck clear.
                b.burst(0.82, [65., 237.], 0.47, 0.58, 0.23);
                for _ in 0..28 {
                    let t = 0.93 + b.unit() * 2.96;
                    let weight = (0.18 + 0.26 * b.unit()) / t;
                    b.scatter([t, 0.24], 7, 1260., weight);
                }
                0.86
            }
            Roll { .. } => {
                // A ridge passing over instead of a single overhead blow.
                b.burst(0., [32., 126.], length * 0.33, length * 0.27, 1.);
                b.burst(0., [133., 489.], length * 0.49, length * 0.31, 0.7);
                for i in 0..4 {
                    let at = (0.12 + i as f32 * 0.2) * length;
                    b.ring(at, 94. * tone, 0.037, 0.23);
                    b.scatter([at, 0.13], 11, 830., 0.43);
                }
                0.38
            }
            Vise => {
                // Two stone jaws slide closed, with a single heavy seat.
                b.burst(0., [182., 690.], 0.002, 0.042, 1.14);
                b.ring(0., 219. * tone, 0.033, 0.62);
                b.ring(0.014, 510. * tone, 0.014, 0.39);
                b.burst(0.012, [66., 207.], 0.039, 0.123, 0.87);
                b.scatter([0.05, 0.28], 36, 1270., 0.61);
                0.46
            }
            Slam => {
                b.burst(0., [87., 403.], 0.006, 0.065, 1.);
                b.burst(0.005, [33., 124.], 0.039, 0.214, 1.43);
                b.burst(0.037, [181., 630. * tone], 0.016, 0.091, 0.51);
                b.scatter([0.062, 0.42], 23, 1230., 0.48);
                0.24 + 0.232 * load
            }
            Erupt => {
                b.crack(0., 1.);
                b.burst(0.016, [29., 116.], 0.035, 0.36, 1.5);
                b.burst(0.038, [61., 420.], 0.084, 0.22, 0.82);
                b.scatter([0.007, 0.5], 28, 350., 0.78);
                b.scatter([0.046, length * 0.87], 93, 1890., 0.56);
                let spread = 0.25;
                for _ in 0..8 {
                    let t = spread * b.unit();
                    b.crack(t, 0.77);
                }
                b.burst(0.12, [32., 136.], spread, spread * 1.05, 1.4);
                b.scatter([0.27, length * 0.56], 62, 182., 0.81);
                b.scatter([0.33, length * 0.8], 81, 710., 0.63);
                0.697
            }
        };
        // A few diffuse returns from the valley. Never feed them back
        // into the attack. Keep short continuous grains dry.
        if matches!(
            self.kind,
            Clash | Launch | Slam | Erupt | Collapse | Blow | Wrench | Part | Catch
        ) {
            for (dt, level) in [(0.039, 0.17), (0.063, 0.14), (0.113, 0.11), (0.174, 0.08)] {
                let mut wall = LowPass::new(1630.);
                let offset = samples(dt * tone);
                for i in offset..b.mix.len() {
                    b.mix[i] += level * wall.tick(b.mix[i - offset]);
                }
            }
        }
        // Break up periodic joins between overlapping grains.
        let fade = samples(match self.kind {
            Runners | Gravel => 0.12,
            Meadow => 0.74,
            Rush => 0.,
            Burrow => 0.42,
            _ => length * 0.1,
        });
        for (i, x) in b.mix.iter_mut().rev().take(fade).enumerate() {
            *x *= i as f32 / fade as f32;
        }
        finish(&mut b.mix, peak);
        b.mix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_motions_have_real_duration_and_new_contacts_vary() {
        let render = |kind, seed| {
            Foley {
                kind,
                seed,
                load: 0.7,
            }
            .render()
        };
        let draw = Kind::Load {
            ticks: 50,
            direction: Hauls::Draw,
        };
        let rear = Kind::Load {
            ticks: 73,
            direction: Hauls::Rear { fall: 13 },
        };
        assert_eq!(render(draw, 11).len(), samples(frames(50)));
        assert_eq!(render(rear, 11).len(), samples(frames(73)));
        for kind in [
            Kind::Intake { ticks: 15 },
            Kind::Spurt { ticks: 5 },
            Kind::Boot,
            Kind::Rig,
            Kind::Meadow,
            Kind::Roll { ticks: 30 },
            Kind::Vise,
            Kind::Thorn,
            Kind::Lever,
            Kind::Wrench,
            Kind::Runners,
            Kind::Taut,
            Kind::Gravel,
            Kind::Part,
            Kind::Rush,
            Kind::Catch,
            Kind::Belt,
            Kind::Slip,
            Kind::Paw,
            Kind::RearBear {
                ticks: 33,
                swing: 9,
            },
            Kind::Payout,
            Kind::EndStop,
            Kind::SkidOff,
            Kind::Ridge,
            Kind::Splinter,
            Kind::Crown,
            Kind::Shelf,
            draw,
            rear,
        ] {
            let a = render(kind, 11);
            assert_eq!(a, render(kind, 11));
            assert_ne!(a, render(kind, 12));
            assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 1.));
        }
        let roof = render(Kind::Collapse, 96);
        assert!(roof[samples(3.)..].iter().any(|x| x.abs() > 0.01));
    }
}

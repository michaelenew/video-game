//! Contact, strain and fracture. All original synthesis. Each source is a
//! compound object, with one onset, location and voice in the live mixer.
//! Seconds and Hz here, simulation measurements in cue.rs.

use crate::patch::Hauls;
use crate::synth::{HighPass, LowPass, Noise, RATE, Resonator, finish, frames, rise, samples};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Load { ticks: u16, direction: Hauls },
    Rustle,
    Wrench,
    Boot,
    Runners,
    Rig,
    Rush,
    Lash,
    Launch,
    Catch,
    Taut,
    Part,
    Clash,
    Blow,
    Gravel,
    Burrow,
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

    // Stick-slip friction as fibres load and release. Never perfectly
    // periodic, even between left and right drums.
    fn creak(&mut self, at: f32, span: f32, hz: f32, gain: f32) {
        let mut u = 0.;
        while u < 1. {
            let f = hz * (0.95 + self.unit() * 0.1 + u * 0.28);
            self.ring(at + span * u, f, 0.009, gain * (1. - u * u));
            u += (0.011 + 0.023 * (1. - u) + self.unit() * 0.013) / span;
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
            Load { ticks, .. } => frames(ticks),
            Rustle => 0.34,
            Boot => 0.24,
            Runners | Gravel => 0.36,
            Rush | Burrow => 1.36,
            Erupt => 2.35,
            Slam | Clash => 1.4,
            Collapse => 4.4,
            _ => 0.78,
        };
        let mut b = Body {
            mix: vec![0.; samples(length)],
            rng: Noise::new(self.seed.wrapping_mul(0x9e3779b9).rotate_left(11)),
            noise: Noise::new(self.seed ^ 0x984012bd),
        };
        let tone = 0.8 + 0.4 * b.unit();
        let peak = match self.kind {
            Load { direction, .. } => {
                // Preserve the whole tell, including the breath at the top.
                match direction {
                    Hauls::Rear { fall } => {
                        let lift = (length - frames(fall)).max(0.);
                        b.burst(0., [43., 177.], lift * 0.38, lift * 0.23, 1.);
                        b.creak(0., lift * 0.58, 95. * tone, 0.34);
                        b.scatter([0., lift * 0.56], 22, 450., 0.51);
                        b.burst(lift, [47., 365.], frames(fall) * 0.83, 0.11, 1.4);
                        b.burst(lift, [193., 1870.], frames(fall) * 0.68, 0.13, 0.65);
                    }
                    Hauls::Draw => {
                        b.burst(0., [150., 1380.], length * 0.27, length * 0.21, 0.71);
                        b.creak(0.02, length * 0.49, 241. * tone, 0.26);
                        b.scatter([0., length * 0.58], 37, 1530., 0.48);
                    }
                    Hauls::Turn => {
                        b.burst(0., [29., 125.], length * 0.48, length * 0.47, 1.3);
                        for i in 0..6 {
                            let u = i as f32 / 6.;
                            b.crack(length * (1. - (1. - u).powi(2)), 0.32 + u * 0.48);
                        }
                    }
                }
                0.49
            }
            Wrench => {
                b.creak(0., 0.11, 223. * tone, 0.75);
                b.crack(0.014, 1.05);
                b.burst(0.006, [410., 3600.], 0.07, 0.064, 0.59);
                b.scatter([0.033, 0.48], 28, 830., 0.54);
                b.ring(0.071, 467. * tone, 0.078, 0.4);
                0.67
            }
            Rustle => {
                // A handful of dry stems bending apart, without the mass
                // or pitched creak of the thing beneath them.
                b.burst(0., [720., 3650. * tone], 0.046, 0.047, 0.46);
                b.scatter([0.02, 0.147], 19, 2400., 0.61);
                b.burst(0.11, [510., 2240. * tone], 0.034, 0.049, 0.31);
                0.044 + 0.053 * load
            }
            Boot => {
                let toe = 0.035 + b.unit() * 0.055;
                b.burst(0., [85., 340. * tone], 0.003, 0.025, 0.93);
                b.scatter([0., 0.041], 11, 1600. * tone, 0.28);
                b.burst(toe, [240., 1800. * tone], 0.018, 0.035, 0.48);
                b.scatter([toe, 0.08], 14, 3700., 0.17);
                0.034 + 0.129 * load
            }
            Runners | Gravel => {
                let deep = self.kind == Gravel;
                let bottom = if deep { 100. } else { 210. };
                b.burst(0., [38., bottom], 0.093, 0.64, 1.);
                b.burst(0.013, [160., 930. * tone], 0.121, 0.44, 0.51);
                b.scatter([0.035, 0.31], 34, 340. + 540. * load, 0.55);
                b.scatter([0.051, 0.26], 53, 2800., 0.21);
                if deep {
                    0.085 + 0.136 * load
                } else {
                    0.041 + 0.092 * load
                }
            }
            Rig => {
                b.creak(0., 0.18 * tone, 315. * tone, 0.38);
                b.ring(0.04, 174. * tone, 0.048, 1.);
                if b.unit() < 0.37 {
                    b.ring(0.092, 1270. * tone, 0.017, 0.18);
                    b.ring(0.135, 1560. * tone, 0.013, 0.11);
                }
                b.scatter([0.025, 0.14], 11, 740., 0.45);
                0.097 + 0.145 * load
            }
            Rush | Burrow => {
                let deep = self.kind == Burrow;
                let top = if deep { 87. } else { 245. };
                b.burst(0., [29., top], 0.31, 0.83, 1.);
                b.burst(0.16, [66., top * tone * 1.8], 0.54, 0.62, 0.74);
                if deep {
                    b.scatter([0.18, 1.], 23, 148., 0.6);
                } else {
                    b.burst(0.14, [320., 1760. * tone], 0.42, 0.47, 0.26);
                }
                if deep {
                    0.056 + 0.17 * load
                } else {
                    0.043 + 0.151 * load
                }
            }
            Lash | Taut => {
                // Hemp hisses through a buckle before it arrests. The taut
                // hawser stops hard, then its fibres settle under tension.
                b.burst(0., [370., 3100.], 0.074, 0.039, 0.65);
                b.scatter([0.022, 0.113], 16, 3100., 0.23);
                b.ring(0.106, 962. * tone, 0.012, 0.5);
                b.ring(0.118, 1570. * tone, 0.022, 0.38);
                b.burst(0.118, [104., 720.], 0.006, 0.053, 0.84);
                if self.kind == Taut {
                    b.crack(0., 0.86);
                    b.ring(0.012, 112. * tone, 0.082, 0.67);
                    b.creak(0.171, 0.37 * tone, 295. * tone, 0.18);
                    b.burst(0.059, [57., 172.], 0.096, 0.137, 0.52);
                    0.31 + 0.19 * load
                } else {
                    0.2 + 0.125 * load
                }
            }
            Launch | Part => {
                b.crack(0., 1.);
                b.scatter([0.003, 0.105], 19, 2200., 0.65);
                b.burst(0.018, [340., 2650.], 0.036, 0.086, 0.59);
                if self.kind == Launch {
                    b.ring(0.01, 143. * tone, 0.052, 0.63);
                    b.creak(0.018, 0.29, 711. * tone, 0.26);
                } else {
                    b.burst(0.005, [1100., 6200.], 0.001, 0.08, 0.85);
                    b.ring(0.039, 1720. * tone, 0.058, 0.24);
                    b.burst(0.04, [81., 610.], 0.056, 0.124, 0.74);
                }
                0.76
            }
            Blow | Catch | Clash => {
                b.crack(0., 1.);
                b.ring(0.007, 117. * tone, 0.039, 0.39);
                b.scatter([0.003, 0.167], 17, 1800., 0.36);
                if self.kind == Clash {
                    b.ring(0., 658. * tone, 0.115, 0.77);
                    b.ring(0.012, 975. * tone, 0.16, 0.59);
                    b.ring(0.029, 1275. * tone, 0.12, 0.44);
                    b.burst(0.018, [680., 5300.], 0.042, 0.083, 0.62);
                    b.burst(0.018, [44., 115.], 0.032, 0.23, 0.86);
                    0.96
                } else {
                    if self.kind == Catch {
                        b.ring(0.008, 568. * tone, 0.089, 0.68);
                    }
                    0.21 + 0.53 * load
                }
            }
            Slam | Erupt | Collapse => {
                let roof = self.kind == Collapse;
                b.crack(0., if self.kind == Slam { 0.52 } else { 1. });
                b.burst(0.016, [29., 116.], 0.035, 0.36, 1.5);
                b.burst(0.038, [61., 420.], 0.084, 0.22, 0.82);
                b.scatter([0.007, 0.5], 28, 350., 0.78);
                b.scatter([0.046, length * 0.87], 93, 1890., 0.56);
                if self.kind != Slam {
                    let spread = if roof { 0.7 } else { 0.25 };
                    for _ in 0..8 {
                        let t = spread * b.unit();
                        b.crack(t, 0.77);
                    }
                    b.burst(0.12, [32., 136.], spread, spread * 1.6, 1.4);
                    b.scatter([0.27, length * 0.87], 92, 182., 1.05);
                    b.scatter([0.33, length * 0.8], 81, 710., 0.63);
                }
                if roof {
                    b.scatter([0., 0.68], 42, 1870., 1.34);
                    b.burst(0.32, [37., 185.], 0.53, 1.18, 1.7);
                    b.scatter([0.81, 2.94], 45, 320., 0.95);
                    0.99
                } else {
                    if self.kind == Slam {
                        0.39 + 0.29 * load
                    } else {
                        0.92
                    }
                }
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
            Rush | Burrow => 0.42,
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
            Kind::Boot,
            Kind::Runners,
            Kind::Taut,
            Kind::Gravel,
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

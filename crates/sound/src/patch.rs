//! The instruments: what each kind of sound is, as a few numbers, and how it
//! is rendered.
//!
//! The thesis is that **a sound is an excitation shaped by a resonator**, and
//! the game's numbers decide both. A blow is a burst of noise -- as long and
//! as dull as the blow is heavy and blunt -- driving the modes of whatever
//! was struck, pitched by its size. A telegraph is a rise exactly as long as
//! the startup it warns of. A footfall is a body meeting the ground, which
//! does not ring: a thud and the floor's own texture, never its modes. So
//! each patch below is a handful of parameters the simulation already has,
//! and `Patch::render` is the only place a waveform is made.
//!
//! The reference body is a fighter: `size` is in metres of height, and a
//! struck thing's modes scale as `1 / size` from where a 1.8 m body puts
//! them, so a knee-high gnawer rings high and a nine-metre animal rings low
//! without anybody authoring either.

use crate::synth::{
    self, HighPass, LowPass, Noise, Pulse, Resonator, Sine, decay, frames, glide, lerp, rise,
    samples,
};

/// What was struck, or what a foot came down on. The ringing is this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Material {
    /// A fighter's body: a damped thud with almost no ring.
    Flesh,
    /// A creature's hide: deeper, a little more ring.
    Hide,
    /// A creature's armour or a breakable part: hard and dull, a few partials.
    Plate,
    /// A shield: bright, metallic, rings.
    Shield,
    /// Dressed stone, and the Elementalist's stones.
    Stone,
    /// Bare rock.
    Rock,
    /// Packed earth. The proving ground.
    Earth,
    Grass,
    Sand,
    Snow,
    Ash,
    Peat,
    Water,
    Wood,
}

impl Material {
    /// The arena's floor materials, as what they sound like underfoot.
    pub fn of_floor(m: sim::arena::Material) -> Material {
        use sim::arena::Material as F;
        match m {
            F::Ground => Material::Earth,
            F::Grass => Material::Grass,
            F::Rock => Material::Rock,
            F::Stone => Material::Stone,
            F::Sand => Material::Sand,
            F::Snow => Material::Snow,
            F::Ash => Material::Ash,
            F::Peat => Material::Peat,
            F::Water => Material::Water,
            F::Wood => Material::Wood,
            // Crystal rings as hard as dressed stone underfoot.
            F::Crystal => Material::Stone,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Material::Flesh => "flesh",
            Material::Hide => "hide",
            Material::Plate => "plate",
            Material::Shield => "shield",
            Material::Stone => "stone",
            Material::Rock => "rock",
            Material::Earth => "earth",
            Material::Grass => "grass",
            Material::Sand => "sand",
            Material::Snow => "snow",
            Material::Ash => "ash",
            Material::Peat => "peat",
            Material::Water => "water",
            Material::Wood => "wood",
        }
    }

    /// The modes of a thing of this material at the reference size: each a
    /// frequency, **how long it rings** (the time its amplitude takes to
    /// fall by `e`, in seconds), and how loud. Empty for things that do not
    /// ring at all and are heard only as their burst.
    ///
    /// A ring time rather than a Q, because a Q at a frequency *is* a ring
    /// time (`Q = pi * f * tau`) and the time is the thing an ear hears: a
    /// shield rings for half a second whatever note it rings at.
    fn modes(self) -> &'static [(f32, f32, f32)] {
        match self {
            Material::Flesh => &[(150.0, 0.012, 1.0), (260.0, 0.008, 0.35)],
            Material::Hide => &[(95.0, 0.03, 1.0), (170.0, 0.02, 0.5), (300.0, 0.012, 0.2)],
            Material::Plate => &[(380.0, 0.10, 1.0), (870.0, 0.08, 0.6), (1400.0, 0.06, 0.3)],
            Material::Shield => &[
                (620.0, 0.55, 1.0),
                (1710.0, 0.40, 0.7),
                (3350.0, 0.25, 0.4),
                (5200.0, 0.15, 0.2),
            ],
            Material::Stone => &[(540.0, 0.18, 1.0), (860.0, 0.14, 0.6), (1300.0, 0.10, 0.35)],
            Material::Rock => &[(330.0, 0.09, 1.0), (610.0, 0.07, 0.5), (1050.0, 0.05, 0.25)],
            Material::Earth => &[(105.0, 0.025, 1.0), (190.0, 0.015, 0.3)],
            Material::Grass => &[(120.0, 0.015, 0.6)],
            Material::Sand => &[],
            Material::Snow => &[],
            Material::Ash => &[],
            Material::Peat => &[(70.0, 0.04, 1.0)],
            Material::Water => &[],
            Material::Wood => &[(240.0, 0.08, 1.0), (480.0, 0.06, 0.5), (770.0, 0.045, 0.3)],
        }
    }

    /// The burst: how bright the contact itself is (a low-pass cutoff, in Hz,
    /// before the blow's own sharpness moves it), how long it lasts relative
    /// to a blow's, how loud it is against the modes, and how much of the
    /// low thump a heavy blow carries -- all of it on something soft, little
    /// on something that rings instead.
    fn burst(self) -> (f32, f32, f32, f32) {
        match self {
            Material::Flesh => (900.0, 1.0, 1.0, 1.0),
            Material::Hide => (700.0, 1.2, 1.0, 1.0),
            Material::Plate => (2500.0, 0.6, 0.8, 0.5),
            Material::Shield => (5000.0, 0.4, 0.5, 0.25),
            Material::Stone => (3500.0, 0.5, 0.7, 0.4),
            Material::Rock => (2500.0, 0.6, 0.9, 0.6),
            Material::Earth => (600.0, 1.3, 1.0, 1.0),
            Material::Grass => (1800.0, 1.6, 1.0, 0.8),
            Material::Sand => (4000.0, 2.5, 1.0, 0.4),
            Material::Snow => (1200.0, 3.0, 1.0, 0.6),
            Material::Ash => (900.0, 2.6, 1.0, 0.5),
            Material::Peat => (350.0, 2.2, 1.0, 1.0),
            Material::Water => (3000.0, 3.5, 1.0, 0.5),
            Material::Wood => (1500.0, 0.8, 0.9, 0.5),
        }
    }
}

/// A blow: something struck something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    /// How hard, nought to one. A poke is about 0.2, a hammer about 0.9.
    pub weight: f32,
    /// Nought is blunt, one is an edge: how bright the contact is.
    pub sharp: f32,
    pub material: Material,
    /// How big the struck thing is, in metres. A fighter is 1.8.
    pub size: f32,
}

/// **A foot on the floor**: a footfall, a jump leaving it, a landing, a
/// body going down.
///
/// Not a [`Strike`]. A struck thing is a body in the air that rings at its
/// modes; a floor is the ground, held on every side, and the ground does not
/// ring -- a foot on paving is a dull thud and a tick of grit, never a bell.
/// Struck with a fighter's modes, every step on Hearth's stone was a pan
/// dropped on a pan. So a step is two things: **the thud** of a weight
/// arriving, low and damped, as heavy as the landing; and **the texture**
/// of what is underfoot -- a tick on stone, grit on rock, a swish through
/// grass, a crunch in snow, a splash -- shaped noise, never a mode. Wood is
/// the one floor with a body under it, and it knocks once, briefly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// How hard, nought to one. A walk is about 0.3, a long fall 1.
    pub weight: f32,
    pub material: Material,
    /// Whose weight, in metres: a fighter is 1.8, and a creature going down
    /// lands lower and longer.
    pub size: f32,
    /// Which step this is, so two in a row are not the same sample.
    pub seed: u8,
}

/// What a floor sounds like underfoot.
struct Underfoot {
    /// The thud: its pitch in Hz, how long it lasts (seconds to fall by
    /// `e`), and how loud.
    thud: (f32, f32, f32),
    /// The texture: a band of noise (low and high cutoffs, Hz), its attack
    /// and its fall (seconds), how many grains a second (none: a continuous
    /// hiss), and how loud.
    band: (f32, f32),
    attack: f32,
    fall: f32,
    grains: f32,
    texture: f32,
    /// A board's knock, for a floor with a body under it: pitch, fall, gain.
    knock: &'static [(f32, f32, f32)],
}

impl Material {
    fn underfoot(self) -> Underfoot {
        let u = |thud, band, attack, fall, grains, texture| Underfoot {
            thud,
            band,
            attack,
            fall,
            grains,
            texture,
            knock: &[],
        };
        match self {
            // Paving: a dull heel and a crisp tick, gone in a hundredth.
            Material::Stone | Material::Plate | Material::Shield => u(
                (80.0, 0.018, 0.8),
                (1800.0, 7000.0),
                0.001,
                0.010,
                0.0,
                0.35,
            ),
            // Bare rock: the same heel, and grit under it.
            Material::Rock => u(
                (75.0, 0.020, 0.8),
                (1500.0, 5000.0),
                0.002,
                0.025,
                1500.0,
                0.5,
            ),
            Material::Earth | Material::Flesh | Material::Hide => {
                u((65.0, 0.030, 1.0), (200.0, 900.0), 0.002, 0.020, 0.0, 0.5)
            }
            // A swish more than a step.
            Material::Grass => u(
                (60.0, 0.025, 0.7),
                (2000.0, 6500.0),
                0.010,
                0.050,
                0.0,
                0.35,
            ),
            Material::Sand => u(
                (55.0, 0.030, 0.5),
                (2500.0, 9000.0),
                0.006,
                0.050,
                4000.0,
                0.6,
            ),
            // Crunch: fewer, lower grains, held longer.
            Material::Snow => u(
                (55.0, 0.035, 0.5),
                (900.0, 4000.0),
                0.008,
                0.070,
                900.0,
                0.8,
            ),
            Material::Ash => u((55.0, 0.030, 0.6), (300.0, 1500.0), 0.006, 0.050, 0.0, 0.5),
            Material::Peat => u((50.0, 0.040, 1.0), (150.0, 700.0), 0.010, 0.060, 0.0, 0.6),
            Material::Water => u(
                (60.0, 0.020, 0.4),
                (800.0, 6000.0),
                0.004,
                0.090,
                2500.0,
                0.9,
            ),
            Material::Wood => Underfoot {
                knock: &[(190.0, 0.030, 0.6), (430.0, 0.020, 0.3)],
                ..u((90.0, 0.020, 0.7), (1200.0, 4000.0), 0.001, 0.008, 0.0, 0.3)
            },
        }
    }
}

/// A body moving through the air: a swing, a dodge, a jump. Rising, it is a
/// telegraph that climbs for exactly `frames`; falling, it is the swing
/// itself, a short loud sweep down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Whoosh {
    pub frames: u16,
    pub size: f32,
    pub rising: bool,
    /// How loud, nought to one.
    pub weight: f32,
}

/// A creature gathering itself: a growl that rises for `frames`, pitched by
/// its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growl {
    pub frames: u16,
    pub size: f32,
}

/// A clean chime: the parry. Nothing else in the game makes a sound like it,
/// which is the point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub pitch: f32,
}

/// **A class taken** (`sim::World::became`, the owner 2027-01-02: "some kind
/// of flash thing a bit like MS level up"): a soft low thump, then a rising
/// run of bright bell notes that settles into a shimmer, about 1.2 s. The
/// same for every class, and used for nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ascend;

/// How long the advancement chime sounds, seconds (its tail is on top).
pub const ASCEND_SECONDS: f32 = 1.2;

/// Stone coming out of the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rumble {
    pub frames: u16,
    pub size: f32,
}

/// Fire catching.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crackle {
    pub seconds: f32,
}

/// Blood: a wet, dull burst with a drop in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wet {
    pub weight: f32,
}

/// Wind: the Elementalist's air, a wing's downwash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gust {
    pub frames: u16,
    pub weight: f32,
}

/// **A body dragged down a wall** (2026-10-20): a hand and a foot pressed to
/// the face of a wall slide, scraping.
///
/// The same idea as a [`Step`] -- what the face is made of is its texture,
/// never its modes, because a wall held on every side does not ring under a
/// palm -- but continuous rather than struck, and **stick and slip** rather
/// than a hiss: a hand dragged down stone does not glide, it catches and
/// lets go many times a second, and those catches are what an ear hears as
/// friction. So it is a band of the face's own noise, brightened and quickened
/// by how fast the body is going, broken into catches, over a low rub of the
/// glove and the boot. One cue is one grain of the slide, `frames` long; the
/// cue lays them end to end while the slide lasts (`cue::cues`), so a slide is
/// heard for exactly as long as it is a slide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrape {
    /// How fast down the face, in metres a second.
    pub speed: f32,
    pub material: Material,
    /// How long this grain of it lasts, in simulation frames.
    pub frames: u16,
    /// Which grain this is, so two in a row are not the same sample.
    pub seed: u8,
}

/// **A waterfall's roar, as a loop** -- the first sound here that is a bed
/// rather than a one-shot. A deep rumble (the plunge pool), a broad hiss and
/// a soft spray, each swelling slowly on its own cycle, rendered as
/// [`ROAR_SECONDS`] that join their own start without a step.
/// `far` is the same roar heard through distance: the hiss and the spray
/// taken off it, nothing else changed, so the game can cross-fade between
/// the two (they are the same noise, so the fade is of one sound growing
/// brighter, not of two).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roar {
    /// How wide the fall is, metres: a wider one pours lower.
    pub width: f32,
    pub far: bool,
}

/// How long the roar's loop is, seconds. Long enough that the swells do not
/// read as a pattern; every swell's cycle divides it.
pub const ROAR_SECONDS: f32 = 12.0;

/// **Something huge winding up**: the telegraph of the quarry's tail, exactly
/// `frames` long and cut. What it is winding up for is heard from its first
/// frames ([`Hauls`]), because each wants its own answer. All three sit above
/// the thuds of a fight, so they are heard with the back turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strain {
    pub frames: u16,
    pub hauls: Hauls,
}

/// Which way the tail is winding up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hauls {
    /// **About its own length, for a roll**: the lowest. A grinding turn, and
    /// plates ratcheting past one another in even clicks that quicken.
    Turn,
    /// **Up, for a slam**: a strained groan drawn upward, a few creaks, a held
    /// breath, and the air of it falling over the last `fall` frames.
    Rear { fall: u16 },
    /// **Back to one side, for a sweep**: a short dry scrape, the brightest
    /// and thinnest, and then held.
    Draw,
}

/// The least a rear lasts for a breath to be held at the top of it, and how
/// long that is, frames.
const HUSHES_FROM: f32 = 36.0;
const HUSH: f32 = 10.0;

/// **A great mass coming down and over**: the earth takes it on the first
/// instant, and its plates hit one after another for `frames`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tumble {
    pub frames: u16,
    /// How hard, nought to one.
    pub weight: f32,
}

/// **Ground ploughed by something running through it**: one piece of a
/// continuous sound. It fades in and out over [`PLOUGH_OVER`] frames, so that
/// pieces laid `frames - PLOUGH_OVER` apart are heard as one; the faster it
/// goes the louder and brighter it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plough {
    /// Metres a second along the ground.
    pub speed: f32,
    pub frames: u16,
    /// Which piece this is, so two in a row are not the same sample.
    pub seed: u8,
}

/// How long two pieces of a plough overlap, in frames.
pub const PLOUGH_OVER: u16 = 6;

/// The speed at which a plough is at its loudest and brightest, m/s.
const PLOUGH_FULL: f32 = 21.0;

/// Every instrument the game has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Patch {
    Strike(Strike),
    Step(Step),
    Whoosh(Whoosh),
    Growl(Growl),
    Ring(Ring),
    Rumble(Rumble),
    Ascend(Ascend),
    Crackle(Crackle),
    Wet(Wet),
    Gust(Gust),
    Scrape(Scrape),
    Roar(Roar),
    Splash(Splash),
    Strain(Strain),
    Tumble(Tumble),
    Plough(Plough),
    Foley(crate::foley::Foley),
}

/// **Something going into water** (`sim::state::water_shots`): a shot through
/// the surface, one run out under it, a swimmer throwing itself along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    pub kind: SplashKind,
    /// How far under the surface, metres: nought at the surface. Deeper is
    /// duller, and the picture puts its ring this far above the cue.
    pub depth: f32,
    /// Metres a second along the water, x and z: the picture's wake.
    pub travel: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashKind {
    /// A short, bright slap and a high gulp.
    Shot,
    /// Bubbles.
    Spent,
    /// A broad, dark slap with a low gulp and a long wash after it.
    Dive,
}

/// The reference body: a fighter's height, in metres.
pub const FIGHTER: f32 = 1.8;

impl Patch {
    /// Render to samples at [`synth::RATE`], peak at the patch's own loudness.
    pub fn render(&self) -> Vec<f32> {
        match self {
            Patch::Strike(s) => strike(s),
            Patch::Step(s) => step(s),
            Patch::Whoosh(w) => whoosh(w),
            Patch::Growl(g) => growl(g),
            Patch::Ring(r) => ring(r),
            Patch::Rumble(r) => rumble(r),
            Patch::Ascend(_) => ascend(),
            Patch::Crackle(c) => crackle(c),
            Patch::Wet(w) => wet(w),
            Patch::Gust(g) => gust(g),
            Patch::Scrape(s) => scrape(s),
            Patch::Roar(r) => roar(r),
            Patch::Splash(s) => splash(s),
            Patch::Strain(s) => strain(s),
            Patch::Tumble(s) => tumble(s),
            Patch::Plough(s) => plough(s),
            Patch::Foley(s) => s.render(),
        }
    }

    /// A short name for a sheet or a log.
    pub fn name(&self) -> String {
        match self {
            Patch::Strike(s) => format!(
                "{} w{:.1} s{:.1} {:.1}m",
                s.material.name(),
                s.weight,
                s.sharp,
                s.size
            ),
            Patch::Step(s) => format!("step {} w{:.1} {:.1}m", s.material.name(), s.weight, s.size),
            Patch::Whoosh(w) => format!(
                "{} {}f {:.1}m",
                if w.rising { "windup" } else { "swing" },
                w.frames,
                w.size
            ),
            Patch::Growl(g) => format!("growl {}f {:.1}m", g.frames, g.size),
            Patch::Ring(r) => format!("ring {:.0}Hz", r.pitch),
            Patch::Rumble(r) => format!("rumble {}f {:.1}m", r.frames, r.size),
            Patch::Ascend(_) => "ascend".to_string(),
            Patch::Crackle(c) => format!("crackle {:.1}s", c.seconds),
            Patch::Wet(w) => format!("wet w{:.1}", w.weight),
            Patch::Splash(s) => format!("{:?} {:.0}m down", s.kind, s.depth).to_lowercase(),
            Patch::Gust(g) => format!("gust {}f", g.frames),
            Patch::Scrape(s) => format!(
                "scrape {} {:.1}mps {}f",
                s.material.name(),
                s.speed,
                s.frames
            ),
            Patch::Strain(s) => format!("strain {}f", s.frames),
            Patch::Tumble(s) => format!("tumble {}f w{:.1}", s.frames, s.weight),
            Patch::Plough(s) => format!("plough {:.0}mps", s.speed),
            Patch::Foley(s) => {
                use crate::foley::{Kind, Motion};
                match s.kind {
                    Kind::Gather { motion, ticks, .. } => {
                        let name = match motion {
                            Motion::Drive => "scraping snarl",
                            Motion::Lift => "creaking plates",
                            Motion::Whip => "dry rasp",
                            Motion::Kick => "double clack",
                            Motion::Rattle => "rattling plates",
                            Motion::Snap => "short snarl",
                        };
                        format!("{name} {ticks}f")
                    }
                    Kind::Release { ticks, .. } => format!("air rushing {ticks}f"),
                    Kind::Intake { ticks } => format!("wet intake {ticks}f"),
                    Kind::Spurt { ticks } => format!("wet pop {ticks}f"),
                    Kind::Exhale { ticks } => format!("breath out {ticks}f"),
                    Kind::Hoof { surface } => format!("step {} hoof {:.2}", surface.name(), s.load),
                    Kind::BiteHide => format!("hide cut {:.2}", s.load),
                    _ => format!("foley {:?} {:.2}", s.kind, s.load),
                }
            }
            Patch::Roar(r) => format!(
                "roar {:.0}m {}",
                r.width,
                if r.far { "far" } else { "near" }
            ),
        }
    }
}

/// Modes scale as `1 / size` from the reference body, softened a little so a
/// forty-metre colossus does not vanish below hearing.
fn size_ratio(size: f32) -> f32 {
    (FIGHTER / size.max(0.2)).powf(0.8)
}

fn strike(s: &Strike) -> Vec<f32> {
    let weight = s.weight.clamp(0.0, 1.0);
    let sharp = s.sharp.clamp(0.0, 1.0);
    let (bright, burst_len, burst_gain, thump_gain) = s.material.burst();
    // The contact: 3 ms for a flick, 30 ms for a hammer; the blunter the
    // longer. Its brightness is the material's, moved by the edge.
    let burst = (0.003 + 0.028 * weight * (1.2 - 0.6 * sharp)) * burst_len;
    let ratio = size_ratio(s.size);
    // The contact is duller on a bigger thing too: more mass meets the blow.
    let cutoff = bright * (0.5 + 1.5 * sharp) * (1.3 - 0.5 * weight) * ratio.powf(0.5);
    // Heavy and big ring longer: a blow that puts more in takes longer to
    // come out, and a bigger body has more of it to come out of.
    let ring_scale = (0.6 + 0.8 * weight) * (s.size / FIGHTER).powf(0.3);
    let longest = s
        .material
        .modes()
        .iter()
        .map(|(_, tau, _)| tau * ring_scale)
        .fold(0.0f32, f32::max);
    let length = 0.06 + 0.25 * weight + 0.08 * (s.size / FIGHTER).min(3.0) + longest * 3.0;
    let n = samples(length);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0001 ^ (s.material as u32) << 8);
    let mut low = LowPass::new(cutoff);
    let mut high = HighPass::new(40.0 + 400.0 * sharp);
    let mut modes: Vec<(Resonator, f32)> = s
        .material
        .modes()
        .iter()
        .map(|(f, tau, g)| {
            let f = (f * ratio).max(36.0);
            // The ring time, as the resonator's own damping: Q = pi f tau.
            let q = std::f32::consts::PI * f * tau * ring_scale;
            // A resonator at constant peak gain passes less of a burst the
            // narrower it is, so a long-ringing mode would vanish: its gain
            // is the inverse of its width, which is what lets a shield ring
            // over the contact that struck it.
            let r = Resonator::new(f, q);
            (r, g * r.impulse_gain())
        })
        .collect();
    // The burst is many impulses; a mode summed over them comes out about
    // this many times louder than over one, so the modes are brought back
    // to the burst's own scale.
    let mode_level = 1.2 / (samples(burst) as f32).sqrt().max(1.0);
    // The body of a heavy blow: a low thump under everything, pitched by
    // the struck thing's size.
    let mut thump = Sine::default();
    let thump_f = 55.0 * ratio.powf(0.5);
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let exciting =
            decay(t, burst * 0.5) * if t < burst { 1.0 } else { 0.0 } + decay(t, burst) * 0.3;
        let x = high.tick(low.tick(noise.sample())) * exciting;
        // An edge is heard as its contact: more of the burst, less of the
        // body's low modes and almost none of the thump. A club is the
        // other way about.
        let mut y = x * burst_gain * (0.6 + 1.2 * sharp);
        for (r, gain) in modes.iter_mut() {
            // Each mode rings out at its own rate: the resonator's damping
            // is the material's ring time, so nothing else shapes it.
            y += r.tick(x) * *gain * mode_level * (0.6 + 0.4 * weight) * (1.1 - 0.6 * sharp);
        }
        y += thump.tick(thump_f)
            * weight
            * weight
            * 0.7
            * thump_gain
            * (1.0 - 0.7 * sharp)
            * decay(t, 0.05 + 0.08 * weight);
        *out = y;
    }
    synth::finish(&mut out, 0.35 + 0.65 * weight);
    out
}

fn step(s: &Step) -> Vec<f32> {
    let weight = s.weight.clamp(0.0, 1.0);
    let u = s.material.underfoot();
    // Two steps in a row are two feet: a few percent apart in pitch and
    // brightness, from the step's own seed rather than a clock.
    let mut vary = Noise::new(0x57E9_0000 ^ (s.seed as u32).wrapping_mul(0x9E37_79B9));
    let pitch = 1.0 + 0.06 * vary.sample();
    let bright = 1.0 + 0.15 * vary.sample();
    // A bigger body lands lower and longer.
    let ratio = size_ratio(s.size).powf(0.5);
    let (thud_f, thud_tau, thud_gain) = u.thud;
    let thud_f = thud_f * pitch * ratio;
    let thud_tau = thud_tau * (1.0 + 0.8 * weight) / ratio.min(1.0);
    let thud_gain = thud_gain * (0.4 + 0.6 * weight);
    let fall = u.fall * (1.0 + 0.5 * weight);
    let texture = u.texture * (0.6 + 0.4 * weight);
    let ring = u
        .knock
        .iter()
        .map(|(_, tau, _)| *tau)
        .fold(0.0f32, f32::max);
    let length = (thud_tau * 5.0).max(u.attack + fall * 5.0).max(ring * 5.0) + 0.02;
    let n = samples(length);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x57E9_0001 ^ (s.material as u32) << 8 ^ s.seed as u32);
    let mut low = LowPass::new((u.band.1 * bright).min(18_000.0));
    let mut high = HighPass::new(u.band.0 * bright);
    let mut body = LowPass::new(260.0 * ratio);
    let mut thud = Sine::default();
    let mut knocks: Vec<(Resonator, f32)> = u
        .knock
        .iter()
        .map(|(f, tau, g)| {
            let r = Resonator::new(f * pitch, std::f32::consts::PI * f * tau);
            (r, g * r.impulse_gain())
        })
        .collect();
    // Grains: a crunch is many small breaks, each an impulse into the band.
    let grain_p = u.grains / synth::RATE as f32;
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let n0 = noise.sample();
        // The heel: a low sine dropping a little as the weight settles, and
        // a little low noise for the mass of it. Damped hard: the ground
        // takes it.
        let heel = decay(t, thud_tau);
        let mut y = thud.tick(glide(t, 0.015, thud_f * 1.3, thud_f)) * heel * thud_gain;
        y += body.tick(n0) * decay(t, thud_tau * 0.6) * thud_gain * 0.8;
        // The texture.
        let shape = rise(t, u.attack) * decay((t - u.attack).max(0.0), fall);
        let x = if u.grains > 0.0 {
            let k = noise.sample();
            if (k * 0.5 + 0.5) < grain_p {
                noise.sample() * 4.0
            } else {
                0.0
            }
        } else {
            n0
        };
        y += high.tick(low.tick(x)) * shape * texture;
        // A board under the foot knocks once, from the heel's first instant.
        let strike = if t < 0.003 { n0 } else { 0.0 };
        for (r, g) in knocks.iter_mut() {
            y += r.tick(strike) * *g * 0.25 * (0.5 + 0.5 * weight);
        }
        *out = y;
    }
    // Underfoot is quiet: a walk sits well under a blow, a long fall about
    // as loud as a light one.
    synth::finish(&mut out, 0.10 + 0.55 * weight);
    out
}

fn whoosh(w: &Whoosh) -> Vec<f32> {
    let len = frames(w.frames.max(2));
    let ratio = size_ratio(w.size).powf(0.5);
    let n = samples(len + 0.03);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0002);
    let mut band = Resonator::new(400.0, 3.0);
    let (f0, f1) = if w.rising {
        (180.0 * ratio, 1400.0 * ratio)
    } else {
        (1600.0 * ratio, 350.0 * ratio)
    };
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let f = glide(t, len, f0, f1);
        band.set(f, 2.5);
        let env = if w.rising {
            // Gathering: soft, then louder, then cut at the moment the
            // startup ends -- the ear reads how far along it is.
            rise(t, len) * if t < len { 1.0 } else { decay(t - len, 0.015) }
        } else {
            // The swing: a fast rise to a peak a third of the way in, and a
            // tail.
            let peak = len * 0.3;
            if t < peak {
                rise(t, peak)
            } else {
                decay(t - peak, len * 0.4)
            }
        };
        *out = band.tick(noise.sample()) * env;
    }
    synth::finish(&mut out, (0.25 + 0.5 * w.weight).min(1.0));
    out
}

fn growl(g: &Growl) -> Vec<f32> {
    let len = frames(g.frames.max(4));
    let n = samples(len + 0.08);
    let mut out = vec![0.0f32; n];
    let size = g.size.max(0.3);
    // The pitch: a fighter-sized throat at 110 Hz, a nine-metre one at the
    // bottom of hearing. It climbs a fifth over the gathering.
    let f0 = (110.0 * (FIGHTER / size).powf(0.6)).clamp(22.0, 260.0);
    // Formants scale less steeply: a big throat is still a throat.
    let fr = (FIGHTER / size).powf(0.35);
    let mut source = Pulse::default();
    let mut noise = Noise::new(0x5EED_0003);
    let mut f1 = Resonator::new(420.0 * fr, 8.0);
    let mut f2 = Resonator::new(1150.0 * fr, 10.0);
    let mut f3 = Resonator::new(2400.0 * fr, 12.0);
    let mut breath = LowPass::new(1200.0 * fr);
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let pitch = glide(t, len, f0, f0 * 1.5) * (1.0 + 0.02 * (t * 37.0).sin());
        let x = source.tick(pitch) + breath.tick(noise.sample()) * 0.25;
        let env = rise(t, len) * if t < len { 1.0 } else { decay(t - len, 0.03) };
        *out = (f1.tick(x) * 1.0 + f2.tick(x) * 0.6 + f3.tick(x) * 0.3) * env;
    }
    synth::finish(&mut out, 0.7);
    out
}

fn ring(r: &Ring) -> Vec<f32> {
    let n = samples(0.6);
    let mut out = vec![0.0f32; n];
    let mut a = Sine::default();
    let mut b = Sine::default();
    let mut c = Sine::default();
    let mut noise = Noise::new(0x5EED_0004);
    let mut click = Resonator::new(r.pitch * 3.0, 6.0);
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let x = noise.sample() * if t < 0.004 { 1.0 } else { 0.0 };
        *out = a.tick(r.pitch) * decay(t, 0.25)
            + b.tick(r.pitch * 2.51) * 0.5 * decay(t, 0.12)
            + c.tick(r.pitch * 4.2) * 0.2 * decay(t, 0.06)
            + click.tick(x) * 2.0;
    }
    synth::finish(&mut out, 0.8);
    out
}

/// The advancement chime: a thump under a rising run of bells (a major
/// pentatonic, each a little after the last) and a shimmer that holds the top
/// of it and thins away.
fn ascend() -> Vec<f32> {
    let n = samples(ASCEND_SECONDS + 0.35);
    let mut out = vec![0.0f32; n];
    let mut thump = Sine::default();
    let mut air = Noise::new(0x5EED_00A5);
    let mut hiss = HighPass::new(5000.0);
    // C5 E5 G5 C6 E6 G6, from a hair's breadth after the thump.
    let notes = [523.25f32, 659.25, 783.99, 1046.5, 1318.5, 1568.0];
    let step = 0.085;
    let mut bells: Vec<[Sine; 3]> = notes.iter().map(|_| [Sine::default(); 3]).collect();
    let mut shimmer = [Sine::default(); 4];
    let shimmer_at = [2093.0f32, 2637.0, 3136.0, 4186.0];
    let mut wobble = Sine::default();
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        // The thump: a soft low sine falling a little, gone in a quarter second.
        let drop = glide(t, 0.2, 70.0, 42.0);
        let mut y = thump.tick(drop) * decay(t, 0.09) * rise(t, 0.004).max(0.0).sqrt() * 1.1;
        // The run of bells.
        for (k, (f, b)) in notes.iter().zip(bells.iter_mut()).enumerate() {
            let at = 0.05 + k as f32 * step;
            if t < at {
                b.iter_mut().for_each(|s| {
                    s.tick(0.0);
                });
                continue;
            }
            let u = t - at;
            let soft = 1.0 - decay(u, 0.004);
            y += (b[0].tick(*f) * 0.55 + b[1].tick(*f * 2.0) * 0.18 + b[2].tick(*f * 2.76) * 0.08)
                * decay(u, 0.42)
                * soft
                * (0.6 + 0.08 * k as f32);
        }
        // The shimmer: four high partials breathing against one another,
        // swelling as the run tops out and thinning to nothing at 1.2 s.
        let w = 0.75 + 0.25 * wobble.tick(7.0);
        let swell = rise(t - 0.3, 0.3) * lerp(t, ASCEND_SECONDS, 1.0, 0.0).powi(2);
        let mut sh = 0.0;
        for (s, f) in shimmer.iter_mut().zip(shimmer_at) {
            sh += s.tick(f * (1.0 + 0.002 * w));
        }
        y += sh * 0.09 * w * swell;
        // A breath of air on the top, with the swell.
        y += hiss.tick(air.sample()) * 0.06 * swell;
        // Everything let go of by the end, so no bell is cut off.
        *out = y * lerp(t - 1.0, 0.5, 1.0, 0.0);
    }
    synth::finish(&mut out, 0.7);
    out
}

fn rumble(r: &Rumble) -> Vec<f32> {
    let len = frames(r.frames.max(6));
    let n = samples(len + 0.25);
    let mut out = vec![0.0f32; n];
    let ratio = size_ratio(r.size);
    let mut noise = Noise::new(0x5EED_0005);
    let mut low = LowPass::new(70.0 * ratio.powf(0.5));
    let mut gravel = Resonator::new(1400.0 * ratio.powf(0.5), 5.0);
    let mut grit = Noise::new(0x5EED_0006);
    let mut modes: Vec<Resonator> = Material::Stone
        .modes()
        .iter()
        .map(|(f, q, _)| Resonator::new(f * ratio, *q))
        .collect();
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let x = noise.sample();
        let env = if t < len {
            lerp(t, len * 0.3, 0.3, 1.0)
        } else {
            decay(t - len, 0.12)
        };
        // Sparse clicks: grit shearing. Denser as it comes up.
        let density = 0.004 + 0.02 * (t / len).min(1.0);
        let pop = if grit.sample().abs() < density {
            grit.sample()
        } else {
            0.0
        };
        let mut y = low.tick(x) * 6.0 * env + gravel.tick(pop) * 1.5 * env;
        // The settle: the stone's own modes, struck as it locks in place.
        if t >= len {
            let hit = if t - len < 0.003 { noise.sample() } else { 0.0 };
            for m in modes.iter_mut() {
                y += m.tick(hit) * 2.0 * decay(t - len, 0.08);
            }
        }
        *out = y;
    }
    synth::finish(&mut out, 0.7);
    out
}

fn strain(s: &Strain) -> Vec<f32> {
    let len = frames(s.frames.max(6));
    let n = samples(len + 0.05);
    let mut out = vec![0.0f32; n];
    match s.hauls {
        Hauls::Turn => turns(&mut out, len),
        Hauls::Rear { fall } => rears(&mut out, len, frames(fall).min(len)),
        Hauls::Draw => draws(&mut out, len),
    }
    // Cut where the warning ends.
    for (i, x) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        *x *= rise(t, 0.02) * if t < len { 1.0 } else { decay(t - len, 0.012) };
    }
    // Pressed, so it is loud all through and not only at its spikes.
    synth::finish(&mut out, 1.6);
    out.iter_mut().for_each(|x| *x = x.tanh());
    synth::finish(&mut out, 0.95);
    out
}

/// A roll's gathering.
fn turns(out: &mut [f32], len: f32) {
    let mut noise = Noise::new(0x5EED_0021);
    let mut plates: Vec<Resonator> = [(310.0, 0.022), (620.0, 0.018), (1050.0, 0.008)]
        .iter()
        .map(|&(f, tau): &(f32, f32)| Resonator::new(f, std::f32::consts::PI * f * tau))
        .collect();
    let mut grind = LowPass::new(170.0);
    let mut deep = Sine::default();
    // The ratchet: how far to the next click, one being a whole one.
    let mut tooth = 1.0f32;
    let mut since = 0;
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let u = (t / len).min(1.0);
        // Eight clicks a second, to twenty-six, with nothing uneven in them.
        tooth += glide(t, len, 8.0, 26.0) / synth::RATE as f32;
        since += 1;
        if tooth >= 1.0 {
            tooth -= 1.0;
            since = 0;
        }
        let x = noise.sample() * if since < samples(0.003) { 1.0 } else { 0.0 };
        let clicks: f32 = plates.iter_mut().map(|p| p.tick(x)).sum();
        let turning = 0.7 + 0.3 * (t * 31.0).sin();
        let low =
            grind.tick(noise.sample()) * 0.7 * turning + deep.tick(glide(t, len, 48.0, 76.0)) * 0.1;
        *out = (clicks * 7.0 + low) * (0.6 + 0.4 * u);
    }
}

/// A slam's rear, and the fall of it.
fn rears(out: &mut [f32], len: f32, fall: f32) {
    let up = (len - fall).max(0.05);
    let hush = if up >= frames(HUSHES_FROM as u16) {
        frames(HUSH as u16)
    } else {
        0.0
    };
    let drawn = up - hush;
    let mut noise = Noise::new(0x5EED_0024);
    let mut throat = Pulse::default();
    let mut groan = Resonator::new(600.0, 9.0);
    let mut upper = Resonator::new(1100.0, 12.0);
    let mut creak = Resonator::new(1900.0, 25.0);
    let mut rush = Resonator::new(1500.0, 1.5);
    let mut slip = 0.0f32;
    let mut creaks = [0.12f32, 0.45, 0.72].map(|at| at * drawn).into_iter();
    let mut next = creaks.next();
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let u = (t / drawn).min(1.0);
        if next.is_some_and(|at| t >= at) {
            slip = 1.0;
            next = creaks.next();
        }
        slip *= 0.997;
        groan.set(glide(t, drawn, 600.0, 1500.0), 9.0);
        upper.set(glide(t, drawn, 1150.0, 2600.0), 12.0);
        let x = throat.tick(glide(t, drawn, 95.0, 290.0));
        let strained = groan.tick(x) * 7.0 + upper.tick(x) * 3.5;
        let creaking = creak.tick(noise.sample() * slip * slip) * 4.0;
        // Full until the breath; next to nothing through it.
        let held = if t < drawn {
            0.7 + 0.3 * u * u
        } else {
            decay(t - drawn, 0.012).max(0.03)
        };
        let k = ((t - up) / fall.max(0.01)).clamp(0.0, 1.0);
        rush.set(glide(k, 1.0, 1800.0, 350.0), 1.5);
        let falling = rush.tick(noise.sample()) * if t < up { 0.0 } else { 0.3 + 1.2 * k * k };
        let drawing = if t < up { strained + creaking } else { 0.0 };
        *out = drawing * held + falling;
    }
}

/// A sweep's drawing back.
fn draws(out: &mut [f32], len: f32) {
    let drawn = len * 2.0 / 3.0;
    let mut noise = Noise::new(0x5EED_0025);
    let mut dry = Resonator::new(3000.0, 2.5);
    let mut thin = Resonator::new(5600.0, 4.0);
    let mut high = HighPass::new(1800.0);
    let mut grain = 0.0f32;
    let mut left = 0;
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        // Jagged: a new roughness every few thousandths.
        if left == 0 {
            grain = noise.sample().abs().powi(2);
            left = samples(0.002 + 0.004 * noise.sample().abs());
        }
        left -= 1;
        dry.set(glide(t, drawn, 2500.0, 3900.0), 2.5);
        let x = high.tick(noise.sample()) * grain;
        let scrape = dry.tick(x) * 2.2 + thin.tick(x) * 0.8;
        let env = if t < drawn {
            0.75 + 0.25 * t / drawn
        } else {
            0.22
        };
        *out = scrape * env;
    }
}

fn tumble(s: &Tumble) -> Vec<f32> {
    let len = frames(s.frames.max(4));
    let weight = s.weight.clamp(0.0, 1.0);
    let n = samples(len + 0.4);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0022 ^ s.frames as u32);
    let mut earth = LowPass::new(380.0);
    let mut dirt = Resonator::new(900.0, 1.2);
    let mut thud = Sine::default();
    let mut second = Sine::default();
    let mut plates: Vec<Resonator> = [(210.0, 0.07), (480.0, 0.055), (800.0, 0.04)]
        .iter()
        .map(|&(f, tau): &(f32, f32)| Resonator::new(f, std::f32::consts::PI * f * tau))
        .collect();
    // The plates hit: one on the first instant, then unevenly to the end.
    let gap = (len / 8.0).max(0.03);
    let mut next = 0.0f32;
    let mut hit = 0.0f32;
    let mut slam = 0.0f32;
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let n0 = noise.sample();
        if t >= next && next < len {
            hit = if next == 0.0 {
                1.0
            } else {
                0.45 + 0.25 * n0.abs()
            };
            slam = t;
            next += gap * (1.0 + 0.45 * noise.sample());
        }
        let x = noise.sample() * hit;
        hit *= 0.992;
        let body = rise(t, 0.004)
            * if t < len {
                1.0 - 0.4 * t / len
            } else {
                0.6 * decay(t - len, 0.1)
            };
        let mut y = thud.tick(glide(t, 0.2, 75.0, 34.0)) * decay(t, 0.22) * 1.6;
        // Each later hit is the ground taking another length of it.
        y += second.tick(52.0) * decay(t - slam, 0.06) * 0.6 * if t < len { 1.0 } else { 0.0 };
        y += earth.tick(n0) * body * 2.2;
        y += dirt.tick(n0 * n0 * n0) * body * 2.0;
        for p in plates.iter_mut() {
            y += p.tick(x) * 4.5;
        }
        *out = y;
    }
    synth::finish(&mut out, 0.5 + 0.5 * weight);
    out
}

fn plough(s: &Plough) -> Vec<f32> {
    let fast = (s.speed / PLOUGH_FULL).clamp(0.0, 1.0);
    let n = samples(frames(s.frames));
    let fade = samples(frames(PLOUGH_OVER)).min(n / 2).max(1);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0023 ^ (s.seed as u32).wrapping_mul(0x9E37_79B9));
    let mut low = LowPass::new(90.0 + 170.0 * fast);
    let mut lower = LowPass::new(90.0 + 170.0 * fast);
    let mut tear = LowPass::new(350.0 + 1100.0 * fast);
    let mut torn = LowPass::new(350.0 + 1100.0 * fast);
    let mut thin = HighPass::new(220.0);
    let mut clod = Resonator::new(350.0 + 500.0 * fast, 3.0);
    let mut chance = 0.0f32;
    let per_sample = (25.0 + 90.0 * fast) / synth::RATE as f32;
    // Run the filters in before the first sample, so a piece starts whole.
    for _ in 0..512 {
        let x = noise.sample();
        lower.tick(low.tick(x));
        thin.tick(torn.tick(tear.tick(x)));
    }
    for out in out.iter_mut() {
        let x = noise.sample();
        chance += per_sample;
        let grain = if chance >= 1.0 {
            chance -= 1.0 + 0.8 * noise.sample();
            noise.sample() * 14.0
        } else {
            0.0
        };
        *out = lower.tick(low.tick(x)) * 3.0
            + thin.tick(torn.tick(tear.tick(x))) * (0.3 + 0.9 * fast)
            + clod.tick(grain) * 0.5;
    }
    // To a level by its speed, the same for every piece, so that the joins do
    // not pump; then the equal-power ends.
    let rms = (out.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
    let gain = (0.08 + 0.22 * fast) / rms.max(1e-6);
    for (i, out) in out.iter_mut().enumerate() {
        let from_end = i.min(n - 1 - i);
        let u = (from_end as f32 / fade as f32).min(1.0);
        *out = (*out * gain).clamp(-0.9, 0.9) * (u * std::f32::consts::FRAC_PI_2).sin();
    }
    out
}

/// How fast the far roar's low-pass takes the hiss off: a fall heard from
/// half a kilometre is what is left under 250 Hz.
const ROAR_FAR_CUTOFF: f32 = 220.0;

/// A slow swell: one plus a few sines whose cycles all divide the loop, so
/// it is exactly periodic. `j` is the sample's place in the loop.
fn swell(j: usize, n: usize, band: u32, cycles: &[(f32, f32)]) -> f32 {
    let mut v = 1.0;
    for (k, (cycle, depth)) in cycles.iter().enumerate() {
        // A phase from the band and the cycle, so no two bands swell
        // together.
        let h = (band.wrapping_mul(0x9E37_79B1) ^ (k as u32).wrapping_mul(0x85EB_CA6B)) >> 8;
        let phase = (h % 1000) as f32 / 1000.0 * std::f32::consts::TAU;
        v += depth * (std::f32::consts::TAU * cycle * j as f32 / n as f32 + phase).sin();
    }
    v.max(0.1)
}

/// Fold the tail of a rendering over its head: `raw` is `n + seam` samples
/// of one continuous signal, and the result is `n` that end where they
/// begin. The fade is equal-power, since the head and the tail are
/// different noise.
fn fold_loop(raw: &[f32], n: usize, seam: usize) -> Vec<f32> {
    let mut out = raw[..n].to_vec();
    for i in 0..seam {
        let u = std::f32::consts::FRAC_PI_2 * i as f32 / seam as f32;
        out[i] = raw[i] * u.sin() + raw[n + i] * u.cos();
    }
    out
}

fn roar(r: &Roar) -> Vec<f32> {
    let [near, far] = roar_loops(r.width);
    if r.far { far } else { near }
}

/// **Both renderings of a fall's roar from one render**: the near loop and
/// the far one, which is the near with the top taken off. What the game
/// calls, once: rendering them one at a time would make the noise twice.
pub fn roar_loops(width: f32) -> [Vec<f32>; 2] {
    let n = samples(ROAR_SECONDS);
    let seam = samples(1.5);
    let warm = samples(0.5);
    let total = warm + n + seam;
    // A wider fall pours lower.
    let pour = (36.0 / width.max(2.0)).powf(0.25);
    // Three bands of noise, each with its own swells.
    let mut bands = [
        vec![0.0f32; total],
        vec![0.0f32; total],
        vec![0.0f32; total],
    ];
    let mut noise = [
        Noise::new(0x0FA1_0001),
        Noise::new(0x0FA1_0002),
        Noise::new(0x0FA1_0003),
    ];
    let mut rumble = (LowPass::new(60.0 * pour), LowPass::new(60.0 * pour));
    let mut sub = LowPass::new(25.0 * pour);
    let mut hiss = (
        HighPass::new(300.0),
        LowPass::new(2600.0),
        LowPass::new(2600.0),
    );
    let mut spray = (HighPass::new(3500.0), LowPass::new(9000.0));
    for i in 0..total {
        // The deep body: the plunge pool, and a lower thump under it.
        let x = noise[0].sample();
        bands[0][i] = rumble.1.tick(rumble.0.tick(x)) + 0.6 * sub.tick(x);
        // The broad hiss of sheeting water.
        let y = noise[1].sample();
        bands[1][i] = hiss.2.tick(hiss.1.tick(hiss.0.tick(y)));
        // Spray, high and soft.
        let z = noise[2].sample();
        bands[2][i] = spray.1.tick(spray.0.tick(z));
    }
    // Each band to the same loudness before they are weighed against each
    // other, so the weights below are the mix and nothing else.
    for b in bands.iter_mut() {
        let rms = (b[warm..].iter().map(|s| s * s).sum::<f32>() / (total - warm) as f32).sqrt();
        for s in b.iter_mut() {
            *s /= rms.max(1e-9);
        }
    }
    let slow: [(f32, f32); 4] = [(1.0, 0.18), (2.0, 0.12), (3.0, 0.10), (5.0, 0.06)];
    let busy: [(f32, f32); 6] = [
        (2.0, 0.14),
        (3.0, 0.12),
        (5.0, 0.10),
        (8.0, 0.08),
        (13.0, 0.06),
        (19.0, 0.04),
    ];
    let mut near = vec![0.0f32; total];
    for (i, o) in near.iter_mut().enumerate().skip(warm) {
        // Where in the loop this sample sits: the tail past `n` is the
        // loop's head again.
        let j = (i - warm) % n;
        *o = 1.0 * bands[0][i] * swell(j, n, 1, &slow)
            + 0.7 * bands[1][i] * swell(j, n, 2, &busy)
            + 0.25 * bands[2][i] * swell(j, n, 3, &busy);
    }
    // Distance: a two-pole low-pass over the whole signal, before the loop
    // is folded, so its state is continuous across the seam.
    let mut far = near.clone();
    let mut lp = (LowPass::new(ROAR_FAR_CUTOFF), LowPass::new(ROAR_FAR_CUTOFF));
    for s in far.iter_mut() {
        *s = lp.1.tick(lp.0.tick(*s));
    }
    let near = fold_loop(&near[warm..], n, seam);
    let far = fold_loop(&far[warm..], n, seam);
    // One scale for both, from the near one, so the far is the near with
    // the top taken off and not the near made louder. No `finish`: its fade
    // would cut the loop.
    let peak = near.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-6);
    let g = 0.7 / peak;
    [near, far].map(|mut v| {
        for s in v.iter_mut() {
            *s *= g;
        }
        v
    })
}

fn crackle(c: &Crackle) -> Vec<f32> {
    let n = samples(c.seconds.max(0.1));
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0007);
    let mut roar = LowPass::new(350.0);
    let mut pops = Noise::new(0x5EED_0008);
    let mut pop_band = Resonator::new(2800.0, 4.0);
    let mut pop_left = 0usize;
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let env = rise(t, 0.08)
            * if t > c.seconds - 0.15 {
                decay(t - (c.seconds - 0.15), 0.06)
            } else {
                1.0
            };
        if pop_left == 0 && pops.sample().abs() < 0.0012 {
            pop_left = samples(0.002 + 0.004 * pops.sample().abs());
        }
        let pop = if pop_left > 0 {
            pop_left -= 1;
            pops.sample()
        } else {
            0.0
        };
        *out = (roar.tick(noise.sample()) * 5.0 + pop_band.tick(pop) * 2.5) * env;
    }
    synth::finish(&mut out, 0.5);
    out
}

fn wet(w: &Wet) -> Vec<f32> {
    let weight = w.weight.clamp(0.0, 1.0);
    let n = samples(0.12 + 0.2 * weight);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0009);
    let mut low = LowPass::new(900.0);
    let mut plop = Sine::default();
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        low.set(glide(t, 0.1, 1400.0, 300.0));
        let splash = low.tick(noise.sample()) * decay(t, 0.03 + 0.05 * weight);
        let drop = plop.tick(glide(t, 0.08, 320.0, 70.0)) * decay(t, 0.05) * (0.5 + weight);
        *out = splash + drop;
    }
    synth::finish(&mut out, 0.3 + 0.5 * weight);
    out
}

fn splash(s: &Splash) -> Vec<f32> {
    let muffle = 1.0 / (1.0 + s.depth.max(0.0) * 0.5);
    match s.kind {
        // A shot is small and quick: short, bright, its gulp high. A body
        // is long and dark. Told apart by those, not by which is louder: the
        // shot sits with a middling blow (peak 0.45), under a heavy one.
        SplashKind::Shot => slap(&SHOT_SLAP),
        SplashKind::Dive => slap(&DIVE_SLAP),
        SplashKind::Spent => bubbles(muffle),
    }
}

/// What one [`slap`] is made of.
struct Slap {
    seconds: f32,
    /// The burst's low-pass, Hz, as it starts and as it dies.
    bright: [f32; 2],
    /// The burst's high-pass, Hz: what keeps a small splash thin.
    thin: f32,
    /// The burst's decay, seconds.
    wash: f32,
    /// How loud the closing hole is, and its note's start and end, Hz.
    gulp: f32,
    note: [f32; 2],
    peak: f32,
}

const SHOT_SLAP: Slap = Slap {
    seconds: 0.3,
    bright: [8000.0, 3000.0],
    thin: 900.0,
    wash: 0.05,
    gulp: 0.55,
    note: [380.0, 950.0],
    peak: 0.45,
};

const DIVE_SLAP: Slap = Slap {
    seconds: 0.75,
    bright: [1200.0, 250.0],
    thin: 150.0,
    wash: 0.24,
    gulp: 0.3,
    note: [110.0, 260.0],
    peak: 0.55,
};

/// How long a slap takes to reach full: enough that it does not start on a
/// step, which sounds as a tick.
const SLAP_ATTACK: f32 = 0.003;

/// A slap on water: a burst that darkens as it falls, the gulp of the hole
/// closing under it, and drops pattering back.
fn slap(s: &Slap) -> Vec<f32> {
    let &Slap {
        seconds,
        bright: [bright, dull],
        thin,
        wash,
        gulp,
        note: [from, to],
        peak,
    } = s;
    let n = samples(seconds);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_0031);
    let mut low = LowPass::new(bright);
    let mut high = HighPass::new(thin);
    let mut hole = Sine::default();
    let mut drops = Noise::new(0x5EED_0032);
    let mut drop_band = Resonator::new(2400.0, 6.0);
    let pitch = drop_band.impulse_gain();
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        low.set(glide(t, seconds * 0.7, bright, dull));
        let burst = high.tick(low.tick(noise.sample())) * decay(t, wash);
        // The hole the thing made, closing: a note that rises as it shrinks.
        let closing = if t > 0.04 {
            hole.tick(glide(t - 0.04, 0.1, from, to)) * decay(t - 0.04, 0.05) * gulp
        } else {
            0.0
        };
        // Spray coming down again, a few drops at a time.
        let d = drops.sample();
        let tap = if t > 0.1 && d > 0.996 { 1.0 } else { 0.0 };
        let patter = drop_band.tick(tap) * pitch * 0.03 * decay(t - 0.1, 0.16);
        *out = (burst * 1.6 + closing + patter) * rise(t, SLAP_ATTACK);
    }
    synth::finish(&mut out, peak);
    out
}

/// A handful of bubbles: short notes, each rising as it goes.
fn bubbles(muffle: f32) -> Vec<f32> {
    let n = samples(0.42);
    let mut out = vec![0.0f32; n];
    let mut low = LowPass::new(600.0 + 1500.0 * muffle);
    let notes: [(f32, f32); 6] = [
        (0.00, 330.0),
        (0.05, 470.0),
        (0.09, 390.0),
        (0.16, 620.0),
        (0.21, 450.0),
        (0.29, 700.0),
    ];
    let mut voices = [Sine::default(); 6];
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let mut x = 0.0;
        for (voice, (at, pitch)) in voices.iter_mut().zip(notes) {
            let u = t - at;
            if (0.0..0.09).contains(&u) {
                let env = (u / 0.004).min(1.0) * decay(u, 0.022);
                x += voice.tick(glide(u, 0.07, pitch, pitch * 1.9)) * env;
            }
        }
        *out = low.tick(x);
    }
    synth::finish(&mut out, 0.22 + 0.2 * muffle);
    out
}

fn gust(g: &Gust) -> Vec<f32> {
    let len = frames(g.frames.max(6));
    let n = samples(len + 0.1);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5EED_000A);
    let mut band = Resonator::new(500.0, 1.5);
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let u = (t / len).min(1.0);
        let f = 300.0 + 700.0 * (u * std::f32::consts::PI).sin();
        band.set(f, 1.2);
        let env = (u * std::f32::consts::PI).sin().max(0.0)
            * if t > len { decay(t - len, 0.05) } else { 1.0 };
        *out = band.tick(noise.sample()) * env;
    }
    synth::finish(&mut out, 0.2 + 0.5 * g.weight);
    out
}

/// How fast down a wall a scrape is at its brightest, quickest and loudest,
/// in metres a second: a slide at the wall slide's own fall cap and over.
const SCRAPE_FULL: f32 = 6.0;

fn scrape(s: &Scrape) -> Vec<f32> {
    let pace = (s.speed.max(0.0) / SCRAPE_FULL).min(1.0);
    let u = s.material.underfoot();
    let len = frames(s.frames.max(2));
    let n = samples(len + 0.03);
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5C2A_0001 ^ (s.material as u32) << 8 ^ s.seed as u32);
    // The face's own band, lifted by the pace: a slow drag is a low grind, a
    // fast one a hiss.
    let lift = 0.7 + 0.8 * pace;
    let mut low = LowPass::new((u.band.1 * lift).min(16_000.0));
    let mut high = HighPass::new(u.band.0 * 0.5 * lift);
    // The glove and the boot on it: a low rub under the texture.
    let mut rub = LowPass::new(160.0 + 240.0 * pace);
    // Stick and slip: catches a second, more the faster it goes, each one a
    // little burst of the band dying in a few milliseconds.
    let catch = (25.0 + 70.0 * pace) / synth::RATE as f32;
    let let_go = decay(1.0 / synth::RATE as f32, 0.006);
    let mut grip = 0.0f32;
    let texture = u.texture.max(0.3);
    for (i, out) in out.iter_mut().enumerate() {
        let t = i as f32 / synth::RATE as f32;
        let env = rise(t, 0.012) * if t < len { 1.0 } else { decay(t - len, 0.012) };
        if noise.sample() * 0.5 + 0.5 < catch {
            grip = 1.0;
        }
        grip *= let_go;
        let hiss = high.tick(low.tick(noise.sample())) * (0.3 + 0.7 * grip);
        let body = rub.tick(noise.sample()) * (0.4 + 0.4 * grip);
        *out = (hiss * texture + body * 0.6) * env;
    }
    // Under a footfall: a slide is heard for as long as it lasts, so it has
    // to sit under everything that happens while it does.
    synth::finish(&mut out, 0.07 + 0.20 * pace);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(v: &[f32]) -> f32 {
        v.iter().fold(0.0f32, |m, s| m.max(s.abs()))
    }

    use crate::spectrum::centroid;

    /// The loudest 50 ms, root mean square.
    fn loudest(v: &[f32]) -> f32 {
        let n = samples(0.05);
        v.windows(n)
            .step_by(n / 10)
            .map(|w| (w.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt())
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_shot_into_water_is_quieter_than_a_heavy_blow() {
        let splash = |kind| {
            Patch::Splash(Splash {
                kind,
                depth: 0.0,
                travel: [0.0, 0.0],
            })
            .render()
        };
        let heavy = Patch::Strike(Strike {
            material: Material::Flesh,
            weight: 0.9,
            sharp: 0.5,
            size: FIGHTER,
        })
        .render();
        let shot = splash(SplashKind::Shot);
        let dive = splash(SplashKind::Dive);
        for v in [&shot, &dive] {
            assert!(peak(v) < peak(&heavy) * 0.75);
            assert!(loudest(v) < loudest(&heavy) * 0.75);
            assert_eq!(v[0], 0.0, "starts on a step");
        }
        println!(
            "CENTROID {} {} {} {}",
            centroid(&shot),
            centroid(&dive),
            loudest(&shot),
            loudest(&dive)
        );
        // Apart by shape: the body's is over twice as long and far darker.
        assert!(dive.len() > 2 * shot.len());
        assert!(centroid(&dive) < centroid(&shot) * 0.7);
    }

    #[test]
    fn the_roar_loops_without_a_step() {
        for far in [false, true] {
            let v = Patch::Roar(Roar { width: 36.0, far }).render();
            assert_eq!(v.len(), samples(ROAR_SECONDS));
            // The join is one more step of the signal: no bigger than the
            // biggest the signal makes anywhere else.
            let join = (v[0] - v[v.len() - 1]).abs();
            let biggest = v.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
            assert!(join <= biggest, "far {far}: join {join} against {biggest}");
            assert!(peak(&v) > 0.05 && peak(&v) <= 0.71);
        }
    }

    #[test]
    fn the_far_roar_is_the_near_one_with_the_top_off() {
        let near = Patch::Roar(Roar {
            width: 36.0,
            far: false,
        })
        .render();
        let far = Patch::Roar(Roar {
            width: 36.0,
            far: true,
        })
        .render();
        let (cn, cf) = (centroid(&near), centroid(&far));
        assert!(cf < cn * 0.5, "far {cf} Hz against near {cn} Hz");
        assert!(cf < 250.0, "far is mostly rumble: {cf} Hz");
        assert!(cn > 200.0, "near has its hiss: {cn} Hz");
    }

    #[test]
    fn the_roar_swells_and_a_wider_fall_pours_lower() {
        let v = Patch::Roar(Roar {
            width: 36.0,
            far: false,
        })
        .render();
        // Half-second loudnesses differ: it is alive, not static.
        let seg = samples(0.5);
        let rms: Vec<f32> = v
            .chunks(seg)
            .map(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt())
            .collect();
        let (lo, hi) = rms
            .iter()
            .fold((f32::MAX, 0.0f32), |(a, b), r| (a.min(*r), b.max(*r)));
        assert!(hi > lo * 1.3, "flat: {lo}..{hi}");
        let narrow = Patch::Roar(Roar {
            width: 6.0,
            far: true,
        })
        .render();
        let wide = Patch::Roar(Roar {
            width: 36.0,
            far: true,
        })
        .render();
        assert!(centroid(&wide) < centroid(&narrow));
    }

    #[test]
    fn every_patch_renders_something_finite_at_its_peak() {
        let all = [
            Patch::Strain(Strain {
                frames: 75,
                hauls: Hauls::Turn,
            }),
            Patch::Tumble(Tumble {
                frames: 30,
                weight: 1.0,
            }),
            Patch::Plough(Plough {
                speed: 21.0,
                frames: 18,
                seed: 3,
            }),
            Patch::Strike(Strike {
                weight: 0.5,
                sharp: 0.5,
                material: Material::Flesh,
                size: FIGHTER,
            }),
            Patch::Whoosh(Whoosh {
                frames: 20,
                size: FIGHTER,
                rising: true,
                weight: 0.5,
            }),
            Patch::Growl(Growl {
                frames: 30,
                size: 5.0,
            }),
            Patch::Ring(Ring { pitch: 1800.0 }),
            Patch::Rumble(Rumble {
                frames: 12,
                size: 2.0,
            }),
            Patch::Ascend(Ascend),
            Patch::Crackle(Crackle { seconds: 0.4 }),
            Patch::Wet(Wet { weight: 0.5 }),
            Patch::Gust(Gust {
                frames: 20,
                weight: 0.5,
            }),
            Patch::Step(Step {
                weight: 0.3,
                material: Material::Stone,
                size: FIGHTER,
                seed: 1,
            }),
            Patch::Scrape(Scrape {
                speed: 4.0,
                material: Material::Stone,
                frames: 8,
                seed: 1,
            }),
        ];
        for p in all {
            let v = p.render();
            assert!(v.len() > 100, "{}", p.name());
            assert!(v.iter().all(|s| s.is_finite()), "{}", p.name());
            assert!(peak(&v) > 0.1, "{} is silent", p.name());
        }
    }

    #[test]
    fn the_advancement_chime_is_about_a_second_and_a_half_bright_and_gone_at_the_end() {
        let v = ascend();
        let seconds = v.len() as f32 / synth::RATE as f32;
        assert!((1.4..1.7).contains(&seconds), "{seconds}");
        assert!(v.iter().all(|s| s.is_finite()));
        assert!((0.6..=0.71).contains(&peak(&v)), "{}", peak(&v));
        // It has gone by the end, and its top is bright.
        let n = samples(0.1);
        assert!(peak(&v[v.len() - n..]) < 0.02);
        assert!(centroid(&v) > 400.0, "{}", centroid(&v));
    }

    #[test]
    fn a_faster_slide_scrapes_brighter_and_louder() {
        let at = |speed: f32| {
            scrape(&Scrape {
                speed,
                material: Material::Stone,
                frames: 8,
                seed: 3,
            })
        };
        let (slow, fast) = (at(1.0), at(6.0));
        assert!(peak(&fast) > peak(&slow));
        assert!(
            centroid(&fast) > centroid(&slow),
            "{} vs {}",
            centroid(&fast),
            centroid(&slow)
        );
        // As long as the grain it was asked for, and a short tail.
        assert_eq!(slow.len(), samples(frames(8) + 0.03));
    }

    #[test]
    fn a_scrape_sits_under_a_footfall() {
        let scraping = scrape(&Scrape {
            speed: 6.0,
            material: Material::Rock,
            frames: 8,
            seed: 1,
        });
        let landing = step(&Step {
            weight: 0.6,
            material: Material::Rock,
            size: FIGHTER,
            seed: 1,
        });
        assert!(peak(&scraping) < peak(&landing));
    }

    #[test]
    fn a_heavier_blow_is_louder_and_longer() {
        let light = strike(&Strike {
            weight: 0.2,
            sharp: 0.3,
            material: Material::Flesh,
            size: FIGHTER,
        });
        let heavy = strike(&Strike {
            weight: 0.9,
            sharp: 0.3,
            material: Material::Flesh,
            size: FIGHTER,
        });
        assert!(peak(&heavy) > peak(&light));
        assert!(heavy.len() > light.len());
    }

    #[test]
    fn a_bigger_body_rings_lower() {
        let small = strike(&Strike {
            weight: 0.5,
            sharp: 0.3,
            material: Material::Hide,
            size: 0.6,
        });
        let big = strike(&Strike {
            weight: 0.5,
            sharp: 0.3,
            material: Material::Hide,
            size: 9.0,
        });
        assert!(
            centroid(&small) > centroid(&big) * 1.5,
            "{} vs {}",
            centroid(&small),
            centroid(&big)
        );
    }

    #[test]
    fn an_edge_is_brighter_than_a_club() {
        let edge = strike(&Strike {
            weight: 0.5,
            sharp: 1.0,
            material: Material::Flesh,
            size: FIGHTER,
        });
        let club = strike(&Strike {
            weight: 0.5,
            sharp: 0.0,
            material: Material::Flesh,
            size: FIGHTER,
        });
        assert!(
            centroid(&edge) > centroid(&club),
            "{} vs {}",
            centroid(&edge),
            centroid(&club)
        );
    }

    #[test]
    fn a_shield_rings_longer_than_flesh() {
        let shield = strike(&Strike {
            weight: 0.5,
            sharp: 0.5,
            material: Material::Shield,
            size: FIGHTER,
        });
        let flesh = strike(&Strike {
            weight: 0.5,
            sharp: 0.5,
            material: Material::Flesh,
            size: FIGHTER,
        });
        // Energy left after 80 ms, as a share of the peak.
        let late = |v: &[f32]| peak(&v[samples(0.08).min(v.len() - 1)..]) / peak(v);
        assert!(
            late(&shield) > late(&flesh) * 2.0,
            "{} vs {}",
            late(&shield),
            late(&flesh)
        );
    }

    #[test]
    fn a_telegraph_is_exactly_as_long_as_its_startup() {
        for f in [12u16, 30, 45] {
            let v = whoosh(&Whoosh {
                frames: f,
                size: FIGHTER,
                rising: true,
                weight: 0.5,
            });
            let len = frames(f);
            // Loudest in the last tenth before the cut, quiet soon after.
            let before = peak(&v[samples(len * 0.9)..samples(len)]);
            let after = peak(&v[samples(len + 0.025)..]);
            assert!(
                before > peak(&v) * 0.7,
                "{f} frames: {before} of {}",
                peak(&v)
            );
            assert!(after < before * 0.3, "{f} frames: {after} after the cut");
        }
    }

    /// The tail's three warnings, at the lengths it ships with.
    fn warnings() -> [(Hauls, u16); 3] {
        let fall = sim::breed::quarry::STRIKES as u16;
        let t = |v: i32| v as u16;
        [
            (Hauls::Turn, t(sim::tuning::quarry_roll_warns())),
            (Hauls::Rear { fall }, t(sim::breed::quarry::lands_at())),
            (Hauls::Draw, t(sim::tuning::quarry_cocks())),
        ]
    }

    /// **Which blow is coming is told in the first third of its warning**, by
    /// where the sound sits and not by how long it goes on: the roll's under
    /// the slam's and the slam's under the sweep's, each by 1.7 times in
    /// centroid, and each heard from the start.
    #[test]
    fn the_three_warnings_differ_in_their_first_third() {
        let [turn, rear, draw] = warnings().map(|(hauls, f)| {
            let v = strain(&Strain { frames: f, hauls });
            let third = v[..samples(frames(f) / 3.0)].to_vec();
            assert!(loudest(&third) > 0.1, "{hauls:?} is faint at first");
            centroid(&third)
        });
        println!("first thirds: roll {turn:.0}, slam {rear:.0}, sweep {draw:.0} Hz");
        assert!(rear > 1.7 * turn, "roll {turn}, slam {rear}");
        assert!(draw > 1.7 * rear, "slam {rear}, sweep {draw}");
        let lengths = warnings().map(|w| w.1);
        assert!(lengths[0] > lengths[1] && lengths[1] > lengths[2]);
    }

    #[test]
    fn a_warning_is_cut_where_it_ends_and_a_rear_holds_its_breath() {
        for (hauls, f) in warnings() {
            let v = strain(&Strain { frames: f, hauls });
            let len = frames(f);
            assert!(v.len() <= samples(len + 0.05) + 1);
            assert!(peak(&v[samples(len + 0.04)..]) < 0.1, "{hauls:?} runs on");
        }
        let (rear, f) = warnings()[1];
        let v = strain(&Strain {
            frames: f,
            hauls: rear,
        });
        let at = |from: u16, to: u16| loudest(&v[samples(frames(from))..samples(frames(to))]);
        let top = f - sim::breed::quarry::STRIKES as u16;
        // The breath at the top of it, between the rise and the fall.
        assert!(at(top - 6, top) < 0.2 * at(top - 30, top - 14));
        assert!(at(top - 6, top) < 0.2 * at(f - 8, f));
    }

    #[test]
    fn the_crossing_is_heavier_than_a_landing_and_under_its_warning() {
        let tumble = |frames, weight| tumble(&Tumble { frames, weight });
        let (cross, slam) = (tumble(30, 1.0), tumble(10, 0.7));
        assert!(loudest(&cross) > loudest(&slam));
        assert!(cross.len() > slam.len());
        let (hauls, frames) = warnings()[0];
        assert!(centroid(&strain(&Strain { frames, hauls })) > centroid(&cross));
    }

    #[test]
    fn a_plough_joins_itself_and_grows_with_speed() {
        let piece = |speed, seed| {
            plough(&Plough {
                speed,
                frames: 18,
                seed,
            })
        };
        let (slow, fast) = (piece(4.0, 1), piece(21.0, 1));
        assert!(loudest(&fast) > 1.5 * loudest(&slow));
        assert!(centroid(&fast) > centroid(&slow));
        // Laid end to end as the cues lay them, it never drops away.
        let every = samples(frames(12));
        let mut run = vec![0.0f32; every * 20 + fast.len()];
        for k in 0..20 {
            for (i, x) in piece(21.0, k as u8).iter().enumerate() {
                run[k * every + i] += x;
            }
        }
        let n = samples(0.05);
        let levels: Vec<f32> = run[every..every * 19]
            .chunks(n)
            .filter(|w| w.len() == n)
            .map(|w| (w.iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt())
            .collect();
        let most = levels.iter().fold(0.0f32, |m, &x| m.max(x));
        let least = levels.iter().fold(f32::MAX, |m, &x| m.min(x));
        assert!(least > most * 0.45, "{least} to {most}");
    }

    /// The share of a sound's energy that comes after `t` seconds.
    fn tail(v: &[f32], t: f32) -> f32 {
        let k = samples(t).min(v.len());
        let all: f32 = v.iter().map(|s| s * s).sum();
        let late: f32 = v[k..].iter().map(|s| s * s).sum();
        late / all.max(1e-12)
    }

    const FLOORS: [Material; 10] = [
        Material::Stone,
        Material::Rock,
        Material::Earth,
        Material::Grass,
        Material::Sand,
        Material::Snow,
        Material::Ash,
        Material::Peat,
        Material::Water,
        Material::Wood,
    ];

    #[test]
    fn the_ground_does_not_ring() {
        // **Footsteps sounded like pans.** A footfall was a blow on the
        // floor's material at a fighter's size, and stone's modes rang a
        // fifth of a second at 540, 860 and 1300 Hz: a pan. The ground is
        // held on every side and takes a step: whatever it is, almost all of
        // a step -- a walk or a hard landing -- is over in a tenth of a
        // second. Water's splash is the longest.
        for material in FLOORS {
            for weight in [0.3, 1.0] {
                let v = Patch::Step(Step {
                    weight,
                    material,
                    size: FIGHTER,
                    seed: 3,
                })
                .render();
                let late = tail(&v, 0.12);
                // A splash is spray, not a tone: allowed to hang a little.
                let allowed = if material == Material::Water {
                    0.2
                } else {
                    0.05
                };
                assert!(
                    late < allowed,
                    "a step on {} at weight {weight} still has {:.0}% of itself after 120 ms",
                    material.name(),
                    late * 100.0
                );
            }
        }
        // And the blow it replaced did ring, which is why this exists.
        let old = Patch::Strike(Strike {
            weight: 0.3,
            sharp: 0.15,
            material: Material::Stone,
            size: FIGHTER,
        })
        .render();
        assert!(tail(&old, 0.12) > 0.05);
    }

    #[test]
    fn a_walk_is_quieter_than_a_blow() {
        let walk = Patch::Step(Step {
            weight: 0.3,
            material: Material::Stone,
            size: FIGHTER,
            seed: 0,
        })
        .render();
        let poke = Patch::Strike(Strike {
            weight: 0.2,
            sharp: 0.5,
            material: Material::Flesh,
            size: FIGHTER,
        })
        .render();
        assert!(
            peak(&walk) < 0.6 * peak(&poke),
            "{} {}",
            peak(&walk),
            peak(&poke)
        );
    }

    #[test]
    fn two_steps_are_not_one_sample() {
        let at = |seed| {
            Patch::Step(Step {
                weight: 0.3,
                material: Material::Grass,
                size: FIGHTER,
                seed,
            })
            .render()
        };
        assert_ne!(at(1), at(2));
    }

    #[test]
    fn a_floor_sounds_like_itself() {
        // Grit and grass are brighter than a dull earth thud.
        let c = |material| {
            centroid(
                &Patch::Step(Step {
                    weight: 0.3,
                    material,
                    size: FIGHTER,
                    seed: 5,
                })
                .render(),
            )
        };
        assert!(c(Material::Grass) > c(Material::Earth));
        assert!(c(Material::Rock) > c(Material::Earth));
    }
}

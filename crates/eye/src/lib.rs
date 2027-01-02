//! **The quick eye**: a small, plain picture from a fighter's own camera,
//! drawn on the processor from the same boxes and land the simulation stands
//! on, in milliseconds. No GPU, no engine.
//!
//! It exists so that something playing the game without a screen -- an AI
//! playtester -- can see roughly what a player would see at every decision
//! (`docs/design/plans/world-engagement.md` 4c). It is not the game's picture
//! and does not try to be: flat shading, one sun, a depth fog, the arena's own
//! sky and palette, and nothing that moves but bodies.
//!
//! ```text
//! let img = eye::draw(&world, 0, 320, 180);
//! img.write_png("eye.png")?;
//! ```
//!
//! **The camera is the game's.** The eye comes out of `view::CameraRig`, which
//! asks `sim::camera::eye_under` and then pulls the arm in from walls exactly
//! as the game does, and the vertical field of view is the game's default
//! (58 degrees). Where the fighter is looking is not in the `World` (it is the
//! mouse), so it is a [`Look`]; by default the fighter looks at the nearest
//! creature, or along their own facing, from the game's starting pitch.
//!
//! **Everything is asked of the terrain**: the land is `Terrain::relief_at`
//! on a grid laid out in rings round the eye, every solid is
//! `Terrain::around`, and a drift is a raised solid like any other. Creatures
//! are their species' part boxes at the rig's pose; critters their body box; bred creatures their own (`breed::world::boxes`).

mod climb;
mod distant;
mod ground;
mod growth;
mod hunter;
mod marks;
mod pods;
mod raster;
mod scene;
mod spells;
mod waders;
pub mod words;

static WAY_MARKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the lit way (stakes, banners) is drawn: the game's `--way none` draws none,
/// and the tester's picture must match it. Off by default, as the game's default look is
/// none (`game::camp::guidance::WAY_LOOK`); on with `play --way stakes`.
pub fn set_way_marks(on: bool) {
    WAY_MARKS.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn way_marks() -> bool {
    WAY_MARKS.load(std::sync::atomic::Ordering::Relaxed)
}

pub use distant::{Distant, distant, id_of_critter};

/// The pinhole camera the picture is drawn from, for reading where a world
/// point falls on it without drawing (`tell`'s narrator).
pub use raster::Canvas;

// Share the exact contact condition and action line with prose.
pub use scene::Label;
pub use spells::Bright;
pub use view::hud::{SEED_CATCH, under_seed};

use sim::{Input, World};

/// Where a fighter is looking: the mouse, as the simulation takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// Yaw, in 1/65536 of a turn. Zero looks down +x, increasing toward +z.
    pub aim: u16,
    /// Pitch, in 1/65536 of a turn. Negative is below the horizon.
    pub pitch: i16,
}

impl Look {
    /// From degrees: yaw as the simulation counts it, pitch positive up.
    pub fn degrees(yaw: f32, pitch: f32) -> Look {
        Look {
            aim: view::aim_from_radians(yaw.to_radians()),
            pitch: view::pitch_from_radians(pitch.to_radians()),
        }
    }

    /// The look of an `Input`: what the wire carries.
    pub fn of(input: Input) -> Look {
        Look {
            aim: input.aim,
            pitch: input.pitch,
        }
    }

    /// Looking from a fighter's feet at a point: yaw straight at it, and the
    /// pitch that puts it on the crosshair from about where the eye rides
    /// (two and a half metres up), held between a steep glance down and a
    /// slight look up.
    pub fn toward(from: [f32; 3], at: [f32; 3]) -> Look {
        let (dx, dz) = (at[0] - from[0], at[2] - from[2]);
        let yaw = dz.atan2(dx);
        let pitch = (at[1] - (from[1] + 2.5))
            .atan2((dx * dx + dz * dz).sqrt().max(0.5))
            .clamp(-0.5, 0.2);
        Look {
            aim: view::aim_from_radians(yaw),
            pitch: view::pitch_from_radians(pitch),
        }
    }
}

/// How to draw.
#[derive(Clone, Debug)]
pub struct Options {
    pub w: usize,
    pub h: usize,
    /// Where the fighter looks. `None`: at the nearest creature, else along
    /// their facing.
    pub look: Option<Look>,
    /// Vertical field of view, degrees. The game's default.
    pub fov_degrees: f32,
    /// A crosshair and a label at each creature's head and over each other
    /// fighter.
    pub overlay: bool,
    /// With the overlay, whether names and distances are written over
    /// bodies. Off, only the crosshair is drawn: what a player sees.
    pub names: bool,
    /// How far out the land and boxes are drawn, in metres.
    pub range: f32,
    /// The Meadow's records, drawn as the herd they are (`eye::distant`).
    pub distant: Vec<Distant>,
    /// **Read back, not looked at**: only the depth and tags of the even rows
    /// are drawn, and no colour is finished ([`Image::px`] is black). What
    /// `play::seen` reads to know which ground was on the screen, at half the
    /// cost, and the same value for every pixel it reads.
    pub survey: bool,
}

impl Options {
    pub fn new(w: usize, h: usize) -> Options {
        Options {
            w,
            h,
            look: None,
            fov_degrees: 58.0,
            overlay: true,
            names: true,
            range: 300.0,
            distant: Vec::new(),
            survey: false,
        }
    }
}

/// A finished picture.
#[derive(Clone, Debug)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 3]>,
    /// What was labelled, where, if the overlay was on: so a caller can say
    /// in words what the picture shows (`name`, pixel, metres away).
    pub labels: Vec<Label>,
    /// The shots, fires and swings on it, widest on the screen first.
    pub bright: Vec<Bright>,
    /// The lights standing in the place that are on it.
    pub lamps: Vec<Bright>,
    /// What each pixel is and how far: what [`words::describe`] reads.
    pub depth: words::Depth,
}

impl Image {
    /// The pixel at (x, y).
    pub fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.px[y * self.w + x]
    }

    /// The same picture, each pixel `k` times as wide and tall.
    pub fn scaled(&self, k: usize) -> Image {
        let (w, h) = (self.w * k, self.h * k);
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(self.px[(y / k) * self.w + x / k]);
            }
        }
        Image {
            w,
            h,
            px,
            labels: Vec::new(),
            bright: Vec::new(),
            lamps: Vec::new(),
            depth: self.depth.clone(),
        }
    }

    /// PNG bytes.
    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Fast);
            let mut wr = enc.write_header().expect("png header");
            let flat: Vec<u8> = self.px.iter().flatten().copied().collect();
            wr.write_image_data(&flat).expect("png data");
        }
        out
    }

    /// Write a PNG file.
    pub fn write_png(&self, path: &str) -> std::io::Result<()> {
        std::fs::write(path, self.to_png())
    }
}

/// The picture from seat `seat`'s camera, `w` by `h`, with the overlay.
pub fn draw(world: &World, seat: usize, w: usize, h: usize) -> Image {
    draw_with(world, seat, &Options::new(w, h))
}

/// [`draw`], with every choice named.
pub fn draw_with(world: &World, seat: usize, opts: &Options) -> Image {
    scene::draw(world, seat, opts)
}

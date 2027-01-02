//! **Where things fall on the player's screen**, with no picture drawn.
//!
//! The camera is the game's own: [`view::CameraRig`] puts the eye where it
//! puts it in the game (and in `eye::draw`), and [`eye::Canvas`] is the
//! pinhole that `eye` draws through. [`Camera::of`] builds both for a frame;
//! [`Projected`] is what a box or a point looks like through it: where it
//! sits as shares of the width and height, how many pixels across it is,
//! whether it is off the screen, and what of the screen's own furniture it
//! lies under (the hint bar, a hit number, the fighter's own body).
//!
//! The words for "a speck" and "small" are [`size_word`], a pure function of
//! three numbers so that the threshold can be read and tested on its own.

use sim::aim;
use sim::{Fx, Input, V3, World};

/// The screen the game's layouts are written for: their pixel sizes are "at
/// 760 tall" (`view::hits`), scaled by the real height over this.
pub const DESIGN_HEIGHT: f32 = 760.0;

/// A fighter, standing, in metres (the sound crate's own figure for one).
pub const FIGHTER_HEIGHT: f32 = 1.8;
/// And how wide a body the camera draws round one.
pub const FIGHTER_WIDTH: f32 = 0.8;

/// A thing under this many pixels across is called a speck, by default.
pub const SPECK_PX: f32 = 12.0;
/// A thing under this share of the screen's height is called small.
pub const SMALL_SHARE: f32 = 0.03;

/// The hint bar's place, at 760 tall: the game's card is a column centred on
/// the screen, 120 px up from the bottom (`game::course_hint`), and about as
/// wide and tall as two lines of the move's name and its keys, grown by 1.5.
/// The card is laid out by the game's UI, not by a pure function, so these
/// two numbers are the narrator's own measure of it.
pub const HINT_BOTTOM: f32 = 120.0;
pub const HINT_SIZE: [f32; 2] = [420.0, 70.0];

/// A rectangle on the screen, in pixels, `y` down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Rect {
    pub fn width(&self) -> f32 {
        self.x1 - self.x0
    }

    pub fn height(&self) -> f32 {
        self.y1 - self.y0
    }

    pub fn middle(&self) -> [f32; 2] {
        [(self.x0 + self.x1) * 0.5, (self.y0 + self.y1) * 0.5]
    }

    /// Do the two share any area?
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    /// The share of this rectangle that `o` covers, 0 to 1.
    pub fn covered_by(&self, o: &Rect) -> f32 {
        let w = (self.x1.min(o.x1) - self.x0.max(o.x0)).max(0.0);
        let h = (self.y1.min(o.y1) - self.y0.max(o.y0)).max(0.0);
        let own = self.width() * self.height();
        if own <= 0.0 { 0.0 } else { w * h / own }
    }
}

/// How small a thing is, in the narrator's two words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// At or under the `--px` size: a few dots.
    Speck,
    /// Under 3 % of the screen's height.
    Small,
}

impl Size {
    pub fn word(self) -> &'static str {
        match self {
            Size::Speck => "a speck",
            Size::Small => "small",
        }
    }
}

/// **The words for a size**: `across_px` is how many pixels the thing is
/// across (its larger side), `screen_h` the screen's height, `speck_px` the
/// size at or under which it is a speck. A speck is also small; the speck wins.
pub fn size_word(across_px: f32, screen_h: f32, speck_px: f32) -> Option<Size> {
    if across_px <= speck_px {
        Some(Size::Speck)
    } else if across_px < SMALL_SHARE * screen_h {
        Some(Size::Small)
    } else {
        None
    }
}

/// Where a thing is, as far as the player is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On the screen and nothing in the way.
    On,
    /// Partly on it.
    Partly,
    /// Entirely off it, past this edge.
    Off(Edge),
    /// Behind the camera.
    Behind,
    /// On the screen, but something solid stands between the fighter and it.
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub fn word(self) -> &'static str {
        match self {
            Edge::Top => "above the top edge",
            Edge::Bottom => "below the bottom edge",
            Edge::Left => "past the left edge",
            Edge::Right => "past the right edge",
        }
    }
}

/// **A thing as the camera shows it** (the narrator's `Projected`, after
/// the game crate's step of the same name for the bars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projected {
    /// The pixels it covers, if any corner is in front of the camera.
    pub rect: Option<Rect>,
    /// Its middle as shares of the width and height (0 to 1 is on the
    /// screen), `y` down.
    pub share: Option<[f32; 2]>,
    /// Pixels across: the larger side of its rectangle.
    pub across: f32,
    /// Metres from the camera to its middle.
    pub depth: f32,
    pub place: Place,
}

impl Projected {
    /// Is any of it on the screen and clear?
    pub fn seen(&self) -> bool {
        matches!(self.place, Place::On | Place::Partly)
    }

    /// Its size as a word, for this screen.
    pub fn size_word(&self, screen_h: f32, speck_px: f32) -> Option<Size> {
        size_word(self.across, screen_h, speck_px)
    }
}

/// The camera a fighter has on one frame.
pub struct Camera {
    canvas: eye::Canvas,
    pub w: usize,
    pub h: usize,
    /// The fighter's own body, as the screen shows it; none when the camera
    /// has taken it away.
    pub own: Option<Rect>,
}

/// A world point in the renderer's floats.
pub fn v3(p: V3) -> [f32; 3] {
    [
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    ]
}

/// And back, for asking the simulation.
pub fn fx3(p: [f32; 3]) -> V3 {
    let fx = |v: f32| Fx::from_raw((v * 65536.0) as i32);
    V3::new(fx(p[0]), fx(p[1]), fx(p[2]))
}

impl Camera {
    /// The camera of seat `seat` in `world`, looking as `input` looks,
    /// `w` by `h` pixels: the rig asked as `eye::draw` asks it.
    pub fn of(world: &World, seat: usize, input: Input, w: usize, h: usize) -> Camera {
        let seat = seat.min(world.players.len() - 1);
        let player = world.players[seat];
        let ground = world.terrain();
        let vfov = 58.0_f32.to_radians();
        let mut rig = view::CameraRig::new(view::camera::RigConfig {
            fov: vfov,
            ..view::camera::RigConfig::default()
        });
        let feet = v3(player.pos);
        let framing = rig.update_around(
            1.0 / 60.0,
            feet,
            view::radians_from_aim(input.aim),
            view::radians_from_pitch(input.pitch),
            view::Surroundings {
                beasts: &world.monsters,
                aboard: player.aboard(),
                aloft: player.aloft.to_f32_for_render(),
                clear: player.clear.to_f32_for_render(),
                over: player.over,
                carried: player.carry_yaw.to_f32_for_render(),
                floored: false,
                arena: ground,
            },
        );
        let mut cam = Camera::looking(w, h, framing.eye, framing.look_at);
        if framing.hidden < 0.9 {
            let a = [
                feet[0] - FIGHTER_WIDTH * 0.5,
                feet[1],
                feet[2] - FIGHTER_WIDTH * 0.5,
            ];
            let b = [
                feet[0] + FIGHTER_WIDTH * 0.5,
                feet[1] + FIGHTER_HEIGHT,
                feet[2] + FIGHTER_WIDTH * 0.5,
            ];
            cam.own = cam.of_box(a, b).rect;
        }
        cam
    }

    /// A camera at `eye` with `look_at` at the middle of the screen, the
    /// game's field of view (58 degrees up and down), `w` by `h` pixels.
    pub fn looking(w: usize, h: usize, eye: [f32; 3], look_at: [f32; 3]) -> Camera {
        Camera {
            canvas: eye::Canvas::new(w, h, 58.0_f32.to_radians(), eye, look_at),
            w,
            h,
            own: None,
        }
    }

    /// The scale of this screen against the 760-pixel one the layouts use.
    pub fn k(&self) -> f32 {
        self.h as f32 / DESIGN_HEIGHT
    }

    /// The whole screen as a rectangle.
    pub fn screen(&self) -> Rect {
        Rect {
            x0: 0.0,
            y0: 0.0,
            x1: self.w as f32,
            y1: self.h as f32,
        }
    }

    /// A point on the picture: pixels right and down, and metres ahead.
    pub fn project(&self, p: [f32; 3]) -> Option<(f32, f32, f32)> {
        self.canvas.project(p)
    }

    /// A box (low corner, high corner) as the camera shows it. A box part
    /// behind the camera runs off the sides, as the game's bars treat one.
    pub fn of_box(&self, lo: [f32; 3], hi: [f32; 3]) -> Projected {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut behind = false;
        for corner in 0..8u8 {
            let pick = |bit: u8, i: usize| if corner & bit == 0 { lo[i] } else { hi[i] };
            match self.project([pick(1, 0), pick(2, 1), pick(4, 2)]) {
                Some((x, y, _)) => {
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
                None => behind = true,
            }
        }
        let middle = [
            (lo[0] + hi[0]) * 0.5,
            (lo[1] + hi[1]) * 0.5,
            (lo[2] + hi[2]) * 0.5,
        ];
        let depth = self.canvas.to_cam(middle)[2];
        if x0 > x1 {
            return Projected {
                rect: None,
                share: None,
                across: 0.0,
                depth,
                place: Place::Behind,
            };
        }
        if behind {
            // Partly behind the camera: it runs off the sides.
            let half = self.w as f32 * 0.5;
            if x0 < half {
                x0 = x0.min(0.0);
            }
            if x1 > half {
                x1 = x1.max(self.w as f32);
            }
        }
        let rect = Rect { x0, y0, x1, y1 };
        let m = rect.middle();
        Projected {
            rect: Some(rect),
            share: Some([m[0] / self.w as f32, m[1] / self.h as f32]),
            across: rect.width().max(rect.height()),
            depth,
            place: self.place_of(&rect),
        }
    }

    /// A point as the camera shows it (no extent).
    pub fn of_point(&self, p: [f32; 3]) -> Projected {
        self.of_box(p, p)
    }

    fn place_of(&self, r: &Rect) -> Place {
        let s = self.screen();
        if !r.overlaps(&s) {
            let m = r.middle();
            let (dx, dy) = (
                if m[0] < 0.0 {
                    -m[0]
                } else {
                    (m[0] - s.x1).max(0.0)
                },
                if m[1] < 0.0 {
                    -m[1]
                } else {
                    (m[1] - s.y1).max(0.0)
                },
            );
            return Place::Off(if dy >= dx {
                if m[1] < 0.0 { Edge::Top } else { Edge::Bottom }
            } else if m[0] < 0.0 {
                Edge::Left
            } else {
                Edge::Right
            });
        }
        if r.covered_by(&s) < 0.999 && (r.x0 < 0.0 || r.y0 < 0.0 || r.x1 > s.x1 || r.y1 > s.y1) {
            Place::Partly
        } else {
            Place::On
        }
    }

    /// The hint bar's rectangle on this screen.
    pub fn hint_bar(&self) -> Rect {
        let k = self.k();
        let (w, h) = (HINT_SIZE[0] * k, HINT_SIZE[1] * k);
        let x = (self.w as f32 - w) * 0.5;
        let y = self.h as f32 - HINT_BOTTOM * k - h;
        Rect {
            x0: x,
            y0: y,
            x1: x + w,
            y1: y + h,
        }
    }
}

/// Is the point on the fighter's screen and not behind anything solid: the
/// simulation's own answer (`aim::in_view`).
pub fn in_view(world: &World, seat: usize, input: Input, at: V3) -> bool {
    let stones = sim::stones::gather(&world.players);
    let ground = world.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &world.players,
        effects: &world.effects,
        quarry: &world.monsters,
        critters: &world.critters,
        bred: Default::default(),
        arena: &ground,
    };
    aim::in_view(seat, input, at, sim::tuning::SCREEN_HALF_VIEW, &scene)
}

/// A number of `digits` figures, `tall` pixels high, whose middle is at
/// `at`, as the rectangle it fills (a figure is about 0.6 of its height
/// wide).
pub fn number_rect(at: [f32; 2], tall: f32, digits: usize) -> Rect {
    let w = tall * 0.6 * digits.max(1) as f32;
    Rect {
        x0: at[0] - w * 0.5,
        y0: at[1] - tall * 0.5,
        x1: at[0] + w * 0.5,
        y1: at[1] + tall * 0.5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speck_and_small_thresholds() {
        // 760 tall: 3 % is 22.8 px; the default speck line is 12 px.
        assert_eq!(size_word(5.0, 760.0, 12.0), Some(Size::Speck));
        assert_eq!(size_word(11.9, 760.0, 12.0), Some(Size::Speck));
        // At the line is a speck (12 px read "small" when the test was `<`).
        assert_eq!(size_word(12.0, 760.0, 12.0), Some(Size::Speck));
        assert_eq!(size_word(12.1, 760.0, 12.0), Some(Size::Small));
        assert_eq!(size_word(22.0, 760.0, 12.0), Some(Size::Small));
        assert_eq!(size_word(23.0, 760.0, 12.0), None);
        // A larger --px moves the speck line up past the small one.
        assert_eq!(size_word(30.0, 760.0, 40.0), Some(Size::Speck));
        // On a taller screen the small line goes up with it.
        assert_eq!(size_word(30.0, 1080.0, 12.0), Some(Size::Small));
    }

    #[test]
    fn rectangles_overlap_by_area() {
        let a = Rect {
            x0: 0.0,
            y0: 0.0,
            x1: 10.0,
            y1: 10.0,
        };
        let b = Rect {
            x0: 5.0,
            y0: 0.0,
            x1: 15.0,
            y1: 10.0,
        };
        assert!(a.overlaps(&b));
        assert!((a.covered_by(&b) - 0.5).abs() < 1e-6);
        let c = Rect {
            x0: 10.0,
            y0: 0.0,
            x1: 20.0,
            y1: 10.0,
        };
        assert!(!a.overlaps(&c));
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    fn cam() -> Camera {
        // Standing at the origin, looking down +x at head height.
        Camera::looking(1280, 760, [0.0, 1.7, 0.0], [10.0, 1.7, 0.0])
    }

    #[test]
    fn a_point_straight_ahead_is_at_the_middle() {
        let p = cam().of_point([8.0, 1.7, 0.0]);
        let [x, y] = p.share.expect("in front");
        assert!((x - 0.5).abs() < 1e-4 && (y - 0.5).abs() < 1e-4, "{x} {y}");
        assert_eq!(p.place, Place::On);
        assert!((p.depth - 8.0).abs() < 1e-3);
    }

    #[test]
    fn a_point_behind_is_off_the_screen() {
        let p = cam().of_point([-5.0, 1.7, 0.0]);
        assert_eq!(p.place, Place::Behind);
        assert!(p.share.is_none() && !p.seen());
    }

    #[test]
    fn a_point_far_above_is_past_the_top_edge() {
        let p = cam().of_point([5.0, 30.0, 0.0]);
        assert_eq!(p.place, Place::Off(Edge::Top));
    }

    #[test]
    fn a_far_box_is_a_speck_and_a_near_one_is_not() {
        let c = cam();
        let far = c.of_box([79.5, 1.2, -0.25], [80.0, 1.7, 0.25]);
        let near = c.of_box([5.5, 1.2, -0.25], [6.0, 1.7, 0.25]);
        assert_eq!(far.size_word(760.0, 12.0), Some(Size::Speck));
        assert_eq!(near.size_word(760.0, 12.0), None);
        assert!(far.across < near.across);
    }
}

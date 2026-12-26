//! **What has been on the tester's screen**: the ground, the landmarks, the
//! creatures. The bot (`crate::bot`) may only aim at, and route through, what
//! is here -- or it would be finding the way for a player who cannot see it,
//! and hide the thing the walks are for.
//!
//! The ground is remembered in cells of [`CELL`] metres on the map (a cell is
//! seen when a point of ground in it was on the screen, `aim::in_view`, from the
//! walker's own eye: the cone round the look and nothing solid between). It is
//! written when a reply ends a stretch of time or answers a look (`Session::run`
//! calls [`Session::remember_screen`]): the picture and the words the tester
//! was handed are what it was shown, and a bot that learned the ground as it
//! walked would be exploring for them. Where the body has stood is remembered
//! too (the feet see the ground they are on).

use std::collections::HashSet;

use sim::V3;
use sim::fixed::Fx;

use crate::observe::Landmark;
use crate::{Session, flat_gap, m};

/// Metres a cell of remembered ground.
pub(crate) const CELL: f32 = 6.0;
/// The ground nearer than this to the walker's own feet is known to them.
const FEET: f32 = 6.0;
/// How far ahead ground is looked at, metres: a view reaches the horizon, a
/// person does not read a place that far off.
const FAR: f32 = 600.0;
/// Past this, a pixel stands for more than a cell: it marks the cells round it.
const NEAR: f32 = 90.0;
/// The picture read back: a small one, the same camera.
const PIC: (usize, usize) = (240, 135);

/// A landmark as the memory keeps it: its name and its place, whole metres.
pub(crate) type LandKey = (&'static str, i32, i32);

#[derive(Default, Clone, Debug)]
pub(crate) struct Memory {
    cells: HashSet<(i32, i32)>,
    landmarks: Vec<LandKey>,
    /// Parts, pieces and the cage that have been listed or seen: name and
    /// place, whole metres.
    things: Vec<(String, i32, i32)>,
    /// Where the body has stood on its feet, oldest first, in map metres
    /// `[x, y, z]`: the way back down (`go down`, and the stone words).
    trail: Vec<[f32; 3]>,
    /// The view the ground was last read from -- feet on the map, aim, pitch -- and the frame.
    drawn: Option<(View, u32)>,
}

/// Where a picture was taken from: feet on the map, aim, pitch.
type View = ([Fx; 3], u16, i16);

/// Frames an unchanged view is not drawn again for.
const REDRAW: u32 = 60;

/// A place stood on is kept when it is this far (flat) or this high from the last one.
const TRAIL_FLAT: f32 = 3.0;
const TRAIL_RISE: f32 = 1.0;
/// How many places are kept.
const TRAIL_LEN: usize = 256;
/// Further than this from one place stood on to the next, the trail is broken, metres.
const SPAN: f32 = 16.0;
/// Two places stood on this near (flat) are one, metres.
const SAME: f32 = 3.0;
/// A place stood on within this of the goal's height is at the goal, metres.
const LEVEL: f32 = 3.0;
/// A place is at the foot when none stood on within [`AROUND`] metres is this much lower.
const FOOT: f32 = 6.0;
const AROUND: f32 = 60.0;
/// Lower than this under the feet is "down".
pub(crate) const DOWN: f32 = 1.0;

impl Memory {
    fn key(x: f32, z: f32) -> (i32, i32) {
        ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
    }

    /// Has the ground at this map point been on the screen (or is it a cell
    /// beside one that was: a picture shows a swathe, not a pinprick)?
    pub(crate) fn ground(&self, x: f32, z: f32) -> bool {
        let (i, j) = Memory::key(x, z);
        (-1..=1).any(|di| (-1..=1).any(|dj| self.cells.contains(&(i + di, j + dj))))
    }

    pub(crate) fn mark(&mut self, x: f32, z: f32, wide: bool) {
        let (i, j) = Memory::key(x, z);
        self.cells.insert((i, j));
        if wide {
            for (di, dj) in [(1, 0), (0, 1), (1, 1)] {
                self.cells.insert((i + di, j + dj));
            }
        }
    }

    pub(crate) fn landmark_seen(&self, lm: &Landmark) -> bool {
        self.landmarks.contains(&Memory::land_key(lm))
    }

    pub(crate) fn thing_seen(&self, name: &str, x: f32, z: f32) -> bool {
        self.things
            .iter()
            .any(|(n, a, b)| n == name && *a == x.round() as i32 && *b == z.round() as i32)
    }

    pub(crate) fn note_thing(&mut self, name: &str, x: f32, z: f32) {
        if !self.thing_seen(name, x, z) {
            self.things
                .push((name.to_string(), x.round() as i32, z.round() as i32));
        }
    }

    fn land_key(lm: &Landmark) -> LandKey {
        (lm.name, lm.foot[0] as i32, lm.foot[2] as i32)
    }

    pub(crate) fn note_landmark(&mut self, lm: &Landmark) {
        let k = Memory::land_key(lm);
        if !self.landmarks.contains(&k) {
            self.landmarks.push(k);
        }
    }

    /// The feet are on a place: kept if it is a step from the last, and the
    /// ground there is known (the feet see what they stand on).
    pub(crate) fn stood(&mut self, p: [f32; 3]) {
        if let Some(l) = self.trail.last()
            && (l[0] - p[0]).hypot(l[2] - p[2]) < TRAIL_FLAT
            && (l[1] - p[1]).abs() < TRAIL_RISE
        {
            return;
        }
        self.mark(p[0], p[2], false);
        self.trail.push(p);
        if self.trail.len() > TRAIL_LEN {
            self.trail.drain(..TRAIL_LEN / 4);
        }
    }

    /// The last place stood on that is lower than `y` by [`DOWN`].
    pub(crate) fn lower_than(&self, y: f32) -> Option<[f32; 3]> {
        self.trail.iter().rev().find(|p| p[1] <= y - DOWN).copied()
    }

    /// [`lower_than`](Memory::lower_than), of those places `fits` that are at the foot of
    /// what was climbed: none stood on near by is much lower.
    pub(crate) fn lower_where(&self, y: f32, fits: impl Fn([f32; 3]) -> bool) -> Option<[f32; 3]> {
        self.trail
            .iter()
            .rev()
            .find(|p| {
                p[1] <= y - DOWN
                    && !self
                        .trail
                        .iter()
                        .any(|q| q[1] < p[1] - FOOT && (q[0] - p[0]).hypot(q[2] - p[2]) < AROUND)
                    && fits(**p)
            })
            .copied()
    }

    /// **The places stood on, from here back to `goal`** (map metres), loops cut out: a way
    /// the body has made once. `None` where it has not stood within `near` of the goal, or the
    /// trail between is broken (a body put somewhere else).
    pub(crate) fn walked_back(
        &self,
        me: [f32; 3],
        goal: [f32; 3],
        near: f32,
    ) -> Option<Vec<[f32; 3]>> {
        let by = |p: &[f32; 3], q: [f32; 3], flat: f32, rise: f32| {
            (p[0] - q[0]).hypot(p[2] - q[2]) <= flat && (p[1] - q[1]).abs() <= rise
        };
        let from = self.trail.iter().rposition(|p| by(p, me, SPAN, SPAN))?;
        let to = self.trail[..=from]
            .iter()
            .rposition(|p| by(p, goal, near, LEVEL))?;
        let mut out = Vec::new();
        let mut i = from;
        loop {
            let p = self.trail[i];
            out.push(p);
            if i == to {
                return Some(out);
            }
            // The oldest time it stood here: everything since was a loop.
            let j = (to..i)
                .find(|&j| by(&self.trail[j], p, SAME, 1.0))
                .unwrap_or(i - 1);
            if !by(&self.trail[j], p, SPAN, SPAN) {
                return None;
            }
            i = j;
        }
    }

    /// How many cells of ground are remembered.
    pub(crate) fn cells(&self) -> usize {
        self.cells.len()
    }
}

impl Session {
    /// Write down what is on the screen now: the ground in the cone, the
    /// landmarks, and the ground under the feet.
    pub(crate) fn remember_screen(&mut self) {
        if !self.started {
            return;
        }
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let (mx, mz) = (m(me.x.add(o.x)), m(me.z.add(o.z)));
        let mut mem = std::mem::take(&mut self.mem);
        // The feet.
        let mut dx = -FEET;
        while dx <= FEET {
            let mut dz = -FEET;
            while dz <= FEET {
                mem.mark(mx + dx, mz + dz, false);
                dz += CELL;
            }
            dx += CELL;
        }
        for (_, _, lm) in self.landmarks_on_screen() {
            mem.note_landmark(&lm);
        }
        for (name, at) in self.things_listed() {
            mem.note_thing(&name, m(at.x.add(o.x)), m(at.z.add(o.z)));
        }
        // The same eye within the same second shows the same ground: not drawn again. (Only
        // ever remembers less, never more; the landmarks, which the reply names, are above.)
        let feet = [me.x.add(o.x), me.y.add(o.y), me.z.add(o.z)];
        let view = (feet, self.aim, self.pitch);
        let now = self.w.frame;
        if let Some((v, at)) = mem.drawn
            && v == view
            && (at..at + REDRAW).contains(&now)
        {
            self.mem = mem;
            return;
        }
        mem.drawn = Some((view, now));
        // The ground: the picture itself. What the tester was shown is what the
        // quick eye draws from the game's camera (`eye::draw_with`, the same
        // look the picture is drawn from); every pixel that is land or a
        // standing top is read back into the world (`Depth::point_at`).
        let mut opts = eye::Options::new(PIC.0, PIC.1);
        opts.look = Some(eye::Look {
            aim: self.aim,
            pitch: self.pitch,
        });
        opts.names = false;
        opts.overlay = false;
        opts.survey = true;
        let img = eye::draw_with(&self.w, 0, &opts);
        let (iw, ih) = (img.w, img.h);
        for y in (0..ih).step_by(2) {
            for x in (0..iw).step_by(2) {
                let Some((p, tag)) = img.depth.point_at(iw, ih, x, y) else {
                    continue;
                };
                if tag == eye::words::BODY || tag == eye::words::FALLING {
                    continue;
                }
                let (px, pz) = (p[0] + m(o.x), p[2] + m(o.z));
                let d = (p[0] - m(me.x)).hypot(p[2] - m(me.z));
                if d > FAR {
                    continue;
                }
                mem.mark(px, pz, d > NEAR);
            }
        }
        self.mem = mem;
    }

    /// Has the ground at this map point (metres) been on the screen? For the
    /// tests, and for anything that wants to say what the bot knows.
    #[doc(hidden)]
    pub fn has_seen_ground(&self, x: f32, z: f32) -> bool {
        self.mem.ground(x, z)
    }

    /// Frames the bot has walked wading or swimming, and frames it has walked, since `start`.
    #[doc(hidden)]
    pub fn bot_wet(&self) -> (u32, u32) {
        self.bot_wet
    }

    /// How many cells of ground have been on the screen.
    #[doc(hidden)]
    pub fn seen_cells(&self) -> usize {
        self.mem.cells()
    }

    /// The way back down, in words, from where the body stands on a place: `the
    /// stone you came from is 14 m behind you, 3 m down`. `None` where no place
    /// it has stood on is lower.
    #[doc(hidden)]
    pub fn way_back_words(&self) -> Option<String> {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let p = self.mem.lower_than(m(me.y.add(o.y)))?;
        Some(format!(
            "the stone you came from is {}, {:.0} m down",
            self.distance_words(p[0], p[2]),
            m(me.y.add(o.y)) - p[1]
        ))
    }

    /// A map point as `42 m ahead to your right`: how far, then which way.
    pub(crate) fn distance_words(&self, x: f32, z: f32) -> String {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let at = V3::new(fx(x), me.y, fx(z)).sub(o);
        format!(
            "{:.0} m {}",
            flat_gap(at, me),
            side_words(self.off_look(at.sub(me)))
        )
    }

    /// Where a map point lies from the walker, in words: a side and a distance.
    pub(crate) fn where_from_me(&self, x: f32, z: f32) -> String {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let at = V3::new(fx(x), me.y, fx(z)).sub(o);
        format!(
            "{}, {:.0} m",
            side_words(self.off_look(at.sub(me))),
            flat_gap(at, me)
        )
    }
}

/// A bearing off the look in words a person says.
pub(crate) fn side_words(off: f32) -> String {
    let a = off.abs();
    if a < 15.0 {
        "ahead".into()
    } else if a > 165.0 {
        "behind you".into()
    } else {
        let side = if off > 0.0 { "right" } else { "left" };
        if a < 60.0 {
            format!("ahead to your {side}")
        } else if a < 120.0 {
            format!("to your {side}")
        } else {
            format!("behind you to the {side}")
        }
    }
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

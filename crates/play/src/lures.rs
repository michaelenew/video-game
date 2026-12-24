//! **The Underfall's lures, told as they happen** (`docs/world/lures.md`; no cues
//! since round 1 was cut). Two lines, once a cue per
//! session, on the Underfall maps only (`start underfall`, `underfall_walk`):
//!
//! * `lure reached: <cue name>` -- the first frame the fighter's feet satisfy
//!   the cue's own `reached`;
//! * `lure seen: <cue name>` -- the first frame the cue's point is on the
//!   screen and in sight (`aim::in_view`, as every seen event).
//!
//! **Neither is ever in a reply** (a tester who reads "lure" has been told
//! where to go): they are collected in `Session::take_side` and the binary
//! appends them to the file named by `--lure-log`. They are not an event, so
//! they never wake or stop an intent.

use sim::aim;
use sim::fixed::Fx;
use sim::underfall::lures;
use sim::{Input, V3, World};

use crate::Session;
use std::cell::RefCell;

thread_local! {
    /// A list standing in for the real one, for tests (the real list lives in
    /// `sim` and is empty until a round has cues).
    static TEST_CUES: RefCell<Option<&'static [lures::Cue]>> = const { RefCell::new(None) };
}

/// Test hook: use `list` instead of `sim::underfall::lures::cues()` on this
/// thread (`None` puts the real one back).
#[doc(hidden)]
pub fn set_test_cues(list: Option<&'static [lures::Cue]>) {
    TEST_CUES.with(|c| *c.borrow_mut() = list);
}

fn cues() -> &'static [lures::Cue] {
    TEST_CUES.with(|c| *c.borrow()).unwrap_or_else(lures::cues)
}

/// How often the screen is asked about the cues, frames.
const SEEN_EVERY: u32 = 4;
/// Further than this (metres, flat) a cue is not asked about: the screen's
/// cone is a look, not a telescope.
const FAR: f32 = 250.0;
/// How far over a cue's standing height its point is taken, metres: a
/// fighter's eye going looking at it, not the floor; then over the top of a
/// cairn (the cue stands inside one, which is not in sight of anything).
const LIFTS: [f32; 2] = [1.0, 7.0];

/// Every cue's name and its point on the map, in metres.
pub(crate) fn points() -> Vec<(&'static str, [f32; 3])> {
    let m = |v: Fx| v.raw() as f32 / 65536.0;
    cues()
        .iter()
        .map(|c| (c.name, [m(c.at.x), m(c.at.y), m(c.at.z)]))
        .collect()
}

fn metres(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// Is this a place with lures?
fn here(scn: &str) -> bool {
    matches!(
        scn,
        "place underfall"
            | "place underfall_walk"
            | "place underfall_lake"
            | "place underfall_range"
            | "place underfall_deep"
            | "place underfall_stones"
            | "place underfall_hill"
            | "place underfall_shore"
            | "place underfall_plain"
            | "place shelf"
    )
}

/// The cues the feet at `feet` (world coordinates) are within reach of.
pub(crate) fn reached(w: &World, feet: V3) -> Vec<&'static str> {
    let p = feet.add(w.map_origin());
    let flat = |c: &lures::Cue| {
        let (dx, dz) = (
            (p.x.raw() - c.at.x.raw()) as i64,
            (p.z.raw() - c.at.z.raw()) as i64,
        );
        let r = c.reach.raw() as i64;
        let dy = (p.y.raw() - c.at.y.raw()) as i64;
        dx * dx + dz * dz <= r * r && dy.abs() <= r
    };
    cues().iter().filter(|c| flat(c)).map(|c| c.name).collect()
}

impl Session {
    /// The lure lines for the frame just run.
    pub(crate) fn lure_events(&mut self) {
        if !here(&self.scn) || self.over.is_some() {
            return;
        }
        let feet = self.w.players[0].pos;
        for name in reached(&self.w, feet) {
            if !self.lure_reached.contains(&name) {
                self.lure_reached.push(name);
                self.side
                    .push(format!("f{} lure reached: {name}", self.w.frame));
            }
        }
        if self.w.frame % SEEN_EVERY != 0 {
            return;
        }
        if self.lure_points.is_empty() {
            self.lure_points = points();
        }
        let o = self.w.map_origin();
        let me = [crate::m(feet.x.add(o.x)), crate::m(feet.z.add(o.z))];
        let todo: Vec<usize> = (0..self.lure_points.len())
            .filter(|&i| {
                let (name, p) = self.lure_points[i];
                !self.lure_seen.contains(&name) && (p[0] - me[0]).hypot(p[2] - me[1]) <= FAR
            })
            .collect();
        if todo.is_empty() {
            return;
        }
        // One scene for the lot, the cone first (cheap), then the sight.
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            bred: Default::default(),
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        let half = sim::tuning::SCREEN_HALF_VIEW;
        let mut told = Vec::new();
        for i in todo {
            let (name, p) = self.lure_points[i];
            let at_lift = |l: f32| V3::new(metres(p[0]), metres(p[1] + l), metres(p[2])).sub(o);
            if aim::on_screen(0, look, at_lift(LIFTS[0]), half, &scene)
                && {
                    let seen = aim::in_view_all(0, look, half, &scene);
                    LIFTS.iter().any(|&l| seen(at_lift(l)))
                }
            {
                told.push(name);
            }
        }
        for name in told {
            self.lure_seen.push(name);
            self.side
                .push(format!("f{} lure seen: {name}", self.w.frame));
        }
    }
}

//! **The Underfall's lures, told as they happen** (`sim::underfall::lures_a`,
//! `lures_b`, `lures_c`; `docs/world/lures.md`). Two lines, once a cue per
//! session, on the Underfall maps only (`start underfall`, `underfall_walk`):
//!
//! * `lure reached: <cue name>` -- the first frame the fighter's feet satisfy
//!   the cue's own `reached`;
//! * `lure seen: <cue name>` -- the first frame the cue's point is on the
//!   screen and in sight (`aim::in_view`, as every seen event).
//!
//! Both are printed at the start of their line, not as `ev ...`, and wake
//! like the rest (`wake +lure` / `-lure`; on by default).

use sim::aim;
use sim::fixed::Fx;
use sim::underfall::{lures_a, lures_b, lures_c};
use sim::{Input, V3, World};

use crate::{Ev, Kind, Session};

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
    let mut out = Vec::new();
    for s in lures_a::spots() {
        out.push((
            s.id,
            [s.x as f32 / 100.0, s.top as f32 / 100.0, s.z as f32 / 100.0],
        ));
    }
    for c in lures_b::CUES {
        out.push((c.id, [c.at.0 as f32, c.at.1 as f32, c.at.2 as f32]));
    }
    for f in lures_c::finds() {
        out.push((f.name, [f.x as f32, f.up as f32, f.z as f32]));
    }
    out
}

fn metres(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// Is this a place with lures?
fn here(scn: &str) -> bool {
    scn == "place underfall" || scn == "place underfall_walk"
}

/// The cues the feet at `feet` (world coordinates) have reached, by name.
pub(crate) fn reached(w: &World, feet: V3) -> Vec<&'static str> {
    let o = w.map_origin();
    let p = feet.add(o);
    let mut out = Vec::new();
    if let Some(n) = lures_a::reached(p) {
        out.push(n);
    }
    let bits = lures_b::reached(p);
    for (k, c) in lures_b::CUES.iter().enumerate() {
        if bits & (1 << k) != 0 {
            out.push(c.id);
        }
    }
    let r = |v: Fx| (v.raw() as i64 + 32768) >> 16;
    let (x, y, z) = (r(p.x) as i32, r(p.y) as i32, r(p.z) as i32);
    if let Some(f) = lures_c::reached(x, z, y) {
        out.push(f.name);
    }
    out
}

impl Session {
    /// The lure lines for the frame just run.
    pub(crate) fn lure_events(&mut self, evs: &mut Vec<Ev>) {
        if !here(&self.scn) || self.over.is_some() {
            return;
        }
        let at = self.ran;
        let feet = self.w.players[0].pos;
        for name in reached(&self.w, feet) {
            if !self.lure_reached.contains(&name) {
                self.lure_reached.push(name);
                evs.push(Ev {
                    kind: Kind::Lure,
                    at,
                    text: format!("lure reached: {name}"),
                });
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
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        let half = sim::tuning::SCREEN_HALF_VIEW;
        let mut told = Vec::new();
        for i in todo {
            let (name, p) = self.lure_points[i];
            let at_lift = |l: f32| V3::new(metres(p[0]), metres(p[1] + l), metres(p[2])).sub(o);
            if aim::on_screen(0, look, at_lift(LIFTS[0]), half, &scene)
                && LIFTS
                    .iter()
                    .any(|&l| aim::in_view(0, look, at_lift(l), half, &scene))
            {
                told.push(name);
            }
        }
        for name in told {
            self.lure_seen.push(name);
            evs.push(Ev {
                kind: Kind::Lure,
                at,
                text: format!("lure seen: {name}"),
            });
        }
    }
}

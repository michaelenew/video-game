//! **Look round** (`--sight round`): the whole surroundings in eight bearings.
//!
//! A person looking at the screen takes in what dominates it -- the far
//! ground, the biggest thing, the water -- before a creature's name. The
//! ordinary observation lists the nearest bodies and nothing of the place, so
//! a blind tester never learns there is anything to want but them. This is
//! the glance round: for each of eight bearings, one line of what stands
//! out in that direction.
//!
//! Everything is asked of the simulation the way a body would ask it: the
//! land and its boxes through `arena::Terrain` (`relief_at`, `floor_at`,
//! `around`, `ceiling_near`), whether a point is on the screen and not behind
//! anything through `aim::in_view` (from a look at that bearing, pitched onto
//! the point), and the creatures from `bodies`. Every box is treated alike:
//! nothing is named, nothing is favoured, and nothing here knows what the
//! rig keeps on the side channel.
//!
//! `look round` costs the turn: the hand governor swings the view through
//! the eight bearings at a person's speed, and the frames it takes are run.
//! The first reply after `start` carries the same eight lines for the
//! opening look, for free: time is stopped there.

use sim::aim;
use sim::arena::{Material, Shape, Solid};
use sim::fixed::Fx;
use sim::{Input, V3};

use crate::{Ev, Session, m};

/// How far the glance reaches, metres.
const REACH: f32 = 800.0;
/// Rays across one bearing's wedge, as degrees off its middle.
const FANS: [f32; 5] = [-18.0, -9.0, 0.0, 9.0, 18.0];
/// The most frames one bearing's turn is given before the next is taken.
const TURN_CAP: u32 = 60;
/// A box this far over the eye counts as a thing worth naming, metres.
const WORTH: f32 = 4.0;

const NAMES: [&str; 8] = [
    "ahead",
    "ahead-right",
    "right",
    "behind-right",
    "behind",
    "behind-left",
    "left",
    "ahead-left",
];

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn unit(yaw_deg: f32) -> (f32, f32) {
    let r = yaw_deg.to_radians();
    (r.cos(), r.sin())
}

/// The yaw wire value of a bearing in degrees.
fn wire(deg: f32) -> u16 {
    ((deg / 360.0 * 65536.0).round() as i64).rem_euclid(65536) as u16
}

/// What stood out in one bearing.
#[derive(Default)]
struct Bearing {
    /// The farthest ground seen, its distance and height over the eye.
    far: Option<(f32, f32)>,
    /// The biggest thing: height over the eye, distance, what it is, how
    /// wide, and whether its top is past the screen's.
    tall: Option<(f32, f32, &'static str, f32, bool)>,
    /// Water: nearest distance, and whether it is a fall or a level.
    water: Option<(f32, bool)>,
    /// What is over the head: the lowest roof, metres over the eye.
    roof: Option<f32>,
}

/// A thing's form from its box and its shape, in neutral words.
fn form(s: &Solid) -> (&'static str, f32, f32) {
    let w = m(s.max.x.sub(s.min.x));
    let d = m(s.max.z.sub(s.min.z));
    let h = m(s.max.y.sub(s.min.y));
    let (wide, thin) = (w.max(d), w.min(d));
    let round = matches!(s.shape, Shape::Round { .. });
    let name = if s.material == Material::Water {
        "water"
    } else if round && h > 2.5 * wide {
        "column"
    } else if round {
        "round mass"
    } else if wide > 4.0 * thin.max(0.1) && h > thin {
        "wall"
    } else if h > 2.5 * wide {
        "tower"
    } else {
        "mass"
    };
    (name, wide, thin)
}

impl Session {
    /// Eight lines for the look the hand is at, bearings counted from it.
    /// Reads only; no time passes.
    pub(crate) fn round_lines(&mut self) -> String {
        let facing = self.aim;
        let saved = (self.aim, self.pitch);
        let mut lines = Vec::new();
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
        let me = w.players[0];
        let (down, up) = sim::camera::limits();
        let (down, up) = (-(m(down) * 360.0).abs(), (m(up) * 360.0).abs());
        let half = m(sim::tuning::SCREEN_HALF_VIEW) * 360.0;
        // The bodies, each with the bearing it is on.
        let bodies = self.bodies();
        let base = facing as f32 * 360.0 / 65536.0;
        for (k, name) in NAMES.iter().enumerate() {
            let centre = base + 45.0 * k as f32;
            let look = Input::looking_at(0, wire(centre), 0);
            let eye = sim::camera::eye_under(me.pos, look, me.aloft, me.clear, me.over, &ground);
            let (ex, ey, ez) = (m(eye.x), m(eye.y), m(eye.z));
            let mut b = Bearing::default();
            let mut seen_solids: Vec<(Fx, Fx, Fx)> = Vec::new();
            for off in FANS {
                let (ux, uz) = unit(centre + off);
                let mut d = 4.0f32;
                let mut prev_h = m(ground.ground_under(V3::new(eye.x, eye.y, eye.z)));
                while d <= REACH {
                    let (x, z) = (ex + ux * d, ez + uz * d);
                    let (fxx, fzz) = (fx(x), fx(z));
                    // The ground a body would stand on there from the eye's
                    // height: a rock top (the Shelf's roof) counts, not only
                    // the land under it.
                    let h = m(ground.ground_under(V3::new(fxx, eye.y, fzz)));
                    let mat = ground.floor_at(V3::new(fxx, eye.y, fzz));
                    // The ground here, if it is on the screen.
                    let gp = V3::new(fxx, fx(h + 0.4), fzz);
                    let on_view = |p: V3| {
                        let to_y = m(p.y) - ey;
                        let flat = ((m(p.x) - ex).powi(2) + (m(p.z) - ez).powi(2))
                            .sqrt()
                            .max(0.01);
                        let el = to_y.atan2(flat).to_degrees().clamp(down, up);
                        let pitch = (el / 360.0 * 65536.0).round() as i16;
                        let look = Input::looking_at(0, wire(centre + off), pitch);
                        aim::in_view(0, look, p, sim::tuning::SCREEN_HALF_VIEW, &scene)
                    };
                    let ground_seen = on_view(gp);
                    if ground_seen {
                        if b.far.is_none_or(|(fd, _)| d > fd) {
                            b.far = Some((d, h - ey));
                        }
                        // Water is the land's; a rock top standing over it is dry.
                        let land = m(ground.relief_at(V3::new(fxx, eye.y, fzz)));
                        if mat == Material::Water && h - land < 0.5 {
                            let falling = (h - prev_h).abs() > 0.6 * (d.min(8.0));
                            if b.water.is_none_or(|(wd, _)| d < wd) {
                                b.water = Some((d, falling));
                            }
                        }
                        if h - ey > WORTH && b.tall.is_none_or(|t| h - ey > t.0) {
                            let steep = (h - prev_h).abs() > 0.8 * d.min(8.0);
                            b.tall = Some((h - ey, d, "high ground", d, false));
                            if steep {
                                b.tall = Some((h - ey, d, "cliff of ground", d, false));
                            }
                        }
                    }
                    prev_h = h;
                    // The boxes standing on this spot.
                    for s in ground.around(V3::new(fxx, Fx::ZERO, fzz), Fx::from_int(2)) {
                        if !s.over(fxx, fzz, Fx::ZERO) {
                            continue;
                        }
                        let key = (s.min.x, s.min.z, s.max.y);
                        if seen_solids.contains(&key) {
                            continue;
                        }
                        let top = m(s.max.y) - ey;
                        let low = m(s.min.y) - ey;
                        let hangs = ground.hangs(&s);
                        if hangs && low > 1.0 {
                            if on_view(V3::new(fxx, s.min.y.sub(fx(0.2)), fzz)) {
                                seen_solids.push(key);
                                if b.roof.is_none_or(|r| low < r) {
                                    b.roof = Some(low);
                                }
                            }
                            continue;
                        }
                        // Seen: its top, or the face at the eye's own height.
                        let face = V3::new(fxx, fx(ey.clamp(m(s.min.y), m(s.max.y))), fzz);
                        let top_p = V3::new(fxx, s.max.y.add(fx(0.2)), fzz);
                        let top_seen = on_view(top_p);
                        if !(top_seen || on_view(face)) {
                            continue;
                        }
                        seen_solids.push(key);
                        let (what, wide, thin) = form(&s);
                        if s.material == Material::Water {
                            let falling = m(s.max.y.sub(s.min.y)) > 2.0 * thin.max(1.0);
                            if b.water.is_none_or(|(wd, _)| d < wd) {
                                b.water = Some((d, falling));
                            }
                        }
                        if top > WORTH && b.tall.is_none_or(|t| top > t.0) {
                            let elev = top.atan2(d).to_degrees();
                            b.tall = Some((top, d, what, wide, !top_seen || elev > up + half));
                        }
                    }
                    d += if d < 60.0 { 6.0 } else { d * 0.07 };
                }
            }
            // Creatures in this wedge, as seen from this look.
            self.aim = wire(centre);
            self.pitch = 0;
            let mut groups: Vec<(String, usize, f32)> = Vec::new();
            for v in &bodies {
                let to = v.point.sub(me.pos);
                let want = sim::math::atan2_turns(to.z, to.x);
                let off = (m(sim::math::wrap_turns(
                    want.sub(Fx::from_raw(wire(centre) as i32)),
                )) * 360.0)
                    .abs();
                if off > 22.5 {
                    continue;
                }
                let look = Input::looking_at(0, wire(centre), 0);
                if !aim::in_view(0, look, v.point, sim::tuning::SCREEN_HALF_VIEW, &scene) {
                    continue;
                }
                match groups.iter_mut().find(|g| g.0 == v.name) {
                    Some(g) => {
                        g.1 += 1;
                        g.2 = g.2.min(v.gap);
                    }
                    None => groups.push((v.name.clone(), 1, v.gap)),
                }
            }
            lines.push(format!("  {name}: {}", describe(&b, &groups)));
        }
        (self.aim, self.pitch) = saved;
        format!(
            "round (bearings from the look; heights over your eye):\n{}",
            lines.join("\n")
        )
    }

    /// `look round`: swing the view through the eight bearings at a hand's
    /// speed -- the frames it takes are run -- and describe each as it
    /// comes onto the screen. It ends where it began.
    pub(crate) fn look_round(&mut self) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let start = self.want;
        let mut evs: Vec<Ev> = Vec::new();
        let mut ran = 0;
        self.ran = 0;
        // The lines are the glance from the look it starts at, each
        // bearing taken as the view reaches it.
        let text = self.round_lines();
        let mut stopped = false;
        for k in 1..=8u32 {
            let yaw = (start.0 as i32 + (k as i32) * 8192) as u16;
            let mut spent = 0;
            while !stopped && spent < TURN_CAP {
                let input = Input::looking_at(0, yaw, start.1);
                evs.extend(self.frame(input));
                ran += 1;
                spent += 1;
                if self.over.is_some() {
                    stopped = true;
                }
                if self.aim == yaw && self.pitch == start.1 {
                    break;
                }
            }
            // Each bearing has been on the screen, not only the last: `go` told walkers to look
            // round, and they did, and it had kept one view in eight (2026-12-24).
            if !stopped {
                self.remember_screen();
            }
        }
        let (reason, ev) = self.stop_reason(&evs, false);
        self.settle(reason, ran, ev, None);
        format!("{}\n{text}", self.timed(ran, &evs))
    }
}

fn describe(b: &Bearing, creatures: &[(String, usize, f32)]) -> String {
    let mut parts: Vec<String> = Vec::new();
    match b.far {
        Some((d, up)) => parts.push(format!("farthest ground {} m, {}", round_to(d), rel(up))),
        None => parts.push("no ground in view".to_string()),
    }
    match b.tall {
        Some((h, d, what, wide, past)) => {
            let el = h.atan2(d).to_degrees();
            let past = if past {
                ", rising past the top of view"
            } else {
                ""
            };
            parts.push(format!(
                "tallest: {what} ~{} m over the eye, {} m off, ~{} m across, {:.0} deg up{past}",
                round_to(h),
                round_to(d),
                round_to(wide),
                el
            ));
        }
        None => parts.push("nothing stands over the eye".to_string()),
    }
    match b.water {
        Some((d, true)) => parts.push(format!("falling water {} m", round_to(d))),
        Some((d, false)) => parts.push(format!("level water {} m", round_to(d))),
        None => {}
    }
    if let Some(r) = b.roof {
        parts.push(format!("overhead: a roof {} m up", round_to(r)));
    }
    if !creatures.is_empty() {
        let list: Vec<String> = creatures
            .iter()
            .map(|(n, c, g)| format!("{c} {n} {} m", round_to(*g)))
            .collect();
        parts.push(format!("seen: {}", list.join(", ")));
    }
    parts.join("; ")
}

fn rel(up: f32) -> String {
    if up.abs() < 2.0 {
        "level with the eye".to_string()
    } else if up > 0.0 {
        format!("{} m above", round_to(up))
    } else {
        format!("{} m below", round_to(-up))
    }
}

/// A distance said roughly: whole metres under 20, fives under 100, tens
/// under 1000, fifties after.
fn round_to(v: f32) -> i32 {
    let v = v.abs();
    let step = if v < 20.0 {
        1.0
    } else if v < 100.0 {
        5.0
    } else if v < 1000.0 {
        10.0
    } else {
        50.0
    };
    ((v / step).round() * step) as i32
}

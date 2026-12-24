//! **`hop`: the tester makes one jump themself**, and `hops` tallies them.
//!
//! The tester aims (the look, or `hop at <x> <z>` for a place on the screen)
//! and chooses the run-up and the hold. Nothing here solves for them: what is
//! left out has one fixed default, and every button goes through the hand
//! like any other. The reply says how it went against the place under the
//! crosshair at take-off, which is the simulation's own raycast (`aim::sight`).
//! It never says what would have made it.
//!
//! Also here: **the ground moving under the feet** ([`Riding`]), told as a
//! player would feel it, only while standing on it.

use sim::drift::{Hold, attached};
use sim::fixed::Fx;
use sim::math::V3;
use sim::{Input, World, aim};

use crate::{Ev, Kind, Session, err, frames_of, m};

const USAGE: &str = "hop [at <x> <z>] [run 3m|0.5s] [hold 0.6s] [left|right|back] \
[air <forward|back|left|right|none> [after 0.3s]] [dodge [0.3s]]";
/// A hop is given up after this many frames.
const CAP: u32 = 600;
/// How far the crosshair's ray is asked, metres.
const SIGHT: i32 = 60;
/// Frames stood after landing, to see the feet stay.
const SETTLE: u32 = 20;
/// A run-up jumps with this much footing left ahead of the feet, metres: a player sees the
/// edge come and jumps at it, whatever length of run they had in mind. (Of nine walks by
/// hand on 2026-12-24 seven ran off one, 19 of their 83 lost jumps: the run was counted blind.)
const LAST_FOOTING: f32 = 0.35;
/// Ground this far under the feet is no footing, metres.
const DROP: f32 = 0.7;
/// When an air dodge is pressed if no time is said, frames after take-off.
const DODGE_AT: u32 = 15;

/// One hop, for `hops`.
#[derive(Clone, Debug)]
pub(crate) struct Rec {
    word: &'static str,
    from: [f32; 3],
    to: [f32; 3],
}

/// Does the footing end just ahead, the way the body is going?
fn edge_ahead(w: &World) -> bool {
    let me = &w.players[0];
    let flat = V3::new(me.vel.x, Fx::ZERO, me.vel.z);
    if flat.flat_len().raw() == 0 {
        return false;
    }
    let ahead = me.pos.add(
        flat.normalized()
            .scale(Fx::ratio((LAST_FOOTING * 100.0) as i32, 100)),
    );
    let ground = w.terrain();
    let y = ground.ground_under(V3::new(ahead.x, me.pos.y.add(Fx::ratio(1, 2)), ahead.z));
    m(me.pos.y.sub(y)) > DROP
}

#[derive(Default)]
struct Plan {
    at: Option<(f32, f32)>,
    run_m: Option<f32>,
    run_f: Option<u32>,
    hold: Option<u32>,
    key: u16,
    air: Option<(u16, u32)>,
    dodge: Option<u32>,
}

fn key_of(word: &str) -> Option<u16> {
    Some(match word {
        "forward" => Input::W,
        "back" => Input::S,
        "left" => Input::A,
        "right" => Input::D,
        "none" => 0,
        _ => return None,
    })
}

fn parse(args: &[&str]) -> Option<Plan> {
    let mut p = Plan {
        key: Input::W,
        ..Plan::default()
    };
    let mut it = args.iter().copied().peekable();
    while let Some(word) = it.next() {
        match word {
            "at" => {
                let x = it.next()?.parse::<f32>().ok()?;
                let z = it.next()?.parse::<f32>().ok()?;
                if !(x.is_finite() && z.is_finite()) {
                    return None;
                }
                p.at = Some((x, z));
            }
            "run" => {
                let v = it.next()?;
                match v.strip_suffix('m').and_then(|d| d.parse::<f32>().ok()) {
                    Some(d) if (0.0..=30.0).contains(&d) => p.run_m = Some(d),
                    Some(_) => return None,
                    None => p.run_f = Some(frames_of(v).filter(|n| *n <= 300)?),
                }
            }
            "hold" => p.hold = Some(frames_of(it.next()?).filter(|n| (1..=300).contains(n))?),
            "left" | "right" | "back" | "forward" => p.key = key_of(word)?,
            "air" => {
                let k = key_of(it.next()?)?;
                let mut after = 0;
                if it.next_if_eq(&"after").is_some() {
                    after = frames_of(it.next()?)?;
                }
                p.air = Some((k, after));
            }
            "dodge" => {
                let t = it.peek().and_then(|w| frames_of(w));
                if t.is_some() {
                    it.next();
                }
                p.dodge = Some(t.unwrap_or(DODGE_AT));
            }
            _ => return None,
        }
    }
    Some(p)
}

fn map(w: &World, p: V3) -> [f32; 3] {
    let o = w.map_origin();
    [m(p.x.add(o.x)), m(p.y.add(o.y)), m(p.z.add(o.z))]
}

fn here(w: &World) -> [f32; 3] {
    map(w, w.players[0].pos)
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

fn place(p: [f32; 3]) -> String {
    format!("@{:.1},{:.1} y{:.1}", p[0], p[2], p[1])
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// A box's footprint and top, map metres: `[x0, z0, x1, z1, top]`.
type Top = [f32; 5];

fn top_of(w: &World, s: &sim::arena::Solid) -> Top {
    let (a, b) = (map(w, s.min), map(w, s.max));
    [a[0], a[2], b[0], b[2], b[1]]
}

/// The box whose top is under these feet.
fn under_feet(w: &World) -> Option<Top> {
    let p = w.players[0].pos;
    let pad = sim::tuning::body_radius();
    w.terrain()
        .around(p, Fx::from_int(2))
        .filter(|s| s.over(p.x, p.z, pad) && m(s.max.y.sub(p.y)).abs() < 0.15)
        .map(|s| top_of(w, &s))
        .next()
}

/// What the crosshair was on at take-off.
#[derive(Clone, Copy)]
struct Aimed {
    at: [f32; 3],
    /// The top of the box it is on, where that top is on the screen.
    top: Option<Top>,
}

impl Session {
    /// The place under the crosshair, by the simulation's own raycast. `None`
    /// where it meets nothing.
    fn aimed(&self) -> Option<Aimed> {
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
        let seen = aim::sight(0, look, Fx::from_int(SIGHT), &scene);
        if seen.met == aim::Met::Reach {
            return None;
        }
        let at = seen.at;
        let pad = Fx::ratio(1, 16);
        let top = ground
            .around(at, Fx::from_int(2))
            .filter(|s| {
                s.over(at.x, at.z, pad)
                    && at.y.raw() >= s.min.y.sub(pad).raw()
                    && at.y.raw() <= s.max.y.add(pad).raw()
            })
            .max_by_key(|s| s.max.y.raw())
            .filter(|s| {
                // A side met: the top is told only if it is on the screen.
                let lip = V3::new(at.x, s.max.y.add(pad), at.z);
                s.max.y.sub(at.y).raw() <= pad.raw() || self.visible(lip)
            })
            .map(|s| top_of(w, &s));
        Some(Aimed {
            at: map(w, at),
            top,
        })
    }

    /// The point on the ground at a place of the map that is on the screen.
    fn ground_on_screen(&self, x: f32, z: f32) -> Option<V3> {
        let o = self.w.map_origin();
        let me = self.w.players[0].pos;
        let ground = self.w.terrain();
        [8.0, 3.0, 0.5].into_iter().find_map(|over| {
            let mut at = V3::new(fx(x).sub(o.x), me.y.add(fx(over)), fx(z).sub(o.z));
            at.y = ground.ground_under(at);
            self.visible(V3::new(at.x, at.y.add(Fx::ratio(1, 16)), at.z))
                .then_some(at)
        })
    }

    pub(crate) fn hop_cmd(&mut self, args: &[&str]) -> String {
        if let Err(e) = self.can_run() {
            return e;
        }
        let Some(plan) = parse(args) else {
            return err("usage", "hop: not understood", USAGE);
        };
        let me = self.w.players[0];
        if me.ledge.is_some() || !me.grounded {
            return err(
                "not_footed",
                "you are not on your feet",
                "a hop starts from standing; `obs` says how you are",
            );
        }
        let target = match plan.at {
            None => None,
            Some((x, z)) => match self.ground_on_screen(x, z) {
                Some(at) => Some(at.add(self.w.map_origin())),
                None => {
                    return err(
                        "unseen",
                        "that place is not on your screen",
                        "look at it first",
                    );
                }
            },
        };
        self.ran = 0;
        let mut evs: Vec<Ev> = Vec::new();
        let mut ran = 0u32;
        // The look on to the place first, a hand's turn at a time.
        if let Some(t) = target {
            self.want = self.look_onto(t.sub(self.w.map_origin()));
            while (self.aim, self.pitch) != self.want && ran < 60 {
                evs.extend(self.frame(Input::looking_at(0, self.want.0, self.want.1)));
                ran += 1;
            }
        }
        let start = here(&self.w);
        let mut from = start;
        let mut peak = start[1];
        let mut aimed = self.aimed();
        let mut picture = None;
        let (mut airborne, mut ran_off, mut caught) = (None::<u32>, false, false);
        let (mut pressed, mut run_frames, mut settled, mut hung) = (0u32, 0u32, 0u32, 0u32);
        let mut dodged = 0u32;
        // The run-up cut short by an edge: how far it had come.
        let mut at_edge = None::<f32>;
        // The last place before a caught fall set the body down elsewhere.
        let mut last = start;
        let word = loop {
            let me = self.w.players[0];
            let now = here(&self.w);
            let ground = self.w.terrain();
            if me.health <= 0 || self.over.is_some() {
                break "missed";
            }
            let afloat = sim::water::afloat(&me, &ground);
            let mut bits = 0;
            if me.ledge.is_some() {
                // Let go of the keys: the hang is the tester's to leave.
                hung += 1;
                if me.ledge.grip == sim::state::Grip::Hang || hung > 40 {
                    break "hands";
                }
            } else if afloat && (airborne.is_some() || pressed > 0) {
                settled += 1;
                if settled > SETTLE {
                    break "water";
                }
            } else if let Some(t0) = airborne {
                if me.grounded {
                    settled += 1;
                    if settled > SETTLE {
                        break "landed";
                    }
                } else {
                    settled = 0;
                    let t = ran - t0;
                    bits = match plan.air {
                        Some((k, after)) if t >= after => k,
                        _ => plan.key,
                    };
                    if !ran_off && plan.hold.is_none_or(|h| pressed < h) {
                        bits |= Input::SPACE;
                        pressed += 1;
                    }
                    if plan.dodge.is_some_and(|d| t >= d) && dodged < 2 {
                        bits |= Input::SHIFT;
                        dodged += 1;
                    }
                }
            } else if !me.grounded {
                airborne = Some(ran);
                ran_off = pressed == 0;
                continue;
            } else {
                // Still on the ground: the run-up, then the jump.
                from = now;
                aimed = self.aimed();
                bits = plan.key;
                let running = pressed == 0
                    && (plan.run_m.is_some_and(|d| flat(start, now) < d)
                        || plan.run_f.is_some_and(|n| run_frames < n))
                    && run_frames < 300;
                let edge = running && run_frames > 0 && edge_ahead(&self.w);
                if edge {
                    at_edge = Some(flat(start, now));
                }
                if running && !edge {
                    run_frames += 1;
                } else {
                    if pressed == 0 && self.picture && !self.replaying {
                        picture = self.sight().ok();
                    }
                    if plan.hold.is_none_or(|h| pressed < h) {
                        bits |= Input::SPACE;
                    }
                    pressed += 1;
                    if pressed > 30 {
                        break "stayed";
                    }
                }
                // Toward the named place while the feet are down.
                if let Some(t) = target {
                    self.want = self.look_onto(t.sub(self.w.map_origin()));
                }
            }
            if ran >= CAP {
                break "stayed";
            }
            let input = Input::looking_at(bits, self.want.0, self.want.1);
            evs.extend(self.frame(input));
            ran += 1;
            let after = here(&self.w);
            // Set down somewhere else by the game: the fall was caught.
            if flat(after, now) > 6.0 || (after[1] - now[1]).abs() > 6.0 {
                caught = true;
                last = now;
                break "missed";
            }
            peak = peak.max(after[1]);
        };
        // Where it came down: for a caught fall, the last place before it.
        let end = if caught { last } else { here(&self.w) };
        let ground = self.w.terrain();
        let wet = crate::path::feet_water(&ground, self.w.players[0].pos) > 0.6;
        let word = if word == "landed" && wet {
            "water"
        } else {
            word
        };
        // Against what was aimed at.
        let mut against = None;
        let mut made = false;
        if let Some(a) = aimed
            && word != "stayed"
            && !caught
        {
            let goal = a.top.map_or(a.at[1], |t| t[4]);
            let small = a.top.filter(|t| (t[2] - t[0]).max(t[3] - t[1]) <= 6.0);
            let same = |u: Top, t: Top| (0..4).all(|i| (u[i] - t[i]).abs() < 0.3);
            made = word == "landed"
                && match small {
                    Some(t) => under_feet(&self.w).is_some_and(|u| same(u, t)),
                    None => flat(a.at, end) <= 1.5 && (end[1] - goal).abs() <= 0.5,
                };
            let mut parts = Vec::new();
            if made {
                parts.push("you are on it".to_string());
            } else {
                let (ux, uz) = (a.at[0] - from[0], a.at[2] - from[2]);
                let len = ux.hypot(uz);
                if len > 0.5 {
                    let (ux, uz) = (ux / len, uz / len);
                    let (dx, dz) = (end[0] - a.at[0], end[2] - a.at[2]);
                    let (along, across) = (dx * ux + dz * uz, dz * ux - dx * uz);
                    if along < -0.3 {
                        parts.push(format!("short by {:.1} m", -along));
                    } else if along > 0.3 {
                        parts.push(format!("over by {along:.1} m"));
                    }
                    if across.abs() > 0.3 {
                        parts.push(format!(
                            "to the {} by {:.1} m",
                            if across > 0.0 { "right" } else { "left" },
                            across.abs()
                        ));
                    }
                }
                if (end[1] - goal).abs() > 0.3 {
                    parts.push(format!(
                        "{:.1} m {} it",
                        (end[1] - goal).abs(),
                        if end[1] < goal { "under" } else { "over" }
                    ));
                }
                if goal > peak + 0.05 {
                    parts.push(format!(
                        "what you aimed at was {:.1} m over your feet's highest",
                        goal - peak
                    ));
                }
            }
            against = Some(format!(
                "aimed at {}: {}",
                place([a.at[0], goal, a.at[2]]),
                if parts.is_empty() {
                    "beside it".to_string()
                } else {
                    parts.join(", ")
                }
            ));
        }
        let word = match word {
            "landed" if made => "made",
            // Missed is a jump that lost ground: well down, or nowhere. A
            // sound landing short of the crosshair is a step taken.
            "landed" if end[1] - from[1] < -1.0 || flat(from, end) < 0.5 => "missed",
            other => other,
        };
        let n = self.hops.len() + 1;
        self.hops.push(Rec {
            word,
            from,
            to: end,
        });
        let dy = end[1] - from[1];
        let level = if dy.abs() < 0.3 {
            "level with take-off".to_string()
        } else {
            format!(
                "{:.1} m {} than take-off",
                dy.abs(),
                if dy > 0.0 { "higher" } else { "lower" }
            )
        };
        let mut out = format!("hop {n}: {word} -- from {} to {}", place(from), place(end));
        if word == "stayed" {
            out.push_str("\n  the jump did not take you off the ground, or did not finish");
        } else {
            out.push_str(&format!(
                "\n  rose {:.1} m; ended {level}, {:.1} m from it",
                (peak - from[1]).max(0.0),
                flat(from, end)
            ));
        }
        if let Some(d) = at_edge {
            out.push_str(&format!(
                "\n  you jumped at the edge, after {d:.1} m of the run"
            ));
        }
        if ran_off {
            out.push_str(&format!(
                "\n  you ran off the edge after {:.1} m, before the jump",
                flat(start, from)
            ));
        }
        if caught {
            out.push_str("\n  the fall was caught: you are set down again, see where");
        }
        if word == "water" {
            out.push_str("\n  you are in the water");
        }
        match against {
            Some(a) => out.push_str(&format!("\n  {a}")),
            None if aimed.is_none() => out.push_str("\n  the crosshair was on nothing at take-off"),
            None => {}
        }
        if word == "hands" {
            let me = self.w.players[0];
            let wall = sim::math::atan2_turns(me.facing.z, me.facing.x).raw() as u16;
            let off = wall.wrapping_sub(self.aim) as i16;
            let key = match off {
                -8192..=8192 => "w",
                8193..=24576 => "d",
                -24576..=-8193 => "a",
                _ => "s",
            };
            out.push_str(&format!(
                "\n  you are hanging by your hands: `raw {key} 1s` (into the wall) pulls you up, `raw crouch 2` lets go"
            ));
        }
        if let Some(p) = picture {
            out.push_str(&format!("\n  at take-off: eye: {}", p.display()));
        }
        out.push('\n');
        out.push_str(&self.timed(ran, &evs));
        self.settle("done", ran, None, Some(&format!("hop {n}: {word}")));
        out
    }

    /// `hops`: this walk's jumps of the tester's own.
    pub(crate) fn hops_cmd(&self) -> String {
        if self.hops.is_empty() {
            return "hops: none yet".into();
        }
        let count = |w: &str| self.hops.iter().filter(|h| h.word == w).count();
        let fall = self
            .hops
            .iter()
            .map(|h| h.from[1] - h.to[1])
            .fold(0.0f32, f32::max);
        let mut out = format!(
            "hops: {} (made {}, landed {}, missed {}, by the hands {}, in the water {}); furthest fall {fall:.1} m",
            self.hops.len(),
            count("made"),
            count("landed"),
            count("missed"),
            count("hands"),
            count("water"),
        );
        for (i, h) in self.hops.iter().enumerate() {
            out.push_str(&format!(
                "\n  {} {} -- from {} to {}",
                i + 1,
                h.word,
                place(h.from),
                place(h.to)
            ));
        }
        out
    }
}

/// The ground moving under the feet.
#[derive(Clone, Copy, Default)]
pub(crate) struct Riding {
    /// Which way it is going (`rising`), and how fast, m/s.
    going: Option<(&'static str, f32)>,
    /// Frames it has not moved.
    still: u8,
}

impl Riding {
    /// The line under the state line.
    pub(crate) fn line(&self) -> Option<String> {
        self.going
            .map(|(way, speed)| format!("the ground under you is {way}, {speed:.1} m/s"))
    }
}

impl Session {
    /// Say when what is stood on starts to move, turns, and stops.
    pub(crate) fn ride_frame(&mut self, before: &World, evs: &mut Vec<Ev>) {
        let w = &self.w;
        let me = w.players[0];
        if !me.grounded {
            self.riding = Riding::default();
            return;
        }
        let step = w.drifts().enumerate().find_map(|(k, d)| {
            let now = w.drift_box(&d);
            (attached(&me, &now) == Some(Hold::On)).then(|| {
                let was = before.drifts().nth(k).map(|d| before.drift_box(&d));
                was.map(|was| {
                    let (a, b) = (map(before, was.min), map(w, now.min));
                    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
                })
            })?
        });
        let Some([x, y, z]) = step else {
            self.riding = Riding::default();
            return;
        };
        let speed = (x * x + y * y + z * z).sqrt() * 60.0;
        let mut say = None;
        if speed > 0.1 {
            let way = if y * 60.0 > 0.1 {
                "rising"
            } else if y * 60.0 < -0.1 {
                "sinking"
            } else {
                "sliding sideways"
            };
            if self.riding.going.is_none_or(|(w, _)| w != way) {
                say = Some(format!("the ground under you is {way}"));
            }
            self.riding = Riding {
                going: Some((way, speed)),
                still: 0,
            };
        } else if self.riding.going.is_some() {
            self.riding.still += 1;
            if self.riding.still >= 10 {
                self.riding = Riding::default();
                say = Some("the ground under you has stopped".to_string());
            }
        }
        if let Some(text) = say {
            evs.push(Ev {
                kind: Kind::Ground,
                at: self.ran,
                text,
            });
        }
    }
}

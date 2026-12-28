//! **`tell walk`: a walk told as a scene** (the owner: "the narration should
//! also support the moments between action"; "a waterfall you see in the
//! distance is a promise, not a pretty picture"; "Underfall animals that turn
//! toward you ... makes the walk feel shorter"; "challenge gates discovery").
//!
//! `run` and `course` are blow-centred: a walk with no blows says almost
//! nothing. Here the unit is the **stretch of travel** and a beat is a new
//! thing. A tape is replayed and the world is looked at every half second
//! ([`SAMPLE`] frames), the way a player's screen is: what is on it
//! (`aim::in_view` through [`screen::in_view`], the play tool's landmark table
//! through [`play::underfall_landmarks`]), what the bodies in view are doing
//! about her, and what lies on the ground between her and the next landmark.
//!
//! A beat is told on four layers, each of which a flag switches off
//! (`--no-screen`, `--no-world`, `--no-space`, `--no-time`):
//!
//! 1. **the picture** (`screen`): what is in view and how far, its size on the
//!    screen as a share of the height and in pixels, grown or shrunk since the
//!    last beat;
//! 2. **the world** (`world`): what turned toward her: a creature or critter
//!    that came to face her, came on, lifted its head or stirred, in words with
//!    its kind, distance and bearing;
//! 3. **the route** (`space`): the next landmark in view and not reached, how
//!    far, and whether the ground between is climb, descent, water or open;
//! 4. **the clock** (`time`): seconds since anything new entered view, turned
//!    or paid off, and her pace against the ground. A stretch over
//!    [`EMPTY`] seconds with nothing new is told as `a long empty stretch`.
//!
//! **What counts as new** is measured, never judged: a landmark first in view
//! (or back after [`ABSENT`] seconds), a landmark's size on the screen
//! doubling (the promise paying off), a kind of creature first in view, a
//! creature that turned, came on, lifted its head or bolted, the ground
//! changing to water, climb or descent, and the arrival. The numbers at the
//! end have no pass marks.
//!
//! A pure function of the tape; floats are allowed in this crate.

use std::collections::HashMap;
use std::fmt::Write;

use sim::Input;
use sim::fixed::Fx;
use sim::math::{V3, atan2_turns, wrap_turns};
use sim::replay::{Tape, Unfed};
use sim::state::{MAX_PLAYERS, World};

use crate::narrate::Options;
use crate::screen::{self, Camera};

/// Frames between looks: half a second.
pub const SAMPLE: u32 = 30;
/// Seconds with nothing new, over which a stretch is a long empty one.
pub const EMPTY: f32 = 10.0;
/// Seconds out of view after which a landmark's return is new again.
pub const ABSENT: f32 = 10.0;
/// A body further than this (metres, flat) is not asked about.
const NOTICE: f32 = 150.0;
/// A kind of creature is first in view when it is this near (a speck beyond).
const SEEN_AS: f32 = 100.0;
/// Seconds a creature is not told of in the same way twice.
const REFRACT: f32 = 10.0;
/// Within this many metres of the destination she has arrived.
const REACHED: f32 = 45.0;
/// Beats closer than this many seconds are one beat.
const MERGE: f32 = 3.0;
/// Trees further than this are not named (the play tool's own list).
const TREE_FAR: f32 = 150.0;

// ---------------------------------------------------------------------------
// What is looked at, each half second
// ---------------------------------------------------------------------------

/// A landmark as the screen shows it.
#[derive(Clone, Debug)]
struct Lm {
    id: usize,
    name: &'static str,
    gap: f32,
    /// Degrees off the look, right positive.
    bearing: f32,
    /// Its height on the screen, pixels and share of the screen's height.
    h_px: f32,
    h_share: f32,
}

/// What a body in view is doing, said as the screen shows it.
#[derive(Clone, Debug)]
struct Body {
    key: String,
    name: String,
    gap: f32,
    bearing: f32,
    /// Degrees her position lies off its facing (0 is facing her), if it has one.
    facing_off: Option<f32>,
    /// 0 still, 1 moving, 2 running.
    pace: u8,
    /// A calm body (head down, standing, prowling) or an alert one.
    alert: bool,
    /// What it shows, in words.
    shows: &'static str,
}

/// The ground between her and the landmark she is going toward.
#[derive(Clone, Debug, Default)]
struct Route {
    name: &'static str,
    gap: f32,
    in_view: bool,
    climb: f32,
    descent: f32,
    wet_m: f32,
}

#[derive(Clone, Debug)]
struct Smp {
    t: f32,
    pos: [f32; 3],
    wet: bool,
    lms: Vec<Lm>,
    bodies: Vec<Body>,
    route: Route,
}

fn f(x: Fx) -> f32 {
    x.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// Degrees `to` lies off the look `aim`, right positive.
fn off_look(aim: u16, from: V3, to: V3) -> f32 {
    let d = to.sub(from);
    f(wrap_turns(
        atan2_turns(d.z, d.x).sub(Fx::from_raw(aim as i32)),
    )) * 360.0
}

fn flat(a: V3, b: V3) -> f32 {
    f(a.sub(b).flat_len())
}

/// The words for one landmark, by the play tool's name.
fn lm_words(name: &str) -> &'static str {
    match name {
        "waterfall" => "the great waterfall",
        "course" => "the fall's climb",
        "crag" => "the crag",
        "lid hole" => "the hole in the lid",
        "mountain" => "the mountain",
        "tree" => "a tree",
        _ => "something large",
    }
}

/// Which landmark a walk is promised, first in view and not yet reached.
const PRIORITY: [&str; 5] = ["waterfall", "course", "crag", "lid hole", "mountain"];

fn look_at_world(
    w: &World,
    seat: usize,
    input: Input,
    table: &[play::Landmark],
    cam: &Camera,
) -> Vec<Lm> {
    let me = w.players[seat].pos;
    let o = w.map_origin();
    let mut out = Vec::new();
    for (id, lm) in table.iter().enumerate() {
        let foot = V3::new(fx(lm.foot[0]), fx(lm.foot[1]), fx(lm.foot[2])).sub(o);
        let gap = flat(foot, me);
        if gap > 1000.0 || (lm.name == "tree" && gap > TREE_FAR) {
            continue;
        }
        // The same nine points the play tool asks: its ends and middle, at its
        // foot, middle and top.
        let lifts = [1.0, lm.top * 0.5, lm.top];
        let across = [-lm.half, 0.0, lm.half];
        let on = across.iter().any(|&dx| {
            lifts.iter().any(|&lift| {
                screen::in_view(
                    w,
                    seat,
                    input,
                    foot.add(V3::new(fx(dx), fx(lift), Fx::ZERO)),
                )
            })
        });
        if !on {
            continue;
        }
        let zh = if lm.name == "tree" {
            lm.half
        } else {
            lm.half.min(3.0)
        };
        let (lo, hi) = (
            [f(foot.x) - lm.half, f(foot.y), f(foot.z) - zh],
            [f(foot.x) + lm.half, f(foot.y) + lm.top, f(foot.z) + zh],
        );
        let p = cam.of_box(lo, hi);
        let h = p.rect.map_or(0.0, |r| r.height());
        out.push(Lm {
            id,
            name: lm.name,
            gap,
            bearing: off_look(input.aim, me, foot),
            h_px: h,
            h_share: h / cam.h as f32,
        });
    }
    out
}

/// The creatures and critters the screen shows, from the world as `observe`
/// reads it (`play::Session::bodies`, which needs a session; this needs a
/// world).
fn bodies_of(w: &World, seat: usize, input: Input, cam: &Camera) -> Vec<Body> {
    let _ = cam;
    let me = w.players[seat].pos;
    let mut out = Vec::new();
    let mut push = |key: String,
                    name: String,
                    pos: V3,
                    point: V3,
                    facing: Option<Fx>,
                    pace: u8,
                    alert: bool,
                    shows: &'static str| {
        let gap = flat(pos, me);
        if gap > NOTICE || !screen::in_view(w, seat, input, point) {
            return;
        }
        let facing_off = facing.map(|fc| {
            let d = me.sub(pos);
            f(wrap_turns(atan2_turns(d.z, d.x).sub(fc))).abs() * 360.0
        });
        out.push(Body {
            key,
            name,
            gap,
            bearing: off_look(input.aim, me, pos),
            facing_off,
            pace,
            alert,
            shows,
        });
    };
    for (i, mon) in w.monsters.iter().enumerate() {
        let Some(mon) = mon.filter(|x| x.alive()) else {
            continue;
        };
        let sp = mon.sp();
        let (alert, shows) = match mon.doing {
            sim::monster::Doing::Prowl => match sim::species::brackenmaw::looks(&mon) {
                Some(words @ ("frozen flat" | "stalking low")) => (true, words),
                Some(words) => (false, words),
                None => (false, "prowling"),
            },
            _ => (true, "gathering itself to strike"),
        };
        let moving = mon.speed.abs().raw() > Fx::ratio(1, 20).raw();
        push(
            format!("m{i}"),
            sp.name.to_lowercase(),
            mon.pos,
            mon.nearest_to(aim_chest(me)),
            Some(mon.yaw),
            u8::from(moving),
            alert,
            shows,
        );
    }
    let sp = w.critters.sp();
    for (i, c) in w.critters.iter().enumerate() {
        if !c.alive() {
            continue;
        }
        let lakestilt = sp.id == sim::species::SpeciesId::LAKESTILTS;
        let running = lakestilt
            && w.pack.is_some_and(|p| {
                sim::species::lakestilts::mood(&p) == sim::species::lakestilts::Mood::Bolting
            });
        let (alert, shows, pace) = if running {
            (true, "running", 2)
        } else if lakestilt && sim::species::lakestilts::head_is_down(c) {
            (false, "head down", 0)
        } else if lakestilt {
            (true, "head up", 0)
        } else {
            (false, "about", 0)
        };
        let name = sp.name.to_lowercase();
        let name = name.trim_end_matches('s').to_string();
        push(
            format!("c{i}"),
            name,
            c.pos,
            c.body(sp).middle(),
            Some(Fx::from_raw(i32::from(c.yaw))),
            pace,
            alert,
            shows,
        );
    }
    if w.bred.on {
        let (origin, ground) = (w.map_origin(), w.terrain());
        let high = sim::breed::world::on_the_lid(w);
        for kind in sim::breed::world::drawn_in(w.arena) {
            let Some(l) = w.bred.body_of(kind, w.frame as i32, origin, &ground, high) else {
                continue;
            };
            if !l.alive() {
                continue;
            }
            let (_, top) = sim::breed::world::size_of(kind);
            let at = l.pos();
            let point = at.add(V3::new(Fx::ZERO, Fx::from_raw(top.raw() / 2), Fx::ZERO));
            let herd = sim::breed::world::is_herd(&l);
            let (pace, shows) = match l.act {
                1 if l.share > 1 << 14 => (2, "running"),
                1 => (1, "walking"),
                3 => (2, "in a move"),
                2 => (0, "under the ground"),
                _ => (0, "standing"),
            };
            push(
                format!("b{kind}"),
                play::bred_name(kind, herd),
                at,
                point,
                Some(Fx::from_raw(i32::from(l.facing))),
                pace,
                pace > 0,
                shows,
            );
        }
    }
    out
}

fn aim_chest(me: V3) -> V3 {
    sim::aim::origin(me)
}

/// What lies on the ground from her to a point: the climb and the descent
/// summed over every 5 m, and the metres of it through water.
fn ground_between(w: &World, from: V3, to: V3) -> (f32, f32, f32) {
    let t = w.terrain();
    let len = flat(from, to);
    let steps = (len / 5.0).ceil().max(1.0) as i32;
    let (mut climb, mut descent, mut wet) = (0.0, 0.0, 0.0);
    let mut last = f(t.relief_at(from));
    for k in 1..=steps {
        let u = k as f32 / steps as f32;
        let at = V3::new(
            fx(f(from.x) + (f(to.x) - f(from.x)) * u),
            from.y,
            fx(f(from.z) + (f(to.z) - f(from.z)) * u),
        );
        let h = f(t.relief_at(at));
        if h > last {
            climb += h - last;
        } else {
            descent += last - h;
        }
        last = h;
        if t.water_depth_at(V3::new(at.x, fx(h), at.z)).is_some() {
            wet += len / steps as f32;
        }
    }
    (climb, descent, wet)
}

/// Walk a tape through and look every [`SAMPLE`] frames.
fn sample(tape: &Tape, o: &Options) -> Result<(Vec<Smp>, f32), String> {
    let table = play::underfall_landmarks();
    let seat = o.seat.min(MAX_PLAYERS - 1);
    let start = tape.world()?;
    let (w, h) = o.size;
    let mut out: Vec<Smp> = Vec::new();
    let first = start.frame;
    let mut watch = |_: &World, inputs: [Input; MAX_PLAYERS], after: &World| {
        let n = after.frame.saturating_sub(first);
        if n % SAMPLE != 0 {
            return;
        }
        let input = inputs[seat];
        let me = after.players[seat].pos;
        let cam = Camera::of(after, seat, input, w, h);
        let lms = look_at_world(after, seat, input, &table, &cam);
        let bodies = bodies_of(after, seat, input, &cam);
        // The promise: the first of the big things in view and not reached, else the fall.
        let pick = PRIORITY
            .iter()
            .find_map(|p| lms.iter().find(|l| l.name == *p && l.gap > REACHED))
            .map(|l| (l.id, true));
        let (id, in_view) = pick.unwrap_or((0, false));
        let lm = &table[id];
        let o = after.map_origin();
        let foot = V3::new(fx(lm.foot[0]), fx(lm.foot[1]), fx(lm.foot[2])).sub(o);
        let (climb, descent, wet_m) = ground_between(after, me, foot);
        let t = after.terrain();
        let wet =
            after.players[seat].swimming() || t.water_depth_at(me).is_some_and(|d| f(d) > 0.3);
        out.push(Smp {
            t: n as f32 / 60.0,
            pos: [f(me.x), f(me.y), f(me.z)],
            wet,
            lms,
            bodies,
            route: Route {
                name: lm.name,
                gap: flat(foot, me),
                in_view,
                climb,
                descent,
                wet_m,
            },
        });
    };
    if start.standing_course().is_some() {
        tape.play(&mut Unfed, |b, i, a| watch(b, i, a))?;
    } else {
        let mut books = regions::Ledger::for_tape(tape, &start, false);
        tape.play(&mut books, |b, i, a| watch(b, i, a))?;
    }
    // Her free pace: the median of her flat speed over the half seconds on level dry ground.
    let mut free: Vec<f32> = Vec::new();
    for pair in out.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let dt = (b.t - a.t).max(0.01);
        let dist = ((b.pos[0] - a.pos[0]).powi(2) + (b.pos[2] - a.pos[2]).powi(2)).sqrt();
        let rise = (b.pos[1] - a.pos[1]).abs();
        if !a.wet && !b.wet && dist / dt > 1.0 && rise / dist.max(0.01) < 0.1 {
            free.push(dist / dt);
        }
    }
    free.sort_by(|a, b| a.total_cmp(b));
    let pace = free.get(free.len() / 2).copied().unwrap_or(0.0);
    Ok((out, pace))
}

// ---------------------------------------------------------------------------
// What is new
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    View,
    Lost,
    Payoff,
    Sighted,
    Turned,
    Ground,
    Arrive,
}

#[derive(Clone, Debug)]
struct Ev {
    s: usize,
    kind: Kind,
    text: String,
    /// Bodies it was about (for the count of what turned toward her).
    who: Vec<String>,
}

fn clock(t: f32) -> String {
    let n = t.round() as u32;
    format!("{}:{:02}", n / 60, n % 60)
}

/// A name with its article: the play tool's bred names carry one already.
fn the(name: &str) -> String {
    if name.starts_with("a ") || name.starts_with("the ") {
        name.to_string()
    } else {
        format!("the {name}")
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    match n {
        1 => format!("one {one}"),
        2 => format!("two {many}"),
        3 => format!("three {many}"),
        4 => format!("four {many}"),
        5 => format!("five {many}"),
        6 => format!("six {many}"),
        _ => format!("{n} {many}"),
    }
}

fn side(deg: f32) -> String {
    if deg.abs() < 5.0 {
        "dead ahead".to_string()
    } else if deg > 0.0 {
        format!("{:.0} degrees right", deg)
    } else {
        format!("{:.0} degrees left", -deg)
    }
}

fn metres(m: f32) -> String {
    if m >= 100.0 {
        format!("{:.0} m", (m / 10.0).round() * 10.0)
    } else {
        format!("{m:.0} m")
    }
}

fn pct(share: f32) -> String {
    if share >= 1.0 {
        "taller than the screen".to_string()
    } else {
        format!("{:.0}% of the screen's height", share * 100.0)
    }
}

/// Every new thing in the walk, in order.
fn events(smp: &[Smp], table: &[play::Landmark], o: &Options) -> Vec<Ev> {
    let mut evs: Vec<Ev> = Vec::new();
    let mut last_seen: HashMap<usize, usize> = HashMap::new();
    let mut size_at: HashMap<usize, f32> = HashMap::new();
    let mut named: Vec<String> = Vec::new();
    let mut filled: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut told: HashMap<(String, u8), usize> = HashMap::new();
    let mut ground_state = 0u8; // 0 open, 1 water, 2 climb, 3 descent
    let mut ground_since = 0usize;
    let back = (ABSENT / (SAMPLE as f32 / 60.0)) as usize;
    let refract = (REFRACT / (SAMPLE as f32 / 60.0)) as usize;
    let look = 4usize; // two seconds
    for (s, now) in smp.iter().enumerate() {
        // Landmarks in view.
        for lm in &now.lms {
            let first = !last_seen.contains_key(&lm.id);
            let gone = last_seen.get(&lm.id).is_some_and(|&p| s - p > back);
            if first || gone {
                size_at.insert(lm.id, lm.h_px);
                let who = lm_words(lm.name);
                let text = if first {
                    format!(
                        "{who} comes into view, {} {}",
                        metres(lm.gap),
                        side(lm.bearing)
                    )
                } else {
                    format!("{who} is back in view, {}", metres(lm.gap))
                };
                evs.push(Ev {
                    s,
                    kind: Kind::View,
                    text,
                    who: Vec::new(),
                });
            } else if lm.h_share >= 1.0 && lm.name != "tree" && filled.insert(lm.id) {
                evs.push(Ev {
                    s,
                    kind: Kind::Payoff,
                    text: format!(
                        "{} now fills the screen's height ({:.0} px), {} off",
                        lm_words(lm.name),
                        lm.h_px,
                        metres(lm.gap)
                    ),
                    who: Vec::new(),
                });
            } else if let Some(&was) = size_at.get(&lm.id)
                && lm.h_px >= was * 2.0
                && lm.h_share < 1.0
                && !filled.contains(&lm.id)
                && lm.name != "tree"
                && lm.h_px >= 12.0
            {
                size_at.insert(lm.id, lm.h_px);
                evs.push(Ev {
                    s,
                    kind: Kind::Payoff,
                    text: format!(
                        "{} has doubled on the screen ({:.0} px, {}), {} off",
                        lm_words(lm.name),
                        lm.h_px,
                        pct(lm.h_share),
                        metres(lm.gap)
                    ),
                    who: Vec::new(),
                });
            }
            last_seen.insert(lm.id, s);
        }
        // The promise leaving the screen.
        let mut seen_ids: Vec<(usize, usize)> = last_seen.iter().map(|(&i, &p)| (i, p)).collect();
        seen_ids.sort();
        for (id, p) in seen_ids {
            let name = table[id].name;
            if (name == "waterfall" || name == "course")
                && p + back / 2 == s
                && !now.lms.iter().any(|l| l.id == id)
            {
                evs.push(Ev {
                    s,
                    kind: Kind::Lost,
                    text: format!("{} has left the screen", lm_words(name)),
                    who: Vec::new(),
                });
            }
        }
        // Bodies in view: a kind first seen, and what turned toward her.
        if o.world {
            let mut groups: HashMap<(String, u8), Vec<(&Body, String)>> = HashMap::new();
            let mut by_gap: Vec<&Body> = now.bodies.iter().collect();
            by_gap.sort_by(|a, b| a.gap.total_cmp(&b.gap));
            for b in by_gap {
                if !named.contains(&b.name) && b.gap <= SEEN_AS {
                    named.push(b.name.clone());
                    evs.push(Ev {
                        s,
                        kind: Kind::Sighted,
                        text: format!(
                            "{} in view, {} {}, {}",
                            the(&b.name),
                            metres(b.gap),
                            side(b.bearing),
                            b.shows
                        ),
                        who: Vec::new(),
                    });
                }
                let Some(old) = s.checked_sub(look).map(|p| &smp[p]) else {
                    continue;
                };
                let Some(before) = old.bodies.iter().find(|x| x.key == b.key) else {
                    continue;
                };
                let faces = b.facing_off.is_some_and(|d| d <= 30.0);
                let was_off = before.facing_off.is_some_and(|d| d >= 60.0);
                // Closing speed over the last second.
                let gap_at =
                    |p: usize| smp[p].bodies.iter().find(|x| x.key == b.key).map(|x| x.gap);
                let closing = match (s.checked_sub(2).and_then(gap_at), gap_at(s - 1)) {
                    // Both half seconds of it, so a step is not a charge.
                    (Some(a), Some(m)) if a - m >= 1.25 && m - b.gap >= 1.25 => a - b.gap,
                    _ => 0.0,
                };
                let how = if faces && was_off {
                    Some((
                        0u8,
                        format!(
                            "turned to face her (from {:.0} to {:.0} degrees off her)",
                            before.facing_off.unwrap_or(0.0),
                            b.facing_off.unwrap_or(0.0)
                        ),
                    ))
                } else if b.pace >= 1 && closing >= 2.5 && b.facing_off.is_none_or(|d| d <= 60.0) {
                    Some((1, format!("came on toward her, closing {closing:.1} m/s")))
                } else if b.alert && !before.alert && b.gap <= 100.0 {
                    Some((2, b.shows.to_string()))
                } else {
                    None
                };
                if let Some((k, words)) = how {
                    let key = (b.key.clone(), k);
                    if told.get(&key).is_none_or(|&p| s - p > refract) {
                        told.insert(key, s);
                        groups
                            .entry((b.name.clone(), k))
                            .or_default()
                            .push((b, words));
                    }
                }
            }
            let mut keys: Vec<_> = groups.keys().cloned().collect();
            keys.sort();
            for k in keys {
                let g = &groups[&k];
                let near = g
                    .iter()
                    .min_by(|a, b| a.0.gap.total_cmp(&b.0.gap))
                    .map(|x| x.0)
                    .unwrap_or(g[0].0);
                let nm = if g.len() > 1 {
                    format!("{} of {}", plural(g.len(), "one", "ones"), the(&k.0))
                } else {
                    the(&k.0)
                };
                let verb = match k.1 {
                    0 => format!("{} {}", nm, g[0].1),
                    1 => format!("{} {}", nm, g[0].1),
                    _ => format!("{nm}: {}", g[0].1),
                };
                evs.push(Ev {
                    s,
                    kind: Kind::Turned,
                    text: format!(
                        "{verb}; {} {} {}",
                        if g.len() > 1 { "the nearest" } else { "it is" },
                        metres(near.gap),
                        side(near.bearing)
                    ),
                    who: g.iter().map(|x| x.0.key.clone()).collect(),
                });
            }
        }
        // The ground: water, a climb, a descent.
        if s >= look {
            let was = &smp[s - look];
            let flat_d =
                ((now.pos[0] - was.pos[0]).powi(2) + (now.pos[2] - was.pos[2]).powi(2)).sqrt();
            let rise = now.pos[1] - was.pos[1];
            let state = if now.wet && was.wet {
                1
            } else if rise > 3.0 && rise / flat_d.max(0.1) > 0.2 {
                2
            } else if rise < -3.0 && -rise / flat_d.max(0.1) > 0.2 {
                3
            } else {
                0
            };
            if state != ground_state && state != 0 && s - ground_since > refract / 2 {
                let words = match state {
                    1 => "she is wading into water".to_string(),
                    2 => format!("the ground turns to a climb ({:.0} m up in 2 s)", rise),
                    _ => format!("the ground turns to a descent ({:.0} m down in 2 s)", -rise),
                };
                evs.push(Ev {
                    s,
                    kind: Kind::Ground,
                    text: words,
                    who: Vec::new(),
                });
            }
            if state != ground_state {
                ground_state = state;
                ground_since = s;
            }
        }
    }
    if let Some(last) = smp.len().checked_sub(1) {
        evs.push(Ev {
            s: last,
            kind: Kind::Arrive,
            text: if smp[last].route.gap <= REACHED + 15.0 {
                format!(
                    "she stops {} from the great waterfall's foot",
                    metres(smp[last].route.gap)
                )
            } else {
                format!(
                    "the walk ends, {} from the great waterfall",
                    metres(smp[last].route.gap)
                )
            },
            who: Vec::new(),
        });
    }
    evs
}

// ---------------------------------------------------------------------------
// The scene
// ---------------------------------------------------------------------------

/// How she moved between two samples.
struct Pace {
    metres: f32,
    secs: f32,
    speed: f32,
    rise: f32,
    wet: f32,
}

fn pace_between(smp: &[Smp], a: usize, b: usize) -> Pace {
    let secs = (smp[b].t - smp[a].t).max(0.01);
    let mut metres = 0.0;
    let mut wet = 0usize;
    for k in a..b {
        let (p, q) = (&smp[k], &smp[k + 1]);
        metres += ((q.pos[0] - p.pos[0]).powi(2) + (q.pos[2] - p.pos[2]).powi(2)).sqrt();
        if q.wet {
            wet += 1;
        }
    }
    Pace {
        metres,
        secs,
        speed: metres / secs,
        rise: smp[b].pos[1] - smp[a].pos[1],
        wet: wet as f32 / (b - a).max(1) as f32,
    }
}

fn pace_words(p: &Pace, free: f32, detail: bool) -> String {
    let ground = if p.wet >= 0.3 {
        "through water".to_string()
    } else if p.rise.abs() > 0.15 * p.metres.max(1.0) && p.rise.abs() > 2.0 {
        if p.rise > 0.0 {
            format!("up a slope ({:.0} m up)", p.rise)
        } else {
            format!("down a slope ({:.0} m down)", -p.rise)
        }
    } else {
        "over level dry ground".to_string()
    };
    let slowed = if free > 0.0 && p.speed < 0.8 * free {
        if p.wet >= 0.3 {
            format!(
                ", slowed by the water to {:.0} percent of her pace",
                p.speed / free * 100.0
            )
        } else if p.rise > 2.0 {
            format!(
                ", slowed by the slope to {:.0} percent of her pace",
                p.speed / free * 100.0
            )
        } else {
            format!(
                ", at {:.0} percent of her pace with no water or slope to account for it",
                p.speed / free * 100.0
            )
        }
    } else {
        String::new()
    };
    let rate = if detail {
        format!(" ({:.1} m/s, free pace {:.1})", p.speed, free)
    } else {
        format!(" ({:.1} m/s)", p.speed)
    };
    if p.secs < 1.0 {
        return String::new();
    }
    format!(
        "She covered {:.0} m in {:.0} s{rate}, {ground}{slowed}.",
        p.metres, p.secs
    )
}

fn route_words(r: &Route) -> String {
    let ground = if r.climb < 3.0 && r.descent < 3.0 && r.wet_m < 5.0 {
        "open and level".to_string()
    } else {
        let mut parts = Vec::new();
        if r.climb >= 3.0 {
            parts.push(format!("{:.0} m of climb", r.climb));
        }
        if r.descent >= 3.0 {
            parts.push(format!("{:.0} m of descent", r.descent));
        }
        if r.wet_m >= 5.0 {
            parts.push(format!("{:.0} m of water", r.wet_m));
        }
        parts.join(", ")
    };
    format!(
        "Ahead: {}, {}{}; on the straight line the ground is {ground}.",
        lm_words(r.name),
        metres(r.gap),
        if r.in_view {
            ""
        } else {
            " (not on the screen)"
        },
    )
}

fn picture_words(now: &Smp, was: Option<&Smp>, o: &Options) -> String {
    let mut big: Vec<&Lm> = now
        .lms
        .iter()
        .filter(|l| l.name != "tree" || l.gap <= 40.0)
        .collect();
    big.sort_by(|a, b| a.gap.total_cmp(&b.gap));
    if big.is_empty() {
        return "Nothing large is on the screen.".to_string();
    }
    let parts: Vec<String> = big
        .iter()
        .take(if o.detail { 3 } else { 2 })
        .map(|l| {
            let change = was
                .and_then(|w| w.lms.iter().find(|x| x.id == l.id))
                .map(|x| {
                    let r = l.h_px / x.h_px.max(1.0);
                    if l.h_share >= 1.0 && x.h_share >= 1.0 {
                        String::new()
                    } else if r > 1.1 {
                        format!(", grown from {}", pct(x.h_share))
                    } else if r < 0.9 {
                        format!(", shrunk from {}", pct(x.h_share))
                    } else {
                        String::new()
                    }
                })
                .unwrap_or_default();
            let size = if l.h_px <= o.speck_px {
                "a speck".to_string()
            } else {
                format!("{}, {:.0} px", pct(l.h_share), l.h_px)
            };
            format!(
                "{} {}, {}, {size}{change}",
                lm_words(l.name),
                metres(l.gap),
                side(l.bearing)
            )
        })
        .collect();
    format!("In view: {}.", parts.join("; "))
}

/// One finished walk's numbers, for the last lines and the tests.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Numbers {
    pub secs: f32,
    pub longest_empty: f32,
    pub longest_at: f32,
    pub new_things: usize,
    pub per_minute: f32,
    pub turned: usize,
    pub fall_first: Option<f32>,
    pub fall_in_view: f32,
    pub fall_fraction: f32,
    pub empty_stretches: usize,
}

/// The walk told, and its numbers.
pub fn tell_walk(tape: &Tape, o: &Options) -> Result<(String, Numbers), String> {
    let (smp, free) = sample(tape, o)?;
    scene(&smp, &play::underfall_landmarks(), free, o)
}

/// The scene told from what was looked at: the whole of the narrator that
/// needs no world, so a handmade walk can be told too.
fn scene(
    smp: &[Smp],
    table: &[play::Landmark],
    free: f32,
    o: &Options,
) -> Result<(String, Numbers), String> {
    if smp.len() < 2 {
        return Err("the tape is too short to walk".to_string());
    }
    let evs = events(smp, table, o);
    let end = smp.len() - 1;
    let secs = smp[end].t;

    // The opening picture (the first look) is told once and is not counted.
    let opening: Vec<&Ev> = evs
        .iter()
        .filter(|e| e.s == 0 && e.kind != Kind::Arrive)
        .collect();
    let evs: Vec<Ev> = evs.iter().filter(|e| e.s > 0).cloned().collect();

    // New things, grouped into beats.
    let mut beats: Vec<Vec<&Ev>> = Vec::new();
    for e in &evs {
        match beats.last_mut() {
            Some(b) if smp[e.s].t - smp[b[0].s].t <= MERGE => b.push(e),
            _ => beats.push(vec![e]),
        }
    }
    let mut n = Numbers {
        secs,
        new_things: evs.len(),
        per_minute: evs.len() as f32 / (secs / 60.0).max(1e-3),
        ..Numbers::default()
    };
    let mut who: Vec<&String> = evs.iter().flat_map(|e| e.who.iter()).collect();
    who.sort();
    who.dedup();
    n.turned = who.len();
    // The fall in view.
    let fall = table.iter().position(|l| l.name == "waterfall");
    let in_view = |s: &Smp| fall.is_some_and(|id| s.lms.iter().any(|l| l.id == id));
    n.fall_first = smp.iter().find(|s| in_view(s)).map(|s| s.t);
    let seen = smp.iter().filter(|s| in_view(s)).count();
    n.fall_in_view = seen as f32 * SAMPLE as f32 / 60.0;
    n.fall_fraction = seen as f32 / smp.len() as f32;

    let mut text = String::new();
    let _ = writeln!(
        text,
        "A walk of {} from the wake ledge toward the great waterfall's foot, {} on the map at the start.",
        clock(secs),
        metres(smp[0].route.gap)
    );
    if !opening.is_empty() {
        let (mut seen_lm, mut kinds) = (Vec::new(), Vec::new());
        for e in &opening {
            match e.kind {
                Kind::View if !e.text.starts_with("a tree") => {
                    seen_lm.push(e.text.replace(" comes into view", ""))
                }
                Kind::Sighted => kinds.push(e.text.clone()),
                _ => {}
            }
        }
        let mut line = format!("[{}] At the start the screen holds", clock(smp[0].t));
        if seen_lm.is_empty() {
            line.push_str(" nothing large");
        } else {
            let _ = write!(line, " {}", seen_lm.join("; "));
        }
        if o.world && !kinds.is_empty() {
            let show = if o.detail { 5 } else { 2 };
            let _ = write!(
                line,
                "; {} kinds of creature in view (the nearest: {}{})",
                kinds.len(),
                kinds
                    .iter()
                    .take(show)
                    .map(|k| k.replace(" in view", ""))
                    .collect::<Vec<_>>()
                    .join("; "),
                if kinds.len() > show {
                    "; and others"
                } else {
                    ""
                }
            );
        }
        let _ = writeln!(text, "{line}.");
        if o.space {
            let _ = writeln!(text, "    {}", route_words(&smp[0].route));
        }
    }
    let mut last_new = 0usize;
    let mut last_told = 0usize;
    let stretch = |from: usize, to: usize, text: &mut String, n: &mut Numbers| {
        // A long empty stretch: told when it ends.
        let len = smp[to].t - smp[from].t;
        if len > n.longest_empty {
            n.longest_empty = len;
            n.longest_at = smp[from].t;
        }
        if len <= EMPTY {
            return;
        }
        n.empty_stretches += 1;
        let p = pace_between(smp, from, to);
        let mut line = format!(
            "[{}-{}] {:.0} s with nothing new, a long empty stretch: nothing came into view, turned toward her or paid off.",
            clock(smp[from].t),
            clock(smp[to].t),
            len
        );
        if o.time {
            let _ = write!(line, " {}", pace_words(&p, free, o.detail));
        }
        let mut second = String::new();
        if o.screen {
            let _ = write!(second, " {}", picture_words(&smp[to], Some(&smp[from]), o));
        }
        if o.space {
            let _ = write!(second, " {}", route_words(&smp[to].route));
        }
        let _ = writeln!(text, "{line}");
        if !second.is_empty() {
            let _ = writeln!(text, "   {second}");
        }
    };
    for b in &beats {
        let s = b.iter().map(|e| e.s).max().unwrap_or(0);
        let first = b[0].s;
        stretch(last_new, first, &mut text, &mut n);
        if smp[first].t - smp[last_new].t > EMPTY {
            last_told = first;
        }
        let now = &smp[s];
        // Creatures first in view are folded into one clause when there are several.
        let sighted: Vec<&&Ev> = b.iter().filter(|e| e.kind == Kind::Sighted).collect();
        let mut head: Vec<String> = b
            .iter()
            .filter(|e| e.kind != Kind::Sighted || sighted.len() <= 2)
            .map(|e| e.text.clone())
            .collect();
        if sighted.len() > 2 {
            head.push(format!(
                "{} kinds of creature first in view (the nearest: {})",
                sighted.len(),
                sighted[0].text.replace(" in view", "")
            ));
        }
        let mut line = format!("[{}] New: {}.", clock(now.t), head.join("; "));
        if o.time {
            let _ = write!(
                line,
                " {:.0} s since the last new thing. {}",
                smp[first].t - smp[last_new].t,
                pace_words(
                    &pace_between(
                        smp,
                        if last_told < s {
                            last_told
                        } else {
                            s.saturating_sub(1)
                        },
                        s
                    ),
                    free,
                    o.detail
                )
            );
        }
        let mut second = String::new();
        if o.screen {
            let _ = write!(second, " {}", picture_words(now, smp.get(last_told), o));
        }
        if o.world && o.detail {
            let others: Vec<&Body> = now
                .bodies
                .iter()
                .filter(|x| !b.iter().any(|e| e.who.contains(&x.key)))
                .take(if o.detail { 3 } else { 1 })
                .collect();
            if !others.is_empty() {
                let w: Vec<String> = others
                    .iter()
                    .map(|x| {
                        format!(
                            "{} {} {}, {}",
                            the(&x.name),
                            metres(x.gap),
                            side(x.bearing),
                            x.shows
                        )
                    })
                    .collect();
                let _ = write!(second, " Also in view: {}.", w.join("; "));
            }
        }
        if o.space {
            let _ = write!(second, " {}", route_words(&now.route));
        }
        let _ = writeln!(text, "{line}");
        if !second.trim().is_empty() {
            let _ = writeln!(text, "   {}", second.trim_start());
        }
        last_new = s;
        last_told = s;
    }
    stretch(last_new, end, &mut text, &mut n);

    let _ = writeln!(text, "---");
    let _ = writeln!(
        text,
        "Numbers (no pass marks): {} new things in {} ({:.1} a minute, the opening picture not counted); the longest stretch with nothing new was {:.0} s from {} ({} over {:.0} s); {} creatures turned toward her.",
        n.new_things,
        clock(secs),
        n.per_minute,
        n.longest_empty,
        clock(n.longest_at),
        plural(
            n.empty_stretches,
            "long empty stretch",
            "long empty stretches"
        ),
        EMPTY,
        n.turned
    );
    match n.fall_first {
        Some(t) => {
            let _ = writeln!(
                text,
                "The great waterfall was first in view at {}, {:.0} s before the walk ended ({}); it was on the screen for {:.0} s of the {:.0} s, {:.0} percent of the walk.",
                clock(t),
                secs - t,
                if smp[end].route.gap <= REACHED + 15.0 {
                    "she reached its foot"
                } else {
                    "she had not reached it"
                },
                n.fall_in_view,
                secs,
                n.fall_fraction * 100.0
            );
        }
        None => {
            let _ = writeln!(text, "The great waterfall was never on the screen.");
        }
    }
    let lines = text.lines().count() + 1;
    let tokens = (text.chars().count() + 60) / 4;
    let _ = writeln!(text, "{lines} lines, about {tokens} tokens.");
    Ok((text, n))
}

// ---------------------------------------------------------------------------
// Recording a walk with the testers' bot
// ---------------------------------------------------------------------------

/// **Record the Underfall's walk**: `play`'s Recruit wakes at the ledge and
/// the bot (`go waterfall`) walks to the great waterfall's foot, looking round
/// when it says the ground has not been seen. The tape the session kept.
pub fn record_underfall() -> Result<Tape, String> {
    let mut s = play::Session::new();
    let said = s.run("start underfall novice");
    if said.starts_with("error") {
        return Err(said);
    }
    s.run("wake new=off");
    s.run("look round");
    let mut line = "go waterfall 120s".to_string();
    for _ in 0..40 {
        let r = s.run(&line);
        let woke = r
            .lines()
            .rev()
            .find(|l| l.starts_with("woke:"))
            .unwrap_or("");
        if woke.starts_with("woke: arrived") {
            return Ok(s.tape());
        }
        line = if woke.starts_with("woke: unseen") {
            s.run("look round");
            "go waterfall 120s".to_string()
        } else if woke.starts_with("woke: time") || woke.starts_with("woke: new") {
            "go on 120s".to_string()
        } else if woke.starts_with("woke: dead") || woke.starts_with("woke: cannot") {
            return Err(format!("the bot could not walk it: {woke}"));
        } else {
            "go on 120s".to_string()
        };
    }
    Err("the bot did not arrive in forty tries".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<play::Landmark> {
        vec![play::Landmark {
            name: "waterfall",
            foot: [0.0, 0.0, 0.0],
            half: 10.0,
            top: 50.0,
        }]
    }

    fn fall(gap: f32, px: f32) -> Lm {
        Lm {
            id: 0,
            name: "waterfall",
            gap,
            bearing: 0.0,
            h_px: px,
            h_share: px / 760.0,
        }
    }

    fn at(t: f32, lms: Vec<Lm>, bodies: Vec<Body>) -> Smp {
        Smp {
            t,
            pos: [t * 6.0, 0.0, 0.0],
            wet: false,
            lms,
            bodies,
            route: Route {
                name: "waterfall",
                gap: 400.0 - t * 6.0,
                in_view: true,
                ..Route::default()
            },
        }
    }

    fn beast(gap: f32, facing_off: f32, shows: &'static str) -> Body {
        Body {
            key: "c1".to_string(),
            name: "lakestilt".to_string(),
            gap,
            bearing: 10.0,
            facing_off: Some(facing_off),
            pace: 0,
            alert: false,
            shows,
        }
    }

    /// A walk of `secs` seconds, a look every half second, `make` giving each.
    fn walk(secs: f32, make: impl Fn(f32) -> Smp) -> Vec<Smp> {
        (0..=(secs * 2.0) as usize)
            .map(|i| make(i as f32 / 2.0))
            .collect()
    }

    #[test]
    fn nothing_new_for_fifteen_seconds_is_a_long_empty_stretch() {
        // The fall is in view from the start, barely growing, and nothing else happens.
        let smp = walk(20.0, |t| {
            at(t, vec![fall(400.0 - t * 6.0, 100.0 + t)], vec![])
        });
        let (text, n) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert!(text.contains("a long empty stretch"), "{text}");
        assert!(n.longest_empty >= 15.0, "{}", n.longest_empty);
        assert_eq!(n.empty_stretches, 1, "{text}");
    }

    #[test]
    fn a_short_quiet_stretch_is_not_called_long() {
        let smp = walk(8.0, |t| at(t, vec![fall(400.0 - t * 6.0, 100.0)], vec![]));
        let (text, n) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert!(!text.contains("a long empty stretch"), "{text}");
        assert_eq!(n.empty_stretches, 0);
    }

    #[test]
    fn a_creature_that_turns_toward_her_is_told() {
        // A lakestilt in view at 60 m, facing 90 degrees off her, then facing her.
        let smp = walk(12.0, |t| {
            let b = if t < 5.0 {
                beast(60.0, 90.0, "head down")
            } else {
                beast(60.0, 10.0, "head up")
            };
            at(t, vec![fall(400.0 - t * 6.0, 100.0)], vec![b])
        });
        let (text, n) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert!(text.contains("turned to face her"), "{text}");
        assert_eq!(n.turned, 1, "{text}");
        // With the world layer off it is not told, and not counted as told.
        let off = Options {
            world: false,
            ..Options::default()
        };
        let (quiet, _) = scene(&smp, &table(), 6.0, &off).unwrap();
        assert!(!quiet.contains("turned to face her"), "{quiet}");
    }

    #[test]
    fn a_creature_that_comes_on_is_told_with_its_speed() {
        let smp = walk(10.0, |t| {
            let gap = if t < 4.0 {
                80.0
            } else {
                80.0 - (t - 4.0) * 6.0
            };
            let mut b = beast(gap, 5.0, "walking");
            b.pace = 1;
            at(t, vec![], vec![b])
        });
        let (text, _) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert!(
            text.contains("came on toward her, closing 6.0 m/s"),
            "{text}"
        );
    }

    #[test]
    fn the_waterfall_counters_count_what_was_in_view() {
        // In view for the middle ten seconds of twenty (and a half second).
        let smp = walk(20.0, |t| {
            let lms = if (5.0..15.0).contains(&t) {
                vec![fall(300.0 - t * 6.0, 120.0)]
            } else {
                vec![]
            };
            at(t, lms, vec![])
        });
        let (text, n) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert_eq!(n.fall_first, Some(5.0), "{text}");
        assert!((n.fall_in_view - 10.0).abs() < 0.6, "{}", n.fall_in_view);
        assert!((n.fall_fraction - 0.5).abs() < 0.05, "{}", n.fall_fraction);
        assert!(text.contains("first in view at 0:05"), "{text}");
        assert!(text.contains("tokens."), "{text}");
    }

    #[test]
    fn a_landmark_doubling_is_a_pay_off_and_the_layers_switch_off() {
        let smp = walk(10.0, |t| {
            at(
                t,
                vec![fall(300.0, if t < 5.0 { 100.0 } else { 210.0 })],
                vec![],
            )
        });
        let (text, _) = scene(&smp, &table(), 6.0, &Options::default()).unwrap();
        assert!(text.contains("has doubled on the screen"), "{text}");
        assert!(
            text.contains("In view:") && text.contains("Ahead:"),
            "{text}"
        );
        assert!(text.contains("s since the last new thing"), "{text}");
        let bare = Options {
            screen: false,
            space: false,
            time: false,
            ..Options::default()
        };
        let (b, _) = scene(&smp, &table(), 6.0, &bare).unwrap();
        assert!(!b.contains("In view:") && !b.contains("Ahead:"), "{b}");
        assert!(!b.contains("since the last new thing"), "{b}");
    }

    #[test]
    fn the_same_walk_is_told_the_same() {
        let smp = walk(20.0, |t| {
            at(t, vec![fall(400.0 - t * 6.0, 100.0 + t * 3.0)], vec![])
        });
        let a = scene(&smp, &table(), 6.0, &Options::default()).unwrap().0;
        let b = scene(&smp, &table(), 6.0, &Options::default()).unwrap().0;
        assert_eq!(a, b);
    }

    #[test]
    fn a_recorded_short_walk_is_told_the_same_twice() {
        // The testers' bot, ten seconds of the real Underfall from the wake ledge.
        let mut s = play::Session::new();
        assert!(s.run("start underfall novice").starts_with("started"));
        s.run("wake new=off");
        s.run("look round");
        s.run("go waterfall 12s");
        let tape = s.tape();
        let o = Options::default();
        let (a, n) = tell_walk(&tape, &o).unwrap();
        let (b, _) = tell_walk(&tape, &o).unwrap();
        assert_eq!(a, b);
        assert!(a.starts_with("A walk of 0:"), "{a}");
        assert!(a.contains("Ahead: the great waterfall"), "{a}");
        assert!(n.secs > 5.0, "{}", n.secs);
        assert!(a.contains("Numbers (no pass marks)"), "{a}");
    }
}

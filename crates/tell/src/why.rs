//! **Why a course run failed, and the one change that would have fixed it.**
//!
//! The owner (2026-12-28): "On movement courses: Too early, too late, not far
//! enough, etc need to be clear, and I think also the fix should be clear."
//!
//! A run **failed** here when the course sent the runner back to a checkpoint
//! (`Standing::failures` went up: she fell below a section's line, struck the
//! wrong target, or a section's clock ran out), or when the tape ended with
//! the course unfinished (the limit was reached). Every number in the
//! sentences is read from the simulation, never from words:
//!
//! - **the cause** is classified from facts: where she left the floor and how
//!   far the ledge was (`arena::Terrain::floor_below`), where the volume of a
//!   blow ended against the target it missed (`state::hitbox`), which way she
//!   faced against the bearing of the target at the press, and the clock;
//! - **the fix** is a **counterfactual**: the failing attempt is replayed
//!   from its checkpoint with ONE change (a press moved by up to 30 frames
//!   either way, a hold made longer, the aim turned by steps) and the smallest
//!   change that gets her past the point she failed at is the fix. The tape on
//!   disk is never touched; a replay is deterministic, so the same tape gives
//!   the same sentence;
//! - **the window**: the range of shifts of that press that would have worked,
//!   in frames, and what the failure cost (the seconds from the restart to the
//!   failure, and how much of that was easy ground before the hard part).
//!
//! No pass marks are set here: it prints numbers
//! (docs/design/juice-failure-calibration.md, "Fair and punishing are two
//! numbers").

use sim::fixed::Fx;
use sim::input::Input;
use sim::math::V3;
use sim::replay::Tape;
use sim::state::{MAX_PLAYERS, World};
use sim::targets::{self, Fail, Why as Reason};

use crate::stretch;
use crate::verbs::{self, m, s, seconds};

/// The furthest a press is moved in a counterfactual, frames.
const SHIFT: i32 = 30;
/// The longest a hold is made longer, frames.
const LONGER: i32 = 24;
/// How far the aim is turned, in steps of a sixty-fourth of a turn.
const TURNS: i32 = 16;
/// One step of that turn, in the wire's units (65536 is a whole turn).
const STEP: i32 = 1024;
/// Frames after the failing frame a counterfactual must stay clear for.
const AFTER: usize = 45;
/// How many failures get the counterfactual search (each is hundreds of replays).
const TOLD: usize = 3;

// ---------------------------------------------------------------------------
// What a replay saw
// ---------------------------------------------------------------------------

/// A target as one frame showed it.
#[derive(Clone, Debug)]
struct Seen {
    middle: [f64; 3],
    /// Half its width: how far off its middle a blow still touches.
    reach: f64,
    alive: bool,
    wrong: bool,
}

/// The volume of a blow out this frame.
#[derive(Clone, Debug)]
struct Out {
    from: [f64; 3],
    to: [f64; 3],
    radius: f64,
    targets: Vec<Seen>,
}

/// What one frame showed of the runner and the course.
#[derive(Clone, Debug)]
struct Obs {
    pos: [f64; 3],
    vel: [f64; 3],
    grounded: bool,
    free: bool,
    bits: u16,
    aim: u16,
    failures: u16,
    why: Option<Reason>,
    /// The target that is shaking (the one a wrong blow struck).
    shaken: Option<usize>,
    left: usize,
    section: u8,
    /// Frames of the section's clock left and in all, when it runs.
    clock: Option<(u32, u32)>,
    finished: bool,
    out: Option<Out>,
}

fn v3(p: V3) -> [f64; 3] {
    [verbs::metres(p.x), verbs::metres(p.y), verbs::metres(p.z)]
}

fn fx(x: f64) -> Fx {
    Fx::from_raw((x * 65536.0) as i32)
}

fn point(p: [f64; 3]) -> V3 {
    V3::new(fx(p[0]), fx(p[1]), fx(p[2]))
}

fn observe(w: &World, bits_in: &Input, seat: usize) -> Obs {
    let p = &w.players[seat];
    let now = w.standing_course();
    let out = sim::state::hitbox(p).filter(|h| !h.spent).map(|h| {
        let targets = match &now {
            Some(n) => (0..w.critters.len().min(n.course.targets.len()))
                .map(|i| {
                    let c = &w.critters[i];
                    let b = c.body(w.critters.sp());
                    let half = b.half_len.max(b.half_wid);
                    Seen {
                        middle: v3(b.middle()),
                        reach: verbs::metres(half),
                        alive: c.alive(),
                        wrong: n.course.targets[i].wrong(),
                    }
                })
                .collect(),
            None => Vec::new(),
        };
        Out {
            from: v3(h.from),
            to: v3(h.to),
            radius: verbs::metres(h.radius),
            targets,
        }
    });
    let shaken = now.as_ref().and_then(|n| {
        (0..w.critters.len().min(n.course.targets.len()))
            .find(|i| targets::shaking(&w.critters[*i]) > 0)
    });
    Obs {
        pos: v3(p.pos),
        vel: v3(p.vel),
        grounded: p.grounded,
        free: p.action.actionable(),
        bits: bits_in.bits,
        aim: bits_in.aim,
        failures: now.as_ref().map_or(0, |n| n.failures),
        why: now.as_ref().and_then(|n| n.failed.map(|f| f.0)),
        shaken,
        left: now.as_ref().map_or(0, |n| n.left),
        section: now.as_ref().map_or(0, |n| n.section),
        clock: w.section_time(),
        finished: now.as_ref().is_some_and(|n| n.time.is_some()),
        out,
    }
}

/// One time the course sent her back.
#[derive(Clone, Debug)]
struct Fall {
    /// The frame (an index into the tape) it happened on.
    at: usize,
    why: Reason,
    section: u8,
    shaken: Option<usize>,
}

/// A tape played once, with the world at every restart kept.
struct Played {
    obs: Vec<Obs>,
    falls: Vec<Fall>,
    /// The world before frame `i`, for `i` the start and one past each fall.
    starts: Vec<(usize, World)>,
    course: usize,
    class: sim::Class,
}

fn play(tape: &Tape, seat: usize) -> Result<Played, String> {
    let mut w = tape.world()?;
    let course = w.standing_course().map(|n| n.number);
    let Some(course) = course else {
        return Err("this tape is not a course run".to_string());
    };
    let class = w.players[seat].class;
    let mut starts = vec![(0, w.clone())];
    let mut obs: Vec<Obs> = Vec::new();
    let mut falls = Vec::new();
    let mut events = tape.events.iter().peekable();
    let mut was = w.standing_course().map_or(0, |n| n.failures);
    for (i, inputs) in tape.frames.iter().enumerate() {
        while let Some((at, event)) = events.peek() {
            if *at as usize > i {
                break;
            }
            event.apply(&mut w);
            events.next();
        }
        // The blow's volume is read as the frame's last, so the world after.
        w.advance_fed(*inputs, &[], &[]);
        let o = observe(&w, &inputs[seat], seat);
        if o.failures > was {
            falls.push(Fall {
                at: i,
                why: o.why.unwrap_or(Reason::Slow),
                section: obs.last().map_or(0, |p: &Obs| p.section),
                shaken: o.shaken,
            });
            starts.push((i + 1, w.clone()));
        }
        was = o.failures;
        obs.push(o);
    }
    Ok(Played {
        obs,
        falls,
        starts,
        course,
        class,
    })
}

// ---------------------------------------------------------------------------
// The words
// ---------------------------------------------------------------------------

/// What a press was.
fn button(bit: u16) -> &'static str {
    match bit {
        Input::SPACE => "the jump",
        Input::LEFT => "the left click",
        Input::RIGHT => "the right click",
        Input::MIDDLE => "the middle click",
        Input::MECHANIC => "the class key",
        Input::SPECIAL => "the special key",
        Input::SHIFT => "the dodge",
        Input::CROUCH => "the crouch",
        Input::KEY_F => "F",
        Input::KEY_R => "R",
        _ => "the button",
    }
}

/// The buttons a counterfactual moves: everything but the walk keys.
const PRESSES: [u16; 10] = [
    Input::SPACE,
    Input::LEFT,
    Input::RIGHT,
    Input::MIDDLE,
    Input::MECHANIC,
    Input::SPECIAL,
    Input::SHIFT,
    Input::CROUCH,
    Input::KEY_F,
    Input::KEY_R,
];

fn flat(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// How many degrees the aim `aim` (the wire's turns) is from the bearing
/// from `from` to `to`.
fn off_by(aim: u16, from: [f64; 3], to: [f64; 3]) -> f64 {
    let d = point([to[0] - from[0], 0.0, to[2] - from[2]]);
    let want = hunt::turns_to_aim(sim::math::atan2_turns(d.z, d.x));
    let diff = (aim.wrapping_sub(want)) as i16;
    (diff as f64 / 65536.0 * 360.0).abs()
}

/// A press: the frame a button went down and the frame it came up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub bit: u16,
    pub down: usize,
    pub up: usize,
}

/// The presses of the walk-free buttons within `[from, to]`.
fn presses(obs: &[Obs], from: usize, to: usize) -> Vec<Press> {
    let mut out = Vec::new();
    for bit in PRESSES {
        let mut i = from;
        while i <= to {
            let held = obs[i].bits & bit != 0;
            let before = i > from && obs[i - 1].bits & bit != 0;
            if held && !before {
                let mut j = i;
                while j + 1 < obs.len() && obs[j + 1].bits & bit != 0 {
                    j += 1;
                }
                out.push(Press {
                    bit,
                    down: i,
                    up: j + 1,
                });
                i = j + 1;
            } else {
                i += 1;
            }
        }
    }
    out.sort_by_key(|p| p.down);
    out
}

// ---------------------------------------------------------------------------
// The cause
// ---------------------------------------------------------------------------

/// What kind of miss it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    TooEarly,
    TooLate,
    TooShort,
    WrongDirection,
    RanOutOfTime,
    WrongTarget,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::TooEarly => "too early",
            Kind::TooLate => "too late",
            Kind::TooShort => "too short",
            Kind::WrongDirection => "wrong direction",
            Kind::RanOutOfTime => "ran out of time",
            Kind::WrongTarget => "wrong target",
        }
    }
}

/// A cause found, in numbers and in a sentence.
#[derive(Clone, Debug)]
pub struct Cause {
    pub kind: Kind,
    pub sentence: String,
    /// The frame the hard part began at (the press, the edge, the first blow).
    pub hard_from: usize,
    /// The press that is to blame, when one is.
    pub press: Option<Press>,
    /// For a fall: where the ledge she was heading for lies.
    goal: Option<Goal>,
}

/// Where a fall was meant to end.
#[derive(Clone, Copy, Debug)]
enum Goal {
    /// A ledge: from where she left the floor, along a heading, this far.
    Ledge {
        off: [f64; 3],
        heading: [f64; 2],
        far: f64,
    },
    /// No ledge on her heading: the target nearest her, which she was this
    /// far (flat) from when she left the floor.
    Toward { at: [f64; 3], dist: f64 },
}

impl Goal {
    /// Is a body standing at `at` there?
    fn reached(self, at: [f64; 3]) -> bool {
        match self {
            Goal::Ledge { off, heading, far } => {
                let along = (at[0] - off[0]) * heading[0] + (at[2] - off[2]) * heading[1];
                let ledge = [off[0] + heading[0] * far, off[1], off[2] + heading[1] * far];
                along >= far - 0.3 && flat(at, ledge) < 5.0
            }
            Goal::Toward { at: to, dist } => flat(at, to) < dist - 2.0,
        }
    }
}

/// The floor a body over `at` stands on, looking from well above it.
fn floor(w: &World, at: [f64; 3]) -> f64 {
    let t = w.terrain();
    verbs::metres(t.floor_below(point([at[0], at[1] + 6.0, at[2]])))
}

/// Where the platform she took off from ends, along `dir` from `from`
/// (metres along), and where the next floor above the line begins; a pit
/// between, if there is one.
fn ledge(w: &World, from: [f64; 3], dir: [f64; 2], line: f64) -> (Option<f64>, Option<f64>) {
    let base = from[1];
    let mut edge = None;
    let mut step = 0.0;
    while step < 24.0 {
        let p = [from[0] + dir[0] * step, base, from[2] + dir[1] * step];
        let h = floor(w, p);
        if edge.is_none() {
            if h < base - 0.6 {
                edge = Some(step);
            }
        } else if h > line + 0.5 && h > base - 6.0 {
            return (edge, Some(step));
        }
        step += 0.05;
    }
    (edge, None)
}

/// What the verb sheet says of a gap: whether a plain jump covers it.
fn gap_note(class: sim::Class, gap: f64) -> String {
    let sheet = verbs::sheet(class);
    let jump = sheet
        .lines
        .iter()
        .find(|l| l.name == "Jump" && !l.chain)
        .map_or(0.0, |l| l.flat);
    if gap <= jump {
        return format!(
            " A plain jump covers {} m on the flat, so the gap is within it.",
            m(jump)
        );
    }
    let other = sheet
        .lines
        .iter()
        .filter(|l| l.flat >= gap && l.family != verbs::Family::Walk)
        .min_by(|a, b| a.flat.total_cmp(&b.flat));
    match other {
        Some(l) => format!(
            " A plain jump covers only {} m on the flat; the sheet's {} covers {} m.",
            m(jump),
            l.name,
            m(l.flat)
        ),
        None => format!(
            " A plain jump covers only {} m on the flat, and nothing on the sheet covers {} m.",
            m(jump),
            m(gap)
        ),
    }
}

/// The middle of the standing target nearest `from`, flat, in the world `w`.
fn nearest_target(w: &World, from: [f64; 3]) -> Option<[f64; 3]> {
    let now = w.standing_course()?;
    (0..w.critters.len().min(now.course.targets.len()))
        .filter(|i| w.critters[*i].alive() && !now.course.targets[*i].wrong())
        .map(|i| v3(w.critters[i].body(w.critters.sp()).middle()))
        .min_by(|a, b| flat(*a, from).total_cmp(&flat(*b, from)))
}

/// A fall: she went below the section's line.
fn fell(pl: &Played, w: &World, fall: &Fall, from: usize) -> Cause {
    let obs = &pl.obs;
    let at = fall.at;
    let course = targets::course(pl.course);
    let line = course
        .sections
        .get(fall.section as usize)
        .and_then(|sec| {
            sec.fails.iter().find_map(|f| match f {
                Fail::Below(h) => Some(*h as f64 / 100.0),
                _ => None,
            })
        })
        .unwrap_or(0.0);
    // The last frame she was on the floor, before the fall.
    let mut leave = at;
    while leave > from && !obs[leave - 1].grounded {
        leave -= 1;
    }
    let leave = leave.saturating_sub(1).max(from);
    let off = obs[leave].pos;
    let heading = {
        let v = obs[(leave + 1).min(at)].vel;
        let n = (v[0] * v[0] + v[2] * v[2]).sqrt();
        if n > 0.3 {
            [v[0] / n, v[2] / n]
        } else {
            [
                (obs[at].aim as f64 / 65536.0 * std::f64::consts::TAU).cos(),
                (obs[at].aim as f64 / 65536.0 * std::f64::consts::TAU).sin(),
            ]
        }
    };
    let speed = {
        let v = obs[(leave + 1).min(at)].vel;
        (v[0] * v[0] + v[2] * v[2]).sqrt()
    };
    let press = presses(obs, from, at)
        .into_iter()
        .rfind(|p| p.bit == Input::SPACE && p.down + 12 >= leave && p.down <= at);
    let (edge, far) = ledge(w, off, heading, line);
    // Where she crossed the height of the ledge, going down.
    let landing = far.map(|far| {
        let top = {
            let p = [off[0] + heading[0] * far, off[1], off[2] + heading[1] * far];
            floor(w, p)
        };
        let mut k = leave;
        while k < at && !(obs[k].vel[1] < 0.0 && obs[k].pos[1] <= top + 0.05) {
            k += 1;
        }
        let q = obs[k].pos;
        let along = (q[0] - off[0]) * heading[0] + (q[2] - off[2]) * heading[1];
        let side = (q[0] - off[0]) * -heading[1] + (q[2] - off[2]) * heading[0];
        (along, side, top)
    });
    let hard_from = press.map_or(leave, |p| p.down);
    let (kind, sentence) = match (edge, far, landing, press) {
        (Some(e), Some(f), Some((along, side, _)), Some(p)) => {
            let rest = e - 0.0;
            let short = f - along;
            let gap = f - e;
            if side.abs() > short.max(0.3) && side.abs() > 0.8 {
                (
                    Kind::WrongDirection,
                    format!(
                        "She fell at {} s: the jump went {} m to the {} of the ledge, the ledge being {} m ahead.",
                        s(seconds(at as u32)),
                        m(side.abs()),
                        if side > 0.0 { "left" } else { "right" },
                        m(f)
                    ),
                )
            } else if rest > 0.5 {
                let frames = if speed > 0.1 {
                    rest / speed * 60.0
                } else {
                    0.0
                };
                (
                    Kind::TooEarly,
                    format!(
                        "She fell at {} s: the jump left the floor {} m ({} frames) before the edge and landed {} m short of the ledge, which is {} m across.",
                        s(seconds(at as u32)),
                        m(rest),
                        frames.round(),
                        m(short.clamp(0.0, gap.max(0.0))),
                        m(gap)
                    ),
                )
            } else if p.down <= leave + 2 && short < 0.3 {
                (
                    Kind::TooShort,
                    format!(
                        "She fell at {} s: the jump from the edge reached the ledge ({} m across) only as far as its lip, {} m to one side, and she did not stay on it.",
                        s(seconds(at as u32)),
                        m(gap),
                        m(side.abs())
                    ),
                )
            } else if p.down <= leave + 2 {
                (
                    Kind::TooShort,
                    format!(
                        "She fell at {} s: the jump left from the edge and landed {} m short of the ledge, which is {} m across.",
                        s(seconds(at as u32)),
                        m(short.clamp(0.0, gap.max(0.0))),
                        m(gap)
                    ),
                )
            } else {
                let after = p.down.saturating_sub(leave + 1);
                (
                    Kind::TooLate,
                    format!(
                        "She fell at {} s: the jump was pressed {} frames after she left the edge and landed {} m short of the ledge.",
                        s(seconds(at as u32)),
                        after,
                        m(short.max(0.0))
                    ),
                )
            }
        }
        (Some(e), Some(f), _, None) => (
            Kind::TooLate,
            format!(
                "She fell at {} s: she walked off the edge without jumping; the ledge was {} m across.",
                s(seconds(at as u32)),
                m(f - e)
            ),
        ),
        (_, None, _, _) => {
            // No floor on her heading: how far off the nearest target was it?
            let to = nearest_target(w, off);
            let angle = to.map(|at| {
                let b = (at[2] - off[2]).atan2(at[0] - off[0]);
                let h = heading[1].atan2(heading[0]);
                let mut d = (b - h).to_degrees().abs() % 360.0;
                if d > 180.0 {
                    d = 360.0 - d;
                }
                d
            });
            match angle {
                Some(a) if a > 90.0 => (
                    Kind::WrongDirection,
                    format!(
                        "She fell at {} s: she left the floor heading {} degrees away from the nearest target (more than a quarter turn), with no floor within 24 m that way.",
                        s(seconds(at as u32)),
                        a.round()
                    ),
                ),
                Some(a) => (
                    Kind::TooShort,
                    format!(
                        "She fell at {} s: she left the floor at {} m/s heading {} degrees off the nearest target, with no floor within 24 m on that line.",
                        s(seconds(at as u32)),
                        m(speed),
                        a.round()
                    ),
                ),
                None => (
                    Kind::TooShort,
                    format!(
                        "She fell at {} s: she left the floor with no floor within 24 m on her heading.",
                        s(seconds(at as u32))
                    ),
                ),
            }
        }
        _ => (
            Kind::TooShort,
            format!(
                "She fell at {} s, short of the floor she was heading for.",
                s(seconds(at as u32))
            ),
        ),
    };
    let mut sentence = sentence;
    if let (Some(e), Some(f)) = (edge, far) {
        sentence += &gap_note(pl.class, f - e);
    }
    Cause {
        kind,
        sentence,
        hard_from,
        press,
        goal: match far {
            Some(far) => Some(Goal::Ledge { off, heading, far }),
            None => nearest_target(w, off).map(|at| Goal::Toward {
                at,
                dist: flat(at, off),
            }),
        },
    }
}

/// The last blow of the attempt that missed every target, read against the
/// target it was nearest.
fn missed(pl: &Played, from: usize, to: usize) -> Option<Cause> {
    let obs = &pl.obs;
    // Runs of frames with a volume out.
    let mut blows: Vec<(usize, usize)> = Vec::new();
    let mut i = from;
    while i <= to {
        if obs[i].out.is_some() {
            let a = i;
            while i < to && obs[i + 1].out.is_some() {
                i += 1;
            }
            blows.push((a, i));
        }
        i += 1;
    }
    let ps = presses(obs, from, to);
    for (a, b) in blows.into_iter().rev() {
        // The closest the volume came to anything standing and right.
        let mut best: Option<(f64, usize, usize, [f64; 3])> = None;
        for (k, ob) in obs.iter().enumerate().take(b + 1).skip(a) {
            let o = ob.out.as_ref()?;
            for (t, seen) in o.targets.iter().enumerate() {
                if !seen.alive || seen.wrong {
                    continue;
                }
                let d = seg_dist(o.from, o.to, seen.middle) - o.radius - seen.reach;
                if best.is_none_or(|x| d < x.0) {
                    best = Some((d, k, t, seen.middle));
                }
            }
        }
        let Some((d, k, _t, mid)) = best else {
            continue;
        };
        if d <= 0.0 {
            // It touched one, and the blow was not what failed.
            continue;
        }
        let o = obs[k].out.as_ref()?;
        let me = obs[k].pos;
        let v = obs[k].vel;
        let sp = (v[0] * v[0] + v[2] * v[2]).sqrt();
        let (ux, uz) = if sp > 0.5 {
            (v[0] / sp, v[2] / sp)
        } else {
            let a = obs[k].aim as f64 / 65536.0 * std::f64::consts::TAU;
            (a.cos(), a.sin())
        };
        let (rx, rz) = (mid[0] - o.to[0], mid[2] - o.to[2]);
        let along = rx * ux + rz * uz;
        let lateral = (-rx * uz + rz * ux).abs();
        let press = ps.iter().rfind(|p| p.down <= a).copied();
        let angle = off_by(obs[press.map_or(a, |p| p.down)].aim, me, mid);
        let at = seconds(a as u32);
        let (kind, sentence) = if angle > 90.0 {
            (
                Kind::WrongDirection,
                format!(
                    "The blow at {} s was aimed {} degrees away from the target (more than a quarter turn).",
                    s(at),
                    angle.round()
                ),
            )
        } else if lateral > along.abs() && lateral > 0.5 {
            (
                Kind::WrongDirection,
                format!(
                    "The blow at {} s passed {} m to the side of the target ({} degrees off its bearing).",
                    s(at),
                    m(d),
                    angle.round()
                ),
            )
        } else if along > 0.0 {
            (
                Kind::TooEarly,
                format!(
                    "The blow at {} s was too early: it began while the target was still out of reach, and its volume ended {} m short of it.",
                    s(at),
                    m(d)
                ),
            )
        } else {
            (
                Kind::TooLate,
                format!(
                    "The blow at {} s was too late: the target was already behind the end of its volume by {} m.",
                    s(at),
                    m(d)
                ),
            )
        };
        return Some(Cause {
            kind,
            sentence,
            hard_from: press.map_or(a, |p| p.down),
            press,
            goal: None,
        });
    }
    None
}

/// The shortest distance from a point to a segment, flat.
fn seg_dist(a: [f64; 3], b: [f64; 3], p: [f64; 3]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    let len2 = dx * dx + dz * dz;
    let t = if len2 < 1e-9 {
        0.0
    } else {
        (((p[0] - a[0]) * dx + (p[2] - a[2]) * dz) / len2).clamp(0.0, 1.0)
    };
    let (qx, qz) = (a[0] + dx * t, a[2] + dz * t);
    let flat = ((p[0] - qx).powi(2) + (p[2] - qz).powi(2)).sqrt();
    let qy = a[1] + (b[1] - a[1]) * t;
    let up = (p[1] - qy).abs();
    // A body is as tall as it is wide, near enough: count height past 1 m.
    (flat * flat + (up - 1.0).max(0.0).powi(2)).sqrt()
}

/// The clock ran out (or the limit came): what was lost, and where.
fn slow(tape: &Tape, seat: usize, pl: &Played, from: usize, to: usize) -> Cause {
    let obs = &pl.obs;
    let first = (from..=to)
        .find(|i| obs[*i].clock.is_some_and(|(left, all)| left < all))
        .unwrap_or(from);
    let mut lost = 0.0;
    let mut worst: Option<(f64, f64, f64, String)> = None;
    if let Ok(all) = stretch::stretches(tape, seat) {
        let sheet = verbs::sheet(pl.class);
        for st in &all {
            if (st.to as usize) < from + 1 || (st.from as usize) > to + 1 {
                continue;
            }
            if let stretch::Verdict::Quicker(d) = st.compare(&sheet).verdict {
                lost += d;
                if worst.as_ref().is_none_or(|w| d > w.0) {
                    let c = st.compare(&sheet);
                    let label = c.best.map_or(String::new(), |b| b.label);
                    worst = Some((d, seconds(st.from), seconds(st.to), label));
                }
            }
        }
    }
    let secs = seconds((to + 1 - from) as u32);
    let sentence = match worst {
        Some((d, a, b, label)) => format!(
            "The section ran out of time after {} s: it lost {} s against the quickest the verb sheet knows, {} s of it between {} s and {} s, where {} was quicker.",
            s(secs),
            s(lost),
            s(d),
            s(a),
            s(b),
            if label.is_empty() {
                "something".to_string()
            } else {
                label
            }
        ),
        None => format!(
            "The section ran out of time after {} s, with nothing on the verb sheet quicker than what she did.",
            s(secs)
        ),
    };
    Cause {
        kind: Kind::RanOutOfTime,
        sentence,
        hard_from: first,
        press: None,
        goal: None,
    }
}

// ---------------------------------------------------------------------------
// The counterfactual
// ---------------------------------------------------------------------------

/// What is changed in a replay.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    /// The press moved by this many frames.
    Shift(Press, i32),
    /// The press held this many frames longer.
    Hold(Press, i32),
    /// The aim turned by this many steps around the press.
    Turn(Press, i32),
}

impl Change {
    /// What it costs: frames moved, frames held, steps turned.
    fn size(self) -> i32 {
        match self {
            Change::Shift(_, d) | Change::Hold(_, d) | Change::Turn(_, d) => d.abs(),
        }
    }
}

fn edit(frames: &mut [[Input; MAX_PLAYERS]], seat: usize, change: Change) {
    let n = frames.len() as i64;
    match change {
        Change::Shift(p, d) => {
            for k in p.down..p.up.min(frames.len()) {
                frames[k][seat].bits &= !p.bit;
            }
            for k in p.down..p.up {
                let to = k as i64 + d as i64;
                if to >= 0 && to < n {
                    frames[to as usize][seat].bits |= p.bit;
                }
            }
        }
        Change::Hold(p, d) => {
            for k in p.up..(p.up + d.max(0) as usize).min(frames.len()) {
                frames[k][seat].bits |= p.bit;
            }
        }
        Change::Turn(p, d) => {
            let from = p.down.saturating_sub(30);
            for k in from..(p.up + 10).min(frames.len()) {
                let a = frames[k][seat].aim as i32 + d * STEP;
                frames[k][seat].aim = a.rem_euclid(65536) as u16;
            }
        }
    }
}

/// Does the attempt that begins at `start` get past the failure?
#[allow(clippy::too_many_arguments)]
fn survives(
    tape: &Tape,
    pl: &Played,
    seat: usize,
    start: usize,
    fall: &Fall,
    change: Change,
    line: Option<f64>,
    left_then: usize,
    goal: Option<Goal>,
) -> bool {
    let mut frames: Vec<[Input; MAX_PLAYERS]> = tape.frames[start..].to_vec();
    edit_at(&mut frames, start, seat, change);
    let Some((_, snap)) = pl.starts.iter().find(|(i, _)| *i == start) else {
        return false;
    };
    let mut w = snap.clone();
    let base = w.standing_course().map_or(0, |n| n.failures);
    let mut events = tape
        .events
        .iter()
        .filter(|(at, _)| *at as usize >= start)
        .peekable();
    let end = fall.at.min(tape.frames.len() - 1);
    let last = match fall.why {
        Reason::Wrong => (end + 30).min(tape.frames.len() - 1),
        Reason::Fell => (end + AFTER).min(tape.frames.len() - 1),
        Reason::Slow => end,
    };
    for (k, inputs) in frames.iter().enumerate() {
        let i = start + k;
        if i > last {
            break;
        }
        while let Some((at, event)) = events.peek() {
            if *at as usize > i {
                break;
            }
            event.apply(&mut w);
            events.next();
        }
        w.advance_fed(*inputs, &[], &[]);
        let Some(now) = w.standing_course() else {
            return false;
        };
        if now.failures > base {
            return false;
        }
        // A fall is got past by standing on the far side: on a floor above
        // the line and, where there is a ledge, as far as it.
        if fall.why == Reason::Fell && w.players[seat].grounded {
            let at = v3(w.players[seat].pos);
            let there = goal.is_none_or(|g| g.reached(at));
            if i + 1 >= fall.at && at[1] > line.unwrap_or(0.0) + 0.5 && there {
                return true;
            }
        }
        if i == end && fall.why == Reason::Slow {
            return now.time.is_some() || now.left < left_then;
        }
    }
    fall.why == Reason::Wrong
}

/// [`edit`], for frames that begin at tape index `start`.
fn edit_at(frames: &mut [[Input; MAX_PLAYERS]], start: usize, seat: usize, change: Change) {
    let back = |p: Press| Press {
        bit: p.bit,
        down: p.down - start,
        up: p.up - start,
    };
    let local = match change {
        Change::Shift(p, d) => Change::Shift(back(p), d),
        Change::Hold(p, d) => Change::Hold(back(p), d),
        Change::Turn(p, d) => Change::Turn(back(p), d),
    };
    edit(frames, seat, local);
}

/// What the search found.
#[derive(Clone, Debug)]
pub struct Fix {
    pub sentence: String,
    /// The frames the shifts that worked lie between (earlier is negative).
    pub window: Option<(i32, i32)>,
    /// A single change fixed it.
    pub found: bool,
    /// The change, for a test to put back on the tape.
    change: Option<Change>,
}

#[allow(clippy::too_many_arguments)]
fn search(
    tape: &Tape,
    pl: &Played,
    seat: usize,
    start: usize,
    fall: &Fall,
    cause: &Cause,
    line: Option<f64>,
    left_then: usize,
) -> Fix {
    let goal = cause.goal;
    let obs = &pl.obs;
    // The presses before the failure that could be to blame: those nearest
    // the hard part, the blamed one first.
    let mut ps = presses(obs, start, fall.at);
    ps.retain(|p| {
        p.down + 90 >= cause.hard_from.min(fall.at) || Some(p.down) == cause.press.map(|c| c.down)
    });
    ps.sort_by_key(|p| {
        let near = (p.down as i64 - cause.hard_from as i64).abs();
        (Some(p.down) != cause.press.map(|c| c.down), near)
    });
    ps.truncate(4);
    if ps.is_empty() && fall.why == Reason::Fell {
        // She never pressed anything: invent a jump where she left the floor.
        let down = cause.hard_from.max(start);
        ps.push(Press {
            bit: Input::SPACE,
            down,
            up: down + 14,
        });
    }
    let mut best: Option<Change> = None;
    let ok = |c: Change| survives(tape, pl, seat, start, fall, c, line, left_then, goal);
    let consider = |c: Change, best: &mut Option<Change>| {
        if best.is_none_or(|b| c.size() < b.size()) {
            *best = Some(c);
        }
    };
    for p in &ps {
        for d in 1..=SHIFT {
            if best.is_some_and(|b| d >= b.size()) {
                break;
            }
            for sign in [-1, 1] {
                if p.down as i64 + (sign * d) as i64 >= start as i64
                    && ok(Change::Shift(*p, sign * d))
                {
                    consider(Change::Shift(*p, sign * d), &mut best);
                    break;
                }
            }
        }
        for d in 1..=LONGER {
            if best.is_some_and(|b| d >= b.size()) {
                break;
            }
            if ok(Change::Hold(*p, d)) {
                consider(Change::Hold(*p, d), &mut best);
                break;
            }
        }
        for d in 1..=TURNS {
            if best.is_some_and(|b| d >= b.size()) {
                break;
            }
            for sign in [-1, 1] {
                if ok(Change::Turn(*p, sign * d)) {
                    consider(Change::Turn(*p, sign * d), &mut best);
                    break;
                }
            }
        }
    }
    let Some(c) = best else {
        return Fix {
            sentence: "No single change of one press (moved 30 frames either way, held 24 frames longer, or the aim turned a quarter) would have fixed it; it needs more than one.".to_string(),
            window: None,
            found: false,
            change: None,
        };
    };
    // The window of shifts that work for the press, where it was a shift.
    let window = match c {
        Change::Shift(p, _) => {
            let mut lo = i32::MAX;
            let mut hi = i32::MIN;
            for d in -SHIFT..=SHIFT {
                if p.down as i64 + d as i64 >= start as i64 && ok(Change::Shift(p, d)) {
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
            }
            (lo <= hi).then_some((lo, hi))
        }
        _ => None,
    };
    let sentence = match c {
        Change::Shift(p, d) => {
            let there = (p.down as i64 + d as i64).clamp(0, obs.len() as i64 - 1) as usize;
            let moved = flat(obs[p.down].pos, obs[there].pos);
            format!(
                "Pressing {} {} frames ({:.2} s) {}, {} m {}, would have made it.",
                button(p.bit),
                d.abs(),
                seconds(d.unsigned_abs()),
                if d < 0 { "earlier" } else { "later" },
                m(moved),
                if d < 0 { "back" } else { "further on" }
            )
        }
        Change::Hold(p, d) => format!(
            "Holding {} {} frames ({:.2} s) longer would have made it.",
            button(p.bit),
            d,
            seconds(d as u32)
        ),
        Change::Turn(p, d) => format!(
            "Turning the aim {} degrees to the {} at {} would have made it.",
            ((d.abs() * STEP) as f64 / 65536.0 * 360.0).round(),
            if d > 0 { "right" } else { "left" },
            button(p.bit)
        ),
    };
    Fix {
        sentence,
        window,
        found: true,
        change: Some(c),
    }
}

// ---------------------------------------------------------------------------
// Putting it together
// ---------------------------------------------------------------------------

/// One failure, told.
#[derive(Clone, Debug)]
pub struct Told {
    pub at: f64,
    pub kind: Kind,
    pub cause: String,
    pub fix: Fix,
    /// Seconds from the restart (or the start) to the failure.
    pub redo: f64,
    /// Of which, seconds before the hard part began.
    pub easy: f64,
    /// Seconds from the failure until she could act again.
    pub retry: f64,
}

impl Told {
    pub fn text(&self) -> String {
        let mut out = format!("{} {}", self.cause, self.fix.sentence);
        let mut nums = format!(
            "Redo {} s ({} s of easy ground before the hard part); back in control {} s after the fall",
            s(self.redo),
            s(self.easy),
            s(self.retry)
        );
        if let Some((lo, hi)) = self.fix.window {
            let words = |d: i32| match d {
                0 => "on the frame".to_string(),
                d if d < 0 => format!("{} early", -d),
                d => format!("{d} late"),
            };
            nums += &format!(
                "; the presses that work lie from {} to {} frames ({} wide)",
                words(lo),
                words(hi),
                hi - lo + 1
            );
        }
        out += &format!(" ({nums}.)");
        out
    }
}

/// Every failure of a course run, told. Empty for a run that never failed.
pub fn failures(tape: &Tape, seat: usize) -> Result<Vec<Told>, String> {
    let pl = play(tape, seat)?;
    let mut out = Vec::new();
    let mut from = 0;
    for fall in &pl.falls {
        let snap = pl
            .starts
            .iter()
            .find(|(i, _)| *i == from)
            .map(|(_, w)| w.clone())
            .ok_or("no restart")?;
        let cause = match fall.why {
            Reason::Fell => fell(&pl, &snap, fall, from),
            Reason::Wrong => {
                let n = fall
                    .shaken
                    .map_or("a target that was not to be struck".to_string(), |i| {
                        format!("target {}", i + 1)
                    });
                let press = presses(&pl.obs, from, fall.at).pop();
                Cause {
                    kind: Kind::WrongTarget,
                    sentence: format!(
                        "She struck {n}, which the course says is not to be struck, at {} s.",
                        s(seconds(fall.at as u32))
                    ),
                    hard_from: press.map_or(fall.at, |p| p.down),
                    press,
                    goal: None,
                }
            }
            Reason::Slow => missed(&pl, from, fall.at)
                .map(|mut c| {
                    c.sentence = format!(
                        "The section ran out of time at {} s: {}",
                        s(seconds(fall.at as u32)),
                        c.sentence
                    );
                    c
                })
                .unwrap_or_else(|| slow(tape, seat, &pl, from, fall.at)),
        };
        let line = targets::course(pl.course)
            .sections
            .get(fall.section as usize)
            .and_then(|sec| {
                sec.fails.iter().find_map(|f| match f {
                    Fail::Below(h) => Some(*h as f64 / 100.0),
                    _ => None,
                })
            });
        let left_then = if fall.at > 0 {
            pl.obs[fall.at - 1].left
        } else {
            0
        };
        let fix = if out.len() < TOLD {
            search(tape, &pl, seat, from, fall, &cause, line, left_then)
        } else {
            Fix {
                sentence:
                    "(The change that would fix it is worked out for the first three falls only.)"
                        .to_string(),
                window: None,
                found: false,
                change: None,
            }
        };
        let retry = (fall.at + 1..pl.obs.len())
            .find(|i| pl.obs[*i].free && pl.obs[*i].grounded)
            .map_or(0.0, |i| seconds((i - fall.at - 1) as u32));
        out.push(Told {
            at: seconds(fall.at as u32),
            kind: cause.kind,
            cause: cause.sentence,
            fix,
            redo: seconds((fall.at + 1 - from) as u32),
            easy: seconds(cause.hard_from.saturating_sub(from) as u32),
            retry,
        });
        from = fall.at + 1;
    }
    // The tape ended with the course unfinished: the limit came first.
    let last = pl.obs.last();
    if let Some(o) = last
        && !o.finished
        && !tape.frames.is_empty()
    {
        let c = slow(tape, seat, &pl, from, pl.obs.len() - 1);
        out.push(Told {
            at: seconds(pl.obs.len() as u32),
            kind: Kind::RanOutOfTime,
            cause: format!(
                "The run ended at {} s with {} targets left: {}",
                s(seconds(pl.obs.len() as u32)),
                o.left,
                c.sentence
            ),
            fix: Fix {
                sentence: "A run that ends on its limit has no one press to change.".to_string(),
                window: None,
                found: false,
                change: None,
            },
            redo: seconds((pl.obs.len() - from) as u32),
            easy: seconds(c.hard_from.saturating_sub(from) as u32),
            retry: 0.0,
        });
    }
    Ok(out)
}

/// The paragraph the narrator ends a failed run with; `None` when the run
/// did not fail (or is not a course).
pub fn appendix(tape: &Tape, seat: usize) -> Option<String> {
    let told = failures(tape, seat).ok()?;
    if told.is_empty() {
        return None;
    }
    let mut out = String::from("Why it failed:\n");
    for t in &told {
        out += &format!("- {}\n", t.text());
    }
    Some(out)
}

/// A handmade failure: the tape with every press of `bit` moved `by` frames
/// (later is positive). A copy; nothing on disk is touched.
pub fn shifted(tape: &Tape, seat: usize, bit: u16, by: i32) -> Tape {
    let mut out = tape.clone();
    let n = out.frames.len();
    let mut downs = Vec::new();
    let mut k = 0;
    while k < n {
        if out.frames[k][seat].bits & bit != 0 {
            let a = k;
            while k < n && out.frames[k][seat].bits & bit != 0 {
                k += 1;
            }
            downs.push((a, k));
        } else {
            k += 1;
        }
    }
    for (a, b) in &downs {
        for f in &mut out.frames[*a..*b] {
            f[seat].bits &= !bit;
        }
    }
    for (a, b) in downs {
        for i in a..b {
            let to = i as i64 + by as i64;
            if to >= 0 && (to as usize) < n {
                out.frames[to as usize][seat].bits |= bit;
            }
        }
    }
    out
}

/// A button by the word the command line uses.
pub fn button_named(word: &str) -> Option<u16> {
    Some(match word {
        "jump" => Input::SPACE,
        "left" => Input::LEFT,
        "right" => Input::RIGHT,
        "middle" => Input::MIDDLE,
        "mechanic" => Input::MECHANIC,
        "dodge" => Input::SHIFT,
        _ => return None,
    })
}

/// The tape with a told failure's fix put on it (a copy), for a check that
/// the fix does what the sentence says. The attempt it was found for starts
/// where the tape does, or after the earlier falls; pass that start frame.
pub fn with_fix(tape: &Tape, seat: usize, fix: &Fix) -> Option<Tape> {
    let change = fix.change?;
    let mut out = tape.clone();
    edit(&mut out.frames, seat, change);
    Some(out)
}

/// Where the run first failed, as a frame: for a check against the fix.
pub fn first_fall(tape: &Tape, seat: usize) -> Result<Option<usize>, String> {
    Ok(play(tape, seat)?.falls.first().map(|f| f.at))
}

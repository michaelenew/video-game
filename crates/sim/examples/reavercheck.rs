//! **The Shadow Reaver's setups and cash-ins, measured against what was
//! promised.**
//!
//!     cargo run --release -p sim --example reavercheck
//!
//! Every line is one row of the promise card in
//! `docs/design/exploration/0040_reaver_setups_and_cash_ins.md` (R2-R5, R7,
//! R8, R10, R13), played in the simulation **through `Input`**, the way a
//! player plays it -- the second press early, a button held, a press on the
//! last frame of a window -- and measured. Bodies are placed before the first
//! frame and never after; no field is set to stage a situation. A "fork" is a
//! clone of a world taken mid-play, and what the fork does next is again
//! only `Input`: that is replaying one deterministic moment with a different
//! press, the way the rollback does.
//!
//! The lines with a bot in them (R1, R9, R11, R12, R15) are
//! `crates/hunt/tests/reaver_battery.rs`; R14 is beside the synctest; R6 and
//! R16 are pictures (`docs/design/gallery/reaver/battery/`).
//!
//! It prints what it measured beside what was promised, and `MISSED` where
//! the two disagree, and exits non-zero if any did. It exists because the
//! build of 12b9c2a was handed over on tests written from staged states
//! (`docs/design/delivery.md` D7).

use sim::class::{ALL_CLASSES, Class, Mechanic};
use sim::moves::reaver::{self as r, keys};
use sim::shadow;
use sim::state::Action;
use sim::tuning as t;
use sim::{Fx, Input, V3, World};

const LOOK_RIGHT: u16 = 0;
const LOOK_LEFT: u16 = 1 << 15;

fn f(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}
fn m(v: f32) -> Fx {
    Fx::ratio((v * 1000.0) as i32, 1000)
}
fn at(x: f32, z: f32) -> V3 {
    V3::new(m(x), Fx::ZERO, m(z))
}

/// Her at (-6, 8) facing +x, and `victim` `apart` metres in front, facing her.
fn rig(victim: Class, apart: f32) -> World {
    let mut w = World::with_classes([Class::ShadowReaver, victim]);
    w.players[0].pos = at(-6.0, 8.0);
    w.players[1].pos = at(-6.0 + apart, 8.0);
    w.players[1].facing = V3::new(Fx::ONE.neg(), Fx::ZERO, Fx::ZERO);
    for _ in 0..30 {
        step(&mut w, 0, 0, Input::default());
    }
    w
}

/// One frame: her buttons and the pitch of her look (yaw along +x), and the
/// victim's whole input.
fn step(w: &mut World, bits: u16, pitch: i16, victim: Input) {
    w.advance([Input::looking_at(bits, LOOK_RIGHT, pitch), victim]);
}
fn idle(w: &mut World, frames: u32) {
    for _ in 0..frames {
        step(w, 0, 0, Input::default());
    }
}

/// The pitch that puts her crosshair on the victim's feet: the mouse a player
/// would hold. Through `aim::look_onto`, which is the camera's own answer.
fn onto_feet(w: &World) -> i16 {
    let me = &w.players[0];
    sim::aim::look_onto(me.pos, LOOK_RIGHT, me.aloft, me.clear, w.players[1].pos)
}

fn free(w: &World) -> bool {
    matches!(w.players[0].action, Action::Free)
}

/// Play the tally up to `n` marks the way it is played: send the shadow to
/// him with right click, then throw the Shuriken (middle click) over and over
/// -- it and the shadow's copy of it both land -- and stop pressing on the
/// frame the pip appears. Returns the frames it took, or `None` if it never
/// got there.
fn play_marks_to_at(w: &mut World, n: u8, pace: u32, side: f32) -> Option<u32> {
    for fr in 0..900u32 {
        if w.players[1].marks >= n {
            return Some(fr);
        }
        let pitch = onto_feet(w);
        if fr < 2 && side != 0.0 {
            // The shadow is sent to one side of him: the crosshair on the
            // floor a few metres off, which is where a player who does not
            // want the way home to cut him would put it.
            let me = w.players[0];
            let target = V3::new(
                w.players[1].pos.x,
                w.players[1].pos.y,
                w.players[1].pos.z.add(m(side)),
            );
            let to = target.sub(me.pos);
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            let p = sim::aim::look_onto(me.pos, yaw, me.aloft, me.clear, target);
            w.advance([Input::looking_at(keys::SHADOW, yaw, p), Input::default()]);
            continue;
        }
        let bits = if fr < 2 {
            keys::SHADOW
        } else if fr > 20 && fr % pace < 2 {
            Input::MIDDLE
        } else {
            0
        };
        step(w, bits, pitch, Input::default());
    }
    None
}

/// A world with exactly `n` marks played onto the victim and her free again.
/// A Shuriken and the shadow's copy of it land a few frames apart, so the
/// count can run one past where the pressing stopped; the pace of the throws
/// is varied, as a player's is, until one stops where it was meant to.
fn tally(victim: Class, apart: f32, n: u8) -> Option<World> {
    tally_side(victim, apart, n, 0.0)
}

/// [`tally`], the shadow sent `side` metres to one side of him.
fn tally_side(victim: Class, apart: f32, n: u8, side: f32) -> Option<World> {
    for pace in [12u32, 13, 14, 15, 16, 18, 20, 24, 30] {
        let mut w = rig(victim, apart);
        if play_marks_to_at(&mut w, n, pace, side).is_none() {
            continue;
        }
        for _ in 0..120 {
            if free(&w) {
                break;
            }
            step(&mut w, 0, 0, Input::default());
        }
        if w.players[1].marks == n && free(&w) {
            return Some(w);
        }
    }
    None
}

/// A short tally the shadow's own way home will not top up: it is sent to one
/// side of him, so what comes back across the floor passes him by.
fn tally_quiet(n: u8) -> Option<World> {
    tally_quiet_on(Class::Bulwark, n)
}

fn tally_quiet_on(victim: Class, n: u8) -> Option<World> {
    [3.0f32, 4.0, 2.0, 0.0]
        .into_iter()
        .find_map(|side| tally_side(victim, 3.0, n, side))
}

struct Card {
    missed: usize,
}

impl Card {
    fn line(&mut self, id: &str, promise: &str, measured: String, kept: bool) {
        if !kept {
            self.missed += 1;
        }
        println!(
            "{:<7} {:<4} {:<60} {}",
            if kept { "kept" } else { "MISSED" },
            id,
            promise,
            measured
        );
    }
}

/// What a trace of one victim's marks says, frame by frame.
#[derive(Default)]
struct Trace {
    /// Frames at five, all counted.
    at_five: u32,
    /// Frames from the newest mark (the clock's last restart) to the end of five.
    since_newest: u32,
    /// Did it ever show 1-4 pips after being 5, before 0?
    slipped_through: bool,
    /// Frame the five went, and what it went to.
    went_to: Option<u8>,
    /// Frames the clock was found restarted while five stood.
    restarts: u32,
    /// Fade intervals seen (frames between one pip going and the next going).
    gaps: Vec<u32>,
}

/// Watch her victim's marks from now until they are gone, playing nothing.
fn watch(w: &mut World) -> Trace {
    let mut tr = Trace::default();
    let mut last = w.players[1].marks;
    let mut clock = w.players[1].mark_clock;
    let mut since_change = shadow::clock_for(last) as u32 - clock as u32;
    let mut was_five = last >= t::mark_cap();
    if was_five {
        tr.at_five = 1;
        tr.since_newest = 1;
    }
    for _ in 0..1500 {
        step(w, 0, 0, Input::default());
        let now = w.players[1].marks;
        let c = w.players[1].mark_clock;
        if now >= t::mark_cap() {
            tr.at_five += 1;
            if c > clock || !was_five {
                tr.restarts += 1;
                tr.since_newest = 0;
            }
            tr.since_newest += 1;
        } else if was_five && now > 0 {
            tr.slipped_through = true;
        }
        if now < last {
            if was_five && tr.went_to.is_none() {
                tr.went_to = Some(now);
            }
            if !was_five {
                tr.gaps.push(since_change);
            }
            since_change = 0;
        } else if now > last || c > clock {
            since_change = 0;
        }
        since_change += 1;
        was_five = now >= t::mark_cap();
        last = now;
        clock = c;
        if now == 0 {
            break;
        }
    }
    tr
}

// ---------------------------------------------------------------------------
// R3: the cash-in, pressed on every frame of a hold
// ---------------------------------------------------------------------------

/// What one press of a finisher did to a body that carried `n` marks at the
/// press.
struct Cash {
    /// Marks on him as she pressed.
    n: u8,
    /// The clock on them as she pressed.
    clock: u16,
    /// Did a blade of hers land and spend them for a burst of what they are
    /// worth?
    cashed: bool,
    landed: bool,
}

/// Play one fork: a press of `button` on this frame (two frames held, as a
/// click is) and what came of it.
fn press_and_see(mut w: World, button: u16, pitch: i16, base: i32) -> Cash {
    let n = w.players[1].marks;
    let clock = w.players[1].mark_clock;
    let mut c = Cash {
        n,
        clock,
        cashed: false,
        landed: false,
    };
    for k in 0..70 {
        let (before_hp, before_marks) = (w.players[1].health, w.players[1].marks);
        let bits = if k < 2 { button } else { 0 };
        let aloft = if button & Input::SPACE != 0 { 0 } else { pitch };
        step(&mut w, bits, aloft, Input::default());
        let lost = before_hp - w.players[1].health;
        if lost > 0 && !matches!(w.players[0].action, Action::Free) {
            c.landed = true;
        }
        // What the marks she saw at the press are worth, not what is left of
        // them by the time the blade arrives.
        let worth = Fx::from_int(base).mul(shadow::cash_multiple(c.n)).to_int();
        if before_marks > 0 && w.players[1].marks == 0 && lost >= worth * 9 / 10 {
            c.cashed = true;
            break;
        }
    }
    c
}

/// A Plunge pressed at the apex of a full jump, the jump started so that the
/// press falls on the frame `at` frames from now. Aimed with `onto`.
fn plunge_fork(mut w: World, at: u32) -> Cash {
    const RISE: u32 = 40;
    let n_start = w.players[1].marks;
    // Wait on the floor until it is time to leave it, then hold the jump.
    for _ in 0..at.saturating_sub(RISE) {
        step(&mut w, 0, 0, Input::default());
    }
    let mut c = Cash {
        n: n_start,
        clock: w.players[1].mark_clock,
        cashed: false,
        landed: false,
    };
    for _ in 0..RISE.min(at) {
        step(&mut w, Input::SPACE, 0, Input::default());
    }
    // The press itself.
    c.n = w.players[1].marks;
    c.clock = w.players[1].mark_clock;
    let base = sim::moves::get(Class::ShadowReaver, r::PLUNGE).damage;
    for k in 0..90 {
        let (before_hp, before_marks) = (w.players[1].health, w.players[1].marks);
        let me = w.players[0];
        let pitch = sim::aim::look_onto(me.pos, LOOK_RIGHT, me.aloft, me.clear, w.players[1].pos);
        let bits = if k < 2 { keys::FINISHER } else { 0 };
        step(&mut w, bits, pitch, Input::default());
        let lost = before_hp - w.players[1].health;
        if lost > 0 {
            c.landed = true;
        }
        let worth = Fx::from_int(base).mul(shadow::cash_multiple(c.n)).to_int();
        if before_marks > 0 && w.players[1].marks == 0 && lost >= worth * 9 / 10 {
            c.cashed = true;
            break;
        }
    }
    c
}

// ---------------------------------------------------------------------------
// R7 and R8: the Plunge
// ---------------------------------------------------------------------------

/// A Plunge from a full jump at somebody, whose own input on each frame is
/// `victim(frame_of_the_fall)`. `aim` is her yaw. Returns what happened to him.
struct Dive {
    /// Frame (from her press) of the first frame he lost health to the dive.
    lands: Option<u32>,
    /// What he was doing on the frame before it landed.
    was: Action,
    /// The longest stagger he was left in.
    stagger: u16,
    /// Did a blow of his reach its active frames at or after the landing?
    swung_after: bool,
    /// Did the victim start something that was winding up at the moment of the dive
    /// landing (a startup or a channel)?
    wound_up: bool,
}

fn dive(w: &mut World, yaw: u16, victim_yaw: u16, press: impl Fn(u32) -> u16, until: u32) -> Dive {
    let mut d = Dive {
        lands: None,
        was: Action::Free,
        stagger: 0,
        swung_after: false,
        wound_up: false,
    };
    // Up, holding the jump: the full one.
    for _ in 0..40 {
        w.advance([
            Input::looking_at(Input::SPACE, yaw, 0),
            Input::looking_at(0, victim_yaw, 0),
        ]);
    }
    for k in 0..until {
        let me = w.players[0];
        let pitch = sim::aim::look_onto(me.pos, yaw, me.aloft, me.clear, w.players[1].pos);
        let bits = if k < 2 { keys::FINISHER } else { 0 };
        let was = w.players[1].action;
        let hp = w.players[1].health;
        let mine = Input::looking_at(bits, yaw, pitch);
        let his = Input::looking_at(press(k), victim_yaw, 0);
        w.advance([mine, his]);
        let dive_blow =
            matches!(w.players[0].action, Action::Active { kind, .. } if kind == r::PLUNGE);
        if d.lands.is_none() && w.players[1].health < hp && dive_blow {
            d.lands = Some(k);
            d.was = was;
            d.wound_up = matches!(was, Action::Startup { .. } | Action::Channel { .. });
        }
        if d.lands.is_some() {
            if let Action::Stagger { .. } = w.players[1].action {
                d.stagger = d.stagger.max(w.players[1].stun_total);
            }
            if d.wound_up && matches!(w.players[1].action, Action::Active { .. }) {
                d.swung_after = true;
            }
        }
    }
    d
}

fn main() {
    let mut card = Card { missed: 0 };
    println!("The Shadow Reaver's setups and cash-ins, against what was promised\n");

    // -- R2, R5: five holds, and goes all at once -------------------------------
    {
        let mut w = tally(Class::Bulwark, 3.0, t::mark_cap()).expect("five marks never played");
        let hold = t::mark_full_hold() as u32;
        let tr = watch(&mut w);
        card.line(
            "R2",
            &format!("five pips stand at least {hold} frames"),
            format!("{} frames at five", tr.at_five),
            tr.at_five >= hold,
        );
        card.line(
            "R2",
            "all five gone on one frame, never four in between",
            format!(
                "went to {:?}, in between: {}",
                tr.went_to, tr.slipped_through
            ),
            tr.went_to == Some(0) && !tr.slipped_through,
        );
        card.line(
            "R5",
            &format!("the hold runs {hold} from the newest mark"),
            format!(
                "{} frames from the newest mark ({} restarts)",
                tr.since_newest, tr.restarts
            ),
            (tr.since_newest as i32 - hold as i32).abs() <= 1,
        );
    }
    {
        // A mark on a full tally, played: five, a wait, the shadow sent again,
        // one more blade.
        let mut w = tally(Class::Bulwark, 3.0, t::mark_cap()).expect("five marks never played");
        idle(&mut w, 60);
        let before = w.players[1].mark_clock;
        // The shadow is sent again (it had been home, or on its way) and one blade thrown.
        let mut sent = 0u32;
        for fr in 0..300u32 {
            let pitch = onto_feet(&w);
            let bits = if fr < 2 {
                keys::SHADOW
            } else if fr > 20 && fr % 14 < 2 {
                Input::MIDDLE
            } else {
                0
            };
            let c = w.players[1].mark_clock;
            step(&mut w, bits, pitch, Input::default());
            if w.players[1].marks >= t::mark_cap() && w.players[1].mark_clock > c + 40 {
                sent = fr;
                break;
            }
        }
        let after = w.players[1].mark_clock;
        card.line(
            "R5",
            "a mark landing on five puts the clock back to the full hold",
            format!(
                "clock {before} before, {after} after a mark (frame {sent}); hold {}",
                t::mark_full_hold()
            ),
            sent != 0 && after as i32 >= t::mark_full_hold() as i32 - 2,
        );
    }

    // -- R4: fewer than five fade one at a time -----------------------------------
    for n in 1..t::mark_cap() {
        let mut w = tally_quiet(n).expect("marks never played");
        let at_stop = w.players[1].marks;
        let tr = watch(&mut w);
        let fade = t::mark_fade() as u32;
        // The first gap is measured from a stop that is not itself a mark, so
        // only the later ones are the fade; one is enough to be sure.
        let steady: Vec<u32> = tr.gaps.iter().skip(1).copied().collect();
        let ok = !steady.is_empty()
            && steady.iter().all(|g| (*g as i32 - fade as i32).abs() <= 1)
            && tr.gaps.first().is_some_and(|g| *g <= fade + 1);
        card.line(
            "R4",
            &format!("{n} marks (at the stop {at_stop}): one goes every {fade} frames"),
            format!("gaps {:?}", tr.gaps),
            ok || at_stop == 1 && tr.gaps.len() == 1 && tr.gaps[0] <= fade + 1,
        );
    }

    // -- R3: pressed on every frame of the hold ----------------------------------
    {
        let reave = sim::moves::get(Class::ShadowReaver, r::REAVE).damage;
        let base = tally(Class::Bulwark, 3.0, t::mark_cap()).expect("five marks never played");
        let mut w = base.clone();
        let mut presses = 0u32;
        let mut lost: Vec<String> = Vec::new();
        let mut last_clock = u16::MAX;
        let mut at_one = 0u32;
        for fr in 0..400u32 {
            if w.players[1].marks == 0 {
                break;
            }
            if free(&w) && w.players[1].marks >= t::mark_cap() {
                let c = press_and_see(w.clone(), keys::FINISHER, 0, reave);
                presses += 1;
                if c.clock <= 2 {
                    at_one += 1;
                }
                if !c.cashed {
                    lost.push(format!("f{fr} clock {} landed {}", c.clock, c.landed));
                }
                last_clock = last_clock.min(c.clock);
            }
            step(&mut w, 0, 0, Input::default());
        }
        card.line(
            "R3",
            "a Reave pressed on any frame of a full hold cashes all five",
            format!(
                "{presses} presses, {at_one} in the last 2 frames, lowest clock {last_clock}; slipped: {}",
                if lost.is_empty() {
                    "none".to_string()
                } else {
                    format!("{} ({})", lost.len(), lost[..lost.len().min(3)].join("; "))
                }
            ),
            presses > 0 && lost.is_empty() && last_clock <= 1,
        );
    }
    {
        // The Plunge: pressed at the apex of a full jump, started so the press
        // lands on each frame of the hold in turn.
        let base = tally(Class::Bulwark, 3.0, t::mark_cap()).expect("five marks never played");
        let (mut tried, mut slipped, mut lowest) = (0u32, 0u32, u16::MAX);
        let mut first_bad = None;
        for at_frame in 40..250u32 {
            let c = plunge_fork(base.clone(), at_frame);
            if c.n < t::mark_cap() {
                continue;
            }
            tried += 1;
            lowest = lowest.min(c.clock);
            if !c.cashed {
                slipped += 1;
                first_bad.get_or_insert((at_frame, c.clock, c.landed));
            }
        }
        card.line(
            "R3",
            "a Plunge pressed on any frame of a full hold cashes all five",
            format!(
                "{tried} presses at five, lowest clock {lowest}, slipped {slipped} {:?}",
                first_bad
            ),
            tried > 0 && slipped == 0 && lowest <= 1,
        );
    }
    for n in 1..t::mark_cap() {
        // A short tally pressed on the frame before it fades.
        let reave = sim::moves::get(Class::ShadowReaver, r::REAVE).damage;
        let Some(base) = tally_quiet(n) else {
            continue;
        };
        let mut w = base;
        let (mut tried, mut slipped) = (0u32, 0u32);
        for _ in 0..400 {
            if w.players[1].marks == 0 {
                break;
            }
            let c = w.players[1].mark_clock;
            if free(&w) && w.players[1].marks == n && c <= 2 {
                let c = press_and_see(w.clone(), keys::FINISHER, 0, reave);
                tried += 1;
                if !c.cashed {
                    slipped += 1;
                }
            }
            step(&mut w, 0, 0, Input::default());
        }
        card.line(
            "R3",
            &format!("{n} marks, Reave pressed the frame before a fade"),
            format!("{tried} presses, {slipped} slipped"),
            tried > 0 && slipped == 0,
        );
    }

    // -- R7: a full Plunge into an incoming attack --------------------------------
    {
        let mut worst: Vec<String> = Vec::new();
        let (mut cases, mut caught, mut short, mut swung) = (0u32, 0u32, 0u32, 0u32);
        for victim in ALL_CLASSES {
            for click in [Input::LEFT, Input::MIDDLE, Input::RIGHT] {
                for offset in 0..22u32 {
                    let mut w = rig(victim, 2.0);
                    let d = dive(
                        &mut w,
                        LOOK_RIGHT,
                        LOOK_LEFT,
                        |k| {
                            if (offset..offset + 2).contains(&k) {
                                click
                            } else {
                                0
                            }
                        },
                        70,
                    );
                    if d.lands.is_none() {
                        continue;
                    }
                    cases += 1;
                    if !d.wound_up {
                        continue;
                    }
                    caught += 1;
                    let bad_stagger = d.stagger < t::plunge_stagger() + t::plunge_catch();
                    if bad_stagger {
                        short += 1;
                    }
                    if d.swung_after {
                        swung += 1;
                    }
                    if (bad_stagger || d.swung_after) && worst.len() < 4 {
                        worst.push(format!(
                            "{victim:?} {} press+{offset}: stagger {} swung {}",
                            match click {
                                Input::LEFT => "left",
                                Input::MIDDLE => "middle",
                                _ => "right",
                            },
                            d.stagger,
                            d.swung_after
                        ));
                    }
                }
            }
        }
        card.line(
            "R7",
            "a Plunge landing on an attack still winding up staggers >= 44",
            format!(
                "{cases} dives landed, {caught} caught a wind-up, {short} staggered short {worst:?}"
            ),
            caught > 0 && short == 0,
        );
        card.line(
            "R7",
            "and his attack never reaches its active frames",
            format!("{swung} of {caught} got out anyway"),
            caught > 0 && swung == 0,
        );
    }

    // -- R8: any Plunge that lands staggers ---------------------------------------
    {
        let floor = t::plunge_stagger();
        let mut run_case = |name: &str, make: &dyn Fn(f32) -> (World, u16, u16)| {
            // A few places to stand: the dive lands her a little short of
            // where she aimed, and what is wanted is how it staggers wherever
            // it does land.
            let (mut landed, mut worst, mut tried) = (0u32, u16::MAX, 0u32);
            for apart in [0.5f32, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5] {
                let (mut w, yaw, vyaw) = make(apart);
                let d = dive(&mut w, yaw, vyaw, |_| 0, 70);
                tried += 1;
                if d.lands.is_some() {
                    landed += 1;
                    worst = worst.min(d.stagger);
                }
            }
            card.line(
                "R8",
                &format!("a Plunge on {name} staggers at least {floor}"),
                format!("landed {landed} of {tried}, shortest stagger {worst}"),
                landed > 0 && worst >= floor,
            );
        };
        run_case("flat ground", &|a| {
            (rig(Class::Champion, a), LOOK_RIGHT, LOOK_LEFT)
        });
        run_case("a slope", &on_the_bank);
        run_case("a victim a step below her ledge", &at_the_ledge);
    }

    // -- R10: the Sentence repeats part of what was dealt --------------------------
    {
        let mut w = rig(Class::Bulwark, 1.2);
        let mut landed_at = None;
        for fr in 0..60u32 {
            let bits = if fr < 2 { keys::SENTENCE } else { 0 };
            step(&mut w, bits, 0, Input::default());
            if w.players[1].sentence > 0 {
                landed_at = Some(fr);
                break;
            }
        }
        let mut lost = 0i32;
        let mut echo = 0i32;
        let mut marks_before = 0u8;
        let mut marks_after = 0u8;
        let mut pop = 0u8;
        let mut frames = 0u32;
        if landed_at.is_some() {
            let mut prev = w.players[1].health;
            while w.players[1].sentence > 0 && frames < 600 {
                // She plays: walks up to him and Reaves whenever she is free
                // and close, until the last half second, which is left quiet
                // so the echo stands alone.
                let quiet = w.players[1].sentence < 30;
                let near = f(w.players[1].pos.x.sub(w.players[0].pos.x)).abs() < 1.6;
                let bits = if quiet || !free(&w) {
                    0
                } else if near {
                    keys::FINISHER
                } else {
                    Input::W
                };
                marks_before = w.players[1].marks;
                step(&mut w, bits, 0, Input::default());
                frames += 1;
                let drop = prev - w.players[1].health;
                if w.players[1].sentence == 0 {
                    echo = drop;
                    marks_after = w.players[1].marks;
                    pop = w.players[1].sentence_pop;
                } else if drop > 0 {
                    lost += drop;
                }
                prev = w.players[1].health;
            }
        }
        let share = if lost > 0 { echo * 1000 / lost } else { 0 };
        card.line(
            "R10",
            "the Sentence lands from a close press",
            format!("landed at frame {landed_at:?}"),
            landed_at.is_some(),
        );
        card.line(
            "R10",
            "its echo is 40% (+-1 point) of what he lost under it",
            format!("lost {lost}, echo {echo} = {:.1}%", share as f32 / 10.0),
            lost > 0 && (share - t::sentence_echo() * 10).abs() <= 10,
        );
        card.line(
            "R10",
            "and lays two marks",
            format!("{marks_before} -> {marks_after}"),
            marks_after >= (marks_before + t::sentence_marks()).min(t::mark_cap()),
        );
        card.line(
            "R10",
            "and the snapshot carries the echo for the picture",
            format!("sentence_pop {pop}"),
            pop > 0,
        );
    }

    // -- R13: Gallows carries -------------------------------------------------------
    {
        let (n, kept, hit, base, then, after) = gallows_case();
        let multiple = shadow::cash_multiple(n);
        let pays = Fx::ONE
            .add(multiple.sub(Fx::ONE).mul(t::gallows_pays()))
            .mul(Fx::from_int(base))
            .to_int();
        card.line(
            "R13",
            "a Gallows lands on a jumper carrying marks",
            format!("{n} marks at the press, hit {hit}"),
            hit > 0 && n > 0,
        );
        card.line(
            "R13",
            &format!(
                "it pays {}% of the cash-in",
                (f(t::gallows_pays()) * 100.0).round()
            ),
            format!("{hit} against {pays} promised"),
            hit > 0 && (hit - pays).abs() <= pays / 20 + 2,
        );
        let want = (n as i32 * t::gallows_keeps() / 100) as u8;
        card.line(
            "R13",
            "and leaves half the tally",
            format!("{kept} left of {n}, wanted {want}"),
            hit > 0 && kept == want && want > 0,
        );
        let reave = sim::moves::get(Class::ShadowReaver, r::REAVE).damage;
        let worth = Fx::from_int(reave)
            .mul(shadow::cash_multiple(kept))
            .to_int();
        card.line(
            "R13",
            "a Reave within one fade cashes what was left",
            format!(
                "{then} against {worth} promised for {kept} marks, {after} frames after the cut"
            ),
            kept > 0 && then >= worth * 9 / 10,
        );
    }

    println!();
    if card.missed > 0 {
        println!("{} line(s) MISSED", card.missed);
        std::process::exit(1);
    }
    println!("every line kept");
}

/// The fights of the valley are not fights (it is peaceful), so the slope and
/// the ledge are found on a King of the Hill map, where there are both: the
/// Quarry, whose middle is a dais a step (0.45 m) high and whose floor rises
/// and falls in ramps. Found through `arena::Terrain`, never by walking its
/// tables.
fn quarry() -> World {
    World::versus_in(
        [Class::ShadowReaver, Class::Champion],
        sim::versus::STAGES[4].arena,
    )
}

/// Both bodies on the floor under `at`, her yaw, and settled.
fn stood(mut w: World, her: (Fx, Fx), him: (Fx, Fx)) -> World {
    {
        let g = w.terrain();
        let put = |x: Fx, z: Fx| V3::new(x, g.floor_below(V3::new(x, Fx::from_int(1000), z)), z);
        w.players[0].pos = put(her.0, her.1);
        w.players[1].pos = put(him.0, him.1);
    }
    for p in w.players.iter_mut() {
        p.vel = V3::ZERO;
        p.grounded = true;
    }
    if let Mechanic::Shadow(_) = w.players[0].mechanic {
        w.players[0].mechanic = Mechanic::Shadow(sim::class::Shadow::attending(
            w.players[0].pos,
            w.players[0].facing,
        ));
    }
    for _ in 0..30 {
        w.advance([Input::default(), Input::default()]);
    }
    w
}

/// On a slope: a stretch of the Quarry's ramp falling away from her, and him
/// `apart` down it.
fn on_the_bank(apart: f32) -> (World, u16, u16) {
    let w = quarry();
    let g = w.terrain();
    let mut best = None;
    for xi in -70..70 {
        for zi in -45..45 {
            let (x, z) = (Fx::from_int(xi), Fx::from_int(zi));
            for dir in [1i32, -1] {
                let h =
                    |d: i32| g.relief_at(sim::atlas::lower_land(x.add(Fx::from_int(d * dir)), z));
                let drop = h(0).sub(h(4));
                let smooth = (1..5).all(|k| {
                    let d = h(k - 1).sub(h(k));
                    d.raw() > Fx::ratio(1, 20).raw() && d.raw() < Fx::ratio(9, 20).raw()
                });
                let clear = (0..5).all(|k| {
                    let (px, pz) = (x.add(Fx::from_int(k * dir)), z);
                    g.floor_below(V3::new(px, Fx::from_int(1000), pz))
                        == g.relief_at(sim::atlas::lower_land(px, pz))
                });
                if smooth
                    && clear
                    && best.is_none_or(|(_, _, _, d): (Fx, Fx, i32, Fx)| drop.raw() > d.raw())
                {
                    best = Some((x, z, dir, drop));
                }
            }
        }
    }
    let (x, z, dir, _) = best.expect("the Quarry has no clear slope");
    let (yaw, back) = if dir > 0 {
        (LOOK_RIGHT, LOOK_LEFT)
    } else {
        (LOOK_LEFT, LOOK_RIGHT)
    };
    (
        stood(w, (x, z), (x.add(m(apart * dir as f32)), z)),
        yaw,
        back,
    )
}

/// At a ledge: her on the Quarry's dais, a step (0.45 m) above the floor, a
/// body in from its east edge, and him on the floor `apart` metres from her.
fn at_the_ledge(apart: f32) -> (World, u16, u16) {
    let w = quarry();
    let edge = Fx::from_int(5);
    let hx = edge.sub(Fx::ratio(1, 2));
    (
        stood(w, (hx, Fx::ZERO), (hx.add(m(apart)), Fx::ZERO)),
        LOOK_RIGHT,
        LOOK_LEFT,
    )
}

/// A Gallows pressed at somebody who jumped, tried at every moment a player
/// could press it, and the first that landed: the marks she carried into it,
/// the marks left, the damage of the blow, what a Reave then did, and how many
/// frames after the Gallows it was pressed.
fn gallows_case() -> (u8, u8, i32, i32, i32, u32) {
    let base = sim::moves::get(Class::ShadowReaver, r::GALLOWS).damage;
    let mut fallback = (0u8, 0u8, 0i32, base, 0i32, 0u32);
    for when in 0..40u32 {
        let Some(mut w) = tally_quiet_on(Class::Champion, 4) else {
            continue;
        };
        let n = w.players[1].marks;
        // He jumps, and she presses Gallows `when` frames later, aimed at him.
        let (mut hit, mut left) = (0, 0u8);
        let mut pressed_at = None;
        for k in 0..120u32 {
            let his = Input::looking_at(if k < 30 { Input::SPACE } else { 0 }, LOOK_LEFT, 0);
            let me = w.players[0];
            let mid = sim::aim::standing_middle(w.players[1].pos, t::body_height());
            let pitch = sim::aim::look_onto(me.pos, LOOK_RIGHT, me.aloft, me.clear, mid);
            let bits = match pressed_at {
                None if k >= when && free(&w) => {
                    pressed_at = Some(k);
                    Input::SPACE | keys::FINISHER
                }
                Some(p) if k < p + 2 => Input::SPACE | keys::FINISHER,
                _ => 0,
            };
            let (hp, marks) = (w.players[1].health, w.players[1].marks);
            w.advance([Input::looking_at(bits, LOOK_RIGHT, pitch), his]);
            let lost = hp - w.players[1].health;
            if lost >= base && marks > 0 && w.players[1].marks < marks {
                hit = lost;
                left = w.players[1].marks;
                break;
            }
        }
        if hit == 0 {
            continue;
        }
        // Then a Reave: she walks to him and presses it, within one fade.
        let (mut then, mut at_frame) = (0, 0u32);
        let mut pressed = None;
        for k in 0..t::mark_fade() as u32 {
            let near = f(w.players[1].pos.x.sub(w.players[0].pos.x)).abs() < 2.2
                && f(w.players[1].pos.y.sub(w.players[0].pos.y)).abs() < 1.5;
            let bits = match pressed {
                None if free(&w) && w.players[0].grounded => {
                    if near {
                        pressed = Some(k);
                        keys::FINISHER
                    } else {
                        Input::W
                    }
                }
                Some(p) if k < p + 2 => keys::FINISHER,
                _ => 0,
            };
            let hp = w.players[1].health;
            let before = w.players[1].marks;
            w.advance([Input::looking_at(bits, LOOK_RIGHT, 0), Input::default()]);
            let lost = hp - w.players[1].health;
            if before > 0 && w.players[1].marks == 0 && lost > 0 {
                then = lost;
                at_frame = k;
                break;
            }
        }
        let cand = (n, left, hit, base, then, at_frame);
        if then > 0 {
            return cand;
        }
        if fallback.2 == 0 {
            fallback = cand;
        }
    }
    fallback
}

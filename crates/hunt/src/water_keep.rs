//! **Can a swimmer keep the Brackenmaw at a distance?** (`waterfight --keep`,
//! `docs/world/water-bodies/keeping-it-off.md`.)
//!
//!     cargo run --release -p hunt --bin waterfight -- --keep --seeds 10
//!
//! It starts 23 m off, hunting, over the deep of the Underfall's lake. A row is
//! one mover, one pace for it afloat and one of three hands: `flee` swims
//! straight away and dodges; `keep` faces it, backs away through deep water,
//! throws whenever it can and dodges when it is near; `stand` is the hand the
//! other tables here use, which closes to its reach and fights. The pace is
//! set here and nowhere else: nothing shipped is changed.

use super::{MawBot, f, flat, on_ground, reach, water_presses};
use hunt::{steer, turns_to_aim};
use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::fixed::Fx;
use sim::math::atan2_turns;
use sim::oven;
use sim::species::SpeciesId;
use sim::state::Phase;
use sim::{Class, Input, V3, World};

#[derive(Clone, Copy, PartialEq)]
enum Hand {
    Flee,
    Keep,
    Stand,
}

const HANDS: [(Hand, &str); 3] = [
    (Hand::Flee, "flee"),
    (Hand::Keep, "keep"),
    (Hand::Stand, "stand"),
];

/// Its pace afloat, in hundredths of its pace on foot. The first is what
/// ships; the last is as fast, in metres a second, as a fighter swims.
const PACES: [i32; 4] = [75, 65, 55, 43];
/// How far off it starts, metres, and the closest that is still "at range":
/// past the reach of its rake, its snap and most of its pounce.
const OFF: i32 = 23;
const AT_RANGE: f32 = 8.0;
const CLOSED: f32 = 4.0;
/// Further than any move of its reaches, the pounce included.
const NOBODY: f32 = 16.0;
/// Three minutes.
/// The knob of the urge.
const HURT: &str = "Aggression when wounded";
const LONGEST: u32 = 10_800;

fn set(label: &str, raw: i32) {
    let knob = oven::species_knobs(SpeciesId::BRACKENMAW.get())
        .into_iter()
        .find(|k| k.label().starts_with(label))
        .expect("a knob of its own");
    knob.set_raw(raw);
}

#[derive(Default, Clone, Copy)]
struct Sum {
    fights: u32,
    won: u32,
    lost: u32,
    dealt: f64,
    taken: f64,
    frames: u64,
    ranged: u64,
    /// Seconds until it was first within [`CLOSED`], and in how many it was.
    closed: f64,
    did_close: u32,
    /// Moves it began, and those begun with her past [`NOBODY`].
    begun: u32,
    at_nobody: u32,
}

/// The nearest part of it, and how far its edge is.
fn nearest(w: &World, me: V3) -> Option<(V3, f32)> {
    let m = w.monsters[0]?;
    (0..m.sp().parts.len())
        .map(|i| {
            let sh = m.sp().shape(i);
            let half = f(sh.max.x.sub(sh.min.x).min(sh.max.z.sub(sh.min.z))) / 2.0;
            let c = m.world_of(i, V3::ZERO);
            (c, flat(c, me) - half)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Away from it, turned as little as keeps her over deep water.
fn away(w: &World, me: V3, from: V3) -> V3 {
    let back = V3::new(me.x.sub(from.x), Fx::ZERO, me.z.sub(from.z)).normalized();
    let turns = atan2_turns(back.z, back.x);
    let ground = w.terrain();
    for step in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5] {
        let d = V3::from_turns(turns.add(Fx::ratio(step, 16)));
        let deep = [3, 7, 11].iter().all(|m| {
            let p = me.add(d.scale(Fx::from_int(*m)));
            ground
                .water_depth_at(p.x, p.z)
                .is_some_and(|h| h.raw() > sim::tuning::water_swim_from().raw())
        });
        if deep {
            return d;
        }
    }
    back
}

fn fight(class: Class, hand: Hand, at: (i32, i32), seed: u32) -> Sum {
    let mut w = World::arrive(
        [class; 2],
        sim::valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[1].health = 0;
    let (x, z) = (Fx::from_int(at.0), Fx::from_int(at.1));
    let side = Fx::from_int((seed % 5) as i32 - 2);
    let mine = on_ground(&w, x.add(side), z);
    let its = on_ground(&w, x, z.sub(Fx::from_int(OFF)));
    let m = w.monsters[0].as_mut().expect("the maw");
    m.brain.rng = seed | 1;
    m.pos = its;
    m.yaw = Fx::ratio(1, 4);
    // Struck, its chase cooling: how `play`'s start brings it this far out.
    m.health -= 1;
    m.pursuit.cool = 36_000;
    let p = &mut w.players[0];
    (p.pos, p.vel, p.grounded) = (mine, V3::ZERO, false);
    let began = (w.monsters[0].map_or(1, |m| m.health), w.players[0].health);
    let strikes = water_presses(class, false);
    let mut bot = MawBot {
        cooldown: 0,
        strikes,
        next: seed as usize,
    };
    let mut t = Sum {
        fights: 1,
        ..Sum::default()
    };
    let (mut next, mut wait) = (seed as usize, 0u32);
    let (mut hold, mut wound) = (0u32, 0u16);
    for frame in 0..LONGEST {
        if !matches!(w.phase, Phase::Fighting) || w.players[0].health <= 0 {
            break;
        }
        let me = w.players[0];
        let Some((part, gap)) = nearest(&w, me.pos) else {
            break;
        };
        if w.monsters[0].is_none_or(|m| m.health <= 0) {
            break;
        }
        if gap < CLOSED && t.did_close == 0 {
            t.did_close = 1;
            t.closed = f64::from(frame) / 60.0;
        }
        t.frames += 1;
        t.ranged += u64::from(gap > AT_RANGE);
        wait = wait.saturating_sub(1);
        let input = if hand == Hand::Stand {
            bot.act(&w, reach(class, false))
        } else {
            let d = part.sub(me.pos);
            let aim = atan2_turns(d.z, d.x);
            let wire = turns_to_aim(aim.sub(me.carry_yaw));
            let mut go = steer(aim, away(&w, me.pos, part));
            let free = me.action.actionable();
            // A person's way out: a windup seen for a quarter of a second is
            // swum out from under, sideways, with a dodge as it lands; and a
            // dodge to get room. Never two dodges in under three quarters of
            // a second.
            let (seen, landing) = match w.monsters[0].map(|m| (m.doing, m)) {
                Some((sim::monster::Doing::Startup { kind, left }, m)) if gap < NOBODY => {
                    let whole = m.sp().attack(kind).startup;
                    wound = wound.max(left).max(whole);
                    (wound - left >= 15, left <= 14)
                }
                _ => {
                    wound = 0;
                    (false, false)
                }
            };
            if seen {
                let line = V3::from_turns(aim);
                let side = V3::new(line.z.neg(), Fx::ZERO, line.x);
                let from = me.pos.sub(side.scale(Fx::from_int(4)));
                go = steer(aim, away(&w, me.pos, from));
            }
            hold = hold.saturating_sub(1);
            if free && hold == 0 && (seen && landing || gap < CLOSED && !seen) {
                hold = 45;
                Input::aimed(go | Input::SHIFT, wire)
            } else if hand == Hand::Keep && free && wait == 0 && gap < 30.0 {
                wait = 24;
                next += 1;
                let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, part);
                let press = strikes[next % strikes.len()];
                Input::looking_at(go | press as u16, wire, pitch)
            } else {
                Input::aimed(go, wire)
            }
        };
        let was = w.monsters[0].map(|m| m.doing.tag());
        w.advance([input, Input::default()]);
        // 1 is a startup.
        if was != Some(1) && w.monsters[0].is_some_and(|m| m.doing.tag() == 1) {
            t.begun += 1;
            t.at_nobody += u32::from(gap > NOBODY);
        }
    }
    let left = w.monsters[0].map_or(0, |m| m.health.max(0));
    t.lost = u32::from(w.players[0].health <= 0);
    t.won = u32::from(left == 0 && t.lost == 0);
    t.dealt = f64::from(began.0 - left) / f64::from(began.0);
    t.taken = f64::from(began.1 - w.players[0].health.max(0)) / f64::from(began.1);
    t
}

/// `calm`: without the wounded animal's urge to attack, which is added whatever
/// the distance (`Monster::appetite`), so that a hurt one swings at nobody
/// instead of coming on.
pub fn run(seeds: u32, at: (i32, i32), calm: bool) {
    println!("from {OFF} m, over the deep at {at:?}, {seeds} seeds, three minutes at most");
    println!(
        "pace hand  class          | won lost | she lost | it lost | closed in | within {CLOSED:.0} m after | past {AT_RANGE:.0} m | moves at nobody"
    );
    for pace in PACES {
        for (hand, name) in HANDS {
            // The Oven is a thread's own, so each sets it for itself.
            let sums: Vec<Sum> = std::thread::scope(|s| {
                let hands: Vec<_> = MOVERS
                    .iter()
                    .map(|&class| {
                        s.spawn(move || {
                            set("Afloat, moves at", pace * 65536 / 100);
                            for (flag, label, one) in [
                                ("--rest", "It or its fighter swimming, waits", 1.0),
                                ("--tell", "It or its fighter swimming, a pounce", 1.0),
                            ] {
                                if let Some(v) =
                                    super::arg(flag).and_then(|v| v.parse::<f32>().ok())
                                {
                                    set(label, (v * one) as i32);
                                }
                            }
                            if calm {
                                set(HURT, 0);
                            }
                            let mut all = Sum::default();
                            for seed in 0..seeds {
                                let o = fight(class, hand, at, seed);
                                all.fights += 1;
                                all.won += o.won;
                                all.lost += o.lost;
                                all.dealt += o.dealt;
                                all.taken += o.taken;
                                all.frames += o.frames;
                                all.ranged += o.ranged;
                                all.closed += o.closed;
                                all.did_close += o.did_close;
                                all.begun += o.begun;
                                all.at_nobody += o.at_nobody;
                            }
                            all
                        })
                    })
                    .collect();
                hands
                    .into_iter()
                    .map(|h| h.join().expect("a fight"))
                    .collect()
            });
            for (class, t) in MOVERS.iter().zip(sums) {
                let n = f64::from(t.fights.max(1));
                println!(
                    "0.{pace} {name:5} {:14} | {:3} {:4} | {:7.0}% | {:6.1}% | {:3} of {:2} | {:6.1} s | {:3.0}% | {:5.1} of {:5.1}",
                    class.name(),
                    t.won,
                    t.lost,
                    100.0 * t.taken / n,
                    100.0 * t.dealt / n,
                    t.did_close,
                    t.fights,
                    t.closed / f64::from(t.did_close.max(1)),
                    100.0 * t.ranged as f64 / t.frames.max(1) as f64,
                    f64::from(t.at_nobody) / n,
                    f64::from(t.begun) / n,
                );
            }
        }
    }
}

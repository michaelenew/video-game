//! Repeated first hunts from the same Harrowgate saddle. See
//! docs/context/creatures/exchange.md. Output separates openings from
//! chip, timestamps every tell, and can print every frame of one trial.
use hunt::{
    bred::{BredPlan, doing, stood_up},
    duel::Level,
};
use sim::{
    Class, Fx, Input, World,
    breed::{homes::FIRST_HUNT, world},
    replay::Tape,
};

fn step(w: &mut World, tape: &mut Tape, books: &mut regions::Ledger, hand: Input) {
    let mut wire = [Input::default(); sim::state::MAX_PLAYERS];
    wire[0] = hand;
    tape.record(w.frame, wire);
    books.record(w, wire);
    books.advance(w, wire);
    books.confirm_through(w.frame, w);
}

fn crest(class: Class, pitch: i16, offset: i8) -> (World, Tape, regions::Ledger) {
    // Stage the summit grant only. Take the ordinary road and walk into
    // contact. The quarry is free to forage, turn and charge at will.
    let start = hunt::bred::harrowgate(class).expect("camp arrival");
    let mut w = start.world();
    let mut tape = Tape::begin(&w, "harrow-exchange");
    tape.start = start;
    let mut books = regions::Ledger::for_tape(&tape, &w, false);
    let mut saddle = w.harrow_saddle();
    saddle.z = saddle.z.add(Fx::from_int(i32::from(offset)));
    for goal in [w.harrow_witness(), saddle] {
        let start = w.frame;
        loop {
            let to = goal.sub(w.players[0].pos);
            if to.flat_len() < Fx::ratio(3, 2) {
                break;
            }
            assert!(w.frame - start < 2400, "blocked before {goal:?}");
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            let input = Input::looking_at(Input::W, yaw, pitch);
            step(&mut w, &mut tape, &mut books, input);
        }
    }
    (w, tape, books)
}

// Exploit control. Always track the target, never evade or wait for a
// warning. Use the class's readily repeatable attack, not a dev ability.
fn rush(w: &World, slot: usize, tick: u32, interval: u32) -> Input {
    let p = w.players[0];
    let at = world::stands(&w.bred.live[slot]);
    let d = at.sub(p.pos);
    let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, at);
    let mut bits = if d.flat_len() > Fx::from_int(4) {
        Input::W
    } else {
        0
    };
    if d.flat_len() < Fx::from_int(6) && tick % interval < 3 {
        bits |= match p.class {
            Class::Elementalist => Input::MIDDLE,
            Class::DualMage if (tick / interval) % 2 == 1 => Input::RIGHT,
            _ => Input::LEFT,
        };
    }
    Input::looking_at(bits, aim, pitch)
}

// Stand off with pillars, backing away when pressed but staying inside
// the hunt ground. A caster should still have to read an approaching rush.
fn kite(w: &World, slot: usize, tick: u32) -> Input {
    let p = w.players[0];
    let at = world::stands(&w.bred.live[slot]);
    let d = at.sub(p.pos);
    let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, at);
    let (x, z) = sim::breed::homes::HARROW_HUNT_MARK;
    let home = sim::V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z)).sub(w.map_origin());
    let edge = sim::tuning::first_hunt_leash().sub(Fx::from_int(4));
    let mut bits = if d.flat_len() > Fx::from_int(14) {
        Input::W
    } else if d.flat_len() < Fx::from_int(11) && p.pos.sub(home).flat_len() < edge {
        Input::S
    } else {
        0
    };
    if d.flat_len() < Fx::from_int(15) && tick % 24 < 3 {
        bits |= Input::MIDDLE;
    }
    Input::looking_at(bits, aim, pitch)
}

// Fixed keyboard inputs from the crest for comparing the same pass in
// motion. Change only the approach. A capped camera turn follows the animal
// to the side. Both takes walk back in and try the same three cuts.
fn flank(w: &World, slot: usize, tick: u32, late: bool, yaw: &mut u16) -> Input {
    if tick > 203 {
        let d = world::stands(&w.bred.live[slot]).sub(w.players[0].pos);
        let direct = sim::math::atan2_turns(d.z, d.x).raw() as u16;
        let delta = direct.wrapping_sub(*yaw) as i16;
        *yaw = yaw.wrapping_add_signed(delta.clamp(-375, 375));
    }
    let pitch = -1565 - (tick.saturating_sub(262) * 42).min(1585) as i16;
    let keys = match tick {
        0..=202 => Input::W,
        203..=281 if late => Input::W,
        282..=314 if late => Input::D,
        203..=247 => Input::D,
        248..=276 | 315..=333 => Input::W,
        334..=336 | 359..=361 | 383..=385 => Input::LEFT,
        _ => 0,
    };
    Input::looking_at(keys, *yaw, pitch)
}

// How much wider would the blade have to be to touch this pose?
// Use the simulation's own narrow test. A swing can cross a thigh on
// screen without ever getting close. This snapshot is explanatory only.
fn blade_gap(w: &World, l: &world::Live) -> String {
    let Some(b) = sim::state::hitbox(&w.players[0]).filter(|b| !b.flat && l.alive()) else {
        return String::new();
    };
    let at = |cm| {
        world::contact::blade(
            l,
            w.frame as i32,
            w.map_origin(),
            b.from,
            b.to,
            b.radius.add(Fx::ratio(cm, 100)),
        )
    };
    if let Some(name) = at(0) {
        return format!(" blade={name:?} extra=0cm");
    }
    let (mut lo, mut hi) = (0, 300);
    let Some(mut bone) = at(hi) else {
        return " extra=>300cm".to_string();
    };
    while hi - lo > 1 {
        let mid = (hi + lo) / 2;
        if let Some(name) = at(mid) {
            (hi, bone) = (mid, name);
        } else {
            lo = mid;
        }
    }
    format!(" blade={bone:?} extra={hi}cm")
}

/// On the late approach take the same first blow. Replay one ordinary
/// press at a chosen distance from contact, even if the press is too early.
/// The camera keeps following the quarry. No simulation state is edited.
#[derive(Clone, Copy)]
struct Answer {
    keys: u16,
    delay: u32,
}

impl Answer {
    fn parse(word: &str, delay: u32) -> Self {
        let keys = match word {
            "wait" => 0,
            "jump" => Input::SPACE,
            "roll" => Input::D | Input::SHIFT,
            _ => panic!("--answer expects wait, jump or roll, then a delay in frames"),
        };
        Self { keys, delay }
    }
}

fn trial(
    class: Class,
    mode: &str,
    seed: u32,
    offset: i8,
    interval: u32,
    answer: Option<Answer>,
    output: (bool, Option<&String>),
) {
    let (trace, save) = output;
    let mut struck_at = None;
    let charging = matches!(mode, "rush" | "pursue");
    let mut bearings = [0_u16; 15];
    let film = matches!(mode, "side" | "late");
    let mut yaw = 33800;
    let frames = if film { 550 } else { 5400 };
    let (mut w, mut tape, mut books) = crest(class, if film { -1565 } else { 0 }, offset);
    let mut plan = BredPlan::new(0, FIRST_HUNT, seed);
    plan.counter = mode == "counter";
    if mode == "learning" {
        plan = plan.played_by(Level::Beginner.skill(), seed);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("quarry awake at crest");
    let moves = world::moves_of(FIRST_HUNT).0;
    let mut warn = None;
    let mut tells = Vec::new();
    let mut received = Vec::new();
    let mut other_loss = 0;
    let mut open = 0;
    let mut guarded = 0;
    let mut windows = 0;
    let mut used = 0;
    let mut fresh = false;
    let mut interrupted = 0;
    let mut closest = (Fx::from_int(100), 0);

    for i in 0..frames {
        let p = w.players[0];
        assert_eq!(w.bred.slot_of(FIRST_HUNT), Some(slot));
        let before = w.bred.live[slot];
        let mut hand = if film {
            flank(&w, slot, i, mode == "late", &mut yaw)
        } else if charging {
            let mut h = rush(&w, slot, i, interval);
            if mode == "pursue" {
                // A quarter-second-old bearing at the ordinary camera pitch.
                // Keep distance and press timing identical to the rush policy.
                if i == 0 {
                    bearings.fill(h.aim);
                }
                let index = i as usize % bearings.len();
                let target = std::mem::replace(&mut bearings[index], h.aim);
                let prev = tape.frames.last().unwrap()[0].aim;
                let delta = target.wrapping_sub(prev) as i16;
                h.aim = prev.wrapping_add_signed(delta.clamp(-1092, 1092));
                h.pitch = -1500;
            }
            h
        } else if mode == "kite" {
            kite(&w, slot, i)
        } else {
            plan.watch(&w);
            plan.act(&w)
        };
        if let (Some(answer), Some(at)) = (answer, struck_at) {
            hand.bits = if w.frame - at == answer.delay {
                answer.keys
            } else {
                0
            };
        }
        if mode == "no-dodge" {
            hand.bits &= !Input::SHIFT;
        }
        hand = hand.player_controls();
        step(&mut w, &mut tape, &mut books, hand);
        let after = w.bred.live[slot];
        // Distance to the root flags frames worth inspecting. A pass
        // through the legs or a dodge is different from standing inside
        // the ribs. Check the actual bones and action there.
        let gap = world::stands(&after).sub(w.players[0].pos).flat_len();
        if after.alive() && gap < closest.0 {
            closest = (gap, w.frame);
        }
        if before.stun == 0 && after.stun > 0 && after.act == 3 {
            interrupted += 1;
        }
        let mut phase = "guard";
        let mut name = String::new();
        if after.act == 3 && after.alive() {
            let spec = moves[after.index as usize].unwrap();
            let tick = i32::from(after.act_a);
            if before.act != 3 || before.index != after.index || before.act_a > after.act_a {
                let start = *warn.get_or_insert(i);
                tells.push((i - start, spec.kind));
            }
            if trace {
                name = format!("{:?}", spec.kind);
            }
            phase = if world::open(&after) {
                "open"
            } else if tick < spec.startup {
                "warning"
            } else {
                "active"
            };
        }
        if world::open(&after) && !world::open(&before) {
            windows += 1;
            fresh = true;
        }
        let damage = i32::from(before.health) - i32::from(after.health);
        if damage > 0 {
            if world::open(&before) || world::open(&after) {
                open += damage;
                if fresh {
                    used += 1;
                    fresh = false;
                }
            } else {
                guarded += damage;
            }
        }
        let fell = stood_up(&p, &w.players[0]) || w.players[0].health <= 0;
        let hurt = p.health - w.players[0].health;
        // Count contact from the quarry's strike latch. Counting every
        // negative health delta made one Dual Mage run read as 102 hits.
        // Debit, healing and other effects can coexist with a hit, so this
        // is the health change on that frame, not the move's base power.
        let contact = (after.struck & !before.struck) & 1 != 0;
        let loss = if fell { p.health } else { hurt.max(0) };
        if contact {
            if loss > 0 && struck_at.is_none() {
                struck_at = Some(w.frame);
            }
            received.push((i.saturating_sub(warn.unwrap_or(i)), loss));
        } else {
            other_loss += loss;
        }
        if trace {
            let player = &w.players[0];
            let reaction = if answer.is_some() {
                format!(
                    " recovery={:?} height={:.3} vy={:.3} ground={} freeze={} action={:?}",
                    player.impact_recovery(),
                    player.pos.y.to_f32_for_render(),
                    player.vel.y.to_f32_for_render(),
                    player.grounded,
                    player.frozen,
                    player.action,
                )
            } else {
                String::new()
            };
            println!(
                "{} {:#06x} {} {} {name:10} {phase:7} {} hp={} quarry={} damage={damage} hurt={hurt} {} gap={:.3} stun={} grace={} contact={contact}{}{reaction}",
                w.frame,
                hand.bits,
                hand.aim,
                hand.pitch,
                after.act_a,
                w.players[0].health,
                after.health,
                doing(&w.players[0].action),
                gap.to_f32_for_render(),
                after.stun,
                after.grace,
                blade_gap(&w, &after)
            );
        }
        let won = w.first_hunt_won();
        if fell || won || i + 1 == frames {
            assert!(
                answer.is_none_or(|a| struck_at.is_some_and(|at| w.frame - at > a.delay)),
                "no qualifying impact or requested response outside the recording"
            );
            let outcome = if fell {
                "fell"
            } else if won {
                "won"
            } else if film {
                "sampled"
            } else {
                "stalled"
            };
            if charging && interval != 18 {
                print!("interval={interval} ");
            }
            let elapsed = i + 1 - warn.unwrap_or(0);
            let first = w.frame - elapsed + 1;
            let remaining = if fell { 0 } else { w.players[0].health };
            if offset != 0 {
                print!("offset={offset} ");
            }
            println!(
                "{class:?} {mode} seed={seed} {outcome} {elapsed}f warning={first} hp={remaining} quarry={} open={open} guard={guarded} used={used}/{windows} interrupted={interrupted} closest={:.3}m@{} other_loss={other_loss} tells={tells:?} incoming={received:?}",
                after.health,
                closest.0.to_f32_for_render(),
                closest.1
            );
            if let Some(path) = save {
                // Keep the fall and recovery in the film without
                // counting them toward the time to win.
                if won {
                    let rest = Input::looking_at(0, hand.aim, hand.pitch);
                    for _ in 0..60 {
                        step(&mut w, &mut tape, &mut books, rest);
                    }
                }
                tape.finish(&w);
                let text = tape.to_text();
                let saved = Tape::from_text(&text).expect("tape roundtrip");
                let mut ledger = regions::Ledger::for_tape(&saved, &saved.world().unwrap(), false);
                let end = saved.play(&mut ledger, |_, _, _| {}).expect("replay");
                assert_eq!(saved.matched(&end), Some(true));
                std::fs::write(path, text).expect("save replay");
            }
            return;
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let offset = if args.peek().is_some_and(|a| a == "--offset") {
        args.next();
        args.next()
            .and_then(|a| a.parse().ok())
            .expect("--offset needs a signed whole number of metres along z")
    } else {
        0
    };
    let interval = if args.peek().is_some_and(|a| a == "--interval") {
        args.next();
        args.next()
            .and_then(|a| a.parse::<u32>().ok())
            .filter(|&n| n > 3)
            .expect("--interval needs at least four frames between rush inputs")
    } else {
        18
    };
    let answer = if args.peek().is_some_and(|a| a == "--answer") {
        args.next();
        let key = args.next().expect("response");
        let delay = args.next().expect("delay").parse().expect("frame count");
        Some(Answer::parse(&key, delay))
    } else {
        None
    };
    let args: Vec<_> = args.collect();
    assert!(
        answer.is_none() || args.get(1).is_some_and(|a| a == "late"),
        "--answer requires Champion late"
    );
    let mut ran = false;
    for c in sim::class::MOVERS {
        if args
            .first()
            .is_some_and(|a| !format!("{c:?}").eq_ignore_ascii_case(a))
        {
            continue;
        }
        for mode in [
            "pilot", "counter", "no-dodge", "rush", "pursue", "learning", "kite", "side", "late",
        ] {
            if matches!(mode, "side" | "late") && (c != Class::Champion || args.get(1).is_none()) {
                continue;
            }
            if mode == "pursue" && args.get(1).is_none() {
                continue;
            }
            if mode == "kite" && c != Class::Elementalist {
                continue;
            }
            if args.get(1).is_some_and(|a| a != mode) {
                continue;
            }
            trial(
                c,
                mode,
                args.get(2).map_or(1, |a| a.parse().expect("numeric seed")),
                offset,
                interval,
                answer,
                (args.len() > 1, args.get(3)),
            );
            ran = true;
        }
    }
    assert!(
        ran && args.len() <= 4,
        "usage: harrow_exchange [--offset METRES] [--interval FRAMES] [--answer wait|jump|roll DELAY] [CLASS [pilot|counter|no-dodge|rush|pursue|learning|kite|side|late [SEED [TAPE]]]]"
    );
}

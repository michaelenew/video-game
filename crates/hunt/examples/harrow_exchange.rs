//! Repeated first hunts from the same Harrowgate saddle. See
//! docs/context/creatures/first-hunt.md. Output separates openings from
//! chip, timestamps every tell, and can print every frame of one trial.
use hunt::{
    bred::{BredPlan, doing, stood_up},
    duel::Level,
};
use sim::{
    Class, Fx, Input, World,
    arena::ArenaId,
    breed::{homes::FIRST_HUNT, world},
    input::Travel,
    replay::{Camp, Tape},
    salvage::Carry,
};

fn step(w: &mut World, tape: &mut Tape, books: &mut regions::Ledger, hand: Input) {
    let mut wire = [Input::default(); sim::state::MAX_PLAYERS];
    wire[0] = hand;
    tape.record(w.frame, wire);
    books.record(w, wire);
    books.advance(w, wire);
    books.confirm_through(w.frame, w);
}

fn crest(class: Class) -> (World, Tape, regions::Ledger) {
    // Stage the summit grant only. Take the ordinary road and walk into
    // contact. The quarry is free to forage, turn and charge at will.
    let mut w = World::versus_in([class; 2], ArenaId::UNDERFALL).seated(1);
    w.advance([Input::default().travelling(Travel::MORPH)]);
    w.players[0].kit = Carry::GRADUATED;
    w.advance([Input::default().travelling(Travel::arena(ArenaId::YARD))]);
    assert!(w.harrow_hunt_laid());
    let start = Camp::arrival(&w, &[]).expect("camp arrival");
    let mut w = start.world();
    let mut tape = Tape::begin(&w, "harrow-exchange");
    tape.start = start;
    let mut books = regions::Ledger::for_tape(&tape, &w, false);
    for goal in [w.harrow_witness(), w.harrow_saddle()] {
        let start = w.frame;
        loop {
            let to = goal.sub(w.players[0].pos);
            if to.flat_len() < Fx::ratio(3, 2) {
                break;
            }
            assert!(w.frame - start < 2400, "blocked before {goal:?}");
            let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
            let input = Input::looking_at(Input::W, yaw, 0);
            step(&mut w, &mut tape, &mut books, input);
        }
    }
    (w, tape, books)
}

// Exploit control. Always track the target, never evade or wait for a
// warning. Use the class's readily repeatable attack, not a dev ability.
fn rush(w: &World, slot: usize, tick: u32) -> Input {
    let p = w.players[0];
    let at = w.bred.live[slot].pos();
    let d = at.sub(p.pos);
    let aim = sim::math::atan2_turns(d.z, d.x).raw() as u16;
    let pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, at);
    let mut bits = if d.flat_len() > Fx::from_int(4) {
        Input::W
    } else {
        0
    };
    if d.flat_len() < Fx::from_int(6) && tick % 18 < 3 {
        bits |= match p.class {
            Class::Elementalist => Input::MIDDLE,
            Class::DualMage if tick % 36 >= 18 => Input::RIGHT,
            _ => Input::LEFT,
        };
    }
    Input::looking_at(bits, aim, pitch)
}

fn trial(class: Class, mode: &str, seed: u32, trace: bool, save: Option<&String>) {
    let (mut w, mut tape, mut books) = crest(class);
    let mut plan = BredPlan::new(0, FIRST_HUNT, seed);
    if mode == "learning" {
        plan = plan.played_by(Level::Beginner.skill(), seed);
    }
    let slot = w.bred.slot_of(FIRST_HUNT).expect("quarry awake at crest");
    let moves = world::moves_of(FIRST_HUNT).0;
    let mut warn = None;
    let mut tells = Vec::new();
    let mut received = Vec::new();
    let mut open = 0;
    let mut guarded = 0;
    let mut windows = 0;
    let mut used = 0;
    let mut fresh = false;
    for i in 0..5400 {
        let p = w.players[0];
        assert_eq!(w.bred.slot_of(FIRST_HUNT), Some(slot));
        let before = w.bred.live[slot];
        let mut hand = if mode == "rush" {
            rush(&w, slot, i)
        } else {
            plan.watch(&w);
            plan.act(&w)
        };
        if mode == "no-dodge" {
            hand.bits &= !Input::SHIFT;
        }
        hand = hand.player_controls();
        step(&mut w, &mut tape, &mut books, hand);
        let after = w.bred.live[slot];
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
        if hurt > 0 || fell {
            received.push((
                i.saturating_sub(warn.unwrap_or(i)),
                if fell { p.health } else { hurt },
            ));
        }
        if trace {
            println!(
                "{} {:#06x} {} {} {name:10} {phase:7} {} hp={} quarry={} damage={damage} hurt={hurt} {}",
                w.frame,
                hand.bits,
                hand.aim,
                hand.pitch,
                after.act_a,
                w.players[0].health,
                after.health,
                doing(&w.players[0].action)
            );
        }
        let won = w.first_hunt_won();
        if fell || won || i == 5399 {
            let outcome = if fell {
                "fell"
            } else if won {
                "won"
            } else {
                "stalled"
            };
            let elapsed = i + 1 - warn.unwrap_or(0);
            let first = w.frame - elapsed + 1;
            let remaining = if fell { 0 } else { w.players[0].health };
            println!(
                "{class:?} {mode} seed={seed} {outcome} {elapsed}f warning={first} hp={remaining} quarry={} open={open} guard={guarded} used={used}/{windows} tells={tells:?} incoming={received:?}",
                after.health
            );
            if let Some(path) = save {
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
    let args: Vec<_> = std::env::args().skip(1).collect();
    let mut ran = false;
    for c in sim::class::MOVERS {
        if args
            .first()
            .is_some_and(|a| !format!("{c:?}").eq_ignore_ascii_case(a))
        {
            continue;
        }
        for mode in ["pilot", "no-dodge", "rush", "learning"] {
            if args.get(1).is_some_and(|a| a != mode) {
                continue;
            }
            trial(
                c,
                mode,
                args.get(2).map_or(1, |a| a.parse().expect("numeric seed")),
                args.len() > 1,
                args.get(3),
            );
            ran = true;
        }
    }
    assert!(
        ran && args.len() <= 4,
        "usage: harrow_exchange [CLASS [pilot|no-dodge|rush|learning [SEED [TAPE]]]]"
    );
}

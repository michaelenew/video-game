//! Which of the first hunt's animal's moves floor which class, and how long
//! the fall keeps the fighter from acting. See
//! docs/context/creatures/first-hunt-knockdown.md.
//!
//! Each move is forced on the animal (its record set to "in move i, frame 0",
//! as the brain does), the fighter is put at a grid of places round it, standing
//! still and facing it, and the first frame the blow lands is read. From that
//! contact the world is cloned and played out five ways: no input; and the
//! best answer (jump in the air, then jump or roll on the floor, or only
//! the floor answer). Output is one line per contact; `--summary` folds them.
//!
//! Usage: first_hunt_falls [CLASS] [--step-m 1.0] [--angles 8]
use hunt::bred::harrow_world;
use sim::{
    Fx, Input, V3, World,
    breed::{
        homes::FIRST_HUNT,
        world::{self, Live},
    },
    state::{Action, ImpactRecovery},
};

const WIRE: usize = sim::state::MAX_PLAYERS;

fn wrap(raw: i32) -> i32 {
    let r = raw & 0xFFFF;
    if r >= 0x8000 { r - 0x10000 } else { r }
}

fn run(w: &mut World, hand: Input) {
    let mut wire = [Input::default(); WIRE];
    wire[0] = hand;
    w.advance(wire);
}

fn free(w: &World) -> bool {
    let p = &w.players[0];
    p.action.actionable() && p.impact_recovery() == ImpactRecovery::None
}

#[derive(Clone, Copy, PartialEq)]
enum Policy {
    Nothing,
    /// Jump in the air, jump on the floor.
    JumpJump,
    /// Jump in the air, roll on the floor.
    JumpRoll,
    /// Nothing in the air, jump on the floor.
    FloorJump,
    /// Nothing in the air, roll on the floor.
    FloorRoll,
}

/// Frames from `w` (contact) to the first actionable, un-floored frame, and
/// frames spent in the air, prone and rising.
fn play_out(mut w: World, policy: Policy, aim: u16) -> (u32, u32, u32, u32, bool) {
    let (mut air, mut prone, mut rise) = (0, 0, 0);
    let mut prev_shift = false;
    for n in 0..400 {
        if free(&w) && (policy != Policy::Nothing || w.players[0].grounded) {
            return (n, air, prone, rise, w.players[0].grounded);
        }
        let mut bits = 0;
        let r = w.players[0].impact_recovery();
        match r {
            ImpactRecovery::Airborne { can_recover: true }
                if matches!(policy, Policy::JumpJump | Policy::JumpRoll) =>
            {
                bits = Input::SPACE
            }
            ImpactRecovery::Prone { can_recover: true } => match policy {
                Policy::JumpJump | Policy::FloorJump => bits = Input::SPACE,
                Policy::JumpRoll | Policy::FloorRoll if !prev_shift => {
                    bits = Input::D | Input::SHIFT
                }
                _ => {}
            },
            _ => {}
        }
        match r {
            ImpactRecovery::Airborne { .. } => air += 1,
            ImpactRecovery::Prone { .. } => prone += 1,
            ImpactRecovery::Rising => rise += 1,
            ImpactRecovery::None => {}
        }
        prev_shift = bits & Input::SHIFT != 0;
        run(&mut w, Input::looking_at(bits, aim, 0));
    }
    (400, air, prone, rise, false)
}

struct Row {
    dist: f32,
    angle: i32,
    variant: &'static str,
    tick: i32,
    damage: i32,
    floored: bool,
    strength: String,
    // (frames, air, prone, rise)
    none: (u32, u32, u32, u32),
    best: u32,
    best_policy: &'static str,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut only = None;
    let mut step = 1.0_f32;
    let mut angles = 8;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--step-m" => step = args.next().unwrap().parse().unwrap(),
            "--angles" => angles = args.next().unwrap().parse().unwrap(),
            c => only = Some(c.to_ascii_lowercase()),
        }
    }
    let moves = world::moves_of(FIRST_HUNT).0;
    for (i, m) in moves.iter().enumerate() {
        if let Some(m) = m {
            println!(
                "MOVE {i} {:?} startup={} active={} recovery={} damage={} reach={:.2}",
                m.kind,
                m.startup,
                m.active,
                m.recovery,
                m.damage,
                m.reach.to_f32_for_render()
            );
        }
    }
    for class in sim::class::MOVERS.into_iter().chain([sim::Class::Recruit]) {
        if only
            .as_ref()
            .is_some_and(|o| !format!("{class:?}").eq_ignore_ascii_case(o))
        {
            continue;
        }
        let mut base = harrow_world(class).expect("camp arrival");
        // Let the animal wake: walk the fighter up to it on the ordinary road.
        for goal in [base.harrow_witness(), base.harrow_saddle()] {
            for _ in 0..2400 {
                let to = goal.sub(base.players[0].pos);
                if to.flat_len() < Fx::ratio(3, 2) {
                    break;
                }
                let yaw = sim::math::atan2_turns(to.z, to.x).raw() as u16;
                run(&mut base, Input::looking_at(Input::W, yaw, 0));
            }
        }
        let slot = base.bred.slot_of(FIRST_HUNT).expect("quarry awake");
        let full = base.players[0].health;
        println!("CLASS {class:?} health={full}");
        for (mi, spec) in moves.iter().enumerate() {
            let Some(spec) = spec else { continue };
            if spec.damage <= 0 {
                continue;
            }
            let mut rows: Vec<Row> = Vec::new();
            for (vname, shift) in [("front", 0), ("rear", 0x8000), ("none", -1)] {
                for a in 0..angles {
                    for d in 1..=(9.0 / step) as i32 {
                        let dist = d as f32 * step;
                        let mut w = base.clone();
                        w.players[0].health = full;
                        let l: Live = w.bred.live[slot];
                        let at = l.pos();
                        let face = l.facing().raw();
                        let ang = face + (a * 65536 / angles);
                        let dir = V3::new(
                            sim::fixed::cos_turns(Fx::from_raw(ang)),
                            Fx::ZERO,
                            sim::fixed::sin_turns(Fx::from_raw(ang)),
                        );
                        let spot = at.add(dir.scale(Fx::from_raw((dist * 65536.0) as i32)));
                        w.players[0].pos = V3::new(spot.x, at.y, spot.z);
                        w.players[0].vel = V3::ZERO;
                        let to = at.sub(w.players[0].pos);
                        let aim = sim::math::atan2_turns(to.z, to.x).raw() as u16;
                        // Bearing off its nose toward the fighter, as the brain commits it.
                        let off = w.players[0].pos.sub(at);
                        let toward = wrap(sim::math::atan2_turns(off.z, off.x).raw() - face);
                        let bearing = match shift {
                            -1 => 0,
                            s => wrap(toward - s),
                        };
                        {
                            let l = &mut w.bred.live[slot];
                            l.act = 3;
                            l.index = mi as u8;
                            l.act_a = 0;
                            l.act_b = bearing.clamp(-32768, 32767) as i16;
                            l.dist = (dist * 65536.0) as i32;
                            l.struck = 0;
                            l.stun = 0;
                            l.grace = 0;
                        }
                        let mut prev = w.players[0].health;
                        let total = spec.startup + spec.active + spec.recovery + 4;
                        for _ in 0..total {
                            let before = w.bred.live[slot];
                            run(&mut w, Input::looking_at(0, aim, 0));
                            let after = w.bred.live[slot];
                            if (after.struck & !before.struck) & 1 != 0 {
                                let p = w.players[0];
                                let dbg = format!("{:?}", p.impact);
                                let strength = dbg
                                    .split("strength: ")
                                    .nth(1)
                                    .and_then(|s| s.split(',').next())
                                    .unwrap_or("?")
                                    .to_string();
                                let floored =
                                    matches!(p.impact_recovery(), ImpactRecovery::Airborne { .. });
                                let one = |pol| play_out(w.clone(), pol, aim);
                                let none = one(Policy::Nothing);
                                let mut best = (u32::MAX, "");
                                for (pol, n) in [
                                    (Policy::Nothing, "none"),
                                    (Policy::JumpJump, "jump+jump"),
                                    (Policy::JumpRoll, "jump+roll"),
                                    (Policy::FloorJump, "floor jump"),
                                    (Policy::FloorRoll, "floor roll"),
                                ] {
                                    let r = one(pol);
                                    if r.0 < best.0 {
                                        best = (r.0, n);
                                    }
                                }
                                rows.push(Row {
                                    dist,
                                    angle: a * 360 / angles,
                                    variant: vname,
                                    tick: i32::from(before.act_a),
                                    damage: prev - p.health,
                                    floored,
                                    strength,
                                    none: (none.0, none.1, none.2, none.3),
                                    best: best.0,
                                    best_policy: best.1,
                                });
                                break;
                            }
                            prev = w.players[0].health;
                            if after.act != 3 || w.players[0].health <= 0 {
                                break;
                            }
                        }
                    }
                }
            }
            for r in &rows {
                println!(
                    "HIT {class:?} move={mi} {:?} {} d={:.1} a={} tick={} dmg={} floored={} str={} none={:?} best={} ({})",
                    spec.kind,
                    r.variant,
                    r.dist,
                    r.angle,
                    r.tick,
                    r.damage,
                    r.floored,
                    r.strength,
                    r.none,
                    r.best,
                    r.best_policy
                );
            }
            if rows.is_empty() {
                println!("NOHIT {class:?} move={mi} {:?}", spec.kind);
            }
        }
    }
    let _ = Action::Free;
}

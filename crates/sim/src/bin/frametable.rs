//! Print the derived frame table.
//!
//!     cargo run -p sim --bin frametable
//!
//! The raw startup/active/recovery numbers matter less than what they imply.
//! On-block advantage decides whether a move is safe to throw out, and it is
//! the number to look at when a class feels oppressive or feeble.

use sim::Fx;
use sim::class::ALL_CLASSES;
use sim::moves;
use sim::tuning as t;

/// The safe charge distance, for a move that charges: how much of the gap a
/// walk closes over the longest hold, with a note on what the hold buys.

fn charge_note(class: sim::class::Class, slot: u8, m: &moves::Move) -> Option<String> {
    let charge = moves::charge(class, slot)?;
    if m.channel == 0 {
        return None;
    }
    let held = Fx::ratio(m.channel as i32, sim::TICK_HZ as i32);
    let gap = t::move_speed().mul(held);
    let buys = match charge {
        moves::Charge::Strike => format!(
            "up to {} of burn as one hit",
            Fx::from_int(t::pillar_burn_total())
                .mul(t::strike_worth())
                .to_int()
        ),
        moves::Charge::TapOrHold => "the move itself, held to the end".to_string(),
        moves::Charge::Crack => format!(
            "a crack of {}-{} m",
            tenths(m.channel_from),
            tenths(m.reach)
        ),
        moves::Charge::Heft => format!(
            "held {}f from the press, the finisher: {}",
            t::hold_from(),
            moves::champion::full_charge(slot)
                .map(|k| moves::get(class, k).name)
                .unwrap_or("its weapon's, at its place in the string")
        ),
        moves::Charge::Field => format!(
            "the field while held; past {}f it is the finisher",
            m.channel
        ),
        moves::Charge::Tier => format!(
            "tier two at {}f (+{}% of red), three at {}f (+{}%); a jump or dodge stores it",
            t::tier_two(),
            t::tier_two_cost(),
            t::tier_three(),
            t::tier_three_cost()
        ),
        moves::Charge::Gather => format!(
            "a ball of radius {}-{} m",
            tenths(t::air_ball_radius_tap()),
            tenths(t::air_ball_radius_full())
        ),
    };
    Some(format!(
        "holds {}f for {}; a walk closes {} m in that -- the safe charge distance",
        m.channel,
        buys,
        tenths(gap)
    ))
}

fn main() {
    // Movement speeds, because how much a move takes your feet away is part of
    // the same tuning surface as its frame data.
    //
    // Formatted with integer arithmetic rather than a cast to `f32`: this file
    // lives under `crates/sim/src`, and the no-floats guard covers all of it.
    // That is the guard working, not the guard being awkward -- the rule is
    // worth more than a convenient `{:.1}`.
    println!(
        "walk {}  |  poking {}  |  crouching {}  |  guarding {}  |  committed {}",
        tenths(t::move_speed()),
        tenths(walking_at(t::poke_mobility())),
        tenths(t::crouch_move_speed()),
        tenths(t::guard_move_speed()),
        tenths(walking_at(t::committed_mobility())),
    );
    println!(
        "reaction {}f  |  parry window {}f  |  dodge {}f ({} invulnerable)\n",
        t::HUMAN_REACTION_FRAMES,
        t::parry_window(),
        t::dodge_frames(),
        t::dodge_iframes()
    );

    for class in ALL_CLASSES {
        let (short_apex, short_time) = jump_shape(class, 1);
        let (full_apex, full_time) = jump_shape(class, 60);
        let mob = class.mobility();
        println!("{}  --  spends {}", class.name(), class.resource());
        println!(
            "  jump: short {}m {}f  |  full {}m {}f  |  {} body heights",
            tenths(short_apex),
            short_time,
            tenths(full_apex),
            full_time,
            tenths(full_apex.div(t::body_height())),
        );
        // The shield's weight: what it holds, how fast it leaks, what a parry
        // is worth and what a full one does to a shove. `--bin weight` runs it.
        if class == sim::class::Class::Bulwark {
            println!(
                "  weight: holds {}  |  full empties in {}f  |  parry loads x{}  |  pushback at the cap x{}",
                t::weight_cap().to_int(),
                t::weight_drain_frames(),
                tenths(t::parry_load()),
                tenths(t::heavy_pushback()),
            );
        }
        println!(
            "  air: jump x{}  gravity x{}  fall cap x{}  steering {}",
            tenths(mob.jump),
            tenths(mob.gravity),
            tenths(mob.fall_cap),
            tenths(mob.air_speed),
        );
        // Health beside the jump line, because the two are the most legible
        // differences a body can have. See `tuning::health_of`.
        println!(
            "  health {} (x{} of {})",
            t::health_of(class),
            hundredths(Fx::ratio(t::health_of(class), t::max_health())),
            t::max_health(),
        );
        // The Reaver's tally, and what cashing a full one is worth with each of
        // her swings -- beside the rest of her numbers because the cash-in is
        // a multiplier on moves listed below. See `sim::shadow`.
        if class == sim::class::Class::ShadowReaver {
            let full = sim::shadow::cash_multiple(t::mark_cap());
            let curve: Vec<String> = (1..=t::mark_cap())
                .map(|m| format!("x{}", hundredths(sim::shadow::cash_multiple(m))))
                .collect();
            let swings: Vec<String> = sim::moves::table(class)
                .iter()
                .enumerate()
                .filter(|(slot, m)| sim::moves::reaver::cashes(*slot as u8) && m.damage > 0)
                .map(|(_, m)| {
                    let whole = Fx::from_int(m.damage).mul(full).to_int();
                    let pop =
                        sim::pops::Pop::new(0, 1, m.damage, whole, t::mark_cap(), 0, Fx::ONE);
                    let dealt = pop.map_or(whole, |p| m.damage + i32::from(p.total));
                    format!("{} {dealt}", m.name)
                })
                .collect();
            println!(
                "  tally: cap {}, one fades every {}f  |  her finishers cash it, {} a mark; full: {}, and staggers {}f",
                t::mark_cap(),
                t::mark_fade(),
                curve.join(" "),
                swings.join(", "),
                t::cash_stagger(),
            );
            // Spent marks pop after the blow (`sim::pops`): what each pop is,
            // as a multiple of the finisher.
            let each: Vec<String> = (1..=t::mark_cap())
                .map(|k| {
                    let share =
                        sim::shadow::cash_multiple(k).sub(sim::shadow::cash_multiple(k - 1));
                    let share = if sim::shadow::full_tally(k) {
                        share.mul(t::mark_pop_fifth())
                    } else {
                        share
                    };
                    format!("x{}", hundredths(share))
                })
                .collect();
            println!(
                "  pops: the blow x1, then a mark every {}f: {}",
                t::mark_pop_gap(),
                each.join(" "),
            );
            println!(
                "  copy: {}% from the field, {}% at her heel  |  turns to a body within reach + {}m",
                percent(t::shadow_echo()),
                percent(t::shadow_echo_attending()),
                tenths(t::shadow_aim_slack()),
            );
        }
        // The Dual mage's bars (2026-11-06): energy to vent and nothing
        // else -- what fills them, what spends them, and the burn past a
        // third apart. See `sim::dual`.
        if class == sim::class::Class::DualMage {
            println!(
                "  bars of {}: an auto fills its own by {}  |  lance and storm spend {}, the majors need a full {}  |  burn past {} apart, {}/s per unit, at most {}/s",
                t::meter_max(),
                t::meter_auto_push(),
                t::lance_spends(),
                t::major_needs(),
                t::meter_band(),
                tenths(t::burn_gain()),
                tenths(t::burn_cap()),
            );
        }
        if class.preys_on_the_disabled() {
            println!(
                "  x{} damage to anything staggered, held or toppled",
                tenths(t::disabled_damage_mul())
            );
        }
        println!(
            "  {:<15}{:<12}{:>4}{:>5}{:>5}{:>8}{:>10}{:>8}{:>6}  {:<10} notes",
            "key", "move", "st", "act", "rec", "damage", "on block", "on hit", "lock", "aimed"
        );
        for (slot, m) in (0..moves::slots(class)).map(|slot| (slot, moves::get(class, slot as u8)))
        {
            let mut notes = Vec::new();
            // What repeating it actually costs. The lockout column on its own
            // does not say: it is measured from the frame the move comes out,
            // so on anything that commits you for longer than it lasts the
            // answer is "nothing", and the only moves it charges are the ones
            // cheap enough to have frames left over.
            //
            // Worked out above the branch below rather than inside it, because
            // the two moves with the most to say here -- Send shadow and the
            // Guillotine, the two that are used twice -- are both moves that
            // place something and take the other path out.
            let repeat = if moves::reactivates(class, slot as u8) {
                format!(
                    "press again to move it; then {}f before another",
                    m.repeat_lock()
                )
            } else if moves::lingers(class, slot as u8) {
                format!("{}f after the last of it comes home", m.repeat_lock())
            } else if m.repeat_idle() > 0 {
                format!("+{}f to throw again", m.repeat_idle())
            } else {
                String::new()
            };
            // A move with no volume of its own has no frame advantage worth
            // printing: those columns are all about what connecting is worth,
            // and this one never connects. Three kinds -- the ones that leave
            // something standing where they were cast, the ones that *throw*
            // something that travels, and the Champion's pole vault, which
            // puts nothing anywhere at all.
            if !m.strikes() {
                // A move with no volume of its own has its hit delivered by
                // whatever it put in the world, and not every one of those can
                // carry a grab. Saying which is the difference between a table
                // that is incomplete and a table that is wrong: the knob is in
                // the palette, it can be turned, and on most of them nothing
                // would happen.
                let ignored = match (m.grabs > 0, sim::effects::EffectKind::from_code(m.effect)) {
                    (false, _) => "",
                    (true, Some(kind)) if kind.seizes() => "; grabs once every arm lands",
                    (true, _) => "; grab ignored -- the effect delivers the hit",
                };
                // The one column the startup does not answer for a channelled
                // move: how long the button buys, and what it buys -- and
                // what the hold costs in space, for a move that charges.
                let wound = match charge_note(class, slot as u8, &m) {
                    Some(safe) => format!("; {safe}"),
                    None if m.channels() => format!(
                        "; channel up to {}f for {}-{} m",
                        m.channel,
                        tenths(m.channel_from),
                        tenths(m.reach)
                    ),
                    None => String::new(),
                };
                // **Does it leave something behind**, rather than what shape
                // its own body puts out. The two used to be the same question,
                // because the only way to say "no volume of my own" was a
                // radius of zero; `Shape::None` then meant pure movement. The
                // Dual mage's dark Lance says it the other way -- no shape at
                // all, and an effect that does every bit of the work -- and was
                // printed as "movement, no hitbox", which is a table being
                // confidently wrong about an ability that tethers people.
                let leaves = sim::effects::EffectKind::from_code(m.effect).is_some()
                    || moves::puts_out(class, slot as u8).is_some();
                // The Blood mage's four rows no button throws (2026-11-04):
                // the blow a plant's lash, its reaped thorns and Seize's two
                // endings strike with, read by the world, not thrown.
                let unthrown =
                    class == sim::class::Class::BloodMage && !moves::blood::thrown(slot as u8);
                let base = if unthrown {
                    format!(
                        "no button: the blow one of her things strikes with, {} damage",
                        m.damage
                    )
                } else if sim::gust::Gale::thrown_by(class, slot as u8).is_some() {
                    format!("throws something; the thing it threw hits{ignored}{wound}")
                } else if leaves || m.shape.strikes() {
                    format!("places something; the thing it placed hits{ignored}{wound}")
                } else {
                    format!("movement, no hitbox{ignored}{wound}")
                };
                let what = if repeat.is_empty() {
                    base
                } else {
                    format!("{base}; {repeat}")
                };
                println!(
                    "  {:<15}{:<12}{:>4}{:>5}{:>5}{:>8}{:>10}{:>8}{:>6}  {:<10} {what}",
                    moves::binding(class, slot),
                    m.name,
                    m.startup,
                    m.active,
                    m.recovery,
                    "--",
                    "--",
                    "--",
                    // The lockout is real on these even though the advantage
                    // columns are not: a move that places something is still a
                    // move you can lean on the button for.
                    m.repeat_lock(),
                    // Still printed, and it matters more here than anywhere:
                    // the whole question about a move that places something is
                    // *where*, and this column is the answer.
                    m.aim().name(),
                );
                continue;
            }
            if m.rehit > 0 {
                notes.push("re-hits");
            }
            if m.unblockable {
                notes.push("unblockable");
            }
            if !m.hits_crouching {
                notes.push("overhead");
            }
            if m.needs_mechanic {
                notes.push("needs mechanic");
            }
            if m.air_stall > 0 {
                notes.push("hangs");
            }
            // **What a charge costs in space.** A hold is time at the crawl in
            // full view, and the opponent walks: every frame of the longest
            // hold is a walk's worth of the gap gone. The distance that hold
            // needs is the class's whole sentence in a number -- see
            // `docs/design/elementalist-v2.md`.
            let safe = charge_note(class, slot as u8, &m);
            if let Some(safe) = safe.as_deref() {
                notes.push(safe);
            }
            // What the move costs your feet, and only when it is worth
            // saying: every move hinders you, and the committed ones hinder
            // you down to a crawl.
            let feet = if m.mobility == 0 {
                "roots you".to_string()
            } else {
                format!("walks {}", tenths(walking_at(m.mobility)))
            };
            notes.push(&feet);
            // And what it does to your feet on its own account, which is a
            // different sentence: the walk above is you steering, and this is
            // the move carrying you whether you steer or not. Printed in metres
            // rather than as a speed, because the number a player feels is how
            // much ground the swing closed.
            let carried = if m.step.raw() > 0 {
                format!("steps {} m", tenths(m.step))
            } else if m.step.raw() < 0 {
                format!("gives {} m", tenths(m.step.abs()))
            } else {
                String::new()
            };
            if !carried.is_empty() {
                notes.push(&carried);
            }
            // A launch is the difference between a hit and a hit that starts an
            // air exchange, so it belongs beside the frames rather than only in
            // the kit document.
            let vertical = if m.launch.raw() > 0 {
                format!("knocks up {}", tenths(m.launch))
            } else if m.launch.raw() < 0 {
                format!("spikes {}", tenths(m.launch.abs()))
            } else {
                String::new()
            };
            if !vertical.is_empty() {
                notes.push(&vertical);
            }
            // What a clean hit does to the space between the two of you, in
            // metres, and how long both of you hold still when it lands --
            // the two halves of what makes a blow read as heavy. Only for a
            // move whose own swing lands the hit: a thing it leaves behind
            // brings its own numbers.
            let shove = m.shove();
            let travel = if m.damage > 0 && shove.raw() > 0 {
                format!("shoves {} m", tenths(shove))
            } else if m.damage > 0 && shove.raw() < 0 {
                format!("pulls {} m", tenths(shove.abs()))
            } else {
                String::new()
            };
            if !travel.is_empty() {
                notes.push(&travel);
            }
            let freeze = if m.damage > 0 && m.hitstop > 0 {
                format!("freezes {}f", m.hitstop)
            } else {
                String::new()
            };
            if !freeze.is_empty() {
                notes.push(&freeze);
            }
            if m.startup < t::HUMAN_REACTION_FRAMES {
                notes.push("unreactable");
            }
            // The Blood mage's economy: blood out on the press, and back only
            // from a pool on the floor. The leech beside it is the Dual mage's
            // dark arm now, and is printed wherever it is set.
            let blood = if m.cost > 0 {
                format!("costs {}% of her health", m.cost)
            } else {
                String::new()
            };
            if !blood.is_empty() {
                notes.push(&blood);
            }
            let returns = if m.leech > 0 {
                format!("returns {}% of the damage", m.leech)
            } else {
                String::new()
            };
            if !returns.is_empty() {
                notes.push(&returns);
            }
            let drinks = if m.drink > 0 {
                format!("drinks {}% of a pool it lands over", m.drink)
            } else {
                String::new()
            };
            if !drinks.is_empty() {
                notes.push(&drinks);
            }
            // The one reach in the game that scales: the scythe's, with her
            // grey. Printed so the table says what the blade can become.
            let grey = if m.rides_the_grey() {
                format!(
                    "reach {} at full grey",
                    tenths(m.reach.mul(t::grey_reach()))
                )
            } else {
                String::new()
            };
            if !grey.is_empty() {
                notes.push(&grey);
            }
            // On-hit means nothing for a move that is still swinging when it
            // lands again, so it is left blank rather than printed wrong.
            let on_hit = if m.rehit > 0 {
                "--".to_string()
            } else {
                format!("{:+}", m.on_hit())
            };
            if !repeat.is_empty() {
                notes.push(&repeat);
            }
            println!(
                "  {:<15}{:<12}{:>4}{:>5}{:>5}{:>8}{:>+10}{:>8}{:>6}  {:<10} {}",
                moves::binding(class, slot),
                m.name,
                m.startup,
                m.active,
                m.recovery,
                m.damage,
                m.on_block(),
                on_hit,
                m.repeat_lock(),
                // Which line of effect it uses, so "where does this actually
                // go" is answerable from the table rather than from the source.
                m.aim().name(),
                notes.join(", ")
            );
        }
        println!();
    }

    println!(
        "On block is the safety number: negative means punishable, and every move\n\
         should be. Lock is the repeat lockout: how long after throwing a move you\n\
         may not throw *that* move again, counted from the frame it comes out. The\n\
         rest of the kit is never locked, so it charges for repeating yourself and\n\
         not for attacking. Record what you change in docs/design/feel-log.md."
    );
}

/// Walking speed at a given percentage of it. The mobility column, in metres.
fn walking_at(percent: u8) -> Fx {
    t::move_speed().mul(Fx::ratio(percent as i32, 100))
}

/// One decimal place, without touching floating point.
fn tenths(v: Fx) -> String {
    // Rounded, not truncated: 4.199 should read as 4.2, not 4.1. The sign is
    // printed on its own so a value between minus one and zero keeps it.
    let t = ((v.raw() as i64).abs() * 10 + (1 << 15)) >> 16;
    format!(
        "{}{}.{}",
        if v.raw() < 0 { "-" } else { "" },
        t / 10,
        t % 10
    )
}

fn percent(v: Fx) -> i64 {
    (v.raw() as i64 * 100 + (1 << 15)) >> 16
}

fn hundredths(v: Fx) -> String {
    let t = ((v.raw() as i64).abs() * 100 + (1 << 15)) >> 16;
    format!(
        "{}{}.{:02}",
        if v.raw() < 0 { "-" } else { "" },
        t / 100,
        t % 100
    )
}

/// Apex and airtime for a jump held `hold` frames.
///
/// Simulated rather than derived: gravity is per class, the sustain window
/// caps the hold, and terminal velocity clips the fall, so the closed form
/// would be a lie in three different places.
fn jump_shape(class: sim::class::Class, hold: u32) -> (Fx, u32) {
    let mut w = sim::World::with_classes([class, class]);
    let mut apex = Fx::ZERO;
    for i in 0..300u32 {
        let bits = if i < hold { sim::Input::SPACE } else { 0 };
        w.advance([sim::Input::new(bits), sim::Input::default()]);
        let y = w.players[0].pos.y;
        if y.raw() > apex.raw() {
            apex = y;
        }
        if i > 0 && w.players[0].grounded {
            return (apex, i);
        }
    }
    (apex, 0)
}

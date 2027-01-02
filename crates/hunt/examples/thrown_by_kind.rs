//! Which blows throw which small animals of the Underfall (`Pool::throw`,
//! docs/context/creatures/knockdown-by-kind.md, "Small animals are thrown").
//!
//! A fighter's blow throws a bred animal shorter than a fighter when
//! max(knockback, launch) x hitstun reaches `ImpactThreshold` x weight x half a
//! second (weight = its height over a fighter's, at least
//! `BredThrownWeightMin`): the fighter's own rule (`Fall::from_hit`), with no
//! armour and no swell. This prints, per small kind, its height, weight and
//! threshold, and every basic blow of the Recruit and the five movers that
//! clears it. Usage: thrown_by_kind
use sim::{
    Fx,
    breed::{
        bred::TABLE,
        homes,
        world::{self, KINDS, RELICTS},
    },
    class::{Class, MOVERS},
    moves::{self, champion as c},
    oven::{self, Scalar},
    tuning as t,
};

struct Blow {
    who: String,
    name: &'static str,
    kb: Fx,
    launch: Fx,
    stun: u16,
}

fn blows() -> Vec<Blow> {
    let mut out = Vec::new();
    let mut add = |class: Class, label: &str, kind: u8| {
        let m = moves::get(class, kind);
        if m.damage <= 0 || m.grabs > 0 || m.knockback < Fx::ZERO || m.launch < Fx::ZERO {
            return;
        }
        out.push(Blow {
            who: format!("{class:?} {label}"),
            name: m.name,
            kb: m.knockback,
            launch: m.launch,
            stun: m.hitstun,
        });
    };
    // The Recruit's hands, spear and maul: the Champion's first links, the
    // stroke in the air, under its own rows.
    for (label, kind) in [
        ("bare hands", c::SWORD_GROUND),
        ("spear", c::SPEAR_GROUND),
        ("maul", c::HAMMER_GROUND),
        ("bare hands, air", c::AIR_SWORD),
        ("spear, air", c::AIR_SPEAR),
        ("maul, air", c::AIR_HAMMER),
    ] {
        add(Class::Recruit, label, kind);
    }
    for class in MOVERS {
        for (i, click) in moves::clicks(class).iter().enumerate() {
            if let Some(kind) = click.kind {
                add(class, &format!("click {i}"), kind);
            }
        }
        if class == Class::Champion {
            for (label, kind) in [
                ("2nd link sword", c::BACKCUT),
                ("2nd link maul", c::UPROOT),
                ("2nd link spear", c::SKEWER),
                ("3rd link sword", c::UPCUT),
                ("3rd link maul", c::EARTHBREAKER),
                ("3rd link spear", c::WHIRL),
            ] {
                add(class, label, kind);
            }
        }
    }
    out
}

fn main() {
    let fh = t::body_height();
    let thr0 = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold));
    let least = t::bred_thrown_weight_min();
    println!(
        "FIGHTER height={:.2} m, ImpactThreshold={:.1}, BredThrownWeightMin={:.2}",
        fh.to_f32_for_render(),
        thr0.to_f32_for_render(),
        least.to_f32_for_render()
    );
    let blows = blows();
    println!(
        "BLOWS (impulse = max(knockback, launch) m/s; a blow clears a kind when impulse x hitstun / 30 >= its threshold (m/s)):"
    );
    for b in &blows {
        let imp = b.kb.max(b.launch);
        println!(
            "  {} | {} kb={:.1} launch={:.1} stun={} -> impulse x stun / 30 = {:.2}",
            b.who,
            b.name,
            b.kb.to_f32_for_render(),
            b.launch.to_f32_for_render(),
            b.stun,
            imp.to_f32_for_render() * b.stun as f32 / 30.0
        );
    }
    matrix(&blows, fh, thr0, least);
    let mut any_recruit = false;
    for (k, row) in TABLE.iter().enumerate().take(KINDS) {
        let (len, h) = world::size_of(k);
        let g = &row.genome;
        let swarm = g.mind.swarm.count > 0;
        let herd = sim::breed::herd::is(k, false);
        let cling = homes::perch(k).is_some();
        if h >= fh || RELICTS >> k & 1 != 0 || swarm || herd || cling {
            continue;
        }
        let share = h.div(fh);
        let weight = if share > least {
            share.mul(t::bred_thrown_toughness())
        } else {
            least
        };
        let thr = thr0.mul(weight).max(Fx::ONE);
        let mut clears = Vec::new();
        let mut recruit = Vec::new();
        for b in &blows {
            let imp = b.kb.max(b.launch);
            let delivered = u64::from(imp.raw() as u32) * u64::from(b.stun);
            let required = u64::from(thr.raw() as u32) * u64::from(sim::TICK_HZ / 2);
            if delivered >= required {
                let s = format!("{} {}", b.who, b.name);
                if b.who.starts_with("Recruit") {
                    recruit.push(s.clone());
                }
                clears.push(s);
            }
        }
        any_recruit |= !recruit.is_empty();
        println!(
            "KIND {k} | len={:.2} h={:.2} weight={:.2}{} thr={:.2} m/s (held half a second) | recruit: {} | all: {}",
            len.to_f32_for_render(),
            h.to_f32_for_render(),
            weight.to_f32_for_render(),
            if share <= least { " (floored)" } else { "" },
            thr.to_f32_for_render(),
            if recruit.is_empty() {
                "none".into()
            } else {
                recruit.join("; ")
            },
            if clears.is_empty() {
                "none".into()
            } else {
                clears.join("; ")
            }
        );
    }
    println!(
        "RECRUIT THROWS ANY SMALL KIND: {}",
        if any_recruit { "yes" } else { "NO" }
    );
}

/// Every blow of every kitted class against the kinds the fights and the
/// vermin are made of: `T` thrown, `.` not. Rows are the full move tables
/// (a blow that grabs or shoves nobody is left out, as `Pool::throw` does).
fn matrix(_fighters: &[Blow], fh: Fx, thr0: Fx, least: Fx) {
    const COLS: [usize; 15] = [1, 9, 10, 11, 12, 16, 27, 18, 21, 22, 13, 17, 6, 20, 30];
    println!(
        "MATRIX kinds: {COLS:?} (BredThrownToughness {:.2})",
        t::bred_thrown_toughness().to_f32_for_render()
    );
    let thresholds: Vec<Fx> = COLS
        .iter()
        .map(|&k| {
            let share = world::size_of(k).1.div(fh);
            let weight = if share > least {
                share.mul(t::bred_thrown_toughness())
            } else {
                least
            };
            thr0.mul(weight).max(Fx::ONE)
        })
        .collect();
    println!(
        "  thresholds: {}",
        thresholds
            .iter()
            .map(|x| format!("{:.2}", x.to_f32_for_render()))
            .collect::<Vec<_>>()
            .join(" ")
    );
    for class in sim::class::KITTED {
        for i in 0..moves::slots(class) {
            let m = moves::get(class, i as u8);
            if m.damage <= 0 || m.grabs > 0 || m.knockback < Fx::ZERO || m.launch < Fx::ZERO {
                continue;
            }
            let imp = m.knockback.max(m.launch);
            let cells: String = thresholds
                .iter()
                .map(|thr| {
                    let delivered = u64::from(imp.raw() as u32) * u64::from(m.hitstun);
                    let required = u64::from(thr.raw() as u32) * u64::from(sim::TICK_HZ / 2);
                    if delivered >= required { 'T' } else { '.' }
                })
                .collect();
            println!(
                "  ROW {:?}|{}|{}|{:.2}|{}",
                class,
                i,
                m.name,
                imp.to_f32_for_render() * m.hitstun as f32 / 30.0,
                cells
            );
        }
    }
}

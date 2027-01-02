//! For every bred kind the first hour can meet: its size as the game knows it,
//! its damaging moves, and whether each move floors each mover class today.
//! See docs/context/creatures/knockdown-by-kind.md.
//!
//! A bred blow reaches `Fall::from_hit` as `knockback = blow.shove`,
//! `hitstun = tuning::bred_stun()`, `launch = 0` (state/bred.rs). `shove_of`
//! (breed/world.rs) and `Fall::from_hit` (state/impact.rs) are private, so
//! this repeats their arithmetic from public values; the numbers for kind 65
//! are checked against `first_hunt_falls` (strength 11 Charge, 4 Stomp,
//! 10 RearSlam for the Champion).
//!
//! Usage: knockdown_by_kind [--all]
use hunt::bred::harrowgate;
use sim::{
    Fx,
    breed::{
        bred::TABLE,
        build::MoveKind,
        homes,
        world::{self, ALL, KINDS},
    },
    oven::{self, Scalar},
    tuning as t,
};

fn shove_of(kind: usize, m: &sim::breed::build::MoveSpec) -> Fx {
    use MoveKind::*;
    let (length, height) = world::size_of(kind);
    let size = length.div(t::body_height().max(Fx::ONE));
    let fall = || t::gravity().abs().mul(height).sqrt();
    let quarry = kind == homes::FIRST_HUNT;
    let shove = match m.kind {
        Charge | Rush | Plough => {
            let speed = if m.kind == Charge && quarry {
                t::first_charge_speed()
            } else {
                m.reach
                    .mul(Fx::from_int(sim::TICK_HZ as i32))
                    .div(Fx::from_int(m.active.max(1)))
            };
            speed.mul(size)
        }
        Stomp => fall().mul(size.sqrt()),
        RearSlam | BellyFlop | SacSlam | Drop | BreachDive => fall().mul(size),
        _ => Fx::ZERO,
    };
    shove.max(t::bred_knock())
}

/// (floors, strength)
fn floors(shove: Fx, armour: Fx, weight: Fx) -> (bool, u32) {
    let impulse = shove.mul(armour);
    let threshold = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold))
        .mul(weight)
        .max(Fx::ONE);
    let delivered = u64::from(impulse.raw() as u32) * t::bred_stun() as u64;
    let required = u64::from(threshold.raw() as u32) * u64::from(sim::TICK_HZ / 2);
    if delivered < required {
        return (false, 0);
    }
    let raw = ((delivered << 16) / required).min(i32::MAX as u64) as u32;
    let octave = raw.ilog2() - 16;
    let base = 1 << raw.ilog2();
    let eighths = (u64::from(raw - base) * 8 / u64::from(base)) as u32;
    (true, octave * 8 + eighths)
}

fn label(kind: usize) -> String {
    if kind < ALL {
        let b = &TABLE[kind];
        let c = b.cell;
        let w = if b.want.is_empty() { b.name } else { b.want };
        format!("{:?}/{:?}/{:?} {}", c.band, c.feeding, c.mode, w)
    } else if kind == homes::FIRST_HUNT {
        "first hunt quarry".into()
    } else {
        "first hunt small (teacher body, no attacks)".into()
    }
}

fn mass(kind: usize) -> Fx {
    if kind < ALL {
        TABLE[kind].genome.sliders.mass
    } else if kind == homes::FIRST_HUNT {
        sim::breed::first_hunt::GENOME.sliders.mass
    } else {
        TABLE[homes::TEACHER].genome.sliders.mass
    }
}

/// Critters: their blows reach `apply_hit` with the species table's own
/// knockback, launch, hitstun and root (state.rs `trade_with_the_pack`).
fn critters(classes: &[(sim::class::Class, Fx, Fx)], fh: Fx) {
    use sim::species::{self, SpeciesId};
    for id in [
        SpeciesId::GNAWERS,
        SpeciesId::HORNBACK,
        SpeciesId::LAKESTILTS,
        SpeciesId::GNATS,
    ] {
        let Some(sp) = species::lookup(id) else {
            continue;
        };
        let Some(decl) = sp.pack else { continue };
        for (ki, kind) in decl.kinds.iter().enumerate() {
            let f = |x| sim::critter::stat_fx(sp, ki as u8, x).to_f32_for_render();
            let (len, h) = (
                f(sim::critter::CritterField::Length),
                f(sim::critter::CritterField::Height),
            );
            println!(
                "CRITTER {} / {} | len={len:.2} h={h:.2} | len/fighter={:.2} h/fighter={:.2}",
                sp.name,
                kind.name,
                len / fh.to_f32_for_render(),
                h / fh.to_f32_for_render()
            );
            for m in kind.moves {
                let a = sp.attack(m.kind);
                let mut cells = String::new();
                let mut n = 0;
                for (c, arm, w) in classes {
                    let (fl, s) = if a.damage > 0
                        && a.root == 0
                        && a.knockback >= Fx::ZERO
                        && a.launch >= Fx::ZERO
                    {
                        let thr = Fx::from_raw(oven::scalar(Scalar::ImpactThreshold))
                            .mul(*w)
                            .max(Fx::ONE);
                        let imp = a.knockback.max(a.launch).mul(*arm);
                        let d = u64::from(imp.raw() as u32) * u64::from(a.hitstun);
                        let r = u64::from(thr.raw() as u32) * u64::from(sim::TICK_HZ / 2);
                        if d < r {
                            (false, 0)
                        } else {
                            (true, ((d << 16) / r).ilog2() - 16)
                        }
                    } else {
                        (false, 0)
                    };
                    n += fl as usize;
                    cells += &format!(
                        " {c:?}={}",
                        if fl { format!("floor{s}") } else { "no".into() }
                    );
                }
                println!(
                    "  MOVE {} dmg={} kb={:.1} launch={:.1} stun={} root={} -> {} |{cells}",
                    a.name,
                    a.damage,
                    a.knockback.to_f32_for_render(),
                    a.launch.to_f32_for_render(),
                    a.hitstun,
                    a.root,
                    match n {
                        0 => "none",
                        5 => "all",
                        _ => "some",
                    }
                );
            }
        }
    }
}

fn main() {
    let all = std::env::args().any(|a| a == "--all");
    let fh = t::body_height();
    let mut classes = Vec::new();
    for c in sim::class::MOVERS {
        let w = harrowgate(c).expect("camp").world();
        let p = &w.players[0];
        let retained = 100 - i32::from(p.kit.worn());
        classes.push((c, Fx::ratio(retained, 100), t::weight_of(c)));
    }
    println!(
        "FIGHTER height={:.2} m, bred_stun={}, ImpactThreshold={:.1}, bred_knock={:.2}",
        fh.to_f32_for_render(),
        t::bred_stun(),
        Fx::from_raw(oven::scalar(Scalar::ImpactThreshold)).to_f32_for_render(),
        t::bred_knock().to_f32_for_render()
    );
    for (c, a, w) in &classes {
        println!(
            "CLASS {c:?} weight={:.2} armour_kept={:.2} floor_at_shove>={:.2} m/s",
            w.to_f32_for_render(),
            a.to_f32_for_render(),
            (Fx::from_raw(oven::scalar(Scalar::ImpactThreshold))
                .mul(*w)
                .to_f32_for_render()
                * 30.0
                / t::bred_stun() as f32)
                / a.to_f32_for_render()
        );
    }
    if std::env::args().any(|a| a == "--critters") {
        critters(&classes, fh);
        return;
    }
    let mut kinds: Vec<usize> = if all {
        (0..KINDS).collect()
    } else {
        vec![1, 4, 5, 7, 11, 15, 17, 20, 21, 22, 23, 25]
    };
    kinds.extend([homes::FIRST_HUNT, homes::FIRST_HUNT + 1]);
    for k in kinds {
        let (len, h) = world::size_of(k);
        let (ms, _) = world::moves_of(k);
        let tall = h.raw() >= fh.raw();
        println!(
            "KIND {k} | {} | len={:.2} h={:.2} mass={:.2} | len/fighter={:.2} h/fighter={:.2}",
            label(k),
            len.to_f32_for_render(),
            h.to_f32_for_render(),
            mass(k).to_f32_for_render(),
            len.to_f32_for_render() / fh.to_f32_for_render(),
            h.to_f32_for_render() / fh.to_f32_for_render()
        );
        for (i, m) in ms.iter().enumerate() {
            let Some(m) = m else { continue };
            if m.damage <= 0 {
                continue;
            }
            let shove = shove_of(k, m);
            let mut cells = String::new();
            let mut n = 0;
            for (c, a, w) in &classes {
                let (f0, s) = floors(shove, *a, *w);
                // The size rule: a body shorter than a fighter cannot floor.
                let f = f0 && tall;
                n += f as usize;
                cells += &format!(
                    " {:?}={}",
                    c,
                    if f { format!("floor{s}") } else { "no".into() }
                );
            }
            let sum = match n {
                0 => "none",
                5 => "all",
                _ => "some",
            };
            println!(
                "  MOVE {i} {:?} dmg={} reach={:.1} active={} shove={:.1} -> {sum} (size rule: {}) |{cells}",
                m.kind,
                m.damage,
                m.reach.to_f32_for_render(),
                m.active,
                shove.to_f32_for_render(),
                if tall {
                    "tall enough"
                } else {
                    "shorter: cannot floor"
                }
            );
        }
    }
}

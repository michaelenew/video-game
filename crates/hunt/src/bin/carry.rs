//! **How far a creature's own moves carry it, in its arena and in the open**
//! (`docs/world/creatures/carry.md`).
//!
//! ```text
//! cargo run --release -p hunt --bin carry [-- <species>] [--hunts 12]
//! ```
//!
//! A creature pulls up short of the wall it is kept inside
//! (`Monster::walk`), so a leap or a charge thrown near one is cut. The
//! scripted hunter fights each creature in its own arena; every time it begins
//! a move that carries it (`advance while active`), that creature is copied as
//! it stands and the move is played out twice, against the same fighter
//! standing where they stood: on its own ground, and on a flat floor with
//! nothing round it. The two differ by the walls and by nothing else.

use sim::arena::{Arena, ArenaId, Bounds, Terrain};
use sim::monster::{Doing, Quarry, Senses};
use sim::species::SpeciesId;
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Monster, World};

/// The creatures that move as one body, and have a hunter.
const CAST: [SpeciesId; 11] = [
    SpeciesId::RIDGEBACK,
    SpeciesId::WARDEN,
    SpeciesId::HORNBACK,
    SpeciesId::MIREBACK,
    SpeciesId::SANDMAW,
    SpeciesId::PAIR,
    SpeciesId::VEILSTALKER,
    SpeciesId::MANTIS,
    SpeciesId::GALEWING,
    SpeciesId::SIEGESHELL,
    SpeciesId::BRACKENMAW,
];

fn m(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// A flat floor with nothing on it and its edge half a kilometre off.
fn open() -> &'static Arena {
    Box::leak(Box::new(Arena {
        bounds: Bounds::cm((-50_000, 50_000), (-50_000, 50_000)),
        solids: &[],
        rim: None,
        ..*ArenaId::PROVING_GROUND.get()
    }))
}

/// The move `kind` played to its end from here: how far the body went.
fn play_out(mut c: Monster, kind: u8, quarry: &[Quarry], on: &Terrain) -> f32 {
    let from = c.pos;
    let mut far = 0f32;
    for _ in 0..600 {
        c.step_in(quarry, &Senses::ALL, on);
        far = far.max(m(c.pos.sub(from).flat_len()));
        match c.doing {
            Doing::Startup { kind: k, .. }
            | Doing::Active { kind: k, .. }
            | Doing::Recovery { kind: k, .. }
                if k == kind => {}
            _ => break,
        }
    }
    far
}

#[derive(Default, Clone, Copy)]
struct Tally {
    n: u32,
    own: f32,
    open: f32,
    cut: u32,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let hunts: u32 = args
        .iter()
        .position(|a| a == "--hunts")
        .and_then(|i| args.get(i + 1)?.parse().ok())
        .unwrap_or(12);
    let only = args
        .first()
        .and_then(|n| sim::species::named(n))
        .map(|s| s.id);
    let floor = Terrain::bare(open());
    println!(
        "creature      move                 thrown  own arena   in the open   open/own   cut short"
    );
    for id in CAST.into_iter().filter(|s| only.is_none_or(|o| o == *s)) {
        let card = hunt::plans::card(id).expect("a hunter");
        let mut tally = [Tally::default(); 24];
        for run in 0..hunts {
            let mut was: [Option<Monster>; 2] = [None; 2];
            let seed = 0x2545_F491u32.wrapping_add(run.wrapping_mul(0x9E37_79B9));
            let class = [Class::Champion; MAX_PLAYERS];
            let watch = |w: &World| {
                let quarry: Vec<Quarry> = w
                    .players
                    .iter()
                    .map(|p| Quarry {
                        pos: p.pos,
                        vel: p.vel,
                        alive: p.health > 0,
                        aboard: p.aboard(),
                        stunned: false,
                    })
                    .collect();
                for (slot, now) in w.monsters.iter().enumerate().take(2) {
                    let began = now.as_ref().and_then(|b| match b.doing {
                        Doing::Startup { kind, .. } => Some((b, kind)),
                        _ => None,
                    });
                    let fresh = !matches!(
                        (began, was[slot].map(|b| b.doing)),
                        (Some((_, k)), Some(Doing::Startup { kind, .. })) if k == kind
                    );
                    if let Some((b, kind)) = began.filter(|_| fresh)
                        && b.sp().attack(kind).advance > Fx::ZERO
                    {
                        let own = play_out(*b, kind, &quarry, &w.terrain());
                        let free = play_out(*b, kind, &quarry, &floor);
                        let t = &mut tally[kind as usize];
                        t.n += 1;
                        t.own += own;
                        t.open += free;
                        t.cut += u32::from(own < free * 0.8);
                    }
                    was[slot] = *now;
                }
            };
            let _ = hunt::play_card_dressed(
                card,
                None,
                0,
                class,
                1,
                18_000,
                seed,
                true,
                Default::default(),
                watch,
            );
        }
        for (kind, t) in tally.iter().enumerate().filter(|(_, t)| t.n > 0) {
            let of = t.n as f32;
            println!(
                "{:12}  {:20} {:5}  {:7.1} m  {:9.1} m  {:8.2}  {:8.0}%",
                id.get().name,
                id.get().moves[kind].name,
                t.n,
                t.own / of,
                t.open / of,
                t.open / t.own.max(0.01),
                t.cut as f32 * 100.0 / of
            );
        }
    }
}

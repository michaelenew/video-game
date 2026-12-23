//! **Nothing stands there and is beaten to death.** A creature that is struck
//! knows it: it runs, slips away or fights back, by its kind. Until 2026-12-23
//! a blow took health and told the brain nothing, and a creature drawn to
//! light that does not hunt stood for anybody carrying none, so a bare-handed
//! Novice punched a five-metre one from 905 to dead without its moving ("like
//! hitting furniture", docs/world/playtests/2026-12-23_hill). Twenty-two of
//! the sixty-four kinds did.
//!
//! Every baked kind of both places, at home, a fighter standing still at its
//! flank and striking it every three quarters of a second.

use sim::breed::bred::TABLE;
use sim::breed::world::{self, ALL, KINDS};
use sim::fixed::Fx;
use sim::math::wide_flat_dist;
use sim::state::Phase;
use sim::{Class, Input, V3, World};

const SECONDS: i32 = 10;

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

fn world_of(kind: usize) -> World {
    if kind < KINDS {
        return World::bred_hunt([Class::Champion; 2], kind, 14);
    }
    let mut w = World::arrive(
        [Class::Champion; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::WOOD,
        Some(0),
        2,
    );
    w.monsters = Default::default();
    w.bred.slain = !(1u64 << kind);
    let ground = w.terrain();
    let home = world::home_in(kind, w.map_origin(), &ground);
    w.players[0].pos = V3::new(home.x.add(m(12)), home.y, home.z);
    w
}

/// What it did in ten seconds of being struck: how far it got from where it
/// stood, and how many blows it began.
fn struck(kind: usize) -> Option<(Fx, u32)> {
    let mut w = world_of(kind);
    w.players[1].health = 0;
    for _ in 0..120 {
        w.advance([Input::default(); 2]);
        if w.bred.slot_of(kind).is_some() {
            break;
        }
    }
    let slot = w.bred.slot_of(kind)?;
    let from = w.bred.live[slot].pos();
    let full = world::health_of(kind);
    let long = world::size_of(kind).0;
    let beside = V3::new(
        from.x,
        from.y,
        from.z.add(long.mul(Fx::ratio(1, 4))).add(m(1)),
    );
    let (mut far, mut blows, mut was) = (Fx::ZERO, 0, 0u8);
    for frame in 0..SECONDS * 60 {
        w.players[0].pos = beside;
        w.players[0].vel = V3::ZERO;
        w.players[0].health = 1000;
        let Some(slot) = w.bred.slot_of(kind) else {
            // It went, and is at rest.
            return Some((m(99), blows));
        };
        if frame % 45 == 0 {
            w.bred.live[slot].health = full as i16;
            w.bred.hurt(slot, (full / 25).max(1));
        }
        w.advance([Input::default(); 2]);
        if !matches!(w.phase, Phase::Fighting) {
            break;
        }
        let Some(slot) = w.bred.slot_of(kind) else {
            return Some((m(99), blows));
        };
        let l = w.bred.live[slot];
        far = far.max(wide_flat_dist(l.pos(), from));
        if l.act == 3 && was != 3 {
            blows += 1;
        }
        was = l.act;
    }
    Some((far, blows))
}

#[test]
fn nothing_stands_there_and_is_beaten_to_death() {
    let mut furniture = Vec::new();
    for (kind, row) in TABLE.iter().enumerate().take(ALL) {
        let Some((far, blows)) = struck(kind) else {
            println!("row {kind}: never woke");
            continue;
        };
        let mind = &row.genome.mind;
        println!(
            "row {kind:2} {:28} fear {:?} scav {} lit {} ambush {} den {}: got {:.1} m away, began {blows}",
            row.description.chars().take(28).collect::<String>(),
            mind.fear,
            mind.scavenger as u8,
            mind.curious as u8,
            mind.ambush as u8,
            (mind.den > Fx::ZERO) as u8,
            far.to_f32_for_render()
        );
        // By its kind: one with no fear in it strikes back, one with leaves
        // (and strikes too, if it is the larger).
        let answered = if mind.fear == sim::breed::Fear::Fight {
            blows > 0
        } else {
            far >= m(2)
        };
        if !answered {
            furniture.push(kind);
        }
    }
    assert!(furniture.is_empty(), "stood and took it: {furniture:?}");
}

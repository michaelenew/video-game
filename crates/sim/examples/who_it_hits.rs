//! **Which move hurts which kind of body**, played rather than read.
//!
//! Every class presses each of its buttons, held briefly and long, on the
//! floor and off it, at sixteen distances, at a fighter, a creature, a small
//! animal and a bred one, each held where it stands, and the table says the most each move took off
//! each. A press that threw more than one move has a row of its own. `-` is
//! one that never hurt that kind of body: a gap, or something it does on
//! purpose. `?` is one that never came out against it.
//!
//! ```text
//! cargo run --release -p sim --example who_it_hits
//! ```

use std::collections::{BTreeMap, BTreeSet};

use sim::Fx;
use sim::class::{ALL_CLASSES, Class};
use sim::input::{Input, Travel};
use sim::math::V3;
use sim::species::SpeciesId;
use sim::state::World;

const BUTTONS: [u16; 13] = [
    Input::LEFT,
    Input::RIGHT,
    Input::SPECIAL,
    Input::MIDDLE,
    Input::MECHANIC,
    Input::SIDE_A,
    Input::SIDE_B,
    Input::KEY_F,
    Input::KEY_R,
    Input::SHIFT | Input::LEFT,
    Input::SHIFT | Input::RIGHT,
    Input::CROUCH | Input::LEFT,
    // The class's one ability, which is a word and not a button.
    0,
];
const HOLDS: [u32; 3] = [3, 28, 70];
/// How far off the target, in half metres.
const GAPS: [i32; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16, 18, 20, 23, 26];
const BODIES: [&str; 4] = ["fighter", "creature", "small", "bred"];

/// How much there is left of the kind of body being struck, and where the
/// nearest of it is.
fn target(w: &World, body: usize) -> (i32, Option<V3>) {
    let from = w.players[0].pos;
    let mut left = 0;
    let mut near: Option<(i32, V3)> = None;
    let mut see = |health: i32, at: V3| {
        left += health.max(0);
        let d = at.sub(from).flat_len().raw();
        if health > 0 && near.is_none_or(|(b, _)| d < b) {
            near = Some((d, at));
        }
    };
    match body {
        0 => see(w.players[1].health, w.players[1].pos),
        1 => {
            for b in w.monsters.iter().flatten() {
                // Its body, not the floor between its feet.
                see(
                    b.health,
                    b.pos.add(V3::new(Fx::ZERO, Fx::from_int(2), Fx::ZERO)),
                );
            }
        }
        2 => {
            let sp = w.critters.sp();
            for c in w.critters.iter().filter(|c| c.alive()) {
                see(c.health as i32, c.body(sp).middle());
            }
        }
        _ => {
            for l in w.bred.live.iter().filter(|l| l.alive()) {
                see(l.health as i32, sim::breed::world::stands(l));
            }
        }
    }
    (left, near.map(|(_, at)| at))
}

/// The world a body stands in, settled.
fn stage(class: Class, body: usize) -> World {
    let mut w = match body {
        0 => World::with_classes([class, Class::Champion]),
        1 => World::hunt_of([class; 2], SpeciesId::RIDGEBACK),
        2 => World::hunt_of([class; 2], SpeciesId::GNAWERS),
        _ => World::bred_hunt([class; 2], 0, 12),
    };
    for _ in 0..90 {
        w.advance([Input::default(); 2]);
        w.players[0].health = 1000;
    }
    if body != 0 {
        w.players[1].health = 0;
    }
    w
}

/// What is being struck, put back where it was: a target that wanders off
/// reads as a move that cannot reach it.
fn hold_still(w: &mut World, from: &World) {
    if w.players[1].health > 0 {
        w.players[1].pos = from.players[1].pos;
    }
    for (b, was) in w.monsters.iter_mut().zip(&from.monsters) {
        if let (Some(b), Some(was)) = (b, was) {
            (b.pos, b.yaw) = (was.pos, was.yaw);
        }
    }
    for (c, was) in w.critters.iter_mut().zip(from.critters.iter()) {
        c.pos = was.pos;
    }
    for (l, was) in w.bred.live.iter_mut().zip(&from.bred.live) {
        if l.alive() && was.alive() {
            (l.x, l.y, l.z) = (was.x, was.y, was.z);
        }
    }
}

fn main() {
    let mut never = Vec::new();
    for class in ALL_CLASSES {
        let mut most: BTreeMap<Vec<u8>, [Option<i32>; 4]> = BTreeMap::new();
        for body in 0..BODIES.len() {
            let base = stage(class, body);
            for button in BUTTONS {
                for hold in HOLDS {
                    for gap in GAPS {
                        for height in [0, 1, 3] {
                            let mut w = base.clone();
                            let Some(at) = target(&w, body).1 else {
                                continue;
                            };
                            let stand = V3::new(at.x.sub(Fx::ratio(gap, 2)), at.y, at.z);
                            let floor = w.terrain().floor_below(stand);
                            let up = Fx::from_int(height);
                            w.players[0].pos = V3::new(stand.x, floor.add(up), stand.z);
                            w.players[0].vel = V3::ZERO;
                            w.players[0].grounded = height == 0;
                            let before = target(&w, body).0;
                            let mut kinds = BTreeSet::new();
                            let mut least = before;
                            for f in 0..hold + 90 {
                                w.players[0].health = 1000;
                                hold_still(&mut w, &base);
                                let to = target(&w, body).1.unwrap_or(at);
                                let p = &w.players[0];
                                let way = to.sub(p.pos);
                                let aim =
                                    (sim::math::atan2_turns(way.z, way.x).raw() & 0xffff) as u16;
                                let pitch =
                                    sim::aim::look_onto_closely(p.pos, aim, p.aloft, p.clear, to);
                                let on = (2..2 + hold).contains(&f);
                                let mut mine =
                                    Input::looking_at(if on { button } else { 0 }, aim, pitch);
                                if on && button == 0 {
                                    mine.travel = Travel::ABILITY;
                                }
                                w.advance([mine, Input::default()]);
                                kinds.extend(w.players[0].action.attack_kind());
                                for e in w.effects.iter().flatten().filter(|e| e.owner == 0) {
                                    kinds.insert(e.slot);
                                }
                                least = least.min(target(&w, body).0);
                            }
                            if !kinds.is_empty() {
                                let threw = kinds.into_iter().collect();
                                let m = &mut most.entry(threw).or_default()[body];
                                *m = Some(m.unwrap_or(0).max(before - least));
                            }
                        }
                    }
                }
            }
        }
        println!(
            "\n{class:?}\n{:36}{}",
            "",
            BODIES.map(|b| format!("{b:>10}")).concat()
        );
        for (threw, row) in most {
            let name = threw
                .iter()
                .map(|k| sim::moves::get(class, *k).name)
                .collect::<Vec<_>>()
                .join(" + ");
            let cell = |c: Option<i32>| match c {
                None => "?".into(),
                Some(0) => "-".into(),
                Some(n) => n.to_string(),
            };
            println!(
                "{name:36}{}",
                row.map(|c| format!("{:>10}", cell(c))).concat()
            );
            if row.iter().any(|c| *c == Some(0)) && row.iter().any(|c| c.is_some_and(|n| n > 0)) {
                never.push(format!("{class:?} {name}"));
            }
        }
    }
    println!("\nHurts some kinds of body and not others:");
    for n in never {
        println!("  {n}");
    }
}

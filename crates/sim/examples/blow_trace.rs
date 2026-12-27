//! **Every class throwing everything at every kind of body, as numbers.**
//!
//! For a change that must change nothing: run it before and after and compare
//! the two outputs. Each line is one fight -- a class against a fighter, a
//! creature, a pack, a bred animal or the quarry -- driven by random held
//! buttons at close and middling range, with a fold of the checksum of every
//! frame. The first line that differs names the class and the body.
//!
//! ```text
//! cargo run --release -p sim --example blow_trace > before.txt
//! ```

use sim::Fx;
use sim::class::{ALL_CLASSES, Class};
use sim::input::{Input, Travel};
use sim::math::V3;
use sim::species::SpeciesId;
use sim::state::World;

const FRAMES: u32 = 4000;

const BUTTONS: [u16; 14] = [
    Input::LEFT,
    Input::RIGHT,
    Input::SPECIAL,
    Input::MIDDLE,
    Input::MECHANIC,
    Input::SIDE_A,
    Input::SIDE_B,
    Input::KEY_F,
    Input::KEY_R,
    Input::SPACE | Input::LEFT,
    Input::SPACE | Input::RIGHT,
    Input::SHIFT,
    Input::CROUCH | Input::LEFT,
    Input::SPACE | Input::SPECIAL,
];

struct Dice(u32);

impl Dice {
    fn under(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }
}

/// Where the thing being fought stands: the first alive, whatever it is.
fn foe(w: &World) -> Option<V3> {
    if let Some(b) = w.monsters.iter().flatten().find(|b| b.alive()) {
        return Some(b.pos);
    }
    if let Some(c) = w.critters.iter().find(|c| c.alive()) {
        return Some(c.pos);
    }
    if let Some(l) = w.bred.live.iter().find(|l| l.alive()) {
        return Some(sim::breed::world::stands(l));
    }
    (w.players[1].health > 0).then_some(w.players[1].pos)
}

/// Nobody dies for good, so that every fight lasts.
fn mend(w: &mut World) {
    for p in w.players.iter_mut().take(2) {
        p.health = p.health.max(400);
    }
    for b in w.monsters.iter_mut().flatten().filter(|b| b.alive()) {
        b.health = b.health.max(2000);
    }
    for c in w.critters.iter_mut().filter(|c| c.alive()) {
        c.health = c.health.max(60);
    }
    for l in w.bred.live.iter_mut().filter(|l| l.alive()) {
        l.health = l.health.max(900);
    }
}

fn fight(name: &str, class: Class, seed: u32, mut w: World) {
    let mut dice = Dice(seed | 1);
    let (mut held, mut left, mut aim, mut pitch) = (0u16, 0u32, 0u16, 0i16);
    let mut fold = 0xcbf2_9ce4_8422_2325u64;
    let mut kinds = std::collections::BTreeSet::new();
    for f in 0..FRAMES {
        mend(&mut w);
        if let Some(at) = foe(&w) {
            if f % 160 == 0 {
                let gap = Fx::from_int(1 + dice.under(9) as i32);
                let stand = V3::new(at.x.sub(gap), at.y.add(Fx::ONE), at.z);
                w.players[0].pos = V3::new(stand.x, w.terrain().floor_below(stand), stand.z);
                w.players[0].vel = V3::ZERO;
            }
            let to = at.sub(w.players[0].pos);
            aim = (sim::math::atan2_turns(to.z, to.x).raw() & 0xffff) as u16;
            let p = &w.players[0];
            pitch = sim::aim::look_onto(p.pos, aim, p.aloft, p.clear, at);
        }
        if left == 0 {
            held = BUTTONS[dice.under(BUTTONS.len() as u32) as usize];
            held |= [0, Input::W, Input::W | Input::SHIFT, Input::S][dice.under(4) as usize];
            left = 2 + dice.under(45);
            // A gap, so that a press is a press.
            if dice.under(2) == 0 {
                held = 0;
            }
        }
        left -= 1;
        let theirs = if f % 90 < 8 { Input::LEFT } else { 0 };
        // The class's one ability is asked for by its own word.
        let ability = (20..26).contains(&(f % 160));
        let mut mine = Input::looking_at(if ability { 0 } else { held }, aim, pitch);
        if ability {
            mine.travel = Travel::ABILITY;
        }
        w.advance([mine, Input::aimed(theirs, aim.wrapping_add(1 << 15))]);
        for e in w.effects.iter().flatten() {
            kinds.insert(format!("{:?}", e.kind));
        }
        fold = (fold ^ w.checksum()).wrapping_mul(0x0100_0000_01b3);
    }
    println!(
        "{class:?} on {name} {seed}: {fold:016x} {}",
        kinds.into_iter().collect::<Vec<_>>().join(" ")
    );
}

fn main() {
    for class in ALL_CLASSES {
        for seed in [7, 1234] {
            fight(
                "a fighter",
                class,
                seed,
                World::with_classes([class, Class::Champion]),
            );
            for (name, species) in [
                ("the Ridgeback", SpeciesId::RIDGEBACK),
                ("the Broodmother", SpeciesId::BROODMOTHER),
                ("gnawers", SpeciesId::GNAWERS),
                ("gnats", SpeciesId::GNATS),
            ] {
                fight(name, class, seed, World::hunt_of([class; 2], species));
            }
            for kind in [0, 3, 7] {
                let name = format!("bred animal {kind}");
                fight(&name, class, seed, World::bred_hunt([class; 2], kind, 6));
            }
            fight(
                "the quarry",
                class,
                seed,
                World::quarry_hunt([class; 2], 6, 5),
            );
        }
    }
}

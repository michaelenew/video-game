//! How long a thrown animal is down and how far it goes, per blow, and how
//! many of the same blow again land on it while it is down (attacker standing
//! where it stood, 2 m off, not moving). Usage: thrown_free_blows
//! (docs/context/creatures/thrown-blows.md, "Free blows").
use sim::breed::world::Tumble;
use sim::fixed::Fx;
use sim::state::World;
use sim::{Class, Input, V3, moves};

const IDLE: [Input; 2] = [Input::looking_at(0, 0, 0), Input::looking_at(0, 0, 0)];

fn main() {
    let blows = [
        (
            "Champion hammer",
            Class::Champion,
            moves::champion::HAMMER_GROUND,
        ),
        ("Champion Skewer", Class::Champion, moves::champion::SKEWER),
        ("Black spike", Class::BloodMage, moves::blood::BLACK_SPIKE),
        ("Fire pillar", Class::Elementalist, 2),
    ];
    let cycles = [
        (
            "Recruit spear thrust",
            Class::Champion,
            moves::champion::SPEAR_GROUND,
        ),
        (
            "Champion sword",
            Class::Champion,
            moves::champion::SWORD_GROUND,
        ),
        (
            "Champion hammer",
            Class::Champion,
            moves::champion::HAMMER_GROUND,
        ),
    ];
    for kind in [22usize, 17, 13, 18, 21] {
        for (name, class, k) in blows {
            let mut w = World::bred_hunt([Class::Champion; 2], kind, 12);
            for _ in 0..90 {
                w.advance(IDLE);
            }
            let Some(slot) = w.bred.slot_of(kind) else {
                println!("kind {kind}: did not wake");
                continue;
            };
            let m = moves::get(class, k);
            let start = w.bred.live[slot].pos();
            let from = start.sub(V3::new(Fx::from_int(2), Fx::ZERO, Fx::ZERO));
            if !w.bred.throw(slot, from, m.knockback, m.launch, m.hitstun) {
                println!("kind {kind} {name}: not thrown");
                continue;
            }
            let (mut air, mut floor, mut rise) = (0u32, 0u32, 0u32);
            let mut landed = start;
            for _ in 0..600 {
                w.advance(IDLE);
                match w.bred.live[slot].tumble() {
                    Some(Tumble::Air(_)) => air += 1,
                    Some(Tumble::Floor(_)) => {
                        floor += 1;
                        landed = w.bred.live[slot].pos();
                    }
                    Some(Tumble::Rise(_)) => rise += 1,
                    None => break,
                }
            }
            let fling = landed.sub(start).flat_len().to_f32_for_render();
            let down = air + floor + rise;
            print!(
                "kind {kind} {name}: air {air} floor {floor} rise {rise} = {down} frames, lands {fling:.1} m off;"
            );
            for (cn, cc, ck) in cycles {
                let c = moves::get(cc, ck);
                let cycle = u32::from(c.startup + c.active + c.recovery);
                // The blow that threw it lands at the first active frame; the
                // next lands a cycle later, each while it is still down.
                let n = (down.saturating_sub(1)) / cycle;
                print!(" {cn} (cycle {cycle}f): {n} free;");
            }
            println!();
        }
    }
}

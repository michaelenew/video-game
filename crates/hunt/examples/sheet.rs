//! The fight sheet's numbers for the first hunt's animal against an armed Recruit
//! (`docs/context/creatures/fight-sheet.md`): every move's frames and damage,
//! the Recruit's dodge and thrust, the animal's health. Read off the game's own tables.
use sim::{Class, World, breed::homes::FIRST_HUNT, breed::world, state};

fn main() {
    let (moves, n) = world::moves_of(FIRST_HUNT);
    println!(
        "health {} (teacher's x {:.2}); reaction {} f; dodge {} f of which {} invulnerable",
        world::health_of(FIRST_HUNT),
        sim::oven::scalar(sim::oven::Scalar::FirstHuntHealth) as f32 / 65536.0,
        sim::tuning::HUMAN_REACTION_FRAMES,
        sim::tuning::dodge_frames(),
        sim::tuning::dodge_iframes()
    );
    for m in moves[..n].iter().flatten() {
        println!(
            "{:10} startup {:3} active {:3} recovery {:3} damage {:3} reach {:4.1}",
            format!("{:?}", m.kind),
            m.startup,
            m.active,
            m.recovery,
            m.damage,
            m.reach.raw() as f32 / 65536.0
        );
    }
    let w = World::bred_hunt([Class::Recruit; 2], FIRST_HUNT, 24);
    let _ = &w;
    for (name, slot) in [
        ("bare poke", state::SLOT_POKE),
        ("spear thrust", sim::moves::champion::SPEAR_GROUND),
        ("hammer swing", sim::moves::champion::HAMMER_GROUND),
    ] {
        let p = sim::moves::get(Class::Recruit, slot);
        println!(
            "Recruit {name}: startup {} active {} recovery {} damage {} -> worth {}; reach {:.1}",
            p.startup,
            p.active,
            p.recovery,
            p.damage,
            sim::tuning::creature_worth(Class::Recruit, p.damage),
            state::live_reach(&w.players[0], &p).raw() as f32 / 65536.0
        );
    }
}

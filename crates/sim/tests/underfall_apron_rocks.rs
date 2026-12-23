//! **The two rocks on the apron are a way up to the first step**
//! (`course::APRON_ROCKS`): from the grass onto the low one, onto the higher,
//! and across onto the first boulder of the spiral, and back, by the Novice
//! and every mover.

mod pilot;

use sim::arena::{ArenaId, Material, Solid};
use sim::class::MOVERS;
use sim::underfall::course;
use sim::{Class, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

#[test]
fn the_apron_rocks_are_climbed_to_the_first_step_and_back() {
    let c = course::course();
    let rocks = course::apron_rocks();
    let first = c.stands[c.arms[0].stands[0]].solid();
    // A patch of the apron's grass, three metres from the low rock.
    let grass = Solid::cm([-20, 0, 54000], [180, 125, 54200], Material::Stone);
    let mut novice = world(Class::Champion);
    novice.players[0].kit = sim::salvage::Carry::novice();
    let mut bodies = vec![("Novice".to_string(), novice)];
    bodies.extend(MOVERS.iter().map(|&k| (k.name().to_string(), world(k))));
    let mut failed = Vec::new();
    for (name, mut w) in bodies {
        let mut chain: Vec<Solid> = [grass, rocks[0], rocks[1], first]
            .iter()
            .map(|&s| pilot::local(&w, s))
            .collect();
        chain[0].max.y = w
            .terrain()
            .ground_under(chain[0].min.add(chain[0].max).scale(sim::Fx::ratio(1, 2)));
        for (k, pair) in chain.windows(2).enumerate() {
            if let Err(e) = pilot::jump(&mut w, pair[0], pair[1]) {
                failed.push(format!("{name}: up {k}: {e}"));
            }
            if let Err(e) = pilot::jump(&mut w, pair[1], pair[0]) {
                failed.push(format!("{name}: down {k}: {e}"));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

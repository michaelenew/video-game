//! **A standing blow meets a short creature** (2026-12-24, the Shelf's report
//! of the flitter, `docs/world/shelf-r4/results.md`): a level swing dips to
//! meet a gnawer (`aim::swing_stands`), and did it only in a fight with a pack
//! in it, so against a bred creature shorter than the arm it went over the
//! top. Every baked kind under a fighter's height, every mover and the Novice's
//! bare hands, the plain click, standing beside it at two distances.

use sim::breed::world::{self, ALL, KINDS};
use sim::class::MOVERS;
use sim::math::atan2_turns;
use sim::{Class, Fx, Input, V3, World};

fn world_of(class: Class, kind: usize) -> Option<World> {
    let mut w = if kind < KINDS {
        World::bred_hunt([class; 2], kind, 6)
    } else {
        let mut w = World::arrive(
            [class; 2],
            sim::valley::Journey::default(),
            sim::arena::ArenaId::WOOD,
            Some(0),
            2,
        );
        w.monsters = Default::default();
        w.bred.slain = !(1u64 << kind);
        let ground = w.terrain();
        let home = world::home_in(kind, w.map_origin(), &ground);
        w.players[0].pos = V3::new(home.x.add(Fx::from_int(6)), home.y, home.z);
        w
    };
    w.players[1].health = 0;
    for _ in 0..120 {
        w.advance([Input::default(); 2]);
        if w.bred.slot_of(kind).is_some() {
            return Some(w);
        }
    }
    None
}

/// Damage of one click thrown at it from `d` tenths of a metre to its side, looking level or down at its middle.
fn click(from: &World, kind: usize, d: i32, aimed: bool) -> i32 {
    let mut w = from.clone();
    let slot = w.bred.slot_of(kind).unwrap();
    let full = w.bred.live[slot].health;
    let tall = world::size_of(kind).1;
    for f in 0..50 {
        let Some(slot) = w.bred.slot_of(kind) else {
            return 1;
        };
        // Where its body is: a rush carries it on from its record's place.
        let at = world::stands(&w.bred.live[slot]);
        let gap = Fx::ratio(d, 10);
        let ground = w.terrain();
        let to = V3::new(at.x, at.y.add(Fx::ONE), at.z.add(gap));
        let me = V3::new(to.x, ground.ground_under(to), to.z);
        let p = &mut w.players[0];
        p.pos = me;
        p.health = 1000;
        let yaw = atan2_turns(at.z.sub(me.z), at.x.sub(me.x)).raw() as u16;
        let middle = V3::new(at.x, at.y.add(tall.mul(Fx::ratio(1, 2))), at.z);
        let pitch = if aimed {
            sim::aim::look_onto_closely(me, yaw, p.aloft, p.clear, middle)
        } else {
            0
        };
        let keys = if f < 4 { Input::LEFT } else { 0 };
        w.advance([Input::looking_at(keys, yaw, pitch), Input::default()]);
        if let Some(s) = w.bred.slot_of(kind) {
            if w.bred.live[s].health < full {
                return (full - w.bred.live[s].health) as i32;
            }
        }
    }
    0
}

#[test]
fn a_standing_click_lands_on_every_creature_shorter_than_a_fighter() {
    let f = |v: Fx| v.to_f32_for_render();
    // The Elementalist's click is aimed along the crosshair's ray and is not a
    // swing; the Bulwark is not a mover.
    let swingers = MOVERS.into_iter().filter(|c| *c != Class::Elementalist);
    let (mut tries, mut landed) = (0, 0);
    let mut never = Vec::new();
    for kind in 0..ALL {
        let (len, tall) = world::size_of(kind);
        if tall >= sim::tuning::body_height() {
            continue;
        }
        let mut line = String::new();
        for class in swingers.clone() {
            let Some(w) = world_of(class, kind) else {
                line = "never woke".into();
                break;
            };
            // One on the wing is over her head, not short.
            let at = w.bred.live[w.bred.slot_of(kind).unwrap()].pos();
            if f(at.y.sub(w.terrain().ground_under(at.add(V3::Y)))) > 0.5 {
                line = "in the air".into();
                break;
            }
            let mut hits = 0;
            for d in [8, 12, 16] {
                for aimed in [false, true] {
                    hits += (click(&w, kind, d, aimed) > 0) as u32;
                    tries += 1;
                }
            }
            landed += hits;
            line += &format!(" {class:?} {hits}/6");
            if hits == 0 {
                never.push((kind, class));
            }
            if [11, 17].contains(&kind) {
                assert_eq!(hits, 6, "{class:?} at row {kind}, one of the two reported");
            }
        }
        println!("row {kind:2} {:.2} long {:.2} tall:{line}", f(len), f(tall));
    }
    // 715 of 912 before the bred were asked about. What is left are creatures
    // that slip away from a slow blow, and a Dual mage inside the arms of one
    // nearly her own height.
    println!("{landed} of {tries} landed; never: {never:?}");
    assert!(landed * 100 >= tries * 95, "{landed} of {tries}");
    assert!(never.len() <= 3, "no plain click lands: {never:?}");
}

//! **The crossing's hunters are a threat to a walker** (the owner, 2027-01-02:
//! "I am not sure the first fight forces you to fight, but I think it should, or
//! at least require some skill to evade"): they chase a fighter who walks on,
//! and tell their heavy moves on the floor as the first hunt's animal does.
//! `docs/context/places/underfall-exchange.md`.

use sim::arena::ArenaId;
use sim::breed::{homes, marks, world};
use sim::underfall::growth;
use sim::{Class, Fx, Input, V3, World, valley};

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// A Recruit at the guard's den mouth, with only the guard awake.
fn at_the_den() -> (World, Input) {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.recruited(0);
    w.monsters = Default::default();
    w.meadow = sim::meadow::Link::OFF;
    w.players[1].health = 0;
    w.bred.slain = !(1 << homes::FORD_GUARD) & ((1 << world::KINDS) - 1);
    let den = marks::marks_of(homes::FORD_GUARD).expect("the guard keeps a den");
    let at = V3::new(m(den.x), m(growth::height(den.x, den.z)), m(den.z)).sub(w.map_origin());
    let post = world::home_in(homes::FORD_GUARD, w.map_origin(), &w.terrain());
    let to = post.sub(at);
    let face = Input::looking_at(0, sim::math::atan2_turns(to.z, to.x).raw() as u16, 0);
    let p = &mut w.players[0];
    p.pos = at;
    p.fall_over = at.y;
    p.vel = V3::ZERO;
    p.grounded = true;
    (w, face)
}

/// **The den guard's Rush and Belly flop are told on the floor**: while each
/// is out the game is given a lane (the Rush) or a disc (the flop), the same
/// violet-then-red the first hunt's animal draws.
#[test]
fn the_guards_heavy_moves_are_told_on_the_floor() {
    let (mut w, face) = at_the_den();
    let (mut lanes, mut discs) = (0, 0);
    for _ in 0..8 * sim::TICK_HZ {
        w.advance([face, Input::default()]);
        let Some(slot) = w.bred.slot_of(homes::FORD_GUARD) else {
            continue;
        };
        let l = w.bred.live[slot];
        if !world::told_on_the_floor(&l) {
            continue;
        }
        let floor = w.terrain();
        // Out of the windup and the strike it is recovering: nothing on the floor.
        let Some(cue) = world::stone_cue(&l, w.frame as i32, w.map_origin(), &floor) else {
            continue;
        };
        if let Some(line) = cue.line {
            assert!(line.length > Fx::ZERO);
            lanes += 1;
        } else if let Some((_, radius)) = cue.field {
            assert!(radius > Fx::ZERO);
            discs += 1;
        } else {
            panic!("a told move showed nothing on the floor");
        }
    }
    assert!(lanes > 0, "no Rush was told as a lane");
    println!("lane frames {lanes}, disc frames {discs}");
}

/// **A walker who ignores the guard is chased and hit again**: walking the road
/// on from well short of it, never attacking or dodging, is struck by one heavy
/// move and then by another, because the guard goes on after them.
#[test]
fn a_walker_who_ignores_the_guard_is_chased() {
    use sim::underfall::layout::MAIN_WAY;
    let (mut w, _) = at_the_den();
    let post = world::home_in(homes::FORD_GUARD, w.map_origin(), &w.terrain());
    let map = |x: i32, z: i32| V3::new(m(x), Fx::ZERO, m(z));
    // From the road's last point short of the guard's post.
    let first = MAIN_WAY
        .iter()
        .rposition(|&(_, z)| z < 37_000)
        .expect("a way");
    let (x, z) = MAIN_WAY[first];
    let start = map(x, z).sub(w.map_origin());
    let p = &mut w.players[0];
    p.pos = V3::new(start.x, m(growth::height(x, z)), start.z);
    p.fall_over = p.pos.y;
    p.vel = V3::ZERO;
    p.grounded = true;
    let (full, mut last) = (p.health, p.health);
    let mut beyond = 0;
    'road: for &(x, z) in &MAIN_WAY[first + 1..] {
        let goal = map(x, z);
        for _ in 0..1500 {
            let to = goal.sub(w.players[0].pos.add(w.map_origin()));
            if to.flat_len() < Fx::from_int(2) || w.players[0].health <= 0 {
                break;
            }
            let hand = Input::looking_at(
                Input::W,
                sim::math::atan2_turns(to.z, to.x).raw() as u16,
                -1500,
            );
            w.advance([hand, Input::default()]);
            let now = w.players[0].health;
            if now < last && last - now >= 40 {
                beyond += 1;
            }
            last = now;
        }
        if w.players[0].health <= 0 || goal.z > post.z.add(m(6000)).add(w.map_origin().z) {
            break 'road;
        }
    }
    println!("{beyond} heavy hits, {} of {full} lost", full - last);
    assert!(
        beyond >= 2,
        "a walker who ignored the guard was hit only {beyond} times"
    );
}

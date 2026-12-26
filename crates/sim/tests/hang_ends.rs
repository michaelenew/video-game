//! **A hold whose edge goes no further is climbed by leaning in**, however far
//! off square the stick is (the Underfall lead, 2026-12-23: a blind tester hung
//! from a tread of the builder's hill, holding forward 48 degrees off the face,
//! which reads as "along the edge", into the hill, for four seconds).

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World, valley};

fn m(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn degrees(d: f32) -> u16 {
    (d * 65536.0 / 360.0) as i32 as u16
}

/// Holds caught by jumping about on the builder's hill, where the report was.
fn holds() -> Vec<World> {
    let mut w = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    let o = w.map_origin();
    let mut out = Vec::new();
    for i in 0..8 {
        for k in 0..8 {
            for look in (0..360).step_by(30) {
                let at = V3::new(m(-146.0 + i as f32), m(68.0), m(406.0 + 1.5 * k as f32)).sub(o);
                let mut w = w.clone();
                let floor = w.terrain().floor_below(at);
                let p = &mut w.players[0];
                (p.pos, p.vel, p.grounded) = (V3::new(at.x, floor, at.z), V3::ZERO, true);
                p.fall_over = floor;
                let keys = Input::W | Input::SPACE;
                for _ in 0..80 {
                    w.advance([
                        Input::looking_at(keys, degrees(look as f32), 0),
                        Input::default(),
                    ]);
                    if w.players[0].ledge.is_some() {
                        break;
                    }
                }
                for _ in 0..20 {
                    w.advance([Input::default(); 2]);
                }
                let me = &w.players[0];
                if me.ledge.is_some() && w.terrain().room_on_top(me.ledge.edge) {
                    out.push(w);
                }
            }
        }
    }
    out
}

/// Leaning in, 50 to 70 degrees off square to either side: up, or along.
#[test]
fn a_hold_with_nowhere_along_to_go_is_climbed() {
    if !sim::underfall::layout::CRAG_LAID {
        return; // The holds are on the high crag's treads.
    }
    let holds = holds();
    let (mut stuck, mut up, mut along) = (Vec::new(), 0, 0);
    for w in &holds {
        let n = w.players[0].ledge.edge.normal;
        let into = sim::math::atan2_turns(n.z.neg(), n.x.neg()).raw() as u16;
        for off in [50.0, -50.0, 70.0, -70.0] {
            let mut now = w.clone();
            let from = now.players[0].pos;
            let mut done = false;
            for _ in 0..180 {
                let look = into.wrapping_add(degrees(off));
                now.advance([Input::looking_at(Input::W, look, 0), Input::default()]);
                if !now.players[0].ledge.is_some() {
                    done = true;
                    up += 1;
                    break;
                }
            }
            if !done && now.players[0].pos.sub(from).flat_len() > Fx::ONE {
                done = true;
                along += 1;
            }
            if !done {
                stuck.push(format!("{:?} {off}", from.add(w.map_origin())));
            }
        }
    }
    println!(
        "{} holds: {up} got up, {along} went along, {} stuck",
        holds.len(),
        stuck.len()
    );
    assert!(holds.len() > 10, "{} holds", holds.len());
    assert!(stuck.is_empty(), "{:#?}", &stuck[..stuck.len().min(6)]);
}

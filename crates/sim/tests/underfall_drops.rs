//! **A body dropped anywhere round the great trunk, or on the hill, is not held** (2026-12-24:
//! two faces that lean together held a falling body in the air for good, in
//! the crotch of the west root and the shaft). Dropped with no key down --
//! all round the shaft, finely in the crotch of every root and the shaft, over
//! the boughs and beside the limbs -- every one stands, swims or has a ledge
//! in its hands inside [`WITHIN`].

use sim::underfall::root::{self, BOUGHS, LIMBS, ROOTS};
use sim::{Class, Fx, Input, V3, World, valley, water};

/// The longest any drop is given: fifteen seconds (the highest is a fall of
/// about a hundred and thirty metres).
const WITHIN: u32 = 900;
/// On the hill: forty-five seconds. A body on the crag's bare face is not
/// held but comes down it slowly, a few metres a second, the whole way.
const WITHIN_HILL: u32 = 2700;

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

fn m(v: i32) -> f32 {
    v as f32 / 100.0
}

/// Where to let go of a body, map metres: x, height, z.
fn drops() -> Vec<[f32; 3]> {
    let axis = (m(root::AXIS.0), m(root::AXIS.1));
    let out_to = |y: f32, turn: u16, off: f32| {
        let a = turn as f32 / 65536.0 * std::f32::consts::TAU;
        let r = m(root::shaft_radius((y * 100.0) as i32, turn)) + off;
        [axis.0 + r * a.cos(), y, axis.1 + r * a.sin()]
    };
    let mut at = Vec::new();
    // All round the shaft and its swells.
    for k in 0..180u32 {
        let turn = (k * 65536 / 180) as u16;
        for y in [5.0, 14.0, 30.0] {
            for off in [0.45, 3.0] {
                at.push(out_to(y, turn, off));
            }
        }
    }
    for r in ROOTS.iter() {
        let len = root::root_length(r);
        // Beside it, the whole way out.
        for s in (0..len).step_by(400) {
            let (p, q) = (root::root_at(r, s), root::root_at(r, s + 100));
            let (dx, dz) = ((q.x - p.x) as f32, (q.z - p.z) as f32);
            let l = dx.hypot(dz).max(1.0);
            for side in [-1.0, 1.0] {
                let d = m(p.half) + 1.0;
                at.push([
                    m(p.x) - dz / l * side * d,
                    m(p.crest) + 6.0,
                    m(p.z) + dx / l * side * d,
                ]);
            }
        }
        // Finely, where it comes out of the bark.
        let bark = (0..len)
            .step_by(100)
            .map(|s| root::root_at(r, s))
            .find(|n| {
                let (dx, dz) = (m(n.x) - axis.0, m(n.z) - axis.1);
                let turn = (dz.atan2(dx) / std::f32::consts::TAU * 65536.0) as i32 as u16;
                dx.hypot(dz) > m(root::shaft_radius(n.crest, turn))
            });
        if let Some(n) = bark {
            for i in -8..=8 {
                for k in -8..=8 {
                    at.push([
                        m(n.x) + i as f32 * 1.2,
                        m(n.crest) * 0.6 + 8.0,
                        m(n.z) + k as f32 * 1.2,
                    ]);
                }
            }
        }
    }
    // Over the boughs, from under the roof.
    for b in BOUGHS.iter() {
        for y in [70, 90, 110] {
            let Some((x, z, r)) = root::bough_at(b, y * 100) else {
                continue;
            };
            for k in 0..8 {
                let a = k as f32 / 8.0 * std::f32::consts::TAU;
                for out in [0.5, 0.95] {
                    at.push([
                        axis.0 + m(x) + a.cos() * m(r) * out,
                        y as f32 + 6.0,
                        axis.1 + m(z) + a.sin() * m(r) * out,
                    ]);
                }
            }
        }
    }
    // Beside and under the limbs, where one crosses another too.
    for l in LIMBS.iter() {
        for s in (0..=root::limb_length(l)).step_by(200) {
            let (p, q) = (root::limb_at(l, s), root::limb_at(l, s + 100));
            let (dx, dz) = ((q.x - p.x) as f32, (q.z - p.z) as f32);
            let len = dx.hypot(dz).max(1.0);
            for side in [-1.0, 0.0, 1.0] {
                let d = (m(p.half) + 0.45) * side;
                at.push([m(p.x) - dz / len * d, m(p.top) + 2.5, m(p.z) + dx / len * d]);
            }
        }
    }
    at
}

/// Over the hill's west and south faces, from where the third way up was
/// taken out: a grid a metre and a half apart, from 12 m over the land.
fn hill() -> Vec<[f32; 3]> {
    let land = sim::underfall::layout::land();
    let mut at = Vec::new();
    for i in 0..=46 {
        for k in 0..=56 {
            let (x, z) = (-200.0 + i as f32 * 1.5, 362.0 + k as f32 * 1.5);
            let y = f(land.height(fx(x), fx(z)));
            at.push([x, y + 12.0, z]);
        }
    }
    at
}

/// Every one of these that is a place a body can be, dropped: none held.
fn none_held(from: Vec<[f32; 3]>, least: usize, within: u32) {
    let mut w0 = World::arrive(
        [Class::Champion; 2],
        valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w0.monsters = [None; sim::monster::MAX_MONSTERS];
    w0.bred.on = false;
    let origin = w0.map_origin();
    let (mut tried, mut held, mut longest) = (0, Vec::new(), 0);
    for from in from {
        let at = V3::new(fx(from[0]), fx(from[1]), fx(from[2])).sub(origin);
        // Not a place a body can be: inside the wood, or already standing.
        let clear = w0.terrain().resolve(at, V3::ZERO, false);
        if f(clear.pos.sub(at).len()) > 0.02 || clear.grounded {
            continue;
        }
        let mut w = w0.clone();
        let p = &mut w.players[0];
        p.pos = at;
        p.grounded = false;
        p.fall_over = at.y;
        p.health = 1_000_000;
        tried += 1;
        let down = (0..within).find(|_| {
            w.advance([Input::default(); 2]);
            let p = &w.players[0];
            p.grounded || p.ledge.is_some() || water::afloat(p, &w.terrain())
        });
        longest = longest.max(down.unwrap_or(within));
        if down.is_none() {
            let q = w.players[0].pos.add(origin);
            held.push(format!(
                "from {from:?}: still in the air at ({:.1}, {:.1}, {:.1})",
                f(q.x),
                f(q.y),
                f(q.z)
            ));
        }
    }
    assert!(tried > least, "{tried}");
    eprintln!("{tried} drops, the longest {} s", longest / 60);
    assert!(
        held.is_empty(),
        "{} of {tried} held:\n{}",
        held.len(),
        held.join("\n")
    );
}

#[test]
fn a_body_dropped_round_the_trunk_is_held_nowhere() {
    none_held(drops(), 2000, WITHIN);
}

#[test]
fn a_body_dropped_on_the_hill_is_held_nowhere() {
    none_held(hill(), 2000, WITHIN_HILL);
}

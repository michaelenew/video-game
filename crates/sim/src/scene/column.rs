//! The column before the attack, a separate take on the same trail.
//! The Recruit starts last and comes up to the cart as the haulers stop.
//! The column is real movement and ordinary haul lines throughout.

use crate::{
    Fx, Input, V3, World,
    math::{atan2_turns, wide_flat_len},
    scene::{GUNNERS, RECRUIT},
    underfall::bowl::TRAIL,
};
fn point(i: usize) -> V3 {
    let (x, z) = TRAIL[i];
    V3::new(Fx::ratio(x, 100), Fx::ZERO, Fx::ratio(z, 100))
}
fn target(x: Fx) -> V3 {
    let mut i = 5;
    while i < 9 && point(i).x > x {
        i += 1;
    }
    point(i)
}
const BEND: usize = 7;
// Last marks for the recorded walk into the next take.
const FORMATION_Z: Fx = Fx::from_int(327);
const FORMATION_TOLERANCE: Fx = Fx::ratio(1, 4);
const CREW: [(i32, i32); 8] = [
    (-11, 2),
    (9, -5),
    (7, 5),
    (13, -5),
    (8, -3),
    (14, 4),
    (15, 2),
    (15, -2),
];
fn yaw(v: V3) -> Fx {
    atan2_turns(v.z, v.x)
}
/// The quarry enters in the next take. No stage creature or fight runs
/// beneath this one. All initial positions are on the upper map.
pub fn world() -> World {
    from(4)
}

/// Begin the recorded approach on the last bend. The longer trail
/// remains available to the original column replays.
pub fn approach() -> World {
    from(BEND)
}

pub(crate) fn at_bend(w: &World) -> bool {
    w.cart.pos.x == point(BEND).x
}

fn from(index: usize) -> World {
    let mut w = World::bowl_intro(crate::scene::SHOWN);
    w.bred.live[0] = crate::breed::world::Live::EMPTY;
    let land = w.terrain();
    let ground = |v: V3| {
        V3::new(
            v.x,
            land.floor_below(V3::new(v.x, Fx::from_int(500), v.z)),
            v.z,
        )
    };
    let start = ground(point(index));
    let facing = yaw(point(index + 1).sub(start));
    w.put_cart(start, facing);
    w.cart.hauling = GUNNERS.iter().fold(0, |mask, i| mask | 1 << i);
    for (i, p) in w.players.iter_mut().enumerate() {
        let (front, side) = CREW[i];
        p.pos = ground(
            w.cart
                .at(V3::new(Fx::from_int(front), Fx::ZERO, Fx::from_int(side))),
        );
        p.facing = V3::from_turns(facing);
        if let crate::class::Mechanic::Shadow(_) = p.mechanic {
            p.mechanic =
                crate::class::Mechanic::Shadow(crate::class::Shadow::attending(p.pos, p.facing));
        }
    }
    w
}
/// Steer the two haulers ahead of the sledge and follow its actual pace.
/// At the last bend, gather around the attack site.
pub fn hands(w: &World) -> [Input; 8] {
    let cart = w.cart.pos;
    let guide = target(cart.x.sub(Fx::from_int(14)));
    let way = V3::from_turns(yaw(guide.sub(cart)));
    let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
    std::array::from_fn(|i| {
        let (front, z) = CREW[i];
        // The bow sweeps through the inside of this bend. Round it
        // before joining the line. A direct approach clipped Dace's
        // legs through the rail for more than a second.
        let p = w.players[i].pos;
        let last = cart.x < Fx::from_int(-52);
        let ready = if i == GUNNERS[0] {
            w.players[RECRUIT].pos.x <= Fx::from_int(-86)
        } else if i == GUNNERS[1] {
            w.players[RECRUIT].pos.x <= Fx::from_int(-82)
        } else {
            i != RECRUIT
        };
        if last && ready {
            // As the Recruit catches up, take up the hauling lines
            // again and turn the nose towards the start of the hunt.
            let (front, side) = super::COLUMN[i];
            let goal = if i == super::DACE && p.x > Fx::from_int(-79) {
                V3::new(Fx::from_int(-81), Fx::ZERO, Fx::from_int(310))
            } else {
                V3::new(
                    Fx::from_int(-72).sub(front),
                    Fx::ZERO,
                    FORMATION_Z.sub(side),
                )
            };
            let d = goal.sub(p);
            let run = wide_flat_len(d) > FORMATION_TOLERANCE;
            return Input::looking_at(
                if run { Input::W } else { 0 },
                if run { yaw(d).raw() as u16 } else { 32768 },
                0,
            );
        }
        let at = if last {
            let (x, z) = if i == RECRUIT {
                (-96, 314)
            } else if i == GUNNERS[0] {
                (-77, 323)
            } else {
                (-77, 325)
            };
            V3::new(Fx::from_int(x), Fx::ZERO, Fx::from_int(z))
        } else {
            cart.add(way.scale(Fx::from_int(front)))
                .add(side.scale(Fx::from_int(z)))
        };
        let d = at.sub(w.players[i].pos);
        let run = wide_flat_len(d) > Fx::ratio(1, 2);
        Input::looking_at(
            if run { Input::W } else { 0 },
            yaw(if run { d } else { way }).raw() as u16,
            0,
        )
    })
}

/// Both the cart and the Recruit must reach the end of the march.
pub fn arrived(w: &World) -> bool {
    w.cart.there && w.cart.pos.x < Fx::from_int(-70) && w.players[RECRUIT].pos.x < Fx::from_int(-94)
}

/// The only Underfall start with this company, a cart and no tail.
pub(crate) fn is(w: &World) -> bool {
    w.arena == crate::underfall::START
        && w.cart.there
        && !w.bred.live[0].alive()
        && w.players.iter().map(|p| p.class).eq(crate::scene::CLASSES)
}

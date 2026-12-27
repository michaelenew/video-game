//! **The edge of a small map**, closed by a rule rather than by walls: a ring
//! just past where anybody walks, and whoever is out over it is set down
//! inside. The bowl over the pit (`underfall::bowl`) and the hunters' camp
//! (`harrow`) each have their own ring; this is the rule both use.

use crate::arena::Terrain;
use crate::fixed::Fx;
use crate::math::V3;
use crate::state::World;

/// A stretch of a ring: `(x, z, landing x, landing z)`, map centimetres.
/// Stretch `i` runs from point `i` to the next, and whoever goes out over it
/// comes down on its landing point.
pub type Stretch = (i32, i32, i32, i32);

/// How far over the landing point's ground its footing is looked for from.
const DROP_IN: Fx = Fx::from_int(2);

/// Is the map point past `ring`? Then where to set it down: the landing point
/// of the nearest stretch. Nothing in `well_inside` (`(x0, z0, x1, z1)`, a
/// box well inside the ring) is asked any further.
pub fn past(ring: &[Stretch], well_inside: (i32, i32, i32, i32), at: V3) -> Option<(Fx, Fx)> {
    let whole = |v: Fx| (i64::from(v.raw()) * 100) >> 16;
    let (x, z) = (whole(at.x), whole(at.z));
    let (x0, z0, x1, z1) = well_inside;
    if x > i64::from(x0) && x < i64::from(x1) && z > i64::from(z0) && z < i64::from(z1) {
        return None;
    }
    let (mut inside, mut nearest, mut stretch) = (false, i64::MAX, 0);
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (ax, az) = (i64::from(a.0), i64::from(a.1));
        let (dx, dz) = (i64::from(b.0) - ax, i64::from(b.1) - az);
        let (px, pz) = (x - ax, z - az);
        // The crossing count: does the stretch pass the point's line of `z`
        // to the east of it?
        if (pz < 0) != (pz < dz) && (px * dz < pz * dx) == (dz > 0) {
            inside = !inside;
        }
        let length = (dx * dx + dz * dz).max(1);
        let along = (px * dx + pz * dz).clamp(0, length);
        let (ox, oz) = (px - dx * along / length, pz - dz * along / length);
        if ox * ox + oz * oz < nearest {
            (nearest, stretch) = (ox * ox + oz * oz, i);
        }
    }
    let (_, _, lx, lz) = ring[stretch];
    let cm = |v: i32| Fx::ratio(v, 100);
    (!inside).then(|| (cm(lx), cm(lz)))
}

/// **Set down whoever is past the edge**: a fighter `past` answers for (asked
/// with its place on the map), and whom `there` says this edge is for, is
/// stood on the landing point, still, as a course stands a fall on its gate --
/// but with the health and the kit they had.
pub(crate) fn hold(
    w: &mut World,
    past: fn(V3) -> Option<(Fx, Fx)>,
    there: fn(&Terrain, V3) -> bool,
) {
    let origin = w.map_origin();
    for i in 0..w.present() {
        let was = w.players[i];
        // The place first: nearly every frame it says no, and the ground is
        // not asked for at all.
        let Some((x, z)) = past(was.pos.add(origin)) else {
            continue;
        };
        let ground = w.terrain();
        if was.health <= 0 || !there(&ground, was.pos) {
            continue;
        }
        let mut stand = V3::new(x.sub(origin.x), was.pos.y, z.sub(origin.z));
        // Asked from the body's own height, so the land that answers there
        // is the one answering for them now.
        stand.y = ground.relief_at(stand);
        stand.y = ground.floor_below(V3::new(stand.x, stand.y.add(DROP_IN), stand.z));
        w.stand_afresh(i, stand, was.facing);
        let p = &mut w.players[i];
        p.falling_from(stand.y);
        (p.health, p.grey, p.kit) = (was.health, was.grey, was.kit);
    }
}

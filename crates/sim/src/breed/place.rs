//! **What a body asks of the place it is in** (generator A3, A4, A6).
//!
//! A bred body is stepped by [`super::actor::Actor`] on a flat floor and
//! knows nothing of the ground. A swimmer has to know where there is water
//! and how deep, a clinger where the roof and the walls are, a ball which
//! way is down. This is the one narrow set of questions it asks, so the actor
//! can be run on the real map ([`crate::arena::Terrain`], which answers them
//! as the rest of the simulation reads the ground) and, in a test, on a
//! place made of three lines. Nothing here allocates.
//!
//! Every answer is in the place's coordinates, metres.

use crate::arena::{Material, Terrain};
use crate::fixed::Fx;
use crate::math::V3;

/// The questions.
pub trait Place {
    /// The height of the floor at a point.
    fn floor(&self, x: Fx, z: Fx) -> Fx;

    /// **What there is to stand on at a point, as high as `ceiling`**: the floor
    /// and any solid's top on it that is no higher than `ceiling` (a low bank, a
    /// step, a sill -- `floor` is the land's own and does not know them). A
    /// place with nothing on its floor answers `floor`, the default. What a
    /// swarm's members stand over, so none is inside a bank.
    fn top(&self, x: Fx, z: Fx, _ceiling: Fx) -> Fx {
        self.floor(x, z)
    }

    /// **Is a point inside a solid?** Over a solid's footprint, its own shape,
    /// and between its bottom and its top. A place with nothing in it answers no,
    /// the default. What a swarm's member asks of where it was put, since a
    /// sector's three lines pass either side of a corner.
    fn buried(&self, _at: V3) -> bool {
        false
    }

    /// The depth of the water over the floor there, or `None` where it is
    /// dry.
    fn water(&self, x: Fx, z: Fx) -> Option<Fx>;

    /// The underside of the roof over a point, if there is one to hang
    /// from.
    fn roof(&self, x: Fx, z: Fx) -> Option<Fx>;

    /// How much of a wall stands behind a body at `at`, against a face
    /// looking along `normal`, over `height` metres (see
    /// [`Terrain::wall_face`]): the height of face there is to hold to.
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx;

    /// **Can something at `from` see `to`?** Nothing solid between them and
    /// no smoke ([`crate::aim::terrain_sight`]). A place with nothing in it
    /// answers yes, the default.
    fn clear(&self, _from: V3, _to: V3) -> bool {
        true
    }

    /// **How far a thing thrown from `from` along `dir` flies before
    /// something solid stops it**, up to `reach` ([`crate::aim::room_along`]
    /// on the map): what a spit asks of its lane (generator C2). A place
    /// with nothing in it answers `reach`, the default.
    fn room(&self, _from: V3, _dir: V3, reach: Fx) -> Fx {
        reach
    }

    /// **How much light there is at a point**, nought (black) to one
    /// (daylight): what a creature that sees by it, or shuns it, asks
    /// (generator B1, B6). A place that says nothing is daylight.
    fn light(&self, _x: Fx, _z: Fx) -> Fx {
        Fx::ONE
    }

    /// The slope of the floor: how much it rises for a metre east and a
    /// metre south, from a half-metre either side of the point.
    fn slope(&self, x: Fx, z: Fx) -> (Fx, Fx) {
        let e = Fx::ratio(1, 2);
        let gx = self.floor(x.add(e), z).sub(self.floor(x.sub(e), z));
        let gz = self.floor(x, z.add(e)).sub(self.floor(x, z.sub(e)));
        (gx, gz)
    }
}

impl Place for Terrain {
    fn floor(&self, x: Fx, z: Fx) -> Fx {
        self.relief_at(x, z)
    }

    fn top(&self, x: Fx, z: Fx, ceiling: Fx) -> Fx {
        self.floor_below(V3::new(x, ceiling, z))
    }

    fn buried(&self, at: V3) -> bool {
        self.near(at, at).any(|s| {
            s.over(at.x, at.z, Fx::ZERO) && at.y > s.min.y && at.y < s.max.y && !self.hangs(&s)
        })
    }

    fn water(&self, x: Fx, z: Fx) -> Option<Fx> {
        // The map says that the floor there is water, not how deep: a place
        // is a ford, a pool, a shallow, and its depth is one number.
        (Terrain::floor_at(self, x, z) == Material::Water).then(crate::tuning::breed_water_depth)
    }

    fn roof(&self, x: Fx, z: Fx) -> Option<Fx> {
        self.ceiling_over(x, z, self.relief_at(x, z))
    }

    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.wall_face(at, normal, Fx::ratio(1, 4), height, Fx::ratio(1, 2))
    }

    fn clear(&self, from: V3, to: V3) -> bool {
        crate::aim::terrain_sight(from, to, self)
    }

    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        crate::aim::room_along(from, dir, reach, self)
    }

    /// **A stub, and honest about it**: the map has no light yet -- no sun,
    /// no night, no lamp, no glow (C1 waits on all of them). What it does
    /// have is a roof, and under one it is dark, [`crate::tuning::breed_gloom`];
    /// anywhere else it is daylight. **The Underfall is all under one**: its
    /// lid is ninety metres up, which the roof query (a hanging solid over
    /// the floor in a tile's reach) does not find, so the basin read as
    /// daylight and every creature that sees by the dark was blind in it. The
    /// holes in the lid that daylight comes down, and the crystals' own
    /// light, are not modelled. Whoever gives the map its light replaces this
    /// one function.
    fn light(&self, x: Fx, z: Fx) -> Fx {
        if crate::underfall::is(self.arena.id) || self.roof(x, z).is_some() {
            crate::tuning::breed_gloom()
        } else {
            Fx::ONE
        }
    }
}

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

use crate::arena::Terrain;
use crate::arena::{Material, Terrain as T};
use crate::fixed::Fx;
use crate::math::V3;

/// The questions.
pub trait Place {
    /// The height of the floor at a point.
    fn floor(&self, x: Fx, z: Fx) -> Fx;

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

    fn water(&self, x: Fx, z: Fx) -> Option<Fx> {
        // The map says that the floor there is water, not how deep: a place
        // is a ford, a pool, a shallow, and its depth is one number.
        (T::floor_at(self, x, z) == Material::Water).then(crate::tuning::breed_water_depth)
    }

    fn roof(&self, x: Fx, z: Fx) -> Option<Fx> {
        self.ceiling_over(x, z, self.relief_at(x, z))
    }

    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.wall_face(at, normal, Fx::ratio(1, 4), height, Fx::ratio(1, 2))
    }
}

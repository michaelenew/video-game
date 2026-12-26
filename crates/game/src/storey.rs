//! **Which of the Underfall's two storeys is drawn.** The pit and the bowl
//! over it are one map that never shows both at once except through the two
//! holes, and this is the one place that says which: from the height of the
//! drawn eye, written once a frame ([`write`]). Everything that belongs to one
//! storey asks [`Storey`]; nothing else tests a height.
//!
//! "Hidden" here means not drawn and not worked on. What is streamed for the
//! pit hangs from its own child of the map's root (`stream`), so it is hidden
//! by one visibility and waits, undrawn and not built further, for the eye to
//! go back down.

use bevy::prelude::*;
use sim::arena::{Material, Solid};
use sim::atlas::Atlas;
use sim::underfall::bowl;

/// The dividing height, the world's metres: the bowl's land answers from it
/// up (`sim::underfall::bowl::ABOVE`).
const DIVIDE: f32 = bowl::ABOVE as f32 / 100.0;
/// The height of the bowl's floor: what `up` is measured from in its drawing.
pub const FLOOR: f32 = bowl::DATUM as f32 / 100.0;
/// How near a hole's middle (flat, metres) the eye must be for what is past
/// it to be drawn.
const HOLE_SEEN: f32 = 260.0;

/// The storey the eye is in. The pit, everywhere but over the bowl.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Storey {
    bowl: bool,
}

impl Storey {
    /// The eye is over the bowl: the pit and all that is in it is hidden.
    pub fn bowl(self) -> bool {
        self.bowl
    }

    /// Is a place of this arena lit by its holes, as seen from here? Never
    /// from the bowl, which is under the sky.
    pub fn roofed(self, arena: sim::arena::ArenaId) -> bool {
        !self.bowl && look::cave::roofed(arena)
    }

    /// The sky over an arena as seen from here.
    pub fn sky(self, arena: sim::arena::ArenaId) -> look::Sky {
        if self.bowl {
            look::skies::bowl()
        } else {
            look::skies::of(arena)
        }
    }

    /// **The dome over an arena**, `sky` its air's: over the Underfall it is
    /// the day's from both storeys, since the pit sees it only through the
    /// holes, and it is the same sky the bowl has. The distances stay the
    /// air's.
    pub fn dome(self, arena: sim::arena::ArenaId, sky: &look::Sky) -> (look::Sky, Option<Vec3>) {
        if !sim::underfall::is(arena) {
            return (*sky, None);
        }
        let day = look::skies::bowl().resolved();
        (
            look::Sky {
                reach: sky.reach,
                fog_from: sky.fog_from,
                ..day
            },
            Some(Vec3::from(look::skies::BOWL_SUN)),
        )
    }

    /// What fills the shadows: the palette's own, but in the bowl.
    pub fn shade(self, arena: sim::arena::ArenaId, sky_shade: [f32; 3]) -> [f32; 3] {
        if self.bowl {
            look::skies::BOWL_SHADE
        } else {
            crate::cave::shade(self.roofed(arena), sky_shade)
        }
    }

    /// Where an arena's key light stands as seen from here.
    pub fn sun(self, arena: sim::arena::ArenaId) -> Vec3 {
        if self.bowl {
            Vec3::from(look::skies::BOWL_SUN)
        } else {
            crate::arenas::key(arena)
        }
    }
}

/// A height in `sim`'s centimetres.
fn cm(v: i32) -> sim::Fx {
    sim::Fx::ratio(v, 100)
}

/// **Is a box one of the upper storey's?** Everything of the bowl, down to
/// the ground it keeps round the holes, stands from `bowl::UNDER` up.
pub fn upper_box(s: &Solid) -> bool {
    s.min.y.raw() >= cm(bowl::UNDER).raw()
}

/// One of the boxes that carry the grass where the bowl's land is absent
/// (`bowl::cover`): drawn as that grass (`bowl_ground`), never as itself.
pub fn carrier(s: &Solid) -> bool {
    s.material == Material::Rock && s.min.y.raw() == cm(bowl::UNDER).raw()
}

/// The bowl's height at a map point, the holes or no.
pub fn upper_height(atlas: &Atlas, x: f32, z: f32) -> f32 {
    let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
    atlas.upper.as_ref().map_or(0.0, |u| {
        u.land.height(fx(x), fx(z)).add(u.at).to_f32_for_render()
    })
}

/// **The hole the eye is near enough to see through**, its middle on the map:
/// the nearer of the two, if within [`HOLE_SEEN`].
pub fn window(eye: Vec3) -> Option<Vec2> {
    let at = Vec2::new(eye.x, eye.z);
    look::lightwell::holes()
        .into_iter()
        .map(|h| {
            h.outline
                .iter()
                .map(|&[x, z]| Vec2::new(x, z))
                .sum::<Vec2>()
                / h.outline.len() as f32
        })
        .map(|mid| (mid.distance(at), mid))
        .filter(|&(d, _)| d < HOLE_SEEN)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, mid)| mid)
}

/// Say which storey the eye is in, after the camera has been put where the
/// picture is taken from.
pub fn write(
    sim: Res<crate::Sim>,
    camera: Query<&Transform, With<crate::MainCamera>>,
    mut storey: ResMut<Storey>,
) {
    let Ok(eye) = camera.single() else {
        return;
    };
    let bowl = sim::underfall::is(sim.cur.arena)
        && sim.cur.valley.on
        && sim::atlas::of(sim.cur.arena).upper.is_some()
        && eye.translation.y > DIVIDE;
    storey.set_if_neq(Storey { bowl });
}

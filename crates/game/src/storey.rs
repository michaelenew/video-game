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
use sim::atlas::Atlas;

/// The dividing height, in the world's metres. Over it the bowl, under it the
/// pit. Engine will name this in `sim` when it joins the two storeys: take it
/// from there then.
const DIVIDE: f32 = 160.0;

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

/// Is the bowl's land the land of this map? Until Engine joins the two
/// storeys, only when the sim is switched to stand the bowl alone.
pub fn bowl_land(atlas: &Atlas) -> bool {
    sim::underfall::bowl::BOWL_ALONE && crate::cover::is_underfall(atlas)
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
        && bowl_land(sim::atlas::of(sim.cur.arena))
        && eye.translation.y > DIVIDE;
    storey.set_if_neq(Storey { bowl });
}

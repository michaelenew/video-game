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

/// **How far either side of the dividing height the day comes up**, metres:
/// light, air and sky go from the pit's to the bowl's over twice this as the
/// eye climbs through a hole, while what is drawn changes at the middle.
const FADE: f32 = 8.0;
/// **How high up a climb the bowl's land begins to be built**, metres, and how
/// far back down before it is let go. Built a few tiles a frame (`stream`),
/// the cliffs round the bowl come last, and begun only at [`DIVIDE`] they came
/// seconds after the climber stood on the grass: trees hung in an empty sky.
const COMING: (f32, f32) = (110.0, 100.0);
/// The steps of that change, so that nothing is written every frame.
const STEPS: f32 = 48.0;

/// The storey the eye is in. The pit, everywhere but over the bowl.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Storey {
    bowl: bool,
    /// The eye is in the bowl, or high enough under it to be on the way.
    coming: bool,
    /// How far into the day the eye is, in [`STEPS`]ths.
    day: u8,
}

impl Storey {
    /// The eye is over the bowl: the pit and all that is in it is hidden.
    pub fn bowl(self) -> bool {
        self.bowl
    }

    /// Whether the bowl's land is wanted: in the bowl, or on the way up to it.
    pub fn coming(self) -> bool {
        self.coming
    }

    /// How much of the light and air is the day's, 0 in the pit to 1 in
    /// the bowl.
    pub fn day(self) -> f32 {
        f32::from(self.day) / STEPS
    }

    /// Is a place of this arena lit by its holes, as seen from here? Never
    /// from the bowl, which is under the sky.
    pub fn roofed(self, arena: sim::arena::ArenaId) -> bool {
        !self.bowl && look::cave::roofed(arena)
    }

    /// The sky over an arena as seen from here.
    pub fn sky(self, arena: sim::arena::ArenaId) -> look::Sky {
        match self.day {
            0 => look::skies::of(arena),
            _ => look::skies::of(arena).toward(look::skies::bowl(), self.day()),
        }
    }

    /// The air the fog and the clear colour are of, `sky` the sky here:
    /// under a roof the cave's, going over to the day's on the way out.
    pub fn air(self, arena: sim::arena::ArenaId, sky: &look::Sky) -> look::Sky {
        match self.day {
            0 => look::cave::air(arena, sky),
            _ => look::cave::air(arena, &look::skies::of(arena))
                .toward(look::skies::bowl(), self.day()),
        }
    }

    /// How open the sky is over the eye, for the day's own lamps: all of it
    /// anywhere without a roof.
    pub fn open(self, arena: sim::arena::ArenaId) -> f32 {
        if look::cave::roofed(arena) {
            self.day()
        } else {
            1.0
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

    /// What fills the shadows: the palette's own, but in the bowl, and in the
    /// camp under the wall, which has the bowl's day.
    pub fn shade(self, arena: sim::arena::ArenaId, sky_shade: [f32; 3]) -> [f32; 3] {
        if sim::harrow::is(arena) {
            return look::skies::BOWL_SHADE;
        }
        let here = crate::cave::shade(look::cave::roofed(arena), sky_shade);
        match self.day {
            0 => crate::cave::shade(self.roofed(arena), sky_shade),
            _ => look::tint::mix(here, look::skies::BOWL_SHADE, self.day()),
        }
    }

    /// Where an arena's key light stands as seen from here.
    pub fn sun(self, arena: sim::arena::ArenaId) -> Vec3 {
        crate::arenas::key(arena).lerp(Vec3::from(look::skies::BOWL_SUN), self.day())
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

/// How far past the crest of the ridges the bowl's land is drawn, metres:
/// their backs, for whoever looks through a low place in them.
const PAST_CREST: f32 = 160.0;

/// **Is a map point in the bowl, or on the ridges round it?** Past them its
/// land goes on for ever and is never seen, and it was four fifths of what
/// was built, a piece a frame, before the last of the cliffs.
pub fn in_bowl(at: Vec2) -> bool {
    let crest = |i: usize| {
        let (x, z, _) = bowl::CREST[i % bowl::CREST.len()];
        Vec2::new(x as f32, z as f32) / 100.0
    };
    // Most of what is asked about is a long way out.
    const BOUNDS: [i32; 4] = {
        let (mut b, mut i) = ([i32::MAX, i32::MAX, i32::MIN, i32::MIN], 0);
        while i < bowl::CREST.len() {
            let (x, z, _) = bowl::CREST[i];
            if x < b[0] {
                b[0] = x;
            }
            if z < b[1] {
                b[1] = z;
            }
            if x > b[2] {
                b[2] = x;
            }
            if z > b[3] {
                b[3] = z;
            }
            i += 1;
        }
        b
    };
    let [x0, z0, x1, z1] = BOUNDS.map(|v| v as f32 / 100.0);
    if at.x < x0 - PAST_CREST
        || at.x > x1 + PAST_CREST
        || at.y < z0 - PAST_CREST
        || at.y > z1 + PAST_CREST
    {
        return false;
    }
    let mut inside = false;
    for i in 0..bowl::CREST.len() {
        let (a, b) = (crest(i), crest(i + 1));
        let along = ((at - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        if at.distance(a + (b - a) * along) < PAST_CREST {
            return true;
        }
        if (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

/// On the last jumps the camera can bob into daylight and back even
/// though the rider hasn't left the pit. Let the final slab carry that
/// boundary up with it. A cart or a free view has no lit checkpoint.
fn climbing_eye(y: f32, feet: sim::V3, lit: u8, lifts: &sim::catch::Lifts) -> f32 {
    use sim::underfall::seam;
    if lit == 0 || !seam::over(feet) || feet.y.to_f32_for_render() >= DIVIDE + FADE {
        return y;
    }
    let last = seam::slab_drift(seam::SLABS.len() - 1);
    let top = last.solid.max.y.add(last.ridden_offset(lifts).y);
    y.min(top.to_f32_for_render())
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
    let under = sim::underfall::is(sim.cur.arena)
        && sim.cur.valley.on
        && sim::atlas::of(sim.cur.arena).upper.is_some();
    let mut y = eye.translation.y;
    if under {
        let rider = &sim.cur.players[sim.local_player()];
        y = climbing_eye(
            y,
            rider.pos.add(sim.cur.map_origin()),
            rider.lit,
            &sim.cur.lifts,
        );
    }
    let bowl = under && y > DIVIDE;
    let t = ((y - DIVIDE + FADE) / (2.0 * FADE)).clamp(0.0, 1.0);
    let day = if under {
        (t * t * (3.0 - 2.0 * t) * STEPS).round() as u8
    } else {
        0
    };
    let coming = under && coming(storey.coming, y);
    storey.set_if_neq(Storey { bowl, coming, day });
}

/// Is an eye at `y` on the way up to the bowl, given whether it was.
fn coming(was: bool, y: f32) -> bool {
    y > if was { COMING.1 } else { COMING.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_jump_stays_in_the_pit_until_the_lift_rises() {
        use sim::underfall::seam;
        let mut lifts = [0; sim::catch::LIFTS];
        let feet = seam::RESTS.last().unwrap().middle();
        let high = DIVIDE + 4.0;
        assert!(climbing_eye(high, feet, 1, &lifts) < DIVIDE);
        assert_eq!(climbing_eye(high, feet, 0, &lifts), high);
        lifts[seam::SLABS.len() - 1] = u16::MAX;
        assert_eq!(climbing_eye(high, feet, 1, &lifts), high);
    }

    #[test]
    fn the_bowl_ends_past_its_crest() {
        for (x, z) in bowl::FOOT {
            assert!(in_bowl(Vec2::new(x as f32, z as f32) / 100.0));
        }
        assert!(in_bowl(Vec2::new(-111.0, 300.0)));
        assert!(in_bowl(Vec2::new(-600.0, 565.0) - Vec2::X * 100.0));
        assert!(!in_bowl(Vec2::new(-600.0, 565.0) - Vec2::X * 200.0));
        assert!(!in_bowl(Vec2::new(0.0, 1300.0)));
    }

    /// The bowl's land is begun well before the storey changes, and a climber
    /// who hangs about that height does not have it built and dropped by turns.
    #[test]
    fn the_bowl_is_begun_before_it_is_seen() {
        const { assert!(COMING.0 + 30.0 < DIVIDE && COMING.1 < COMING.0) };
        assert!(!coming(false, COMING.0 - 1.0));
        assert!(coming(false, COMING.0 + 1.0));
        assert!(coming(true, COMING.0 - 1.0));
        assert!(!coming(true, COMING.1 - 1.0));
        assert!(coming(true, DIVIDE + 1.0));
    }
}

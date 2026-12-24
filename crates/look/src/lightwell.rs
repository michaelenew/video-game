//! **Where the sun gets through a hole in a roof**, as a pure function: a
//! rent in the Underfall's Shelf (the outline `sim::underfall::rent::OUTLINE`)
//! and the direction of the sun give the patch of lake that is lit, in the
//! rent's own shape, and how strongly each part of it is.
//!
//! The renderer draws that patch as lit water and as a faint shaft of
//! lit haze above it (`game::lightwell`); it decides nothing
//! about where it goes. A ray down to the floor must pass through the rent
//! at the roof's underside **and** at its top, so the lit ground is the
//! rent's outline slid toward the sun's shadow by the roof's height and
//! clipped by its thickness: a thick lid leaves less. [`margin`] is that
//! for one point; [`patch`] is the rectangle that holds all of it.

/// Where the lit ground is drawn from: the basin's floor under the rent, in
/// metres over the lake.
pub const FLOOR: f32 = 1.0;
/// What the sun adds where it gets through: the patch of ground, as a share
/// of its colour, and the haze above it. Light is added to the picture
/// rather than laid over it (`game::lightwell`), so these are small.
/// The pool under the fall's hole, the one the eye is meant to find first
/// (`docs/world/fallgoal`): brighter than the new hole's, against it.
pub const PATCH_GAIN_FALL: f32 = 2.2;
/// The new hole's pool, where the fighter wakes: calmer than it was (0.36), so it reads as
/// daylight lying on the ground and not as a lamp (`docs/world/fallgoal`).
pub const PATCH_GAIN_NEW: f32 = 0.08;
/// How far the new hole's pool is turned from the lake's lit water toward the fall's pale
/// daylight ([`FALL_DAYLIGHT`]): it is the same sky.
pub const NEW_DAYLIGHT_SHARE: f32 = 0.6;
/// The new hole's pool fades over this many metres in from its edge (the fall's is [`FEATHER`]).
pub const FEATHER_NEW: f32 = 45.0;
pub const SHAFT_GAIN: f32 = 1.5;

/// **The new hole's pool colour**: the lake's lit water pulled toward the fall's daylight.
pub fn new_pool(lit_water: [f32; 3]) -> [f32; 3] {
    let s = NEW_DAYLIGHT_SHARE;
    [0, 1, 2].map(|i| (lit_water[i] * (1.0 - s) + FALL_DAYLIGHT[i] * s).clamp(0.0, 1.0))
}
/// **Daylight through the fall's hole**: pale and warm, a cream gold, against
/// the crystals' cool cyan. Its pool and its shaft are drawn in it, so the
/// fall's own light is the one warm thing under the roof.
pub const FALL_DAYLIGHT: [f32; 3] = [1.0, 0.95, 0.80];
/// How far in from its edge the lit ground fades, in metres: a pool of light
/// has no edge to stand on.
pub const FEATHER: f32 = 30.0;

/// Where the Underfall's first frame is seen from: the Lip's spawn, in map
/// metres. The haze on the lid is worked out from here.
pub const EYE: [f32; 3] = [-3.0, 127.5, 17.0];
/// How thick the air over the basin is, per metre: a thing 450 m off is
/// four-tenths of the way to the horizon's colour, one 1 km off two-thirds.
/// (It was 0.0008, and a stranger shown the first frame put the lid tens of
/// metres up: three-tenths at 450 m is not air to look through, docs/world/lip.)
pub const HAZE_PER_M: f32 = 0.0012;
/// The roofed Underfall's mist gives way to an eye: gone with the eye this
/// near a card, metres,
pub const VEIL_GONE: f32 = 15.0;
/// and all of it from here.
pub const VEIL_FULL: f32 = 50.0;
/// Its colour is this share of the day's white, so that it lies on the water
/// behind it without outshining it.
pub const VEIL_SHADE: f32 = 0.92;

/// How much of a card of mist is drawn with the eye `near` metres from it.
pub fn veil(near: f32) -> f32 {
    let k = ((near - VEIL_GONE) / (VEIL_FULL - VEIL_GONE)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// How much of the colour of the mist at a fall's foot stays when it is seen
/// through, at the heart of a puff: mist is a veil, not a body, so even its
/// thickest part lets the fall behind it show.
pub const MIST_GAIN: f32 = 0.42;
/// The roofed Underfall's, lower, so the fall shows through it. It was 0.24
/// before the fall's daylight came back (`docs/world/fallgoal`).
pub const MIST_GAIN_CAVE: f32 = 0.2;
/// The spray at a fall's foot under the roof is lit by the daylight down its
/// hole: its puffs are pulled this far toward [`MIST_DAYLIGHT`].
pub const MIST_DAYLIGHT_SHARE: f32 = 0.5;
/// The colour the daylight makes of spray: a warm white.
pub const MIST_DAYLIGHT: [f32; 3] = [1.0, 0.96, 0.84];

/// **A puff of spray at a fall's foot, under the roof**: its colour pulled
/// toward the warm white the daylight makes of it ([`MIST_DAYLIGHT`]). Never
/// above one.
pub fn mist_by_day(puff: [f32; 3]) -> [f32; 3] {
    let s = MIST_DAYLIGHT_SHARE;
    [0, 1, 2].map(|i| (puff[i] * (1.0 - s) + MIST_DAYLIGHT[i] * s).clamp(0.0, 1.0))
}

/// **How much of the horizon's colour a thing `distance` metres off has
/// taken on**, 0..0.85: aerial perspective, which says how far off the lid
/// is. The flat fog of a far sky begins three-quarters of the way out, so
/// it never reaches the lid; this is laid into the lid's own colours from
/// the spawn's eye (`EYE`), which is the one place it is meant to be seen
/// from.
pub fn haze(distance: f32) -> f32 {
    (1.0 - (-distance.max(0.0) * HAZE_PER_M).exp()).min(0.85)
}

/// **A hole in the roof**: the outline daylight comes through (`x`, `z` in map
/// metres), the way the light travels down it (`to_sun`, pointing toward the
/// sun), and the lowest ground it reaches. The roof's two holes and nothing
/// else (the owner, 2026-12-16): `sim::underfall::rent` says where they are.
#[derive(Clone, Debug)]
pub struct Hole {
    pub outline: Vec<[f32; 2]>,
    pub to_sun: [f32; 3],
    pub floor: f32,
    /// How bright the shaft of haze under it is, against [`SHAFT_GAIN`]: the
    /// new hole is a room the fighters stand inside, not a column seen from
    /// outside, so its shaft is held low enough not to wash the picture.
    pub shaft: f32,
    /// How much of the shaft is held at the lid rather than the floor: 0 is as
    /// it always was (thickest low down, at the pool), 1 is brightest where the
    /// day enters and gone by the pool. The fall's shaft is held high, so that
    /// it is a beam out of the lid and not a haze over the cliff behind the
    /// water (`docs/world/fallgoal`, the foot).
    pub high: f32,
}

/// Where the daylight down the new hole comes from: behind the Lip's
/// spawn, so the pool of light is thrown out toward the bank, 0.9 m for each
/// metre it falls, where the fights are (the old rent's own sun, which put its
/// pool on the lake).
pub const TO_SUN_NEW: [f32; 3] = [0.0, 14.0, -12.6];
/// How much of a cloud card's colour is laid over the sky at its middle.
pub const CLOUD_GAIN: f32 = 0.8;
/// The fall's hole's shaft, as a share of [`SHAFT_GAIN`]. It was 0.22, cut to
/// a fifth because a haze laid over the water hid it; it is back up, in the
/// pale daylight colour, and kept beside and behind the sheet so the water
/// still reads (`docs/world/fallgoal`).
pub const SHAFT_FALL: f32 = 1.0;
/// How much of the fall's shaft is held at the lid ([`Hole::high`]).
pub const SHAFT_HIGH_FALL: f32 = 0.9;
/// **The spot light down each hole**, for what moves, as a share of
/// `cave::DAYLIGHT_LUX`: the new hole's is held low and its edge made soft (the pool where the
/// fighter wakes is daylight on the ground, not a lamp), the fall's is raised.
pub const SPOT_NEW: f32 = 0.2;
pub const SPOT_FALL: f32 = 2.2;
/// How far in the new hole's spot's cone the light is full: a share of its angle (the fall's is
/// 0.55). A small share is a long, soft edge.
pub const SPOT_INNER_NEW: f32 = 0.2;

/// **The glint on the lake**, from the great fall's foot toward the Lip
/// (`game::lightwell::glint`): not rays but flecks, [`GLINT_COUNT`] short soft dashes
/// scattered along a fan of loose lanes, each flashing and going out on its own beat
/// (`GLINT_RATE`, flashes a second, on the simulation's frame). `GLINT_GAIN` is the
/// brightest, `GLINT_LENGTH` how many metres the path runs, `GLINT_FADE` how fast it thins
/// with distance from the fall (an exponent), `GLINT_SPREAD` how far the lanes fan out by the
/// end (metres), and `GLINT_SIZE` a dash's half length: at the fall, and the metres it gains
/// by the far end, so it stays a speck the eye can find.
pub const GLINT_GAIN: f32 = 3.5;
pub const GLINT_COUNT: u32 = 240;
pub const GLINT_LENGTH: f32 = 330.0;
pub const GLINT_FADE: f32 = 0.9;
pub const GLINT_SPREAD: f32 = 40.0;
pub const GLINT_SIZE: [f32; 2] = [0.9, 5.0];
pub const GLINT_RATE: [f32; 2] = [0.12, 0.5];
/// A dash is drawn on the screen, not on the water (a flat one has no height at a low angle):
/// at least `GLINT_PX` pixels long, and `GLINT_THIN` as thick as it is long.
pub const GLINT_PX: f32 = 6.0;
pub const GLINT_THIN: f32 = 0.28;

/// **The shaft is air**: how hard a beam fades as its face turns edge-on to the eye
/// (an exponent on the cosine between them: nothing at the
/// silhouette and full where the face is square on, and the higher it is the wider
/// the soft side), the share of its brightness left
/// between the beams (`BEAM_GAP`), and the three wavelengths the beams are laid in round
/// its outline, in metres (`BEAM_WAVES`): broad shafts, and finer ones across them.
pub const BEAM_EDGE: f32 = 2.6;
pub const BEAM_GAP: f32 = 0.25;
pub const BEAM_WAVES: [f32; 3] = [34.0, 19.0, 11.0];
/// How many points the shaft's own outline has, and how far along it a point is
/// averaged with its neighbours ([`rounded`]: the spread of the weights, as a share
/// of the way round). The hole is torn; the light below it is not: a tenth of the way
/// round takes every tooth off and leaves the hole's broad shape.
pub const BEAM_POINTS: usize = 64;
pub const BEAM_ROUND: f32 = 0.09;
/// Over how many metres a beam fades out in front of anything solid it runs into,
/// so that no rock cuts a line across it.
pub const BEAM_SOFT: f32 = 14.0;
/// Over how many metres from the eye a beam's wall fades in, so passing through
/// it is not passing through a sheet.
pub const BEAM_NEAR: f32 = 8.0;
/// The share of a beam's height at its top over which it fades out, under the lid:
/// its rim is never a line across the sky in the hole.
pub const BEAM_TOP: f32 = 0.12;

/// **An outline with its teeth taken off**: `points` points evenly spaced along
/// `outline`, each the Gaussian-weighted mean of those round it (`spread`, a share
/// of the way round). What the shaft of light is built round: the torn hole's broad
/// shape, with no corner in it.
pub fn rounded(outline: &[[f32; 2]], points: usize, spread: f32) -> Vec<[f32; 2]> {
    let n = outline.len();
    let edge = |i: usize| {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        (b[0] - a[0]).hypot(b[1] - a[1])
    };
    let round: f32 = (0..n).map(edge).sum();
    // Evenly spaced along it.
    let mut even = Vec::with_capacity(points);
    let (mut i, mut before) = (0usize, 0.0f32);
    for k in 0..points {
        let at = round * k as f32 / points as f32;
        while before + edge(i) < at && i + 1 < n {
            before += edge(i);
            i += 1;
        }
        let t = ((at - before) / edge(i).max(1e-6)).clamp(0.0, 1.0);
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        even.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
    let sigma = (spread * points as f32).max(0.5);
    let reach = (sigma * 3.0).ceil() as i32;
    (0..points)
        .map(|k| {
            let (mut sum, mut all) = ([0.0f32; 2], 0.0f32);
            for d in -reach..=reach {
                let w = (-0.5 * (d as f32 / sigma).powi(2)).exp();
                let p = even[(k as i32 + d).rem_euclid(points as i32) as usize];
                sum = [sum[0] + p[0] * w, sum[1] + p[1] * w];
                all += w;
            }
            [sum[0] / all, sum[1] / all]
        })
        .collect()
}

/// The new hole's shaft, as a share of [`SHAFT_GAIN`].
pub const SHAFT_NEW: f32 = 0.06;
/// And down the fall's hole: steeper, so the pool lies under the hole and the
/// water falling through it, not out past the fall. Its z is negative, so the
/// light's slide (the rent carried down to the floor) runs toward +z: the
/// shaft and its pool come down **behind** the falling sheet, not over its face
/// (`docs/world/fallgoal`; +6 put them in front, over the water).
pub const TO_SUN_FALL: [f32; 3] = [0.0, 24.0, -6.0];

fn pts(poly: &[(i32, i32)]) -> Vec<[f32; 2]> {
    poly.iter().map(|&(x, z)| [x as f32, z as f32]).collect()
}

/// **The fall's hole** as an outline: `rent::FALL_HOLE`.
pub fn fall_hole() -> Vec<[f32; 2]> {
    pts(sim::underfall::rent::FALL_HOLE)
}

/// **The new hole over the wreck** as an outline: the roof's back edge
/// (`rent::NEW_HOLE_BACK`, west to east) and, coming back, the lid's own
/// near rim (`rent::FRONT`) between its two ends.
pub fn new_hole() -> Vec<[f32; 2]> {
    use sim::underfall::rent::{FRONT, NEW_HOLE_BACK, NEW_HOLE_X};
    let mut out = pts(NEW_HOLE_BACK);
    let (w, e) = NEW_HOLE_X;
    out.extend(
        FRONT
            .iter()
            .rev()
            .filter(|&&(x, _)| x > w && x < e)
            .map(|&(x, z)| [x as f32, z as f32]),
    );
    out
}

/// The roof's two holes, the new one first.
pub fn holes() -> [Hole; 2] {
    [
        Hole {
            outline: new_hole(),
            to_sun: TO_SUN_NEW,
            floor: FLOOR,
            shaft: SHAFT_NEW,
            high: 0.0,
        },
        Hole {
            outline: fall_hole(),
            to_sun: TO_SUN_FALL,
            floor: FLOOR,
            shaft: SHAFT_FALL,
            high: SHAFT_HIGH_FALL,
        },
    ]
}

/// A rectangle on the floor: `x` and `z` ranges, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub x: [f32; 2],
    pub z: [f32; 2],
}

/// The ground the sun lights through a rent: `rent` is its `x` and `z`
/// ranges, the lid's underside and top are `under` and `top` over a floor
/// at `floor`, and `to_sun` points toward the sun (any length, with a
/// positive `y`). `None` if the sun is at or under the horizon, or if the
/// roof's thickness shuts the light out altogether.
pub fn patch(
    to_sun: [f32; 3],
    rent: ([f32; 2], [f32; 2]),
    under: f32,
    top: f32,
    floor: f32,
) -> Option<Patch> {
    if to_sun[1] <= 1e-3 {
        return None;
    }
    // Where on the floor a ray that crosses height `h` at `p` came from: it
    // moved `(h - floor)` up the sun's slope.
    let slide = |h: f32| {
        let k = (h - floor) / to_sun[1];
        [to_sun[0] * k, to_sun[2] * k]
    };
    let (a, b) = (slide(under), slide(top));
    let mut out = Patch {
        x: [f32::MIN, f32::MAX],
        z: [f32::MIN, f32::MAX],
    };
    for s in [a, b] {
        // A floor point is lit if its ray, at this height, is inside the
        // rent: floor = rent - slide.
        out.x = [
            out.x[0].max(rent.0[0] - s[0]),
            out.x[1].min(rent.0[1] - s[0]),
        ];
        out.z = [
            out.z[0].max(rent.1[0] - s[1]),
            out.z[1].min(rent.1[1] - s[1]),
        ];
    }
    (out.x[0] < out.x[1] && out.z[0] < out.z[1]).then_some(out)
}

/// **How far a point is inside a closed outline** on the ground, in metres:
/// positive inside, negative outside, the distance to the nearest edge either
/// way. `poly` is the outline's `(x, z)` points in order.
pub fn depth_in(poly: &[[f32; 2]], x: f32, z: f32) -> f32 {
    let n = poly.len();
    let mut inside = false;
    let mut least = f32::MAX;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[j], poly[i]);
        if (a[1] > z) != (b[1] > z) && x < a[0] + (z - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
        least = least.min((x - a[0] - t * dx).hypot(z - a[1] - t * dz));
        j = i;
    }
    if inside { least } else { -least }
}

/// The `x` and `z` ranges an outline spans: the rectangle [`patch`] reasons
/// in.
pub fn bounds(poly: &[[f32; 2]]) -> ([f32; 2], [f32; 2]) {
    let mut out = ([f32::MAX, f32::MIN], [f32::MAX, f32::MIN]);
    for p in poly {
        out.0 = [out.0[0].min(p[0]), out.0[1].max(p[0])];
        out.1 = [out.1[0].min(p[1]), out.1[1].max(p[1])];
    }
    out
}

/// **How far inside the light a point is**, in metres, counted the way a
/// ray goes: from the point toward the sun, it must cross the rent (the
/// outline `rent`, the rent's own shape) at the lid's underside and again at
/// its top, and this is the least of its distances from the outline's edge
/// at those two crossings. Positive is lit, negative is shaded; a point above
/// the lid's underside is shaded by definition. Works on a slope, which a
/// [`Patch`] on a flat floor does not: the ground is wherever `at` is.
pub fn margin(to_sun: [f32; 3], rent: &[[f32; 2]], under: f32, top: f32, at: [f32; 3]) -> f32 {
    if to_sun[1] <= 1e-3 || at[1] >= under {
        return f32::MIN;
    }
    let mut least = f32::MAX;
    for h in [under, top] {
        let k = (h - at[1]) / to_sun[1];
        let (x, z) = (at[0] + to_sun[0] * k, at[2] + to_sun[2] * k);
        least = least.min(depth_in(rent, x, z));
    }
    least
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_holes_are_the_roofs_openings_and_nothing_else() {
        use sim::underfall::rent::open_to_sky;
        let [new, fall] = holes();
        for h in [&new, &fall] {
            let (bx, bz) = bounds(&h.outline);
            let mut inside = 0;
            let mut x = bx[0] - 6.0;
            while x < bx[1] + 6.0 {
                let mut z = bz[0] - 6.0;
                while z < bz[1] + 6.0 {
                    let d = depth_in(&h.outline, x, z);
                    // Two metres in from an edge is open sky; two out is not.
                    if d > 2.0 {
                        inside += 1;
                        assert!(open_to_sky(x as i32, z as i32), "{x},{z} is in a hole");
                    }
                    if d < -2.0 {
                        assert!(!open_to_sky(x as i32, z as i32), "{x},{z} is roof");
                    }
                    z += 3.0;
                }
                x += 3.0;
            }
            assert!(inside > 100, "a hole has a floor's worth of light");
        }
    }

    #[test]
    fn haze_thickens_with_distance_and_stops_short_of_the_horizon() {
        assert_eq!(haze(0.0), 0.0);
        assert!(haze(150.0) < haze(450.0) && haze(450.0) < haze(1500.0));
        assert!(haze(1.0e6) <= 0.85);
    }

    #[test]
    fn a_sun_overhead_lights_the_rent_straight_down_less_the_thickness() {
        let p = patch(
            [0.0, 1.0, 0.0],
            ([-10.0, 10.0], [0.0, 40.0]),
            100.0,
            130.0,
            0.0,
        )
        .expect("lit");
        assert_eq!(p.x, [-10.0, 10.0]);
        assert_eq!(p.z, [0.0, 40.0]);
    }

    #[test]
    fn a_low_sun_slides_the_light_away_and_the_lid_clips_it() {
        // 45 degrees from +x: a ray down 100 m came from 100 m toward +x, and
        // from 130 m at the lid's top, so the lit floor is the rent slid
        // toward -x, and only what both slides share.
        let p = patch(
            [1.0, 1.0, 0.0],
            ([-100.0, 100.0], [0.0, 40.0]),
            100.0,
            130.0,
            0.0,
        )
        .expect("lit");
        assert_eq!(p.x, [-200.0, -30.0]);
        assert_eq!(p.z, [0.0, 40.0]);
        // A rent narrower than the lid is thick, under that sun, is shut.
        assert!(
            patch(
                [1.0, 1.0, 0.0],
                ([-10.0, 10.0], [0.0, 40.0]),
                100.0,
                130.0,
                0.0
            )
            .is_none()
        );
    }

    fn rect(x: [f32; 2], z: [f32; 2]) -> Vec<[f32; 2]> {
        vec![[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]]
    }

    #[test]
    fn the_shaft_has_no_tooth_in_it() {
        let turn = |p: &[[f32; 2]]| {
            let n = p.len();
            (0..n)
                .map(|i| {
                    let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
                    let one = (b[1] - a[1]).atan2(b[0] - a[0]);
                    let two = (c[1] - b[1]).atan2(c[0] - b[0]);
                    let d = (two - one).rem_euclid(std::f32::consts::TAU);
                    d.min(std::f32::consts::TAU - d)
                })
                .fold(0.0f32, f32::max)
        };
        for hole in holes() {
            let soft = rounded(&hole.outline, BEAM_POINTS, BEAM_ROUND);
            assert!(turn(&hole.outline) > 0.6, "the hole itself is torn");
            assert!(turn(&soft) < 0.35, "a corner of {}", turn(&soft));
            // It stays under its hole: its broad shape, not another.
            let (bx, bz) = bounds(&hole.outline);
            for p in &soft {
                assert!(p[0] >= bx[0] && p[0] <= bx[1] && p[1] >= bz[0] && p[1] <= bz[1]);
            }
        }
    }

    #[test]
    fn the_margin_agrees_with_the_patch() {
        let rent = rect([-100.0, 100.0], [0.0, 40.0]);
        let bb = bounds(&rent);
        let sun = [1.0, 1.0, 0.0];
        let at = |x: f32, y: f32, z: f32| margin(sun, &rent, 100.0, 130.0, [x, y, z]);
        let p = patch(sun, bb, 100.0, 130.0, 0.0).expect("lit");
        let (mx, mz) = ((p.x[0] + p.x[1]) * 0.5, (p.z[0] + p.z[1]) * 0.5);
        assert!(at(mx, 0.0, mz) > 0.0);
        assert!(at(p.x[1] + 5.0, 0.0, mz) < 0.0);
        assert!(at(p.x[0] - 5.0, 0.0, mz) < 0.0);
        // Higher up the same slide lands the light further toward the sun's
        // shadow, so the same spot is shaded sooner.
        assert!(at(p.x[0] + 5.0, 20.0, mz) < at(p.x[0] + 5.0, 0.0, mz));
        // A point over the lid's underside is in its shade.
        assert!(at(mx, 150.0, mz) < 0.0);
    }

    #[test]
    fn the_light_has_the_rents_shape() {
        // A triangle of rent: the corner of its bounding box is not lit.
        let tri = vec![[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]];
        let up = [0.0, 1.0, 0.0];
        let at = |x: f32, z: f32| margin(up, &tri, 100.0, 130.0, [x, 0.0, z]);
        assert!(at(20.0, 20.0) > 0.0);
        assert!(at(90.0, 90.0) < 0.0);
        assert!((at(20.0, 20.0) - 20.0).abs() < 1e-3);
        assert!(depth_in(&tri, 1.0, 1.0) > 0.0 && depth_in(&tri, -1.0, 1.0) < 0.0);
    }

    #[test]
    fn the_fall_daylight_is_warm_and_no_colour_is_above_one() {
        // Warm: red is at least as strong as blue, and the spray is no cooler
        // than the daylight it is lit by.
        let [r, _, b] = FALL_DAYLIGHT;
        assert!(r > b && r <= 1.0);
        for c in [FALL_DAYLIGHT, MIST_DAYLIGHT, mist_by_day([0.2, 0.3, 0.9])] {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
        const { assert!(PATCH_GAIN_FALL > 20.0 * PATCH_GAIN_NEW && SHAFT_FALL > 0.22) };
    }

    #[test]
    fn a_sun_on_the_horizon_lights_nothing() {
        assert!(patch([1.0, 0.0, 0.0], ([0.0, 1.0], [0.0, 1.0]), 10.0, 20.0, 0.0).is_none());
    }
}

#[cfg(test)]
mod veil_tests {
    #[test]
    fn the_mist_is_gone_near_the_eye_and_whole_far_off() {
        assert_eq!(super::veil(0.0), 0.0);
        assert_eq!(super::veil(super::VEIL_GONE), 0.0);
        assert_eq!(super::veil(super::VEIL_FULL), 1.0);
        assert_eq!(super::veil(400.0), 1.0);
    }
}

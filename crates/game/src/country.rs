//! **A land drawn the bowl's way**, a face at a time (`crate::bowl_ground`):
//! the bowl over the Underfall's pit, and the hunters' camp under
//! Harrowgate's wall. What is a land's own is asked here -- how high it is,
//! where its paths, water and torn earth are, where its sun stands -- and
//! `look` says what colour that is.

use bevy::prelude::*;
use sim::atlas::Atlas;
use sim::harrow::{self, land};

use crate::bowl_ground::{Lie, noise, outside};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Country {
    Bowl,
    Camp,
}

fn fx(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * 65536.0) as i32)
}

impl Country {
    /// The country a tile of this map's land is drawn as, if it is one:
    /// `upper` for a tile of the land over the pit.
    pub fn of(atlas: &Atlas, upper: bool) -> Option<Country> {
        if upper {
            atlas.upper.as_ref().map(|_| Country::Bowl)
        } else if atlas.places.iter().any(|p| harrow::is(p.arena)) {
            Some(Country::Camp)
        } else {
            None
        }
    }

    /// The height of its ground at a map point.
    pub fn height(self, atlas: &Atlas, x: f32, z: f32) -> f32 {
        match self {
            Country::Bowl => crate::storey::upper_height(atlas, x, z),
            Country::Camp => atlas
                .relief_at(sim::atlas::lower_land(fx(x), fx(z)))
                .to_f32_for_render(),
        }
    }

    /// The height its floor is at.
    pub fn floor(self) -> f32 {
        match self {
            Country::Bowl => crate::storey::FLOOR,
            Country::Camp => 0.0,
        }
    }

    pub fn sun(self) -> Vec3 {
        match self {
            Country::Bowl => Vec3::from(look::skies::BOWL_SUN),
            Country::Camp => Vec3::from(look::skies::CAMP_SUN),
        }
    }

    /// The water's surface over a map point, if it is under water.
    pub fn water(self, atlas: &Atlas, x: f32, z: f32) -> Option<sim::Fx> {
        match self {
            Country::Bowl => {
                let u = atlas.upper.as_ref()?;
                u.land.sample(fx(x), fx(z)).water.map(|w| w.add(u.at))
            }
            Country::Camp => {
                if atlas.pad_at(sim::atlas::lower_land(fx(x), fx(z))).is_some() {
                    return None;
                }
                atlas.land.as_ref()?.sample(fx(x), fx(z)).water
            }
        }
    }

    /// How far out its walls are stood from the land, against the bowl's, the
    /// land's normal there `n`. The camp's ridges have their trunks on them
    /// and the city's wall runs into them: less, and none where turf lies.
    pub fn relief(self, n: Vec3) -> f32 {
        match self {
            Country::Bowl => 1.0,
            Country::Camp => {
                let slope = n.xz().length() / n.y.abs().max(1e-3);
                0.5 * ((slope - look::camp::ROCK_AT) / 0.4).clamp(0.0, 1.0)
            }
        }
    }

    /// The slope from which its ground is rock, and a face's rock colour.
    pub fn rock_at(self) -> f32 {
        match self {
            Country::Bowl => look::bowl::ROCK_AT,
            Country::Camp => look::camp::ROCK_AT,
        }
    }

    pub fn rock(self, c: [f32; 3]) -> [f32; 3] {
        match self {
            Country::Bowl => c,
            Country::Camp => look::camp::rock(c),
        }
    }

    /// Metres from the middle of its trodden way, for where the ground is cut
    /// into small faces.
    pub fn trail_off(self, x: f32, z: f32) -> f32 {
        match self {
            Country::Bowl => crate::bowl_ground::trail_off(x, z),
            Country::Camp => road_off(x, z) - 1.5,
        }
    }

    /// Metres outside a hole's torn edge.
    pub fn edge_off(self, x: f32, z: f32) -> f32 {
        match self {
            Country::Bowl => crate::bowl_holes::edge_off(x, z),
            Country::Camp => f32::MAX,
        }
    }

    /// A face by a hole cut to the edge of what holds a body, if it is by one.
    pub fn on_ground(self, flat: [Vec2; 3]) -> Option<Vec<[Vec2; 3]>> {
        match self {
            Country::Bowl => crate::bowl_holes::on_ground(flat),
            Country::Camp => None,
        }
    }

    /// How wet falling water keeps a point, 0 to 1.
    pub fn soak(self, x: f32, z: f32) -> f32 {
        match self {
            Country::Bowl => crate::river::soak(Vec2::new(x, z)),
            Country::Camp => 0.0,
        }
    }

    /// What is slow to ask of the land at a point.
    pub(crate) fn lie(self, atlas: &Atlas, x: f32, z: f32) -> Lie {
        match self {
            Country::Bowl => crate::bowl_ground::lie(atlas, x, z),
            Country::Camp => {
                let at = Vec2::new(x, z);
                let beds = |line: &[(i32, i32, i32, i32)]| {
                    outside(at, line.iter().map(|&(x, z, _, half)| (x, z, half)))
                };
                let bank = beds(&land::STREAM).min(beds(&land::FALL));
                let height = |x: f32, z: f32| self.height(atlas, x, z);
                Lie {
                    bank: crate::bowl_ground::shore(atlas.land.as_ref(), at, bank),
                    ford: f32::MAX,
                    under: crate::bowl_ground::foot(&height, x, z),
                    wet: self.water(atlas, x, z).is_some() as i32 as f32,
                }
            }
        }
    }

    /// The kind of ground at a map point, `slope` of the face there.
    pub(crate) fn kind(
        self,
        atlas: &Atlas,
        x: f32,
        z: f32,
        slope: f32,
        lie: Lie,
    ) -> look::bowl::Kind {
        match self {
            Country::Bowl => crate::bowl_ground::kind(x, z, slope, lie),
            Country::Camp => camp_kind(atlas, x, z, slope, lie),
        }
    }
}

/// Metres from the middle of the camp's road.
fn road_off(x: f32, z: f32) -> f32 {
    let at = Vec2::new(x, z);
    outside(at, land::road().map(|(x, z)| (x, z, 0)))
        .min(outside(at, land::SPUR.into_iter().map(|(x, z)| (x, z, 0))))
}

/// How far a point is outside a rectangle on the map, negative inside it.
fn off_rect(at: Vec2, lo: Vec2, hi: Vec2) -> f32 {
    let q = (lo - at).max(at - hi);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0)
}

/// Metres outside what the camp has trodden bare: round the fire, and the two
/// broad ways from it, to the yard's gap and to the road.
fn trodden(at: Vec2) -> f32 {
    const FIRE: Vec2 = Vec2::new(-46.0, 0.0);
    let path = |to: Vec2| {
        let along = to - FIRE;
        let t = ((at - FIRE).dot(along) / along.length_squared()).clamp(0.0, 1.0);
        at.distance(FIRE + along * t) - 1.6
    };
    (at.distance(FIRE) - 7.0)
        .min(path(Vec2::new(-30.0, 0.0)))
        .min(path(Vec2::new(-63.0, -6.0)))
}

/// The herd crops the meadow short, then follows a narrow track down
/// to drink. Read it in reverse on the stream route. Only the turf
/// changes, leaving the rock, ford and human cart ruts intact.
fn cropped(at: Vec2) -> f32 {
    let (x, z) = sim::breed::homes::HARROW_HUNT_MARK;
    let here = at - Vec2::new(x as f32, z as f32);
    if here.x.abs() > 22. || !(-22.0..=63.0).contains(&here.y) {
        return f32::MAX;
    }
    outside(
        here,
        [
            (380, -1150, 305),
            (710, -940, 380),
            (260, -450, 155),
            (0, 0, 530),
            (670, 580, 180),
            (920, 760, 325),
            (790, 1280, 165),
            (430, 2160, 87),
            (550, 3390, 105),
            (190, 4210, 97),
            (80, 4920, 240),
        ]
        .into_iter(),
    )
}

fn camp_kind(atlas: &Atlas, x: f32, z: f32, slope: f32, lie: Lie) -> look::bowl::Kind {
    let at = Vec2::new(x, z);
    let two = |salt: u32| {
        [
            (noise(x, z, 2.1, salt) - 0.5) * 2.2,
            (noise(x, z, 0.6, salt + 1) - 0.5) * 0.9,
        ]
    };
    let (wobble, other) = (two(101), two(103));
    let (wx, wz) = (
        x + 2.0 * wobble[0] + wobble[1],
        z + 2.0 * other[0] + other[1],
    );
    let bounds = sim::arena::yard::ARENA.bounds;
    let m = |v: sim::Fx| v.to_f32_for_render();
    let yard = off_rect(
        at,
        Vec2::new(m(bounds.lo_x), m(bounds.lo_z)),
        Vec2::new(m(bounds.hi_x), m(bounds.hi_z)),
    );
    let road = road_off(x, z);
    let ground = look::camp::kind(&look::camp::Point {
        slope,
        yard,
        camp: off_rect(at, Vec2::new(-60.0, -25.0), Vec2::new(-34.0, 25.0)),
        bare: trodden(at),
        road,
        bank: lie.bank,
        wet: lie.wet > 0.5,
        under: lie.under,
        rise: Country::Camp.height(atlas, x, z),
        wobble,
        broad: noise(wx, wz, 37.0, 61),
        mid: noise(wx, wz, 9.0, 67),
        fine: noise(wx, wz, 5.0, 69),
        tuft: noise(x, z, 0.7, 107),
        stone: if road < look::camp::ROAD_HALF + 1.0 {
            crate::bowl_ground::stone(x, z)
        } else {
            0.0
        },
    });
    use look::bowl::Kind;
    if matches!(
        ground,
        Kind::Meadow | Kind::Clover | Kind::Straw | Kind::Lush
    ) && cropped(at) + wobble[0] + wobble[1] < 0.
    {
        Kind::Worn
    } else {
        ground
    }
}

//! **What the open ground looks like**: turf, bare rock where it steepens, the
//! trodden way, the drifts, the damp and the worn earth of a den, in the game's
//! own colours (`game::land::area_mesh`, `game::cover::far_ground`, from the
//! same functions of `look`). A thing told by what the ground is made of -- a
//! path, rock showing through grass -- is told here too; until 2026-12-23 the
//! whole of it was one grey or one green.

use std::sync::OnceLock;

use look::{Palette, cover, palette, tint};
use sim::arena::{Material, Terrain};

use crate::scene::{f, fx};

/// `cover::soil` asks for the ground it is on and reads none of it.
struct Nowhere;

impl cover::Ground for Nowhere {
    fn height(&self, _: f32, _: f32) -> f32 {
        0.0
    }
    fn depth(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}

fn field() -> &'static cover::Field {
    static FIELD: OnceLock<cover::Field> = OnceLock::new();
    FIELD.get_or_init(cover::Field::new)
}

/// The lit colour of the land at a point of the world, or `None` where there
/// is no land and the floor's own material is the answer.
pub(crate) fn colour(
    ground: &Terrain,
    pal: &Palette,
    m: Material,
    underfall: bool,
    x: f32,
    z: f32,
) -> Option<[f32; 3]> {
    if m == Material::Water || !ground.on_land(sim::atlas::lower_land(fx(x), fx(z))) {
        return None;
    }
    let land = ground.atlas()?.land.as_ref()?;
    let o = ground.origin();
    // On the map, where the colours are kept.
    let (mx, mz) = (x + f(o.x), z + f(o.z));
    let s = land.sample(fx(mx), fx(mz));
    let slope = f(ground.grade(sim::atlas::lower_land(fx(x), fx(z))).0);
    let steepest = f(sim::tuning::terrain_steepest());
    // Under the roof there is no snow.
    let rise = if underfall { 0.0 } else { f(s.rise) };
    let mut rgb = pal.land(m, slope, steepest, rise);
    let half = f(sim::valley::land::PATH_HALF);
    let worn = (1.0 - ((f(s.path) - half + 0.8) / 1.4).clamp(0.0, 1.0)) * 0.75;
    if worn > 0.0 {
        rgb = tint::mix(rgb, pal.trodden(), worn * worn * (3.0 - 2.0 * worn));
    }
    let grows = matches!(m, Material::Grass | Material::Ground | Material::Peat);
    if underfall && grows && mz >= 20.0 {
        let kept = field();
        let soil = cover::soil(kept, &Nowhere, mx, mz);
        let den = kept.worn(mx, mz);
        // Turf and rock are each lit and then mixed: half of one and half of
        // the other, lit, came out the blue of water.
        let all = |rock: f32| {
            let c = cover::ground(pal, rgb, &cover::Soil { rock, ..soil }, mx, mz);
            palette::lit(tint::mix(c, cover::worn_earth(pal), 0.9 * den))
        };
        return Some(tint::mix(all(0.0), all(1.0), soil.rock));
    }
    Some(palette::lit(rgb))
}

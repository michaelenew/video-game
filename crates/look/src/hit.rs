//! **What a hit on a creature looks like**: the numbers of the picture drawn
//! where a blow meets a body (`game::hitfx`), from the one the owner chose
//! (`docs/world/hits/3_spray.jpg`, "the cut"): one hard streak with a hot line
//! beside it, two rings, a fan of inked shards to the side the blow went and a
//! few lines of wind. One general row, looked up by class and move, so that a
//! class or a move can have its own later with no code.
//!
//! A still in the first four frames must be a strong picture by itself: few
//! shapes, big, hard edged, one clear direction. Ink and flat colour; no glow.

use sim::Class;

/// Pairs are the lightest blow's and the heaviest's. **Lengths are of the
/// struck body's half size**, times are simulated frames, angles radians.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub streak: [f32; 3],
    /// The hot line beside it.
    pub core: [f32; 3],
    pub ring: [f32; 3],
    /// The thin faint ring outside it.
    pub halo: [f32; 3],
    pub wind_colour: [f32; 3],
    /// The shards' colours, by turns.
    pub shards: [[f32; 3]; 3],
    /// How much of the whole size a blow gets.
    pub reach: [f32; 2],
    /// How steeply the streak leans up toward the side the blow went.
    pub tilt: f32,
    pub long: f32,
    pub thick: f32,
    /// The ring's radius, and how many times as wide the faint one is.
    pub hoop: Option<[f32; 2]>,
    /// How many shards, how wide their fan and where its middle leans.
    pub count: [usize; 2],
    pub fan: f32,
    pub drift: f32,
    /// The length of a shard by the body, and its width by its length.
    pub shard: f32,
    pub slim: f32,
    pub wind: usize,
    pub streak_frames: f32,
    pub ring_frames: f32,
    pub shard_frames: [f32; 2],
}

/// The most shards and wind lines any row may ask for.
pub const SHARDS: usize = 42;
pub const WIND: usize = 4;

/// The one reaction: the cut.
pub const GENERAL: Row = Row {
    streak: [1.0, 0.98, 0.94],
    core: [1.0, 0.28, 0.02],
    ring: [0.92, 0.94, 0.96],
    halo: [0.85, 0.55, 0.28],
    wind_colour: [0.80, 0.84, 0.86],
    shards: [[0.95, 0.26, 0.02], [0.55, 0.03, 0.015], [0.90, 0.76, 0.54]],
    reach: [0.6, 1.0],
    tilt: 0.75,
    long: 2.3,
    thick: 0.17,
    hoop: Some([1.05, 1.5]),
    count: [14, 42],
    fan: 1.05,
    drift: -0.02,
    shard: 0.55,
    slim: 0.2,
    wind: 4,
    streak_frames: 9.0,
    ring_frames: 12.0,
    shard_frames: [18.0, 30.0],
};

/// The row of a class's move; of what nobody threw, the general one.
pub fn row(_by: Option<(Class, u8)>) -> &'static Row {
    &GENERAL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_row_is_brighter_than_white_or_asks_for_more_than_there_is() {
        let r = row(None);
        let colours = [r.streak, r.core, r.ring, r.halo, r.wind_colour];
        for c in colours.iter().chain(&r.shards) {
            assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
        }
        assert!(r.count[0] <= r.count[1] && r.count[1] <= SHARDS && r.wind <= WIND);
        let last = r.shard_frames[1].max(r.ring_frames).max(r.streak_frames);
        assert!(last <= 30.0, "all gone within half a second");
    }
}

//! **The colours of the wounded hunter's thread** (`sim::underfall::trail`,
//! shaped by `view::thread`, drawn by `game::thread`), for the Underfall's dim
//! light. Read by shape first: a patch darker than the ground inside a margin,
//! a dark furrow between banks lighter than the ground. No glow and no paint:
//! everything is mud or blood under the place's own light.

/// Wet blood, and what is older: darker, browner. Blood, not paint: the red
/// is deep and a little brown.
pub const BLOOD_FRESH: [f32; 3] = [0.54, 0.075, 0.062];
pub const BLOOD_RECENT: [f32; 3] = [0.44, 0.080, 0.062];
pub const BLOOD_OLD: [f32; 3] = [0.32, 0.095, 0.068];
/// The ground it has soaked into, and the darker edge round that.
pub const SOAK: [f32; 3] = [0.27, 0.078, 0.062];
pub const RIM: [f32; 3] = [0.15, 0.062, 0.052];
/// The light on a fresh patch.
pub const GLINT: [f32; 3] = [0.74, 0.40, 0.38];
/// Mud turned up, and the furrow's wet bottom.
pub const SPOIL: [f32; 3] = [0.60, 0.47, 0.32];
pub const TROUGH: [f32; 3] = [0.14, 0.095, 0.075];
/// Grass broken and laid over: paler than the grass standing.
pub const STRAW: [f32; 3] = [0.70, 0.63, 0.38];
/// The green of a blade that is only streaked.
pub const GREEN: [f32; 3] = [0.24, 0.40, 0.24];
/// Blood spreading thin in water.
pub const WISP: [f32; 3] = [0.34, 0.13, 0.15];
/// The trodden mat in grass: dead olive, no brighter than the blades.
pub const MAT: [f32; 3] = [0.40, 0.42, 0.24];
/// What a mark about to be dropped has nearly gone back to.
pub const MUD: [f32; 3] = [0.36, 0.28, 0.21];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_darkens_with_age_and_no_channel_is_over_one() {
        let all = [
            BLOOD_FRESH,
            BLOOD_RECENT,
            BLOOD_OLD,
            SOAK,
            RIM,
            GREEN,
            WISP,
            MAT,
            GLINT,
            SPOIL,
            TROUGH,
            STRAW,
            MUD,
        ];
        assert!(all.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        const {
            assert!(BLOOD_FRESH[0] > BLOOD_RECENT[0] && BLOOD_RECENT[0] > BLOOD_OLD[0]);
        }
        // A furrow reads by its value: banks light, bottom dark.
        const { assert!(SPOIL[0] > TROUGH[0] * 3.0) }
    }
}

//! **The colours of the wounded hunter's thread** (`sim::underfall::trail`,
//! shaped by `view::thread`, drawn by `game::thread`), for the Underfall's dim
//! light. Read by shape first: a patch darker than the ground inside a margin,
//! a dark furrow between banks lighter than the ground. No glow and no paint:
//! everything is mud or blood under the place's own light.

/// Wet blood, and what is older: darker, browner.
pub const BLOOD_FRESH: [f32; 3] = [0.50, 0.035, 0.050];
pub const BLOOD_RECENT: [f32; 3] = [0.38, 0.055, 0.050];
pub const BLOOD_OLD: [f32; 3] = [0.27, 0.090, 0.065];
/// The ground it has soaked into.
pub const SOAK: [f32; 3] = [0.22, 0.085, 0.070];
/// The light on a fresh patch.
pub const GLINT: [f32; 3] = [0.82, 0.42, 0.40];
/// Mud turned up, and the furrow's wet bottom.
pub const SPOIL: [f32; 3] = [0.56, 0.43, 0.30];
pub const TROUGH: [f32; 3] = [0.14, 0.095, 0.075];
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
            GLINT,
            SPOIL,
            TROUGH,
            MUD,
        ];
        assert!(all.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        assert!(BLOOD_FRESH[0] > BLOOD_RECENT[0] && BLOOD_RECENT[0] > BLOOD_OLD[0]);
        // A furrow reads by its value: banks light, bottom dark.
        assert!(SPOIL[0] > TROUGH[0] * 3.0);
    }
}

//! **When the opening's cover comes off** (`game::opening`).

/// How many frames after the first view is whole the cover stays: the
/// primers live three, and the pipelines they ask for are specialised a
/// frame behind.
pub const AFTER_BUILT: u32 = 5;

/// The longest the cover waits, in seconds. A cover that never lifts is
/// worse than a pipeline or a model that arrives late.
pub const AT_MOST: f32 = 20.0;

/// Whether the cover may come off: `settled` frames have passed with the view
/// built **and every character in it there**, and the pipelines are idle; or
/// it has `waited` as long as it will.
pub fn lifts(settled: u32, idle: bool, waited: f32) -> bool {
    settled > AFTER_BUILT && idle || waited > AT_MOST
}

/// The count of settled frames after one more: it starts again if anything
/// the view needs is missing, so the frames a late model is first drawn in
/// are behind the cover too.
pub fn settle(settled: u32, whole: bool) -> u32 {
    if whole { settled + 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cover_waits_for_the_models() {
        // A browser: pipelines idle at once, the models still on the way.
        let mut settled = 0;
        for _ in 0..600 {
            settled = settle(settled, false);
            assert!(!lifts(settled, true, 10.0));
        }
        // They arrive: the frames count from then.
        for k in 1..=AFTER_BUILT + 1 {
            settled = settle(settled, true);
            assert_eq!(lifts(settled, true, 10.0), k > AFTER_BUILT);
        }
        assert!(!lifts(settled, false, 10.0));
        // And never for ever.
        assert!(lifts(0, false, AT_MOST + 0.1));
    }
}

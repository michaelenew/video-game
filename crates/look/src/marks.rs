//! **The Reaver's marks, as colour and timing** (2026-12-16, the art pass of
//! [exploration 0040](../../../docs/design/exploration/0040_reaver_setups_and_cash_ins.md)).
//!
//! What a mark, a full tally, a Sentence and an echo *look like* is a handful
//! of colours and a handful of curves from a few numbers the simulation already
//! keeps (frames left on a hold, frames since a burst, how far the camera is),
//! so it is here with no engine in it and can be looked at and tested without
//! a fight. `crates/game/src/marks.rs` is the Bevy half: it only places
//! meshes and wears these.
//!
//! Colours are **linear** and are allowed to exceed one: a mark is the
//! brightest thing on the body carrying it, against any floor or sky, so it is
//! drawn unlit and hot and the tonemapper's knee does the rest.

/// A linear colour.
pub type Rgb = [f32; 3];

/// A mark of one to four: a violet ember, pale at the heart.
pub const PIP: Rgb = [0.25, 0.02, 0.85];
/// A mark of a full tally: crimson. It was `[2.0, 0.05, 0.16]`, and past one
/// the tonemapper turned it salmon pink (the art pass's second round, A14).
pub const FIVE: Rgb = [0.70, 0.006, 0.04];
/// The last instant of a hold, and the instant a mark lands: the hottest the
/// marks get, and still **red**. It was a white-hot [2.6, 1.0, 1.2] and the
/// tonemapper made it white (the art pass's second round, A14).
pub const HOT: Rgb = [0.85, 0.03, 0.10];
/// The dark rim every pip is outlined in, so it reads against any background.
pub const RIM: Rgb = [0.025, 0.008, 0.04];
/// The Sentence: a crimson that is light and not matter.
pub const SENTENCE: Rgb = [1.7, 0.12, 0.30];
/// **The two hues of every burst** (the art pass's second round, A14): the
/// echo, the break and a cash-in are made of these and nothing else. Judged
/// lit: the tonemapper's knee takes the largest channel past about one
/// toward white and pulls the others up with it, so each is held under
/// one with the other channels near nothing, which keeps it the colour it was
/// on the screen (a linear 0.07 is already 74 of 255 once it is shown: a
/// hot-pink "red" is a green channel that was not low enough). [`CRIMSON`] is the Reaver's own; [`VIOLET`] the marks'.
pub const CRIMSON: Rgb = [0.85, 0.008, 0.05];
/// See [`CRIMSON`].
pub const VIOLET: Rgb = [0.30, 0.02, 0.90];
/// The Plunge's shock on the floor.
pub const SHOCK: Rgb = [1.6, 0.8, 2.6];

/// Scale a colour.
pub fn dim(c: Rgb, by: f32) -> Rgb {
    [c[0] * by, c[1] * by, c[2] * by]
}

/// Mix two colours, `t` of the way from `a` to `b`.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// A curve that runs past its end and settles back: what a thing thrown into
/// place does. 0 at 0, 1 at 1, about 1.1 at its crest.
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// A curve that is fast at the start and slow at the end: a burst.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t) * (1.0 - t)
}

/// How many frames before a full tally goes the hold starts to read as a
/// clock.
pub const RUNNING_DOWN: u16 = 72;

/// How far into its running-down a hold with `clock` frames left is: 0 until
/// the last [`RUNNING_DOWN`] frames, then up to 1 as it goes. Smooth, never a
/// step.
pub fn urgency(clock: u16) -> f32 {
    if clock >= RUNNING_DOWN {
        0.0
    } else {
        1.0 - clock as f32 / RUNNING_DOWN as f32
    }
}

/// How much of its width the ring of five has left at `urgency`: it closes in
/// on the head, slowly and then fast.
pub fn closing(urgency: f32) -> f32 {
    1.0 - 0.5 * urgency
}

/// The pulse of a hold running down, 0 to 1: slow while there is time, then
/// quickening to a flutter. A function of the frames left only.
pub fn pulse(clock: u16) -> f32 {
    let u = urgency(clock);
    // Phase in cycles: a beat every 36 frames at first, one every 7 at the end.
    let spent = RUNNING_DOWN.saturating_sub(clock.min(RUNNING_DOWN)) as f32;
    let phase = (clock as f32 * 0.03) + spent * (0.02 + 0.07 * u);
    0.5 + 0.5 * (phase * std::f32::consts::TAU).sin()
}

/// How much bigger than its size at melee range a mark is drawn at `distance`
/// metres from the camera, so a count is readable across a duel. The ring of
/// five is drawn with the same, so five is still the bigger.
pub fn apparent(distance: f32) -> f32 {
    (distance / 6.0).clamp(1.0, 2.6)
}

/// How much a flash or a ring that is a *moment* (a flare, a shock) grows with
/// the distance: the square root of a mark's, so it is seen across a duel
/// without filling the screen.
pub fn moment(distance: f32) -> f32 {
    apparent(distance).sqrt()
}

/// The size of a cash-in's flash in metres across, from how many marks it
/// spent: one is a spark, five is the biggest thing on the screen.
pub fn cash_flash(spent: u8) -> f32 {
    0.5 + 0.45 * spent.min(8) as f32
}

/// The size of the echo's flash from the share of his bar it dealt, in per
/// cent.
pub fn echo_flash(share: u8) -> f32 {
    1.7 + 0.3 * share.min(30) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_is_calm_then_a_clock() {
        assert_eq!(urgency(240), 0.0);
        assert_eq!(urgency(RUNNING_DOWN), 0.0);
        assert!(urgency(36) > 0.4 && urgency(36) < 0.6);
        assert!(urgency(1) > 0.95);
        // Smooth: no two neighbouring frames differ by a step.
        for c in 1..RUNNING_DOWN {
            assert!((urgency(c) - urgency(c + 1)).abs() < 0.02);
            assert!((closing(urgency(c)) - closing(urgency(c + 1))).abs() < 0.02);
        }
    }

    #[test]
    fn the_ring_closes_and_the_pulse_quickens() {
        assert!(closing(0.0) > 0.99);
        assert!(closing(1.0) < 0.6);
        assert!(
            closing(0.5) < 0.8,
            "the ring is visibly closing halfway through"
        );
        // Count the beats in the first and last 24 frames of the running down.
        let beats = |from: u16, to: u16| {
            (from..to)
                .filter(|&c| pulse(c) > 0.5 && pulse(c + 1) <= 0.5)
                .count()
        };
        assert!(beats(1, 25) > beats(48, 72));
    }

    #[test]
    fn a_thrown_mark_overshoots_and_settles() {
        assert_eq!(ease_out_back(0.0), 0.0);
        assert!((ease_out_back(1.0) - 1.0).abs() < 1e-5);
        assert!(ease_out_back(0.7) > 1.0);
    }

    /// A14: nothing a burst is made of may be able to come out white. The
    /// tonemapper takes a channel past one toward white and lifts the others
    /// with it, so every hue stays under one, and a *colour* is its smallest
    /// channel being far under its largest.
    #[test]
    fn no_burst_colour_can_wash_to_white() {
        for (name, c) in [
            ("pip", PIP),
            ("five", FIVE),
            ("hot", HOT),
            ("crimson", CRIMSON),
            ("violet", VIOLET),
        ] {
            let top = c[0].max(c[1]).max(c[2]);
            let low = c[0].min(c[1]).min(c[2]);
            assert!(top < 1.0, "{name} is past one: the tonemapper whitens it");
            assert!(low < 0.12 * top, "{name} is not saturated enough");
        }
    }

    #[test]
    fn five_spent_is_plainly_more_than_one() {
        assert!(cash_flash(5) > 2.5 * cash_flash(1));
        assert!(echo_flash(15) > 2.0 * echo_flash(1));
        assert!(apparent(15.0) > apparent(4.0));
    }
}

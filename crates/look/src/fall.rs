//! **The Underfall's falls as water that falls** (the owner, 2026-12-23: "a
//! rigid thing shaped to look a bit like a waterfall"). Water has no shape of
//! its own; it has a moment it left the lip. So whatever is seen `d` metres
//! down left the lip [`time_to_fall`]`(d)` seconds ago, and every pattern of
//! `game/src/fall.wgsl` is a function of the place along the lip and of
//! `now - T(d)`: it travels down at the water's speed, stretches as it goes and
//! never stands anywhere. The shader works out the same `T` from the same
//! numbers, which it is handed.

/// The speed the water leaves the lip at, metres a second.
pub const LIP_SPEED: f32 = 3.0;
/// The speed it nears in air: the body's, and the ropes' a little quicker.
pub const BODY_SPEED: f32 = 27.0;
pub const ROPE_SPEED: f32 = 31.0;
/// Metres a second a second.
pub const GRAVITY: f32 = 9.8;

/// The thin sheet's blue-green, seen through; the blue of its shaded folds;
/// the white of broken water; and that white where the day down the hole
/// strikes it, near the top. Unlit and fogged: the fall is lit by its own
/// hole, the brightest thing in the pit after the great crystal.
pub const DEEP: [f32; 3] = [0.16, 0.45, 0.52];
pub const BODY: [f32; 3] = [0.52, 0.70, 0.86];
pub const WHITE: [f32; 3] = [0.90, 0.95, 1.0];
pub const DAY: [f32; 3] = [1.0, 0.99, 0.94];

/// **How fast water is going**, `t` seconds after leaving the lip, when the air
/// lets it near `terminal`: `terminal * tanh(g t / terminal + a)`.
pub fn speed(t: f32, terminal: f32) -> f32 {
    terminal * (GRAVITY * t / terminal + (LIP_SPEED / terminal).atanh()).tanh()
}

/// **`T(d)`: how long water takes to fall `d` metres** from the lip, the
/// inverse of the integral of [`speed`].
pub fn time_to_fall(d: f32, terminal: f32) -> f32 {
    let a = (LIP_SPEED / terminal).atanh();
    let up = a.cosh() * (d.max(0.0) * GRAVITY / (terminal * terminal)).exp();
    terminal / GRAVITY * (up.max(1.0).acosh() - a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_gathers_speed_and_never_passes_its_terminal() {
        assert!((speed(0.0, BODY_SPEED) - LIP_SPEED).abs() < 1e-3);
        let mut last = LIP_SPEED;
        for i in 1..200 {
            let v = speed(i as f32 * 0.05, BODY_SPEED);
            assert!(v > last - 1e-4 && v <= BODY_SPEED, "{v}");
            last = v;
        }
        assert!(last > 0.95 * BODY_SPEED);
    }

    /// The pattern drawn `d` down is the lip's of `now - T(d)`, so a mark that
    /// is at `d0` now is, half a second on, where `T` is half a second more: as
    /// far down as falling water goes in that time.
    #[test]
    fn a_mark_moves_as_far_as_falling_water_would() {
        for terminal in [BODY_SPEED, ROPE_SPEED] {
            for d0 in [2.0f32, 20.0, 60.0, 150.0] {
                let t0 = time_to_fall(d0, terminal);
                let (mut lo, mut hi) = (d0, d0 + 40.0);
                for _ in 0..40 {
                    let mid = 0.5 * (lo + hi);
                    if time_to_fall(mid, terminal) < t0 + 0.5 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                // The same fall, walked forward in small steps.
                let mut d = d0;
                for i in 0..500 {
                    d += speed(t0 + (i as f32 + 0.5) * 0.001, terminal) * 0.001;
                }
                assert!((lo - d).abs() < 0.05, "{terminal} {d0}: {lo} {d}");
            }
        }
    }
}

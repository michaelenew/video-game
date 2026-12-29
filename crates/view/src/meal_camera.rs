//! Temporary focus for the local companion. Camera placement stays on the
//! boom that already passed the collision check. No player aim is changed.

/// Blend weight and distance along the boom towards the player.
pub fn focus(age: f32, duration: f32, arm: f32, first_person: f32) -> (f32, f32) {
    if !(0.0..duration).contains(&age) || arm <= 2.0 {
        return (0.0, 0.0);
    }
    let smooth = |x: f32| {
        let t = x.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let t = age / duration;
    let weight = smooth(t * 5.0)
        * smooth((1.0 - t) * 2.0)
        * smooth(arm - 2.0)
        * (1.0 - first_person).clamp(0.0, 1.0);
    (weight, weight * (arm * 0.45).min(arm - 2.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn releases_after_a_meal_and_respects_walls() {
        for age in [-1., 0., 72., 80.] {
            assert_eq!(focus(age, 72., 6., 0.), (0., 0.));
        }
        assert_eq!(focus(20., 72., 6., 1.), (0., 0.));
        assert_eq!(focus(20., 72., 1.5, 0.), (0., 0.));
        for step in 20..120 {
            let arm = step as f32 / 10.;
            for age in 0..73 {
                let (weight, shift) = focus(age as f32, 72., arm, 0.);
                assert!((0.0..=1.0).contains(&weight));
                assert!(arm - shift >= 1.999);
            }
        }
    }
    #[test]
    fn approaches_holds_and_leaves_without_a_snap() {
        let at = |age| focus(age, 72., 8., 0.).0;
        assert!(at(1.) < 0.02 && at(71.) < 0.01);
        assert!(at(7.) < at(12.) && at(50.) > at(65.));
        assert_eq!(at(18.), 1.);
        assert_eq!(at(36.), 1.);
    }
}

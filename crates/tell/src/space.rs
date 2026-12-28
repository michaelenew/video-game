//! **True distances**: from the fighter to what matters, and how far a
//! blow's volume ended from the thing it struck.
//!
//! The volume is `sim::state::hitbox`, the one description of an attack that
//! the hit test, the overlay and the creature's exchange all read: a capsule
//! (a segment `from`..`to` and a radius), or a flat disc on the floor.

use crate::screen::{FIGHTER_HEIGHT, v3};
use sim::V3;
use sim::state::Hitbox;
use sim::state::Player;

type P = [f32; 3];

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Metres between two points.
pub fn distance(a: P, b: P) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// Metres along the floor between two points.
pub fn flat(a: P, b: P) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The distance from `p` to the segment `a`..`b`.
pub fn segment_distance(a: P, b: P, p: P) -> f32 {
    let ab = sub(b, a);
    let len2 = dot(ab, ab);
    let t = if len2 <= 1e-12 {
        0.0
    } else {
        (dot(sub(p, a), ab) / len2).clamp(0.0, 1.0)
    };
    let near = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    distance(near, p)
}

/// **How far a capsule ended from a point**: the nearest approach of its
/// axis (`from`..`to`) to the point, less its radius. Negative: the point is
/// inside the volume.
pub fn capsule_gap(from: P, to: P, radius: f32, at: P) -> f32 {
    segment_distance(from, to, at) - radius
}

/// [`capsule_gap`] for a flat volume: measured along the floor only, as the
/// hit test measures it.
pub fn flat_gap(from: P, to: P, radius: f32, at: P) -> f32 {
    let flat_from = [from[0], 0.0, from[2]];
    let flat_to = [to[0], 0.0, to[2]];
    segment_distance(flat_from, flat_to, [at[0], 0.0, at[2]]) - radius
}

/// A blow's volume, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume {
    pub from: P,
    pub to: P,
    pub radius: f32,
    pub flat: bool,
}

impl Volume {
    pub fn of(h: &Hitbox) -> Volume {
        Volume {
            from: v3(h.from),
            to: v3(h.to),
            radius: h.radius.to_f32_for_render(),
            flat: h.flat,
        }
    }

    /// How far it ended from the middle of what it struck.
    pub fn gap(&self, at: P) -> f32 {
        if self.flat {
            flat_gap(self.from, self.to, self.radius, at)
        } else {
            capsule_gap(self.from, self.to, self.radius, at)
        }
    }

    /// The end of the volume farthest from the fighter's feet: the head of
    /// the hammer, the tip of the spear.
    pub fn tip(&self, feet: P) -> P {
        if distance(self.from, feet) > distance(self.to, feet) {
            self.from
        } else {
            self.to
        }
    }
}

/// The volume the fighter has out, if it has one.
pub fn volume(p: &Player) -> Option<Volume> {
    sim::state::hitbox(p).map(|h| Volume::of(&h))
}

/// The fighter's middle (her chest): half a fighter up.
pub fn chest(feet: V3) -> P {
    let f = v3(feet);
    [f[0], f[1] + FIGHTER_HEIGHT * 0.5, f[2]]
}

/// How far above (positive) or below the fighter's feet a height is.
pub fn above(feet: P, y: f32) -> f32 {
    y - feet[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capsule_ends_short_by_its_nearest_approach_less_its_radius() {
        // A hammer swung along +x from the origin to 2.0 m, 0.4 m thick,
        // at a post 2.7 m out: the head ends 0.3 m short of the post.
        let g = capsule_gap([0.0, 1.0, 0.0], [2.0, 1.0, 0.0], 0.4, [2.7, 1.0, 0.0]);
        assert!((g - 0.3).abs() < 1e-5, "{g}");
    }

    #[test]
    fn the_nearest_approach_can_be_along_the_shaft() {
        // The post is level with the middle of the shaft, 1.0 m to the side.
        let g = capsule_gap([0.0, 1.0, 0.0], [2.0, 1.0, 0.0], 0.25, [1.0, 1.0, 1.0]);
        assert!((g - 0.75).abs() < 1e-5, "{g}");
    }

    #[test]
    fn a_point_inside_the_volume_is_a_negative_gap() {
        let g = capsule_gap([0.0, 1.0, 0.0], [2.0, 1.0, 0.0], 0.5, [1.0, 1.2, 0.1]);
        assert!(g < 0.0, "{g}");
    }

    #[test]
    fn a_flat_volume_ignores_height() {
        let g = flat_gap([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, [3.0, 9.0, 0.0]);
        assert!((g - 2.0).abs() < 1e-5, "{g}");
        let r = Volume {
            from: [0.0; 3],
            to: [0.0; 3],
            radius: 1.0,
            flat: true,
        };
        assert!((r.gap([3.0, 9.0, 0.0]) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn a_point_segment_is_a_point() {
        assert!((segment_distance([1.0; 3], [1.0; 3], [1.0, 1.0, 4.0]) - 3.0).abs() < 1e-6);
    }
}

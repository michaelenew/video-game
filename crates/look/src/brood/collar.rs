//! Wear on a horned collar. The pale points and the back of the shield
//! turn with the skull, so the change of pose carries its own contrast.

use super::smooth;

/// A little scattered light in the deep shadow under the frill. The
/// material scales this by the local pigment, as on the Brackenmaw.
pub const FILL: f32 = 0.23;

/// Signed share of the coat's bone (+) or crease (−) at a skin vertex.
/// Coordinates in each part's own half-extents, along, up and across.
/// Leave the eyes, flanks and belly to the original coat.
pub fn wear(part: &str, [along, up, across]: [f32; 3]) -> f32 {
    match part {
        "frill" => {
            // A dark well behind the two points. The worn outer edge
            // runs inward along the ribs, in longer rays on the face.
            let radius = (up * 0.87).hypot(across);
            let angle = across.atan2(up + 1.3);
            let rib = smooth(0.6, -0.8, (angle * 10.0 * std::f32::consts::PI).cos());
            let front = smooth(-0.5, 0.5, along);
            let edge = radius + rib * 0.26 * front * smooth(-0.55, 0.05, up);
            let rim = smooth(0.78, 0.89, edge);
            let well = smooth(0.91, 0.69, radius);
            // The underside turns up as the neck gives way. A broader
            // patch of bone shows here, behind the dark band at the rim.
            let lining = (1.0 - front) * smooth(0.72, 0.49, radius);
            0.63 * rim + 0.55 * lining - 0.82 * well * front * (1.0 - rim)
        }
        "horn" => {
            // Dark socket, a growth ring, then clean ivory to the tip.
            let ring = smooth(0.17, 0.08, (along + 0.24).abs());
            1.55 * smooth(-0.70, -0.41, along) - 0.65 - 1.16 * ring
        }
        "head" | "head, muzzle" => {
            // A tapering blaze between the eyes. Leave the nose dark.
            let blaze = smooth(0.48, 0.13, across.abs()) * smooth(0.1, 0.75, up);
            let nose = if part == "head, muzzle" {
                smooth(0.55, 0.92, along)
            } else {
                0.0
            };
            0.28 * blaze * (1.0 - nose) - 0.70 * nose
        }
        // A scuffed hoof above the dark toe marks a pawing foot.
        name if name.ends_with(".foot") => 0.85 * smooth(0.0, 1.4, up) - 0.53,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_stand_out_against_the_face_and_the_back_is_pale() {
        assert!(wear("horn", [0.7, 0.0, 0.0]) > 0.8);
        assert!(wear("frill", [1.0, 0.0, 0.5]) < -0.5);
        assert!(wear("frill", [-1.0, 0.0, 0.5]) > 0.4);
        assert_eq!(wear("shoulders", [1.0; 3]), 0.0);
    }
}

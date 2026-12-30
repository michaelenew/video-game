//! The false quarry grows from the terminal scute. In the piece's own
//! frame X points out of the end, Y up its back and Z across its flanks.
//! Draw in diameters of the core so extending the tail does not stretch
//! those markings into stripes along the animal.

use super::*;
use look::swatch::{AMBER, S300, S500, S800};

type Colour = [f32; 3];

/// A folded scale. Each edge of the outline meets a ridge in front and
/// a root behind. Mirror the winding as well as the points on the left.
#[derive(Default)]
struct Horn {
    vertices: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
}

impl Horn {
    fn scale(
        &mut self,
        side: f32,
        rim: &[[f32; 3]],
        ridge: [f32; 3],
        root: [f32; 3],
        [lit, shade, under]: [Colour; 3],
    ) {
        let point = |[x, y, z]: [f32; 3]| Vec3::new(x, y, z * side);
        for (a, b) in rim.iter().zip(rim.iter().cycle().skip(1)) {
            let (mut a, mut b) = (point(*a), point(*b));
            let top = point(ridge);
            if (a - top).cross(b - top).x < 0. {
                std::mem::swap(&mut a, &mut b);
            }
            let colour = if (a - top).cross(b - top).y > 0. {
                lit
            } else {
                shade
            };
            for (face, rgb) in [([top, a, b], colour), ([point(root), b, a], under)] {
                let colour = Color::srgb_from_array(rgb).to_linear().to_f32_array();
                for p in face {
                    self.vertices.push(p.to_array());
                    self.colours.push(colour);
                }
            }
        }
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.vertices)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours);
        mesh.compute_flat_normals();
        mesh
    }
}

pub(super) fn crown() -> Mesh {
    let mut horn = Horn::default();
    let shell = hide::Hide::of(hide::QUARRY);
    let ridge = [shell.ridge, shell.flank, shell.crease];
    let burnt = [hide::EARTH, AMBER.at(S800), shell.crease];
    let ochre = [AMBER.at(S300), AMBER.at(S500), AMBER.at(S800)];
    for s in [-1., 1.] {
        // Two cheeks meet in a high seam. The slash of ochre tapers
        // round the cheek, like the worn edge of a smaller shell.
        horn.scale(
            s,
            &[
                [-0.03, 0.39, 0.],
                [-0.02, 0.28, 0.32],
                [-0.03, 0.03, 0.47],
                [0.01, -0.22, 0.29],
                [0.02, -0.34, 0.],
            ],
            [0.11, 0.10, 0.16],
            [-0.14, 0., 0.20],
            ridge,
        );
        horn.scale(
            s,
            &[
                [0.08, 0.10, 0.06],
                [0.04, 0.27, 0.34],
                [0.04, 0.02, 0.43],
                [0.08, -0.10, 0.15],
            ],
            [0.15, 0.07, 0.23],
            [-0.07, 0.06, 0.22],
            burnt,
        );
        horn.scale(
            s,
            &[
                [0.14, 0.03, 0.12],
                [0.12, 0.20, 0.34],
                [0.10, 0.06, 0.38],
                [0.14, -0.04, 0.20],
            ],
            [0.17, 0.08, 0.25],
            [0.03, 0.08, 0.25],
            ochre,
        );
        // A pair of low digging hooks framing the tapered centre.
        horn.scale(
            s,
            &[
                [0.08, -0.08, 0.12],
                [0., -0.06, 0.39],
                [0.04, -0.27, 0.35],
                [0.14, -0.43, 0.09],
            ],
            [0.14, -0.21, 0.21],
            [-0.08, -0.20, 0.23],
            [shell.flank, shell.back, shell.crease],
        );
    }
    horn.finish()
}

/// Two overlapping scales swept back to a point, ochre near the joint.
pub(super) fn fan(side: i8) -> Mesh {
    let s = side as f32;
    let mut horn = Horn::default();
    let shell = hide::Hide::of(hide::QUARRY);
    horn.scale(
        s,
        &[
            [0., 0., -0.09],
            [-0.06, 0.20, 0.03],
            [-0.11, 0.38, 0.26],
            [-0.24, 0.46, 0.53],
            [-0.05, 0.09, 0.40],
            [0., -0.09, 0.14],
        ],
        [0.15, 0.14, 0.20],
        [-0.23, 0.15, 0.19],
        [shell.ridge, shell.flank, shell.back],
    );
    horn.scale(
        s,
        &[
            [0., 0., -0.08],
            [0.09, 0.11, 0.17],
            [-0.12, -0.03, 0.52],
            [-0.04, -0.21, 0.29],
        ],
        [0.16, -0.01, 0.22],
        [-0.16, -0.06, 0.21],
        [shell.flank, shell.back, shell.crease],
    );
    horn.scale(
        s,
        &[
            [0.14, 0.10, 0.10],
            [0.10, 0.24, 0.17],
            [-0.04, 0.31, 0.36],
            [0.12, 0.11, 0.22],
        ],
        [0.18, 0.18, 0.20],
        [-0.04, 0.18, 0.21],
        [AMBER.at(S500), hide::EARTH, AMBER.at(S800)],
    );
    horn.finish()
}

/// Zero is the fixed crown. The side scales hinge in the last ring
/// and fold back when it extends. The bend at the last joint flicks
/// both scales, even while the rest of the body is hidden.
pub(super) fn placed(core: &PartBox, before: &quarry::Piece, side: i8) -> Transform {
    let mut pose = at(core);
    let size = pose.scale.y;
    if size <= 0. {
        return pose;
    }
    let half = pose.scale.x * 0.5;
    let s = side as f32;
    let pivot = if side == 0 {
        Vec3::X * half
    } else {
        // Even under the soil, where the tip folds back on itself and
        // this last segment momentarily shrinks almost to zero.
        Vec3::new((half - 0.24 * size).max(0.), 0.03 * size, s * 0.34 * size)
    };
    pose.translation += pose.rotation * pivot;
    if side != 0 {
        let folded = (half / size - 0.65).clamp(0., 0.82);
        let bend = core.axes[0].dot(before.up).to_f32_for_render();
        let tilt = ((bend + 0.03) * 12.).clamp(-0.32, 0.32);
        pose.rotation *= Quat::from_rotation_y(-s * folded) * Quat::from_rotation_x(s * tilt);
    }
    pose.scale = Vec3::splat(size);
    pose
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{Fx, V3};

    #[test]
    fn crown_and_fans_stay_rooted_as_the_tip_unfolds() {
        let tail = quarry::born(V3::ZERO, 1, 1);
        let mut boxes = [PartBox {
            centre: V3::ZERO,
            axes: [V3::ZERO; 3],
            half: V3::ZERO,
            name: "",
        }; sim::beast::MAX_PARTS];
        quarry::boxes(&tail, &mut boxes);
        let k = quarry::PLATES - 1;
        let mut core = boxes[k];
        let before = quarry::pieces(&tail)[k - 1];
        for (side, mesh) in [(-1, fan(-1)), (0, crown()), (1, fan(1))] {
            let attribute = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
            assert!(
                attribute(Mesh::ATTRIBUTE_NORMAL)
                    .iter()
                    .all(|v| Vec3::from(*v).is_normalized())
            );
            // Half lengths from the submerged fold, the offer and the slam.
            for cm in [3, 66, 187] {
                core.half.x = Fx::ratio(cm, 100);
                let body = at(&core);
                let part = placed(&core, &before, side);
                // The bowl gunwale test reserves 1.2 diameters around
                // the nose. Bound the entire fan swing, whatever its tilt.
                let nose = body.translation + body.rotation * Vec3::X * (body.scale.x * 0.5);
                let offset = part.translation.distance(nose);
                assert!(attribute(Mesh::ATTRIBUTE_POSITION).iter().all(|v| {
                    offset + Vec3::from(*v).length() * part.scale.x < 1.2 * body.scale.y
                }));
                assert!(attribute(Mesh::ATTRIBUTE_POSITION).iter().any(|v| {
                    let local = body.rotation.inverse()
                        * (part.transform_point(Vec3::from(*v)) - body.translation);
                    (local / body.scale).abs().max_element() < 0.46
                }));
            }
        }
    }
}

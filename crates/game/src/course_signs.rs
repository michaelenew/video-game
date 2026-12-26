//! **Two signs over a course's targets** (`sim::targets`), the plainest thing
//! that shows them until the targets' own drawing does: a red cross over the
//! wrong one, and over every target of a section that runs out of time, a bar
//! with what is left of it.
//!
//! Drawn as gizmos from the snapshot each frame: nothing is spawned, kept or
//! warmed.

use bevy::prelude::*;
use sim::critter::flag;

use crate::{MainCamera, Sim};

pub struct CourseSignsPlugin;

impl Plugin for CourseSignsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw.after(crate::drive_camera));
    }
}

fn draw(sim: Res<Sim>, cameras: Query<&GlobalTransform, With<MainCamera>>, mut gizmos: Gizmos) {
    let Some(s) = sim.cur.standing_course() else {
        return;
    };
    let Some(eye) = cameras.iter().next() else {
        return;
    };
    let (right, up) = (*eye.right(), Vec3::Y);
    let time = sim.cur.section_time();
    for c in sim.cur.critters.iter() {
        if !c.has(flag::TARGET) || !c.alive() {
            continue;
        }
        let Some(target) = s.course.targets.get(c.role as usize) else {
            continue;
        };
        let at = Vec3::new(
            c.pos.x.to_f32_for_render(),
            c.pos.y.to_f32_for_render(),
            c.pos.z.to_f32_for_render(),
        );
        let (w, h) = (target.size[0] as f32 / 100.0, target.size[1] as f32 / 100.0);
        // Before the board, not inside it.
        let near = (eye.translation() - at).normalize_or_zero() * 0.5;
        if target.wrong() {
            let mid = at + Vec3::Y * h * 0.5 + near;
            let red = Color::srgb(1.0, 0.08, 0.05);
            // Three lines side by side: a cross thick enough to read far off.
            for k in [-1.0f32, 0.0, 1.0] {
                let off = up * (k * 0.04);
                for side in [-1.0f32, 1.0] {
                    let arm = right * w * 0.6 * side + up * w * 0.6;
                    gizmos.line(mid - arm + off, mid + arm + off, red);
                }
            }
        } else if let Some((left, all)) = time {
            let share = left as f32 / all.max(1) as f32;
            let colour = if share > 0.35 {
                Color::srgb(1.0, 0.95, 0.6)
            } else {
                Color::srgb(1.0, 0.25, 0.1)
            };
            let start = at + Vec3::Y * (h + 0.75) + near - right * 0.8;
            for k in 0..4 {
                let off = up * (k as f32 * 0.03);
                gizmos.line(start + off, start + off + right * 1.6 * share, colour);
            }
        }
    }
}

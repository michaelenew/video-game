//! **How a hit is shown, on trial** (`--hits`), the drawn half: the numbers
//! beside the body struck and the crosshair's answer. `view::hits` says what
//! and where; this projects and paints, in screen space with egui's painter,
//! as the creatures' bars are (`crate::bars`) and for its reasons.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use view::hits::Show;

/// What the switch asked for: read once, as the game starts.
#[derive(Resource, Clone, Copy)]
pub struct Trial(pub Show);

impl Default for Trial {
    fn default() -> Trial {
        Trial(Show::parse(
            crate::platform::value("--hits").unwrap_or_default(),
        ))
    }
}

/// Whoever watches every simulated frame is told whether to count blows.
pub fn begin(trial: Res<Trial>, mut coach: ResMut<crate::tutorial::Coach>) {
    coach.show = trial.0;
}

/// The hardest blow this class has: what a light one looks light beside.
pub fn heaviest(class: sim::Class) -> i32 {
    (0..sim::moves::slots(class))
        .map(|kind| sim::moves::get(class, kind as u8).damage)
        .max()
        .unwrap_or(1)
}

const CREAM: [u8; 3] = [250, 240, 216];
const HEAVY: [u8; 3] = [255, 158, 62];
/// How far the edge round a number stands out, pixels at 760 tall.
const EDGE: f32 = 1.6;

#[allow(clippy::too_many_arguments)] // a Bevy system
pub fn draw(
    trial: Res<Trial>,
    coach: Res<crate::tutorial::Coach>,
    sim: Res<crate::Sim>,
    mut contexts: EguiContexts,
    camera: Query<(&Camera, &Transform), With<crate::MainCamera>>,
    hub: Res<crate::hub::Hub>,
    opening: Res<crate::opening::Hold>,
    front: Res<crate::front::Front>,
) {
    if !trial.0.numbers() || hub.open || opening.held() || front.bare() || sim.held {
        return;
    }
    let (tick, miss) = (coach.hits.tick(), coach.hits.miss());
    let mut numbers = coach.hits.numbers(sim.clock.alpha()).peekable();
    if numbers.peek().is_none() && tick <= 0.0 && miss <= 0.0 {
        return;
    }
    let Ok((camera, transform)) = camera.single() else {
        return;
    };
    // The camera has no parent, and its global transform is a frame old here.
    let at = GlobalTransform::from(*transform);
    let (Some(size), Some(ctx)) = (camera.logical_viewport_size(), contexts.try_ctx_mut()) else {
        return;
    };
    // The faces are given to egui a frame after the game opens.
    if !front.dressed() {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("hits"),
    ));
    let k = (size.y / 760.0).clamp(0.6, 2.5);
    for n in numbers {
        let from = Vec3::from_array(n.at) + at.right() * n.beside;
        if at.forward().dot(from - at.translation()) < 0.2 {
            continue;
        }
        let Ok(p) = camera.world_to_viewport(&at, from) else {
            continue;
        };
        // On the screen, whatever part of the body is.
        let x = (p.x + (n.off[0] + n.size * 0.6) * k).clamp(30.0 * k, size.x - 30.0 * k);
        let y = (p.y + n.off[1] * k).clamp(70.0 * k, size.y - 90.0 * k);
        let c = if n.heavy { HEAVY } else { CREAM };
        let alpha = |a: f32| (a * n.alpha * 255.0) as u8;
        let text = n.amount.to_string();
        let face = crate::front::words(n.size * k);
        let put = |dx: f32, dy: f32, colour| {
            painter.text(
                egui::pos2(x + dx, y + dy),
                egui::Align2::CENTER_CENTER,
                &text,
                face.clone(),
                colour,
            );
        };
        let e = EDGE * k * (n.size / 30.0).max(0.8);
        let dark = egui::Color32::from_rgba_unmultiplied(18, 10, 6, alpha(0.8));
        for (dx, dy) in [(-e, 0.0), (e, 0.0), (0.0, -e), (0.0, e), (e, e), (-e, e)] {
            put(dx, dy, dark);
        }
        put(
            0.0,
            0.0,
            egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], alpha(1.0)),
        );
    }
    // **The crosshair's answer**: four short strokes on the slant for a hit,
    // close in and bright; for a miss four corners that open and are gone.
    let middle = egui::pos2(size.x * 0.5, size.y * 0.5);
    let strokes = |from: f32, to: f32, wide: f32, colour: egui::Color32| {
        for (sx, sy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let end = |r: f32| middle + egui::vec2(sx * r, sy * r) * k;
            painter.line_segment([end(from), end(to)], egui::Stroke::new(wide * k, colour));
        }
    };
    if tick > 0.0 {
        let a = (tick * 1.6).min(1.0);
        let dark = egui::Color32::from_rgba_unmultiplied(18, 10, 6, (a * 160.0) as u8);
        let lit = egui::Color32::from_rgba_unmultiplied(255, 250, 235, (a * 255.0) as u8);
        strokes(6.5, 14.0, 4.0, dark);
        strokes(7.0, 13.5, 2.2, lit);
    } else if miss > 0.0 {
        let grey = egui::Color32::from_rgba_unmultiplied(170, 176, 186, (miss * 130.0) as u8);
        let out = 12.0 + (1.0 - miss) * 9.0;
        strokes(out, out + 3.5, 1.4, grey);
    }
}

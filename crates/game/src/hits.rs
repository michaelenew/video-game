//! **How a hit is shown, on trial** (`--hits`), the drawn half: the numbers
//! beside the body struck and the crosshair's answer. `view::hits` says what
//! and where; this projects and paints, in screen space with egui's painter,
//! as the creatures' bars are (`crate::bars`) and for its reasons.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use view::hits::Show;

/// What the switch asked for: read once, as the game starts. The second is
/// `rise`, the straight rise the hop replaced, kept to be compared: the
/// numbers and slim bars of `stream`, moving the old way, with no total.
#[derive(Resource, Clone, Copy)]
pub struct Trial(pub Show, pub bool);

impl Default for Trial {
    fn default() -> Trial {
        let word = crate::platform::value("--hits").unwrap_or_default();
        let rise = word == "rise";
        let show = if rise {
            Show::Stream
        } else {
            Show::parse(word)
        };
        Trial(show, rise)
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
const HEAVY: [u8; 3] = [255, 146, 40];
/// The running total.
const YELLOW: [u8; 3] = [255, 210, 30];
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
    bars: Res<crate::bars::Bars>,
) {
    if !trial.0.numbers() || hub.open || opening.held() || front.bare() || sim.held {
        return;
    }
    let (tick, miss) = (coach.hits.tick(), coach.hits.miss());
    let alpha = sim.clock.alpha();
    if coach.hits.numbers(alpha).next().is_none()
        && coach.hits.rising(alpha).next().is_none()
        && coach.hits.totals().next().is_none()
        && tick <= 0.0
        && miss <= 0.0
    {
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
    // A number with its dark edge, at pixels on this screen.
    let write = |x: f32, y: f32, amount: i32, tall: f32, c: [u8; 3], fade: f32| {
        // On the screen, whatever part of the body is.
        let x = x.clamp(30.0 * k, size.x - 30.0 * k);
        let y = y.clamp(20.0 * k, size.y - 90.0 * k);
        if tall < 2.0 {
            return;
        }
        let alpha = |a: f32| (a * fade * 255.0) as u8;
        let text = amount.to_string();
        let face = crate::front::words((tall * k).round());
        let put = |dx: f32, dy: f32, colour| {
            painter.text(
                egui::pos2(x + dx, y + dy),
                egui::Align2::CENTER_CENTER,
                &text,
                face.clone(),
                colour,
            );
        };
        let e = EDGE * k * (tall / 30.0).max(0.8);
        let dark = egui::Color32::from_rgba_unmultiplied(18, 10, 6, alpha(0.85));
        for (dx, dy) in [(-e, 0.0), (e, 0.0), (0.0, -e), (0.0, e), (e, e), (-e, e)] {
            put(dx, dy, dark);
        }
        put(
            0.0,
            0.0,
            egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], alpha(1.0)),
        );
    };
    let see = |from: Vec3| {
        (at.forward().dot(from - at.translation()) >= 0.2)
            .then(|| camera.world_to_viewport(&at, from).ok())
            .flatten()
    };
    let ink = |heavy| if heavy { HEAVY } else { CREAM };
    if trial.1 {
        for n in coach.hits.rising(alpha) {
            if let Some(p) = see(Vec3::from_array(n.at) + at.right() * n.beside) {
                let x = p.x + (n.off[0] + n.size * 0.6) * k;
                write(
                    x,
                    p.y + n.off[1] * k,
                    n.amount,
                    n.size,
                    ink(n.heavy),
                    n.alpha,
                );
            }
        }
    } else {
        // The totals first: a blow's own number passes over them.
        for t in coach.hits.totals() {
            let tall = view::hits::TOTAL_SIZE;
            let half = tall * 0.5 * k;
            // Over the creature's bar, never on it; under it when the bar is
            // too near the top of the screen to have room over.
            let place = match bars.laid(t.slot) {
                Some(bar) => {
                    let over = bar.y - 4.0 * k - half;
                    let y = if over - half < 2.0 {
                        bar.y + bar.h + 8.0 * k + half
                    } else {
                        over
                    };
                    Some((bar.x + bar.w * 0.5, y))
                }
                None => see(Vec3::from_array(t.crown)).map(|p| (p.x, p.y - 24.0 * k - half)),
            };
            if let Some((x, y)) = place {
                write(x, y, t.amount, tall, YELLOW, t.alpha);
            }
        }
        for n in coach.hits.numbers(alpha) {
            let from = Vec3::from_array(n.at);
            let (Some(p), Some(q)) = (see(from), see(from + Vec3::Y)) else {
                continue;
            };
            let metre = p.distance(q) / k;
            let [dx, dy] = n.off(metre);
            // **Room for the whole hop**: a body taller than the screen starts
            // its numbers lower, not all flattened along the top edge.
            let low = p.y.max((n.rise(metre) + 70.0) * k);
            write(
                p.x + dx * k,
                low + dy * k,
                n.amount,
                n.size,
                ink(n.heavy),
                n.alpha,
            );
        }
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

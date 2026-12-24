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
        let word = crate::platform::value("--hits").unwrap_or("both");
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

const CREAM: [u8; 3] = [252, 224, 160];
const HEAVY: [u8; 3] = [255, 146, 40];
/// The blow that kills.
const KILL: [u8; 3] = [255, 70, 46];
/// The running total.
const YELLOW: [u8; 3] = [255, 210, 30];
/// The dark edge round a number: how far it stands out, as a share of the
/// number's height, and how many copies make it (and one more, dropped).
const EDGE: f32 = 0.085;
const ROUND: usize = 16;
const DARK: [u8; 3] = [34, 18, 8];

/// **The figures are cut at two sizes and scaled to any other.** A figure at a
/// size not yet seen changes egui's picture of its letters, and for the one
/// frame until the new picture is on the graphics card *everything* egui
/// draws is missing: the bars, the numbers, the tick. A number that shrinks
/// asked for a new size nearly every frame, and it all flickered (2026-12-24).
const CUTS: [f32; 2] = [26.0, 68.0];

/// Cut them, behind the opening, so that the first blow is not the first use.
pub fn warm(trial: Res<Trial>, front: Res<crate::front::Front>, mut contexts: EguiContexts) {
    if !trial.0.numbers() || !front.dressed() {
        return;
    }
    if let Some(ctx) = contexts.try_ctx_mut() {
        cut(ctx);
    }
}

fn cut(ctx: &egui::Context) {
    ctx.fonts(|f| {
        for size in CUTS {
            let face = crate::front::words(size);
            f.layout_no_wrap("0123456789".into(), face, egui::Color32::WHITE);
        }
    });
}

/// **A number with its heavy dark edge**, its middle at `at`: egui has no
/// outline, so the figures are laid out once and stamped round about.
fn stamp(
    painter: &egui::Painter,
    at: egui::Pos2,
    text: String,
    px: f32,
    colour: [u8; 3],
    fade: f32,
) {
    let e = px * EDGE;
    let ink = |c: [u8; 3], a: f32| {
        egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * 255.0) as u8)
    };
    let cut = CUTS[usize::from(px > CUTS[0] * 1.3)];
    let galley = painter.layout_no_wrap(text, crate::front::words(cut), egui::Color32::PLACEHOLDER);
    let scale = px / cut;
    let corner = at - galley.size() * scale * 0.5;
    // Scaled once, and the copies share it.
    let mut shape = egui::Shape::galley(egui::Pos2::ZERO, galley, egui::Color32::PLACEHOLDER);
    shape.transform(egui::emath::TSTransform::from_scaling(scale));
    let egui::Shape::Text(shape) = shape else {
        return;
    };
    // Faster out than the face, or the copies under it show through as one
    // dark blot while it goes.
    let dark = ink(DARK, fade * fade * 0.92);
    let put = |by: egui::Vec2, colour| {
        let mut copy = shape.clone();
        copy.pos = corner + by;
        copy.override_text_color = Some(colour);
        painter.add(copy);
    };
    put(egui::vec2(e * 0.6, e * 1.5), dark);
    for i in 0..ROUND {
        let a = i as f32 / ROUND as f32 * std::f32::consts::TAU;
        put(egui::vec2(a.cos(), a.sin()) * e, dark);
    }
    put(egui::Vec2::ZERO, ink(colour, fade));
}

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
    panels: Query<
        (&ComputedNode, &GlobalTransform, &InheritedVisibility),
        With<crate::vitals::Panel>,
    >,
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
    // What a number keeps off: the tiles and their line at the bottom, and
    // the fighters' own pieces at the top.
    let floor = size.y - crate::tiles::clear(size.x, size.y);
    let mut taken = [[0.0f32; 4]; 4];
    let shown = panels.iter().filter(|p| p.2.get());
    for (slot, (node, place, _)) in taken.iter_mut().zip(shown) {
        let scale = node.inverse_scale_factor();
        let mid = place.translation().truncate() * scale;
        let half = node.size() * scale * 0.5;
        *slot = [
            mid.x - half.x,
            mid.y - half.y,
            mid.x + half.x,
            mid.y + half.y,
        ];
    }
    // A number at pixels on this screen, `tall` pixels at 760.
    let write = |x: f32, y: f32, amount: i32, tall: f32, c: [u8; 3], fade: f32, held: bool| {
        if tall < 2.0 {
            return;
        }
        let text = amount.to_string();
        let px = tall * k;
        let half = [text.len() as f32 * px * 0.27, px * 0.45];
        // On the screen, whatever part of the body is.
        let x = x.clamp(half[0], size.x - half[0]);
        // A total is where its bar puts it: the bar has already kept clear.
        let [x, y] = if held {
            view::hits::keep_off([x, y.max(half[1])], half, floor, &taken)
        } else {
            [x, y]
        };
        stamp(&painter, egui::pos2(x, y), text, px, c, fade);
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
                    true,
                );
            }
        }
    } else {
        // The totals first: a blow's own number passes over them.
        for t in coach.hits.totals() {
            let crown = Vec3::from_array(t.crown);
            let (Some(p), Some(q)) = (see(crown), see(crown + Vec3::Y)) else {
                continue;
            };
            // As big as its body allows, as a number is.
            let tall = t.size(p.distance(q) / k);
            // Over the creature's bar, always: the bars leave the room
            // (`bars::draw`), and nothing else moves it.
            let [x, y] = match bars.stood(t.slot) {
                Some(bar) => view::bars::over(&bar, tall * k, k),
                None => [p.x, p.y - (24.0 + tall * 0.5) * k],
            };
            write(x, y, t.amount, tall, YELLOW, t.alpha, false);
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
            // The stream is never left of its creature\'s bar, over whose
            // middle the total stands.
            let base = bars.stood(n.slot).map_or(p.x, |b| p.x.max(b.x + b.w * 0.5));
            write(
                base + dx * k,
                low + dy * k,
                n.amount,
                n.size(metre),
                if n.killed { KILL } else { ink(n.heavy) },
                n.alpha,
                true,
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
        // Seen on pale sand by its dark edge, and always less than the tick:
        // thinner, shorter, never as bright, and going outward.
        let a = (miss * 1.6).min(1.0);
        let dark = egui::Color32::from_rgba_unmultiplied(18, 10, 6, (a * 140.0) as u8);
        let pale = egui::Color32::from_rgba_unmultiplied(222, 230, 244, (a * 220.0) as u8);
        let out = 12.0 + (1.0 - miss) * 9.0;
        strokes(out - 0.5, out + 6.5, 3.6, dark);
        strokes(out, out + 6.0, 1.8, pale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Nothing vanishes while a number shrinks**: the figures once cut, no
    /// size asks egui for a new picture of its letters, the frame after which
    /// everything egui draws would be missing.
    #[test]
    fn a_shrinking_number_needs_no_new_figures() {
        let ctx = egui::Context::default();
        crate::front::dress(&ctx);
        for picture in 0..80u32 {
            let input = egui::RawInput::default();
            let out = ctx.run(input, |ctx| {
                if picture > 0 {
                    cut(ctx);
                }
                if picture > 1 {
                    let painter = ctx.layer_painter(egui::LayerId::background());
                    let px = 90.0 - picture as f32;
                    let at = egui::pos2(100.0, 100.0);
                    stamp(&painter, at, format!("{}", 1234567890u32), px, CREAM, 1.0);
                }
            });
            assert!(
                picture < 2 || out.textures_delta.set.is_empty(),
                "picture {picture}"
            );
        }
    }

    /// **What thirty-two numbers cost**: the most there can be up at once,
    /// laid, stamped and turned into triangles. Printed, and held to a small
    /// part of a frame.
    #[test]
    fn thirty_two_numbers_are_cheap() {
        let ctx = egui::Context::default();
        crate::front::dress(&ctx);
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 760.0),
            )),
            ..Default::default()
        };
        let mut spent = std::time::Duration::ZERO;
        let mut vertices = 0;
        const PICTURES: u32 = 50;
        for picture in 0..PICTURES + 5 {
            let began = std::time::Instant::now();
            let out = ctx.run(input(), |ctx| {
                let painter = ctx.layer_painter(egui::LayerId::background());
                for i in 0..view::hits::NUMBERS as u32 {
                    let at = egui::pos2(100.0 + 30.0 * i as f32, 300.0);
                    let px = 40.0 + 2.0 * (i % 12) as f32;
                    stamp(&painter, at, format!("{}", 100 + i), px, CREAM, 1.0);
                }
            });
            let shapes = ctx.tessellate(out.shapes, out.pixels_per_point);
            // The first few make the figures.
            if picture >= 5 {
                spent += began.elapsed();
                vertices = shapes
                    .iter()
                    .map(|s| match &s.primitive {
                        egui::epaint::Primitive::Mesh(m) => m.vertices.len(),
                        _ => 0,
                    })
                    .sum::<usize>();
            }
        }
        let each = spent / PICTURES;
        println!("32 numbers: {vertices} vertices, {each:?} a picture");
        assert!(vertices < 12_000, "{vertices}");
        assert!(each.as_millis() < 8, "{each:?}");
    }
}

//! **Every creature's health bar**, the drawn half: `view::bars` says which
//! creatures have one and where on the screen it goes; this projects them
//! and paints.
//!
//! **In screen space, with egui's painter**: a bar is a few rectangles that
//! always face the camera, stay one readable size at any distance, and are
//! drawn over everything, so a body never hides its own. A painter lays
//! nothing out, where a bevy UI node that moves lays the whole HUD out again,
//! and egui's pipeline is already built for the menus -- no mesh or material
//! of its own to warm, and the same in the browser.
//!
//! **A wall or a hill hides a bar** (`sim::aim::terrain_sight`, from the
//! drawn eye to the crown, or to the middle of the body), so a bar gives
//! nobody away. It is asked a few creatures a frame and remembered.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use view::bars::{self, Bar, Creature, Projected, SLOTS};

/// Lines of sight asked in one rendered frame, and how many frames an answer
/// is good for.
const ASKS: usize = 4;
const GOOD_FOR: u32 = 10;

#[derive(Clone, Copy, Default)]
struct Sight {
    key: u32,
    asked: u32,
    clear: bool,
}

#[derive(Resource)]
pub struct Bars {
    memory: bars::Memory,
    sight: [Sight; SLOTS],
    drawn: u32,
    /// What keeps a bar lifted off the fighter from flickering.
    steady: bars::Steady,
}

impl Default for Bars {
    fn default() -> Bars {
        Bars {
            memory: bars::Memory::default(),
            sight: [Sight::default(); SLOTS],
            drawn: 0,
            steady: bars::Steady::default(),
        }
    }
}

fn point(v: Vec3) -> sim::V3 {
    let fx = |v: f32| sim::Fx::from_raw((v * 65536.0) as i32);
    sim::V3::new(fx(v.x), fx(v.y), fx(v.z))
}

fn project(camera: &Camera, at: &GlobalTransform, c: &Creature, size: Vec2) -> Projected {
    let see = |p: Vec3| {
        // In front of the camera only: a point behind it projects mirrored.
        (at.forward().dot(p - at.translation()) > 0.2)
            .then(|| camera.world_to_viewport(at, p).ok())
            .flatten()
    };
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    let mut behind = false;
    for corner in 0..8 {
        let pick = |bit, i: usize| if corner & bit == 0 { c.lo[i] } else { c.hi[i] };
        match see(Vec3::new(pick(1, 0), pick(2, 1), pick(4, 2))) {
            Some(p) => (lo, hi) = (lo.min(p), hi.max(p)),
            None => behind = true,
        }
    }
    // Part of it behind the camera and part in front: it runs off the sides.
    if behind && lo.x <= hi.x {
        if lo.x < size.x * 0.5 {
            lo.x = lo.x.min(0.0);
        }
        if hi.x > size.x * 0.5 {
            hi.x = hi.x.max(size.x);
        }
    }
    let crown = Vec3::from_array(c.crown);
    Projected {
        crown: see(crown).map(|p| p.to_array()),
        lo: lo.to_array(),
        hi: hi.to_array(),
        away: crown.distance(at.translation()),
    }
}

/// The box the player's own fighter fills on the screen: none when they are
/// down or off it.
fn own_box(
    sim: &crate::Sim,
    camera: &Camera,
    at: &GlobalTransform,
    size: Vec2,
) -> Option<bars::Own> {
    let slot = sim.local_player();
    let (now, was) = (&sim.cur.players[slot], &sim.prev.players[slot]);
    if !sim.cur.is_present(slot) || now.health <= 0 {
        return None;
    }
    let fx = |p: sim::V3| {
        Vec3::new(
            p.x.to_f32_for_render(),
            p.y.to_f32_for_render(),
            p.z.to_f32_for_render(),
        )
    };
    let feet = fx(was.pos).lerp(fx(now.pos), sim.clock.alpha());
    let tall = sim::tuning::body_height().to_f32_for_render();
    let wide = sim::tuning::body_radius().to_f32_for_render();
    let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for (side, up) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, tall), (1.0, tall)] {
        let p = feet + at.right() * (side * wide) + Vec3::Y * up;
        if at.forward().dot(p - at.translation()) <= 0.2 {
            return None;
        }
        let p = camera.world_to_viewport(at, p).ok()?;
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    (hi.x >= 0.0 && lo.x <= size.x && hi.y >= 0.0 && lo.y <= size.y).then(|| bars::Own {
        lo: lo.to_array(),
        hi: hi.to_array(),
    })
}

/// Place and paint every bar, after the camera has been put.
#[allow(clippy::too_many_arguments)] // A Bevy system: one argument per resource it reads.
pub fn draw(
    sim: Res<crate::Sim>,
    mut memory: ResMut<Bars>,
    mut contexts: EguiContexts,
    camera: Query<(&Camera, &Transform), With<crate::MainCamera>>,
    hub: Res<crate::hub::Hub>,
    opening: Res<crate::opening::Hold>,
    front: Res<crate::front::Front>,
    trial: Res<crate::hits::Trial>,
    storey: Res<crate::storey::Storey>,
) {
    let memory = &mut *memory;
    memory.drawn = memory.drawn.wrapping_add(1);
    let creatures = bars::collect(&sim.prev, &sim.cur, sim.clock.alpha());
    let fills = memory.memory.update(sim.cur.frame, &creatures);
    if hub.open
        || opening.held()
        || front.bare()
        || sim.held
        // Every creature there is yet is the pit's.
        || storey.bowl()
        || crate::platform::env("SHOT_BARE").is_some()
    {
        return;
    }
    let Ok((camera, transform)) = camera.single() else {
        return;
    };
    // The camera has no parent, and its global transform is a frame old here.
    let at = GlobalTransform::from(*transform);
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let eye = at.translation();

    let mut ground = None;
    let mut asks = ASKS;
    let seen: [Option<Projected>; SLOTS] = std::array::from_fn(|i| {
        let c = creatures[i].as_ref()?;
        let p = project(camera, &at, c, size);
        let off = p.hi[0] < 0.0 || p.lo[0] > size.x || p.hi[1] < 0.0 || p.lo[1] > size.y;
        if off || bars::too_far(c, p.away) {
            return None;
        }
        let sight = &mut memory.sight[i];
        if sight.key != c.key {
            *sight = Sight {
                key: c.key,
                ..Sight::default()
            };
        }
        if asks > 0 && (sight.asked == 0 || memory.drawn.wrapping_sub(sight.asked) >= GOOD_FOR) {
            asks -= 1;
            sight.asked = memory.drawn;
            let terrain = ground.get_or_insert_with(|| sim.cur.terrain());
            let crown = Vec3::from_array(c.crown) + Vec3::Y * 0.2;
            let middle = (Vec3::from_array(c.lo) + Vec3::from_array(c.hi)) * 0.5;
            sight.clear = sim::aim::terrain_sight(point(eye), point(crown), terrain)
                || sim::aim::terrain_sight(point(eye), point(middle), terrain);
        }
        sight.clear.then_some(p)
    });

    let slim = trial.0.numbers();
    let sizes = if slim { bars::SLIM } else { bars::SIZES };
    // No bar on the player's own fighter.
    let laid = bars::layout_clear(
        0.0,
        sizes,
        size.to_array(),
        &creatures,
        &fills,
        &seen,
        own_box(&sim, camera, &at, size),
        &mut memory.steady,
        sim.cur.frame,
    );
    if laid.iter().all(Option::is_none) {
        return;
    }
    let Some(ctx) = contexts.try_ctx_mut() else {
        return;
    };
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("creature bars"),
    ));
    let k = (size.y / 760.0).clamp(0.6, 2.5);
    for bar in laid.iter().flatten() {
        if slim {
            paint_slim(&painter, bar, k);
        } else {
            paint(&painter, bar, k);
        }
    }
}

const BACK: [u8; 3] = [14, 10, 10];
const EDGE: [u8; 3] = [214, 206, 196];
const LEFT: [u8; 3] = [230, 62, 44];
const GHOST: [u8; 3] = [255, 236, 176];
const POISE: [u8; 3] = [250, 199, 89];
/// What it has regained while it mends: a green that slowly pulses toward a
/// paler one (`strength` is the pulse, about 0.2 to 1).
const MENDED: [u8; 3] = [96, 200, 132];
const MENDED_PALE: [u8; 3] = [214, 244, 222];

fn mended(strength: f32) -> [u8; 3] {
    let k = (1.0 - strength).clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (MENDED[i] as f32 + (MENDED_PALE[i] as f32 - MENDED[i] as f32) * k) as u8
    })
}

/// With the numbers of a hit (`--hits`): a dark rounded back, what is left, and the pale
/// slice just lost. No frame and no flash: the numbers and the body say that.
fn paint_slim(painter: &egui::Painter, bar: &Bar, k: f32) {
    let colour = |c: [u8; 3], a: f32| {
        egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * bar.alpha * 255.0) as u8)
    };
    let part = |from: f32, to: f32| {
        egui::Rect::from_min_max(
            egui::pos2(bar.x + from * bar.w, bar.y),
            egui::pos2(bar.x + to * bar.w, bar.y + bar.h),
        )
    };
    let round = bar.h * 0.5;
    painter.rect_filled(
        part(0.0, 1.0).expand(1.2 * k),
        round + 1.2 * k,
        colour(BACK, 0.72),
    );
    if bar.fill.ghost > bar.fill.share {
        let least = bar.fill.share + bars::GHOST_LEAST * k / bar.w;
        painter.rect_filled(
            part(0.0, bar.fill.ghost.max(least).min(1.0)),
            round,
            colour(GHOST, 0.9),
        );
    }
    let mending = bar.fill.mending > 0.0 && bar.fill.share > bar.fill.mended_from;
    let red_to = if mending {
        bar.fill.mended_from
    } else {
        bar.fill.share
    };
    painter.rect_filled(part(0.0, red_to), round, colour(LEFT, 1.0));
    if mending {
        painter.rect_filled(
            part(bar.fill.mended_from, bar.fill.share),
            round,
            colour(mended(bar.fill.mending), 1.0),
        );
    }
    if let Some(poise) = bar.poise {
        let y = bar.y + bar.h + 2.5 * k;
        let line = egui::Rect::from_min_size(
            egui::pos2(bar.x, y),
            egui::vec2(bar.w * poise.min(1.0), 1.4 * k),
        );
        painter.rect_filled(line, 0.0, colour(POISE, 0.8));
    }
}

fn paint(painter: &egui::Painter, bar: &Bar, k: f32) {
    let colour = |c: [u8; 3], a: f32| {
        egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a * bar.alpha * 255.0) as u8)
    };
    let rect = |x: f32, y: f32, w: f32, h: f32| {
        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, h))
    };
    let whole = rect(bar.x, bar.y, bar.w, bar.h);
    let flash = bar.fill.flash;
    // Dark behind, so it is read against snow and against night: not dimmed
    // with the thin bar, which was lost on pale ground.
    let back = egui::Color32::from_rgba_unmultiplied(BACK[0], BACK[1], BACK[2], 210);
    painter.rect_filled(whole.expand(2.0 * k + 2.0 * k * flash), 2.0, back);
    painter.rect_stroke(
        whole.expand(1.0),
        1.0,
        egui::Stroke::new(1.0 + flash * k, colour(EDGE, 0.35 + 0.65 * flash)),
        egui::StrokeKind::Outside,
    );
    // The slice just lost: never narrower than can be seen, so the smallest
    // hit moves the bar.
    let lost = if bar.fill.ghost > bar.fill.share {
        ((bar.fill.ghost - bar.fill.share) * bar.w).max(bars::GHOST_LEAST * k)
    } else {
        0.0
    };
    let gap = if bar.fill.hurt { 1.0 } else { 0.0 };
    let left = (bar.fill.share * bar.w).min(bar.w - lost.max(gap)).max(1.0);
    let lit = |c: [u8; 3]| {
        std::array::from_fn(|i| (c[i] as f32 + (255.0 - c[i] as f32) * flash * 0.22) as u8)
    };
    let mending = bar.fill.mending > 0.0 && bar.fill.share > bar.fill.mended_from;
    let from = if mending {
        (bar.fill.mended_from * bar.w).min(left)
    } else {
        left
    };
    painter.rect_filled(rect(bar.x, bar.y, from, bar.h), 0.0, colour(lit(LEFT), 1.0));
    if mending {
        painter.rect_filled(
            rect(bar.x + from, bar.y, left - from, bar.h),
            0.0,
            colour(mended(bar.fill.mending), 1.0),
        );
    }
    if lost > 0.0 {
        painter.rect_filled(
            rect(bar.x + left, bar.y, lost.min(bar.w - left), bar.h),
            0.0,
            colour(GHOST, 1.0),
        );
    }
    if let Some(poise) = bar.poise {
        let (y, h) = (bar.y + bar.h + 3.0 * k, bars::POISE_HIGH * k);
        painter.rect_filled(
            rect(bar.x - 1.0, y - 1.0, bar.w + 2.0, h + 2.0),
            1.0,
            colour(BACK, 0.75),
        );
        painter.rect_filled(
            rect(bar.x, y, bar.w * poise.min(1.0), h),
            0.0,
            colour(POISE, 1.0),
        );
    }
}

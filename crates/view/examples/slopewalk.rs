//! **Walk each mover straight up steep ground, with the fight camera
//! following** (2026-12-12, "the camera gets all tight up to the character").
//!
//! ```text
//! cargo run --release -p view --example slopewalk -- scan underfall [step]
//! cargo run --release -p view --example slopewalk -- walk underfall X Z [frames] [class|all] [pitch_deg]
//! ```
//!
//! `scan` lists steep ground (slope as a gradient, rise over run) found on a
//! grid, with its uphill heading: starting points for `walk`. `walk` puts a
//! fighter on the land at map point (X, Z), metres, faces it up the gradient,
//! holds forward for `frames`, and prints per frame what the body did and
//! how close the fight camera sat: the distance from the eye to the middle
//! of the body, the arm's own fraction left (`clear`), how much of the body
//! is taken away. `class` is a mover or `all` (`sim::class::MOVERS`).

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

const DT: f32 = 1.0 / 60.0;

fn arena_of(name: &str) -> ArenaId {
    match name {
        "underfall" => ArenaId::UNDERFALL,
        other => {
            sim::arena::named(other)
                .unwrap_or_else(|| panic!("no arena called {other}"))
                .id
        }
    }
}

fn world(arena: ArenaId, class: Class) -> World {
    World::arrive([class, Class::Bulwark], Default::default(), arena, None, 1)
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

/// The land's gradient at a local point: (gx, gz), rise over run.
fn gradient(w: &World, x: f32, z: f32) -> (f32, f32) {
    let t = w.terrain();
    let h = |x: f32, z: f32| f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
    (
        (h(x + 0.5, z) - h(x - 0.5, z)),
        (h(x, z + 0.5) - h(x, z - 0.5)),
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let arena = arena_of(args.get(1).map(String::as_str).unwrap_or("underfall"));
    match mode {
        "scan" => scan(
            arena,
            args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4.0),
        ),
        "diag" => diag(
            arena,
            args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4.0),
        ),
        "cost" => {
            // Alternating runs of the same frames, the knobs off and on.
            let (x, z) = (-110.0, 117.0);
            for round in 0..5 {
                for on in [false, true] {
                    if on {
                        sim::oven::set_scalar(sim::oven::Scalar::SlopeBand, 22938);
                        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 393216);
                        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 196608);
                    } else {
                        sim::oven::set_scalar(sim::oven::Scalar::SlopeBand, 0);
                        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
                        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
                    }
                    let mut w = world(arena, Class::Champion);
                    let y = w.terrain().relief_at(sim::atlas::lower_land(fx(x), fx(z)));
                    w.players[0].pos = V3::new(fx(x), y, fx(z));
                    w.players[1].pos = V3::new(fx(x + 80.0), y, fx(z));
                    let aim = view::aim_from_radians(-166.5f32.to_radians());
                    let t = std::time::Instant::now();
                    for _ in 0..6000 {
                        w.advance([Input::looking_at(Input::W, aim, 0), Input::default()]);
                    }
                    let us = t.elapsed().as_secs_f64() * 1e6 / 6000.0;
                    println!(
                        "round {round} {}: {us:.2} us a frame",
                        if on { "ON " } else { "off" }
                    );
                }
            }
        }
        "probe" => {
            let deg: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap();
            for clear in [0.0f32, 1.0, 2.32, 4.0, 6.0, 9.0] {
                knobs();
                let pitch =
                    sim::Input::looking_at(0, 0, view::pitch_from_radians(deg.to_radians()))
                        .pitch_turns();
                let b = sim::camera::ball(pitch, Fx::ZERO, fx(clear));
                let e = sim::camera::eye(
                    V3::ZERO,
                    sim::Input::looking_at(0, 0, view::pitch_from_radians(deg.to_radians())),
                    Fx::ZERO,
                    fx(clear),
                );
                println!(
                    "pitch {deg} clear {clear}: radius {:.2} centre {:.2} eye ({:.2},{:.2}) share {:.2}",
                    f(b.radius),
                    f(b.centre),
                    -f(e.x),
                    f(e.y),
                    f(sim::camera::let_out_share(pitch, Fx::ZERO, fx(clear)))
                );
            }
        }
        "walk" => {
            let n = |i: usize, d: f32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
            let class = match args.get(5).map(String::as_str).unwrap_or("all") {
                "all" => None,
                name => Some(
                    sim::class::MOVERS
                        .into_iter()
                        .find(|c| format!("{c:?}").eq_ignore_ascii_case(name))
                        .expect("a mover"),
                ),
            };
            let classes: Vec<Class> = class.map_or(sim::class::MOVERS.to_vec(), |c| vec![c]);
            for c in classes {
                walk(
                    arena,
                    c,
                    n(2, 0.0),
                    n(3, 0.0),
                    n(4, 900.0) as usize,
                    args.get(6).and_then(|s| s.parse().ok()),
                );
            }
        }
        _ => eprintln!("usage: slopewalk scan|walk underfall ..."),
    }
}

fn scan(arena: ArenaId, step: f32) {
    let w = world(arena, Class::Champion);
    let o = w.map_origin();
    let steepest = f(sim::tuning::terrain_steepest());
    println!(
        "terrain_steepest = {steepest:.3} ({:.1} deg)",
        steepest.atan().to_degrees()
    );
    println!("origin = ({:.1}, {:.1}, {:.1})", f(o.x), f(o.y), f(o.z));
    let mut hist = [0usize; 12];
    let mut x = -900.0;
    while x < 900.0 {
        let mut z = -300.0;
        while z < 1400.0 {
            let (gx, gz) = gradient(&w, x, z);
            let g = gx.hypot(gz);
            hist[((g / 0.25) as usize).min(11)] += 1;
            // A start: ground that is steep, with an easier approach 5 m
            // downhill, so the walk arrives at the slope rather than starting
            // on it.
            if g > steepest * 0.85 && g < steepest * 1.6 {
                let (dx, dz) = (-gx / g, -gz / g);
                let (ax, az) = (x + dx * 6.0, z + dz * 6.0);
                let (hx, hz) = gradient(&w, ax, az);
                if hx.hypot(hz) < 0.45 {
                    println!(
                        "steep {g:.2} ({:.0} deg) at ({:.0}, {:.0}) y {:.1}; approach from ({:.0}, {:.0}) y {:.1}",
                        g.atan().to_degrees(),
                        x + f(o.x),
                        z + f(o.z),
                        f(w.terrain().relief_at(sim::atlas::lower_land(fx(x), fx(z)))),
                        ax + f(o.x),
                        az + f(o.z),
                        f(w.terrain()
                            .relief_at(sim::atlas::lower_land(fx(ax), fx(az))))
                    );
                }
            }
            z += step;
        }
        x += step;
    }
    println!("gradient histogram (0.25 buckets): {hist:?}");
}

fn knobs() {
    // BASE=1 is the build before the slope band and the camera's floor
    // behind; CAM=0 or BAND=0 switch one of the two off.
    let base = std::env::var("BASE").is_ok();
    if base || std::env::var("BAND").is_ok_and(|v| v == "0") {
        sim::oven::set_scalar(sim::oven::Scalar::SlopeBand, 0);
    }
    if base || std::env::var("CAM").is_ok_and(|v| v == "0") {
        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
    }
    // BEHIND=0 / RISE=0: one of the camera's two parts off, the other on.
    if std::env::var("BEHIND").is_ok_and(|v| v == "0") {
        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
    }
    if std::env::var("RISE").is_ok_and(|v| v == "0") {
        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
    }
    if let Ok(v) = std::env::var("SLIDE") {
        sim::oven::set_scalar(
            sim::oven::Scalar::SlopeSlideBack,
            (v.parse::<f32>().unwrap() * 65536.0) as i32,
        );
    }
    // ROUND=0: the per-axis slope limit of old.
    if std::env::var("ROUND").is_ok_and(|v| v == "0") {
        sim::oven::set_scalar(sim::oven::Scalar::SlopeRound, 0);
    }
    if let Ok(v) = std::env::var("RISE_M") {
        sim::oven::set_view(
            sim::oven::ViewKnob::EyeRise,
            (v.parse::<f32>().unwrap() * 65536.0) as i32,
        );
    }
}

/// The height of the crest the land leads to from here: up the gradient in
/// half-metre steps until it eases under a quarter, after at least three
/// metres of climbing.
fn crest(w: &World, mut x: f32, mut z: f32) -> f32 {
    let t = w.terrain();
    let y0 = f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
    for _ in 0..600 {
        let (gx, gz) = gradient(w, x, z);
        let g = gx.hypot(gz);
        let y = f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
        if g < 0.25 && y - y0 > 3.0 {
            return y;
        }
        if g < 1e-3 {
            return y;
        }
        x += gx / g * 0.5;
        z += gz / g * 0.5;
    }
    f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))))
}

fn walk(arena: ArenaId, class: Class, mx: f32, mz: f32, frames: usize, pitch_deg: Option<f32>) {
    knobs();
    let verbose = std::env::var("VERB").is_ok();
    let mut w = world(arena, class);
    let o = w.map_origin();
    // LOCAL=1: X Z are the place's own coordinates (as `SHOT_AT`'s), not the
    // map's. FACE=deg: face that way (round from +x toward +z) and keep to it,
    // rather than turning up the gradient.
    let (x, z) = if std::env::var("LOCAL").is_ok() {
        (mx, mz)
    } else {
        (mx - f(o.x), mz - f(o.z))
    };
    let face = std::env::var("FACE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .map(f32::to_radians);
    let (gx, gz) = gradient(&w, x, z);
    let mut yaw = face.unwrap_or(gz.atan2(gx));
    let ground = w.terrain();
    let y = ground.relief_at(sim::atlas::lower_land(fx(x), fx(z)));
    let top = crest(&w, x, z);
    w.players[0].pos = V3::new(fx(x), y, fx(z));
    w.players[0].vel = V3::ZERO;
    w.players[0].grounded = true;
    w.players[1].pos = V3::new(fx(x + 80.0), y, fx(z));
    let mut rig = CameraRig::new(RigConfig::default());
    let body = f(sim::tuning::body_height());
    let tan_half = (RigConfig::default().fov * 0.5).tan();
    let (mut min_d, mut min_arm, mut max_share) = (f32::MAX, f32::MAX, 0.0f32);
    let mut stall_at = None;
    let mut still = 0;
    let mut reached = None;
    let mut trail: Vec<[f32; 3]> = Vec::new();
    let mut rest: Vec<(f32, f32)> = Vec::new();
    for i in 0..frames {
        // Up the land's own gradient, wherever it turns.
        let p = &w.players[0];
        let (sx, sz) = gradient(&w, f(p.pos.x), f(p.pos.z));
        let slope = sx.hypot(sz);
        if slope > 0.05 && face.is_none() {
            yaw = sz.atan2(sx);
        }
        // Looking along the ground, as a player walking up it does.
        let pitch = pitch_deg.map_or(slope.atan().clamp(0.0, 0.9), f32::to_radians);
        w.advance([
            Input::looking_at(
                Input::W,
                view::aim_from_radians(yaw),
                view::pitch_from_radians(pitch),
            ),
            Input::default(),
        ]);
        let p = &w.players[0];
        let framing = rig.update_around(
            DT,
            [f(p.pos.x), f(p.pos.y), f(p.pos.z)],
            yaw,
            pitch,
            Surroundings {
                aloft: f(p.aloft),
                clear: f(p.clear),
                over: p.over,
                arena: w.terrain(),
                ..Default::default()
            },
        );
        let mid = [f(p.pos.x), f(p.pos.y) + body * 0.5, f(p.pos.z)];
        let d = ((framing.eye[0] - mid[0]).powi(2)
            + (framing.eye[1] - mid[1]).powi(2)
            + (framing.eye[2] - mid[2]).powi(2))
        .sqrt();
        let share = (body / (d * 2.0 * tan_half)).min(1.0) * (1.0 - framing.hidden);
        if i > 20 {
            min_d = min_d.min(d);
            min_arm = min_arm.min(rig.arm_fraction());
            max_share = max_share.max(share);
        }
        trail.push([f(p.pos.x), f(p.pos.y), f(p.pos.z)]);
        rest.push((d, share));
        if f(p.pos.y) >= top - 0.5 && reached.is_none() {
            reached = Some(i);
        }
        if f(p.vel.flat_len()) < 1.0 {
            still += 1;
            if still == 30 && stall_at.is_none() {
                stall_at = Some(i - 29);
            }
        } else {
            still = 0;
        }
        if verbose && i == 200 {
            println!(
                "EYE-FEET ({:.2},{:.2},{:.2}) yaw {:.1}deg pitch {:.1}deg clear {:.2} aloft {:.2}",
                framing.eye[0] - f(p.pos.x),
                framing.eye[1] - f(p.pos.y),
                framing.eye[2] - f(p.pos.z),
                yaw.to_degrees(),
                pitch.to_degrees(),
                f(p.clear),
                f(p.aloft)
            );
        }
        if verbose && (i % 10 == 0) {
            println!(
                "{i:4} ({:7.2},{:6.2},{:7.2}) v({:5.2},{:5.2}) {} clear {:5.2} slope {:4.2} eye {:5.2} arm {:4.2} hid {:4.2} share {:4.2}",
                f(p.pos.x),
                f(p.pos.y),
                f(p.pos.z),
                f(p.vel.flat_len()),
                f(p.vel.y),
                if p.grounded { "G" } else { "a" },
                f(p.clear),
                slope,
                d,
                rig.arm_fraction(),
                framing.hidden,
                share
            );
        }
        if reached.is_some() && i > reached.unwrap() + 30 {
            break;
        }
    }
    let end = *trail.last().unwrap();
    if verbose {
        let t = w.terrain();
        let p = &w.players[0];
        let (gx, gz) = gradient(&w, f(p.pos.x), f(p.pos.z));
        for k in 1..4 {
            let a = k as f32 * 0.05;
            let (ax, az) = (
                p.pos.x.add(fx(yaw.cos() * a)),
                p.pos.z.add(fx(yaw.sin() * a)),
            );
            println!(
                "  ahead {a:.2} m: floor {:.3} (here {:.3}) footing {:?}",
                f(t.relief_at(sim::atlas::lower_land(ax, az))),
                f(t.relief_at(sim::atlas::lower_land(p.pos.x, p.pos.z))),
                t.downhill(sim::atlas::lower_land(ax, az))
                    .map(|d| (f(d.x), f(d.z)))
            );
        }
        println!(
            "at the end: gradient ({gx:.2}, {gz:.2}), footing {:?}, solids near: {}",
            t.downhill(sim::atlas::lower_land(p.pos.x, p.pos.z))
                .map(|d| (f(d.x), f(d.z))),
            t.around(p.pos, Fx::from_int(3)).count()
        );
    }
    let back = trail[trail.len().saturating_sub(60)];
    let slid = ((end[0] - back[0]).hypot(end[2] - back[2]), end[1] - back[1]);
    let best = trail.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
    let tail = &rest[rest.len().saturating_sub(30)..];
    let (rest_d, rest_share) = (
        tail.iter().map(|r| r.0).sum::<f32>() / tail.len() as f32,
        tail.iter().map(|r| r.1).sum::<f32>() / tail.len() as f32,
    );
    println!(
        "{:<11} climb {:5.1}/{:5.1} m best {:5.1} top {:3} time {:>6} stall {:>5} last-second move {:4.2} m dy {:+5.2}  eye min {:4.2} arm min {:4.2} share max {:4.2}  | at rest: eye {:4.2} m, fills {:4.2}",
        format!("{class:?}"),
        end[1] - y.to_f32_for_render(),
        top - y.to_f32_for_render(),
        best - y.to_f32_for_render(),
        if reached.is_some() { "YES" } else { "no" },
        reached.map_or("-".into(), |r| format!("{:.1}s", r as f32 / 60.0)),
        stall_at.map_or("-".into(), |r| format!("{:.1}s", r as f32 / 60.0)),
        slid.0,
        slid.1,
        min_d,
        min_arm,
        max_share,
        rest_d,
        rest_share
    );
}

/// **How much ground only the diagonal let through**: over the place and its
/// surroundings, the land points whose slope is within the limit per axis but
/// not by the gradient's whole length.
fn diag(arena: ArenaId, step: f32) {
    let w = world(arena, Class::Champion);
    let t = w.terrain();
    let steepest = f(sim::tuning::terrain_steepest());
    let (mut land, mut axis_ok, mut round_ok, mut only_diag, mut steep_all) = (0, 0, 0, 0, 0);
    let (mut x, mut worst) = (-900.0f32, 0.0f32);
    while x < 900.0 {
        let mut z = -300.0;
        while z < 1400.0 {
            if t.on_land(sim::atlas::lower_land(fx(x), fx(z))) {
                let (gx, gz) = gradient(&w, x, z);
                let (a, r) = (gx.abs().max(gz.abs()), gx.hypot(gz));
                land += 1;
                if a <= steepest {
                    axis_ok += 1;
                }
                if r <= steepest {
                    round_ok += 1;
                }
                if a <= steepest && r > steepest {
                    only_diag += 1;
                    worst = worst.max(r);
                }
                if r > steepest {
                    steep_all += 1;
                }
            }
            z += step;
        }
        x += step;
    }
    println!(
        "limit {steepest:.2}; land samples {land} ({step} m grid): walkable per axis {axis_ok}, by length {round_ok}; only the diagonal let through {only_diag} ({:.2}% of land, {:.2}% of the old walkable ground; of steep ground {steep_all}: {:.1}% was open on the diagonal); steepest of those {worst:.2}",
        100.0 * only_diag as f32 / land as f32,
        100.0 * only_diag as f32 / axis_ok as f32,
        100.0 * only_diag as f32 / steep_all.max(1) as f32,
    );
}

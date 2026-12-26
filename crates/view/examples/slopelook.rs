//! **Where the fight camera's eye is, standing on land looking up it**
//! (2026-12-15): the eye, the floor under it and how much of the body shows,
//! for the knobs as they ship and with the slope camera off.
//!
//! ```text
//! cargo run --release -p view --example slopelook -- X Z yaw_deg pitch_rad [map]
//! ```
//! `X Z` are the place's own coordinates (as `SHOT_AT`'s) unless `map`.

use sim::arena::ArenaId;
use sim::{Class, Fx, Input, V3, World};
use view::camera::{CameraRig, RigConfig, Surroundings};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}
fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "cost" {
        return cost();
    }
    if a[0] == "scan" {
        return scan(a[1].parse().unwrap(), a[2].parse().unwrap());
    }
    let n = |i: usize| a[i].parse::<f32>().unwrap();
    let (yaw, pitch) = (n(2).to_radians(), n(3));
    let map = a.get(4).is_some_and(|s| s == "map");
    {
        let w = World::arrive(
            [Class::Champion, Class::Bulwark],
            Default::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let t = w.terrain();
        let h = |x: f32, z: f32| f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
        let o = w.map_origin();
        let (x, z) = if map {
            (n(0) - f(o.x), n(1) - f(o.z))
        } else {
            (n(0), n(1))
        };
        let (gx, gz) = (h(x + 0.5, z) - h(x - 0.5, z), h(x, z + 0.5) - h(x, z - 0.5));
        println!(
            "land {:.2} gradient {:.2} uphill yaw {:.1} deg",
            h(x, z),
            gx.hypot(gz),
            gz.atan2(gx).to_degrees()
        );
    }
    for base in [true, false] {
        if base {
            sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
            sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
        } else {
            sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 393216);
            sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 196608);
            if let Ok(v) = std::env::var("RISE_M") {
                sim::oven::set_view(
                    sim::oven::ViewKnob::EyeRise,
                    (v.parse::<f32>().unwrap() * 65536.0) as i32,
                );
            }
            if let Ok(v) = std::env::var("SHARE") {
                sim::oven::set_view(
                    sim::oven::ViewKnob::EyeRiseShare,
                    (v.parse::<f32>().unwrap() * 65536.0) as i32,
                );
            }
            if let Ok(v) = std::env::var("BEHIND_M") {
                sim::oven::set_view(
                    sim::oven::ViewKnob::EyeBubbleBehind,
                    (v.parse::<f32>().unwrap() * 65536.0) as i32,
                );
            }
        }
        let mut w = World::arrive(
            [Class::Champion, Class::Bulwark],
            Default::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let o = w.map_origin();
        let (x, z) = if map {
            (n(0) - f(o.x), n(1) - f(o.z))
        } else {
            (n(0), n(1))
        };
        let t = w.terrain();
        let y = t.relief_at(sim::atlas::lower_land(fx(x), fx(z)));
        w.players[0].pos = V3::new(fx(x), y, fx(z));
        w.players[1].pos = V3::new(fx(x + 80.0), y, fx(z));
        let look = Input::looking_at(
            0,
            view::aim_from_radians(yaw),
            view::pitch_from_radians(pitch),
        );
        let mut rig = CameraRig::new(RigConfig::default());
        let mut fr = None;
        for _ in 0..60 {
            w.advance([look, Input::default()]);
            let p = &w.players[0];
            fr = Some(rig.update_around(
                1.0 / 60.0,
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
            ));
        }
        let p = &w.players[0];
        let fr = fr.unwrap();
        let t = w.terrain();
        let e = fr.eye;
        let floor = f(t.relief_at(sim::atlas::lower_land(fx(e[0]), fx(e[2]))));
        let body = f(sim::tuning::body_height());
        println!(
            "{} feet ({:.2},{:.2},{:.2}) eye-feet ({:.2},{:.2},{:.2}) floor under eye {:.2} (eye over it {:+.2}) arm {:.2} hidden {:.2} first_person {:.2} clear {:.2}",
            if base { "base " } else { "ships" },
            f(p.pos.x),
            f(p.pos.y),
            f(p.pos.z),
            e[0] - f(p.pos.x),
            e[1] - f(p.pos.y),
            e[2] - f(p.pos.z),
            floor,
            e[1] - floor,
            rig.arm_fraction(),
            fr.hidden,
            fr.first_person,
            f(p.clear),
        );
        // Where the body's middle falls on screen, in thirds of the height
        // from the bottom (0 bottom, 1 top), by the fov.
        let fov = RigConfig::default().fov;
        let look_d = [
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        ];
        for (name, h) in [("feet", 0.0), ("head", body)] {
            let d = [f(p.pos.x) - e[0], f(p.pos.y) + h - e[1], f(p.pos.z) - e[2]];
            let fwd = d[0] * look_d[0] + d[1] * look_d[1] + d[2] * look_d[2];
            // up vector: perpendicular to look in the vertical plane.
            let up = [
                -yaw.cos() * pitch.sin(),
                pitch.cos(),
                -yaw.sin() * pitch.sin(),
            ];
            let u = d[0] * up[0] + d[1] * up[1] + d[2] * up[2];
            let v = 0.5 + 0.5 * (u / fwd) / (fov * 0.5).tan();
            println!(
                "      {name} at {:.2} of screen height from the bottom (fwd {:.1} m)",
                v, fwd
            );
        }
    }
}

/// `scan`: the drawn eye over every steep spot, facing up it at a pitch; the
/// ones where the eye is not clear of the land under it.
#[allow(dead_code)]
pub fn scan(pitch: f32, step: f32) {
    if std::env::var("BASE").is_ok() {
        sim::oven::set_view(sim::oven::ViewKnob::EyeBubbleBehind, 0);
        sim::oven::set_view(sim::oven::ViewKnob::EyeRise, 0);
    }
    if let Ok(v) = std::env::var("RISE_M") {
        sim::oven::set_view(
            sim::oven::ViewKnob::EyeRise,
            (v.parse::<f32>().unwrap() * 65536.0) as i32,
        );
    }
    if let Ok(v) = std::env::var("BEHIND_M") {
        sim::oven::set_view(
            sim::oven::ViewKnob::EyeBubbleBehind,
            (v.parse::<f32>().unwrap() * 65536.0) as i32,
        );
    }
    if let Ok(v) = std::env::var("SHARE") {
        sim::oven::set_view(
            sim::oven::ViewKnob::EyeRiseShare,
            (v.parse::<f32>().unwrap() * 65536.0) as i32,
        );
    }
    let mut worst = (f32::MAX, 0.0, 0.0);
    let (mut n, mut bad) = (0, 0);
    let mut x = -900.0;
    while x < 900.0 {
        let mut z = -300.0;
        while z < 1400.0 {
            let mut w = World::arrive(
                [Class::Champion, Class::Bulwark],
                Default::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            let t = w.terrain();
            let h = |x: f32, z: f32| f(t.relief_at(sim::atlas::lower_land(fx(x), fx(z))));
            let (gx, gz) = (h(x + 0.5, z) - h(x - 0.5, z), h(x, z + 0.5) - h(x, z - 0.5));
            if gx.hypot(gz) > 0.2
                && gx.hypot(gz) < 1.2
                && w.terrain().on_land(sim::atlas::lower_land(fx(x), fx(z)))
            {
                let yaw = gz.atan2(gx);
                let y = t.relief_at(sim::atlas::lower_land(fx(x), fx(z)));
                w.players[0].pos = V3::new(fx(x), y, fx(z));
                w.players[1].pos = V3::new(fx(x + 80.0), y, fx(z));
                let look = Input::looking_at(
                    0,
                    view::aim_from_radians(yaw),
                    view::pitch_from_radians(pitch),
                );
                let mut rig = CameraRig::new(RigConfig::default());
                let mut fr = None;
                for _ in 0..60 {
                    w.advance([look, Input::default()]);
                    let p = &w.players[0];
                    fr = Some(rig.update_around(
                        1.0 / 60.0,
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
                    ));
                }
                let e = fr.unwrap().eye;
                let over = e[1]
                    - f(w
                        .terrain()
                        .relief_at(sim::atlas::lower_land(fx(e[0]), fx(e[2]))));
                if f(w.players[0].clear) > 0.3 {
                    let p = &w.players[0];
                    let fov = RigConfig::default().fov;
                    let ld = [
                        yaw.cos() * pitch.cos(),
                        pitch.sin(),
                        yaw.sin() * pitch.cos(),
                    ];
                    let up = [
                        -yaw.cos() * pitch.sin(),
                        pitch.cos(),
                        -yaw.sin() * pitch.sin(),
                    ];
                    let body = f(sim::tuning::body_height());
                    let on = |h: f32| {
                        let d = [f(p.pos.x) - e[0], f(p.pos.y) + h - e[1], f(p.pos.z) - e[2]];
                        let fw = d[0] * ld[0] + d[1] * ld[1] + d[2] * ld[2];
                        0.5 + 0.5 * ((d[0] * up[0] + d[1] * up[1] + d[2] * up[2]) / fw)
                            / (fov * 0.5).tan()
                    };
                    let back = ((e[0] - f(p.pos.x)).powi(2) + (e[2] - f(p.pos.z)).powi(2)).sqrt();
                    println!(
                        "{x:.0} {z:.0} slope {:.2} clear {:.2} back {back:.2} up {:.2} head {:.2} feet {:.2}",
                        gx.hypot(gz),
                        f(p.clear),
                        e[1] - f(p.pos.y),
                        on(body),
                        on(0.0)
                    );
                }
                n += 1;
                if over < 0.5 {
                    bad += 1;
                    if std::env::var("LIST").is_ok() {
                        let p = &w.players[0];
                        println!(
                            "  ({x:.0},{z:.0}) slope {:.2} yaw {:.1} eye-feet {:.2},{:.2},{:.2} over {over:.2} clear {:.2}",
                            gx.hypot(gz),
                            yaw.to_degrees(),
                            e[0] - f(p.pos.x),
                            e[1] - f(p.pos.y),
                            e[2] - f(p.pos.z),
                            f(p.clear)
                        );
                    }
                }
                if over < worst.0 {
                    worst = (over, x, z);
                }
            }
            z += step;
        }
        x += step;
    }
    println!(
        "scanned {n}, eye within 0.5 m of or under the land: {bad}, worst {:.2} m over at ({:.0},{:.0})",
        worst.0, worst.1, worst.2
    );
}

/// `cost`: the camera's frame on a steep slope (`CameraRig::update_around`,
/// which asks the eye of `sim::camera`), the rise's share off and on in
/// alternating rounds on the one tree.
pub fn cost() {
    let mut w = World::arrive(
        [Class::Champion, Class::Bulwark],
        Default::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let (x, z) = (228.0, 300.0);
    let y = w.terrain().relief_at(sim::atlas::lower_land(fx(x), fx(z)));
    w.players[0].pos = V3::new(fx(x), y, fx(z));
    w.players[1].pos = V3::new(fx(x + 80.0), y, fx(z));
    let (yaw, pitch) = ((-38.1f32).to_radians(), 0.75f32);
    let look = Input::looking_at(
        0,
        view::aim_from_radians(yaw),
        view::pitch_from_radians(pitch),
    );
    for _ in 0..90 {
        w.advance([look, Input::default()]);
    }
    let p = &w.players[0];
    let (pos, aloft, clear) = (
        [f(p.pos.x), f(p.pos.y), f(p.pos.z)],
        f(p.aloft),
        1.6f32.min(f(p.clear)),
    );
    for round in 0..5 {
        for on in [false, true] {
            sim::oven::set_view(sim::oven::ViewKnob::EyeRiseShare, if on { 9830 } else { 0 });
            let mut rig = CameraRig::new(RigConfig::default());
            let n = 200_000;
            let t = std::time::Instant::now();
            let mut sink = 0.0f32;
            for _ in 0..n {
                let fr = rig.update_around(
                    1.0 / 60.0,
                    pos,
                    yaw,
                    pitch,
                    Surroundings {
                        aloft,
                        clear,
                        arena: w.terrain(),
                        ..Default::default()
                    },
                );
                sink += fr.eye[1];
            }
            let ns = t.elapsed().as_secs_f64() * 1e9 / n as f64;
            println!(
                "round {round} {}: {ns:.0} ns a camera frame ({sink:.0})",
                if on { "share on " } else { "share off" }
            );
        }
    }
}

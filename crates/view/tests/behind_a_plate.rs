//! **A raised plate between the eye and the fighter** (`sim::heave`): the eye
//! goes up and over, or comes in, and never by a jump.

use sim::{Fx, Input, V3, World};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Looking a little down, as a fight is looked at.
const PITCH: f32 = -0.15;

fn look(yaw: f32) -> Input {
    Input::looking_at(
        0,
        view::aim_from_radians(yaw),
        view::pitch_from_radians(PITCH),
    )
}

struct Watch {
    rig: view::CameraRig,
    was: World,
}

impl Watch {
    fn new(w: &World) -> Watch {
        Watch {
            rig: view::CameraRig::new(view::camera::RigConfig::default()),
            was: w.clone(),
        }
    }
    /// The drawn eye, the fighter's feet, and how far the rig has taken their
    /// body away for being too close to it, this frame.
    fn frame(&mut self, w: &World, yaw: f32) -> ([f32; 3], [f32; 3], f32) {
        let p = view::interpolate(&self.was, w, 1.0).players[0];
        self.was = w.clone();
        let around = view::Surroundings {
            aloft: p.aloft,
            clear: p.clear,
            over: p.over,
            arena: w.terrain(),
            ..Default::default()
        };
        let framing = self
            .rig
            .update_around(1.0 / 60.0, p.pos, yaw, PITCH, around);
        (framing.eye, p.pos, framing.crowding)
    }
}

/// Is the line from the eye to the fighter's middle through the ground?
fn hidden(w: &World, eye: [f32; 3], feet: [f32; 3]) -> bool {
    let ground = w.terrain();
    let middle = [
        feet[0],
        feet[1] + f(sim::tuning::body_height()) * 0.5,
        feet[2],
    ];
    (1..=96).any(|i| {
        let t = i as f32 / 96.0;
        let at: [f32; 3] = std::array::from_fn(|k| middle[k] + (eye[k] - middle[k]) * t);
        let under = ground.relief_at(V3::new(fx(at[0]), fx(at[1]), fx(at[2])));
        at[1] < f(under) - 0.05
    })
}

/// Is the fighter's middle below the bottom of the screen?
fn off_screen(eye: [f32; 3], feet: [f32; 3], yaw: f32) -> bool {
    let middle = feet[1] + f(sim::tuning::body_height()) * 0.5;
    let ahead = (feet[0] - eye[0]) * yaw.cos() + (feet[2] - eye[2]) * yaw.sin();
    let down = (eye[1] - middle).atan2(ahead.max(0.01));
    down + PITCH > view::camera::RigConfig::default().fov * 0.5
}

/// Stood at a point of the map, on whatever is there.
fn stand(w: &mut World, x: Fx, z: Fx) {
    let o = w.map_origin();
    let ground = w.terrain();
    let up = V3::new(x.sub(o.x), Fx::from_int(40), z.sub(o.z));
    let p = &mut w.players[0];
    p.pos = V3::new(up.x, ground.floor_below(up), up.z);
    p.vel = V3::ZERO;
    p.fall_over = Fx::ZERO;
    p.grounded = true;
}

fn settled() -> World {
    let mut w = World::heave_range([sim::class::MOVERS[0]; 2]);
    for _ in 0..2400 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    w
}

#[derive(Default, Debug)]
struct Count {
    frames: u32,
    hidden: u32,
    low: u32,
}

impl Count {
    fn see(&mut self, w: &World, eye: [f32; 3], feet: [f32; 3], yaw: f32) {
        self.frames += 1;
        self.hidden += hidden(w, eye, feet) as u32;
        self.low += off_screen(eye, feet, yaw) as u32;
    }
    fn shares(&self) -> (f32, f32) {
        let of = |n: u32| 100.0 * n as f32 / self.frames as f32;
        (of(self.hidden), of(self.low))
    }
}

/// How far the drawn eye may stand from the aimed one over broken ground,
/// standing still, in metres.
const APART: f32 = 0.25;

/// How much of the time he may be behind the ground, in frames of a hundred.
/// It was 3.2 with the eye as it was. What is left is mostly an edge within a
/// metre or two behind him, which no eye clears without going into him or
/// putting him under the screen.
const HIDDEN: f32 = 2.5;

/// Over spots all along the settled line, eight headings each.
#[test]
fn on_the_settled_line_the_ground_does_not_hide_him() {
    let w = settled();
    let line = sim::heave::RANGE_LINE;
    let long = sim::heave::length(line).to_int();
    let mut count = Count::default();
    let (mut crowded, mut parted) = (0, 0.0f32);
    for s in (30..long - 20).step_by(7) {
        for off in [-10, -7, -4, -2, 0, 2, 4, 7, 10] {
            let (at, way) = sim::heave::along(line, Fx::from_int(s));
            let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
            let spot = at.add(across.scale(Fx::from_int(off)));
            for k in 0..8 {
                let yaw = k as f32 * std::f32::consts::TAU / 8.0;
                let mut v = w.clone();
                for _ in 0..90 {
                    stand(&mut v, spot.x, spot.z);
                    v.advance([look(yaw), Input::new(0)]);
                }
                let mut watch = Watch::new(&v);
                let (eye, feet, crowding) = watch.frame(&v, yaw);
                count.see(&v, eye, feet, yaw);
                crowded += (crowding > 0.5) as u32;
                // And the eye drawn is the eye aimed from.
                let q = v.players[0];
                let aimed = sim::camera::eye_under(
                    q.pos,
                    look(yaw),
                    q.aloft,
                    q.clear,
                    q.over,
                    &v.terrain(),
                );
                let aimed = [f(aimed.x), f(aimed.y), f(aimed.z)];
                let apart = (0..3)
                    .map(|i| (aimed[i] - eye[i]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                parted = parted.max(apart);
            }
        }
    }
    let (hid, low) = count.shares();
    println!(
        "settled: {} views, hidden {hid:.2}%, under the screen {low:.2}%, body taken \
         away in {crowded}, drawn and aimed eyes at most {parted:.3} m apart",
        count.frames
    );
    assert!(hid < HIDDEN, "{hid}");
    assert!(low < 0.5, "{low}");
    assert_eq!(crowded, 0);
    assert!(parted < APART, "{parted}");
}

/// The most the eye may move in a frame beyond the fighter, in metres: it
/// comes in at a twenty-fifth of its 9 m arm a frame, and rises 0.12 m. (The
/// rig's own rules already moved it 0.35.)
const STEP: f32 = 0.45;

/// Stood beside the line as it rises past, and walked about on it settled.
#[test]
fn the_eye_never_jumps_over_the_plates() {
    let line = sim::heave::RANGE_LINE;
    let mut count = Count::default();
    let (mut jump, mut travel) = (0.0f32, 0.0f32);
    let mut frames = 0u32;
    let mut go = |w: &mut World, frames_in: u32, yaw: f32, buttons: u16, held: Option<(Fx, Fx)>| {
        let mut watch = Watch::new(w);
        let mut was: Option<[f32; 3]> = None;
        for k in 0..frames_in {
            if let Some((x, z)) = held {
                // Stood, not thrown: a spot, and whatever the ground does.
                if k == 0 {
                    stand(w, x, z);
                }
            }
            let input = Input::looking_at(
                buttons,
                view::aim_from_radians(yaw),
                view::pitch_from_radians(PITCH),
            );
            w.advance([input, Input::new(0)]);
            let (eye, feet, _) = watch.frame(w, yaw);
            let rel: [f32; 3] = std::array::from_fn(|i| eye[i] - feet[i]);
            if let Some(b) = was {
                let d = (0..3).map(|i| (rel[i] - b[i]).powi(2)).sum::<f32>().sqrt();
                jump = jump.max(d);
                travel += (rel[1] - b[1]).abs();
                frames += 1;
            }
            was = Some(rel);
            count.see(w, eye, feet, yaw);
        }
    };
    // As the head comes by.
    let fresh = World::heave_range([sim::class::MOVERS[0]; 2]);
    for s in [40, 70, 100, 130, 160] {
        for off in [-6, -2, 2, 6] {
            for k in 0..4 {
                let (at, way) = sim::heave::along(line, Fx::from_int(s));
                let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
                let spot = at.add(across.scale(Fx::from_int(off)));
                let yaw = f(way.z).atan2(f(way.x)) + k as f32 * std::f32::consts::FRAC_PI_2;
                let mut w = fresh.clone();
                // Until the head is nearly there: 20 m short of the start, at
                // 10 m a second.
                for _ in 0..(s + 20 - 15) * 6 {
                    w.advance([look(yaw), Input::new(0)]);
                }
                go(&mut w, 300, yaw, 0, Some((spot.x, spot.z)));
            }
        }
    }
    // And walking over it, along it and across it, settled.
    let w = settled();
    for s in [50, 90, 130, 170] {
        for (off, turn) in [(0, 0.0), (-12, 1.57), (12, -1.57), (-8, 0.7), (8, -0.7)] {
            let (at, way) = sim::heave::along(line, Fx::from_int(s));
            let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
            let spot = at.add(across.scale(Fx::from_int(off)));
            let yaw = f(way.z).atan2(f(way.x)) + turn;
            let mut v = w.clone();
            stand(&mut v, spot.x, spot.z);
            for _ in 0..60 {
                v.advance([look(yaw), Input::new(0)]);
            }
            go(&mut v, 420, yaw, Input::W, None);
        }
    }
    let (hid, low) = count.shares();
    let a_second = travel * 60.0 / frames as f32;
    println!(
        "rising and walked: {} frames, hidden {hid:.2}%, under the screen {low:.2}%, \
         largest move in a frame {jump:.3} m, {a_second:.3} m of rise and fall a second",
        count.frames
    );
    // It was 5.0, with the slabs rising behind him.
    assert!(hid < 3.5, "{hid}");
    assert!(low < 0.5, "{low}");
    // The ground alone moves a fighter's eye 0.22 m a second.
    assert!(a_second < 0.7, "{a_second}");
    assert!(jump < STEP, "{jump}");
}

#[test]
fn zz_pick() {
    use sim::oven::{ViewKnob as V, set_view};
    if std::env::var("OLD").is_ok() {
        set_view(V::PlateRiseShare, 0);
        set_view(V::PlateNearest, 65536);
    }
    let mut base = World::heave_range([sim::Class::Champion, sim::Class::Elementalist]);
    for _ in 0..1800 {
        base.advance([look(0.0), Input::new(0)]);
    }
    let step = |w: &mut World, watch: &mut Watch, deg: i32, held: u16| {
        let yaw = (deg as f32).to_radians();
        w.advance([
            Input::looking_at(
                held,
                view::aim_from_radians(yaw),
                view::pitch_from_radians(PITCH),
            ),
            Input::new(0),
        ]);
        let (eye, feet, _) = watch.frame(w, yaw);
        hidden(w, eye, feet) as u8
    };
    for a in (0..360).step_by(30) {
        for n in [30, 60, 100, 150] {
            for b in (0..360).step_by(45) {
                let mut w = base.clone();
                let mut watch = Watch::new(&w);
                for _ in 0..n {
                    step(&mut w, &mut watch, a, Input::W);
                }
                let mut h = 0;
                for _ in 0..90 {
                    h = step(&mut w, &mut watch, b, 0);
                }
                println!("PICK {a} {n} {b} {} {h}", w.frame);
            }
        }
    }
}

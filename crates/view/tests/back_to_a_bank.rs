//! **With their back to land too steep to walk, a fighter has the camera with
//! them** (2026-12-24, from a film of a slide). The drawn eye rode over the land
//! nine metres behind however high it was: twenty metres over a fighter
//! sliding down a bank, a hundred over one under the valley's cliffs. It comes
//! in, as it does for a wall.

use sim::{Class, Fx, Input, V3, World};

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}
fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion; 2],
        Default::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w.bred.on = false;
    w
}

fn put(w: &mut World, x: f32, y: f32, z: f32) {
    let o = w.map_origin();
    let p = &mut w.players[0];
    p.pos = V3::new(fx(x).sub(o.x), fx(y).sub(o.y), fx(z).sub(o.z));
    p.vel = V3::ZERO;
    p.grounded = false;
}

struct Seen {
    framing: view::camera::Framing,
    pos: [f32; 3],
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
    /// One frame of the drawn camera on the world as it is now.
    fn frame(&mut self, w: &World, yaw: f32, pitch: f32) -> Seen {
        let p = view::interpolate(&self.was, w, 1.0).players[0];
        self.was = w.clone();
        let around = view::Surroundings {
            aloft: p.aloft,
            clear: p.clear,
            arena: w.terrain(),
            ..Default::default()
        };
        Seen {
            framing: self
                .rig
                .update_around(1.0 / 60.0, p.pos, yaw, pitch, around),
            pos: p.pos,
        }
    }
}

fn look(yaw: f32, pitch: f32) -> Input {
    Input::looking_at(
        0,
        view::aim_from_radians(yaw),
        view::pitch_from_radians(pitch),
    )
}

/// How far the eye may stand over the feet, in metres. Nine metres back over the
/// steepest walk there is, it stands ten over them, as it always has; land a
/// little steeper than that takes it in by degrees. (It was a hundred and two.)
const MOST: f32 = 15.0;

#[test]
fn under_steep_land_the_eye_is_not_lifted_over_it() {
    for (arena, x0, x1, z0, z1) in [
        (sim::arena::ArenaId::UNDERFALL, -300, 0, 60, 640),
        (sim::arena::ArenaId::HEARTH, -400, 400, -400, 400),
    ] {
        let mut w = World::arrive([Class::Champion; 2], Default::default(), arena, None, 1);
        w.monsters = [None; sim::monster::MAX_MONSTERS];
        w.bred.on = false;
        let (g, o) = (w.terrain(), w.map_origin());
        let (mut asked, mut worst) = (0, (0.0f32, 0, 0));
        for z in (z0..z1).step_by(12) {
            for x in (x0..x1).step_by(12) {
                let (lx, lz) = (Fx::from_int(x).sub(o.x), Fx::from_int(z).sub(o.z));
                let standable = g.on_land(sim::atlas::lower_land(lx, lz))
                    && g.downhill(sim::atlas::lower_land(lx, lz)).is_none()
                    && g.water_depth_at(sim::atlas::lower_land(lx, lz)).is_none();
                if !standable {
                    continue;
                }
                let y = g.relief_at(sim::atlas::lower_land(lx, lz));
                // Away from the highest land nine metres off.
                let (h, a) = (0..16)
                    .map(|k| {
                        let a = k as f32 * std::f32::consts::TAU / 16.0;
                        let (bx, bz) = (lx.sub(fx(9.0 * a.cos())), lz.sub(fx(9.0 * a.sin())));
                        (f(g.relief_at(sim::atlas::lower_land(bx, bz)).sub(y)), a)
                    })
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap();
                if h < 6.0 {
                    continue;
                }
                let mut v = w.clone();
                let p = &mut v.players[0];
                (p.pos, p.vel, p.grounded) = (V3::new(lx, y, lz), V3::ZERO, true);
                let mut watch = Watch::new(&v);
                let mut up = 0.0;
                for _ in 0..60 {
                    v.advance([look(a, -0.05), Input::new(0)]);
                    let s = watch.frame(&v, a, -0.05);
                    up = s.framing.eye[1] - s.pos[1];
                }
                asked += 1;
                if up > worst.0 {
                    worst = (up, x, z);
                }
            }
        }
        println!("{arena:?}: {asked} places, the eye at most {worst:?} over the feet");
        assert!(asked > 50, "{asked}");
        assert!(worst.0 < MOST, "{worst:?}");
    }
}

/// **The longest bank there is to slide down now** (as `sim/tests/slides.rs`
/// finds it), found and not named: the
/// land is moved by whoever builds on it, and a test of the slide is not a claim
/// on any of it. From every fourteen metres of a map, down the way the land
/// falls until it can be stood on, clear of anything solid. (The 37 seconds were
/// 82 m from (-260, 340) in the Underfall.)
fn longest_bank(w: &World) -> (f32, f32) {
    let (g, o) = (w.terrain(), w.map_origin());
    let mut best = (0.0f32, (0.0f32, 0.0f32));
    for iz in -30..60 {
        for ix in -30..30 {
            let (mx, mz) = (Fx::from_int(ix * 14), Fx::from_int(iz * 14));
            let (mut x, mut z) = (mx.sub(o.x), mz.sub(o.z));
            if !g.on_land(sim::atlas::lower_land(x, z)) {
                continue;
            }
            let from = g.relief_at(sim::atlas::lower_land(x, z));
            let mut low = from;
            for _ in 0..200 {
                let Some(down) = g.downhill(sim::atlas::lower_land(x, z)) else {
                    break;
                };
                let next = (x.add(down.x), z.add(down.z));
                let y = g.relief_at(sim::atlas::lower_land(next.0, next.1));
                let feet = V3::new(next.0, y, next.1);
                let fell = low.sub(y);
                // A step to and fro, a cliff, a thing in the way or the edge.
                let clear = g.on_land(sim::atlas::lower_land(next.0, next.1))
                    && fell > Fx::ZERO
                    && fell < sim::tuning::terrain_cliff()
                    && g.ground_under(feet.add(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO))) == y;
                if !clear {
                    break;
                }
                (x, z, low) = (next.0, next.1, y);
            }
            let drop = f(from.sub(low));
            if g.downhill(sim::atlas::lower_land(x, z)).is_none() && drop > best.0 {
                best = (drop, (f(mx), f(mz)));
            }
        }
    }
    println!("the longest bank: {:.0} m down, from {:?}", best.0, best.1);
    assert!(best.0 > 25.0, "no bank worth sliding down: {best:?}");
    best.1
}

/// Down a bank, looking out from it and then all the way round: the eye stays
/// by them, and never jumps.
#[test]
fn through_a_slide_the_eye_stays_by_them_and_does_not_jump() {
    let mut w = world();
    let (x, z) = longest_bank(&w);
    let o = w.map_origin();
    let (lx, lz) = (fx(x).sub(o.x), fx(z).sub(o.z));
    let ground = w.terrain();
    let out = ground
        .downhill(sim::atlas::lower_land(lx, lz))
        .expect("a bank");
    let out = f(out.z).atan2(f(out.x));
    put(
        &mut w,
        x,
        f(ground.relief_at(sim::atlas::lower_land(lx, lz)).add(o.y)) + 1.0,
        z,
    );
    for _ in 0..90 {
        w.advance([look(out, -0.05), Input::new(0)]);
    }
    assert!(w.players[0].banked > 0, "on the bank");
    let mut watch = Watch::new(&w);
    let mut was: Option<[f32; 3]> = None;
    let (mut jump, mut up) = (0.0f32, 0.0f32);
    for k in 0..300 {
        // A turn all the way round in three seconds, from the second.
        let yaw = out + (k as f32 - 60.0).clamp(0.0, 180.0) / 180.0 * std::f32::consts::TAU;
        w.advance([look(yaw, -0.05), Input::new(0)]);
        let s = watch.frame(&w, yaw, -0.05);
        let e = s.framing.eye;
        let rel = [e[0] - s.pos[0], e[1] - s.pos[1], e[2] - s.pos[2]];
        if let Some(b) = was {
            let d = (0..3).map(|i| (rel[i] - b[i]).powi(2)).sum::<f32>().sqrt();
            jump = jump.max(d);
        }
        up = up.max(rel[1]);
        was = Some(rel);
        if k % 30 == 0 {
            println!(
                "{k}: back {:.2} up {:.2} hidden {:.2}",
                rel[0].hypot(rel[2]),
                rel[1],
                s.framing.hidden
            );
        }
    }
    println!("at most {up:.2} m over the feet; the largest move in a frame {jump:.2} m");
    assert!(up < 13.0, "{up}");
    assert!(jump < 1.0, "{jump}");
}

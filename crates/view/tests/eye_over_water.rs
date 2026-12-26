//! **Looking up out of the water** (2026-12-24, the Look lead: "the fighter is
//! not drawn at all"): the eye stays back and over the surface at every look,
//! and going in, coming out and turning the view move it a little a frame.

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
    afloat: bool,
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
            over: p.over,
            arena: w.terrain(),
            ..Default::default()
        };
        Seen {
            framing: self
                .rig
                .update_around(1.0 / 60.0, p.pos, yaw, pitch, around),
            pos: p.pos,
            afloat: p.afloat,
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

fn surface(w: &World, at: [f32; 3]) -> Option<f32> {
    w.terrain()
        .water_surface_at(sim::atlas::lower_land(fx(at[0]), fx(at[2])))
        .map(f)
}

/// Look's two places, a deep one and a shallow one, eight ways round, from well
/// down to nearly straight up.
#[test]
fn a_swimmer_is_drawn_and_the_eye_is_dry_at_every_look() {
    let (mut looks, mut rocks) = (0, 0);
    for (x, z) in [
        (-147.0, 617.0),
        (-20.0, 590.0),
        (44.0, 688.0),
        (-30.0, 548.0),
    ] {
        let mut w = world();
        put(&mut w, x, 0.5, z);
        for turn in 0..8 {
            let yaw = turn as f32 * std::f32::consts::TAU / 8.0;
            for step in 0..15 {
                let pitch = -0.6 + 0.14 * step as f32;
                let mut watch = Watch::new(&w);
                let mut seen = None;
                for _ in 0..45 {
                    w.advance([look(yaw, pitch), Input::default()]);
                    seen = Some(watch.frame(&w, yaw, pitch));
                }
                let s = seen.unwrap();
                let eye = s.framing.eye;
                assert!(s.afloat, "not swimming at ({x}, {z})");
                // With a rock at her back the arm comes in, as it does on land.
                let back = (eye[0] - s.pos[0]).hypot(eye[2] - s.pos[2]);
                rocks += (back < 3.0) as u32;
                assert!(
                    s.framing.hidden_of(true) == 0.0 || back < 3.0,
                    "({x}, {z}) turned {turn} pitch {pitch}: not drawn, eye {eye:?} body {:?}",
                    s.pos
                );
                if let Some(top) = surface(&w, eye) {
                    assert!(
                        eye[1] > top + 0.3,
                        "({x}, {z}) turned {turn} pitch {pitch}: the eye is {} over the water",
                        eye[1] - top
                    );
                }
                looks += 1;
            }
        }
    }
    println!("{looks} looks, {rocks} with a rock at her back");
    assert!(rocks * 4 < looks, "{rocks} of {looks}");
}

/// **Nothing pops**: falling into the lake, swimming and climbing out, looking
/// up, level and down, the eye never moves against the body by more than
/// four fifths of a metre in a frame (she falls a third of one).
#[test]
fn the_eye_goes_in_and_out_of_the_water_smoothly() {
    let mut out = 0;
    for pitch in [-0.4f32, 0.0, 0.25, 0.5, 0.9] {
        // At the flaring boulder's foot (`water_exits`), dropped from 6 m, then
        // swum at it until she is out and has stood a second.
        let yaw = std::f32::consts::FRAC_PI_2;
        let mut w = world();
        put(&mut w, 13.84, 6.0, 486.0);
        let mut watch = Watch::new(&w);
        let mut before: Option<[f32; 3]> = None;
        let (mut worst, mut swam, mut was_wet) = ((0.0f32, 0), false, false);
        for frame in 0..420 {
            let mut input = look(yaw, pitch);
            if frame > 90 {
                input.bits |= Input::W;
            }
            w.advance([input, Input::default()]);
            let s = watch.frame(&w, yaw, pitch);
            swam |= s.afloat;
            out += (swam && w.players[0].grounded) as u32;
            let off: [f32; 3] = std::array::from_fn(|i| s.framing.eye[i] - s.pos[i]);
            // Only where the water's rule has a part in it: how the eye comes
            // out behind a body that drops off a ledge is the land's.
            let wet = w.players[0].clear.raw() < 0;
            if let Some(b) = before.filter(|_| wet || was_wet) {
                let step = (0..3).map(|i| (off[i] - b[i]).powi(2)).sum::<f32>().sqrt();
                if step > worst.0 {
                    worst = (step, frame);
                }
            }
            before = Some(off);
            was_wet = wet;
        }
        println!("pitch {pitch}: most in a frame {worst:?}, swam {swam}");
        assert!(swam, "never swam");
        // Looking up so steeply that the eye comes in over the stone she is
        // standing on, it steps up on to it, a metre, as on any ledge.
        let most = if pitch > 0.8 { 1.1 } else { 0.8 };
        assert!(worst.0 < most, "pitch {pitch}: {worst:?}");
    }
    assert!(out > 100, "never climbed out");
}

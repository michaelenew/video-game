//! **Nobody who is carried looks out of the inside of a rock** (2026-12-24,
//! from the climb's reel: "the light draws her straight to the rest's middle
//! through the stone and the eye is inside rock for a few frames"). A body the
//! player is not steering -- drawn back as light, ridden up on a slab, under a
//! pod -- with the drawn camera on it, looking every way: the eye is in no
//! solid that holds the camera off, on any frame.

use sim::underfall::seam::{RESTS, SLABS};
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

fn stand(w: &mut World, at: V3) {
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(at.y);
}

/// The ways looked: eight round, up, level and down.
fn looks() -> impl Iterator<Item = (f32, f32)> {
    (0..8).flat_map(|t| [-0.5f32, 0.0, 0.5].map(|p| (t as f32 * std::f32::consts::TAU / 8.0, p)))
}

/// Is a point inside a solid that keeps the camera out?
fn in_rock(w: &World, at: [f32; 3]) -> bool {
    let at = V3::new(fx(at[0]), fx(at[1]), fx(at[2]));
    w.terrain().around(at, Fx::ONE).any(|s| {
        s.holds_the_camera()
            && at.y > s.min.y
            && at.y < s.max.y
            && s.covers_at(at.x, at.z, at.y, Fx::ZERO)
    })
}

#[derive(Default, Debug)]
struct Found {
    frames: u32,
    eye: u32,
    /// Of those, with the body's own middle in rock too: the path's fault.
    body: u32,
    first: Option<String>,
}

/// Play `w` for as long as `carried` says, once for each way of looking, and
/// watch the eye.
fn watch(name: &str, w: &World, found: &mut Found, carried: impl Fn(&World) -> bool) {
    for (yaw, pitch) in looks() {
        let mut w = w.clone();
        let look = Input::looking_at(
            0,
            view::aim_from_radians(yaw),
            view::pitch_from_radians(pitch),
        );
        let mut rig = view::CameraRig::new(view::camera::RigConfig::default());
        let mut begun = false;
        for frame in 0..1500 {
            let was = w.clone();
            w.advance([look, Input::default()]);
            let p = view::interpolate(&was, &w, 1.0).players[0];
            let around = view::Surroundings {
                aloft: p.aloft,
                clear: p.clear,
                over: p.over,
                arena: w.terrain(),
                ..Default::default()
            };
            let eye = rig.update_around(1.0 / 60.0, p.pos, yaw, pitch, around).eye;
            if !carried(&w) {
                if begun {
                    break;
                }
                continue;
            }
            begun = true;
            found.frames += 1;
            if in_rock(&w, eye) {
                found.eye += 1;
                let middle = [p.pos[0], p.pos[1] + 0.9, p.pos[2]];
                found.body += in_rock(&w, middle) as u32;
                found.first.get_or_insert_with(|| {
                    format!(
                        "{name}, looking {yaw:.1} {pitch}, frame {frame}: eye {eye:?} body {:?}",
                        p.pos
                    )
                });
            }
        }
        assert!(begun, "{name}: nobody was carried");
    }
}

#[test]
fn drawn_back_as_light_the_eye_is_in_no_rock() {
    let mut found = Found::default();
    let mut falls = 0;
    for (k, rest) in RESTS.iter().enumerate() {
        for turn in 0..8 {
            let mut w = world();
            let o = w.map_origin();
            let at = rest.middle().sub(o);
            stand(&mut w, at);
            for _ in 0..5 {
                w.advance([Input::default(); 2]);
            }
            assert_eq!(w.players[0].lit as usize, k + 1);
            // Off its edge, that way.
            let way = V3::from_turns(Fx::ratio(turn, 8));
            let out = Fx::from_int(rest.reach).div(Fx::from_int(100)).add(Fx::ONE);
            let p = &mut w.players[0];
            p.pos = at.add(way.scale(out));
            p.vel = way.scale(Fx::from_int(4));
            p.grounded = false;
            // Some ways it lands on something first.
            let mut trial = w.clone();
            let caught = (0..900).any(|_| {
                trial.advance([Input::default(); 2]);
                trial.players[0].drawn > 0
            });
            if caught {
                falls += 1;
                watch(&format!("rest {k} way {turn}"), &w, &mut found, |w| {
                    w.players[0].drawn > 0
                });
            }
        }
    }
    println!("{falls} falls: {found:?}");
    assert!(falls > 20, "{falls}");
    assert_eq!(found.eye, 0, "{found:?}");
}

#[test]
fn riding_a_slab_the_eye_is_in_no_rock() {
    let mut found = Found::default();
    for (k, slab) in SLABS.iter().enumerate() {
        let mut w = world();
        let o = w.map_origin();
        let at = V3::new(
            sim::arena::cm(slab.at.0),
            sim::arena::cm(slab.top),
            sim::arena::cm(slab.at.1),
        )
        .sub(o);
        stand(&mut w, at);
        let whole = f(sim::arena::cm(slab.rise));
        let foot = f(at.y);
        watch(&format!("slab {k}"), &w, &mut found, |w| {
            w.lifts[k] > 0 && f(w.players[0].pos.y) < foot + whole - 0.1
        });
    }
    println!("slabs: {found:?}");
    assert_eq!(found.eye, 0, "{found:?}");
}

#[test]
fn under_a_pod_the_eye_is_in_no_rock() {
    let mut found = Found::default();
    for k in 0..sim::glide::PODS.len() {
        let mut w = world();
        w.pods = [0; sim::glide::PODS.len()];
        let o = w.map_origin();
        let p = &mut w.players[0];
        p.pos = sim::glide::at(k, o).sub(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
        p.grounded = false;
        watch(&format!("pod {k}"), &w, &mut found, |w| {
            w.players[0].glide > 0
        });
    }
    println!("pods: {found:?}");
    assert_eq!(found.eye, 0, "{found:?}");
}

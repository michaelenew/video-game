//! **Our running, written out as joints**, to be measured beside recordings of
//! real people: a fighter stands, runs and stops in the simulation, is posed
//! as the renderer poses it, and every joint's place is printed each frame.
//!
//! `cargo run -p view --example runout -- <out.run> [frames running]`, then
//! `python3 docs/world/look22/running/measure.py <folder>`.

use std::io::Write;

use sim::{Input, World};
use view::play::{Crossfade, PoseInput};
use view::skeleton::{Joint, solve};

/// The joints, as the recordings name them.
const JOINTS: [(&str, Joint); 17] = [
    ("Hips", Joint::Root),
    ("LeftUpLeg", Joint::ThighL),
    ("LeftLeg", Joint::ShinL),
    ("LeftFoot", Joint::FootL),
    ("LeftToeBase", Joint::ToeL),
    ("RightUpLeg", Joint::ThighR),
    ("RightLeg", Joint::ShinR),
    ("RightFoot", Joint::FootR),
    ("RightToeBase", Joint::ToeR),
    ("Neck", Joint::Neck),
    ("Head", Joint::Head),
    ("LeftArm", Joint::ArmL),
    ("LeftForeArm", Joint::ForearmL),
    ("LeftHand", Joint::HandL),
    ("RightArm", Joint::ArmR),
    ("RightForeArm", Joint::ForearmR),
    ("RightHand", Joint::HandR),
];

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("runout <out.run> [frames running]");
    let running: u32 = args.next().and_then(|n| n.parse().ok()).unwrap_or(110);
    let class = sim::Class::Champion;
    let mut w = World::with_classes([class, sim::Class::Bulwark]);
    let mut fade = Crossfade::default();
    let mut out = std::fs::File::create(&path).expect("a file to write");
    let names: Vec<&str> = JOINTS.iter().map(|(n, _)| *n).collect();
    writeln!(out, "{}", names.join(" ")).unwrap();
    let start = w.players[0].pos;
    let mut gone = 0.0;
    // The other fighter out of the way of a straight run down the middle.
    w.players[1].pos.z = sim::Fx::from_raw(w.players[1].pos.z.raw() + (6 << 16));
    for i in 0..(30 + running + 90) {
        let keys = if (30..30 + running).contains(&i) {
            Input::W
        } else {
            0
        };
        let before = w.clone();
        w.advance([Input::looking_at(keys, 0, 0), Input::new(0)]);
        let frame = view::interpolate(&before, &w, 1.0);
        let input = PoseInput::of(&frame.players[0], class, &frame);
        let pose = fade.pose(input, 1.0 / 60.0);
        let skin = solve(view::pose::reference(), &pose);
        // Put back where it began each frame, as on a treadmill: the room is
        // eight metres long and a run is not.
        let p = w.players[0].pos;
        let far = |a: sim::Fx, b: sim::Fx| a.to_f32_for_render() - b.to_f32_for_render();
        gone += far(p.x, start.x).hypot(far(p.z, start.z));
        w.players[0].pos.x = start.x;
        w.players[0].pos.z = start.z;
        let row: Vec<String> = JOINTS
            .iter()
            .map(|(_, j)| {
                let [x, y, z] = skin.origin[j.index()];
                format!("{x:.4} {y:.4} {:.4}", z + gone)
            })
            .collect();
        writeln!(out, "{}", row.join(" ")).unwrap();
    }
}

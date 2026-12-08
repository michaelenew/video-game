//! A gallery of the Brackenmaw's poses, as boxes, for judging a silhouette
//! without launching the game:
//! `cargo run -p view --example brackenmaw_poses -- <out.parts>`, then
//! `python3 docs/world/playbook/tools/wader_sheet.py <out.parts> <out.png> 6 7.2 4.0 [top]`.
//!
//! Each pose is a monster in a state the simulation reaches, posed by
//! `view::brackenmaw::pose` (the sim's own pose, and the fan and tail the
//! drawing adds): standing, creeping, frozen flat, walking, feeding, the
//! rush, every move at the end of its wind-up and in its strike, a flinch
//! and dead. Prints the highest point of the body and the head.

use std::io::Write;

use sim::Fx;
use sim::beast::Rig;
use sim::family::hound::p;
use sim::math::V3;
use sim::monster::{Doing, Monster};
use sim::species::SpeciesId;
use sim::species::brackenmaw as bm;

fn corners(sp: &'static sim::species::Species, rig: &Rig, part: usize) -> (String, f32) {
    let s = sp.shape(part);
    let mut out = String::new();
    let mut top = f32::MIN;
    for &x in &[s.min.x, s.max.x] {
        for &y in &[s.min.y, s.max.y] {
            for &z in &[s.min.z, s.max.z] {
                let w = rig.part_to_world(part, V3::new(x, y, z));
                top = top.max(w.y.to_f32_for_render());
                out += &format!(
                    "{:.3},{:.3},{:.3};",
                    w.x.to_f32_for_render(),
                    w.y.to_f32_for_render(),
                    w.z.to_f32_for_render()
                );
            }
        }
    }
    (out, top)
}

fn base() -> Monster {
    let mut m = Monster::new(SpeciesId::BRACKENMAW);
    if let Some(slot) = m.sp().break_slot(p::FOREFOOT_L) {
        m.breaks[slot] = 0;
    }
    m
}

/// Awake: fighting, not on its loop.
fn awake() -> Monster {
    let mut m = base();
    m.own[0] = 1;
    m
}

fn moving(mut m: Monster, speed: f32, stride: u16) -> Monster {
    m.speed = Fx::from_raw((speed * 65536.0) as i32);
    m.stride = stride;
    m
}

fn taking(mut m: Monster, phase: i32, frozen: bool) -> Monster {
    m.own[3] = phase | if frozen { 1 << 11 } else { 0 };
    m
}

fn move_at(kind: u8, wind: bool) -> Monster {
    let mut m = awake();
    let a = m.sp().attack(kind);
    m.doing = if wind {
        Doing::Startup {
            kind,
            left: 1.max(a.startup / 8),
        }
    } else {
        Doing::Active {
            kind,
            left: a.active.max(2) / 2,
        }
    };
    m
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or("brackenmaw.parts".into());
    let mut f = std::fs::File::create(&out).unwrap();
    let sp: &'static sim::species::Species = &bm::SPECIES;
    let mut poses: Vec<(String, Monster)> = vec![
        ("stand (loop)".into(), base()),
        ("walk a".into(), moving(base(), 4.0, 0)),
        ("walk b".into(), moving(base(), 4.0, 32768)),
        ("awake, standing".into(), awake()),
        (
            "stalk, creeping".into(),
            moving(taking(awake(), 1, false), 1.5, 8192),
        ),
        ("stalk, frozen flat".into(), taking(awake(), 1, true)),
        (
            "rush".into(),
            moving(taking(awake(), 2, false), 9.0, 16384),
        ),
        ("feeding".into(), taking(awake(), 5, false)),
        (
            "bluff, head up".into(),
            taking(awake(), 6, false),
        ),
    ];
    for (name, kind) in [
        ("rake", bm::RAKE),
        ("shoulder check", bm::SHOULDER_CHECK),
        ("snap", bm::SNAP),
        ("pounce", bm::POUNCE),
        ("rear-up stomp", bm::REAR_UP_STOMP),
        ("flank snap", bm::FLANK_SNAP),
        ("haunch swing", bm::HAUNCH_SWING),
    ] {
        poses.push((format!("{name}, wound up"), move_at(kind, true)));
        poses.push((format!("{name}, strike"), move_at(kind, false)));
    }
    let mut flinch = awake();
    flinch.doing = Doing::Flinch { left: 10 };
    poses.push(("flinch".into(), flinch));
    let mut dead = awake();
    dead.doing = Doing::Dead;
    poses.push(("dead".into(), dead));
    for (n, (name, m)) in poses.iter().enumerate() {
        let pose = view::brackenmaw::pose(m);
        let rig = Rig::build(sp, V3::ZERO, Fx::ZERO, &pose);
        let mut crown = f32::MIN;
        let mut head = f32::MIN;
        let mut line = String::new();
        for i in 0..sp.parts.len() {
            let (c, top) = corners(sp, &rig, i);
            crown = crown.max(top);
            if i == p::SKULL {
                head = top;
            }
            line += &format!("{n} {i} {c}\n");
        }
        println!("{n:2} {name:<24} highest {crown:.2} m  head {head:.2} m");
        write!(f, "{line}").unwrap();
    }
    println!("{} poses to {out}", poses.len());
}

//! **Which frame to film.** Replays a `SHOT_PRESS` / `SHOT_PRESS2` script in
//! the simulation, as the game plays it, and prints what happens on which
//! frame -- so a real sequence (`docs/design/gallery/reaver/battery/`) can be
//! captured at its wind-up, its contact and what it leaves, without running the
//! renderer to look for them.
//!
//!     P1="W:50,E:2,_:300" P2="_:76,L:2" CLASS2=champion LOOK=0 FRAMES=330 \
//!         cargo run --release -p sim --example shotplan
//!
//! `P1` and `P2` are the scripts (keys:frames, with `P<pitch>` in a step to turn
//! the look), `LOOK` and `LOOK2` their first pitch, `CLASS2` the other
//! fighter (`champion`, `reaver`, else the Bulwark). The game's own parser is
//! `shot_press` in `crates/game/src/main.rs`; this is its twin.
use sim::class::Class;
use sim::{Input, World};

type Step = (u16, u32, Option<i16>);
fn parse(spec: &str) -> Vec<Step> {
    spec.split(',')
        .filter_map(|step| {
            let (keys, frames) = step.trim().split_once(':')?;
            let mut pitch = None;
            let bits = keys.split('+').fold(0u16, |bits, key| {
                let key = key.trim().to_uppercase();
                if let Some(p) = key.strip_prefix('P') {
                    pitch = p.parse().ok();
                    return bits;
                }
                bits | match key.as_str() {
                    "L" => Input::LEFT,
                    "M" => Input::MIDDLE,
                    "R" => Input::RIGHT,
                    "E" => Input::MECHANIC,
                    "Q" => Input::SPECIAL,
                    "SPACE" => Input::SPACE,
                    "SHIFT" => Input::SHIFT,
                    "W" => Input::W,
                    "A" => Input::A,
                    "S" => Input::S,
                    "D" => Input::D,
                    _ => 0,
                }
            });
            Some((bits, frames.trim().parse().ok()?, pitch))
        })
        .collect()
}
fn held(steps: &[Step], frame: u32, first: i16) -> (u16, i16) {
    let (mut left, mut pitch) = (frame, first);
    for &(k, f, set) in steps {
        pitch = set.unwrap_or(pitch);
        if left < f {
            return (k, pitch);
        }
        left -= f;
    }
    (0, pitch)
}
fn main() {
    let one = parse(&std::env::var("P1").unwrap_or_default());
    let two = parse(&std::env::var("P2").unwrap_or_default());
    let look: i16 = std::env::var("LOOK")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let look2: i16 = std::env::var("LOOK2")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let class = match std::env::var("CLASS2").as_deref() {
        Ok("champion") => Class::Champion,
        Ok("reaver") => Class::ShadowReaver,
        _ => Class::Bulwark,
    };
    let frames: u32 = std::env::var("FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    let mut w = World::with_classes([Class::ShadowReaver, class]);
    let (mut lm, mut ls, mut lp, mut lb) = (0, 0, 0, 0);
    let (mut a0, mut a1) = (
        format!("{:?}", w.players[0].action),
        format!("{:?}", w.players[1].action),
    );
    for _ in 0..frames {
        let f = w.frame;
        let (b1, p1) = held(&one, f, look);
        let (b2, p2) = held(&two, f, look2);
        // The game's yaw: toward her facing for one; toward player one for two.
        let d = w.players[0].pos.sub(w.players[1].pos);
        let yaw2 =
            ((d.z.raw() as f64).atan2(d.x.raw() as f64) / std::f64::consts::TAU).rem_euclid(1.0);
        let y1 = ((w.players[0].facing.z.raw() as f64).atan2(w.players[0].facing.x.raw() as f64)
            / std::f64::consts::TAU)
            .rem_euclid(1.0);
        w.advance([
            Input::looking_at(b1, (y1 * 65536.0) as u16, p1),
            Input::looking_at(b2, (yaw2 * 65536.0) as u16, p2),
        ]);
        let v = &w.players[1];
        if v.marks != lm {
            println!(
                "f{} marks {} -> {} (clock {})",
                w.frame, lm, v.marks, v.mark_clock
            );
            lm = v.marks;
        }
        if (v.sentence > 0) != (ls > 0) {
            println!("f{} sentence {}", w.frame, v.sentence);
            ls = v.sentence;
        }
        if (v.sentence_pop > 0) != (lp > 0) {
            println!("f{} echo pop {} hp {}", w.frame, v.sentence_pop, v.health);
            lp = v.sentence_pop;
        }
        if (v.mark_broke > 0) != (lb > 0) {
            println!("f{} broke {}", w.frame, v.mark_broke);
            lb = v.mark_broke;
        }
        let (n0, n1) = (
            format!("{:?}", w.players[0].action),
            format!("{:?}", w.players[1].action),
        );
        let kind = |s: &str| s.split(' ').next().unwrap_or("").to_string();
        if kind(&n0) != kind(&a0) {
            println!(
                "f{} P1 {}  y {:.1} x {:.1}",
                w.frame,
                n0,
                w.players[0].pos.y.raw() as f32 / 65536.0,
                w.players[0].pos.x.raw() as f32 / 65536.0
            );
        }
        if kind(&n1) != kind(&a1) {
            println!("f{} P2 {}  hp {}", w.frame, n1, w.players[1].health);
        }
        a0 = n0;
        a1 = n1;
    }
}

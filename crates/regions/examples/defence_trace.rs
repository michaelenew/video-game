//! **When is each Underfall creature in sight of the spawn**, and what is it
//! doing: `cargo run --release -p regions --example defence_trace [frames] [every]`.
//!
//! Plays the real world the game starts with `--underfall` (a fighter standing
//! on the spur, nobody pressing anything) and prints, every `every` frames,
//! the Brackenmaw's place, its phase in the screen's words
//! (`species::brackenmaw::looks`), how far it is from the fighter, and whether
//! the follow camera's eye (`camera::eye_under`, looking where `--underfall`
//! starts looking) has a clear line to its back and to its plates' top -- the
//! Lip's rim is a solid, so a line that meets it is a body the picture hides.
//! Then the same for the herd's first adult and first young, and the frame
//! each of the herd's defences (`lakestilts::KICK`, `JAB`, `CHARGE`) starts.
//!
//! With `x z` the fighter stands there instead (facing `degrees` round from
//! `+x` toward `+z`, as `SHOT_AT` and `SHOT_FACE` do) and does nothing, and
//! the frame every wind-up of the Brackenmaw's and of the herd's begins is
//! printed, so a picture is taken on the frame it is wanted.
//!
//! It reads the simulation and changes nothing in it: the look lead's way to
//! know, before a screenshot is taken, which frames are worth taking.

use regions::Ledger;
use sim::arena::ArenaId;
use sim::critter::is;
use sim::replay::Start;
use sim::species::brackenmaw as bm;
use sim::species::lakestilts::{self, ADULT, YOUNG};
use sim::state::MAX_PLAYERS;
use sim::{Class, Fx, Input, V3, World};

fn underfall() -> World {
    Start {
        classes: [Class::Champion; MAX_PLAYERS],
        hunt: None,
        arena: Some(ArenaId::UNDERFALL),
        temper: 0,
        seats: 1,
        draft: false,
        dev: false,
        scene: None,
    }
    .tidied()
    .world()
}

/// One frame, as the game makes it (`main.rs`: record, advance, confirm).
fn step(w: &mut World, ledger: &mut Ledger, pair: [Input; 2]) {
    let mut wire = [Input::default(); MAX_PLAYERS];
    wire[0] = pair[0];
    wire[1] = pair[1];
    ledger.record(w, wire);
    ledger.advance(w, wire);
    ledger.confirm_through(w.frame, w);
}

fn m(v: Fx) -> f32 {
    v.to_f32_for_render()
}

/// Is there a clear straight line from the camera's eye to `to`?
fn seen(w: &World, eye: V3, to: V3) -> bool {
    let ground = w.terrain();
    let span = to.sub(eye);
    let len = sim::math::wide_len(span);
    if len.raw() <= 0 {
        return true;
    }
    let dir = sim::math::wide_normalized(span);
    sim::aim::room_along(eye, dir, len, &ground).raw() >= len.raw()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let frames: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(700);
    let every: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(15);
    let mut w = underfall();
    let mut ledger = Ledger::new(&w, 0, false);
    if let (Some(x), Some(z)) = (args.next(), args.next()) {
        let (x, z): (i32, i32) = (x.parse().unwrap(), z.parse().unwrap());
        let (x, z) = (Fx::from_int(x), Fx::from_int(z));
        let deg: f32 = args.next().and_then(|d| d.parse().ok()).unwrap_or(0.0);
        // Under the Shelf's lid, as `SHOT_AT=x,z,y` is: look down from `y`.
        let from: i32 = args.next().and_then(|d| d.parse().ok()).unwrap_or(5);
        let y = w.terrain().floor_below(V3::new(x, Fx::from_int(from), z));
        w.players[0].pos = V3::new(x, y, z);
        let (s, c) = deg.to_radians().sin_cos();
        let q = |v: f32| Fx::from_raw((v * 65536.0).round() as i32);
        w.players[0].facing = V3::new(q(c), Fx::ZERO, q(s));
    }
    let walk = args.next().is_some_and(|a| a == "walk");
    let mut was = (u8::MAX, 0u8);
    let mut critter_was = [0u8; 16];
    let idle = [Input::new(0), Input::new(0)];
    // The look `--underfall` starts with: toward +z, 0.15 rad below level.
    let look = Input::new(0).looking(16384, -1565);
    let mut began = [None; 4];
    println!(
        "fighter health {} at ({:.1},{:.1}), present {}, creatures here {}",
        w.players[0].health,
        m(w.players[0].pos.x),
        m(w.players[0].pos.z),
        w.present(),
        w.creatures_here()
    );
    for f in 0..frames {
        let p = w.players[0].pos;
        let eye = sim::camera::eye_under(
            p,
            look,
            Fx::ZERO,
            Fx::ZERO,
            Default::default(),
            &w.terrain(),
        );
        if f % every == 0 {
            if let Some(b) = w.monsters[0] {
                let back = |up: f32| {
                    V3::new(
                        b.pos.x,
                        b.pos.y.add(Fx::from_raw((up * 65536.0) as i32)),
                        b.pos.z,
                    )
                };
                let d = sim::math::wide_flat_dist(b.pos, p);
                println!(
                    "f{f:4} brackenmaw at ({:6.1},{:6.1}) y {:5.1}  {:5.1} m from the fighter  back {}  plates {}  {}",
                    m(b.pos.x),
                    m(b.pos.z),
                    m(b.pos.y),
                    m(d),
                    if seen(&w, eye, back(1.0)) {
                        "SEEN  "
                    } else {
                        "hidden"
                    },
                    if seen(&w, eye, back(2.0)) {
                        "SEEN  "
                    } else {
                        "hidden"
                    },
                    bm::looks(&b).unwrap_or("-"),
                );
            }
        }
        for (i, c) in w.critters.iter().enumerate() {
            let now = if c.alive() && matches!(c.state, is::STARTUP) && (1..=3).contains(&c.act) {
                c.act
            } else {
                0
            };
            if now != 0 && critter_was.get(i).copied() != Some(now) {
                let k = now as usize;
                let name = ["", "kick", "jab", "charge"][k];
                println!(
                    "f{f:4} {} {i} begins its {name} wind-up at ({:.1},{:.1}), {:.1} m from the fighter",
                    if c.kind == YOUNG {
                        "young"
                    } else if c.has(sim::critter::flag::LEADER) {
                        "sentinel"
                    } else {
                        "adult"
                    },
                    m(c.pos.x),
                    m(c.pos.z),
                    m(sim::math::wide_flat_dist(c.pos, p)),
                );
                if began[k].is_none() {
                    began[k] = Some((f, i, c.kind == YOUNG));
                }
            }
            if let Some(slot) = critter_was.get_mut(i) {
                *slot = now;
            }
        }
        if let Some(b) = w.monsters[0] {
            let now = match b.doing {
                sim::monster::Doing::Startup { kind, .. } => (kind, 1),
                sim::monster::Doing::Active { kind, .. } => (kind, 2),
                sim::monster::Doing::Recovery { kind, .. } => (kind, 3),
                _ => (u8::MAX, 0),
            };
            if now != was {
                if now.1 != 0 {
                    println!(
                        "f{f:4} brackenmaw move {} {} at ({:.1},{:.1}), {:.1} m from the fighter",
                        now.0,
                        ["", "starts", "strikes", "recovers"][now.1 as usize],
                        m(b.pos.x),
                        m(b.pos.z),
                        m(sim::math::wide_flat_dist(b.pos, p)),
                    );
                }
                was = now;
            }
        }
        if walk {
            // Straight at the herd's middle, as a player holding W would.
            let (hx, hz) = sim::underfall::HERD_HOME;
            let me = w.players[0];
            let to = V3::new(Fx::from_int(hx), Fx::ZERO, Fx::from_int(hz)).sub(me.pos);
            let aim =
                (sim::math::atan2_turns(to.z, to.x).sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
            let go = if sim::math::wide_flat_dist(
                me.pos,
                V3::new(Fx::from_int(hx), me.pos.y, Fx::from_int(hz)),
            )
            .raw()
                > Fx::from_int(1).raw()
            {
                Input::W
            } else {
                0
            };
            step(
                &mut w,
                &mut ledger,
                [Input::looking_at(go, aim, 0), Input::new(0)],
            );
        } else {
            step(&mut w, &mut ledger, idle);
        }
    }
    let (adults, young) = (
        w.critters
            .iter()
            .filter(|c| c.alive() && c.kind == ADULT)
            .count(),
        w.critters
            .iter()
            .filter(|c| c.alive() && c.kind == YOUNG)
            .count(),
    );
    println!("herd after {frames} frames: {adults} adults, {young} young alive");
    for (name, k) in [
        ("kick", lakestilts::KICK),
        ("jab", lakestilts::JAB),
        ("charge", lakestilts::CHARGE),
    ] {
        match began[k as usize] {
            Some((f, i, _)) => println!("first {name}: frame {f}, body {i}"),
            None => println!("no {name} in {frames} frames"),
        }
    }
}

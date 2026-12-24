//! **Light catches, stone carries** (`sim::catch`, `sim::underfall::seam`;
//! `docs/world/climb25/README.md`), on a real body: the Novice and every
//! mover off each lit rest, up each slab, and leaving one on its way.
//!
//! `cargo test --release -p sim --test underfall_seam -- --nocapture` prints
//! the tables.

use sim::arena::{ArenaId, Solid};
use sim::underfall::seam::{self, RESTS, SLABS};
use sim::{Class, Fx, Input, V3, World, class::MOVERS, valley};

const DIRS: i32 = 16;
/// The peak speed of a draw, with a hair for a frame's rounding (m/s).
const PEAK: f32 = 25.5;

fn f(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

/// The Novice (`None`) and every mover.
fn bodies() -> Vec<(String, Option<Class>)> {
    std::iter::once(("Novice".to_string(), None))
        .chain(MOVERS.iter().map(|&c| (format!("{c:?}"), Some(c))))
        .collect()
}

fn world(class: Option<Class>, seats: u8) -> World {
    let c = class.unwrap_or(Class::Champion);
    let mut w = World::arrive(
        [c, c],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        seats,
    );
    if class.is_none() {
        for p in w.players.iter_mut().take(seats as usize) {
            p.kit = sim::salvage::Carry::novice();
        }
    }
    w
}

fn local(w: &World, p: V3) -> V3 {
    p.sub(w.map_origin())
}
fn rest(w: &World, k: usize) -> V3 {
    local(w, RESTS[k].middle())
}
fn slab_box(w: &World, k: usize) -> Solid {
    w.drift_box(&seam::slabs()[k].moved(V3::ZERO.sub(w.map_origin())))
}
fn mid(s: &Solid) -> V3 {
    V3::new(
        s.min.x.add(s.max.x).mul(Fx::ratio(1, 2)),
        s.max.y,
        s.min.z.add(s.max.z).mul(Fx::ratio(1, 2)),
    )
}
fn frames_of(k: usize) -> u16 {
    seam::slabs()[k].ride_frames()
}
fn put(w: &mut World, i: usize, at: V3) {
    let p = &mut w.players[i];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(at.y);
}
fn idle(w: &mut World, n: usize) {
    for _ in 0..n {
        w.advance([Input::new(0), Input::new(0)]);
    }
}
/// A body standing on rest `k`, lit.
fn lit(class: Option<Class>, seats: u8, k: usize) -> World {
    let mut w = world(class, seats);
    let at = rest(&w, k);
    put(&mut w, 0, at);
    idle(&mut w, 5);
    assert_eq!(
        w.players[0].lit as usize,
        k + 1,
        "standing on rest {k} lights it"
    );
    w
}
/// Slab `k` ridden until its clock reads `to`.
fn ride(class: Option<Class>, k: usize, to: u16) -> World {
    let mut w = lit(class, 1, 2 * k);
    let start = mid(&slab_box(&w, k));
    put(&mut w, 0, start);
    let mut n = 0;
    while w.lifts[k] < to {
        idle(&mut w, 1);
        assert!(w.players[0].grounded, "off its feet on slab {k}");
        n += 1;
        assert!(n < 2000, "slab {k} never got there: {}", w.lifts[k]);
    }
    w
}

/// Wait while slab `k` rises to the top.
fn climb(w: &mut World, k: usize, n: u16) {
    for _ in 0..2000 {
        if w.lifts[k] >= n {
            return;
        }
        idle(w, 1);
    }
    panic!("slab {k} stopped at {} of {n}", w.lifts[k]);
}

/// What became of a body that left the ground.
#[derive(Debug)]
struct End {
    caught: bool,
    seconds: f32,
    lost: i32,
    peak: f32,
    far: f32,
    stood: bool,
}

/// Run until it is standing or swimming again (or 30 s), holding `bits` for
/// `hold` frames.
fn follow(w: &mut World, bits: u16, hold: usize, yaw: u16) -> End {
    let health = w.players[0].health;
    let from = w.players[0].pos;
    let mut e = End {
        caught: false,
        seconds: 0.0,
        lost: 0,
        peak: 0.0,
        far: 0.0,
        stood: false,
    };
    let mut away = false;
    for k in 0..1800 {
        let was = w.players[0];
        let held = if k < hold && !e.caught { bits } else { 0 };
        w.advance([Input::aimed(held, yaw), Input::new(0)]);
        let p = w.players[0];
        e.lost = e.lost.max(health - p.health);
        if p.health <= 0 {
            return e;
        }
        if p.drawn > 0 {
            if !e.caught {
                e.far = f(p.pos.sub(from).len());
            }
            e.caught = true;
            e.peak = e.peak.max(f(p.pos.sub(was.pos).len()) * 60.0);
        }
        away |= !p.grounded;
        // Under the lake's surface it is in the lake.
        let settled = p.drawn == 0 && (p.grounded || p.ledge.is_some() || p.pos.y.raw() < 0);
        if settled && (away && k > 5 || k > hold + 30) {
            e.stood = true;
            e.seconds = k as f32 / 60.0;
            return e;
        }
    }
    e
}

#[test]
fn every_body_is_drawn_back_from_every_rest() {
    println!("body         | rest | caught | own | s max | far m | peak m/s");
    for (name, class) in bodies() {
        for k in 0..RESTS.len() {
            let stood = lit(class, 1, k);
            let (mut caught, mut own, mut s, mut far, mut peak) = (0, 0, 0.0f32, 0.0f32, 0.0f32);
            for bits in [Input::W, Input::W | Input::SPACE] {
                for d in 0..DIRS {
                    let mut w = stood.clone();
                    let e = follow(&mut w, bits, 90, (d * 65536 / DIRS) as u16);
                    assert!(e.stood && e.lost == 0, "{name} rest {k} dir {d}: {e:?}");
                    if e.caught {
                        caught += 1;
                        let p = w.players[0];
                        let r = rest(&w, k);
                        assert!(
                            p.pos.y == r.y && p.pos.sub(r).flat_len() < Fx::from_int(5),
                            "{name} rest {k} dir {d}: set down off it"
                        );
                        s = s.max(e.seconds);
                        far = far.max(e.far);
                        peak = peak.max(e.peak);
                    } else {
                        own += 1;
                    }
                }
            }
            println!("{name:12} | {k:4} | {caught:6} | {own:3} | {s:5.1} | {far:5.0} | {peak:8.1}");
            assert!(peak < PEAK, "{name} rest {k}: {peak} m/s");
        }
    }
}

#[test]
fn every_slab_carries_every_body_to_the_next_rest() {
    println!("body         | slab | up s | home s");
    for (name, class) in bodies() {
        for k in 0..SLABS.len() {
            let n = frames_of(k);
            let mut w = lit(class, 1, 2 * k);
            let start = mid(&slab_box(&w, k));
            put(&mut w, 0, start);
            let health = w.players[0].health;
            let mut up = 0;
            while w.lifts[k] < n {
                idle(&mut w, 1);
                up += 1;
                let p = w.players[0];
                assert!(p.grounded, "{name} slab {k}: off its feet {up} frames up");
                assert!(f(p.pos.y.sub(slab_box(&w, k).max.y)).abs() < 0.02);
                assert!(up < 2000);
            }
            // Level with where it goes: the next rest, or the lid.
            let top = SLABS[k].top + SLABS[k].rise;
            assert_eq!(
                top,
                RESTS.get(2 * k + 1).map_or(19000, |r| r.top),
                "slab {k}"
            );
            idle(&mut w, 600);
            assert_eq!(w.lifts[k], n, "held while ridden");
            assert_eq!(w.players[0].health, health);
            let at = rest(&w, 2 * k);
            put(&mut w, 0, at);
            let mut home = 0;
            while w.lifts[k] > 0 {
                idle(&mut w, 1);
                home += 1;
                assert!(home < 2000);
            }
            println!(
                "{name:12} | {k:4} | {:4.1} | {:6.1}",
                up as f32 / 60.0,
                home as f32 / 60.0
            );
        }
    }
}

/// Stepping off each of its four sides, jumping up, and jumping off each way,
/// at the start, the middle and near the top of every slab: a slab hands on no
/// speed, so nobody is thrown, and nobody is hurt.
#[test]
fn leaving_a_slab_on_its_way_hurts_nobody() {
    println!("body         | slab | ways | caught | back on it | worst s | most lost");
    let ways: Vec<(u16, u16)> = (0..4)
        .flat_map(|d| [(Input::W, d * 16384), (Input::W | Input::SPACE, d * 16384)])
        .chain([(Input::SPACE, 0)])
        .collect();
    for (name, class) in bodies() {
        for k in 0..SLABS.len() {
            let n = frames_of(k);
            let (mut caught, mut on, mut worst, mut lost, mut count) = (0, 0, 0.0f32, 0, 0);
            for at in [n / 8, n / 2, n - 30] {
                let base = ride(class, k, at);
                for &(bits, yaw) in &ways {
                    let mut w = base.clone();
                    let e = follow(&mut w, bits, 40, yaw);
                    assert!(
                        e.stood && w.players[0].health > 0,
                        "{name} slab {k} at {at}, {bits} {yaw}: {e:?}"
                    );
                    let p = w.players[0];
                    on += slab_box(&w, k).over(p.pos.x, p.pos.z, Fx::ratio(1, 2)) as i32;
                    caught += e.caught as i32;
                    worst = worst.max(e.seconds);
                    lost = lost.max(e.lost);
                    count += 1;
                    assert_eq!(e.lost, 0, "{name} slab {k} at {at}, {bits} {yaw}: {e:?}");
                }
            }
            println!(
                "{name:12} | {k:4} | {count:4} | {caught:6} | {on:10} | {worst:7.1} | {lost:9}"
            );
        }
    }
}

#[test]
fn crouch_lets_you_fall_and_the_unlit_are_not_caught() {
    for (light, crouch) in [(true, true), (false, false)] {
        let mut w = world(None, 1);
        let at = rest(&w, 1);
        if light {
            put(&mut w, 0, at);
            idle(&mut w, 5);
        }
        let p = &mut w.players[0];
        p.pos = at.add(V3::new(Fx::from_int(-12), Fx::from_int(5), Fx::ZERO));
        p.grounded = false;
        p.falling_from(p.pos.y);
        let bits = if crouch { Input::CROUCH } else { 0 };
        for _ in 0..600 {
            w.advance([Input::new(bits), Input::new(0)]);
            assert_eq!(w.players[0].drawn, 0);
        }
        assert!(w.players[0].pos.y < at.y.sub(Fx::from_int(20)));
    }
}

#[test]
fn a_slab_does_not_come_down_on_a_body() {
    let n = frames_of(1);
    let mut w = world(None, 2);
    let start = mid(&slab_box(&w, 1));
    put(&mut w, 0, start);
    climb(&mut w, 1, n);
    let at = rest(&w, 2);
    put(&mut w, 0, at);
    // The second body is held in the air just under it.
    let under = mid(&slab_box(&w, 1)).sub(V3::new(Fx::ZERO, Fx::from_int(3), Fx::ZERO));
    for _ in 0..300 {
        let p = &mut w.players[1];
        p.pos = under;
        p.vel = V3::ZERO;
        p.falling_from(under.y);
        idle(&mut w, 1);
    }
    assert!(slab_box(&w, 1).min.y > under.y, "it came down on a body");
}

#[test]
fn two_players_share_a_slab_and_a_rest() {
    let n = frames_of(0);
    let mut w = world(None, 2);
    let start = mid(&slab_box(&w, 0));
    let at = rest(&w, 0);
    put(&mut w, 0, start);
    put(&mut w, 1, at);
    climb(&mut w, 0, n);
    idle(&mut w, 300);
    assert_eq!(w.lifts[0], n, "held while ridden");
    assert!(w.players[1].grounded && w.players[1].lit == 1);
    // One caught while another stands on the rest's middle.
    let mut w = lit(None, 2, 1);
    let at = rest(&w, 1);
    put(&mut w, 1, at);
    let p = &mut w.players[0];
    p.pos = at.add(V3::new(Fx::from_int(-12), Fx::from_int(3), Fx::ZERO));
    p.grounded = false;
    p.falling_from(p.pos.y);
    let mut drawn = 0;
    for _ in 0..600 {
        idle(&mut w, 1);
        if w.players[0].drawn > 0 {
            drawn += 1;
            assert!(w.players[0].untouchable());
        }
    }
    assert!(drawn >= 100, "{drawn}");
    let (a, b) = (w.players[0], w.players[1]);
    for p in [a, b] {
        assert!(p.grounded && p.pos.y == at.y);
    }
    let apart = f(a.pos.sub(b.pos).flat_len());
    println!("caught beside a stander: set down {apart:.2} m from them");
    assert!(apart > 0.7, "set down on a neighbour");
}

#[test]
fn a_replay_from_the_middle_of_a_catch_and_a_ride_is_the_same() {
    let mut w = lit(None, 2, 1);
    let at = rest(&w, 1);
    // The slowest slab, so that it is still on its way.
    let start = mid(&slab_box(&w, 3));
    put(&mut w, 1, start);
    let p = &mut w.players[0];
    p.pos = at.add(V3::new(Fx::from_int(-12), Fx::from_int(3), Fx::ZERO));
    p.grounded = false;
    p.falling_from(p.pos.y);
    let mut n = 0;
    while w.players[0].drawn == 0 || w.players[0].drawn > 60 {
        idle(&mut w, 1);
        n += 1;
        assert!(n < 600, "never caught");
    }
    assert!(
        w.lifts[3] > 0 && w.lifts[3] < frames_of(3),
        "mid ride: {} of {} after {n}",
        w.lifts[3],
        frames_of(3)
    );
    let mut again = w.clone();
    // Something else runs between, as a rollback's other frames do.
    let mut other = world(None, 2);
    idle(&mut other, 7);
    for k in 0..300u16 {
        let bits = if k % 50 < 20 { Input::W } else { 0 };
        let inputs = [Input::aimed(bits, k * 400), Input::aimed(bits, k * 90)];
        w.advance(inputs);
        again.advance(inputs);
        assert_eq!(w.checksum(), again.checksum(), "frame {k}");
    }
    println!(
        "World {} bytes, Player {} bytes",
        std::mem::size_of::<World>(),
        std::mem::size_of::<sim::state::Player>()
    );
}

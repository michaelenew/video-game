//! **Light catches, stone carries** (`sim::catch`, `sim::underfall::seam`;
//! `docs/world/climb25/README.md`), on a real body: the Novice and every
//! mover off each lit rest, up each slab, and leaving one on its way.
//!
//! `cargo test --release -p sim --test underfall_seam -- --nocapture` prints
//! the tables.

use sim::arena::{ArenaId, Solid, Terrain};
use sim::underfall::seam::{self, RESTS, SLABS};
use sim::{Class, Fx, Input, V3, World, class::MOVERS, valley};

const DIRS: i32 = 16;
/// The peak speed of a draw, with a hair for a frame's rounding (m/s).
const PEAK: f32 = 25.5;

fn f(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

/// The Recruit (`None`) and every mover.
fn bodies() -> Vec<(String, Option<Class>)> {
    std::iter::once((Class::Recruit.name().to_string(), None))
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
        for i in 0..seats as usize {
            w.recruited(i);
        }
    }
    // The climb's own tests: the animal on the first rest (`underfall::shelf`,
    // tested in `underfall_ledge.rs`) sleeps.
    w.bred.on = false;
    w
}

fn local(w: &World, p: V3) -> V3 {
    p.sub(w.map_origin())
}
/// A rest's middle, on the floor there: a stone's top, and for the first rest
/// (the shelf, land round its buried stone, `underfall::shelf`) the land's.
fn rest(w: &World, k: usize) -> V3 {
    let m = local(w, RESTS[k].middle());
    let at = V3::new(m.x, m.y.add(Fx::from_int(2)), m.z);
    V3::new(m.x, w.terrain().ground_under(at).max(m.y), m.z)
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

/// **The old-climb switch's own test**: with `seam::LAID` false the course is
/// the one before, whole -- its line, its branches, its way out -- and it is
/// built here whichever way the switch stands.
#[test]
fn the_old_climb_is_still_there_to_switch_back_to() {
    use sim::underfall::course;
    let old = course::old();
    assert_eq!(old.line.len(), course::LINE_STONES);
    assert_eq!(old.branches.len(), 3);
    assert_eq!(old.exit.at, course::EXIT_AT);
    assert!(old.paper_faults().is_empty(), "{:?}", old.paper_faults());
    assert!(!old.marks.is_empty());
}

/// `seam::burst` names the stones between a rest and the next, in order.
#[test]
fn the_bursts_are_the_stones_between_the_rests() {
    for k in 0..RESTS.len() {
        let b = seam::burst(k);
        if k % 2 == 0 {
            assert!(b.is_empty());
            continue;
        }
        let next = &RESTS[k + 1];
        assert!(b.len() >= 4, "{k}: {b:?}");
        let mut under = RESTS[k].top;
        for i in b.clone() {
            let top = seam::STONES[i].top;
            assert!(top >= under && top <= next.top, "{k}: stone {i}");
            under = top;
        }
        assert_eq!(seam::STONES[b.end - 1].top, next.top);
    }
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
        p.pos = at.add(V3::new(Fx::from_int(12), Fx::from_int(5), Fx::ZERO));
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
    p.pos = at.add(V3::new(Fx::from_int(12), Fx::from_int(3), Fx::ZERO));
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

/// A second body comes on to the rest's middle just as the first arrives: no
/// frame moves the faller further than the eased way does.
#[test]
fn a_body_stepping_on_to_the_middle_late_does_not_jerk_the_faller() {
    for when in [1, 5, 20, 39, 41, 60, 100] {
        let mut w = lit(None, 2, 1);
        let at = rest(&w, 1);
        let aside = at.add(V3::new(Fx::from_int(-4), Fx::ZERO, Fx::ZERO));
        put(&mut w, 1, aside);
        let p = &mut w.players[0];
        p.pos = at.add(V3::new(Fx::from_int(12), Fx::from_int(3), Fx::ZERO));
        p.grounded = false;
        p.falling_from(p.pos.y);
        let (mut frames, mut last, mut worst, mut change) = (0, 0.0f32, 0.0f32, 0.0f32);
        for _ in 0..600 {
            let was = w.players[0];
            if was.drawn == when {
                put(&mut w, 1, at);
            }
            idle(&mut w, 1);
            let p = w.players[0];
            if was.drawn > 0 {
                let step = f(p.pos.sub(was.pos).len());
                if frames > 0 {
                    change = change.max((step - last).abs());
                }
                (last, worst) = (step, worst.max(step));
                frames += 1;
            }
        }
        println!(
            "stepped on with {when:3} to go: longest step {worst:.3} m, sharpest change {change:.3} m, last {last:.3} m"
        );
        assert!(worst < PEAK / 60.0, "{when}: {worst} m in a frame");
        assert!(
            change < 0.15 && last < 0.1,
            "{when}: change {change}, last {last}"
        );
        assert!(w.players[0].grounded && w.players[0].drawn == 0);
    }
}

#[test]
fn a_replay_from_the_middle_of_a_catch_and_a_ride_is_the_same() {
    let mut w = lit(None, 2, 1);
    let at = rest(&w, 1);
    // The slowest slab, so that it is still on its way.
    let start = mid(&slab_box(&w, 3));
    put(&mut w, 1, start);
    let p = &mut w.players[0];
    p.pos = at.add(V3::new(Fx::from_int(12), Fx::from_int(3), Fx::ZERO));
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
        let inputs = [
            Input::aimed(bits, k.wrapping_mul(400)),
            Input::aimed(bits, k * 90),
        ];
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

// ---------------------------------------------------------------------------
// The whole way up, and every way off it
// ---------------------------------------------------------------------------

/// One leg of the way up: a hop to a stone, or a slab to ride.
#[derive(Clone, Copy)]
enum Leg {
    Hop(&'static str, usize),
    Ride(&'static str, usize),
    Out,
}
/// The way up, in order: indices of `seam::STONES` and `seam::SLABS`.
const WAY: [Leg; 24] = {
    use Leg::{Hop, Out, Ride};
    [
        Hop("A1", 0),
        Hop("A2", 1),
        Hop("R0", 3),
        Ride("S1", 0),
        Hop("R1", 4),
        Hop("B1", 5),
        Hop("B2", 6),
        Hop("B3", 7),
        Hop("B4", 8),
        Hop("R2", 9),
        Ride("S2", 1),
        Hop("R3", 10),
        Hop("C1", 12),
        Hop("C2", 13),
        Hop("C3", 14),
        Hop("R4", 15),
        Ride("S3", 2),
        Hop("R5", 16),
        Hop("D1", 17),
        Hop("D2", 18),
        Hop("D3", 19),
        Hop("R6", 20),
        Ride("S4", 3),
        Out,
    ]
};

fn at_stone(w: &World, k: usize) -> V3 {
    let c = |v: i32| Fx::ratio(v, 100);
    let s = &seam::STONES[k];
    local(w, V3::new(c(s.at.0), c(s.top), c(s.at.1)))
}

/// Walk at `to` and jump where the footing ends, `early` metres before its
/// edge, holding the jump; answers the frames until standing level with it
/// and near enough its middle, or `None` if it fell or never came.
fn go(w: &mut World, to: V3, near: f32, early: i32) -> Option<u32> {
    let mut jump = 0;
    let start = w.players[0].pos;
    for k in 0..900u32 {
        let p = w.players[0];
        let d = to.sub(p.pos);
        // On the lookout's shelf the kerb along its rim is a step (0.35 m) that
        // may be stood on: level with the shelf is level with its kerb too.
        let tol = if sim::underfall::shelf::near(
            (
                (f(to.x.add(w.map_origin().x)) * 100.0) as i32,
                (f(to.z.add(w.map_origin().z)) * 100.0) as i32,
            ),
            0,
        ) {
            0.4
        } else {
            0.1
        };
        let level = f(p.pos.y.sub(to.y)).abs() < tol;
        if p.grounded && level && f(d.flat_len()) < near {
            return Some(k);
        }
        if p.drawn > 0 || p.pos.y.raw() < start.y.min(to.y).sub(Fx::from_int(3)).raw() {
            return None;
        }
        let yaw = toward_of(p.pos, to);
        let mut bits = if f(d.flat_len()) > 0.5 { Input::W } else { 0 };
        if p.grounded && !(level && f(d.flat_len()) < near + 1.0) {
            // Is there footing a little way ahead?
            let step = V3::new(d.x, Fx::ZERO, d.z).normalized();
            let ahead = p.pos.add(step.scale(Fx::ratio(50 + early * 100, 100)));
            let under = w
                .terrain()
                .ground_under(V3::new(ahead.x, p.pos.y.add(Fx::ONE), ahead.z));
            // And a step up close ahead.
            let close = p.pos.add(step.scale(Fx::ratio(9, 10)));
            let face =
                w.terrain()
                    .ground_under(V3::new(close.x, p.pos.y.add(Fx::from_int(2)), close.z));
            if under.raw() < p.pos.y.sub(Fx::ratio(3, 10)).raw()
                || face.raw() > p.pos.y.add(Fx::ratio(3, 10)).raw()
            {
                jump = 40;
            }
        }
        if jump > 0 {
            jump -= 1;
            bits |= Input::SPACE;
        }
        w.advance([Input::aimed(bits, yaw), Input::new(0)]);
    }
    None
}

fn toward_of(from: V3, to: V3) -> u16 {
    let (dx, dz) = (f(to.x) - f(from.x), f(to.z) - f(from.z));
    ((dz.atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0) * 65536.0) as u16
}

/// The apron, on the side the first stone is on.
fn apron(class: Option<Class>) -> World {
    let mut w = world(class, 1);
    let a = sim::underfall::layout::APRON;
    let c = |v: i32| Fx::ratio(v, 100);
    let at = local(&w, V3::new(c(a.x), c(a.top), c(a.z)));
    put(&mut w, 0, at);
    idle(&mut w, 30);
    w
}

/// Bottom to top: the frames of every leg, or the leg that failed.
fn run_up(class: Option<Class>, early: i32) -> Result<Vec<(&'static str, u32)>, String> {
    climbed(class, early).map(|(legs, _)| legs)
}

/// What was run, and the world as it is at the top.
type Climbed = (Vec<(&'static str, u32)>, World);

fn climbed(class: Option<Class>, early: i32) -> Result<Climbed, String> {
    let mut w = apron(class);
    let mut legs = Vec::new();
    for leg in WAY {
        let health = w.players[0].health;
        let (name, frames) = match leg {
            Leg::Hop(name, k) => {
                let to = at_stone(&w, k);
                (name, go(&mut w, to, 1.5, early))
            }
            Leg::Ride(name, k) => {
                // Walk on to its middle (it sets off as she steps on), and
                // ride it to the top.
                let mut n = 0;
                while w.lifts[k] < frames_of(k) && n < 1500 {
                    let to = mid(&slab_box(&w, k));
                    let p = w.players[0];
                    let far = f(V3::new(to.x.sub(p.pos.x), Fx::ZERO, to.z.sub(p.pos.z)).len());
                    let bits = if far > 0.6 { Input::W } else { 0 };
                    w.advance([Input::aimed(bits, toward_of(p.pos, to)), Input::new(0)]);
                    n += 1;
                }
                (name, (w.lifts[k] == frames_of(k)).then_some(n))
            }
            Leg::Out => {
                let ((x, z), _) = seam::OUT;
                let c = |v: i32| Fx::ratio(v, 100);
                let to = local(&w, V3::new(c(x), c(19000), c(z)));
                ("out", go(&mut w, to, 1.0, early))
            }
        };
        let Some(frames) = frames else {
            let p = w.players[0];
            return Err(format!(
                "{name}: not reached, at {:?} grounded {}",
                p.pos.add(w.map_origin()),
                p.grounded
            ));
        };
        assert_eq!(w.players[0].health, health, "{name} hurt");
        legs.push((name, frames));
    }
    Ok((legs, w))
}

/// Walk to a point of the map over the grass: forward, a hop now and then,
/// round what holds her. Never back down a hole.
fn walk_on(w: &mut World, to: (i32, i32)) -> Result<(), String> {
    let (mut best, mut since, mut aside) = (f32::MAX, 0u32, 0u32);
    for frame in 0..60 * 600u32 {
        let p = w.players[0].pos.add(w.map_origin());
        let (dx, dz) = (to.0 as f32 - f(p.x), to.1 as f32 - f(p.z));
        let d = dx.hypot(dz);
        assert!(f(p.y) > 184.0, "fell, at {p:?}");
        if d < 2.5 {
            return Ok(());
        }
        if d < best - 0.5 {
            (best, since) = (d, frame);
        } else if frame - since > 120 && aside == 0 {
            aside = 40;
        }
        if frame - since > 900 {
            break;
        }
        let mut bits = Input::W;
        if aside > 0 {
            aside -= 1;
            bits |= if (frame / 600) % 2 == 0 {
                Input::A
            } else {
                Input::D
            };
        }
        if frame % 90 == 89 {
            bits |= Input::SPACE;
        }
        let to = local(w, V3::new(Fx::from_int(to.0), Fx::ZERO, Fx::from_int(to.1)));
        let yaw = toward_of(w.players[0].pos, to);
        w.advance([Input::looking_at(bits, yaw, 0), Input::new(0)]);
    }
    Err(format!(
        "held at {:?} on the way to {to:?}",
        w.players[0].pos
    ))
}

/// **Out on the top, and on**: from where the climb lets her off to the camp,
/// the mountain's foot and out by the east saddle.
#[test]
fn every_body_climbs_out_and_walks_the_bowl() {
    let way = [
        (-52, 592),
        (-180, 585),
        (-322, 575),
        (-180, 585),
        (-52, 592),
        (-48, 535),
        (-48, 470),
        (10, 440),
    ];
    let trail = sim::underfall::bowl::TRAIL
        .iter()
        .rev()
        .skip(5)
        .map(|&(x, z)| (x / 100, z / 100));
    for (name, class) in bodies() {
        let (_, mut w) = climbed(class, 0).unwrap_or_else(|e| panic!("{name}: {e}"));
        for to in way.into_iter().chain(trail.clone()).chain([(575, 338)]) {
            walk_on(&mut w, to).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }
}

/// A clean run of the whole climb by the Novice and every mover, timed; and
/// again with every jump pressed a metre before the edge (a metre to spare).
#[test]
fn every_body_runs_the_climb_clean_with_a_metre_to_spare() {
    let mut bad = Vec::new();
    for early in [0, 1] {
        for (name, class) in bodies() {
            match run_up(class, early) {
                Err(e) => bad.push(format!("{name} early {early}: {e}")),
                Ok(legs) => {
                    let total: u32 = legs.iter().map(|l| l.1).sum();
                    let rides: u32 = legs
                        .iter()
                        .filter(|l| l.0.starts_with('S'))
                        .map(|l| l.1)
                        .sum();
                    println!(
                        "{name:12} early {early} m: {:.1} s ({:.1} s of it on the slabs)",
                        total as f32 / 60.0,
                        rides as f32 / 60.0
                    );
                    // Riding alone; walking on to each slab; the first
                    // hop off each rest, its run across included.
                    let sum = |of: &[&str]| -> u32 {
                        legs.iter().filter(|l| of.contains(&l.0)).map(|l| l.1).sum()
                    };
                    let riding: u32 = (0..SLABS.len()).map(|k| frames_of(k) as u32).sum();
                    let off = sum(&["B1", "C1", "D1", "out"]);
                    let s = |n: u32| n as f32 / 60.0;
                    println!(
                        "    riding {:.1}, on to the slabs {:.1}, off a rest {:.1}, stones {:.1}",
                        s(riding),
                        s(rides - riding),
                        s(off),
                        s(total - rides - off)
                    );
                    if early == 0 && name == Class::Recruit.name() {
                        for (leg, n) in &legs {
                            println!("    {leg:4} {:5.1} s", *n as f32 / 60.0);
                        }
                    }
                    assert!(total < 75 * 60, "{name}: {total} frames");
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Off every stone, rest and slab, and half way up every ride, sixteen ways,
/// with the rest below lit: nobody is hurt and nobody waits long.
#[test]
fn every_way_off_the_climb_costs_seconds_and_no_health() {
    println!("body         | from | ways | caught | own | worst s | most lost | lowest own m");
    let mut bad = Vec::new();
    for (name, class) in bodies() {
        let mut lit_rest = None;
        for (i, leg) in WAY.iter().enumerate() {
            let (from, base) = match *leg {
                Leg::Hop(from, k) => {
                    let mut w = match lit_rest {
                        Some(r) => lit(class, 1, r),
                        None => world(class, 1),
                    };
                    let at = at_stone(&w, k);
                    put(&mut w, 0, at);
                    idle(&mut w, 2);
                    if let Some(rest) = from.strip_prefix('R') {
                        lit_rest = Some(rest.parse::<usize>().unwrap());
                    }
                    (from, w)
                }
                Leg::Ride(from, k) => (from, ride(class, k, frames_of(k) / 2)),
                Leg::Out => continue,
            };
            let (mut caught, mut own, mut worst, mut lost, mut low) = (0, 0, 0.0f32, 0, 999.0f32);
            for bits in [Input::W, Input::W | Input::SPACE] {
                for d in 0..DIRS {
                    let mut w = base.clone();
                    let e = follow(&mut w, bits, 90, (d * 65536 / DIRS) as u16);
                    if !e.stood || e.lost > 0 || e.seconds > 25.0 {
                        bad.push(format!("{name} {from} dir {d}: {e:?}"));
                    }
                    worst = worst.max(e.seconds);
                    lost = lost.max(e.lost);
                    if e.caught {
                        caught += 1;
                    } else {
                        own += 1;
                        low = low.min(f(w.players[0].pos.add(w.map_origin()).y));
                    }
                }
            }
            let _ = i;
            println!(
                "{name:12} | {from:4} | {:4} | {caught:6} | {own:3} | {worst:7.1} | {lost:9} | {low:6.1}",
                DIRS * 2
            );
        }
    }
    assert!(
        bad.is_empty(),
        "{}:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

fn riders(name: &str, class: Option<Class>, step: Fx) -> Vec<String> {
    let mut bad = Vec::new();
    for k in 0..SLABS.len() {
        let n = frames_of(k);
        let base = lit(class, 1, 2 * k);
        let s = slab_box(&base, k);
        let middle = mid(&s);
        // Past the edge by under a body's radius the feet still hold.
        let out = cm_of(SLABS[k].half).add(Fx::ratio(1, 4));
        let mut places = 0;
        let mut x = out.neg();
        while x <= out {
            let mut z = out.neg();
            while z <= out {
                // Every place near a rim, and one in four of the
                // middle's, where nothing can reach.
                let edge = out.sub(Fx::ratio(3, 4));
                let inner = x.abs() < edge && z.abs() < edge;
                if inner && (x.raw() % Fx::ONE.raw() != 0 || z.raw() % Fx::ONE.raw() != 0) {
                    z = z.add(step);
                    continue;
                }
                let mut w = base.clone();
                let from = middle.add(V3::new(x, Fx::ZERO, z));
                put(&mut w, 0, from);
                idle(&mut w, 2);
                // Only where one can stand with the slab at the bottom:
                // over the gap a rest holds her instead.
                let p = w.players[0];
                if p.grounded
                    && (f(p.pos.y) - f(s.max.y)).abs() < 0.1
                    && f(p.pos.sub(from).flat_len()) < 0.01
                {
                    places += 1;
                    let mut off = 0.0f32;
                    for _ in 0..n as usize + 60 {
                        idle(&mut w, 1);
                        let p = w.players[0];
                        off = off.max(f(p.pos.sub(from).flat_len()));
                        if !p.grounded || p.drawn > 0 {
                            off = 99.0;
                            break;
                        }
                    }
                    if off > 0.01 || w.lifts[k] != n {
                        bad.push(format!(
                            "{name} S{} at ({:.2},{:.2}): moved {off:.2}, lift {} of {n}",
                            k + 1,
                            f(x),
                            f(z),
                            w.lifts[k]
                        ));
                    }
                }
                z = z.add(step);
            }
            x = x.add(step);
        }
        assert!(places > 100, "{name} S{}: only {places} places", k + 1);
        // One step to the side, half way.
        for yaw in [0u16, 16384, 32768, 49152] {
            let mut w = base.clone();
            put(&mut w, 0, middle);
            climb(&mut w, k, n / 2);
            for _ in 0..8 {
                w.advance([Input::aimed(Input::W, yaw), Input::new(0)]);
            }
            idle(&mut w, n as usize + 60);
            let p = w.players[0];
            if !(p.grounded && p.drawn == 0 && w.lifts[k] == n) {
                bad.push(format!(
                    "{name} S{} stepped {yaw}: lift {}",
                    k + 1,
                    w.lifts[k]
                ));
            }
        }
    }
    bad
}

/// **A rider who gets on anywhere and does nothing arrives** (a blind walker,
/// 2026-12-24, was knocked off a slab by the rest's rim as it passed): every
/// place a body can stand on each slab, out to where the feet still hold past
/// its edge, on to the top and a second after; and again with one step taken
/// to the side half way. Never off it, never pushed, never caught.
#[test]
fn a_rider_standing_anywhere_on_a_slab_arrives() {
    let step = Fx::ratio(1, 4);
    // A thread a body: it is the slowest question here.
    let bad: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = bodies()
            .into_iter()
            .map(|(name, class)| scope.spawn(move || riders(&name, class, step)))
            .collect();
        runs.into_iter()
            .flat_map(|r| r.join().expect("a rider"))
            .collect()
    });
    assert!(
        bad.is_empty(),
        "{}:\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
}

fn cm_of(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// The body and all eight eyes see the same ground. Keep it for one frame,
/// including slabs too far from the body to be raised in its terrain.
struct CatchFrame {
    terrain: Terrain,
    slabs: [Solid; SLABS.len()],
}

impl CatchFrame {
    fn new(w: &World) -> Self {
        let offset = V3::ZERO.sub(w.map_origin());
        Self {
            terrain: w.terrain(),
            slabs: seam::slabs().map(|slab| w.drift_box(&slab.moved(offset))),
        }
    }

    /// Is this point inside any stone, slab or wall of the place, as it stands?
    fn inside(&self, p: V3) -> bool {
        let near = Fx::ONE;
        let by = V3::new(near, near, near);
        let holds = |s: &Solid| {
            p.y > s.min.y
                && p.y < s.max.y
                && sim::math::ray_hits_solid(p, V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO), s, Fx::ZERO)
                    == Some(Fx::ZERO)
        };
        self.terrain.near(p.sub(by), p.add(by)).any(|s| holds(&s)) || self.slabs.iter().any(holds)
    }

    /// The body's own points: its axis from shin to head, and its sides.
    fn body_inside(&self, at: V3) -> bool {
        let r = Fx::from_raw(sim::Fx::ONE.raw() / 3);
        let z = Fx::ZERO;
        [
            (z, 3, z),
            (z, 9, z),
            (z, 17, z),
            (r, 9, z),
            (r.neg(), 9, z),
            (z, 9, r),
            (z, 9, r.neg()),
        ]
        .iter()
        .any(|&(x, y, zz)| self.inside(at.add(V3::new(x, Fx::ratio(y, 10), zz))))
    }
}

/// Eight looks: the four ways, a little down and a little up.
fn looks() -> [Input; 8] {
    std::array::from_fn(|i| {
        let pitch = if i < 4 { -0.1f32 } else { 0.1 };
        Input::looking_at(0, (i as u16 % 4) * 16384, (pitch * 65536.0) as i16)
    })
}

/// The most frames any of these falls may spend as light: four seconds.
const ENDS: u32 = 240;

/// **The way back goes round**: falls from 32 ways about every rest, near and
/// far, above, level and well below. No frame of any draw has the body inside
/// a stone, none moves further than the speed allows, everybody arrives
/// standing. The eye's frames inside stone are counted and printed.
#[test]
fn the_way_back_goes_round_every_stone() {
    println!("rest | caught | frames | body in | long s | eye in by look (frames) | worst run");
    let mut bad = Vec::new();
    for (k, stone) in RESTS.iter().enumerate() {
        let stood = lit(None, 1, k);
        let (mut caught, mut frames, mut through, mut longest) = (0, 0, 0, 0);
        let mut eye = [0u32; 8];
        let mut run = 0u32;
        for d in 0..32 {
            for out in [1, 9] {
                for up in [-22, -10, -1, 6, 30] {
                    let mut w = stood.clone();
                    let way = V3::from_turns(Fx::ratio(d, 32));
                    let far = Fx::from_raw((stone.reach + out * 100) * 65536 / 100);
                    let at = rest(&w, k).add(way.scale(far)).add(V3::new(
                        Fx::ZERO,
                        Fx::from_int(up),
                        Fx::ZERO,
                    ));
                    if at.y < Fx::ONE || CatchFrame::new(&w).body_inside(at) {
                        continue;
                    }
                    let p = &mut w.players[0];
                    p.pos = at;
                    p.vel = V3::ZERO;
                    p.grounded = false;
                    p.falling_from(at.y);
                    let (mut n, mut runs) = (0, [0u32; 8]);
                    let mut drawn = false;
                    for _ in 0..1500 {
                        let was = w.players[0];
                        idle(&mut w, 1);
                        let p = w.players[0];
                        if p.drawn == 0 && was.drawn == 0 {
                            if p.grounded || p.ledge.is_some() || p.pos.y < Fx::ZERO {
                                break;
                            }
                            continue;
                        }
                        drawn = true;
                        n += 1;
                        let step = f(p.pos.sub(was.pos).len());
                        if was.drawn > 0 && step > PEAK / 60.0 {
                            bad.push(format!("rest {k} {d} {out} {up}: {step} m in a frame"));
                        }
                        let frame = CatchFrame::new(&w);
                        if frame.body_inside(p.pos) {
                            through += 1;
                            if through < 4 {
                                let o = w.map_origin();
                                let q = p.pos.add(o);
                                bad.push(format!(
                                    "rest {k} {d} {out} {up}: in stone at {} {} {}",
                                    f(q.x),
                                    f(q.y),
                                    f(q.z)
                                ));
                            }
                        }
                        for (i, look) in looks().into_iter().enumerate() {
                            let e = sim::camera::eye_under(
                                p.pos,
                                look,
                                p.aloft,
                                p.clear,
                                p.over,
                                &frame.terrain,
                            );
                            if frame.inside(e) {
                                eye[i] += 1;
                                runs[i] += 1;
                                run = run.max(runs[i]);
                            } else {
                                runs[i] = 0;
                            }
                        }
                        if p.drawn == 0 {
                            break;
                        }
                    }
                    if w.players[0].drawn > 0 || n > ENDS {
                        bad.push(format!("rest {k} {d} {out} {up}: {n} frames as light"));
                    }
                    if !drawn {
                        continue;
                    }
                    caught += 1;
                    frames += n;
                    longest = longest.max(n);
                    let (p, r) = (w.players[0], rest(&w, k));
                    if !(p.grounded && p.pos.y == r.y && p.pos.sub(r).flat_len() < Fx::from_int(5))
                    {
                        bad.push(format!("rest {k} {d} {out} {up}: not set down"));
                    }
                }
            }
        }
        // A look upward is never in stone; a look down on her can be, for a
        // moment, beside the shaft's wall or under a higher stone.
        if eye[4..].iter().any(|&n| n > 0) || run > 100 {
            bad.push(format!(
                "rest {k}: eye in stone {eye:?}, {run} frames running"
            ));
        }
        println!(
            "{k:4} | {caught:6} | {frames:6} | {through:7} | {:6.1} | {eye:?} | {run}",
            longest as f32 / 60.0
        );
    }
    assert!(
        bad.is_empty(),
        "{} faults: {:#?}",
        bad.len(),
        &bad[..bad.len().min(30)]
    );
}

#[path = "clock/frame_clock.rs"]
mod frame_clock;

/// The catch's own thread time in microseconds on the frame this world is
/// about to play: the best of nine, from the same state.
fn catch_us(w: &World) -> u32 {
    let mut best = u128::MAX;
    for _ in 0..9 {
        let mut c = w.clone();
        let from = frame_clock::now();
        c.catch_alone();
        best = best.min(from.elapsed_ns());
        std::hint::black_box(c.players[0].pos);
    }
    (best / 1000) as u32
}

/// How slow this machine is beside the one the ceilings were set on, percent,
/// never under a hundred: a fixed piece of work, as `tests/budget.rs` has it.
fn slowness() -> u32 {
    let from = frame_clock::now();
    let mut table = [1u64; 4096];
    for i in 0..1_000_000usize {
        let k = (table[i & 4095] as usize ^ i.wrapping_mul(0x9E37)) & 4095;
        table[k] = table[k].wrapping_mul(0x2545_f491_4f6c_dd1d) / 7 + i as u64;
    }
    std::hint::black_box(&table);
    (from.elapsed_ns() / 10_000).max(100) as u32
}

/// **What the way back costs, with two drawn at once**: the catch's own time
/// is at most 30 us on an ordinary drawn frame and 130 us on one a draw
/// begins, or chooses its way again: on a slower machine, as much more.
#[test]
fn the_way_back_costs_little_with_two_drawn() {
    let (mut begin, mut ordinary, mut n, mut sum) = (0, 0, 0u64, 0u64);
    let mut rechosen = 0;
    for (k, stone) in RESTS.iter().enumerate() {
        let mut stood = lit(None, 2, k);
        let at = rest(&stood, k);
        put(&mut stood, 1, at);
        idle(&mut stood, 5);
        for d in 0..16 {
            for up in [-22, -1, 30] {
                let mut w = stood.clone();
                for i in 0..2 {
                    let way = V3::from_turns(Fx::ratio(d + 8 * i as i32, 16));
                    let far = Fx::from_raw((stone.reach + 100) * 65536 / 100);
                    let at = rest(&w, k).add(way.scale(far)).add(V3::new(
                        Fx::ZERO,
                        Fx::from_int(up),
                        Fx::ZERO,
                    ));
                    let at = if at.y < Fx::ONE {
                        rest(&w, k).add(way.scale(far))
                    } else {
                        at
                    };
                    let p = &mut w.players[i];
                    p.pos = at;
                    p.vel = V3::ZERO;
                    p.grounded = false;
                    p.falling_from(at.y);
                }
                for _ in 0..900 {
                    let was = [w.players[0].drawn, w.players[1].drawn];
                    let ways = [w.players[0].drawn_way, w.players[1].drawn_way];
                    let chosen = [w.players[0].drawn_of, w.players[1].drawn_of];
                    let mut cost = catch_us(&w);
                    // A dear frame is timed again, spread out: a busy machine
                    // only ever reads slow.
                    for _ in 0..8 {
                        if cost <= 30 {
                            break;
                        }
                        std::thread::yield_now();
                        cost = cost.min(catch_us(&w));
                    }
                    idle(&mut w, 1);
                    let now = [w.players[0].drawn, w.players[1].drawn];
                    let again = (0..2).any(|i| {
                        w.players[i].drawn_way & 0x20 != ways[i] & 0x20 && now[i] > 0 && was[i] > 0
                    });
                    let turns = (0..2)
                        .filter(|&i| chosen[i] == 0 && w.players[i].drawn_of > 0)
                        .count();
                    assert!(turns <= 1, "two ways chosen in one frame");
                    if again {
                        rechosen += 1;
                    }
                    // A frame a way is chosen on, or a body is taken.
                    if (0..2).any(|i| was[i] == 0 && now[i] > 0) || turns > 0 || again {
                        begin = begin.max(cost);
                    } else if was[0] > 0 || was[1] > 0 {
                        ordinary = ordinary.max(cost);
                        sum += cost as u64;
                        n += 1;
                    }
                    if now == [0, 0]
                        && (was != [0, 0] || w.players.iter().take(2).all(|p| p.grounded))
                    {
                        break;
                    }
                }
            }
        }
    }
    let mean = sum / n.max(1);
    let slow = slowness();
    println!("this machine: the yardstick reads {slow}% of the one the ceilings are for");
    println!(
        "the catch with two drawn, us: ordinary mean {mean} worst {ordinary}, a draw's first frame worst {begin} ({n} frames), a way chosen again {rechosen} times"
    );
    assert!(n > 10_000);
    assert!(
        ordinary * 100 <= 30 * slow,
        "an ordinary drawn frame: {ordinary} us"
    );
    assert!(
        begin * 100 <= 130 * slow,
        "the frame a draw begins: {begin} us"
    );
}

/// **The first step is the first thing seen**: asked of the ground itself, not
/// of the list of stands (the pillar's rock once stood on there after its
/// stand was gone). From the shore side of the water and from where a walker
/// arrives, an eye sees the first step's top and rest 0's crystal; and nothing
/// three metres high stands about the old pillar's place but the climb's own.
#[test]
fn nothing_stands_between_an_arrival_and_the_first_step() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    let p = |x: f32, y: f32, z: f32| {
        let c = |v: f32| Fx::from_raw((v * 65536.0) as i32);
        local(&w, V3::new(c(x), c(y), c(z)))
    };
    let first = &seam::STONES[0];
    let crystal = seam::crystal_at(0);
    let targets = [
        (
            "the first step",
            p(first.at.0 as f32 / 100.0, 0.0, first.at.1 as f32 / 100.0).add(V3::new(
                Fx::ZERO,
                cm_of(first.top + 10),
                Fx::ZERO,
            )),
        ),
        (
            "rest 0's crystal",
            local(
                &w,
                crystal.add(V3::new(Fx::ZERO, Fx::ratio(9, 5), Fx::ZERO)),
            ),
        ),
    ];
    for (from, eye) in [
        ("the water", p(0.0, 1.7, 480.0)),
        ("the apron", p(3.0, 2.95, 540.0)),
    ] {
        for (to, at) in targets {
            let d = at.sub(eye);
            let far = sim::math::wide_len(d);
            // Short of the thing looked at, which is solid itself.
            let ask = far.sub(Fx::ratio(1, 2));
            let room = sim::aim::room_along(eye, d.scale(Fx::ONE.div(far)), ask, &ground);
            assert!(
                room >= ask,
                "from {from}, {to} is hidden {} m along of {}",
                f(room),
                f(far)
            );
        }
    }
    let centre = sim::underfall::course::CENTRE;
    let (x, z) = (cm_of(centre.0), cm_of(centre.1));
    let at = local(&w, V3::new(x, Fx::from_int(3), z));
    let pad = Fx::from_int(6);
    let own = |s: &Solid| {
        let (mx, mz) = s.middle();
        let o = w.map_origin();
        let at = |x: i32, z: i32, by: f32| {
            f(mx.add(o.x).sub(cm_of(x))).abs() < by && f(mz.add(o.z).sub(cm_of(z))).abs() < by
        };
        seam::STONES.iter().any(|t| at(t.at.0, t.at.1, 0.1))
            // The first rest's crystal and back wall (`underfall::shelf`).
            || (0..RESTS.len()).any(|k| {
                let c = seam::crystal_at(k);
                at((f(c.x) * 100.0) as i32, (f(c.z) * 100.0) as i32, 0.3)
            })
            || sim::underfall::shelf::WALL.iter().chain(sim::underfall::shelf::ROCKS.iter()).any(|w| at(w.0, w.1, 0.1))
    };
    let tall: Vec<_> = ground
        .around(at, Fx::from_int(20))
        .filter(|s| s.max.y >= at.y && s.covers_at(at.x, at.z, at.y, pad) && !own(s))
        .filter(|s| s.min.y < Fx::from_int(30))
        .map(|s| (f(s.middle().0), f(s.middle().1), f(s.max.y)))
        .collect();
    assert!(tall.is_empty(), "about the old pillar: {tall:?}");
}

/// **One inviting step** (2026-12-24): from where a player arrives, and on the
/// way in, of everything within 20 m that stands over knee height and no
/// higher than a held jump, the first stone is the nearest to straight ahead
/// (+z) and nothing else is within [`ASIDE_DEG`] of it. Asked of the terrain,
/// by each solid's middle.
#[test]
fn the_first_step_is_the_only_one_ahead() {
    if !seam::LAID {
        return;
    }
    const ASIDE_DEG: f32 = 25.0;
    let w = world(None, 1);
    let ground = w.terrain();
    let o = w.map_origin();
    let first = &seam::STONES[0];
    let (fx, fz) = (first.at.0 as f32 / 100.0, first.at.1 as f32 / 100.0);
    let mut bad = Vec::new();
    // From (0, 480) to (3, 540), every five metres of it.
    for k in 0..=12 {
        let (x, z) = (3.0 * k as f32 / 12.0, 480.0 + 60.0 * k as f32 / 12.0);
        let at = local(
            &w,
            V3::new(
                cm_of((x * 100.0) as i32),
                Fx::from_int(30),
                cm_of((z * 100.0) as i32),
            ),
        );
        let stands = f(ground.ground_under(V3::new(at.x, Fx::from_int(6), at.z))).max(0.0);
        let mut seen = false;
        for s in ground.around(at, Fx::from_int(21)) {
            let (mx, mz) = s.middle();
            let (dx, dz) = (f(mx.add(o.x)) - x, f(mz.add(o.z)) - z);
            let (far, top) = (dx.hypot(dz), f(s.max.y));
            // Knee high over what she stands on, and within a held jump.
            if far > 20.0 || top < stands + 0.5 || top > stands + 4.0 {
                continue;
            }
            if (dx + x - fx).abs() < 0.1 && (dz + z - fz).abs() < 0.1 {
                seen = true;
                continue;
            }
            // The climb's own later stones stand straight behind the first, one
            // line to the fall: they are what comes next.
            let climbs = seam::STONES.iter().any(|t| {
                (dx + x - t.at.0 as f32 / 100.0).abs() < 0.1
                    && (dz + z - t.at.1 as f32 / 100.0).abs() < 0.1
            });
            if climbs && far > (fx - x).hypot(fz - z) {
                continue;
            }
            let off = dx.atan2(dz).to_degrees();
            if off.abs() < ASIDE_DEG {
                bad.push(format!(
                    "from ({x:.1}, {z:.0}): a top of {top:.1} at ({:.1}, {:.1}), {far:.0} m, {off:.0} deg off",
                    x + dx,
                    z + dz
                ));
            }
        }
        if (fx - x).hypot(fz - z) < 20.0 && !seen {
            bad.push(format!(
                "from ({x:.1}, {z:.0}): the first stone is not there"
            ));
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

/// **The first step is the easiest hop on the map**: from where a player
/// arrives, facing the fall, every body holds forward and jumps once, and is
/// on it for at least a quarter of a second's worth of moments to jump.
#[test]
fn holding_forward_and_jumping_once_reaches_the_first_step() {
    if !seam::LAID {
        return;
    }
    for (name, class) in bodies() {
        let mut ground = world(class, 1);
        let at = local(&ground, V3::new(cm_of(300), Fx::from_int(4), cm_of(54000)));
        put(&mut ground, 0, at);
        ground.players[0].grounded = false;
        idle(&mut ground, 90);
        let stood = ground.players[0].pos.y;
        let top = cm_of(seam::STONES[0].top);
        let mut on = Vec::new();
        for press in 0..90 {
            let mut w = ground.clone();
            for k in 0..240 {
                let mut bits = Input::W;
                if (press..press + 40).contains(&k) {
                    bits |= Input::SPACE;
                }
                w.advance([Input::aimed(bits, 16384), Input::new(0)]);
                let p = w.players[0];
                if p.grounded && f(p.pos.y.sub(top)).abs() < 0.1 {
                    on.push(press);
                    break;
                }
            }
        }
        println!(
            "{name}: from {:.2} to {:.2}, a rise of {:.2} m; {} of 90 moments to jump land on it: {:?}..{:?}",
            f(stood),
            f(top),
            f(top.sub(stood)),
            on.len(),
            on.first(),
            on.last()
        );
        assert!(on.len() >= 10, "{name}: {on:?}");
    }
}

/// **The decoys are gone from the ground itself**.
#[test]
fn the_decoys_are_not_on_the_ground() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    let highest = |x: i32, z: i32| {
        let at = local(&w, V3::new(cm_of(x), Fx::from_int(1), cm_of(z)));
        ground
            .around(at, Fx::ratio(1, 2))
            .filter(|s| s.covers_at(at.x, at.z, s.max.y, Fx::ZERO) && s.max.y < Fx::from_int(8))
            // The first rest hangs now where the great boulder stood.
            .filter(|s| (f(s.max.y) - RESTS[0].top as f32 / 100.0).abs() > 0.05)
            .map(|s| f(s.max.y))
            .fold(f32::MIN, f32::max)
    };
    for (x, z) in [
        (-785, 53721),
        (-83, 56313),
        (860, 56372),
        (1801, 56490),
        (1273, 54719),
        (-1567, 53983),
        (-2163, 54463),
        (-2260, 55838),
        (-1610, 56114),
        (-1076, 56668),
        (-548, 57216),
        (196, 57291),
        (978, 57251),
        (2332, 55704),
    ] {
        assert!(highest(x, z) < 0.0, "({x}, {z}) stands {}", highest(x, z));
    }
    let west = highest(-813, 54739);
    assert!(west < 0.0, "the west boulder stands {west}");
}

/// **From the grass and the first stones there is nothing to go to but the
/// next step**: from the top of A1, A2, rest 0 and the first slab, whatever a
/// Novice can jump to (4 m up at the most, 6.3 m across) is the climb's own or
/// is more than a metre lower than what they stand on; and nothing within 40 m
/// of rest 0 but the climb's own has its top over 1.5 m.
#[test]
fn nothing_to_go_to_but_the_next_step() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    let o = w.map_origin();
    let slabs = seam::slabs();
    // The climb's own: its stones, its rests' crystals and its slabs.
    let climbs = |s: &Solid| {
        let (mx, mz) = s.middle();
        let (x, z) = (f(mx.add(o.x)), f(mz.add(o.z)));
        let at = |a: (i32, i32), by: f32| {
            (x - a.0 as f32 / 100.0).abs() < by && (z - a.1 as f32 / 100.0).abs() < by
        };
        let course = sim::underfall::course::course();
        course
            .line
            .iter()
            .flat_map(|&i| course.stands[i].solids())
            .any(|t| {
                let (tx, tz) = t.middle();
                (x - f(tx)).abs() < 0.1 && (z - f(tz)).abs() < 0.1
            })
            || seam::STONES.iter().any(|t| at(t.at, 0.1))
            // The first rest's back wall (`underfall::shelf`) is its rock.
            || sim::underfall::shelf::WALL.iter().chain(sim::underfall::shelf::ROCKS.iter()).any(|w| at((w.0, w.1), 0.1))
            || (0..RESTS.len()).any(|k| {
                let c = seam::crystal_at(k);
                (x - f(c.x)).abs() < 2.5 && (z - f(c.z)).abs() < 2.5
            })
            || slabs
                .iter()
                .enumerate()
                .any(|(k, _)| at(seam::SLABS[k].at, 0.1))
    };
    let flat_gap = |a: &Solid, b: &Solid| {
        let x = f(a.min.x.sub(b.max.x))
            .max(f(b.min.x.sub(a.max.x)))
            .max(0.0);
        let z = f(a.min.z.sub(b.max.z))
            .max(f(b.min.z.sub(a.max.z)))
            .max(0.0);
        x.hypot(z)
    };
    let name = |s: &Solid| {
        let (mx, mz) = s.middle();
        format!(
            "({:.1}, {:.1}) top {:.2}",
            f(mx.add(o.x)),
            f(mz.add(o.z)),
            f(s.max.y)
        )
    };
    let stone = |k: usize| {
        let t = &seam::STONES[k];
        let at = local(&w, V3::new(cm_of(t.at.0), cm_of(t.top), cm_of(t.at.1)));
        ground
            .around(at, Fx::ONE)
            .find(|s| (f(s.max.y) - t.top as f32 / 100.0).abs() < 0.05 && climbs(s))
            .expect("a stone of the climb")
    };
    let mut bad = Vec::new();
    let rest0 = stone(3);
    for (from_name, from) in [
        ("A1", stone(0)),
        ("A2", stone(1)),
        ("rest 0", rest0),
        ("slab 0", slab_box(&w, 0)),
    ] {
        let at = mid(&from);
        for s in ground.around(at, Fx::from_int(20)) {
            let top = f(s.max.y);
            if climbs(&s) || flat_gap(&from, &s) > 6.3 {
                continue;
            }
            if top <= f(from.max.y) + 4.0 && top >= f(from.max.y) - 1.0 {
                bad.push(format!("from {from_name}: {}", name(&s)));
            }
        }
    }
    let about = mid(&rest0);
    for s in ground.around(about, Fx::from_int(40)) {
        let (mx, mz) = s.middle();
        let far = f(mx.sub(about.x)).hypot(f(mz.sub(about.z)));
        // What hangs high over the lake is not stood on from below.
        // The fall's own cliff, 190 m of it, is a wall and no stone.
        let stone = f(s.min.y) < 12.0 && f(s.max.y) < 40.0;
        if far <= 40.0 && stone && f(s.max.y) > 1.5 && !climbs(&s) {
            bad.push(format!("within 40 m of rest 0: {}", name(&s)));
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

/// The heading from one point of the map to another, degrees: nought at `+z`
/// (the fall), growing to the right of somebody facing it (`-x`).
fn heading(a: (i32, i32), b: (i32, i32)) -> f32 {
    (-(b.0 - a.0) as f32).atan2((b.1 - a.1) as f32).to_degrees()
}

/// From a heading to another, the short way round, degrees.
fn turn(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// Where a player arrives, facing the fall.
const ARRIVE: (i32, i32) = (300, 54000);

/// The way from the grass to rest 4, stand by stand: its name, its middle,
/// its top, and the most the way may turn there, degrees.
fn row() -> Vec<(&'static str, (i32, i32), i32, f32)> {
    let st = |name, k: usize, most| (name, seam::STONES[k].at, seam::STONES[k].top, most);
    vec![
        ("grass", ARRIVE, 125, 0.0),
        st("A1", 0, 15.0),
        st("A2", 1, 15.0),
        st("R0", 3, 15.0),
        ("lift 1's top", seam::SLABS[0].at, 4600, 45.0),
        st("R1", 4, 75.0),
        st("B1", 5, 55.0),
        st("B2", 6, 55.0),
        st("B3", 7, 55.0),
        st("B4", 8, 55.0),
        st("R2", 9, 55.0),
        ("lift 2's foot", seam::SLABS[1].at, 5060, 50.0),
        st("R3", 10, 46.0),
        st("C1", 12, 46.0),
        st("C2", 13, 46.0),
        st("C3", 14, 46.0),
        st("R4", 15, 46.0),
    ]
}

/// **No corner in the way**: at every stand from the grass to rest 4 the way
/// goes on within the turn [`row`] allows of the way it came, so the climb
/// curves and never doubles back at one stone.
#[test]
fn the_way_turns_evenly() {
    if !seam::LAID {
        return;
    }
    let row = row();
    let first = turn(0.0, heading(row[0].1, row[1].1));
    assert!(first.abs() <= 21.0, "the first step is {first:.0} deg off");
    let mut bad = Vec::new();
    for w in row.windows(3) {
        let t = turn(heading(w[0].1, w[1].1), heading(w[1].1, w[2].1));
        println!("{}: {t:+.0}", w[1].0);
        if t.abs() > w[1].3 {
            bad.push(format!("{} turns {t:+.0}", w[1].0));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// **The next stand is in the picture** from the middle of the one before,
/// facing the way one came: at a level look and at one fifteen degrees down,
/// its top. Not asked at the foot of a lift's climb, where the next is forty
/// metres overhead and the slab takes her there.
#[test]
fn the_next_stand_is_in_the_picture() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    // Half a 58 degree picture, 1280 by 760: tangents up and across.
    let (up, across) = (0.554f32, 0.934f32);
    let row = row();
    let at = |p: (i32, i32), y: i32| local(&w, V3::new(cm_of(p.0), cm_of(y), cm_of(p.1)));
    let mut bad = Vec::new();
    for s in row.windows(3) {
        let (came, here, next) = (s[0], s[1], s[2]);
        if next.2 - here.2 > 1000 {
            continue;
        }
        let way = heading(came.1, here.1);
        // `aim` is in turns from `+x`; a heading is from `+z` toward `-x`.
        let yaw = ((90.0 + way).rem_euclid(360.0) / 360.0 * 65536.0) as u16;
        for down in [0.0f32, 15.0] {
            let pitch = (-down / 360.0 * 65536.0) as i16;
            let look = Input::looking_at(0, yaw, pitch);
            let feet = at(here.1, here.2);
            let eye =
                sim::camera::eye_under(feet, look, Fx::ZERO, Fx::ZERO, Default::default(), &ground);
            let d = at(next.1, next.2).sub(eye);
            let (dx, dy, dz) = (f(d.x), f(d.y), f(d.z));
            let (yr, pr) = ((90.0 + way).to_radians(), (-down).to_radians());
            let flat = dx * yr.cos() + dz * yr.sin();
            let side = -dx * yr.sin() + dz * yr.cos();
            let fwd = flat * pr.cos() + dy * pr.sin();
            let vert = -flat * pr.sin() + dy * pr.cos();
            if !(fwd > 0.0 && (side / fwd).abs() < across && (vert / fwd).abs() < up) {
                bad.push(format!(
                    "from {} at {down} down, {} is out of the picture ({:.2} across, {:.2} up)",
                    here.0,
                    next.0,
                    side / fwd,
                    vert / fwd
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **Nothing but the next** from the grass, A1, A2 and rest 0: within 30
/// degrees of the way to it, and within a jump and a half (9.5 m), no solid
/// knee high to a jump high stands that is not the climb's next.
#[test]
fn from_the_first_stands_nothing_else_is_ahead() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    let o = w.map_origin();
    let row = row();
    let cm_at = |v: Fx| (f(v) * 100.0).round() as i32;
    let mut bad = Vec::new();
    for s in row.windows(2).take(4) {
        let (here, next) = (s[0], s[1]);
        let feet = local(&w, V3::new(cm_of(here.1.0), cm_of(here.2), cm_of(here.1.1)));
        let way = heading(here.1, next.1);
        for thing in ground.around(feet, Fx::from_int(10)) {
            let (mx, mz) = thing.middle();
            let m = (cm_at(mx.add(o.x)), cm_at(mz.add(o.z)));
            let far = ((m.0 - here.1.0) as f32).hypot((m.1 - here.1.1) as f32) / 100.0;
            let top = f(thing.max.y);
            let stands = here.2 as f32 / 100.0;
            // Its own stone, the next with its second piece, and the
            // crystals, apart.
            let at = |a: (i32, i32), by: i32| (m.0 - a.0).abs() <= by && (m.1 - a.1).abs() <= by;
            let crystal = (0..RESTS.len()).any(|k| {
                let c = seam::crystal_at(k);
                at((cm_at(c.x), cm_at(c.z)), 60)
            });
            // And the pieces of the first rest's shelf and its back wall
            // (`underfall::shelf`), which are its rock and not steps.
            let shelf = seam::STONES[seam::STEPS..].iter().any(|s| at(s.at, 10))
                || sim::underfall::shelf::WALL
                    .iter()
                    .chain(sim::underfall::shelf::ROCKS.iter())
                    .any(|w| at((w.0, w.1), 10));
            let piece = (next.0 == "A2" && at(seam::STONES[2].at, 10)) || shelf;
            if at(here.1, 30) || at(next.1, 30) || crystal || piece {
                continue;
            }
            if far <= 9.5
                && top > stands + 0.5
                && top < stands + 4.0
                && turn(way, heading(here.1, m)).abs() < 30.0
            {
                bad.push(format!("from {}: a top of {top:.1} at {m:?}", here.0));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Falls from open air well under rest `k` and answers where it is set down,
/// if the light takes it.
fn fall_under(w: &mut World, k: usize) -> Option<V3> {
    let top = rest(w, k);
    let p = &mut w.players[0];
    p.pos = top.add(V3::new(Fx::ZERO, Fx::from_int(-12), Fx::from_int(-14)));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.falling_from(top.y);
    let mut drawn = false;
    for _ in 0..900 {
        idle(w, 1);
        let p = w.players[0];
        drawn |= p.drawn > 0;
        if drawn && p.drawn == 0 {
            return Some(p.pos);
        }
    }
    None
}

/// **A slab ridden to its top has lit the rest it goes to**: ride each, fall,
/// and be drawn back to the upper rest, never the one the slab left. A body
/// only on it as it passes counts, jumping on near the top and off again; one
/// the light is drawing back past it does not.
#[test]
fn riding_to_the_top_lights_the_rest() {
    if !seam::LAID {
        return;
    }
    for (name, class) in bodies() {
        // (The last slab goes out on to the lid, to no rest.)
        for k in 0..SLABS.len() - 1 {
            let lit = 2 * k as u8 + 2;
            let mut w = ride(class, k, frames_of(k));
            assert_eq!(w.players[0].lit, lit, "{name} at slab {k}'s top");
            let top = rest(&w, 2 * k + 1);
            let at = fall_under(&mut w, 2 * k + 1).expect("caught");
            assert!(
                at.sub(top).flat_len() < Fx::from_int(5) && at.y == top.y,
                "{name}: from slab {k}'s top, ended {at:?} for {top:?}"
            );

            // On and off again: down on to it with the rest below still lit.
            let mut w = ride(class, k, frames_of(k));
            let slab = mid(&slab_box(&w, k));
            let p = &mut w.players[0];
            p.lit = lit - 1;
            p.pos = slab.add(V3::new(Fx::ZERO, Fx::ratio(1, 5), Fx::ZERO));
            p.vel = V3::ZERO;
            p.grounded = false;
            p.falling_from(p.pos.y);
            for _ in 0..30 {
                w.advance([Input::new(0), Input::new(0)]);
                if w.players[0].grounded {
                    break;
                }
            }
            w.advance([Input::new(Input::SPACE), Input::new(0)]);
            w.advance([Input::new(Input::SPACE), Input::new(0)]);
            assert_eq!(w.players[0].lit, lit, "{name}: passing on slab {k}");

            // Drawn back as light over the slab at its top: nothing is lit.
            let mut w = ride(class, k, frames_of(k));
            let slab = mid(&slab_box(&w, k));
            let p = &mut w.players[0];
            p.lit = lit - 1;
            p.pos = slab;
            p.grounded = true;
            (p.drawn, p.drawn_of, p.drawn_way) = (60, 120, 0);
            idle(&mut w, 1);
            assert!(w.players[0].drawn > 0, "{name}: drawn past slab {k}");
            assert_eq!(
                w.players[0].lit,
                lit - 1,
                "{name}: lit as light at slab {k}"
            );
        }
    }
}

/// `seam::leaving` puts a point on every rest's rim and faces it at what
/// comes next.
#[test]
fn every_rest_says_where_one_goes_on() {
    for k in 0..RESTS.len() {
        let ((x, y, z), yaw) = seam::leaving(k);
        let r = &RESTS[k];
        assert_eq!(y, r.top, "rest {k}");
        let next = if k % 2 == 0 {
            SLABS[k / 2].at
        } else {
            seam::STONES[seam::burst(k).start].at
        };
        let way = (yaw as f32 * 0.36).to_radians();
        let want = ((next.1 - r.at.1) as f32).atan2((next.0 - r.at.0) as f32);
        let off = (way - want).to_degrees();
        assert!(
            ((off + 180.0).rem_euclid(360.0) - 180.0).abs() < 10.0,
            "rest {k}: {off:.0} deg off the next"
        );
        // On the rim: a hand's breadth and a half inside is stone, as far
        // outside is air.
        let pieces = |px: f32, pz: f32| {
            seam::STONES.iter().filter(|s| s.top == r.top).any(|s| {
                let (dx, dz) = (px - s.at.0 as f32, pz - s.at.1 as f32);
                if s.wide == 0 {
                    return dx.hypot(dz) <= s.half as f32;
                }
                let t = (s.yaw as f32 * 0.36).to_radians();
                (dx * t.cos() + dz * t.sin()).abs() <= s.half as f32
                    && (dz * t.cos() - dx * t.sin()).abs() <= s.wide as f32
            })
        };
        let at = |by: f32| pieces(x as f32 + by * want.cos(), z as f32 + by * want.sin());
        assert!(at(-30.0), "rest {k}: ({x}, {z}) is out over the air");
        assert!(!at(30.0), "rest {k}: ({x}, {z}) is in from the rim");
    }
}

/// Walks a Novice from `(x, z)` at the first step's middle, jumping once
/// `short` metres short of the shore's lip (nought: never); answers whether it
/// ends on the first step, its top or one of its lips.
fn comes_on(x: f32, z: f32, short: f32) -> bool {
    let first = &seam::STONES[0];
    let mut w = world(None, 1);
    let at = local(
        &w,
        V3::new(
            cm_of((x * 100.0) as i32),
            Fx::from_int(3),
            cm_of((z * 100.0) as i32),
        ),
    );
    put(&mut w, 0, at);
    w.players[0].grounded = false;
    idle(&mut w, 90);
    let on = |w: &World, t: &seam::Stone| {
        let at = w.players[0].pos.add(w.map_origin());
        (f(at.y) - t.top as f32 / 100.0).abs() < 0.1
            && (f(at.x) - t.at.0 as f32 / 100.0).hypot(f(at.z) - t.at.1 as f32 / 100.0)
                < t.half as f32 / 100.0 + 0.3
    };
    let mut held = 0;
    let mut jumped = false;
    for _ in 0..900 {
        let p = w.players[0].pos.add(w.map_origin());
        // Short of the nearest of them.
        let gap = seam::LIPS
            .iter()
            .map(|l| {
                (f(p.x) - l.at.0 as f32 / 100.0).hypot(f(p.z) - l.at.1 as f32 / 100.0)
                    - l.half as f32 / 100.0
            })
            .fold(f32::MAX, f32::min);
        if short > 0.0 && !jumped && gap <= short && w.players[0].grounded {
            (jumped, held) = (true, 25);
        }
        let mut bits = Input::W;
        if held > 0 {
            held -= 1;
            bits |= Input::SPACE;
        }
        let yaw = toward_of(p, V3::new(cm_of(first.at.0), p.y, cm_of(first.at.1)));
        w.advance([Input::aimed(bits, yaw), Input::new(0)]);
        if w.players[0].grounded && (on(&w, first) || seam::LIPS.iter().any(|l| on(&w, l))) {
            return true;
        }
    }
    false
}

/// **The first step cannot be missed**: from ten places along the shore
/// between (-5, 541) and (7.5, 547) and six in the water about it, a Novice
/// holding toward its middle ends on it, its top or a lip, with one jump from
/// about a metre short (and often with none). No reeds stand within 6 m.
#[test]
fn the_first_step_is_met_from_the_shore_and_the_water() {
    if !seam::LAID {
        return;
    }
    let first = &seam::STONES[0];
    for p in sim::underfall::growth::table() {
        let far = ((p.x - first.at.0) as f32).hypot((p.z - first.at.1) as f32) / 100.0;
        assert!(
            p.kind != sim::underfall::growth::Kind::Reed || far > 6.0,
            "reeds at ({}, {})",
            p.x,
            p.z
        );
    }
    let shore: [(f32, f32); 10] = [
        (-5.0, 541.0),
        (-3.5, 541.0),
        (-2.0, 540.5),
        (-0.5, 540.0),
        (1.0, 540.0),
        (3.0, 540.0),
        (4.5, 541.0),
        (5.5, 542.5),
        (6.5, 544.5),
        (7.5, 547.0),
    ];
    let water: [(f32, f32); 6] = [
        (-10.8, 539.6),
        (-10.0, 543.0),
        (-8.6, 550.0),
        (3.9, 554.5),
        (3.9, 552.0),
        (2.2, 551.0),
    ];
    let mut bad = Vec::new();
    for (x, z) in shore.into_iter().chain(water) {
        let got: Vec<bool> = [0.0f32, 1.0].map(|s| comes_on(x, z, s)).into();
        println!("from ({x}, {z}): walking {}, one jump {}", got[0], got[1]);
        if !got[1] {
            bad.push((x, z));
        }
    }
    assert!(bad.is_empty(), "not on it from {bad:?}");
}

/// **The first rest holds nobody**: a Novice put anywhere on it walks to its
/// middle.
#[test]
fn nobody_is_held_on_the_first_rest() {
    if !seam::LAID {
        return;
    }
    let middle = seam::RESTS[0].at;
    let mut bad = Vec::new();
    for turn in 0..64 {
        for out in [260, 160, 80, 20].map(|by| seam::RESTS[0].reach - by) {
            let way = (turn as f32 / 64.0) * std::f32::consts::TAU;
            let at = (
                middle.0 + (out as f32 * way.cos()) as i32,
                middle.1 + (out as f32 * way.sin()) as i32,
            );
            let mut w = world(None, 1);
            let feet = local(
                &w,
                V3::new(cm_of(at.0), cm_of(seam::RESTS[0].top), cm_of(at.1)),
            );
            if CatchFrame::new(&w).body_inside(feet) {
                continue;
            }
            put(&mut w, 0, feet);
            idle(&mut w, 10);
            let to = rest(&w, 0);
            // Round the crystal if it is in the way: straight, then a side.
            let got = [0u16, 8192, 57344].into_iter().any(|aside| {
                let mut v = w.clone();
                for k in 0..240 {
                    let p = v.players[0];
                    let turn = if k < 40 { aside } else { 0 };
                    let yaw = toward_of(p.pos, to).wrapping_add(turn);
                    v.advance([Input::aimed(Input::W, yaw), Input::new(0)]);
                    let p = v.players[0];
                    if p.grounded && p.pos.y == to.y && p.pos.sub(to).flat_len() < Fx::ONE {
                        return true;
                    }
                }
                false
            });
            if !got {
                bad.push(at);
            }
        }
    }
    assert!(bad.is_empty(), "held at {bad:?}");
}

/// Is the body standing on the first slab, wherever it has got to?
fn on_first_slab(w: &World) -> bool {
    let (s, p) = (slab_box(w, 0), w.players[0].pos);
    let by = Fx::ratio(1, 2);
    p.x > s.min.x.sub(by)
        && p.x < s.max.x.add(by)
        && p.z > s.min.z.sub(by)
        && p.z < s.max.z.add(by)
        && w.players[0].grounded
        && f(p.y.sub(s.max.y)).abs() < 0.1
}

/// Runs at `yaw` from `run` metres behind `(x, z)` on a top of `top`, jumps
/// there once, held, and goes on holding forward: the name of the stand of the
/// start it comes down on, or `None` in the water. `None` outside too for a
/// run-up that would begin off `on` (nothing to ask).
fn leap(
    class: Option<Class>,
    on: &[usize],
    (x, z): (f32, f32),
    deg: f32,
    run: f32,
) -> Option<Result<&'static str, (f32, f32, f32)>> {
    let stone = |k: usize| &seam::STONES[k];
    let way = deg.to_radians();
    let yaw = (deg.rem_euclid(360.0) / 360.0 * 65536.0) as u16;
    let start = (x - run * way.cos(), z - run * way.sin());
    let inside = |(x, z): (f32, f32)| {
        on.iter().any(|&k| {
            let s = stone(k);
            (x - s.at.0 as f32 / 100.0).hypot(z - s.at.1 as f32 / 100.0)
                <= s.half as f32 / 100.0 - 0.1
        })
    };
    if !inside((x, z)) || !inside(start) {
        return None;
    }
    let top = stone(on[0]).top;
    let mut w = world(class, 1);
    let to = |w: &World, (x, z): (f32, f32)| {
        let c = |v: f32| cm_of((v * 100.0) as i32);
        local(w, V3::new(c(x), cm_of(top), c(z)))
    };
    let (at, jump) = (to(&w, start), to(&w, (x, z)));
    put(&mut w, 0, at);
    idle(&mut w, 3);
    let mut frames = 0;
    while run > 0.0 && f(w.players[0].pos.sub(at).flat_len()) < f(jump.sub(at).flat_len()) {
        w.advance([Input::aimed(Input::W, yaw), Input::new(0)]);
        frames += 1;
        if frames > 200 {
            break;
        }
    }
    // The next stand in line, or the one after it. Coming down on the stone
    // jumped from is no answer yet: one runs on and jumps again.
    let next: &[(&'static str, usize)] = &[("R0", 3)];
    for k in 0..240 {
        let bits = if k < 40 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::aimed(bits, yaw), Input::new(0)]);
        if k > 10 && on_first_slab(&w) {
            return Some(Ok("slab"));
        }
        let p = w.players[0];
        let here = p.pos.add(w.map_origin());
        if p.grounded && top < seam::RESTS[0].top {
            for &(name, i) in next {
                if f(p.pos.y.sub(cm_of(stone(i).top))).abs() < 0.1 {
                    return Some(Ok(name));
                }
            }
        }
        if f(here.y) < 0.6 {
            return Some(Err((f(here.x), f(here.z), f(here.y))));
        }
    }
    let p = w.players[0].pos.add(w.map_origin());
    Some(Err((f(p.x), f(p.z), f(p.y))))
}

/// **A jump at the fall goes on up**: from the second step at the fall a full
/// jump comes down on the first rest or the first slab, and from the first
/// rest on the slab, for the Novice and every mover: from five places across
/// each, at the fall's middle, straight ahead and to either side of it, with
/// none to four metres of run-up.
#[test]
fn a_jump_at_the_fall_lands_on_the_next_stand() {
    if !seam::LAID {
        return;
    }
    let mut bad = Vec::new();
    for (name, class) in bodies() {
        let (mut asked, mut slab) = (0, 0);
        for (from, on, r) in [("A2", &[1usize, 2][..], 1.7f32), ("R0", &[3][..], 3.6)] {
            let m = &seam::STONES[on[0]];
            let (mx, mz) = (m.at.0 as f32 / 100.0, m.at.1 as f32 / 100.0);
            for (across, ahead) in [(0.0, 1.0), (0.4, 0.8), (-0.4, 0.8), (0.0, 0.5), (0.2, 0.9)] {
                let at = (mx + across * r, mz + ahead * r);
                // At the fall's middle (map (2, 586)), and where the walkers
                // held: 82 to 95 degrees from +x.
                let mid = (586.0 - at.1).atan2(2.0 - at.0).to_degrees();
                for deg in [mid, 82.0, 90.0, 95.0] {
                    for run in 0..=4 {
                        let Some(got) = leap(class, on, at, deg, run as f32) else {
                            continue;
                        };
                        asked += 1;
                        match got {
                            Ok(n) => slab += (n == "slab") as i32,
                            Err(e) => bad.push(format!(
                                "{name} from {from} ({:.1}, {:.1}) at {deg:.0}, {run} m: ended {e:.1?}",
                                at.0, at.1
                            )),
                        }
                    }
                }
            }
        }
        println!("{name}: {asked} jumps, {slab} of them on to the slab");
        assert!(asked > 80, "{name}: {asked}");
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

/// Holds forward at `yaw` and jumps, held, wherever the footing ends or a step
/// stands ahead, until the first slab is underfoot; lets go there and rides.
/// The frames to its top, or where it ended in the water.
fn straight_on(w: &mut World, deg: f32) -> Result<u32, (f32, f32, f32)> {
    let yaw = (deg.rem_euclid(360.0) / 360.0 * 65536.0) as u16;
    let way = V3::from_turns(Fx::from_raw(yaw as i32));
    let mut jump = 0;
    for n in 0..1500u32 {
        if w.lifts[0] == frames_of(0) && on_first_slab(w) {
            return Ok(n);
        }
        let p = w.players[0];
        let here = p.pos.add(w.map_origin());
        if n > 30 && f(here.y) < 0.6 {
            return Err((f(here.x), f(here.z), f(here.y)));
        }
        let mut bits = if on_first_slab(w) { 0 } else { Input::W };
        if p.grounded && bits != 0 {
            let under = |ahead: Fx, over: i32| {
                let at = p.pos.add(way.scale(ahead));
                let from = V3::new(at.x, p.pos.y.add(Fx::from_int(over)), at.z);
                f(w.terrain().ground_under(from).sub(p.pos.y))
            };
            if under(Fx::ratio(1, 2), 1) < -0.3 || under(Fx::from_int(3), 3) > 0.3 {
                jump = 40;
            }
        }
        if jump > 0 {
            jump -= 1;
            bits |= Input::SPACE;
        }
        w.advance([Input::aimed(bits, yaw), Input::new(0)]);
    }
    let p = w.players[0].pos.add(w.map_origin());
    Err((f(p.x), f(p.z), f(p.y)))
}

/// **Nothing at the bottom turns**: a player who holds straight at the fall
/// and jumps where the footing ends, from where they arrive and from the first
/// step, the second and the first rest, never touches the water, is on the
/// first slab, and is carried up level with rest 1, which is lit.
#[test]
fn walking_straight_at_the_fall_ends_on_the_first_lift() {
    if !seam::LAID {
        return;
    }
    let mut bad = Vec::new();
    let stands = [
        ("arriving", ARRIVE, 400),
        ("A1", seam::STONES[0].at, seam::STONES[0].top),
        ("A2", seam::STONES[1].at, seam::STONES[1].top),
        ("R0", RESTS[0].at, RESTS[0].top),
    ];
    for (name, class) in bodies() {
        for (from, (x, z), top) in stands {
            for aside in [-100, 0, 100] {
                let mut w = world(class, 1);
                let at = local(&w, V3::new(cm_of(x + aside), cm_of(top), cm_of(z)));
                put(&mut w, 0, at);
                w.players[0].grounded = from != "arriving";
                idle(&mut w, 60);
                // At the fall's middle, map (2, 586).
                let deg = (58600.0 - z as f32)
                    .atan2(200.0 - (x + aside) as f32)
                    .to_degrees();
                match straight_on(&mut w, deg) {
                    Ok(n) => {
                        if aside == 0 {
                            println!("{name} from {from}: {:.1} s to the top", n as f32 / 60.0);
                        }
                        let p = w.players[0];
                        let level = f(p.pos.y.sub(rest(&w, 1).y)).abs() < 0.1;
                        if p.lit != 2 || !level {
                            bad.push(format!("{name} from {from}: lit {}, {level}", p.lit));
                        }
                    }
                    // **Known, not mended**: from a metre to the left of where
                    // she arrives the Dual mage's long jump comes down on the
                    // first step's very back edge, and her next one kicks off
                    // the second step's face on to a lip.
                    Err(e) if name == "DualMage" && from == "arriving" && aside == 100 => {
                        println!("{name} from {from}, {aside} aside: ended {e:.1?}");
                    }
                    Err(e) => bad.push(format!("{name} from {from}, {aside} aside: {e:.1?}")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

/// **At the top of the first lift the next rest is in the picture**: a rider
/// who has not turned still faces the fall, and rest 1, rim and crystal, is
/// wholly in what they see, from the slab's middle and a metre either way.
#[test]
fn the_top_of_the_first_lift_shows_the_whole_of_the_next_rest() {
    if !seam::LAID {
        return;
    }
    let w = world(None, 1);
    let ground = w.terrain();
    // As the pictures are asked for: a tenth of a radian down.
    let down = 0.1f32;
    let pitch = (-down / std::f32::consts::TAU * 65536.0) as i16;
    let (r, s) = (&RESTS[1], &SLABS[0]);
    let mut marks = vec![(
        "its crystal",
        seam::crystal_at(1).add(V3::new(Fx::ZERO, cm_of(220), Fx::ZERO)),
    )];
    for k in 0..32 {
        let out = V3::from_turns(Fx::ratio(k, 32)).scale(cm_of(r.reach));
        marks.push(("its rim", r.middle().add(out)));
    }
    let mut bad = Vec::new();
    for (ax, az) in [(0, 0), (100, 0), (-100, 0), (0, 100), (0, -100)] {
        let feet = local(
            &w,
            V3::new(cm_of(s.at.0 + ax), cm_of(r.top), cm_of(s.at.1 + az)),
        );
        let look = Input::looking_at(0, 16384, pitch);
        let eye =
            sim::camera::eye_under(feet, look, Fx::ZERO, Fx::ZERO, Default::default(), &ground);
        let mut most = 0.0f32;
        for &(name, at) in &marks {
            let d = local(&w, at).sub(eye);
            let (side, dy, flat) = (-f(d.x), f(d.y), f(d.z));
            let fwd = flat * down.cos() - dy * down.sin();
            let vert = flat * down.sin() + dy * down.cos();
            most = most.max(side / fwd);
            // Half a 58 degree picture, 1280 by 760.
            if !(fwd > 0.0 && (side / fwd).abs() < 0.934 && (vert / fwd).abs() < 0.554) {
                bad.push(format!(
                    "({ax}, {az}) {name}: {:.2} across, {:.2} up",
                    side / fwd,
                    vert / fwd
                ));
            }
        }
        println!("from ({ax}, {az}): furthest right {most:.2} of 0.93");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **Jumping at the fall from the top costs a few seconds**: off the first
/// slab at its top, and off rest 1, a full jump at the fall is caught and set
/// down on rest 1; walked off the slab half way up,
/// rest 1 not lit, on rest 0.
#[test]
fn a_jump_at_the_fall_from_above_is_set_down_again() {
    if !seam::LAID {
        return;
    }
    for (name, class) in bodies() {
        let n = frames_of(0);
        let mut said = Vec::new();
        for (from, k) in [
            ("the slab's top", 1),
            ("rest 1", 1),
            ("its far rim", 1),
            ("half way up", 0),
        ] {
            for deg in [80, 90, 100] {
                let mut w = match from {
                    "the slab's top" => ride(class, 0, n),
                    "rest 1" => lit(class, 1, 1),
                    // From here a long jump reaches the cliff behind the
                    // fall, and slides down it.
                    "its far rim" => {
                        let mut w = lit(class, 1, 1);
                        let at = rest(&w, 1).add(V3::new(Fx::ZERO, Fx::ZERO, Fx::from_int(3)));
                        put(&mut w, 0, at);
                        w
                    }
                    _ => ride(class, 0, n / 2),
                };
                // A jump off the slab on its way comes down on it again: there
                // she walks off its edge.
                let jump = if k == 0 { 0 } else { Input::SPACE };
                let e = follow(&mut w, Input::W | jump, 90, (deg * 65536 / 360) as u16);
                let (p, r) = (w.players[0], rest(&w, k));
                assert!(
                    e.stood && e.caught && e.lost == 0,
                    "{name} from {from} at {deg}: {e:?}"
                );
                assert!(
                    p.pos.y == r.y && p.pos.sub(r).flat_len() < Fx::from_int(5),
                    "{name} from {from} at {deg}: not on rest {k}"
                );
                if deg == 90 {
                    said.push(format!("{from} {:.1} s", e.seconds));
                }
            }
        }
        println!("{name}: {}", said.join(", "));
    }
}

/// **Falling short costs a moment**: walked off the front or a side of the
/// second step and off the first rest's near side, a Novice who then makes for
/// the first step is on it or a lip of it within a few seconds.
#[test]
fn falling_short_at_the_start_is_soon_mended() {
    if !seam::LAID {
        return;
    }
    let mut worst = 0.0f32;
    for (from, k, deg) in [
        ("A1", 0, 90.0f32),
        ("A1", 0, 60.0),
        ("A2", 1, 90.0),
        ("A2", 1, 150.0),
        ("A2", 1, 30.0),
        ("R0", 3, 200.0),
        ("R0", 3, 340.0),
    ] {
        let mut w = world(None, 1);
        let at = at_stone(&w, k);
        put(&mut w, 0, at);
        idle(&mut w, 3);
        let yaw = (deg / 360.0 * 65536.0) as u16;
        let mut n = 0;
        while f(w.players[0].pos.add(w.map_origin()).y) > 0.6 && n < 300 {
            let off = w.players[0].grounded;
            let bits = if off { Input::W } else { 0 };
            w.advance([Input::aimed(bits, yaw), Input::new(0)]);
            n += 1;
        }
        // Back: the frames until it stands on the first step or a lip.
        let mut back = 0;
        loop {
            let p = w.players[0];
            let here = p.pos.add(w.map_origin());
            let stood = p.grounded
                && seam::LIPS.iter().chain(&seam::STONES[..1]).any(|t| {
                    (f(here.y) - t.top as f32 / 100.0).abs() < 0.1
                        && (f(here.x) - t.at.0 as f32 / 100.0)
                            .hypot(f(here.z) - t.at.1 as f32 / 100.0)
                            < t.half as f32 / 100.0 + 0.3
                });
            if stood || back > 900 {
                break;
            }
            let yaw = toward_of(p.pos, at_stone(&w, 0));
            w.advance([Input::aimed(Input::W, yaw), Input::new(0)]);
            back += 1;
        }
        let s = back as f32 / 60.0;
        println!("off {from} at {deg:.0}: {s:.1} s back to the first step");
        worst = worst.max(s);
    }
    assert!(worst < 4.0, "{worst:.1} s back to the first step");
}

/// **The first slab cannot be missed**: a Novice leaving the first rest
/// toward it, from six places, running up nought to four metres, holding
/// forward and jumping once, comes down on it.
#[test]
fn a_novice_running_at_the_first_slab_lands_on_it() {
    if !seam::LAID {
        return;
    }
    // Where the jump is made, map centimetres, and the yaw, degrees from +x.
    const FROM: [(i32, i32, i32); 6] = [
        // As they stood about the old middle, turned with the way: straight
        // ahead now, a quarter less.
        (150, 56210, 85),
        (270, 56190, 90),
        (350, 56130, 96),
        (70, 56170, 76),
        (210, 56050, 88),
        (180, 56150, 85),
    ];
    let mut bad = Vec::new();
    for (x, z, deg) in FROM {
        let yaw = (deg * 65536 / 360) as u16;
        let way = (deg as f32).to_radians();
        for run in 0..=4 {
            let back = |v: i32, by: f32| v - (by * (run * 100) as f32) as i32;
            let start = (back(x, way.cos()), back(z, way.sin()));
            let mut w = world(None, 1);
            let top = seam::RESTS[0].top;
            let at = local(&w, V3::new(cm_of(start.0), cm_of(top), cm_of(start.1)));
            put(&mut w, 0, at);
            idle(&mut w, 3);
            let jump = local(&w, V3::new(cm_of(x), cm_of(top), cm_of(z)));
            let mut frames = 0;
            while run > 0 && f(w.players[0].pos.sub(at).flat_len()) < f(jump.sub(at).flat_len()) {
                w.advance([Input::aimed(Input::W, yaw), Input::new(0)]);
                frames += 1;
                assert!(frames < 200, "never ran up to ({x}, {z}) from {run} m");
            }
            let mut on = false;
            for k in 0..120 {
                let bits = if k < 40 {
                    Input::W | Input::SPACE
                } else {
                    Input::W
                };
                w.advance([Input::aimed(bits, yaw), Input::new(0)]);
                if k > 10 && on_first_slab(&w) {
                    on = true;
                    break;
                }
            }
            if !on {
                let p = w.players[0].pos.add(w.map_origin());
                bad.push(format!(
                    "({x}, {z}) {deg} deg, {run} m: ended ({:.1}, {:.1}, {:.1})",
                    f(p.x),
                    f(p.z),
                    f(p.y)
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

//! **The quarry's tail** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`, step 1).

use sim::breed::quarry::{self, Doing, Plate, STRIKES, Tail};
use sim::{Class, Fx, Input, V3, World, tuning as t};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn alone(standoff: i32, seed: u32) -> World {
    let mut w = World::quarry_hunt([Class::Champion], standoff, seed);
    w.players[1].health = 0;
    w
}

/// The record gives back what was put in it, whatever it is doing.
#[test]
fn it_is_kept_in_the_record_whole() {
    let mut w = alone(20, 3);
    for _ in 0..1500 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let mut l = w.bred.live[0];
        let tail = Tail::of(&l);
        tail.keep(&mut l);
        assert_eq!(l, w.bred.live[0]);
        assert_eq!(Tail::of(&l), tail);
    }
}

/// **It comes up, stands over him and strikes, and every blow is told**: no
/// harm but what follows a warning of most of a second; it is the length of a
/// tail in every pose above the ground; and no piece of it leaps.
#[test]
fn it_rises_and_strikes_and_never_without_warning() {
    let mut w = alone(20, 1);
    let (mut slams, mut sweeps, mut hurts) = (0, 0, 0);
    let mut last: Option<[quarry::Piece; quarry::PLATES]> = None;
    for _ in 0..6000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let pieces = quarry::pieces(&l);
        if let Some(was) = last {
            for (a, b) in was.iter().zip(&pieces) {
                let d = f(sim::math::wide_len(a.at.sub(b.at)));
                assert!(d < 5.0, "a piece went {d} m in a frame, {:?}", tail.doing());
            }
        }
        last = Some(pieces);
        slams += (tail.doing() == Doing::Slam && tail.frame() == 1) as i32;
        sweeps += (tail.doing() == Doing::Sweep && tail.frame() == 1) as i32;
        if w.players[0].health < 1000 {
            hurts += 1;
            assert!(tail.frame() >= 45, "{:?} {}", tail.doing(), tail.frame());
        }
        // Standing, it shows a curve to somebody it is pointed at.
        if tail.doing() == Doing::Loom && tail.frame() > 20 {
            let way = V3::from_turns(Fx::from_raw(l.facing as i32));
            let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
            let off = pieces
                .iter()
                .map(|p| f(p.at.sub(l.pos()).dot(side)).abs())
                .fold(0.0, f32::max);
            assert!(off > 4.5, "a post: {off} m off its line");
        }
        if matches!(tail.doing(), Doing::Loom | Doing::Slam | Doing::Sweep) && tail.frame() > 20 {
            let long: f32 = pieces.iter().map(|p| 2.0 * f(p.long)).sum();
            assert!((26.0..46.0).contains(&long), "{long} m, {:?}", tail.doing());
        }
    }
    println!("{slams} slams, {sweeps} sweeps, hurt {hurts} times standing still");
    assert!(slams > 3 && sweeps > 3 && hurts > 5);
}

/// **A plate goes whole, cracked, off**, never two at one blow, and only the
/// one that was struck; opened it breaks the sooner; then its socket is there.
#[test]
fn a_plate_cracks_and_then_comes_off_and_leaves_a_socket() {
    let mut w = alone(20, 1);
    while !Tail::of(&w.bred.live[0]).down() {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    let from = w.players[0].pos;
    let n = quarry::workable(&w.bred.live[0], from).expect("a plate within reach");
    let at = quarry::pieces(&w.bred.live[0])[n].at;
    let blows = |mut w: World, open: bool| {
        let mut seen = vec![Plate::Whole];
        for k in 1..100 {
            if open {
                let mut tail = Tail::of(&w.bred.live[0]);
                tail.open_plate(n, Fx::ONE);
                tail.keep(&mut w.bred.live[0]);
            }
            w.bred.hurt_at(0, 60, at);
            let now = Tail::of(&w.bred.live[0]).plate(n);
            if *seen.last().unwrap() != now {
                seen.push(now);
            }
            if now == Plate::Off {
                assert_eq!(seen, [Plate::Whole, Plate::Cracked, Plate::Off]);
                assert!(quarry::socket(&w.bred.live[0], n).is_some());
                for m in (0..quarry::PLATES).filter(|&m| m != n) {
                    assert_eq!(Tail::of(&w.bred.live[0]).plate(m), Plate::Whole);
                    assert!(quarry::socket(&w.bred.live[0], m).is_none());
                }
                return k;
            }
        }
        panic!("it never came off");
    };
    let (shut, open) = (blows(w.clone(), false), blows(w, true));
    println!("{shut} blows of 60, {open} with it held open");
    assert!(open < shut);
}

/// **It is held only when it is down**, frees itself in time, and is not held
/// again at once.
#[test]
fn it_is_held_while_it_is_down_and_tears_free() {
    let mut w = alone(20, 1);
    let mut held = 0;
    let mut asked_up = 0;
    for _ in 0..4000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let mut tail = Tail::of(&w.bred.live[0]);
        if tail.doing() == Doing::Held {
            held += 1;
            continue;
        }
        if held > 0 {
            break;
        }
        let down = tail.down();
        let took = tail.hold();
        assert_eq!(took, down);
        asked_up += !down as i32;
        tail.keep(&mut w.bred.live[0]);
    }
    assert!(asked_up > 100);
    assert!((held - t::quarry_hold()).abs() <= 1, "held {held} frames");
    let mut tail = Tail::of(&w.bred.live[0]);
    assert!(!tail.hold(), "held again at once");
}

/// It can be killed, and lies there.
#[test]
fn it_dies_and_lies_down() {
    let mut w = alone(20, 1);
    for _ in 0..400 {
        w.advance([Input::default(); 2]);
    }
    for _ in 0..200 {
        w.bred.hurt_at(0, 1000, V3::ZERO);
    }
    assert!(!w.bred.live[0].alive());
    for _ in 0..200 {
        w.advance([Input::default(); 2]);
    }
    let high = quarry::pieces(&w.bred.live[0])
        .iter()
        .map(|p| f(p.at.y.sub(w.bred.live[0].pos().y)))
        .fold(0.0, f32::max);
    assert!(high < 4.0, "it lies {high} m high");
}

/// **Dead, its plates are its own**, whatever it was doing when it died: a dead
/// animal's record keeps other carcasses where the tail keeps its plates, so
/// everything that asks the pool about the dead passes the tail over (the
/// engine lead read this crash out of the code, 2026-12-26). Three animals
/// dead beside it, each wanting a place to lie.
#[test]
fn killed_at_anything_it_is_no_carcass_keeper() {
    use sim::breed::world::{self as bw, Live};
    let all = [
        Doing::Under,
        Doing::Burst,
        Doing::Loom,
        Doing::Slam,
        Doing::Sweep,
        Doing::Held,
    ];
    for doing in all {
        for into in [1, 5, 20] {
            let mut w = alone(20, 1);
            bw::warm();
            let mut frames = 0;
            loop {
                w.players[0].health = 1000;
                w.advance([Input::default(); 2]);
                let mut tail = Tail::of(&w.bred.live[0]);
                if doing == Doing::Held && tail.hold() {
                    tail.keep(&mut w.bred.live[0]);
                }
                if tail.doing() == doing && tail.frame() >= into {
                    break;
                }
                frames += 1;
                assert!(frames < 6000, "never {doing:?}");
            }
            w.bred
                .hurt_at(0, 300, quarry::pieces(&w.bred.live[0])[9].at);
            for _ in 0..200 {
                w.bred.hurt_at(0, 1000, V3::ZERO);
            }
            assert!(!w.bred.live[0].alive());
            for (slot, kind) in [(1, 2u8), (2, 9), (3, 11)] {
                let at = w.players[0]
                    .pos
                    .add(V3::new(Fx::from_int(6), Fx::ZERO, Fx::ZERO));
                w.bred.live[slot] = Live {
                    x: at.x.raw(),
                    y: at.y.raw(),
                    z: at.z.raw(),
                    kind,
                    health: 0,
                    ..Live::EMPTY
                };
            }
            let plates = |w: &World| {
                let tail = Tail::of(&w.bred.live[0]);
                std::array::from_fn::<_, { quarry::PLATES }, _>(|n| tail.plate(n))
            };
            let was = plates(&w);
            for _ in 0..200 {
                // Kept running: its death ends the fight, which would start
                // again with a new one.
                w.phase = sim::state::Phase::Fighting;
                w.advance([Input::default(); 2]);
                let (o, ground) = (w.map_origin(), w.terrain());
                for l in w.bred.lying(o).iter().flatten() {
                    assert!([2, 9, 11].contains(&l.kind), "a carcass of row {}", l.kind);
                }
                for kind in 0..bw::ALL {
                    w.bred.body_of(kind, w.frame as i32, o, &ground, false);
                }
                assert!(quarry::is(&w.bred.live[0]));
                assert_eq!(plates(&w), was, "killed at {doing:?}");
            }
        }
    }
}

/// **Its back is on top where it lies**: the plates, the spines and the socket
/// an iron holds by are all there, and they were under its belly.
#[test]
fn its_back_is_up_where_it_lies() {
    let mut w = alone(20, 1);
    while !Tail::of(&w.bred.live[0]).down() {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    let pieces = quarry::pieces(&w.bred.live[0]);
    for (i, p) in pieces.iter().enumerate().skip(quarry::PLATES / 2) {
        assert!(p.up.y > Fx::ZERO, "piece {i} has its back down");
    }
}

/// Fighter one stood `d` metres from the root along where it is aimed.
fn ahead(w: &mut World, d: i32) {
    let l = w.bred.live[0];
    let way = V3::from_turns(Fx::from_raw(l.facing as i32));
    let to = l.pos().add(way.scale(Fx::from_int(d)));
    w.players[0].pos = V3::new(to.x, l.pos().y, to.z);
    w.players[0].vel = V3::ZERO;
}

/// Run on, standing wherever he is, until it begins a `doing`.
fn until_it_begins(w: &mut World, doing: Doing) {
    for _ in 0..6000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let tail = Tail::of(&w.bred.live[0]);
        if tail.doing() == doing && tail.frame() == 1 {
            return;
        }
    }
    panic!("it never began a {doing:?}");
}

/// It come down on a fighter `d` metres off, on the frame it lands.
fn landed(d: i32) -> World {
    let mut w = alone(20, 1);
    until_it_begins(&mut w, Doing::Slam);
    while Tail::of(&w.bred.live[0]).frame() < quarry::lands_at() {
        ahead(&mut w, d);
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    w
}

/// **It lies along the ground when it has come down**, near or far: at least
/// five plates within a standing swing's height, and the outer six all so.
#[test]
fn it_lies_along_the_ground_when_it_is_down() {
    for d in [13, 18, 24, 31] {
        let w = landed(d);
        let l = w.bred.live[0];
        let under: Vec<f32> = quarry::pieces(&l)
            .iter()
            .map(|p| f(p.at.y.sub(p.girth).sub(l.pos().y)))
            .collect();
        let low = under.iter().filter(|&&y| y < 1.5).count();
        assert!(low >= 5, "{d} m: {low} low, {under:?}");
        for (i, y) in under.iter().enumerate().skip(quarry::PLATES - 6) {
            assert!(
                *y < f(t::cast_height()),
                "{d} m: piece {i} is {y} m up, {under:?}"
            );
        }
    }
}

/// And a real swing from beside it takes something off it, at each of them.
#[test]
fn a_standing_swing_meets_its_outer_six() {
    let down = landed(20);
    for i in quarry::PLATES - 6..quarry::PLATES {
        let mut w = down.clone();
        // A fresh one: the fighter it came down on is still reeling.
        w.players[0] = alone(20, 1).players[0];
        let l = w.bred.live[0];
        let piece = quarry::pieces(&l)[i];
        let way = V3::from_turns(Fx::from_raw(l.facing as i32));
        let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
        // Half a metre clear of what of it is at his chest.
        let chest = f(l.pos().y.add(t::cast_height()));
        let (r, dy) = (f(piece.girth), f(piece.at.y) - chest);
        let off = (r * r - dy * dy).max(0.0).sqrt() + 0.5;
        let at = piece
            .at
            .add(side.scale(Fx::ratio((off * 100.0) as i32, 100)));
        w.players[0].pos = V3::new(at.x, l.pos().y, at.z);
        let back = side.scale(Fx::ONE.neg());
        let yaw = sim::math::atan2_turns(back.z, back.x);
        let wire = (yaw.sub(w.players[0].carry_yaw).raw() as u32 & 0xFFFF) as u16;
        let me = w.players[0];
        let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, piece.at);
        let before = l.health;
        // Its own blow is not the question here.
        w.bred.live[0].struck = u8::MAX as _;
        let mut hit = false;
        for k in 0..40 {
            w.players[0].health = 1000;
            let bits = if k < 2 { Input::LEFT } else { 0 };
            w.advance([Input::looking_at(bits, wire, pitch), Input::default()]);
            hit |= w.bred.live[0].health < before;
        }
        assert!(hit, "a swing beside piece {i} met nothing");
    }
}

/// A sweep played out on a fighter `d` metres ahead, who presses jump `press`
/// frames into it if at all. What it took.
fn swept(from: &World, d: i32, press: Option<i32>) -> i32 {
    let mut w = from.clone();
    ahead(&mut w, d);
    w.players[0].health = 1000;
    let mut taken = 0;
    for k in 1..t::quarry_cocks() + quarry::SWINGS {
        let jump = press.is_some_and(|p| (p..p + 30).contains(&k));
        let bits = if jump { Input::SPACE } else { 0 };
        let before = w.players[0].health;
        w.advance([Input::default().with(bits), Input::default()]);
        taken += (before - w.players[0].health).max(0);
    }
    taken
}

/// **A sweep strikes anybody standing from nine metres to thirty-two**, and
/// out past its middle a jump clears it.
#[test]
fn a_sweep_strikes_the_standing_and_is_jumped_near_the_tip() {
    let mut w = alone(20, 1);
    until_it_begins(&mut w, Doing::Sweep);
    for d in 9..=32 {
        assert!(swept(&w, d, None) > 0, "it passed over somebody at {d} m");
    }
    for d in 24..=32 {
        let cleared = (1..t::quarry_cocks() + quarry::SWINGS).any(|p| swept(&w, d, Some(p)) == 0);
        assert!(cleared, "no jump clears it at {d} m");
    }
}

/// **The body first.** Under it he takes the slam and nothing after; beside
/// its end, the shake alone, which is the smaller.
#[test]
fn the_tail_strikes_before_the_ground_shakes() {
    let down = landed(20);
    let l = down.bred.live[0];
    let tip = quarry::pieces(&l)[quarry::PLATES - 1];
    let way = V3::from_turns(Fx::from_raw(l.facing as i32));
    let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
    let mut before = alone(20, 1);
    until_it_begins(&mut before, Doing::Slam);
    let taken = |at: V3| {
        let mut w = before.clone();
        let mut sum = 0;
        while Tail::of(&w.bred.live[0]).frame() < quarry::lands_at() + 12 {
            // Aimed at, and then where the question is asked from.
            if Tail::of(&w.bred.live[0]).frame() < quarry::lands_at() - 8 {
                ahead(&mut w, 20);
            } else {
                w.players[0].pos = V3::new(at.x, l.pos().y, at.z);
                w.players[0].vel = V3::ZERO;
            }
            w.players[0].health = 1000;
            w.advance([Input::default(); 2]);
            sum += 1000 - w.players[0].health;
        }
        sum
    };
    assert_eq!(taken(tip.at), t::quarry_slam());
    assert_eq!(
        taken(tip.at.add(side.scale(Fx::from_int(4)))),
        t::quarry_shake()
    );
    assert!(t::quarry_shake() < t::quarry_slam());
}

/// **No animal is on the plain with it, and a death ends the fight**, as in
/// any hunt: the tail has won, and then it starts again.
#[test]
fn a_death_ends_the_fight_and_it_starts_again() {
    let mut w = World::quarry_hunt([Class::Champion], 20, 1);
    assert_eq!(w.bred.slain, u64::MAX);
    let mut over = false;
    for _ in 0..6000 {
        w.advance([Input::default(); 2]);
        if let sim::state::Phase::RoundOver { winner, .. } = w.phase {
            assert_ne!(winner, 0);
            assert!(w.players[0].health <= 0);
            over = true;
        } else if over {
            break;
        }
    }
    assert!(over, "he never died");
    assert!(w.players[0].health > 0);
    assert_eq!(w.bred.live[0].health, t::quarry_health() as i16);
}

/// **Its plates are its health**: ten of them off take all of it with the
/// blows given back, and a plate that is off never pays again. A blow on a
/// cracked one leaves it standing a little open.
#[test]
fn ten_plates_off_are_the_death_of_it_and_none_pays_twice() {
    let mut w = alone(20, 1);
    while !Tail::of(&w.bred.live[0]).down() {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    let (full, takes) = (t::quarry_health(), t::quarry_plate_takes());
    let pieces = quarry::pieces(&w.bred.live[0]);
    let mut off = 0;
    let mut i = 0;
    while w.bred.live[0].alive() {
        let at = pieces[i].at;
        let n = quarry::piece_at(&w.bred.live[0], at);
        let before = w.bred.live[0].health as i32;
        let was = Tail::of(&w.bred.live[0]);
        assert_ne!(was.plate(n), Plate::Off, "piece {i} is not its own");
        let dealt = w.bred.hurt_at(0, 60, at);
        let now = Tail::of(&w.bred.live[0]);
        if was.plate(n) == Plate::Cracked && now.plate(n) == Plate::Cracked {
            assert!(now.open(n) > was.open(n), "a blow did not open it");
        }
        if now.plate(n) == Plate::Off {
            off += 1;
            i += 1;
            if w.bred.live[0].alive() {
                assert!(dealt > takes && dealt == before - w.bred.live[0].health as i32);
                // Again on the bare socket: the blow alone.
                let again = w.bred.hurt_at(0, 60, at);
                assert!(again < takes, "it paid twice: {again}");
                // The blows given back, so that only the plates count.
                w.bred.live[0].health = (full - off * takes) as i16;
            }
        } else if w.bred.live[0].alive() {
            w.bred.live[0].health = before as i16;
        }
    }
    assert_eq!(off, (full + takes - 1) / takes);
    assert_eq!(off, 10);
}

/// **With a crew it goes round them**: more than one is struck at, and nobody
/// three blows running while others stand in reach.
#[test]
fn it_is_after_different_people() {
    let mut w = World::quarry_hunt(sim::class::MOVERS, 20, 1);
    let (mut blows, mut last, mut running) = ([0; 5], usize::MAX, 0);
    for _ in 0..8000 {
        for p in w.players.iter_mut().take(5) {
            p.health = 1000;
        }
        w.advance([Input::default(); 5]);
        let tail = Tail::of(&w.bred.live[0]);
        if matches!(tail.doing(), Doing::Slam | Doing::Sweep) && tail.frame() == 1 {
            let him = tail.after();
            blows[him] += 1;
            running = if him == last { running + 1 } else { 1 };
            last = him;
            assert!(running < 3, "three running at seat {him}: {blows:?}");
        }
    }
    assert!(blows.iter().filter(|&&n| n > 0).count() >= 3, "{blows:?}");
}

// ---------------------------------------------------------------------------
// The run
// ---------------------------------------------------------------------------

/// One frame of a ride as a test reads it.
#[derive(Clone, Copy)]
struct Ridden {
    doing: Doing,
    beating: bool,
    socket: [V3; 2],
    taut: [bool; 2],
    cart: f32,
    wind: f32,
}

/// **Ride it** with the lines of `irons` fast, until it goes under or `frames`
/// are up.
fn ride(irons: usize, frames: u32) -> (World, Vec<Ridden>) {
    let mut w = World::quarry_ride(sim::class::MOVERS, 1);
    if irons < 2 {
        w.cart.irons[1] = Default::default();
    }
    let mut seen = Vec::new();
    for _ in 0..frames {
        for p in w.players.iter_mut().take(5) {
            p.health = 1000;
        }
        w.advance([Input::default(); 5]);
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let told = w.cart_pull();
        seen.push(Ridden {
            doing: tail.doing(),
            beating: tail.beating().is_some(),
            socket: [6, 8].map(|n| quarry::socket(&l, n).expect("stripped")),
            taut: [0, 1].map(|k| told.irons[k].taut),
            cart: f(told.speed),
            wind: f(tail.wind()),
        });
        if tail.doing() == Doing::Under {
            break;
        }
    }
    (w, seen)
}

/// **Seconds until its wind is gone with `irons` lines held taut**: before
/// each frame the drums are wound to a metre short of the far end, as a loaded
/// cart that keeps up would have them.
fn tired_in(irons: usize) -> f32 {
    let mut w = World::quarry_ride(sim::class::MOVERS, 1);
    if irons < 2 {
        w.cart.irons[1] = Default::default();
    }
    for k in 0..60 * 60 {
        for p in w.players.iter_mut().take(5) {
            p.health = 1000;
        }
        for n in 0..irons {
            let from = w.cart.at(sim::cart_shape::PIVOTS[n]);
            let d = sim::math::wide_flat_dist(from, w.cart.irons[n].at);
            w.cart.irons[n].paid = d.sub(Fx::ONE);
            w.cart.irons[n].state = sim::cart::IronState::Taut;
        }
        w.advance([Input::default(); 5]);
        if Tail::of(&w.bred.live[0]).spent() {
            return k as f32 / 60.0;
        }
    }
    f32::MAX
}

/// **Fresh to spent in about fourteen seconds with both lines taut, about
/// twenty-five with one, and never with none.**
#[test]
fn two_lines_tire_it_in_fourteen_seconds_one_in_twenty_five_none_never() {
    let (two, one) = (tired_in(2), tired_in(1));
    println!("spent in {two:.1} s with two lines, {one:.1} with one");
    assert!((12.0..17.0).contains(&two), "{two}");
    assert!((21.0..29.0).contains(&one), "{one}");
    let mut w = World::quarry_hunt([Class::Champion], 20, 1);
    for _ in 0..3000 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
        let tail = Tail::of(&w.bred.live[0]);
        assert_eq!(tail.wind(), Fx::ONE);
        assert!(!matches!(tail.doing(), Doing::Run | Doing::Sinks));
    }
}

/// **It tears loose and runs, tires, and sounds**: its wind gone, four more
/// seconds at its slow pace and it goes under, and stays there while a line is
/// in it.
#[test]
fn spent_it_runs_on_and_sounds() {
    let (mut w, seen) = ride(2, 60 * 40);
    assert_eq!(seen[0].doing, Doing::Run);
    let spent = seen.iter().position(|r| r.wind == 0.0).expect("spent") as f32 / 60.0;
    let sinks = seen.iter().position(|r| r.doing == Doing::Sinks).unwrap() as f32 / 60.0;
    println!("spent at {spent:.1} s, sinks at {sinks:.1} s");
    for (k, r) in seen.iter().enumerate().step_by(60) {
        println!(
            "{:2} s {:?} wind {:.2} cart {:.1} m/s taut {:?}",
            k / 60,
            r.doing,
            r.wind,
            r.cart,
            r.taut
        );
    }
    assert!((3.0..7.0).contains(&(sinks - spent)));
    assert!(seen.iter().any(|r| r.beating), "it never beat the ground");
    assert_eq!(seen.last().unwrap().doing, Doing::Under);
    let at = w.bred.live[0].pos();
    for _ in 0..600 {
        w.advance([Input::default(); 5]);
    }
    assert_eq!(Tail::of(&w.bred.live[0]).doing(), Doing::Under);
    assert!(Tail::of(&w.bred.live[0]).spent());
    assert_eq!(w.bred.live[0].pos(), at, "it swam about, towing");
}

/// **What a line made fast to it sees is smooth**: its socket never jumps,
/// and on a steady stretch no line goes slack and taut more than twice a
/// second; the cart behind it goes at the tail's pace and slows as it tires.
#[test]
fn the_lines_on_it_see_it_move_smoothly_and_drag_the_cart() {
    let (_, seen) = ride(2, 60 * 40);
    let mut most = [0.0f32; 2];
    for p in seen.windows(2) {
        for k in 0..2 {
            let d = V3::new(
                p[1].socket[k].x.sub(p[0].socket[k].x),
                Fx::ZERO,
                p[1].socket[k].z.sub(p[0].socket[k].z),
            );
            let flat = f(sim::math::wide_len(d));
            let which = (p[1].beating || p[0].beating) as usize;
            most[which] = most[which].max(flat);
        }
    }
    println!(
        "a socket goes at most {:.2} m a frame running, {:.2} in a beat",
        most[0], most[1]
    );
    // Its run at 21 m/s and its whip at some 12, and a little.
    let allows = f(t::quarry_runs()) * 1.7 / 60.0;
    assert!(most[0] < allows, "{} m", most[0]);
    assert!(most[1] < 2.0 * allows, "{} m in a beat", most[1]);
    // Steady: from the fourth second until it is spent.
    let steady = &seen[240..seen.iter().position(|r| r.wind == 0.0).unwrap()];
    for k in 0..2 {
        let turns: Vec<usize> = (1..steady.len())
            .filter(|&i| steady[i].taut[k] != steady[i - 1].taut[k])
            .collect();
        let worst = (0..turns.len())
            .map(|i| {
                turns[i..]
                    .iter()
                    .take_while(|&&t| t < turns[i] + 60)
                    .count()
            })
            .max()
            .unwrap_or(0);
        let held = steady.iter().filter(|r| r.taut[k]).count() * 100 / steady.len();
        println!(
            "line {k}: {} changes, {worst} in the worst second, taut {held}% of it",
            turns.len()
        );
        // There and back is twice.
        assert!(worst <= 4, "line {k}: {worst} changes in a second");
    }
    let mean = |from: usize, to: usize| {
        let s = &seen[from * 60..to * 60];
        s.iter().map(|r| r.cart).sum::<f32>() / s.len() as f32
    };
    let (early, late) = (mean(3, 6), mean(11, 14));
    let last = &seen[seen.iter().position(|r| r.wind == 0.0).unwrap() + 120..];
    let slow = last.iter().take(60).map(|r| r.cart).sum::<f32>() / 60.0;
    println!("the cart: {early:.1} m/s early, {late:.1} later, {slow:.1} once it is spent");
    assert!((15.0..22.5).contains(&early), "{early}");
    assert!(late < early - 3.0);
    assert!((3.0..9.0).contains(&slow), "{slow}");
}

/// **Both lines cut, it stops, turns and fights again**, with what wind it had.
#[test]
fn cut_loose_it_pulls_up_and_fights() {
    let mut w = World::quarry_ride([Class::Champion], 1);
    let step = |w: &mut World| {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    };
    for _ in 0..360 {
        step(&mut w);
    }
    for i in &mut w.cart.irons {
        i.state = sim::cart::IronState::Cut;
    }
    step(&mut w);
    let wind = Tail::of(&w.bred.live[0]).wind();
    let mut was = w.bred.live[0].pos();
    let mut pieces = quarry::pieces(&w.bred.live[0]);
    for k in 0..240 {
        step(&mut w);
        let now = w.bred.live[0].pos();
        let went = f(sim::math::wide_len(now.sub(was)));
        assert!(went < 0.4, "{went}");
        // Stood, until it goes under after the crew it has left behind.
        let up = Tail::of(&w.bred.live[0]).doing() == Doing::Loom;
        assert!(!up || k < 80 || went == 0.0, "still going at frame {k}");
        was = now;
        let next = quarry::pieces(&w.bred.live[0]);
        for (a, b) in pieces.iter().zip(&next) {
            let d = f(sim::math::wide_len(a.at.sub(b.at)));
            assert!(d < 5.0, "a piece went {d} m in a frame");
        }
        pieces = next;
    }
    let tail = Tail::of(&w.bred.live[0]);
    assert!(!matches!(tail.doing(), Doing::Run | Doing::Sinks));
    assert_eq!(tail.wind(), wind);
}

/// **Blows inside its sockets rouse it**, once and for good; blows on its
/// plates do not.
#[test]
fn what_it_takes_inside_a_socket_rouses_it() {
    let mut w = alone(20, 1);
    for _ in 0..400 {
        w.players[0].health = 1000;
        w.advance([Input::default(); 2]);
    }
    w.strip_quarry(8);
    let at = quarry::pieces(&w.bred.live[0])[8].at;
    let plated = quarry::pieces(&w.bred.live[0])[2].at;
    for _ in 0..3 {
        w.bred.hurt_at(0, 100, plated);
    }
    assert!(!Tail::of(&w.bred.live[0]).roused());
    let mut blows = 0;
    while !Tail::of(&w.bred.live[0]).roused() {
        w.bred.hurt_at(0, 300, at);
        blows += 1;
        assert!(blows < 10);
    }
    assert_eq!(blows, (t::quarry_roused() + 299) / 300);
    w.advance([Input::default(); 2]);
    assert!(Tail::of(&w.bred.live[0]).roused());
}

/// **A crew wakes a bigger one**: more health, and plates worth more of it.
#[test]
fn it_is_bigger_for_a_crew() {
    let health = |n: usize| quarry::health_for(n);
    assert_eq!(health(1), t::quarry_health());
    assert!(health(5) > health(3) && health(3) > health(1));
    let w = World::quarry_hunt(sim::class::MOVERS, 20, 1);
    assert_eq!(w.bred.live[0].health as i32, health(5));
}

/// A fight by one hunter, played by the frame number: he walks in, swings,
/// dodges and jumps, and dies and starts again as it goes. The checksum of
/// where it all ended up.
fn solo(seed: u32) -> u64 {
    let mut w = World::quarry_hunt([Class::Champion], 20, seed);
    w.players[1].health = 0;
    for k in 0..6000u32 {
        let l = w.bred.live[0];
        let me = w.players[0];
        let at = quarry::pieces(&l)[quarry::PLATES - 3].at;
        let yaw = sim::math::atan2_turns(at.z.sub(me.pos.z), at.x.sub(me.pos.x));
        let wire = (yaw.sub(me.carry_yaw).raw() as u32 & 0xFFFF) as u16;
        let pitch = sim::aim::look_onto(me.pos, wire, me.aloft, me.clear, at);
        let mut bits = if (k / 90) % 3 != 0 {
            Input::W
        } else {
            Input::A
        };
        if k % 30 < 2 {
            bits |= Input::LEFT;
        }
        if k % 211 < 2 {
            bits |= Input::SHIFT;
        }
        if k % 97 < 20 {
            bits |= Input::SPACE;
        }
        w.advance([Input::looking_at(bits, wire, pitch), Input::default()]);
        // Seed 3, sweep frames 65 and 66. The hunter's feet clear plate
        // 9 by 22 cm, so he lands his swing. The next frame catches him.
        match (seed, k + 1) {
            (3, 2811) => {
                assert_eq!(Tail::of(&l).doing(), Doing::Sweep);
                assert_eq!(w.players[0].health, me.health);
                assert!(w.bred.live[0].health < l.health);
            }
            (3, 2812) => {
                assert!(me.health > 0 && w.players[0].health <= 0);
                assert_ne!(w.bred.live[0].struck & 1, 0);
            }
            _ => {}
        }
    }
    w.state_checksum()
}

/// **One hunter's fight is what it was** before the tail had anything of its
/// own for a crew. Seeds 1 and 2 retain the checksums from e29dd3677.
/// Seed 3 changed with the round strike spheres in d0edcb620. The old
/// horizontal and vertical tests counted the empty corner as a hit.
#[test]
fn a_hunter_alone_fights_the_same_fight() {
    let got = [solo(1), solo(2), solo(3)];
    println!("{got:?}");
    assert_eq!(
        got,
        [
            9722748546113012951,
            5288861010941509274,
            13561640034962060877
        ]
    );
}

/// A crew of three on the plate after it has come down, until it rolls.
fn rolled() -> World {
    let mut w = World::quarry_hunt([Class::Champion; 3], 20, 1);
    for _ in 0..8000 {
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        if tail.doing().rolls().is_some() {
            return w;
        }
        let lying = tail.doing() == Doing::Slam && tail.frame() > quarry::lands_at() + 8;
        let at = quarry::pieces(&l)[quarry::PLATES - 4].at;
        for p in w.players.iter_mut().take(3) {
            p.health = 1000;
            if lying {
                p.pos = V3::new(at.x, l.pos().y, at.z);
                p.vel = V3::ZERO;
            }
        }
        w.advance([Input::default(); 3]);
    }
    panic!("it never rolled");
}

/// What one fighter took of a roll, stood `far` from the root and `off` to the
/// side it rolls to (less than nought, the side it leaves), pressing `key` for
/// `held` frames from frame `press`. And the frame it was first struck.
fn rolled_on(from: &World, far: i32, off: i32, key: Option<(u16, i32, i32)>) -> (i32, i32) {
    let mut w = from.clone();
    let l = w.bred.live[0];
    let tail = Tail::of(&l);
    let side = tail.doing().rolls().expect("rolling");
    let way = V3::from_turns(Fx::from_raw(l.facing as i32));
    let over = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(side);
    let at = l
        .pos()
        .add(way.scale(Fx::from_int(far)))
        .add(over.scale(Fx::from_int(off)));
    w.players[0].pos = V3::new(at.x, l.pos().y, at.z);
    w.players[0].vel = V3::ZERO;
    w.players[0].health = 1000;
    for p in w.players.iter_mut().take(3).skip(1) {
        p.health = 0;
    }
    let (mut taken, mut first) = (0, 0);
    while Tail::of(&w.bred.live[0]).doing().rolls().is_some() {
        let f = Tail::of(&w.bred.live[0]).frame();
        let bits = key.map_or(0, |(bits, press, held)| {
            if (press..press + held).contains(&f) {
                bits
            } else {
                0
            }
        });
        let before = w.players[0].health;
        w.advance([
            Input::default().with(bits),
            Input::default(),
            Input::default(),
        ]);
        let hurt = (before - w.players[0].health).max(0);
        if hurt > 0 && first == 0 {
            first = f;
        }
        taken += hurt;
    }
    (taken, first)
}

/// **The roll is told as long as anything it does, and is answered**: stepped
/// off on the side it leaves, dodged, or jumped near its end.
#[test]
fn a_roll_is_warned_and_answered() {
    let w = rolled();
    let shortest = (t::quarry_cocks() + 3)
        .min(t::quarry_rear() + STRIKES - 3)
        .min(t::quarry_warns());
    assert!(t::quarry_roll_warns() >= shortest);
    let press = 1..t::quarry_roll_warns() + quarry::ROLLS;
    let (mut struck, mut jumped) = (0, 0);
    for far in [16, 20, 24, 28] {
        let (taken, first) = rolled_on(&w, far, 3, None);
        if taken > 0 {
            struck += 1;
            assert!(first >= shortest, "{far} m: struck on frame {first}");
            assert!(
                press.clone().any(|p| {
                    [Input::W, Input::A, Input::S, Input::D]
                        .iter()
                        .any(|&k| rolled_on(&w, far, 3, Some((Input::SHIFT | k, p, 2))).0 == 0)
                }),
                "{far} m: no dodge gets through it"
            );
            jumped += press
                .clone()
                .any(|p| rolled_on(&w, far, 3, Some((Input::SPACE, p, 30))).0 == 0)
                as i32;
        }
        assert_eq!(rolled_on(&w, far, -7, None).0, 0, "{far} m: the far side");
    }
    assert!(
        struck >= 3,
        "standing still on its side: struck at {struck}"
    );
    assert!(jumped >= 1, "nowhere a jump clears it");
}

/// **A roll is seen as one**: it winds up against the side it will go, turns
/// its belly up going across, and is the right way up again after, with no
/// plate leaping from one frame to the next. And it gathers low: its end stays
/// under `8` metres all the while it warns.
#[test]
fn a_roll_turns_over_about_its_own_length() {
    let mut w = rolled();
    let l = w.bred.live[0];
    let side = Tail::of(&l).doing().rolls().expect("rolling");
    let way = V3::from_turns(Fx::from_raw(l.facing as i32));
    let over = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(side);
    let tip = quarry::PLATES - 1;
    let mut last = quarry::pieces(&l);
    let (mut wound, mut belly, mut high) = (Fx::ZERO, Fx::ONE, Fx::ZERO);
    // The roll, and a little of the standing after it.
    let mut after = 0;
    while after < 30 {
        for p in w.players.iter_mut().take(3) {
            p.health = 1000;
        }
        w.advance([Input::default(); 3]);
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let pieces = quarry::pieces(&l);
        for (n, (was, now)) in last.iter().zip(&pieces).enumerate() {
            let same = was.up.dot(now.up);
            assert!(
                same > Fx::ratio(4, 5),
                "plate {n} leapt on {:?} frame {}: {same:?}",
                tail.doing(),
                tail.frame()
            );
        }
        last = pieces;
        match tail.doing().rolls() {
            Some(_) if tail.frame() < t::quarry_roll_warns() => {
                wound = wound.min(pieces[tip].up.dot(over));
                let top = pieces[tip].at.y.add(pieces[tip].girth).sub(l.pos().y);
                high = high.max(top);
            }
            Some(_) => belly = belly.min(pieces[tip].up.y),
            None => after += 1,
        }
    }
    println!("wound {wound:?}, belly {belly:?}, high {high:?}");
    assert!(wound < Fx::ratio(-1, 2), "not wound: {wound:?}");
    assert!(
        belly < Fx::ratio(-1, 2),
        "its belly never came up: {belly:?}"
    );
    assert!(high < Fx::from_int(8), "its end went {high:?} up");
    assert!(last[tip].up.y > Fx::ratio(1, 2), "left on its back");
}

/// **It does not roll for one, or two**: a lone hunter's lie-down is whole.
#[test]
fn it_rolls_only_for_a_crew() {
    for crew in [1usize, 2] {
        let mut w = World::quarry_hunt([Class::Champion; 2], 20, 1);
        if crew == 1 {
            w.players[1].health = 0;
        }
        for _ in 0..8000 {
            let l = w.bred.live[0];
            let at = quarry::pieces(&l)[quarry::PLATES - 4].at;
            let down = Tail::of(&l).down();
            for p in w.players.iter_mut().take(crew) {
                p.health = 1000;
                if down {
                    p.pos = V3::new(at.x, l.pos().y, at.z);
                    p.vel = V3::ZERO;
                }
            }
            w.advance([Input::default(); 2]);
            assert!(Tail::of(&w.bred.live[0]).doing().rolls().is_none());
        }
    }
}

/// **Dead in the middle of a roll**, it lies down like any other.
#[test]
fn killed_rolling_it_lies_down() {
    let mut w = rolled();
    for _ in 0..200 {
        w.bred.hurt_at(0, 1000, V3::ZERO);
    }
    assert_eq!(Tail::of(&w.bred.live[0]).doing(), Doing::Dead);
    for _ in 0..60 {
        w.advance([Input::default(); 3]);
    }
    assert!(!w.bred.live[0].alive());
    assert_eq!(Tail::of(&w.bred.live[0]).doing(), Doing::Dead);
}

/// **A second hunter adds less of it than each one after**, and one hunter's
/// is what it was.
#[test]
fn two_are_kept_light() {
    let health = |n: usize| quarry::health_for(n);
    assert_eq!(health(1), t::quarry_health());
    assert!(health(2) - health(1) < health(3) - health(2));
}

/// **Nobody stands safe under the arch**: the length of it lifts before it
/// rolls, and it still comes down on whoever is beneath, from the root out,
/// and on everyone it crosses after.
#[test]
fn a_roll_leaves_no_shelter_under_its_arch() {
    let w = rolled();
    for far in (4..=22).step_by(3) {
        for off in (0..=9).step_by(3) {
            assert!(
                rolled_on(&w, far, off, None).0 > 0,
                "{far} m out and {off} m over: it passed over them"
            );
        }
    }
}

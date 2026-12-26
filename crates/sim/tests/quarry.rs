//! **The quarry's tail** (`sim::breed::quarry`,
//! `docs/world/creatures/quarry/design.md`, step 1).

use sim::breed::quarry::{self, Doing, Plate, Tail};
use sim::{Class, Fx, Input, V3, World, tuning as t};

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn alone(standoff: i32, seed: u32) -> World {
    let mut w = World::quarry_hunt([Class::Champion; 2], standoff, seed);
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

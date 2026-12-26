//! **The quarry's tail on a line** (`sim::breed::quarry`, `sim::heave`): where
//! it goes under the ground, where it comes up, and what it stands on while
//! the ground over it breaks.

use sim::breed::quarry::{self, Doing, Tail};
use sim::breed::world as bw;
use sim::heave::{self, RANGE_LINE};
use sim::math::wide_flat_dist;
use sim::{Class, Fx, Input, V3, World};

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

/// The High Plane's trial line with the tail under it `far` metres along, and
/// two fighters `at` metres along it, a few off to one side.
fn world(far: i32, at: i32) -> World {
    let mut w = World::heave_range([Class::Champion, Class::Elementalist]);
    w.bred = bw::Pool::NONE;
    w.bred.on = true;
    w.bred.slain = u64::MAX;
    let (origin, ground) = (w.map_origin(), w.terrain());
    w.bred.live[0] = quarry::born_on(RANGE_LINE, m(far), 1, 2, origin, |p| {
        ground.still_at(V3::new(p.x, m(1000), p.z))
    });
    stand(&mut w, at);
    w
}

/// Both of them put `at` metres along, whole.
fn stand(w: &mut World, at: i32) {
    stand_off(w, at, 5);
}

/// The first of them `side` metres to one side of the line, the other two more.
fn stand_off(w: &mut World, at: i32, side: i32) {
    let (p, way) = heave::along(RANGE_LINE, m(at));
    let ground = w.terrain();
    for i in 0..2 {
        let off = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(m(side + 2 * i as i32));
        let to = p.add(off).sub(w.map_origin());
        let me = &mut w.players[i];
        me.pos = V3::new(to.x, ground.floor_below(V3::new(to.x, m(1000), to.z)), to.z);
        me.vel = V3::ZERO;
        me.health = 1000;
        me.fall_over = me.pos.y;
    }
}

fn far(w: &World) -> Fx {
    let (line, far) = quarry::on_the_line(&w.bred.live[0]).expect("off its line");
    assert_eq!(line, RANGE_LINE);
    far
}

fn doing(w: &World) -> Doing {
    Tail::of(&w.bred.live[0]).doing()
}

/// A frame with them held where they are, and what is always so: its root is
/// where the line says, on the ground as it lay before it broke.
fn step(w: &mut World, at: i32) {
    step_off(w, at, 5);
}

/// [`step`], with them `side` metres off the line.
fn step_off(w: &mut World, at: i32, side: i32) {
    stand_off(w, at, side);
    w.advance([Input::default(); 2]);
    let root = w.bred.live[0].pos();
    let on = heave::along(RANGE_LINE, far(w)).0.sub(w.map_origin());
    assert!(wide_flat_dist(root, on) < Fx::ratio(1, 100), "off its line");
    let still = w.terrain().still_at(root);
    let off = root.y.sub(still).abs();
    assert!(off < Fx::ratio(1, 10), "{off:?} m off the still ground");
}

/// **It goes along the line, under whoever it first comes to and past, comes
/// up behind them and stays**, so that they stand on what it broke; and once
/// they are gone it goes under and on, never back, no faster than the ground
/// was made for.
#[test]
fn it_goes_along_comes_up_dives_and_goes_on() {
    let mut w = world(0, 60);
    let (mut was, mut lifted, mut under_them) = (far(&w), false, false);
    let mut go = |w: &mut World, at: i32, until: Doing| {
        for f in 0..2400 {
            step(w, at);
            let now = far(w);
            let went = now.sub(was);
            assert!(went >= Fx::ZERO, "went back");
            assert!(went <= Fx::ratio(11, 60), "{went:?} m in a frame");
            if !matches!(doing(w), Doing::Under) {
                assert_eq!(went, Fx::ZERO, "up, and moving");
            }
            was = now;
            let root = w.bred.live[0].pos();
            let ground = w.terrain();
            // Up as it passes, or away where it came through.
            let feet = w.players[0].pos;
            under_them |= ground.relief_at(feet).sub(ground.still_at(feet)) > Fx::ONE;
            lifted |= ground.relief_at(root).sub(ground.still_at(root)).abs() > Fx::ONE;
            if doing(w) == until {
                println!(
                    "{until:?} after {f} frames, {:.1} m along",
                    now.to_f32_for_render()
                );
                return now;
            }
        }
        panic!("never {until:?}");
    };
    let up = go(&mut w, 60, Doing::Burst);
    // `quarry, on a line, it goes this far past somebody first`, from five
    // metres to the side of it.
    let past = 60 + sim::tuning::quarry_passes().to_int();
    let there = |at: Fx, by: i32| (m(by - 2)..=m(by + 1)).contains(&at);
    assert!(there(up, past), "came up at {up:?}");
    go(&mut w, 60, Doing::Slam);
    // They are off down the line.
    let dive = go(&mut w, 150, Doing::Dive);
    assert_eq!(dive, up);
    let next = go(&mut w, 150, Doing::Burst);
    assert!(there(next, past + 90), "came up again at {next:?}");
    assert!(
        lifted,
        "the ground never rose over it, so nothing was tried"
    );
    assert!(under_them, "it never lifted the ground they stood on");
}

/// Somebody well to the side of the line, as far as it comes up for: it comes
/// up once it has gone by. A little further off, and it does not.
#[test]
fn it_comes_up_for_somebody_beside_the_line_and_goes_by_one_further_off() {
    for (side, comes) in [(17, true), (26, false)] {
        let mut w = world(20, 80);
        let (p, way) = heave::along(RANGE_LINE, m(80));
        let off = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(m(side));
        let mut up = false;
        for _ in 0..720 {
            stand(&mut w, 80);
            for i in 0..2 {
                let to = p.add(off).sub(w.map_origin());
                let y = w.terrain().floor_below(V3::new(to.x, m(1000), to.z));
                w.players[i].pos = V3::new(to.x, y, to.z);
            }
            w.advance([Input::default(); 2]);
            up |= doing(&w) != Doing::Under;
        }
        assert_eq!(up, comes, "{side} m to the side");
    }
}

/// Nobody near the line: it goes by, and waits at the end of it. Somebody
/// comes: it is up, and there it stays, however far they go.
#[test]
fn at_the_end_of_the_line_it_stays_up() {
    let end = heave::length(RANGE_LINE).to_int();
    let mut w = world(end - 30, 20);
    for _ in 0..600 {
        step(&mut w, 20);
        assert_eq!(doing(&w), Doing::Under);
    }
    assert!(far(&w) >= m(end), "stopped at {:?}", far(&w));
    for _ in 0..400 {
        step(&mut w, end - 10);
    }
    assert!(!matches!(doing(&w), Doing::Under | Doing::Burst));
    for _ in 0..1200 {
        step(&mut w, 20);
        assert!(!matches!(doing(&w), Doing::Dive | Doing::Under), "it went");
    }
}

/// The flat plain's tail is on no line, and asks nothing of one.
#[test]
fn one_on_no_line_says_so() {
    let mut w = World::quarry_hunt([Class::Champion; 2], 30, 1);
    for _ in 0..600 {
        w.advance([Input::default(); 2]);
        assert_eq!(quarry::on_the_line(&w.bred.live[0]), None);
    }
}

/// **Where the ridge stays it lies on it, not in it**: after a slam the middle
/// of each of its outer plates is over the ground as that stands, and
/// there is something of it to cut. It
/// was laid from its root's level, and its last fifteen metres were under the
/// earth (2026-12-26).
#[test]
fn it_lies_on_the_ridge_and_not_in_it() {
    // Well away from the line's crossings, which settle level.
    let mut w = world(60, 90);
    let (mut slams, mut highest) = (0, Fx::ZERO);
    let mut was = Fx::ZERO;
    for _ in 0..3600 {
        // On its crown.
        step_off(&mut w, 90, -1);
        let l = w.bred.live[0];
        let tail = Tail::of(&l);
        let [_, end] = tail.risen();
        let by = end.sub(was).abs();
        assert!(
            by < Fx::ratio(1, 3),
            "its end jumped {by:?} m over the ground"
        );
        was = end;
        let landed = quarry::lands_at();
        if tail.doing() != Doing::Slam || tail.frame() != landed + 40 {
            continue;
        }
        slams += 1;
        highest = highest.max(end);
        let ground = w.terrain();
        for (i, p) in quarry::pieces(&l).iter().enumerate().skip(8) {
            let over = p.at.y.sub(ground.relief_at(p.at));
            assert!(over > Fx::ZERO, "plate {i} is {over:?} m over the ground");
        }
        assert!(
            quarry::workable(&l, w.players[0].pos).is_some(),
            "nothing of it to cut"
        );
    }
    println!("{slams} slams, the highest over {highest:?} m of lifted ground");
    assert!(slams >= 3 && highest > Fx::ONE, "{slams} {highest:?}");
}

/// **The shake of a landing finds whoever stands on the broken ground**, at
/// whatever height it has been left, and nobody who has jumped.
#[test]
fn the_shake_finds_them_on_the_ridge_at_any_height() {
    for (jumps, felt) in [(false, true), (true, false)] {
        let mut w = world(60, 90);
        let (mut at_all, mut heights) = (0, (Fx::from_int(99), Fx::from_int(-99)));
        for _ in 0..3600 {
            step_off(&mut w, 90, -1);
            let l = w.bred.live[0];
            let tail = Tail::of(&l);
            if tail.doing() != Doing::Slam || tail.frame() != quarry::lands_at() {
                continue;
            }
            // Both beside its tip, clear of the body, one each side of it.
            let tip = quarry::pieces(&l)[quarry::PLATES - 1].at;
            let way = V3::from_turns(Fx::from_raw(l.act_b as i32));
            let side = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(Fx::ratio(35, 10));
            let ground = w.terrain();
            for (i, to) in [tip.add(side), tip.sub(side)].into_iter().enumerate() {
                let y = ground.floor_below(V3::new(to.x, m(1000), to.z));
                let up = if jumps { m(1) } else { Fx::ZERO };
                let me = &mut w.players[i];
                me.pos = V3::new(to.x, y.add(up), to.z);
                (me.grounded, me.health) = (!jumps, 1000);
                me.vel = V3::ZERO;
                heights = (heights.0.min(y), heights.1.max(y));
            }
            w.bred.live[0].struck = 0;
            for _ in 0..2 {
                w.advance([Input::default(); 2]);
            }
            for i in 0..2 {
                assert_eq!(
                    w.players[i].health < 1000,
                    felt,
                    "fighter {i}, jumps {jumps}"
                );
                at_all += 1;
            }
        }
        println!(
            "{at_all} beside a landing, from {:?} to {:?} m up",
            heights.0, heights.1
        );
        assert!(at_all > 6);
        assert!(heights.1.sub(heights.0) > Fx::ONE, "all at one height");
    }
}

/// **It does not run on the spot**: with an iron fast in it, it runs its line
/// and pulls up as that ends, slowing to it, and stands and fights there with
/// the iron still in it; or, with its wind gone, it goes under there. It ran
/// at the end of its line until its wind was gone (Engine, 2026-12-26).
#[test]
fn an_iron_in_it_at_the_end_of_its_line_it_stands_and_fights() {
    let end = heave::length(RANGE_LINE);
    for spent in [false, true] {
        let mut w = world(end.to_int() - 80, end.to_int() - 60);
        let mut n = 0;
        while !matches!(doing(&w), Doing::Loom | Doing::Slam | Doing::Sweep) {
            step(&mut w, end.to_int() - 60);
            n += 1;
            assert!(n < 2000, "it never came up");
        }
        let mut l = w.bred.live[0];
        let origin = w.map_origin();
        let (mut ran, mut fought, mut sank) = (0, 0, 0);
        let (mut still, mut before) = (0, l.pos());
        for f in 0..1500 {
            let cart = heave::along(RANGE_LINE, m(end.to_int() - 100)).0;
            let lines = quarry::Lines {
                fast: 1,
                // Spent by as many lines as it takes, on the way.
                taut: if spent { 40 } else { 0 },
                cart: cart.sub(origin),
            };
            let him = l.pos().add(V3::new(m(12), Fx::ZERO, Fx::ZERO));
            quarry::step(
                &mut l,
                &[(0, him)],
                lines,
                origin,
                |_| Fx::ZERO,
                |_| Fx::ZERO,
            );
            let went = wide_flat_dist(before, l.pos());
            before = l.pos();
            match Tail::of(&l).doing() {
                Doing::Run => {
                    ran += 1;
                    still = if went < Fx::ratio(1, 200) {
                        still + 1
                    } else {
                        0
                    };
                    assert!(still < 30, "running on the spot, frame {f}");
                    assert_eq!(fought, 0, "off again with nowhere to go");
                }
                Doing::Slam | Doing::Sweep => fought += 1,
                Doing::Sinks | Doing::Under => sank += 1,
                _ => {}
            }
        }
        let at = quarry::on_the_line(&l).expect("off its line").1;
        assert!(ran > 60, "it ran {ran} frames");
        if spent {
            assert!(sank > 0 && fought == 0, "spent, it went under");
        } else {
            assert!(end.sub(at) < m(8), "it pulled up {:?} m short", end.sub(at));
            assert!(fought > 0 && sank == 0, "it stood and fought");
        }
    }
}

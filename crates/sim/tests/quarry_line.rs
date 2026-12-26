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
    let (p, way) = heave::along(RANGE_LINE, m(at));
    let ground = w.terrain();
    for i in 0..2 {
        let off = V3::new(way.z.neg(), Fx::ZERO, way.x).scale(m(5 + 2 * i as i32));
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
    stand(w, at);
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

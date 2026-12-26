//! **Earth thrown from broken ground** (`sim::heave::scenery`): a clod flies
//! as the line says whatever the burrower does next, lies on its plate, is a
//! thing to stand on and be stopped by if it is great enough, and strikes
//! whom it meets once.

use sim::class::MOVERS;
use sim::heave::{self, RANGE_LINE, scenery::Lump};
use sim::state::World;
use sim::{Class, Fx, Input, V3, aim, bolt};

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn fx(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

fn idle() -> [Input; 2] {
    [Input::new(0), Input::new(0)]
}

fn range(class: Class) -> World {
    World::heave_range([class; 2])
}

fn run(w: &mut World, frames: u32) {
    for _ in 0..frames {
        w.advance(idle());
    }
}

fn until(w: &mut World, s: f64) {
    while f(w.heave.head()) < s {
        w.advance(idle());
    }
}

fn settled() -> World {
    let mut w = range(Class::Champion);
    until(&mut w, f(heave::length(RANGE_LINE)));
    run(&mut w, 300);
    w
}

fn all(w: &World) -> impl Iterator<Item = (usize, Lump)> + '_ {
    (0..w.heave.clods()).filter_map(|k| w.heave.clod(k, w.frame).map(|l| (k, l)))
}

/// A lump's (x, z) in the place's coordinates, on the ground there.
fn place(w: &World, at: V3) -> V3 {
    let o = w.map_origin();
    let p = V3::new(at.x.sub(o.x), fx(50.0), at.z.sub(o.z));
    V3::new(p.x, w.terrain().relief_at(p), p.z)
}

fn put(w: &mut World, seat: usize, at: V3) {
    let p = &mut w.players[seat];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = Fx::ZERO;
}

#[test]
fn a_line_throws_small_and_great_and_none_on_a_way_across() {
    let w = settled();
    let list: Vec<(usize, Lump)> = all(&w).collect();
    let solid = list.iter().filter(|(_, l)| l.solid).count();
    println!("{} clods, {solid} of them to stand on", list.len());
    assert!(list.len() > 60);
    assert!(
        solid > 20 && solid < list.len(),
        "{solid} of {}",
        list.len()
    );
    for (k, l) in &list {
        assert!(l.landed());
        assert!(f(l.size) >= 0.59 && f(l.size) <= 1.51, "{}", f(l.size));
        for c in heave::crossings(RANGE_LINE) {
            let mut s = c.at as f64 / 100.0 - 8.0;
            while s <= c.at as f64 / 100.0 + 8.0 {
                let (at, dir) = heave::along(RANGE_LINE, fx(s));
                let (dx, dz) = (f(l.at.x) - f(at.x), f(l.at.z) - f(at.z));
                let on = (dx * f(dir.x) + dz * f(dir.z)).abs();
                let off = (dz * f(dir.x) - dx * f(dir.z)).abs();
                assert!(!(on < 0.1 && off < 12.0), "clod {k} on a way across at {s}");
                s += 0.25;
            }
        }
    }
}

#[test]
fn a_flight_does_not_change_with_what_the_head_does_later() {
    let mut a = range(Class::Champion);
    until(&mut a, 90.0);
    let mut b = a.clone();
    b.heave.held = true;
    let mut seen = 0;
    for _ in 0..200 {
        a.advance(idle());
        b.advance(idle());
        for (k, was) in all(&b) {
            let on = a.heave.clod(k, a.frame).expect("it left");
            // Up to the ground under it: a plate that had not begun when the
            // head stopped may rise into what lies on it.
            assert_eq!((was.at.x, was.at.z), (on.at.x, on.at.z), "clod {k} moved");
            // Past what the record keeps it is only "long ago".
            if on.age < 1_000_000 {
                assert_eq!(was.age, on.age, "clod {k}");
            }
            if !was.landed() {
                assert_eq!(was.at.y, on.at.y, "clod {k} flew another way");
                seen += 1;
            }
        }
    }
    assert!(seen > 100, "only {seen} flights asked about");
    // And landed, it goes with its plate and stays on it.
    for (k, l) in all(&a) {
        if l.landed() {
            let over = f(l.at.y) - f(a.heave.lift(a.frame, l.at.x, l.at.z));
            assert!(
                (over - f(l.size) * 0.3).abs() < 0.02,
                "clod {k} {over} over its plate"
            );
        }
    }
}

/// The great clods that lie by themselves, clear of every other raised thing.
fn lone(w: &World) -> Vec<(usize, Lump)> {
    let list: Vec<(usize, Lump)> = all(w)
        .filter(|(_, l)| l.solid && l.size > fx(1.0))
        .collect();
    let others: Vec<(usize, Lump)> = all(w).filter(|(_, l)| l.solid).collect();
    list.into_iter()
        .filter(|(k, l)| {
            others
                .iter()
                .all(|(j, o)| j == k || (f(o.at.x) - f(l.at.x)).hypot(f(o.at.z) - f(l.at.z)) > 4.0)
        })
        .collect()
}

#[test]
fn a_landed_clod_stops_a_body_a_ray_and_a_shot() {
    let w = settled();
    let mut met = 0;
    for (k, l) in lone(&w) {
        let mid = place(&w, l.at);
        // From the side the ground is level with, or nearly.
        let Some(dir) = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .into_iter()
            .find(|d| {
                (1..=6).all(|i| {
                    let p = V3::new(
                        mid.x.add(fx(d.0 * i as f64 * 0.5)),
                        fx(50.0),
                        mid.z.add(fx(d.1 * i as f64 * 0.5)),
                    );
                    (f(w.terrain().relief_at(p)) - f(mid.y)).abs() < 0.15
                })
            })
        else {
            continue;
        };
        let mut at = w.clone();
        put(
            &mut at,
            0,
            mid.add(V3::new(fx(dir.0 * 3.0), Fx::ZERO, fx(dir.1 * 3.0))),
        );
        put(
            &mut at,
            1,
            mid.add(V3::new(fx(dir.0 * 6.0), Fx::ZERO, fx(dir.1 * 6.0))),
        );
        let t = at.terrain();
        // A body walked into the middle of it is put out.
        let half = f(l.size) / 2.0;
        let r = t.resolve(mid, V3::ZERO, true);
        let out = (f(r.pos.x) - f(mid.x)).hypot(f(r.pos.z) - f(mid.z));
        assert!(
            out > half * 0.5 || f(r.pos.y) > f(mid.y) + half * 0.9,
            "clod {k}: a body stays inside it"
        );
        // A line to it stops short, at knee height.
        let knee = mid.y.add(fx(0.4));
        let from = V3::new(mid.x.add(fx(dir.0 * 3.0)), knee, mid.z.add(fx(dir.1 * 3.0)));
        let along = V3::new(fx(-dir.0), Fx::ZERO, fx(-dir.1));
        let room = f(aim::room_along(from, along, fx(6.0), &t));
        assert!(room < 3.0 - half * 0.4, "clod {k}: the line ran {room}");
        // And a bolt flying along it goes out there.
        let mut s = at.clone();
        bolt::light(&mut s.bolts, 0, from, along);
        let mut flew = 0.0;
        for _ in 0..60 {
            s.advance(idle());
            match s.bolts.iter().flatten().next() {
                Some(b) => flew = (f(b.pos.x) - f(from.x)).hypot(f(b.pos.z) - f(from.z)),
                None => break,
            }
        }
        assert!(flew < 3.2, "clod {k}: a bolt flew {flew} through it");
        met += 1;
        if met == 6 {
            break;
        }
    }
    assert!(met >= 3, "only {met} clods to try");
}

/// Is clod `k` on seat 0 this frame? So that a blow is told apart from
/// another clod's.
fn touching(w: &World, k: usize) -> bool {
    let Some(l) = w.heave.clod(k, w.frame) else {
        return false;
    };
    if l.age > l.flight {
        return false;
    }
    let p = w.players[0];
    let at = place(w, l.at);
    let over = f(l.at.y) - f(w.heave.lift(w.frame, l.at.x, l.at.z));
    let y = f(at.y) + over;
    let dy = y - y.clamp(
        f(p.pos.y) + 0.35,
        f(p.pos.y) + f(sim::tuning::body_height()) - 0.35,
    );
    let d = (f(at.x) - f(p.pos.x)).hypot(f(at.z) - f(p.pos.z)).hypot(dy);
    d < f(l.size) / 2.0 + f(sim::tuning::body_radius()) + 0.05
}

#[test]
fn a_flying_clod_strikes_once() {
    let mut start = range(Class::Champion);
    until(&mut start, 24.0);
    // Flights to come: clod, and where its middle is at the middle of them.
    let mut struck = 0;
    let mut tried = 0;
    for k in 0..start.heave.clods() {
        let mut w = start.clone();
        let mut found = None;
        for _ in 0..600 {
            w.advance(idle());
            if let Some(l) = w.heave.clod(k, w.frame)
                && l.age == l.flight - 2
            {
                found = Some((w.frame, l));
                break;
            }
        }
        let Some((when, l)) = found else { continue };
        let mut w = start.clone();
        let mut last = w.players[0].health;
        let mut mine = 0;
        while w.frame < when + 120 {
            // Stand him where it is about to come down, a little before.
            if w.frame + 14 == when {
                let at = place(&w, l.at);
                put(&mut w, 0, at);
            }
            w.advance(idle());
            let now = w.players[0].health;
            if now < last && touching(&w, k) {
                mine += 1;
                assert_eq!(
                    (last - now) % sim::tuning::heave_clod_damage(),
                    0,
                    "clod {k}"
                );
            }
            last = now;
        }
        tried += 1;
        assert!(mine <= 1, "clod {k} struck {mine} times");
        struck += mine;
        if tried == 40 {
            break;
        }
    }
    println!("{struck} of {tried} clods struck a body stood under them, none twice");
    assert!(struck >= 8, "{struck} of {tried}");
}

/// Is a body at `pos` inside any raised solid?
fn inside(w: &World, i: usize) -> Option<String> {
    let p = w.players[i];
    let t = w.terrain();
    let (lo, hi) = (
        p.pos.y.add(fx(0.1)),
        p.pos.y.add(sim::tuning::body_height()),
    );
    // Deeper than half the body: a slide down a steep plate on to a clod
    // goes round it a slide's step deep, as it does round any box.
    let radius = sim::tuning::body_radius().mul(fx(0.5));
    t.raised()
        .iter()
        .find(|s| {
            s.min.y < hi && s.max.y > lo && s.side_push(p.pos.x, p.pos.z, radius, lo, hi).is_some()
        })
        .map(|s| format!("{:?} in {:?} {:?} {:?}", p.pos, s.shape, s.min, s.max))
}

/// Stand fighters about the line, where earth lands and trees come down, and
/// leave them while it all happens.
#[test]
fn nobody_is_left_inside_a_clod_or_a_trunk() {
    let done = settled();
    let mut spots: Vec<V3> = Vec::new();
    // Where clods come to lie, and along every log.
    for (_, l) in all(&done).filter(|(_, l)| l.solid).step_by(2) {
        spots.push(l.at);
    }
    for k in 0..done.heave.trees() {
        let tr = done.heave.tree(k, done.frame).unwrap();
        for i in 1..4 {
            let along = fx(i as f64 / 4.0);
            spots.push(tr.foot.add(tr.tip.sub(tr.foot).scale(along)));
        }
    }
    let mut frames = 0u64;
    for (n, spot) in spots.iter().enumerate() {
        let class = MOVERS[n % MOVERS.len()];
        // Set out ten metres short of it.
        let mut s = 0.0;
        let mut near = (f64::MAX, 0.0);
        while s < f(heave::length(RANGE_LINE)) {
            let (at, _) = heave::along(RANGE_LINE, fx(s));
            let d = (f(at.x) - f(spot.x)).hypot(f(at.z) - f(spot.z));
            if d < near.0 {
                near = (d, s);
            }
            s += 2.0;
        }
        let mut w = range(class);
        until(&mut w, (near.1 - 8.0).max(0.0));
        let at = place(&w, *spot);
        put(&mut w, 0, at);
        for _ in 0..300 {
            w.advance(idle());
            frames += 1;
            let p = w.players[0];
            if p.ledge.is_some() {
                continue;
            }
            let floor = f(w.terrain().relief_at(V3::new(p.pos.x, fx(50.0), p.pos.z)));
            assert!(
                f(p.pos.y) >= floor - 0.05,
                "{class:?} {n}, frame {}: under the ground at {:?}, floor {floor}, {:?} {:?} {:?}",
                w.frame,
                p.pos,
                p.action,
                p.vel,
                w.terrain().raised()
            );
            if let Some(what) = inside(&w, 0) {
                panic!("{class:?} {n}, frame {}: {what}", w.frame);
            }
        }
    }
    println!("{} spots, {frames} frames", spots.len());
}

#[test]
fn standing_on_a_clod_goes_with_its_plate() {
    let done = settled();
    let mut rode = 0;
    for (k, l) in lone(&done) {
        // From the frame it lands.
        let mut w = range(Class::Champion);
        let mut left = false;
        for _ in 0..3000 {
            w.advance(idle());
            if w.heave.clod(k, w.frame).is_some_and(|l| l.landed()) {
                left = true;
                break;
            }
        }
        assert!(left, "clod {k}");
        let now = w.heave.clod(k, w.frame).unwrap();
        let mut at = place(&w, l.at);
        at.y = place(&w, l.at)
            .y
            .add(now.at.y.sub(w.heave.lift(w.frame, now.at.x, now.at.z)))
            .add(Fx::from_raw(now.size.raw() / 2));
        put(&mut w, 0, at);
        run(&mut w, 1);
        let p = w.players[0];
        if !p.grounded || (f(p.pos.y) - f(at.y)).abs() > 0.3 {
            continue;
        }
        let start = w.players[0].pos.y;
        let health = w.players[0].health;
        let mut went = 0.0f64;
        for _ in 0..200 {
            w.advance(idle());
            let p = w.players[0];
            let top = w.heave.clod(k, w.frame).unwrap();
            if !p.grounded {
                break;
            }
            let over = f(p.pos.y)
                - f(place(&w, top.at).y)
                - (f(top.at.y) - f(w.heave.lift(w.frame, top.at.x, top.at.z)))
                - f(top.size) / 2.0;
            assert!(over.abs() < 0.05, "clod {k}: {over} off its top");
            went = went.max((f(p.pos.y) - f(start)).abs());
        }
        assert_eq!(w.players[0].health, health);
        if went > 0.15 {
            rode += 1;
        }
    }
    assert!(rode >= 2, "only {rode} rode a clod that moved");
}

#[test]
fn a_rollback_among_the_earth_lands_where_it_did() {
    for class in MOVERS {
        let mut w = range(class);
        until(&mut w, 34.0);
        let k = all(&w).map(|(k, _)| k).last().unwrap();
        let at = place(&w, w.heave.clod(k, w.frame).unwrap().at);
        put(&mut w, 0, at);
        let walk = |w: &mut World, seed: u16| {
            for i in 0..90u32 {
                let a = Input {
                    aim: seed
                        .wrapping_mul(9000)
                        .wrapping_add((i / 30) as u16 * 16000),
                    ..Input::new(Input::W | if i % 40 == 0 { Input::SPACE } else { 0 })
                };
                w.advance([a, Input::new(0)]);
            }
        };
        let saved = w.clone();
        walk(&mut w, 1);
        let first = w.checksum();
        let mut w = saved.clone();
        walk(&mut w, 2);
        let mut w = saved.clone();
        walk(&mut w, 1);
        assert_eq!(w.checksum(), first, "{class:?}");
    }
}

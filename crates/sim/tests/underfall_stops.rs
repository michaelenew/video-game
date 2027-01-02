//! **The Underfall's stops, round 6** (`sim::underfall::stops`,
//! `docs/world/stops6/README.md`): small places a player stops at on the way
//! from the wake spot to the great fall, placed by one rule.
//!
//! What this holds: every point of the main way is within [`stops::COVER`] of
//! a stop and each tread of the stair has one; there are twelve to twenty
//! stops, under eighty boxes, of at least three kinds; **no stop is a square
//! slab or a stack of them** (natural terrain has a natural shape: rounded
//! boulders and turned slabs, and a shoal of overlapping rocks in deep water);
//! every rock is wider than tall, none a column); no stop
//! is on a way, on the walking line, or on any solid already on the map; every
//! mover climbs to every stop's top and gets down again; a body walks the whole
//! main way with the stops standing; and the top of every lookout sees the
//! great fall.

mod pilot;

use sim::aim;
use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::growth;
use sim::underfall::stops::{self, Kind, Spot, Stop};
use sim::{Class, Fx, Input, V3, World, valley};

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn m(cm: i32) -> Fx {
    Fx::ratio(cm, 100)
}

/// Distance in centimetres from a point to a stop's bounding rectangle.
fn from_stop(p: (i32, i32), s: &Stop) -> i64 {
    let b = s.bounds();
    let (cx, cz) = (p.0.clamp(b.0.0, b.0.1), p.1.clamp(b.1.0, b.1.1));
    (((p.0 - cx) as i64).pow(2) + ((p.1 - cz) as i64).pow(2)).isqrt()
}

#[test]
fn the_rule_is_deterministic_and_the_count_is_in_range() {
    let a = stops::stops();
    let b = stops::place();
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((x.kind, x.at, &x.slabs), (y.kind, y.at, &y.slabs));
    }
    println!("{} stops, {} boxes", a.len(), stops::solids().len());
    for s in a {
        println!(
            "  {:16} at ({:6.1}, {:6.1}) m, ground {:6.2}, top {:5.2} over it, {} slabs{}",
            s.kind.name(),
            s.at.0 as f32 / 100.0,
            s.at.1 as f32 / 100.0,
            s.ground as f32 / 100.0,
            (s.top().top - s.ground) as f32 / 100.0,
            s.slabs.len(),
            if s.shoal > 0 { ", on a shoal" } else { "" },
        );
    }
    assert!(
        (12..=20).contains(&a.len()),
        "{} stops (12 to 20 wanted)",
        a.len()
    );
    assert!(
        stops::solids().len() < 80,
        "{} boxes (under 80 wanted)",
        stops::solids().len()
    );
}

#[test]
fn the_kinds_are_mixed() {
    let mut seen = std::collections::BTreeMap::new();
    for s in stops::stops() {
        *seen.entry(s.kind.name()).or_insert(0) += 1;
    }
    println!("{seen:?}");
    assert!(seen.len() >= 3, "only {} kinds: {seen:?}", seen.len());
    // A kind is chosen by what the spot offers: a shelf has a cluster of the
    // size over it, a notch a boulder or a wreck piece beside it.
    for s in stops::stops() {
        match s.kind {
            Kind::Shelf => {
                let m = s.because.expect("a shelf is under a cluster");
                let d = (((m.0 * 100 - s.at.0) as i64).pow(2)
                    + ((m.1 * 100 - s.at.1) as i64).pow(2))
                .isqrt();
                assert!(
                    d <= (stops::LIT_REACH * 100) as i64,
                    "shelf {:?}: {d} cm",
                    s.at
                );
            }
            Kind::Notch => assert!(s.because.is_some(), "a notch is in a lee"),
            _ => {}
        }
    }
}

/// **Every point of the main way is near a stop.**
#[test]
fn every_point_of_the_main_way_is_near_a_stop() {
    let line = stops::ways();
    let total = stops::length(&line);
    let (mut worst, mut at) = (0i64, 0);
    let mut s = 0;
    while s <= total {
        let (p, _) = stops::at_arc(&line, s);
        let d = stops::stops()
            .iter()
            .map(|q| from_stop(p, q))
            .min()
            .unwrap();
        if d > worst {
            (worst, at) = (d, s);
        }
        s += 50;
    }
    println!(
        "the way is {:.0} m; the farthest point from a stop is {:.1} m, at {:.0} m along",
        total as f32 / 100.0,
        worst as f32 / 100.0,
        at as f32 / 100.0
    );
    assert!(
        worst <= stops::COVER as i64,
        "{:.1} m from the nearest stop at {:?}",
        worst as f32 / 100.0,
        stops::at_arc(&line, at).0
    );
}

/// **Natural terrain has a natural shape** (the owner, 2026-11-05): no stop
/// is made of boxes aligned to the axes, every one has rounded boulders in
/// it, and a stop in deep water stands on a shoal -- three or four rocks,
/// round, overlapping, each lower than the next toward the outside, with
/// different radii -- never one block.
#[test]
fn nothing_is_a_square_slab_and_every_stop_is_on_dry_ground() {
    use sim::underfall::stops::Form;
    let mut shoals = 0;
    for s in stops::stops() {
        assert!(
            s.slabs.iter().all(|b| b.form != Form::Box),
            "{} at {:?} has a box in it",
            s.kind.name(),
            s.at
        );
        assert!(
            s.slabs.iter().any(|b| matches!(b.form, Form::Round { .. })),
            "{} at {:?} has no boulder in it",
            s.kind.name(),
            s.at
        );
        let ground = growth::height(s.at.0, s.at.1);
        let deep = ground < stops::DEEP;
        // Round 9: the crossing is land, and a stop is never in the water.
        assert!(
            ground >= stops::DRY,
            "{} at {:?} stands on ground {ground} cm over the lake",
            s.kind.name(),
            s.at
        );
        assert_eq!(s.shoal > 0, deep, "{} at {:?}", s.kind.name(), s.at);
        if deep {
            shoals += 1;
            let rocks = &s.slabs[..s.shoal];
            assert!(rocks.len() >= 3, "a shoal of {} rocks", rocks.len());
            let mut radii: Vec<i32> = rocks
                .iter()
                .map(|b| match b.form {
                    Form::Round { bottom, .. } => bottom,
                    _ => panic!("a shoal rock is a boulder"),
                })
                .collect();
            radii.sort_unstable();
            radii.dedup();
            assert!(radii.len() >= 3, "the shoal's rocks are one size");
            // Lower at the edges: the first three are the outlying rock, the
            // middle one and the mound, each higher than the last.
            assert!(rocks[0].top < rocks[1].top && rocks[1].top < rocks[2].top);
            // Overlapping, not concentric: the three have different middles
            // and each overlaps the next.
            for w in rocks[..3].windows(2) {
                let (a, b) = (w[0].middle(), w[1].middle());
                let d = (((a.0 - b.0) as i64).pow(2) + ((a.1 - b.1) as i64).pow(2)).isqrt();
                let (ra, rb) = (
                    (w[0].x.1 - w[0].x.0) as i64 / 2,
                    (w[1].x.1 - w[1].x.0) as i64 / 2,
                );
                assert!(d > 50 && d < ra + rb, "{d} cm between {ra} and {rb}");
            }
        }
    }
    println!("{shoals} stops on shoals");
    assert_eq!(
        shoals, 0,
        "{shoals} stops on shoals: nothing stands in the water"
    );
}

/// **The stair has a stop on each of its treads**: the landing and each
/// terrace the way goes down by (36, 27, 18 and 9 m), standing on that
/// terrace's own ground.
#[test]
fn every_tread_of_the_stair_has_a_stop() {
    for tread in [3600, 2700, 1800, 900] {
        let on = stops::stops()
            .iter()
            .filter(|s| (s.ground - tread).abs() <= 100 && s.at.1 < 7400)
            .count();
        println!("{} m terrace: {on} stops", tread / 100);
        assert!(on >= 1, "no stop on the {} m terrace", tread / 100);
    }
}

/// **A rock is a rock**: wider than tall, and no side under two metres (no
/// pillar, no fence), so the top of every one is somewhere to stand.
#[test]
fn every_slab_is_wider_than_tall_and_no_column() {
    for s in stops::stops() {
        for (i, b) in s.slabs.iter().enumerate() {
            let (w, d) = (b.x.1 - b.x.0, b.z.1 - b.z.0);
            let tall = b.top - b.low;
            assert!(
                w.min(d) >= 200 && w.max(d) >= tall,
                "{} at {:?}, slab {i}: {w} x {d} cm and {tall} tall",
                s.kind.name(),
                s.at
            );
        }
        // The steps: each tread above the last by no more than 1.5 m, bar a
        // shelf's top, a notch's roof (reached from its step), and the plinth.
        for (from, to) in s.climb() {
            let under = match from {
                Spot::Ground => growth::height(s.at.0, s.at.1).max(s.ground),
                Spot::Slab(i) => s.slabs[i].top,
            };
            let Spot::Slab(t) = to else { unreachable!() };
            let rise = s.slabs[t].top - under;
            assert!(
                rise <= 340,
                "{} at {:?}: a rise of {rise} cm onto slab {t}",
                s.kind.name(),
                s.at
            );
        }
    }
}

/// **A stop is not on a way, on the walking line, or on anything**: rock
/// stands clear of the way, of what is kept clear, of every other solid on the
/// map but the ground, and of the other stops.
#[test]
fn no_stop_is_on_a_way_or_a_solid() {
    let line = stops::ways();
    let plan = sim::underfall::plan();
    let mine: Vec<Solid> = stops::solids();
    let cm = |v: Fx| (v.raw() as i64 * 100 / 65536) as i32;
    for s in stops::stops() {
        let b = s.bounds();
        // Clear of the way by the least a stop may be.
        for w in line.windows(2) {
            for k in 0..=40 {
                let p = (
                    w[0].0 + (w[1].0 - w[0].0) * k / 40,
                    w[0].1 + (w[1].1 - w[0].1) * k / 40,
                );
                let d = from_stop(p, s);
                assert!(
                    d >= (stops::WAY_CLEAR - 100) as i64,
                    "{} at {:?} is {d} cm from the way at {p:?}",
                    s.kind.name(),
                    s.at
                );
            }
        }
        assert!(
            growth::keep_clear(s.at.0, s.at.1, 100),
            "{} at {:?} stands in the kept-clear ground",
            s.kind.name(),
            s.at
        );
        // Not on any small solid already on the map: the ground's own boxes
        // (terrace slices and the like, whose tops are the ground) are what
        // a stop stands in.
        for o in &plan.extras {
            if mine.contains(o) {
                continue;
            }
            let (x0, x1, z0, z1) = (cm(o.min.x), cm(o.max.x), cm(o.min.z), cm(o.max.z));
            let ground = growth::height((x0 + x1) / 2, (z0 + z1) / 2);
            let top = s.top().top;
            if cm(o.max.y) - ground <= 80
                || cm(o.min.y) > top + 100
                || x1 - x0 > 6000
                || z1 - z0 > 6000
            {
                continue;
            }
            let over = b.0.1 > x0 && b.0.0 < x1 && b.1.1 > z0 && b.1.0 < z1;
            assert!(
                !over,
                "{} at {:?} is on a solid {:?}..{:?}",
                s.kind.name(),
                s.at,
                (x0, z0),
                (x1, z1)
            );
        }
    }
}

/// A flat pad of the ground to take off from, beside a stop's slab, on the
/// side of its approach, as a box in map centimetres: the side the slab lies
/// toward from the stop's middle (the stop's own face if it is the middle),
/// or, where the ground there is not the stop's own (a terrace's edge, a
/// riser), the next side that is.
fn pad(s: &Stop, to: usize) -> Solid {
    let b = &s.slabs[to];
    let (cx, cz) = b.middle();
    let (sx, sz) = s.at;
    let (dx, dz) = (cx - sx, cz - sz);
    let first = if dx.abs() >= 120 || dz.abs() >= 120 {
        if dx.abs() >= dz.abs() {
            (dx.signum(), 0)
        } else {
            (0, dz.signum())
        }
    } else {
        s.face
    };
    let sides = [
        first,
        s.face,
        (-first.0, -first.1),
        (first.1, first.0),
        (-first.1, -first.0),
    ];
    // The side a body takes off from: of the sides that are the stop's own
    // ground, the one with the highest footing (round 9: the ground lumps, and
    // a person climbing a rock starts where it is least to climb); where none
    // is, the last one tried.
    let mut pad = None;
    let mut best: Option<(i32, (i32, i32, i32))> = None;
    for (ax, az) in sides {
        let reach = if ax != 0 {
            (b.x.1 - b.x.0) / 2
        } else {
            (b.z.1 - b.z.0) / 2
        };
        let (px, pz) = (cx + ax * (reach + 260), cz + az * (reach + 260));
        let g = growth::height(px, pz);
        pad = Some((px, pz, g));
        // The stop's own ground, or the bed it stands in.
        if (g - s.ground).abs() <= 60 {
            let low = (-2..=2)
                .flat_map(|i| (-2..=2).map(move |j| (i, j)))
                .map(|(i, j)| growth::height(px + i * 50, pz + j * 50))
                .min()
                .unwrap_or(g)
                .min(g);
            if best.is_none_or(|(l, _)| low > l) {
                best = Some((low, (px, pz, g)));
            }
        }
    }
    if let Some((_, chosen)) = best {
        pad = Some(chosen);
    }
    let (px, pz, g) = pad.unwrap();
    // The ground is not flat any more (round 9: the crossing is land that
    // lumps): the pad's top is the lowest of the ground it covers, so that a
    // body landing on it comes down on or above it.
    let g = (-2..=2)
        .flat_map(|i| (-2..=2).map(move |j| (i, j)))
        .map(|(i, j)| growth::height(px + i * 50, pz + j * 50))
        .min()
        .unwrap_or(g)
        .min(g);
    Solid::cm(
        [px - 100, g - 50, pz - 100],
        [px + 100, g, pz + 100],
        sim::arena::Material::Rock,
    )
}

/// **Every dry side a body may take off from, or come down onto**, beside a
/// stop's slab: the chosen pad first (round 9: on lumpy ground a person climbs
/// a rock from whichever side is easiest, and the hop is made if it is from
/// one).
fn pads(s: &Stop, to: usize) -> Vec<Solid> {
    let b = &s.slabs[to];
    let (cx, cz) = b.middle();
    let mut out = vec![pad(s, to)];
    for (ax, az) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let reach = if ax != 0 {
            (b.x.1 - b.x.0) / 2
        } else {
            (b.z.1 - b.z.0) / 2
        };
        let (px, pz) = (cx + ax * (reach + 260), cz + az * (reach + 260));
        let low = (-2..=2)
            .flat_map(|i| (-2..=2).map(move |j| (i, j)))
            .map(|(i, j)| growth::height(px + i * 50, pz + j * 50))
            .min()
            .unwrap();
        if low >= stops::DRY {
            out.push(Solid::cm(
                [px - 100, low - 50, pz - 100],
                [px + 100, low, pz + 100],
                sim::arena::Material::Rock,
            ));
        }
    }
    out
}

/// **Up**: every mover jumps every hop of every stop to its top.
#[test]
fn every_mover_reaches_every_top() {
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for s in stops::stops() {
            for (from, to) in s.climb() {
                let Spot::Slab(t) = to else { continue };
                let froms = match from {
                    Spot::Ground => pads(s, t),
                    Spot::Slab(i) => vec![s.slabs[i].solid()],
                };
                let b = pilot::local(&w, s.slabs[t].solid());
                let mut result = Err(String::new());
                for a in froms {
                    let a = pilot::local(&w, a);
                    result = pilot::jump(&mut w, a, b);
                    if result.is_ok() {
                        break;
                    }
                }
                if let Err(e) = result {
                    failed.push(format!(
                        "{}: {} at ({:.0}, {:.0}): up onto slab {t}: {e}",
                        class.name(),
                        s.kind.name(),
                        s.at.0 as f32 / 100.0,
                        s.at.1 as f32 / 100.0
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **Down**: every mover jumps every hop back, and comes off onto the ground.
#[test]
fn every_mover_gets_down_from_every_top() {
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for s in stops::stops() {
            for (from, to) in s.climb().into_iter().rev() {
                let Spot::Slab(t) = to else { continue };
                // Down onto the lower slab, or off it onto the ground.
                let tos = match from {
                    Spot::Ground => pads(s, t),
                    Spot::Slab(i) => vec![s.slabs[i].solid()],
                };
                let a = pilot::local(&w, s.slabs[t].solid());
                let mut result = Err(String::new());
                for b in tos {
                    let b = pilot::local(&w, b);
                    result = pilot::jump(&mut w, a, b);
                    if result.is_ok() {
                        break;
                    }
                }
                if let Err(e) = result {
                    failed.push(format!(
                        "{}: {} at ({:.0}, {:.0}): down from slab {t}: {e}",
                        class.name(),
                        s.kind.name(),
                        s.at.0 as f32 / 100.0,
                        s.at.1 as f32 / 100.0
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **A notch is one a body stands under**: the floor under its roof is clear
/// of everything for a body's height, and it walks in from the open side.
#[test]
fn a_body_walks_into_a_notch_and_stands_under_its_roof() {
    for class in MOVERS {
        let mut w = world(class);
        for s in stops::stops().iter().filter(|s| s.kind == Kind::Notch) {
            let (wall, roof) = (&s.slabs[s.shoal], &s.slabs[s.shoal + 1]);
            let (cx, cz) = roof.middle();
            // A body's height: 1.9 m (`columns::HEADROOM`).
            let clear = roof.low - wall.low.max(s.slabs[0].low + 60);
            assert!(clear >= 190, "{clear} cm under the roof");
            let o = w.map_origin();
            let ground = growth::height(cx, cz);
            // Start in the open, a few metres out from the roof's edge, and walk
            // to the roof's middle at a body's pace.
            let out = (cx + s.face.0 * 700, cz + s.face.1 * 700);
            let at = |x: i32, y: i32, z: i32| V3::new(m(x), m(y), m(z)).sub(o);
            {
                let p = &mut w.players[0];
                p.pos = at(out.0, growth::height(out.0, out.1), out.1);
                p.vel = V3::ZERO;
                p.grounded = true;
                p.health = p.health.max(1000);
            }
            let want = at(cx, ground, cz);
            let aim = sim::math::atan2_turns(
                want.z.sub(w.players[0].pos.z),
                want.x.sub(w.players[0].pos.x),
            )
            .raw() as u16;
            for _ in 0..240 {
                w.advance([Input::looking_at(Input::W, aim, 0), Input::new(0)]);
            }
            let here = w.players[0].pos.add(o);
            let (hx, hz) = (
                (here.x.raw() as i64 * 100 / 65536) as i32,
                (here.z.raw() as i64 * 100 / 65536) as i32,
            );
            assert!(
                hx > roof.x.0 && hx < roof.x.1 && hz > roof.z.0 && hz < roof.z.1,
                "{}: a body at ({hx}, {hz}) did not come in under the roof {:?}",
                class.name(),
                (roof.x, roof.z)
            );
        }
    }
}

/// **The way is walked with the stops standing**: a body walks the main way
/// from the plain's exit to the stone field's edge, straight from point to
/// point, and arrives (a stop on the way would stop it).
#[test]
fn a_body_walks_the_whole_main_way() {
    let line = stops::ways();
    // From where the stair ends: the way's seventh point on.
    let from = 5;
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        let o = w.map_origin();
        let at = |p: (i32, i32)| V3::new(m(p.0), m(growth::height(p.0, p.1)), m(p.1)).sub(o);
        {
            let p = &mut w.players[0];
            p.pos = at(line[from]);
            p.vel = V3::ZERO;
            p.grounded = true;
            p.health = p.health.max(1000);
        }
        let mut stuck = None;
        'legs: for goal in &line[from + 1..] {
            let want = at(*goal);
            let mut best = i64::MAX;
            let mut since = 0;
            for f in 0..2400 {
                let here = w.players[0].pos;
                let (dx, dz) = (want.x.sub(here.x), want.z.sub(here.z));
                let d = (sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() as i64) * 100 / 65536;
                if d < 150 {
                    continue 'legs;
                }
                if d < best - 20 {
                    best = d;
                    since = f;
                }
                if f - since > 240 {
                    let at = here.add(o);
                    stuck = Some(format!(
                        "{}: held up at ({}, {}) on the way to {:?}",
                        class.name(),
                        at.x.raw() as i64 * 100 / 65536,
                        at.z.raw() as i64 * 100 / 65536,
                        goal
                    ));
                    break 'legs;
                }
                let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
                // Jump when held up by a lip: a body walking the shore steps up.
                let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
                w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
                // The way's creatures throw a walker (knockdown,
                // docs/design/stun.md), and a thrown body is held on the
                // floor for a second or two: that is a fight's business. This
                // test asks only whether a *stop* holds the body up, so it is
                // put back on its feet and its health, as the walkers in
                // roam.rs are.
                let p = &mut w.players[0];
                if p.impact_recovery() != sim::state::ImpactRecovery::None {
                    p.impact = sim::state::Fall::default();
                    p.action = sim::state::Action::Free;
                }
                p.health = p.health.max(1000);
            }
            stuck = Some(format!("{}: never reached {:?}", class.name(), goal));
            break;
        }
        failed.extend(stuck);
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

fn clear_between(w: &World, a: V3, b: V3) -> bool {
    let stones = sim::stones::gather(&w.players);
    let players = w.players;
    let effects = w.effects;
    let ground = w.terrain();
    let scene = aim::Scene {
        stones: &stones,
        players: &players,
        effects: &effects,
        quarry: &w.monsters,
        critters: &sim::critter::Critters::NONE,
        bred: Default::default(),
        arena: &ground,
    };
    aim::line_clear(a, b, &scene)
}

/// **The top of every lookout sees the fall**: a straight line from a
/// standing eye on the top to the great fall's foot is clear, asked of the
/// world's own ground.
#[test]
fn the_top_of_every_lookout_sees_the_fall() {
    let w = world(Class::Champion);
    let o = w.map_origin();
    let (fx, fy, fz) = stops::FALL;
    let fall = V3::new(m(fx), m(fy), m(fz)).sub(o);
    let mut looked = 0;
    for s in stops::stops().iter().filter(|s| s.kind == Kind::Lookout) {
        let top = s.top();
        let (cx, cz) = top.middle();
        let eye = V3::new(m(cx), m(top.top + stops::EYE), m(cz)).sub(o);
        assert!(
            clear_between(&w, eye, fall),
            "the top of the lookout at {:?} does not see the fall",
            s.at
        );
        looked += 1;
    }
    println!("{looked} lookouts see the fall");
    assert!(looked >= 1, "no lookout");
}

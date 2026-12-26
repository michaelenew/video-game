//! **The bowl over the pit, as one map** (`underfall::bowl::put`): the grass
//! round the holes, what a body finds standing on it, and the way down.
//!
//! `cargo test --release -p sim --test bowl_join -- --nocapture`

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::{bowl, layout, rent, roof, summit};
use sim::{Class, Fx, Input, V3, World, valley};

fn f(v: Fx) -> f64 {
    v.raw() as f64 / 65536.0
}

fn q(v: f64) -> Fx {
    Fx::from_raw((v * 65536.0) as i32)
}

const DATUM: f64 = bowl::DATUM as f64 / 100.0;

/// The Novice (`None`) or a mover.
fn world(class: Option<Class>) -> World {
    let c = class.unwrap_or(Class::Champion);
    let mut w = World::arrive(
        [c, c],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    if class.is_none() {
        w.players[0].kit = sim::salvage::Carry::novice();
    }
    w.monsters = [None; sim::monster::MAX_MONSTERS];
    w
}

fn put(w: &mut World, x: f64, z: f64, from: f64) {
    let o = w.map_origin();
    let mut pos = V3::new(q(x), q(from), q(z)).sub(o);
    pos.y = w.terrain().ground_under(pos);
    let p = &mut w.players[0];
    p.pos = pos;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.falling_from(pos.y);
}

fn covers(s: &Solid, x: Fx, z: Fx) -> bool {
    s.over(x, z, Fx::ZERO)
}

/// **Round the holes**: what was rock from above is ground at the grass's
/// height, with no seam, lip or second floor; what was open is open.
#[test]
fn the_grass_runs_to_the_pits_own_holes() {
    let land = bowl::land();
    let rims = bowl::rim_boxes(&land);
    let mut pit_roof = layout::lid();
    pit_roof.extend(roof::near());
    pit_roof.extend(roof::infill());
    for s in &pit_roof {
        assert!(s.max.y == Fx::from_int(layout::ROOF_TOP), "{s:?}");
    }
    let w = world(None);
    let terr = w.terrain();
    let holes = bowl::holes();
    // The stones that stand or float on the rim.
    let stones = summit::solids();
    let (mut ground, mut open, mut bad) = (0, 0, Vec::new());
    for (x0, z0, x1, z1) in holes {
        // Every quarter metre, the seams between boxes among them.
        for i in 0..(x1 - x0) * 4 {
            for j in 0..(z1 - z0) * 4 {
                let (x, z) = (
                    Fx::from_int(x0).add(Fx::ratio(i, 4)),
                    Fx::from_int(z0).add(Fx::ratio(j, 4)),
                );
                let rock = rims.iter().chain(&pit_roof).any(|s| covers(s, x, z));
                // A thing that stands on the grass, or floats over the hole.
                let at = V3::new(x, q(DATUM), z);
                if stones
                    .iter()
                    .any(|s| s.over(x, z, Fx::ratio(1, 10)) && f(s.max.y) > DATUM - 3.0)
                    || terr
                        .around(at, Fx::ZERO)
                        .any(|s| s.over(x, z, Fx::ZERO) && f(s.min.y) > DATUM - 0.7)
                {
                    continue;
                }
                let top = terr.ground_under(V3::new(x, q(DATUM + 0.3), z));
                if rock {
                    let grass = f(land.height(x, z)) + DATUM;
                    if (f(top) - grass).abs() > 0.4 {
                        bad.push((f(x), f(z), f(top), grass));
                    }
                    ground += 1;
                } else if f(top) >= 180.0 && f(top) < DATUM - 3.0 {
                    bad.push((f(x), f(z), f(top), -1.0));
                } else {
                    open += 1;
                }
            }
        }
    }
    println!("{ground} points of grass round the holes, {open} open");
    assert!(ground > 10_000 && open > 10_000);
    assert!(
        bad.is_empty(),
        "{}: {:?}",
        bad.len(),
        &bad[..bad.len().min(20)]
    );
}

/// **Nobody standing in the bowl is under its grass or in a rock of the
/// pit's**: every ten metres inside the crest, a body put down stays on the
/// ground.
#[test]
fn a_body_put_down_anywhere_in_the_bowl_stands_on_it() {
    let inside = |x: f64, z: f64| {
        let poly = &bowl::CREST;
        let mut r = false;
        for i in 0..poly.len() {
            let a = (poly[i].0 as f64 / 100.0, poly[i].1 as f64 / 100.0);
            let b = poly[(i + 1) % poly.len()];
            let b = (b.0 as f64 / 100.0, b.1 as f64 / 100.0);
            if (a.1 > z) != (b.1 > z) && x < a.0 + (z - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                r = !r;
            }
        }
        r
    };
    let land = bowl::land();
    let base = world(Some(Class::Champion));
    let holes = bowl::holes();
    let (mut asked, mut bad) = (0, Vec::new());
    for gx in (-600..=700).step_by(10) {
        for gz in (-300..=1100).step_by(10) {
            let (x, z) = (f64::from(gx) + 0.3, f64::from(gz) + 0.3);
            let over_hole = holes.iter().any(|h| {
                x >= f64::from(h.0)
                    && x < f64::from(h.2)
                    && z >= f64::from(h.1)
                    && z < f64::from(h.3)
            });
            // Past the edge a body is set back inside (`tests/bowl_edge.rs`).
            let past = bowl::past_the_edge(V3::new(q(x), Fx::ZERO, q(z))).is_some();
            if over_hole || past || !inside(x, z) {
                continue;
            }
            let grass = DATUM + f(land.height(q(x), q(z)));
            let terr = base.terrain();
            // What a body standing on the grass here would be inside of.
            // The great fall's box stands under the brink's water: a sill no
            // higher than a step (`bowl::BRINK`).
            let inside_of: Vec<_> = terr
                .around(V3::new(q(x), q(grass), q(z)), Fx::ZERO)
                .filter(|s| {
                    // The box round it: a tapered stone is wider at its foot
                    // than `Solid::over` says.
                    let r = sim::tuning::body_radius();
                    let (x, z) = (q(x), q(z));
                    x > s.min.x.sub(r)
                        && x < s.max.x.add(r)
                        && z > s.min.z.sub(r)
                        && z < s.max.z.add(r)
                })
                .filter(|s| f(s.min.y) < grass + 2.0)
                .filter(|s| {
                    if s.material == sim::arena::Material::Water {
                        assert!(f(s.max.y) < grass + 0.4, "{s:?} at {grass}");
                        return false;
                    }
                    f(s.max.y) > grass + 0.35
                })
                .collect();
            if let Some(s) = inside_of.first() {
                // A trunk, a knoll, a thing of the Shelf's: never anything
                // of the pit's come up through the grass.
                assert!(f(s.min.y) > 157.0, "the pit's {s:?} stands in the bowl");
                continue;
            }
            let mut w = base.clone();
            let mut pos = V3::new(q(x), q(grass + 0.3), q(z));
            pos.y = terr.floor_below(pos);
            let p = &mut w.players[0];
            p.pos = pos;
            p.vel = V3::ZERO;
            p.grounded = true;
            p.falling_from(pos.y);
            for _ in 0..10 {
                w.advance([Input::new(0), Input::new(0)]);
            }
            let p = w.players[0].pos.add(w.map_origin());
            let under = f(p.y) - (DATUM + f(land.height(p.x, p.z)));
            let shoved = (f(p.x) - x).hypot(f(p.z) - z);
            asked += 1;
            // A slope slides a body; nothing else moves one far.
            let steep = terr.downhill(pos).is_some();
            // More than a step under it.
            if under < -0.5 || (shoved > 3.0 && !steep) {
                bad.push((gx, gz, under, shoved));
            }
        }
    }
    println!("{asked} places stood on");
    assert!(asked > 5_000, "{asked}");
    assert!(
        bad.is_empty(),
        "{}: {:?}",
        bad.len(),
        &bad[..bad.len().min(30)]
    );
}

/// **Over the new hole's rim and over the fall's**: everybody lands in the pit
/// alive, and no fall takes more than a third of a bar.
#[test]
fn a_body_that_walks_off_a_holes_rim_lands_in_the_pit_alive() {
    // From the grass, toward the middle of the hole.
    let ways: [((f64, f64), (f64, f64)); 5] = [
        ((-20.0, 95.0), (-34.0, 30.0)),
        ((45.0, 30.0), (-34.0, 30.0)),
        ((-45.0, 540.0), (0.0, 540.0)),
        ((45.0, 545.0), (0.0, 545.0)),
        ((5.0, 485.0), (0.0, 540.0)),
    ];
    assert!(rent::open_to_sky(-34, 30) && rent::open_to_sky(0, 540));
    let bodies = std::iter::once(None).chain(MOVERS.into_iter().map(Some));
    for class in bodies {
        for (from, to) in ways {
            let mut w = world(class);
            put(&mut w, from.0, from.1, DATUM + 2.0);
            let full = w.players[0].health;
            let mut down = None;
            for _ in 0..1800 {
                let p = w.players[0].pos.add(w.map_origin());
                let yaw = sim::math::atan2_turns(q(to.1).sub(p.z), q(to.0).sub(p.x)).raw() as u16;
                let keys = if f(p.y) > DATUM - 10.0 { Input::W } else { 0 };
                w.advance([Input::looking_at(keys, yaw, 0), Input::new(0)]);
                let p = &w.players[0];
                let at = p.pos.add(w.map_origin());
                let held = p.grounded || p.ledge.is_some() || f(at.y) < 0.0;
                if f(at.y) < 135.0 && held {
                    down = Some(at);
                    break;
                }
            }
            let p = &w.players[0];
            let at = p.pos.add(w.map_origin());
            let at = down.unwrap_or_else(|| {
                panic!(
                    "{class:?} from {from:?}: never down, at ({:.0}, {:.0}, {:.0})",
                    f(at.x),
                    f(at.y),
                    f(at.z)
                )
            });
            println!(
                "{class:?} from {from:?}: down at ({:.0}, {:.0}, {:.0}), {} of {full}",
                f(at.x),
                f(at.y),
                f(at.z),
                p.health
            );
            assert!(p.health > 0 && full - p.health <= full / 3 + 1);
        }
    }
}

/// **The Shelf's things stand on the grass as they did on the roof's top**:
/// where one has its foot at about 190, the bowl's land is there with it.
#[test]
fn nothing_of_the_shelfs_is_buried_or_floats() {
    let land = bowl::land();
    let (mut stood, mut bad) = (0, Vec::new());
    for (name, part) in sim::shelf::parts() {
        for s in part.solids {
            let foot = f(s.min.y);
            if !(DATUM - 2.0..=DATUM + 0.05).contains(&foot) {
                continue;
            }
            let half = |a: Fx, b: Fx| Fx::from_raw(a.raw() + (b.raw() - a.raw()) / 2);
            let (x, z) = (half(s.min.x, s.max.x), half(s.min.z, s.max.z));
            let grass = DATUM + f(land.height(x, z));
            stood += 1;
            // Floating: the foot over the grass. Buried: the grass over the
            // foot's height at 190 by more than it was.
            if foot - grass > 0.2 || grass - DATUM > 0.2 {
                bad.push((name, f(x), f(z), foot, grass));
            }
        }
    }
    println!("{stood} of the Shelf's stand on the ground");
    assert!(stood > 50);
    assert!(
        bad.is_empty(),
        "{}: {:?}",
        bad.len(),
        &bad[..bad.len().min(20)]
    );
}

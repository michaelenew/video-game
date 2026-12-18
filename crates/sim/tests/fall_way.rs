//! **The way up beside the great fall** (`sim::underfall::spray`), rebuilt as
//! broken rock (2026-12-17, `docs/world/crag5`): three routes from the lake's
//! bed to the top of a crag of three tiers, each a heap of tumbled blocks a
//! tier -- the porch way (up the spill and onto the den's porch, then up the
//! faces), the west flank and the east flank -- every hop jumped by every
//! mover and every hop down jumped back, every walk across a level walked,
//! the den a place a body walks into and out of, and **what a jump off the
//! upper tiers lands on**.
//!
//! Round 4's blind testers asked for "a way up the cliffs" and "the den";
//! this is what answers them, and what holds it: a Novice's numbers (walk
//! 7 m/s, a held jump 4.0 m high and about 6.3 m long) with the margins the
//! plan wanted -- no rise over 3.4 m, no gap over 4.5 m -- and the walk into
//! the den and out of it again, with the real collision.

mod pilot;

use sim::arena::{ArenaId, Solid};
use sim::class::MOVERS;
use sim::underfall::spray::{self, FLOOR, Hop, Ledge};
use sim::{Class, Fx, Input, V3, World, valley};

/// The most boxes the way up may be: the lowest tier's strips and dressing,
/// the middle's and the top's, nine heaps of seven to ten blocks, the foot,
/// the stones. Raised from 130 for the broken crag (2026-12-17): each box is
/// a query only for a body near it (`Terrain` indexes the map in 16 m tiles).
const BOXES: usize = 240;

/// The height of a take-off above which a fall into the lake is death: 44 m
/// over the water's surface (the bed is 3 m under it, `fall_free` is 9 m,
/// a metre past it costs 25 of 1000: 47 m of fall costs 950).
const FATAL: i32 = 4400;

fn world(class: Class) -> World {
    World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn cm(v: Fx) -> i32 {
    (v.raw() as i64 * 100 / 65536) as i32
}

/// The sides of a stand in `x` and `z`, in centimetres.
fn rect(l: &Ledge) -> ((i32, i32), (i32, i32)) {
    (l.x, l.z)
}

/// How far apart two rectangles are on the ground, cm.
fn apart(a: ((i32, i32), (i32, i32)), b: ((i32, i32), (i32, i32))) -> i32 {
    let d = |p: (i32, i32), q: (i32, i32)| (q.0 - p.1).max(p.0 - q.1).max(0) as i64;
    let (dx, dz) = (d(a.0, b.0), d(a.1, b.1));
    (dx * dx + dz * dz).isqrt() as i32
}

#[test]
fn the_way_is_sized_for_the_novice_on_paper() {
    // The tops of the tiers are the 31, 57 and 83 m the silhouette says.
    for (k, over) in [(0, 3100), (1, 5700), (2, 8300)] {
        assert_eq!(spray::tier_top(k) - FLOOR, over, "tier {k}");
    }
    // The foot: three rises of 3.3 m, the first clear of the water (the lake's
    // surface is at y 0), under the porch the den's mouth stands over.
    let foot = spray::foot();
    let mut under = FLOOR;
    for (i, l) in foot.iter().enumerate() {
        assert_eq!(l.top - under, spray::FOOT_RISE, "foot {i}");
        under = l.top;
    }
    assert!(foot[0].top > 0, "the first block is under water");
    let p = spray::porch();
    assert!(p.x.0 <= spray::MOUTH_X.0 && spray::MOUTH_X.1 <= p.x.1);
    assert_eq!(p.top, spray::porch_top());
    assert_eq!(p.top - FLOOR, 990);
}

#[test]
fn there_are_three_routes_and_they_are_three() {
    let routes = spray::routes();
    assert!(routes.len() >= 3);
    for r in &routes {
        assert_eq!(r.hops.len(), r.stands.len() - 1, "{}", r.name);
        // From the bed to the top.
        assert_eq!(
            r.stands[0].top, FLOOR,
            "{} does not start on the bed",
            r.name
        );
        assert_eq!(
            r.stands.last().unwrap().top,
            spray::tier_top(2),
            "{} does not end at the top",
            r.name
        );
    }
    // **Distinct**: no block is on two routes, nor within a metre of another
    // route's; the foots begin twenty metres apart or more.
    for (i, a) in routes.iter().enumerate() {
        for b in &routes[i + 1..] {
            for p in a.stands.iter().filter(|l| !spray::is_pad(l)) {
                for q in b.stands.iter().filter(|l| !spray::is_pad(l)) {
                    // (Another tier's block over the same ground is a floor
                    // above, not the same place.)
                    assert!(
                        (p.top - q.top).abs() >= 1000 || apart(rect(p), rect(q)) >= 100,
                        "{} and {} share ground at {:?} / {:?}",
                        a.name,
                        b.name,
                        rect(p),
                        rect(q)
                    );
                }
            }
            let (s, t) = (&a.stands[0], &b.stands[0]);
            assert!(
                apart(rect(s), rect(t)) >= 2000,
                "{} and {} start together",
                a.name,
                b.name
            );
        }
    }
}

/// The paper rules of every hop: a rise of 3.4 m at the most, a gap of 4.5 m
/// at the most, a block of 3 m by 3 m at least, none in the den's way or off
/// the crag.
#[test]
fn every_hop_is_within_the_novice_on_paper() {
    let (lo, hi) = spray::mouth();
    for r in spray::routes() {
        for (i, pair) in r.stands.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let rise = b.top - a.top;
            let gap = apart(rect(a), rect(b));
            match r.hops[i] {
                Hop::Jump => {
                    assert!(
                        (-1500..=340).contains(&rise),
                        "{}: hop {i}: a rise of {rise}",
                        r.name
                    );
                    assert!(gap <= 450, "{}: hop {i}: a gap of {gap}", r.name);
                }
                Hop::Walk => assert_eq!(rise, 0, "{}: walk {i} is not level", r.name),
            }
        }
        for (i, l) in r.stands.iter().enumerate() {
            assert!(
                l.x.1 - l.x.0 >= 300 && l.z.1 - l.z.0 >= 300,
                "{}: stand {i} is {:?}",
                r.name,
                rect(l)
            );
            if spray::is_pad(l) {
                continue;
            }
            let in_the_way = l.x.1 > lo[0] && l.x.0 < hi[0] && l.z.1 > lo[2] + 50 && l.z.0 < hi[2];
            assert!(
                !in_the_way || l.top > hi[1] + 100,
                "{}: a block in the den's mouth",
                r.name
            );
            assert!(
                l.z.1 <= spray::BACK_Z + 100,
                "{}: stand {i} off the back",
                r.name
            );
        }
    }
}

/// **A heap is a slope of fallen rock, not a stack of columns** (the owner,
/// 2026-12-17: natural terrain needs a natural shape): its boxes are nested,
/// each standing on the one below inside its footprint and stepping in at the
/// meeting end and at the front, so it is widest at the foot; no box is
/// thicker than a box and a half is broad; the treads differ.
#[test]
fn a_heap_is_a_wide_footed_slope() {
    for (i, h) in spray::heaps().iter().enumerate() {
        assert!(h.boxes.len() >= 7, "heap {i}");
        let dims = |b: &Solid| {
            (
                (cm(b.min.x), cm(b.max.x)),
                (cm(b.min.y), cm(b.max.y)),
                (cm(b.min.z), cm(b.max.z)),
            )
        };
        for (k, b) in h.boxes.iter().enumerate() {
            let (x, y, z) = dims(b);
            // Short for its width: never a pillar, never a chimney.
            let thick = y.1 - y.0.max(FLOOR);
            let least = (x.1 - x.0).min(z.1 - z.0);
            assert!(
                thick * 10 <= least * 15,
                "heap {i} box {k}: {} m thick, {} m broad",
                thick / 100,
                least / 100
            );
            assert!(thick <= 440, "heap {i} box {k}: {thick} thick");
            if k == 0 {
                continue;
            }
            // Nested: inside the box below, standing on it.
            let (px, py, pz) = dims(&h.boxes[k - 1]);
            assert!(
                x.0 >= px.0 && x.1 <= px.1,
                "heap {i} box {k} off its base in x"
            );
            assert!(
                z.0 >= pz.0 && z.1 <= pz.1,
                "heap {i} box {k} off its base in z"
            );
            assert!(
                y.0 < py.1 && y.0 >= py.1 - 200,
                "heap {i} box {k} does not stand on it"
            );
            assert!(
                (x.1 - x.0) < (px.1 - px.0) || (z.1 - z.0) < (pz.1 - pz.0),
                "heap {i} box {k} does not narrow"
            );
        }
        // Wide at the foot: the lowest box is longer than the highest by the
        // treads between.
        let long = |b: &Solid| {
            let (x, _, z) = dims(b);
            (x.1 - x.0).max(z.1 - z.0)
        };
        assert!(
            long(&h.boxes[0]) >= long(h.boxes.last().unwrap()) + 1500,
            "heap {i}: not wider at the foot"
        );
        // The treads are not alike, and each is a stand of 3 m by 3 m.
        let sizes: Vec<_> = h
            .stands
            .iter()
            .map(|l| (l.x.1 - l.x.0, l.z.1 - l.z.0))
            .collect();
        for (k, a) in sizes.iter().enumerate() {
            assert!(a.0 >= 300 && a.1 >= 300, "heap {i} tread {k}: {a:?}");
            for b in &sizes[k + 1..] {
                assert!(a != b, "heap {i}: two treads the same");
            }
        }
    }
}

/// **No box of the crag is a tall narrow column** standing from the floor: the
/// dressing (what reads as the face's rock) is a stack of blocks, each as thick
/// as the step it makes, never more than one and a half times as high as it
/// is broad (the back's are, being the one wall seen across the pool, twice).
#[test]
fn nothing_of_the_dressing_is_a_column() {
    for s in spray::cladding() {
        let (w, d) = (cm(s.max.x) - cm(s.min.x), cm(s.max.z) - cm(s.min.z));
        let broad = w.max(d);
        let back = cm(s.min.z) >= spray::BACK_Z - 400;
        let thick = cm(s.max.y) - cm(s.min.y).max(FLOOR);
        let allowed = if back { 20 } else { 15 };
        assert!(
            thick * 10 <= broad * allowed,
            "a box {} m thick and {} m broad at ({}, {})",
            thick / 100,
            broad / 100,
            cm(s.min.x) / 100,
            cm(s.min.z) / 100
        );
    }
}

/// The renderer is told which solids are a heap's blocks: all of them, and
/// none other.
#[test]
fn every_block_of_a_heap_is_known_to_be() {
    let solids = spray::solids();
    for (i, h) in spray::heaps().iter().enumerate() {
        for b in &h.boxes {
            assert_eq!(spray::which_heap(b), Some(i));
            assert!(solids.contains(b), "a heap's box is not on the plan");
        }
    }
    for s in spray::mass().iter().chain(spray::cladding().iter()) {
        assert_eq!(spray::which_heap(s), None);
    }
}

#[test]
fn every_box_is_thick_enough_and_clear_of_the_water() {
    let solids = spray::solids();
    assert!(solids.len() < BOXES, "{} boxes", solids.len());
    for s in &solids {
        let (w, h, d) = (
            cm(s.max.x) - cm(s.min.x),
            cm(s.max.y) - cm(s.min.y),
            cm(s.max.z) - cm(s.min.z),
        );
        assert!(w >= 30 && h >= 30 && d >= 30, "{w} x {h} x {d} cm");
    }
    let (wx, wz) = spray::WATER;
    for s in spray::stones() {
        let top = cm(s.max.y) - FLOOR;
        assert!(top <= spray::STONE_MAX, "a stone {top} cm over the floor");
        assert!(
            cm(s.max.x) < wx.0 || cm(s.min.x) > wx.1 || cm(s.max.z) < wz.0 || cm(s.min.z) > wz.1,
            "a stone in the fall's water"
        );
    }
    assert!(spray::stones().len() >= 12, "no field of stones");
    // Nothing of the way stands in the fall's water either.
    for s in spray::solids() {
        if s.material == sim::arena::Material::Water {
            continue;
        }
        let (a, b) = (cm(s.min.x), cm(s.max.x));
        let (c, d) = (cm(s.min.z), cm(s.max.z));
        let inside = b > wx.0 && a < wx.1 && d > wz.0 && c < wz.1;
        assert!(!inside, "a box in the fall's water: {a}..{b} {c}..{d}");
    }
}

/// The view gap's standing place on the top: the middle of the front way's
/// last pad, where it comes up onto the top (`x`, `z`, cm).
fn view_gap() -> ((i32, i32), (i32, i32)) {
    let l = *spray::routes()[0].stands.last().unwrap();
    let (x, z) = ((l.x.0 + l.x.1) / 2, (l.z.0 + l.z.1) / 2);
    ((x, x), (z, z))
}

/// **A cairn is off the way**: two metres or more from every stand on its own
/// level, and from the view gap's standing place on the top.
#[test]
fn a_cairn_is_off_the_way() {
    let routes = spray::routes();
    for c in spray::cairns().iter() {
        let rc = ((cm(c.min.x), cm(c.max.x)), (cm(c.min.z), cm(c.max.z)));
        let level = cm(c.min.y) + 100;
        for r in &routes {
            for l in r.stands.iter().filter(|l| l.top == level) {
                assert!(
                    apart(rc, rect(l)) >= 200,
                    "the cairn on the level {level} is by a stand of {}",
                    r.name
                );
            }
        }
    }
    let top = *spray::cairns().last().unwrap();
    let gap = view_gap();
    let rc = (
        (cm(top.min.x), cm(top.max.x)),
        (cm(top.min.z), cm(top.max.z)),
    );
    assert!(apart(rc, gap) >= 400, "the top's cairn is in the view gap");
}

#[test]
fn the_stones_are_densest_and_highest_at_the_fall() {
    let stones = spray::stones();
    let (fx, fz) = spray::FOOT_AT;
    let (mut near, mut far) = ((0, 0), (0, 0));
    for s in &stones {
        let (x, z) = (
            (cm(s.min.x) + cm(s.max.x)) / 2,
            (cm(s.min.z) + cm(s.max.z)) / 2,
        );
        let d = (((x - fx) as i64).pow(2) + ((z - fz) as i64).pow(2)).isqrt() as i32;
        let top = cm(s.max.y);
        if d < spray::REACH / 2 {
            near = (near.0 + 1, near.1 + top);
        } else {
            far = (far.0 + 1, far.1 + top);
        }
    }
    assert!(near.0 > 0 && far.0 > 0, "{near:?} {far:?}");
    assert!(
        near.1 / near.0 > far.1 / far.0,
        "no higher at the fall: {near:?} {far:?}"
    );
}

/// The map of the crag's tops, one cell a metre: the highest top over each,
/// the floor where nothing stands.
struct Heights {
    x0: i32,
    z0: i32,
    w: i32,
    h: i32,
    top: Vec<i32>,
}

impl Heights {
    fn of(solids: &[Solid]) -> Heights {
        let (x0, x1, z0, z1) = (-135, -5, 575, 655);
        let (w, h) = (x1 - x0, z1 - z0);
        let mut top = vec![FLOOR; (w * h) as usize];
        for s in solids {
            let (a, b) = (cm(s.min.x), cm(s.max.x));
            let (c, d) = (cm(s.min.z), cm(s.max.z));
            let y = cm(s.max.y);
            for z in c.div_euclid(100).max(z0)..=(d - 1).div_euclid(100).min(z1 - 1) {
                for x in a.div_euclid(100).max(x0)..=(b - 1).div_euclid(100).min(x1 - 1) {
                    let cell = &mut top[((z - z0) * w + (x - x0)) as usize];
                    *cell = (*cell).max(y);
                }
            }
        }
        Heights { x0, z0, w, h, top }
    }

    fn at(&self, x: i32, z: i32) -> i32 {
        if x < self.x0 || z < self.z0 || x >= self.x0 + self.w || z >= self.z0 + self.h {
            FLOOR
        } else {
            self.top[((z - self.z0) * self.w + (x - self.x0)) as usize]
        }
    }
}

/// **No face is a flat plane**: along each tier's front, the lip (where the
/// tier's top begins) is not a straight line, and the wall half way up it
/// is not either -- the faces are broken into blocks standing out by
/// different amounts.
#[test]
fn no_face_is_one_flat_plane() {
    let hm = Heights::of(&spray::solids());
    for k in 0..spray::TIERS {
        let (x0, x1) = spray::tier_x(k);
        let top = spray::tier_top(k);
        let base = if k == 0 {
            FLOOR
        } else {
            spray::tier_top(k - 1)
        };
        let face = spray::tier_face(k);
        let mut lip = Vec::new();
        let mut wall = Vec::new();
        for x in (x0 / 100 + 1)..(x1 / 100 - 1) {
            // The den's mouth is a hole, not a face.
            if k == 0 && (spray::MOUTH_X.0 / 100 - 6..spray::MOUTH_X.1 / 100 + 6).contains(&x) {
                continue;
            }
            let first =
                |level: i32| (face / 100 - 12..face / 100 + 12).find(|&z| hm.at(x, z) >= level);
            if let (Some(a), Some(b)) = (first(top - 60), first(base + (top - base) / 2)) {
                lip.push(a);
                wall.push(b);
            }
        }
        let spread = |v: &[i32]| v.iter().max().unwrap() - v.iter().min().unwrap();
        assert!(spread(&lip) >= 2, "tier {k}: a straight lip ({lip:?})");
        assert!(spread(&wall) >= 3, "tier {k}: a flat wall ({wall:?})");
        let mut runs = 1;
        for w in wall.windows(2) {
            if w[0] != w[1] {
                runs += 1;
            }
        }
        assert!(runs >= 6, "tier {k}: the wall changes only {runs} times");
    }
}

/// **Up**: every mover jumps every hop of every route, and walks each level.
#[test]
fn every_mover_climbs_every_route() {
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for r in spray::routes() {
            for (i, pair) in r.stands.windows(2).enumerate() {
                if let Err(e) = hop(&mut w, &pair[0], &pair[1], r.hops[i]) {
                    failed.push(format!("{}: {}: hop {i}: {e}", class.name(), r.name));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The den's way**: the bed, the foot's block, the spill and the porch,
/// jumped up and back by every mover.
#[test]
fn every_mover_reaches_the_porch_and_gets_back() {
    let r = spray::den_way();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for (i, pair) in r.stands.windows(2).enumerate() {
            if let Err(e) = hop(&mut w, &pair[0], &pair[1], r.hops[i]) {
                failed.push(format!("{}: up {i}: {e}", class.name()));
            }
        }
        for (i, pair) in r.stands.windows(2).enumerate().rev() {
            if let Err(e) = hop(&mut w, &pair[1], &pair[0], r.hops[i]) {
                failed.push(format!("{}: down {i}: {e}", class.name()));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **Down**: every hop back.
#[test]
fn every_mover_gets_back_down_every_route() {
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        for r in spray::routes() {
            for (i, pair) in r.stands.windows(2).enumerate().rev() {
                if let Err(e) = hop(&mut w, &pair[1], &pair[0], r.hops[i]) {
                    failed.push(format!(
                        "{}: {}: back from {}: {e}",
                        class.name(),
                        r.name,
                        i + 1
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A stand as the box a body stands on: the bed's pads are 40 cm under the
/// bed's nominal level (the land there is a few centimetres either side of it).
fn stand_box(l: &Ledge) -> Solid {
    if l.top == FLOOR {
        Ledge {
            top: FLOOR - 40,
            ..*l
        }
        .solid()
    } else {
        l.solid()
    }
}

fn hop(w: &mut World, from: &Ledge, to: &Ledge, how: Hop) -> Result<(), String> {
    let (a, b) = (
        pilot::local(w, stand_box(from)),
        pilot::local(w, stand_box(to)),
    );
    match how {
        Hop::Jump => pilot::jump(w, a, b),
        Hop::Walk => walk(w, &a, &b),
    }
}

/// Walk from the middle of `from`'s top to the middle of `to`'s, straight,
/// at a run, and come to stand on it.
fn walk(w: &mut World, from: &Solid, to: &Solid) -> Result<(), String> {
    let o = w.map_origin();
    let mid = |a: Fx, b: Fx| Fx::from_raw(a.raw() / 2 + b.raw() / 2);
    let start = V3::new(
        mid(from.min.x, from.max.x),
        from.max.y,
        mid(from.min.z, from.max.z),
    );
    let goal = V3::new(mid(to.min.x, to.max.x), to.max.y, mid(to.min.z, to.max.z));
    let aim = sim::math::atan2_turns(goal.z.sub(start.z), goal.x.sub(start.x)).raw() as u16;
    let p = &mut w.players[0];
    p.pos = start;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.facing = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    p.fall_over = start.y;
    p.ledge = sim::state::Ledge::NONE;
    p.health = p.health.max(1000);
    for _ in 0..900 {
        let at = w.players[0].pos;
        let (dx, dz) = (goal.x.sub(at.x), goal.z.sub(at.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(8, 10).raw() {
            return if w.players[0].grounded && (cm(w.players[0].pos.y) - cm(goal.y)).abs() <= 30 {
                Ok(())
            } else {
                Err(format!(
                    "walked to the goal off its level: {:?} grounded {} goal y {}",
                    w.players[0].pos,
                    w.players[0].grounded,
                    cm(goal.y)
                ))
            };
        }
        let here = sim::math::atan2_turns(dz, dx).raw() as u16;
        let _ = aim;
        w.advance([Input::looking_at(Input::W, here, 0), Input::new(0)]);
    }
    let at = w.players[0].pos.add(o);
    Err(format!(
        "never arrived: at ({}, {}, {})",
        cm(at.x),
        cm(at.y),
        cm(at.z)
    ))
}

/// **The den**: stood on the porch, a body walks in to the back of the
/// tunnel, turns and walks out, and stands on the porch again.
#[test]
fn a_body_walks_into_the_den_and_out_of_it() {
    let (lo, hi) = spray::mouth();
    let mid = (lo[0] + hi[0]) / 2;
    for class in MOVERS {
        let mut w = world(class);
        let o = w.map_origin();
        let at = |x: i32, y: i32, z: i32| {
            V3::new(sim::arena::cm(x), sim::arena::cm(y), sim::arena::cm(z)).sub(o)
        };
        let p = &mut w.players[0];
        p.pos = at(mid, lo[1], spray::FACE_Z - 400);
        p.vel = V3::ZERO;
        p.grounded = true;
        // North is +z: look along it.
        let north = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
        let south = sim::math::atan2_turns(Fx::ONE.neg(), Fx::ZERO).raw() as u16;
        let mut deepest = 0;
        for _ in 0..180 {
            w.advance([Input::looking_at(Input::W, north, 0), Input::new(0)]);
            deepest = deepest.max(cm(w.players[0].pos.z.add(o.z)));
        }
        assert!(
            deepest >= hi[2] - 300,
            "{}: walked in only to z {deepest} cm (the end is {})",
            class.name(),
            hi[2]
        );
        assert!(
            cm(w.players[0].pos.y.add(o.y)) >= lo[1] - 20,
            "{}: fell out of the tunnel",
            class.name()
        );
        for _ in 0..240 {
            w.advance([Input::looking_at(Input::W, south, 0), Input::new(0)]);
        }
        let z = cm(w.players[0].pos.z.add(o.z));
        assert!(
            z < spray::FACE_Z,
            "{}: still in the den at z {z}",
            class.name()
        );
    }
}

/// The den is as wide as ever (8 m), 7 m high and 18 m deep.
#[test]
fn the_den_is_eight_by_seven_by_eighteen() {
    let (lo, hi) = spray::mouth();
    assert_eq!(hi[0] - lo[0], 800);
    assert_eq!(hi[1] - lo[1], 700);
    assert_eq!(hi[2] - lo[2], 1800);
}

/// The tunnel is open: nothing but the ground it stands on is in the volume
/// the mouth leads through.
#[test]
fn nothing_stands_in_the_tunnel() {
    let (lo, hi) = spray::mouth();
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let m = |v: i32| sim::arena::cm(v);
    let (a, b) = (
        V3::new(m(lo[0] + spray::CORBEL.0 + 100), m(lo[1] + 5), m(lo[2])).sub(o),
        V3::new(
            m(hi[0] - spray::CORBEL.0 - 100),
            m(hi[1] - spray::CORBEL.1),
            m(hi[2]),
        )
        .sub(o),
    );
    for s in t.near(a, b) {
        let inside = s.min.x.raw() < b.x.raw()
            && s.max.x.raw() > a.x.raw()
            && s.min.y.raw() < b.y.raw()
            && s.max.y.raw() > a.y.raw()
            && s.min.z.raw() < b.z.raw()
            && s.max.z.raw() > a.z.raw();
        assert!(!inside, "a box stands in the den: {s:?}");
    }
}

/// **The top says "next is there"**: from the highest tier's top, at the view
/// gap, a clear line to the middle of the fall's hole in the lid, and to its
/// near edge.
#[test]
fn the_top_of_the_crag_looks_into_the_hole_in_the_lid() {
    let w = world(MOVERS[0]);
    let t = w.terrain();
    let o = w.map_origin();
    let m = |v: i32| sim::arena::cm(v);
    let top = spray::tier_top(2);
    let gap = view_gap();
    let from = V3::new(m(gap.0.0), m(top + 170), m(gap.1.0)).sub(o);
    for (x, z, y) in [(-20, 540, 13000), (0, 520, 13000), (-10, 575, 12900)] {
        let to = V3::new(m(x * 100), m(y), m(z * 100)).sub(o);
        let mut blocked = None;
        for i in 0..=100 {
            let p = V3::new(
                from.x.add(to.x.sub(from.x).mul(Fx::ratio(i, 100))),
                from.y.add(to.y.sub(from.y).mul(Fx::ratio(i, 100))),
                from.z.add(to.z.sub(from.z).mul(Fx::ratio(i, 100))),
            );
            let q = V3::new(m(10), m(10), m(10));
            for s in t.near(p.sub(q), p.add(q)) {
                let inside = p.x.raw() > s.min.x.raw()
                    && p.x.raw() < s.max.x.raw()
                    && p.y.raw() > s.min.y.raw()
                    && p.y.raw() < s.max.y.raw()
                    && p.z.raw() > s.min.z.raw()
                    && p.z.raw() < s.max.z.raw();
                if inside {
                    blocked = Some((i, s.min, s.max));
                }
            }
        }
        assert!(
            blocked.is_none(),
            "the line to ({x}, {z}) is blocked: {blocked:?}"
        );
    }
}

/// **The dive**: a body that runs off an edge of the middle or top tier, or a
/// block of a heap above the lowest tier, jumps (held, with and without a
/// dodge in the air at either of two moments) in any of eight directions,
/// and comes down. From over [`FATAL`] it must come down on rock -- on a
/// lower tier, the dressing, a heap -- and not in the lake; from under it
/// (the lowest tier's lip, 31 m: about 550 of 1000) a body lives, and may.
/// The edges are every third metre-cell of the crag over [`FATAL`] with a
/// drop of 6 m or more beside it.
#[test]
fn a_dive_off_the_upper_tiers_lands_on_rock() {
    let hm = Heights::of(&spray::solids());
    // From over 44 m the fall into the lake is death (`fall_free` 9 m, 25 a
    // metre past it, health 1000: 49 m kills, and 3 m of water to the bed);
    // under it, as from the lowest tier's lip, a body lives.
    let upper = FATAL;
    let mut edges = Vec::new();
    for z in hm.z0..hm.z0 + hm.h {
        for x in hm.x0..hm.x0 + hm.w {
            let t = hm.at(x, z);
            if t < upper {
                continue;
            }
            let drop = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(dx, dz)| hm.at(x + dx, z + dz) < t - 600);
            if drop && (x * 7 + z * 3).rem_euclid(3) == 0 {
                edges.push((x, z, t));
            }
        }
    }
    assert!(edges.len() > 40, "{} edges", edges.len());
    let dirs: [(i32, i32); 8] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let mut lake = Vec::new();
    let mut by_place: std::collections::BTreeMap<(i32, i32, i32), u32> = Default::default();
    let mut runs = 0;
    for class in MOVERS {
        let mut w = world(class);
        for &(x, z, t) in &edges {
            for &(dx, dz) in &dirs {
                // Outward only: two metres on is lower.
                if hm.at(x + 2 * dx, z + 2 * dz) >= t - 300 {
                    continue;
                }
                for dodge_at in [None, Some(5), Some(25)] {
                    runs += 1;
                    if let Some(end) = dive(&mut w, (x, z, t), (dx, dz), dodge_at) {
                        *by_place
                            .entry((x.div_euclid(10), z.div_euclid(10), t / 1000))
                            .or_default() += 1;
                        lake.push(format!(
                            "{}: ({x}, {z}) at {} m, direction ({dx}, {dz}), dodge {dodge_at:?}: \
                             in the lake at ({}, {})",
                            class.name(),
                            t / 100,
                            cm(end.x) / 100,
                            cm(end.z) / 100
                        ));
                    }
                }
            }
        }
    }
    println!("{runs} dives, {} in the lake", lake.len());
    let by_class = |c: &str| lake.iter().filter(|l| l.starts_with(c)).count();
    println!("  by class: Champion {}", by_class("Champion"));
    for ((x, z, t), n) in &by_place {
        println!(
            "  lake from x {}..{} z {}..{} at {}0 m: {n}",
            x * 10,
            x * 10 + 10,
            z * 10,
            z * 10 + 10,
            t
        );
    }
    assert!(
        lake.is_empty(),
        "{} of {runs} dives reached the lake:\n{}",
        lake.len(),
        lake.iter().take(25).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// One dive: from the cell `(x, z)` at height `t` (cm), running and jumping
/// along `d`; `Some(where)` if it came down in the lake.
fn dive(
    w: &mut World,
    (x, z, t): (i32, i32, i32),
    d: (i32, i32),
    dodge_at: Option<u32>,
) -> Option<V3> {
    let o = w.map_origin();
    let at = V3::new(
        sim::arena::cm(x * 100 + 50),
        sim::arena::cm(t),
        sim::arena::cm(z * 100 + 50),
    )
    .sub(o);
    let p = &mut w.players[0];
    p.pos = at;
    p.vel = V3::ZERO;
    p.grounded = true;
    p.fall_over = at.y;
    p.ledge = sim::state::Ledge::NONE;
    p.health = 1000;
    let aim = sim::math::atan2_turns(Fx::from_int(d.1), Fx::from_int(d.0)).raw() as u16;
    let mut air = 0;
    for f in 0..300 {
        let mut bits = Input::W | Input::SPACE;
        if dodge_at == Some(air) {
            bits |= Input::SHIFT;
        }
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
        let end = w.players[0].pos.add(o);
        if !w.players[0].grounded {
            air += 1;
        }
        let low = cm(end.y) < -250;
        if low || (f > 3 && air > 3 && w.players[0].grounded) {
            return if cm(end.y) < 100 { Some(end) } else { None };
        }
    }
    None
}

/// **The stops for `camcheck`**, one line a route (metres; the height is the
/// stand's top and two metres, to look down from, so a stop is the stand and
/// not the roof over it): run
/// `cargo test --release -p sim --test fall_way -- --ignored --nocapture
/// camcheck_stops`, then
/// `cargo run --release -p view --example camcheck -- underfall "<a line>"`.
///
/// **Where on a tread a stop is**: the camera's arm is about four metres and
/// a tread is 3 to 4 long, so a body turning round on the middle of one has a
/// riser within the arm's reach at one end and the drop to the tread below at
/// the other, and every turn pulls the camera in and lets it out again (1.5 to
/// 1.8 % of the frames on the west and front ways, over the bar of 1 %). A
/// person who has just jumped up onto a tread is at its low end, near the
/// edge, with the whole of the tread behind: **the stops are 15 % of the way
/// along each tread from its low end**, and in the middle of its depth. The
/// `mid` lines are the middles, kept to show the difference.
#[test]
#[ignore = "prints the camcheck stop lists"]
fn camcheck_stops() {
    for (name, along) in [("landing", 15), ("mid", 50)] {
        for r in 0..3 {
            let mut stops: Vec<String> = Vec::new();
            let metres =
                |x: f32, z: f32, top: i32| format!("{x:.1},{z:.1},{:.1}", top as f32 / 100.0 + 2.0);
            for h in &spray::heaps()[r * 3..r * 3 + 3] {
                let mid = |l: &Ledge| {
                    metres(
                        (l.x.0 + l.x.1) as f32 / 200.0,
                        (l.z.0 + l.z.1) as f32 / 200.0,
                        l.top,
                    )
                };
                stops.push(mid(&h.entry));
                for l in &h.stands {
                    // Along the tread from its low end; across it, the middle.
                    let at = |a: i32, b: i32| {
                        let f = along as f32 / 100.0;
                        (if h.spec.dir > 0 {
                            a as f32 + (b - a) as f32 * f
                        } else {
                            b as f32 - (b - a) as f32 * f
                        }) / 100.0
                    };
                    let mid_of = |a: i32, b: i32| (a + b) as f32 / 200.0;
                    let (x, z) = match h.spec.face.side {
                        spray::Side::Front => (at(l.x.0, l.x.1), mid_of(l.z.0, l.z.1)),
                        _ => (mid_of(l.x.0, l.x.1), at(l.z.0, l.z.1)),
                    };
                    stops.push(metres(x, z, l.top));
                }
                stops.push(mid(&h.exit));
            }
            println!("ROUTE {r} {name}: {}", stops.join("; "));
        }
    }
}

/// **The boxes of the way up**, for looking at (and how many there are):
/// `cargo test --release -p sim --test fall_way -- --ignored --nocapture the_boxes`.
#[test]
#[ignore = "prints the heaps' boxes and the box counts"]
fn the_boxes() {
    for (i, h) in spray::heaps().iter().enumerate() {
        for (k, b) in h.boxes.iter().enumerate() {
            println!(
                "heap {i} box {k}: x {}..{} y {}..{} z {}..{}",
                cm(b.min.x),
                cm(b.max.x),
                cm(b.min.y),
                cm(b.max.y),
                cm(b.min.z),
                cm(b.max.z)
            );
        }
    }
    for b in spray::aprons() {
        println!(
            "apron: x {}..{} z {}..{} top {}",
            cm(b.min.x),
            cm(b.max.x),
            cm(b.min.z),
            cm(b.max.z),
            cm(b.max.y)
        );
    }
    println!(
        "BOXES mass {} cladding {} aprons {} blocks {} talus {} cairns {} rim {} stones {} total {}",
        spray::mass().len(),
        spray::cladding().len(),
        spray::aprons().len(),
        spray::blocks().len(),
        spray::talus().len(),
        spray::cairns().len(),
        spray::rim().len(),
        spray::stones().len(),
        spray::solids().len()
    );
}

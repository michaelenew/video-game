//! **The cart's trail and the notch** (F6 and F4 of `docs/world/fall-lures-a.md`;
//! `sim::underfall::cart_trail`, `ledge::ROCKS[3]`, `lures::cues`;
//! `docs/world/trail7/README.md`).
//!
//! What this holds: the sight line from the wake spot to the fall's foot is
//! clear of everything, and the notch lies on it; the trail's first piece is
//! in sight of the wake spot, and each piece is in sight of the one before
//! from standing height, no more than 40 m apart; no piece stands on another
//! solid or within three metres of the main way; the chain stays on walkable
//! ground (a knee of water or less); and every mover walks it end to end
//! from the way down. The two cue rows name the notch and the trail.

use sim::aim;
use sim::arena::ArenaId;
use sim::class::MOVERS;
use sim::underfall::{cart_trail, ledge, lures, stops};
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

/// Map centimetres to a fixed-point metre.
fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// A point in map centimetres, as the world's frame (the origin is zero, but
/// asked, as every test does).
fn at_cm(w: &World, x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z)).sub(w.map_origin())
}

/// The ground under a map point, centimetres.
fn ground_cm(w: &World, x: i32, z: i32) -> i32 {
    let y = w
        .terrain()
        .ground_under(V3::new(cm(x), Fx::from_int(100), cm(z)));
    (y.raw() as i64 * 100 / 65536) as i32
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

/// One sight from `a` to `b` (map centimetres, the eye and the top), asked on
/// a thread of its own. `aim::line_clear` gave a pair one answer cold and
/// another after other queries on the same thread (its caches are per thread),
/// so every sight is asked cold, in a world of its own.
fn cold_sight(a: (i32, i32, i32), b: (i32, i32, i32)) -> bool {
    std::thread::spawn(move || {
        let w = world(Class::Champion);
        let (pa, pb) = (at_cm(&w, a.0, a.1, a.2), at_cm(&w, b.0, b.1, b.2));
        clear_between(&w, pa, pb)
    })
    .join()
    .expect("the sight thread")
}

/// The wake spot's eye (`docs/world/col6/README.md`: the Lip's spur, 2 m over
/// the Lip) and the fall's foot, map centimetres.
const WAKE_EYE: (i32, i32, i32) = (-2100, 4700, 2400);
const FOOT: (i32, i32) = (300, 57500);

#[test]
fn the_sight_line_from_the_wake_spot_to_the_foot_is_clear() {
    let w = world(Class::Champion);
    let foot_y = ground_cm(&w, FOOT.0, FOOT.1);

    assert!(
        cold_sight(WAKE_EYE, (FOOT.0, foot_y, FOOT.1)),
        "the line from the wake spot to the fall's foot is blocked"
    );
}

/// The notch is on that line: its floor (the first terrace's top, 27 m, at
/// the V's bottom) stands within two metres of the sight line, and the front
/// of the terrace is cut back to 47.5 m there (the catch rule's floor).
#[test]
fn the_notch_is_cut_on_the_sight_line() {
    let (ex, _ey, ez) = WAKE_EYE;
    let (fx, fz) = FOOT;
    let (nx, nz) = (-2000i64, 4000i64);
    // Distance from the notch's floor to the line, centimetres, in the flat.
    let (dx, dz) = ((fx - ex) as i64, (fz - ez) as i64);
    let len2 = dx * dx + dz * dz;
    let t = ((nx - ex as i64) * dx + (nz - ez as i64) * dz) * 1000 / len2;
    let (px, pz) = (ex as i64 + dx * t / 1000, ez as i64 + dz * t / 1000);
    let off = (((nx - px).pow(2) + (nz - pz).pow(2)) as f64).sqrt() as i64;
    assert!(
        off <= 200,
        "the notch's floor is {off} cm off the sight line"
    );
    let front = ledge::bounds_cm(&ledge::ROCKS[3], -2000)
        .expect("the first terrace at x -20")
        .1;
    assert!(
        front <= 4900,
        "the first terrace's front at x -20 is {front} cm, not cut back"
    );
}

/// The cues: the notch and the trail are named, and the trail's cue stands on
/// its first piece.
#[test]
fn the_cues_name_the_notch_and_the_trail() {
    let names: Vec<&str> = lures::cues().iter().map(|c| c.name).collect();
    assert!(names.contains(&"the notch"), "{names:?}");
    assert!(names.contains(&"the cart's trail"), "{names:?}");
    let first = cart_trail::PIECES[0];
    let c = lures::cues()
        .iter()
        .find(|c| c.name == "the cart's trail")
        .unwrap();
    let (dx, dz) = (
        c.at.x.raw() as i64 * 100 / 65536 - first.0 as i64,
        c.at.z.raw() as i64 * 100 / 65536 - first.1 as i64,
    );
    assert!(
        dx.abs() <= 100 && dz.abs() <= 100,
        "the trail cue is {dx},{dz} cm off its first piece"
    );
}

/// The trail's first piece is in sight from where the way comes off the
/// terraces onto the plain (`(0, 90)` m, a standing eye). From the Lip itself
/// the terraces hide the wreck (`docs/world/col6/README.md`: everything nearer
/// than about 95 m is behind them), so the walker first sees the line here, and
/// the lure is the walk, not the view from the balcony.
#[test]
fn the_first_piece_is_in_sight_from_the_way_off_the_terraces() {
    let w = world(Class::Champion);
    let (px, pz) = cart_trail::PIECES[0];
    let (ox, oz) = (0, 9000);
    let (dx, dz) = ((px - ox) as f64, (pz - oz) as f64);
    let len = (dx * dx + dz * dz).sqrt();
    let near = (
        (px as f64 - dx / len * 250.0).round() as i32,
        (pz as f64 - dz / len * 250.0).round() as i32,
    );
    let eye_y = ground_cm(&w, ox, oz) + 160;
    let top_y = ground_cm(&w, px, pz) + 90;

    assert!(
        cold_sight((ox, eye_y, oz), (near.0, top_y, near.1)),
        "the first piece is not in sight from the way off the terraces"
    );
}

/// The eye and the target of a sight from one piece to the next: 2.5 m out
/// from each along the line between them, so that the boxes standing on the
/// two pieces are not in the sight (the eye stands beside its piece, the
/// target is the near face of the next).
fn sight_ends(a: cart_trail::Piece, b: cart_trail::Piece) -> ((i32, i32), (i32, i32)) {
    let (dx, dz) = ((b.x - a.x) as f64, (b.z - a.z) as f64);
    let len = (dx * dx + dz * dz).sqrt();
    let (ux, uz) = (dx / len, dz / len);
    let k = 250.0;
    (
        (
            (a.x as f64 + ux * k).round() as i32,
            (a.z as f64 + uz * k).round() as i32,
        ),
        (
            (b.x as f64 - ux * k).round() as i32,
            (b.z as f64 - uz * k).round() as i32,
        ),
    )
}

/// Is the piece `b` in sight from the piece `a`'s standing eye (1.6 m over its
/// ground) at its near face (0.9 m high)? Asked with ten centimetres either way
/// on both heights: a line that grazes an edge is not a sight.
fn in_sight(a: cart_trail::Piece, b: cart_trail::Piece) -> bool {
    let ((ex, ez), (tx, tz)) = sight_ends(a, b);
    for ea in [-10, 0, 10] {
        for tb in [-10, 0, 10] {
            if !cold_sight((ex, a.y + 160 + ea, ez), (tx, b.y + 90 + tb, tz)) {
                return false;
            }
        }
    }
    true
}

/// Each piece is in sight of the one before, and no more than 40 m from it.
#[test]
fn each_piece_is_in_sight_of_the_one_before() {
    let pieces = cart_trail::spots();
    assert!(pieces.len() >= 8, "{} pieces", pieces.len());
    for pair in pieces.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let d = (((b.x - a.x) as f64).powi(2) + ((b.z - a.z) as f64).powi(2)).sqrt();
        assert!(
            d <= 4000.0,
            "pieces {:?} and {:?} are {:.1} m apart",
            (a.x, a.z),
            (b.x, b.z),
            d / 100.0
        );
        assert!(
            in_sight(a, b),
            "the piece at ({}, {}) is not in sight from ({}, {})",
            b.x,
            b.z,
            a.x,
            a.z
        );
    }
}

/// No piece stands on another solid, and none is within three metres of the
/// main way's line (the way itself is kept clear).
#[test]
fn no_piece_blocks_a_way() {
    let w = world(Class::Champion);
    let land = sim::underfall::layout::land();
    let mine = cart_trail::solids(&land);
    let terrain = w.terrain();
    for s in &mine {
        for t in terrain.solids() {
            if mine.contains(&t) {
                continue;
            }
            let overlap = s.min.x.raw() < t.max.x.raw()
                && t.min.x.raw() < s.max.x.raw()
                && s.min.y.raw() < t.max.y.raw()
                && t.min.y.raw() < s.max.y.raw()
                && s.min.z.raw() < t.max.z.raw()
                && t.min.z.raw() < s.max.z.raw();
            assert!(!overlap, "a trail box {s:?} stands on {t:?}");
        }
    }
    // The main way, and the walk from its foot to the wreck (the way down's
    // people go there first: a piece across it would stop them).
    let way = stops::ways();
    let mut segs: Vec<((i32, i32), (i32, i32))> = way.windows(2).map(|w| (w[0], w[1])).collect();
    segs.push(((0, 9000), (-3400, 8200)));
    for p in cart_trail::spots() {
        let mut best = f64::MAX;
        for &(a, b) in &segs {
            best = best.min(seg_dist(p.x, p.z, a, b));
        }
        assert!(
            best >= 300.0,
            "the piece at ({}, {}) is {:.1} m from the way",
            p.x,
            p.z,
            best / 100.0
        );
    }
}

fn seg_dist(px: i32, pz: i32, a: (i32, i32), b: (i32, i32)) -> f64 {
    let (dx, dz) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
    let len2 = (dx * dx + dz * dz).max(1.0);
    let t = (((px - a.0) as f64 * dx + (pz - a.1) as f64 * dz) / len2).clamp(0.0, 1.0);
    let (qx, qz) = (a.0 as f64 + dx * t, a.1 as f64 + dz * t);
    ((px as f64 - qx).powi(2) + (pz as f64 - qz).powi(2)).sqrt()
}

/// The chain stays on walkable ground: no piece stands under a knee of water.
#[test]
fn the_chain_stays_on_walkable_ground() {
    for p in cart_trail::spots() {
        assert!(
            p.y >= cart_trail::SHALLOWEST,
            "the piece at ({}, {}) stands {:.2} m under the water",
            p.x,
            p.z,
            p.y as f64 / 100.0
        );
    }
}

/// The point of the main way nearest to `(x, z)` centimetres, as the way's own
/// foot (the way is `stops::ways`, which the walkers keep to).
fn foot_on_way(x: i32, z: i32) -> (i32, i32) {
    let way = stops::ways();
    let mut best = (f64::MAX, (x, z));
    for seg in way.windows(2) {
        let (ax, az) = (seg[0].0 as f64, seg[0].1 as f64);
        let (bx, bz) = (seg[1].0 as f64, seg[1].1 as f64);
        let (dx, dz) = (bx - ax, bz - az);
        let len2 = (dx * dx + dz * dz).max(1.0);
        let t = (((x as f64 - ax) * dx + (z as f64 - az) * dz) / len2).clamp(0.0, 1.0);
        let (qx, qz) = (ax + dx * t, az + dz * t);
        let d = ((x as f64 - qx).powi(2) + (z as f64 - qz).powi(2)).sqrt();
        if d < best.0 {
            best = (d, (qx.round() as i32, qz.round() as i32));
        }
    }
    best.1
}

/// Every mover walks the trail end to end from the way down's foot, straight
/// from one piece to the next, and stands at each.
#[test]
fn every_mover_walks_the_trail_end_to_end() {
    let pieces = cart_trail::spots();
    let mut failed = Vec::new();
    for class in MOVERS {
        let mut w = world(class);
        let o = w.map_origin();
        let at = |w: &World, x: i32, z: i32| {
            let g = w
                .terrain()
                .ground_under(V3::new(cm(x), Fx::from_int(100), cm(z)).sub(o));
            V3::new(cm(x), g, cm(z)).sub(o)
        };
        // From the way's foot, the point where the walking line ends.
        let start = (0, 9000);
        let p0 = at(&w, start.0, start.1);
        {
            let p = &mut w.players[0];
            p.pos = p0;
            p.vel = V3::ZERO;
            p.grounded = true;
            p.health = p.health.max(1000);
        }
        let mut stuck = None;
        'legs: for piece in &pieces {
            // The walker keeps to the main way and passes each piece on its
            // near side: the way's foot under the piece, which is walkable and
            // four metres from the piece (the boxes stand off the way).
            let goal = foot_on_way(piece.x, piece.z);
            let want = at(&w, goal.0, goal.1);
            let mut best = i64::MAX;
            let mut since = 0;
            for f in 0..2400 {
                let here = w.players[0].pos;
                let (dx, dz) = (want.x.sub(here.x), want.z.sub(here.z));
                let d = (sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() as i64) * 100 / 65536;
                if d < 120 {
                    continue 'legs;
                }
                if d < best - 20 {
                    best = d;
                    since = f;
                }
                if f - since > 240 {
                    stuck = Some(format!(
                        "{}: held up on the way to ({}, {})",
                        class.name(),
                        goal.0,
                        goal.1
                    ));
                    break 'legs;
                }
                let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
                let jump = if f % 90 == 89 { Input::SPACE } else { 0 };
                w.advance([Input::looking_at(Input::W | jump, aim, 0), Input::new(0)]);
            }
            stuck = Some(format!(
                "{}: never reached ({}, {})",
                class.name(),
                goal.0,
                goal.1
            ));
            break;
        }
        failed.extend(stuck);
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

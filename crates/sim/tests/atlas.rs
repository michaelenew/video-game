//! **The atlas** (`sim::atlas`, `docs/design/atlas.md`): many places on one
//! map, and the tiles that let a query read only what is near it.
//!
//! What the tiles promise is that they never miss anything: a query over a
//! box gets every box that overlaps it, in map order, each once. What the
//! valley's layout promises is that no two places sit on each other and every
//! doorway is cut. Walking through the doorways is `tests/valley.rs`.

use sim::arena::{ArenaId, Material, Solid, Terrain};
use sim::atlas::{self, Atlas, Plan};
use sim::{Fx, V3};

/// A small deterministic stream of numbers, for scattering boxes.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below as u64) as i32
    }
}

fn overlaps(s: &Solid, lo: (Fx, Fx), hi: (Fx, Fx)) -> bool {
    s.min.x.raw() <= hi.0.raw()
        && s.max.x.raw() >= lo.0.raw()
        && s.min.z.raw() <= hi.1.raw()
        && s.max.z.raw() >= lo.1.raw()
}

/// Everything a query should find, by walking every box.
fn brute(atlas: &Atlas, lo: (Fx, Fx), hi: (Fx, Fx)) -> Vec<u32> {
    (0..atlas.solids.len() as u32)
        .filter(|&i| overlaps(&atlas.solids[i as usize], lo, hi))
        .collect()
}

/// A map of a thousand boxes scattered over a square kilometre and a half,
/// some long, some tiny, some on tile lines -- and no places at all.
fn scattered(n: usize) -> Atlas {
    let mut dice = Dice(0x5EED_CAFE);
    let mut extras = Vec::with_capacity(n);
    for _ in 0..n {
        let (x, z) = (dice.roll(1200) - 600, dice.roll(1200) - 600);
        let long = dice.roll(10) == 0;
        let (w, d) = (1 + dice.roll(if long { 90 } else { 6 }), 1 + dice.roll(6));
        let h = 1 + dice.roll(8);
        extras.push(Solid::cm(
            [x * 100, 0, z * 100],
            [(x + w) * 100, h * 100, (z + d) * 100],
            Material::Rock,
        ));
    }
    Atlas::compose(&Plan {
        extras,
        void: Fx::from_int(-100),
        ..Plan::default()
    })
}

#[test]
fn a_query_finds_every_box_that_overlaps_it_in_order_and_once() {
    let atlas = scattered(1000);
    let mut dice = Dice(42);
    for _ in 0..2000 {
        let (x, z) = (dice.roll(1300) - 650, dice.roll(1300) - 650);
        let (w, d) = (dice.roll(40), dice.roll(40));
        let lo = (Fx::from_int(x), Fx::from_int(z));
        let hi = (Fx::from_int(x + w), Fx::from_int(z + d));
        let found: Vec<u32> = atlas.near(lo, hi).collect();
        assert!(
            found.windows(2).all(|p| p[0] < p[1]),
            "out of order, or twice: {found:?}"
        );
        for i in brute(&atlas, lo, hi) {
            assert!(
                found.contains(&i),
                "box {i} overlaps ({lo:?}, {hi:?}) and the tiles missed it"
            );
        }
    }
}

/// **A query is handed what overlaps it, not what shares a tile with it**
/// (2026-12-21): a tile under a great tree holds hundreds of boxes, a body's
/// query overlaps a handful, and reading the rest to turn them away was most
/// of a frame at the tree's foot (`tests/budget.rs`). So the answer is
/// exactly the boxes that overlap -- in x and z, and in height when it is
/// asked -- and, asked so, only those that hold the camera off.
#[test]
fn a_query_is_handed_exactly_what_overlaps_it() {
    let atlas = scattered(1000);
    let mut dice = Dice(0xA11CE);
    for _ in 0..2000 {
        let (x, z) = (dice.roll(1300) - 650, dice.roll(1300) - 650);
        let (w, d) = (dice.roll(40), dice.roll(40));
        let lo = (Fx::from_int(x), Fx::from_int(z));
        let hi = (Fx::from_int(x + w), Fx::from_int(z + d));
        let found: Vec<u32> = atlas.near(lo, hi).collect();
        assert_eq!(found, brute(&atlas, lo, hi), "({lo:?}, {hi:?})");
        // And within a height: the boxes' tops are one to eight metres.
        let (y0, y1) = (dice.roll(9), dice.roll(9));
        let (y0, y1) = (Fx::from_int(y0.min(y1)), Fx::from_int(y0.max(y1)));
        let found: Vec<u32> = atlas.near_between(lo, hi, (y0, y1)).collect();
        let want: Vec<u32> = brute(&atlas, lo, hi)
            .into_iter()
            .filter(|&i| {
                let s = &atlas.solids[i as usize];
                s.min.y.raw() <= y1.raw() && s.max.y.raw() >= y0.raw()
            })
            .collect();
        assert_eq!(found, want, "({lo:?}, {hi:?}) between {y0:?} and {y1:?}");
        let held: Vec<u32> = atlas.near_between(lo, hi, (y0, y1)).held().collect();
        let want: Vec<u32> = want
            .into_iter()
            .filter(|&i| atlas.holds_the_camera(i as usize))
            .collect();
        assert_eq!(held, want, "held, ({lo:?}, {hi:?})");
    }
}

#[test]
fn a_query_wider_than_the_tiles_it_may_merge_still_finds_everything() {
    let atlas = scattered(300);
    let lo = (Fx::from_int(-700), Fx::from_int(-700));
    let hi = (Fx::from_int(700), Fx::from_int(700));
    let found: Vec<u32> = atlas.near(lo, hi).collect();
    assert_eq!(found, brute(&atlas, lo, hi));
}

/// **The cost of a query is what is near it, not how big the map is.** A map
/// a hundred times larger answers a body-sized question by reading as many
/// boxes as a small one does.
#[test]
fn a_bigger_map_costs_a_query_nothing_more() {
    let small = scattered(1000);
    let read = |atlas: &Atlas| {
        let mut dice = Dice(7);
        let mut total = 0;
        for _ in 0..1000 {
            let (x, z) = (dice.roll(1000) - 500, dice.roll(1000) - 500);
            let at = (Fx::from_int(x), Fx::from_int(z));
            total += atlas
                .near(at, (at.0.add(Fx::ONE), at.1.add(Fx::ONE)))
                .count();
        }
        total
    };
    // The same density, ten times as far each way: a hundred thousand boxes.
    let mut dice = Dice(0x5EED_CAFE);
    let mut extras = Vec::with_capacity(100_000);
    for _ in 0..100_000 {
        let (x, z) = (dice.roll(12_000) - 6000, dice.roll(12_000) - 6000);
        let (w, d) = (1 + dice.roll(6), 1 + dice.roll(6));
        extras.push(Solid::cm(
            [x * 100, 0, z * 100],
            [(x + w) * 100, 300, (z + d) * 100],
            Material::Rock,
        ));
    }
    let big = Atlas::compose(&Plan {
        extras,
        void: Fx::from_int(-100),
        ..Plan::default()
    });
    let (a, b) = (read(&small), read(&big));
    assert!(
        b <= a * 2,
        "a body-sized query read {b} boxes on the big map and {a} on the small one"
    );
}

#[test]
fn a_doorway_cuts_what_it_passes_through_and_leaves_the_rest() {
    let wall = Solid::cm([0, 0, -1000], [100, 500, 1000], Material::Rock);
    let atlas = Atlas::compose(&Plan {
        extras: vec![wall],
        carves: vec![Solid::cm(
            [-100, 50, -200],
            [200, 300, 200],
            Material::Ground,
        )],
        void: Fx::from_int(-100),
        ..Plan::default()
    });
    // Either side of the door, the sill under it and the lintel over it.
    assert_eq!(atlas.solids.len(), 4);
    let inside = V3::new(Fx::ratio(1, 2), Fx::from_int(1), Fx::ZERO);
    for s in &atlas.solids {
        let holds = inside.x.raw() > s.min.x.raw()
            && inside.x.raw() < s.max.x.raw()
            && inside.y.raw() > s.min.y.raw()
            && inside.y.raw() < s.max.y.raw()
            && inside.z.raw() > s.min.z.raw()
            && inside.z.raw() < s.max.z.raw();
        assert!(!holds, "the doorway is still solid: {s:?}");
    }
    // And the pieces add up to the wall less the hole.
    let volume = |s: &Solid| {
        let d = s.max.sub(s.min);
        (d.x.raw() as i128) * (d.y.raw() as i128) * (d.z.raw() as i128)
    };
    let hole = Solid::cm([0, 50, -200], [100, 300, 200], Material::Ground);
    assert_eq!(
        atlas.solids.iter().map(volume).sum::<i128>(),
        volume(&wall) - volume(&hole)
    );
}

#[test]
fn no_two_places_of_the_valley_sit_on_each_other() {
    // Rooms and the town sit in clearings inside the reaches' wide bounds,
    // and are first on the map, so a point on one is on it. What must not
    // overlap is two rooms, or two reaches.
    // A range (`valley::ranges`) is the land like a reach, and sits inside
    // one as a room does: it must not overlap a room or another range.
    let atlas = atlas::valley();
    assert!(atlas.places.len() >= 18, "{} places", atlas.places.len());
    // A place stacked over others (the roost, high over the town's south
    // wall) overlaps them in plan by being stacked.
    let range = |p: &atlas::Placed| sim::valley::ranges::of(p.arena).is_some();
    for (i, p) in atlas
        .places
        .iter()
        .enumerate()
        .filter(|(_, p)| p.band.is_none())
    {
        for q in atlas.places[i + 1..].iter().filter(|q| {
            if q.band.is_some() {
                false
            } else if range(p) || range(q) {
                // A range must not be in a room; in a place that keeps its
                // own floor and is no room -- the High Plane, the Deep -- it
                // stands as it does in a reach.
                let room = |a: &atlas::Placed| {
                    matches!(
                        sim::valley::place(a.arena).map(|p| p.kind),
                        Some(sim::valley::Kind::Room(_))
                    ) && !range(a)
                };
                room(p) || room(q) || (range(p) && range(q))
            } else {
                q.pad == p.pad
            }
        }) {
            let x = p.lo.0.raw() < q.hi.0.raw() && q.lo.0.raw() < p.hi.0.raw();
            let z = p.lo.1.raw() < q.hi.1.raw() && q.lo.1.raw() < p.hi.1.raw();
            assert!(
                !(x && z),
                "{} and {} overlap on the map",
                p.get().name,
                q.get().name
            );
        }
    }
}

#[test]
fn every_seam_with_a_door_is_on_the_map_and_every_place_is_reached() {
    let atlas = atlas::valley();
    for place in sim::valley::all() {
        assert!(
            atlas.placed(place.arena).is_some(),
            "{} is a place of the valley and not on its map",
            place.arena.get().name
        );
    }
    // A pass between every two reaches next to each other, and a door into
    // every room.
    assert_eq!(
        atlas.doors.len(),
        sim::valley::layout::PASSES.len() + sim::valley::layout::ROOMS.len()
    );
    for d in &atlas.doors {
        for (id, k) in [d.a, d.b] {
            assert!(
                sim::valley::place(id).and_then(|p| p.seam(k)).is_some(),
                "a door through a seam {} has not got",
                id.get().name
            );
        }
    }
}

/// More than an arena alone may have, by far: the cap was per table, and the
/// valley is one map.
#[test]
fn the_valley_is_one_map_of_more_boxes_than_an_arena_may_hold() {
    let atlas = atlas::valley();
    assert!(atlas.solids.len() > 8 * sim::arena::MAX_SOLIDS);
    // And still only a handful in any one tile: what a body's query reads.
    // Not twenty-four since 2026-10-15: a tower and a tree two hundred
    // metres tall stack their stones and limbs into the tiles under them --
    // the Spire's column about eighty, a grown giant's trunk about two
    // hundred, an Elder's crown, thick to its middle, the most. A query reads
    // them all and turns away all but the few at its height on their first
    // comparison; `tests/budget.rs` stands at the foot of both and holds the
    // frame. Not 256 since 2026-10-16: a limb's boards are cut a riser of
    // 36 cm apart, so walking along one never stops on a lip, and a crown
    // has more of them.
    assert!(
        atlas.busiest_tile() <= 320,
        "a tile holds {} boxes",
        atlas.busiest_tile()
    );
}

/// The terrain on a map answers in the place's own coordinates: the floor of
/// the Bank, asked from the Mouth's, is twenty metres up and a reach along.
#[test]
fn a_neighbour_is_ground_in_this_place_s_coordinates() {
    let atlas = atlas::valley();
    let mouth = Terrain::placed(atlas, ArenaId::MOUTH.get());
    let bank = Terrain::placed(atlas, ArenaId::BANK.get());
    let d = atlas
        .placed(ArenaId::BANK)
        .unwrap()
        .at
        .sub(atlas.placed(ArenaId::MOUTH).unwrap().at);
    for (x, z) in [(-60, 10), (-20, -15), (40, 0), (70, 18)] {
        let at = V3::new(Fx::from_int(x), Fx::from_int(60), Fx::from_int(z));
        assert_eq!(
            mouth.ground_under(at.add(d)),
            bank.ground_under(at).add(d.y),
            "the Bank's ground at ({x}, {z}) is somewhere else from the Mouth"
        );
    }
}

/// **A map too wide for the numbers is refused as it is built**, not found
/// out in the middle of a frame when a sum saturates.
#[test]
#[should_panic(expected = "wider than")]
fn a_map_too_wide_for_fixed_point_is_refused() {
    let far = atlas::MAX_SPAN_M * 100 + 100_000;
    Atlas::compose(&Plan {
        extras: vec![
            Solid::cm([0, 0, 0], [100, 100, 100], Material::Rock),
            Solid::cm([far, 0, 0], [far + 100, 100, 100], Material::Rock),
        ],
        void: Fx::from_int(-100),
        ..Plan::default()
    });
}

/// **A ceiling is looked for among what could be one**: `seen_above` hands
/// back every solid `seen_around` does whose underside is over the height --
/// nothing the ceiling search would have used is turned away -- and no more
/// than those whose top is over it. Read at the foot of the Great Tree, where
/// the tiles hold the trunk's whole stack.
#[test]
fn a_ceiling_is_looked_for_among_everything_that_could_be_one() {
    let atlas = atlas::valley();
    let wood = Terrain::placed(atlas, ArenaId::WOOD.get());
    let mut dice = Dice(0xCE11);
    for _ in 0..400 {
        // Round the foot of the tree and out across the Wood.
        let at = V3::new(
            Fx::from_int(dice.roll(120) - 60),
            Fx::ZERO,
            Fx::from_int(dice.roll(120) - 60),
        );
        let above = Fx::from_int(dice.roll(30));
        let key = |s: &Solid| (s.min.x.raw(), s.min.y.raw(), s.min.z.raw(), s.max.y.raw());
        let all: Vec<_> = wood
            .seen_around(at, Fx::from_int(16))
            .map(|s| key(&s))
            .collect();
        let above_it: Vec<_> = wood
            .seen_above(at, Fx::from_int(16), above)
            .map(|s| key(&s))
            .collect();
        for k in &all {
            if k.1 > above.raw() {
                assert!(
                    above_it.contains(k),
                    "a ceiling at {at:?} over {above:?} was turned away"
                );
            }
        }
        for k in &above_it {
            assert!(
                all.contains(k),
                "{k:?} is not one the camera is held off by"
            );
            assert!(k.3 >= above.raw(), "{k:?} is wholly below {above:?}");
        }
    }
}

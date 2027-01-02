//! One map, two lands (`atlas::Upper`): a ground at 30 m over a ground at
//! nought, with a hole in the upper one. A small map made here; no real
//! place's coordinates.
//!
//! The one place on it is put at the map's own zero so that a place's
//! coordinates are the map's, and everything asked about is 200 m east of it.

use sim::DT;
use sim::V3;
use sim::aim;
use sim::arena::{Material, Solid, Terrain, proving_ground};
use sim::atlas::{Atlas, Hole, Holes, Plan, PlanPlace, Upper};
use sim::fixed::Fx;
use sim::valley::land::{Land, Pad, Way, at};

fn m(v: i32) -> Fx {
    Fx::from_int(v)
}

/// Tenths of a metre.
fn d(v: i32) -> Fx {
    Fx::ratio(v, 10)
}

fn v(x: Fx, y: Fx, z: Fx) -> V3 {
    V3::new(x, y, z)
}

/// Level ground at `y` from x 100 to 300 and z -30 to 30.
fn level(y: i32) -> Pad {
    Pad {
        lo: (m(100), m(-30)),
        hi: (m(300), m(30)),
        y: m(y),
        rim: None,
        door: (m(100), m(0)),
        ledge: false,
        bank: sim::valley::land::BANK,
    }
}

/// A lake at (x, z) metres, its bed two metres under `surface`.
fn lake(x: i32, z: i32, surface: i32) -> Way {
    let bed = (surface - 2) * 100;
    Way {
        points: vec![
            at((x - 2) * 100, z * 100, bed, 600),
            at((x + 2) * 100, z * 100, bed, 600),
        ],
        path: false,
        water: Some(200),
    }
}

const UPPER: i32 = 30;
const ABOVE: i32 = 20;

/// The hole is x 190..210, z -10..10. With `rim`, boxes two metres thick line
/// it from the dividing height to the land's own.
fn map(rim: bool) -> Terrain {
    let mut extras = Vec::new();
    if rim {
        let strip = |x0: i32, x1: i32, z0: i32, z1: i32| {
            Solid::new(v(m(x0), m(ABOVE), m(z0)), v(m(x1), m(UPPER), m(z1)))
        };
        extras = vec![
            strip(190, 192, -10, 10),
            strip(208, 210, -10, 10),
            strip(192, 208, -10, -8),
            strip(192, 208, 8, 10),
        ];
    }
    // A block standing on the upper land, well off the hole.
    extras.push(Solid::new(
        v(m(160), m(UPPER), m(5)),
        v(m(172), m(UPPER + 3), m(17)),
    ));
    let plan = Plan {
        places: vec![PlanPlace {
            arena: proving_ground::ARENA.id,
            at: V3::ZERO,
            apron: Fx::ZERO,
            pad: false,
            band: None,
        }],
        land: Some(Land::new(&[lake(240, 60, 0)], vec![level(0)])),
        upper: Some(Upper {
            // Written at nought and put up.
            land: Land::new(&[lake(240, -60, 0)], vec![level(0)]),
            at: m(UPPER),
            above: m(ABOVE),
            floor: Material::Grass,
            holes: Holes::new(vec![Hole {
                lo: (m(190), m(-10)),
                hi: (m(210), m(10)),
            }]),
        }),
        extras,
        void: m(-100),
        ..Plan::default()
    };
    let atlas: &'static Atlas = Box::leak(Box::new(Atlas::compose(&plan)));
    let ground = Terrain::placed(atlas, &proving_ground::ARENA);
    assert_eq!(ground.origin(), V3::ZERO);
    ground
}

fn near(a: Fx, b: Fx) -> bool {
    a.sub(b).abs().raw() <= Fx::ratio(1, 20).raw()
}

/// A body walking: gravity, a flat velocity, and the simulation's own resolve.
struct Body {
    pos: V3,
    vel: V3,
    grounded: bool,
}

impl Body {
    fn standing(x: i32, y: i32) -> Body {
        Body {
            pos: v(m(x), m(y), m(0)),
            vel: V3::ZERO,
            grounded: true,
        }
    }

    fn step(&mut self, ground: &Terrain, east: Fx) {
        self.vel.x = east;
        self.vel.y = self.vel.y.sub(m(30).mul(DT));
        let to = self.pos.add(self.vel.scale(DT));
        let r = ground.resolve_a_step(to, self.vel, self.grounded);
        (self.pos, self.vel, self.grounded) = (r.pos, r.vel, r.grounded);
    }
}

#[test]
fn a_body_stands_on_each_land() {
    let g = map(true);
    for y in [0, UPPER] {
        let mut body = Body::standing(150, y);
        for _ in 0..60 {
            body.step(&g, Fx::ZERO);
        }
        assert!(body.grounded, "not standing at {y}");
        assert!(near(body.pos.y, m(y)), "at {y}: {}", body.pos.y.to_int());
        assert!(near(g.ground_under(body.pos), m(y)));
    }
    let (low, high) = (v(m(150), m(0), m(0)), v(m(150), m(UPPER), m(0)));
    assert!(near(g.relief_at(high), m(UPPER)));
    assert!(near(g.relief_at(low), m(0)));
    assert_eq!(g.floor_at(high), Material::Grass);
    assert_ne!(g.floor_at(low), Material::Grass);
    // The dividing height itself is the upper land's; a hair under it is not.
    let at_above = v(m(150), m(ABOVE), m(0));
    assert!(near(g.relief_at(at_above), m(UPPER)));
    let under = v(m(150), m(ABOVE).sub(Fx::from_raw(1)), m(0));
    assert!(near(g.relief_at(under), m(0)));
    // A box standing on the upper land is not a ceiling for being up there.
    let block = Solid::new(v(m(150), m(UPPER), m(0)), v(m(151), m(UPPER + 1), m(1)));
    assert!(!g.hangs(&block));
}

#[test]
fn over_the_rim_of_the_hole_and_down_to_the_lower_land() {
    let g = map(true);
    let mut body = Body::standing(185, UPPER);
    let mut on_the_box = false;
    let mut fell_through = false;
    for _ in 0..240 {
        let before = body.pos;
        // Walk east until well out over the drop, then stand still and fall.
        let east = if body.pos.x < m(195) { m(5) } else { Fx::ZERO };
        body.step(&g, east);
        // Never moved further in a frame than a fall from here could take it.
        assert!(
            body.pos.y.sub(before.y).abs() < m(1),
            "snapped from {} to {} at x {}",
            before.y.to_int(),
            body.pos.y.to_int(),
            body.pos.x.to_int()
        );
        if body.pos.x > d(1905) && body.pos.x < d(1915) {
            on_the_box |= body.grounded && near(body.pos.y, m(UPPER));
        }
        if body.pos.x < m(192) {
            assert!(near(body.pos.y, m(UPPER)), "left the rim early");
        }
        fell_through |= body.pos.y < m(ABOVE) && !body.grounded;
    }
    assert!(on_the_box, "never stood on the rim's box");
    assert!(fell_through);
    assert!(body.grounded && near(body.pos.y, m(0)), "did not land");
}

/// The rim is crossed both ways: off its boxes is back onto the land.
#[test]
fn back_off_the_rim_onto_the_upper_land() {
    let g = map(true);
    let mut body = Body::standing(191, UPPER);
    for _ in 0..90 {
        body.step(&g, m(-5));
        assert!(near(body.pos.y, m(UPPER)));
    }
    assert!(body.pos.x < m(186), "stopped at x {}", body.pos.x.to_int());
}

/// Falling down the hole and pushing out of it, below the upper land, with no
/// box in the way: the body stays in the hole. It is not lifted onto the land.
#[test]
fn a_body_falling_down_the_hole_is_not_lifted_out_of_it() {
    let g = map(false);
    let mut body = Body {
        pos: v(d(2095), m(27), m(0)),
        vel: V3::ZERO,
        grounded: false,
    };
    for _ in 0..180 {
        let before = body.pos;
        body.step(&g, m(5));
        assert!(body.pos.y <= before.y, "lifted to {}", body.pos.y.to_int());
        if body.pos.y > m(ABOVE) {
            assert!(body.pos.x < m(210), "into the rock under the land");
        }
    }
    assert!(body.grounded && near(body.pos.y, m(0)));
}

#[test]
fn the_slope_at_the_rim_is_flat() {
    let g = map(true);
    // A quarter metre short of the hole's west edge, and of its east.
    for x in [d(1898), d(2101)] {
        let p = v(x, m(UPPER), m(0));
        assert_eq!(g.downhill(p), None, "a cliff at the rim");
        assert_eq!(g.grade(p).0, Fx::ZERO);
        assert!(near(g.relief_at(p), m(UPPER)));
    }
    // And in the hole's column, above the dividing height, the lower land.
    let in_it = v(d(1901), m(UPPER), m(0));
    assert!(near(g.relief_at(in_it), m(0)));
    assert_eq!(g.downhill(in_it), None);
}

#[test]
fn a_ray_meets_the_land_it_is_over() {
    let g = map(true);
    let reach = m(50);
    let hit = |from: V3, dir: V3| {
        aim::floor_on_line(from, dir.normalized(), reach, &g)
            .map(|t| from.add(dir.normalized().scale(t)))
    };
    // From above, onto the upper land.
    let h = hit(v(m(150), m(36), m(0)), v(m(1), m(-1), m(0))).expect("the upper land");
    assert!(near(h.y, m(UPPER)), "met at {}", h.y.to_int());
    // From above, down the hole: the lower floor.
    let h = hit(v(m(200), m(36), m(0)), v(d(1), m(-1), m(0))).expect("the lower floor");
    assert!(near(h.y, m(0)), "met at {}", h.y.to_int());
    // From below, up through both heights: nothing.
    assert_eq!(hit(v(m(150), m(5), m(0)), v(m(1), m(1), m(0))), None);
    // From below, down: the lower floor.
    let h = hit(v(m(150), m(5), m(0)), v(m(1), m(-1), m(0))).expect("the lower floor");
    assert!(near(h.y, m(0)));
}

#[test]
fn water_is_answered_only_from_its_own_side() {
    let g = map(true);
    let top = |y: i32| v(m(240), m(y), m(-60));
    let bottom = |y: i32| v(m(240), m(y), m(60));
    let upper = g.water_surface_at(top(UPPER)).expect("the upper lake");
    assert!(near(upper, m(UPPER)), "surface at {}", upper.to_int());
    assert!(g.water_depth_at(top(UPPER)).is_some_and(|d| d > m(1)));
    assert_eq!(g.floor_at(top(UPPER)), Material::Water);
    assert_eq!(g.water_surface_at(top(0)), None);
    assert_eq!(g.water_depth_at(top(0)), None);
    let lower = g.water_surface_at(bottom(0)).expect("the lower lake");
    assert!(near(lower, m(0)), "surface at {}", lower.to_int());
    assert!(g.water_depth_at(bottom(0)).is_some_and(|d| d > m(1)));
    assert_eq!(g.water_surface_at(bottom(UPPER)), None);
    assert_eq!(g.water_depth_at(bottom(UPPER)), None);
}

/// **Where a creature that lives up there asks for its ground**
/// (`breed::Place::upper`): a point the upper land answers from, and none in a
/// hole of it.
#[test]
fn the_upper_land_is_found_from_x_and_z_alone() {
    use sim::breed::place::Place;
    let ground = map(true);
    let on = Place::upper(&ground, m(150), m(0)).expect("an upper land");
    assert!(near(Place::floor(&ground, on), m(UPPER)));
    let lake = Place::upper(&ground, m(240), m(-60)).expect("its lake");
    assert!(Place::water(&ground, lake).is_some());
    assert!(Place::upper(&ground, m(200), m(0)).is_none());
}

/// Many strips answer as one by one they would, wherever they lie.
#[test]
fn a_hole_of_many_strips_is_every_one_of_them() {
    let strips: Vec<Hole> = (0..45)
        .map(|k| Hole {
            lo: (m(k * 37 % 50 - 20), m(k * 2)),
            hi: (m(k * 37 % 50 + k % 7), m(k * 2 + 1)),
        })
        .collect();
    let holes = Holes::new(strips.clone());
    for x in -30..70 {
        for z in -5..95 {
            let (x, z) = (d(x * 10 + 3), d(z * 10 + 5));
            let one = strips
                .iter()
                .any(|h| x >= h.lo.0 && x < h.hi.0 && z >= h.lo.1 && z < h.hi.1);
            assert_eq!(holes.holds(x, z), one, "{x:?} {z:?}");
        }
    }
}

/// **What stands on the upper land is over the head of whoever is under it**,
/// and the rim of a hole, which comes up out of the rock, is ground to whoever
/// is above.
#[test]
fn a_box_is_ground_or_overhead_by_where_it_is_asked_from() {
    let g = map(true);
    // The block: from the pit, not the floor; from beside it, its top.
    let block = |y: Fx| v(m(161), y, m(6));
    assert!(near(g.ground_under(block(m(0))), m(0)));
    assert!(near(g.floor_below(block(m(15))), m(0)));
    assert_eq!(g.ceiling_over(m(161), m(6), m(2)), Some(m(UPPER)));
    assert!(near(g.ground_under(block(m(UPPER))), m(UPPER + 3)));
    assert!(near(g.floor_below(block(m(UPPER + 5))), m(UPPER + 3)));
    // The rim: ground from above, and a ceiling from the pit.
    let rim = |y: Fx| v(m(191), y, m(0));
    assert!(near(g.floor_below(rim(m(UPPER))), m(UPPER)));
    assert!(near(g.ground_under(rim(m(UPPER))), m(UPPER)));
    assert!(near(g.floor_below(rim(m(1))), m(0)));
    assert!(near(g.ground_under(rim(m(1))), m(0)));
    assert_eq!(g.ceiling_over(m(191), m(0), m(2)), Some(m(ABOVE)));
}

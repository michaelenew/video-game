//! **Steep water is seen and not swum** (`water::too_steep`). A small made
//! land; no real place's coordinates. One way of water runs east, three
//! metres deep: a level pool with its surface at nought (x 220 to 240), a
//! fall of 30 m over 50 (240 to 290, 42 degrees at the middle) and a level
//! pool at the top (290 to 310). Nothing holds the ground up, so it is the
//! lowest of what is near: the lower pool's bank cuts under the fall, gently
//! near the pool and then as a wall up to the top. The top pool's level
//! sheet reaches out over the fall to about x 270.

use sim::DT;
use sim::V3;
use sim::arena::{Material, Terrain, proving_ground};
use sim::atlas::{Atlas, Plan, PlanPlace};
use sim::class::Class;
use sim::fixed::Fx;
use sim::state::Player;
use sim::tuning as t;
use sim::valley::land::{Land, Way, at};
use sim::water;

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

fn map() -> Terrain {
    let pools = Way {
        points: vec![
            at(22000, 0, -300, 600),
            at(24000, 0, -300, 600),
            at(29000, 0, 2700, 600),
            at(31000, 0, 2700, 600),
        ],
        path: false,
        water: Some(300),
    };
    let plan = Plan {
        places: vec![PlanPlace {
            arena: proving_ground::ARENA.id,
            at: V3::ZERO,
            apron: Fx::ZERO,
            pad: false,
            band: None,
        }],
        land: Some(Land::new(&[pools], Vec::new())),
        void: m(-100),
        ..Plan::default()
    };
    let atlas: &'static Atlas = Box::leak(Box::new(Atlas::compose(&plan)));
    let ground = Terrain::placed(atlas, &proving_ground::ARENA);
    assert_eq!(ground.origin(), V3::ZERO);
    ground
}

/// A fighter under gravity, walked or swum at a flat speed: the simulation's
/// own resolve, then the water's hold on it.
struct Body(Player);

impl Body {
    fn at(x: Fx, y: Fx) -> Body {
        let mut p = Player::new(Class::Champion);
        p.pos = v(x, y, Fx::ZERO);
        p.vel = V3::ZERO;
        p.grounded = false;
        Body(p)
    }

    /// One frame; whether it swims at the end of it.
    fn step(&mut self, g: &Terrain, east: Fx) -> bool {
        let p = &mut self.0;
        p.vel.x = east;
        p.vel.y = p.vel.y.sub(m(30).mul(DT));
        let to = p.pos.add(p.vel.scale(DT));
        let r = g.resolve_a_step(to, p.vel, p.grounded);
        (p.pos, p.vel, p.grounded) = (r.pos, r.vel, r.grounded);
        water::buoy(p, g);
        water::afloat(p, g)
    }
}

/// Is `x` where the fall's surface is plainly steeper than 30 degrees?
fn on_the_fall(x: Fx) -> bool {
    x > d(2525) && x < d(2775)
}

#[test]
fn the_fall_is_water_to_see_and_nothing_to_be_in() {
    let g = map();
    let mid = v(m(264), m(8), m(0));
    let surface = g.water_surface_at(mid).expect("water drawn on the fall");
    assert!(surface.sub(m(14)).abs() < d(5), "{}", surface.to_int());
    assert_eq!(g.floor_at(mid), Material::Water);
    assert_eq!(g.swim_surface_at(mid), None);
    assert_eq!(g.water_depth_at(mid), None);
    assert!(water::wet(&g, mid).is_none());
    assert!(water::column(&g, mid).is_none());
    assert_eq!(water::fire_at(&g, mid), Fx::ONE);
    let mut p = Body::at(mid.x, mid.y).0;
    assert!(!water::afloat(&p, &g));
    assert!(water::wading(&p, &g).is_none());
    assert!(!water::buoy(&mut p, &g));
    assert_eq!(p.pos, mid);
    // A shot along it under the surface loses nothing to it, and one that
    // crosses the surface still splashes.
    let along = v(m(266), m(8), m(0));
    assert_eq!(water::under(&g, mid, along), Fx::ZERO);
    let over = v(mid.x, m(20), mid.z);
    // Where the top pool's level sheet hangs out over the fall, too.
    let sheet = v(m(274), m(29), m(0));
    assert_eq!(g.water_surface_at(sheet), Some(m(30)));
    assert_eq!(g.swim_surface_at(sheet), None);
    assert!(water::crossing(&g, over, mid).is_some());
}

#[test]
fn level_water_above_and_below_is_swum_as_before() {
    let g = map();
    for (x, surface) in [(230, 0), (300, 30)] {
        let mut body = Body::at(m(x), m(surface - 1));
        let mut swam = false;
        for _ in 0..180 {
            swam = body.step(&g, Fx::ZERO);
        }
        assert!(swam, "not swimming at {x}");
        let line = m(surface).sub(t::water_float());
        assert!(
            body.0.pos.y.sub(line).abs() < d(1),
            "held off its line at {x}"
        );
        assert!(water::wet(&g, body.0.pos).is_some_and(|w| w.depth > m(2)));
    }
}

#[test]
fn a_body_dropped_on_the_fall_ends_at_its_foot() {
    let g = map();
    let mut body = Body::at(m(274), m(33));
    for frame in 0..900 {
        let swims = body.step(&g, Fx::ZERO);
        assert!(!swims || !on_the_fall(body.0.pos.x), "swam on it, {frame}");
    }
    let p = body.0.pos;
    assert!(p.x < m(270), "stayed up at x {}", p.x.to_f32_for_render());
    assert!(p.y < m(8), "stayed up at y {}", p.y.to_f32_for_render());
}

#[test]
fn nobody_swims_up_it() {
    let g = map();
    let mut body = Body::at(m(230), m(-1));
    let (mut far, mut high) = (Fx::ZERO, m(-100));
    for _ in 0..1800 {
        body.step(&g, m(3));
        far = far.max(body.0.pos.x);
        high = high.max(body.0.pos.y);
    }
    assert!(far < m(276), "got to x {}", far.to_f32_for_render());
    assert!(high < m(12), "got to y {}", high.to_f32_for_render());
}

#[test]
fn the_join_is_crossed_once_each_way() {
    let g = map();
    let mut body = Body::at(m(230), m(-1));
    for _ in 0..60 {
        body.step(&g, Fx::ZERO);
    }
    // In, out, and standing there: the times it changes.
    let mut was = true;
    let mut changes = |body: &mut Body, east: i32, frames: u32| {
        let mut n = 0;
        for _ in 0..frames {
            let swims = body.step(&g, m(east));
            n += u32::from(swims != was);
            was = swims;
        }
        (n, was)
    };
    assert_eq!(changes(&mut body, 3, 600), (1, false), "going up to it");
    assert_eq!(changes(&mut body, 0, 300), (0, false), "standing on it");
    assert_eq!(changes(&mut body, -3, 600), (1, true), "coming back");
    assert_eq!(changes(&mut body, 0, 300), (0, true), "floating");
}

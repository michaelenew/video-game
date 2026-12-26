//! **A mound is raised land, from the height function** (`valley::land::Mound`,
//! 2026-12-18): ground added to whatever the land would be, so every question
//! about the ground -- `Land::height`, `Atlas::relief_at`, the terrain's
//! slope, the renderer's mesh (`game::land::area_mesh` draws
//! `Atlas::relief_at`, vertex by vertex) -- has it with no change of its own.
//! What is asked: it adds exactly its smoothstep, nothing past its radius, in
//! every cell of the index it reaches; it has no crease at its edge or its top;
//! its steepest flank is the stated `1.5 * height / radius`; and the atlas's
//! floor is the land's height on it, which is what the mesh is.

use sim::Fx;
use sim::arena::ArenaId;
use sim::atlas::{Atlas, Plan, PlanPlace};
use sim::math::V3;
use sim::valley::land::{Land, Mound, Way, at, mound};

fn way() -> Vec<Way> {
    vec![Way {
        points: vec![at(-30000, 0, -300, 30000), at(30000, 0, -300, 30000)],
        path: false,
        water: Some(70),
    }]
}

const M: Mound = mound(1234, -777, 9000, 6300);
const SECOND: Mound = mound(-4000, 2500, 5000, 2000);

fn fx(m: f64) -> Fx {
    Fx::from_raw((m * 65536.0).round() as i32)
}

/// The raise by `f64`, for the mound's own formula.
fn expect(m: &Mound, x: f64, z: f64) -> f64 {
    let (cx, cz, r) = (
        m.x as f64 / 100.0,
        m.z as f64 / 100.0,
        m.radius as f64 / 100.0,
    );
    let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
    if d >= r {
        return 0.0;
    }
    let t = 1.0 - d / r;
    m.height as f64 / 100.0 * t * t * (3.0 - 2.0 * t)
}

#[test]
fn it_adds_exactly_its_smoothstep_and_nothing_past_its_radius() {
    let bare = Land::new(&way(), Vec::new());
    let land = Land::raised(&way(), Vec::new(), &[M, SECOND]);
    let mut inside = 0;
    for i in -180..=180 {
        for j in -150..=150 {
            let (x, z) = (i as f64 * 0.5 + 12.34, j as f64 * 0.5 - 7.77);
            let (b, h) = (bare.height(fx(x), fx(z)), land.height(fx(x), fx(z)));
            let want = expect(&M, x, z) + expect(&SECOND, x, z);
            if want == 0.0 {
                assert_eq!(b.raw(), h.raw(), "bare ground moved at {x},{z}");
            } else {
                inside += 1;
                let got = h.sub(b).raw() as f64 / 65536.0;
                assert!((got - want).abs() < 0.01, "{x},{z}: {got} against {want}");
            }
        }
    }
    assert!(inside > 5000, "{inside}");
}

#[test]
fn a_query_at_the_edge_of_a_wide_mound_finds_it_in_every_cell() {
    // A ring just inside the radius, round the whole of it: it crosses every
    // fine cell of the index the edge runs through.
    let bare = Land::new(&way(), Vec::new());
    let land = Land::raised(&way(), Vec::new(), &[M]);
    for k in 0..720 {
        let a = k as f64 * std::f64::consts::TAU / 720.0;
        let r = 89.0;
        let (x, z) = (12.34 + r * a.cos(), -7.77 + r * a.sin());
        let got = land
            .height(fx(x), fx(z))
            .sub(bare.height(fx(x), fx(z)))
            .raw() as f64
            / 65536.0;
        let want = expect(&M, x, z);
        assert!(
            want > 0.001 && (got - want).abs() < 0.01,
            "{x},{z}: {got} against {want}"
        );
    }
}

#[test]
fn no_crease_at_the_edge_or_the_top_and_the_steepest_is_stated() {
    let bare = Land::new(&way(), Vec::new());
    let land = Land::raised(&way(), Vec::new(), &[M]);
    let (cx, cz) = (12.34, -7.77);
    let (mut steepest, mut at_edge, mut at_top) = (0.0f64, 0.0f64, 0.0f64);
    // Along a line out from the middle, the mound's own gradient.
    let g = |x: f64, z: f64| {
        let h = |x: f64, z: f64| {
            land.height(fx(x), fx(z))
                .sub(bare.height(fx(x), fx(z)))
                .raw() as f64
                / 65536.0
        };
        (h(x + 0.5, z) - h(x - 0.5, z)).abs()
    };
    for i in 0..=900 {
        let x = cx + i as f64 * 0.1;
        let s = g(x, cz);
        steepest = steepest.max(s);
        if x < cx + 0.6 {
            at_top = at_top.max(s);
        }
        if x > cx + 89.0 - 0.6 && x < cx + 89.0 + 0.6 {
            at_edge = at_edge.max(s);
        }
    }
    let stated = M.steepest().raw() as f64 / 65536.0;
    println!("steepest {steepest:.3} stated {stated:.3}, top {at_top:.4}, edge {at_edge:.4}");
    assert!((stated - 1.5 * 63.0 / 90.0).abs() < 0.01);
    assert!(
        (steepest - stated).abs() < 0.03,
        "{steepest} against {stated}"
    );
    // A crease would be a step in the slope of the stated size or half of it;
    // across a metre either side a smooth edge or top reads a few hundredths.
    assert!(
        at_top < 0.04 && at_edge < 0.08,
        "a crease: {at_top} {at_edge}"
    );
}

#[test]
fn the_atlas_floor_is_the_land_and_what_the_mesh_draws() {
    let land = Land::raised(&way(), Vec::new(), &[M, SECOND]);
    let mut plan = Plan::default();
    plan.places.push(PlanPlace {
        arena: ArenaId::UNDERFALL,
        at: V3::ZERO,
        apron: Fx::ZERO,
        pad: false,
        band: None,
    });
    plan.land = Some(land.clone());
    let atlas = Atlas::compose(&plan);
    // The mesh draws `f32(relief_at)` at its vertices, a metre apart on a
    // near tile (`game::land::area_mesh`): the same numbers, exactly.
    for i in -60..=60 {
        for j in -60..=60 {
            let (x, z) = (fx(i as f64 * 1.0 + 12.0), fx(j as f64 * 1.0 - 8.0));
            assert_eq!(
                atlas.relief_at(sim::atlas::lower_land(x, z)).raw(),
                land.height(x, z).raw()
            );
            let drawn = atlas
                .relief_at(sim::atlas::lower_land(x, z))
                .to_f32_for_render();
            let sim = land.height(x, z).raw() as f32 / 65536.0;
            assert!((drawn - sim).abs() < 1e-4, "{drawn} against {sim}");
        }
    }
    // And it is a hill there: the middle is above the shoulder, above the bed.
    let top = atlas
        .relief_at(sim::atlas::lower_land(fx(12.34), fx(-7.77)))
        .to_f32_for_render();
    assert!((top - (63.0 - 3.0)).abs() < 1.0, "{top}");
}

/// **A mound keeps out of a rim's band and a room's door** (the engine lead's
/// condition): `Land::raised` refuses one whose radius reaches either, and
/// takes one that is clear of both.
fn rimmed() -> sim::valley::land::Pad {
    sim::valley::land::Pad {
        lo: (fx(-20.0), fx(-20.0)),
        hi: (fx(20.0), fx(20.0)),
        y: fx(0.0),
        rim: Some((
            sim::arena::rim::Rim::new((-2000, 2000), (-2000, 2000), [300; 4], 400),
            (fx(0.0), fx(0.0)),
        )),
        door: (fx(0.0), fx(-20.0)),
        ledge: false,
    }
}

#[test]
fn a_mound_clear_of_a_rim_and_its_door_is_taken() {
    let far = mound(-30000, 30000, 3000, 1500);
    let _ = Land::raised(&way(), vec![rimmed()], &[far]);
}

#[test]
#[should_panic(expected = "reaches a rim's band")]
fn a_mound_reaching_a_rims_band_is_refused() {
    let near = mound(3000, 0, 2000, 1000);
    let _ = Land::raised(&way(), vec![rimmed()], &[near]);
}

#[test]
#[should_panic(expected = "reaches a room's door")]
fn a_mound_reaching_a_rooms_door_is_refused() {
    // Clear of the band's box on the far side of the pad but over the door:
    // the door is the pad's south edge and the mound sits under it.
    let mut p = rimmed();
    p.door = (fx(-300.0), fx(0.0));
    let near = mound(-30000, 0, 5000, 1000);
    let _ = Land::raised(&way(), vec![p], &[near]);
}

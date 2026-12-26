//! **The shore's cover is natural ground** (the owner, 2026-12-08, and the
//! Look lead's list of what natural shore cover is): boulders in clusters,
//! some half sunk; slabs leaning together; a ragged reed bed of thin stalks (drawn, not
//! collided: a body hung from them); driftwood. One table (`sim::underfall::cover::PROPS`) that the collision
//! and the drawing read. What is asked here is what a fighter needs of it:
//! from each named spot the herd's home and the fallen body are in sight,
//! and a line to the herd is covered at a crouch -- cover you can see over
//! and duck behind -- and none of it stands in the herd's room, the
//! hunter's corridor or the way the take is dragged.

use sim::arena::{ArenaId, Material, Shape};
use sim::underfall::cover::{PROPS, Prop, SPOTS};
use sim::underfall::layout;
use sim::{Fx, V3, World, valley};

fn world() -> World {
    World::arrive(
        [sim::Class::Champion, sim::Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn clear_between(w: &World, a: V3, b: V3) -> bool {
    let stones = sim::stones::gather(&w.players);
    let players = w.players;
    let effects = w.effects;
    let ground = w.terrain();
    let scene = sim::aim::Scene {
        stones: &stones,
        players: &players,
        effects: &effects,
        quarry: &w.monsters,
        critters: &sim::critter::Critters::NONE,
        bred: Default::default(),
        arena: &ground,
    };
    sim::aim::line_clear(a, b, &scene)
}

fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// The ground at `(x, z)` centimetres.
fn ground(w: &World, x: i32, z: i32) -> Fx {
    w.terrain()
        .floor_below(V3::new(cm(x), Fx::from_int(30), cm(z)))
}

/// A standing fighter's chest, and a crouching one's (0.55 of it: the
/// Oven's `body.crouch_height`).
const STAND: i32 = 125;
const CROUCH: i32 = 69;

fn at(w: &World, x: i32, z: i32, up: i32) -> V3 {
    V3::new(cm(x), ground(w, x, z).add(cm(up)), cm(z))
}

/// The fallen body's place: where the hunter drags its kill and leaves it
/// ([`sim::underfall::LOOP`]'s second stop, and the drag's end).
fn the_body() -> (i32, i32) {
    let (hx, hz) = sim::underfall::HERD_HOME;
    (hx + 10, hz - 35)
}

/// **From each spot: the herd and the body in sight standing; at a crouch a
/// line to the herd is covered.** The herd is its home and four more places
/// of its room; the body is the drag's end and the ribs on the plain.
#[test]
fn from_each_spot_the_herd_and_the_body_are_in_sight_and_a_crouch_hides() {
    let w = world();
    let (hx, hz) = sim::underfall::HERD_HOME;
    let herd: Vec<V3> = [(0, 0), (-12, 6), (12, 6), (-6, -8), (8, -8)]
        .iter()
        .map(|&(dx, dz)| {
            // A wader's chest: the shallows' floor, and its own height.
            V3::new(
                Fx::from_int(hx + dx),
                ground(&w, (hx + dx) * 100, (hz + dz) * 100).add(cm(110)),
                Fx::from_int(hz + dz),
            )
        })
        .collect();
    let body = {
        let (bx, bz) = the_body();
        V3::new(
            Fx::from_int(bx),
            ground(&w, bx * 100, bz * 100).add(cm(40)),
            Fx::from_int(bz),
        )
    };
    let ribs = V3::new(
        Fx::from_int(55),
        ground(&w, 5500, 7000).add(cm(260)),
        Fx::from_int(70),
    );
    let mut report = Vec::new();
    for &(name, x, z) in SPOTS {
        let d = (((x - hx * 100) as f64).powi(2) + ((z - hz * 100) as f64).powi(2)).sqrt() / 100.0;
        let eye = at(&w, x, z, STAND);
        let low = at(&w, x, z, CROUCH);
        // On the ground, not in a solid.
        let floor = ground(&w, x, z);
        assert!(
            floor.raw() >= 0 && floor.raw() < cm(300).raw(),
            "{name}: on dry ground"
        );
        let home = clear_between(&w, eye, herd[0]);
        let dead = clear_between(&w, eye, body);
        let ribs_seen = clear_between(&w, eye, ribs);
        let hidden = herd.iter().filter(|&&h| !clear_between(&w, low, h)).count();
        let seen = herd.iter().filter(|&&h| clear_between(&w, eye, h)).count();
        report.push(format!(
            "{name:10} {d:4.1} m from home: home {home}, body {dead}, ribs {ribs_seen}; \
             standing sees {seen} of 5 herd points, a crouch is hidden from {hidden}"
        ));
        assert!((26.0..=37.0).contains(&d), "{name} is {d:.1} m from home");
        assert!(home, "{name}: the herd's home is not in sight standing");
        assert!(dead, "{name}: the fallen body is not in sight standing");
        assert!(
            ribs_seen,
            "{name}: the carcass on the plain is not in sight"
        );
        assert!(
            hidden >= 1,
            "{name}: a crouch is not hidden from any of the herd"
        );
    }
    for r in &report {
        eprintln!("{r}");
    }
    assert!(SPOTS.len() >= 3);
}

/// Cover is 26-37 m from the herd's home, out of its room, off the hunter's
/// corridor and its drag.
#[test]
fn the_cover_keeps_its_place() {
    let w = world();
    let (hx, hz) = sim::underfall::HERD_HOME;
    let solids = layout::shore(&layout::land());
    // Boulders, slabs and logs only: the reed stalks carry no collision (a
    // body hung from them), so this is what the cover collides as.
    assert!(solids.len() >= 37, "{} solids of cover", solids.len());
    for s in &solids {
        let (mx, mz) = s.middle();
        let (mx, mz) = (mx.to_f32_for_render(), mz.to_f32_for_render());
        let d = (((mx - hx as f32).powi(2) + (mz - hz as f32).powi(2)) as f64).sqrt();
        assert!(
            (25.5..=37.5).contains(&d),
            "a piece of cover at ({mx:.1}, {mz:.1}) is {d:.1} m from the herd's home"
        );
        // Out of the herd's room.
        assert!(
            s.max.z.to_f32_for_render() <= (hz - 24) as f32,
            "cover reaches into the herd's room: z to {}",
            s.max.z.to_f32_for_render()
        );
        // Off the hunter's corridor: its loop, and the drag from the water to
        // the body.
        let (x0, x1) = (s.min.x.to_f32_for_render(), s.max.x.to_f32_for_render());
        let (z0, z1) = (s.min.z.to_f32_for_render(), s.max.z.to_f32_for_render());
        let in_corridor = x1 > -3.0 && x0 < 12.0 && z1 > 88.0 && z0 < (hz - 23) as f32;
        let thin_reed = s.material == Material::Grass && matches!(s.shape, Shape::Box);
        assert!(
            !in_corridor || thin_reed,
            "cover at x {x0:.1}..{x1:.1}, z {z0:.1}..{z1:.1} is in the hunter's corridor"
        );
        let _ = &w;
    }
    // The hunter's loop is clear of every solid piece of cover (a stalk is
    // a body's width from the next).
    for (dx, dz) in sim::underfall::LOOP {
        let (px, pz) = ((hx + dx) as f32, (hz + dz) as f32);
        for s in &solids {
            if s.material == Material::Grass {
                continue;
            }
            let near = px > s.min.x.to_f32_for_render() - 2.5
                && px < s.max.x.to_f32_for_render() + 2.5
                && pz > s.min.z.to_f32_for_render() - 2.5
                && pz < s.max.z.to_f32_for_render() + 2.5;
            assert!(!near, "a loop point ({px}, {pz}) is under cover");
        }
    }
}

/// The table is what it says: every kind is there, none of it is a plain
/// ruled box (the reeds are in the table and drawn, but carry no collision).
#[test]
fn the_cover_is_boulders_slabs_reeds_and_logs() {
    let w = world();
    let _ = &w;
    let kinds = |f: fn(&Prop) -> bool| PROPS.iter().filter(|p| f(p)).count();
    assert!(
        kinds(|p| matches!(p, Prop::Boulder { .. })) >= 6,
        "boulders in clusters"
    );
    assert!(
        PROPS
            .iter()
            .any(|p| matches!(p, Prop::Boulder { sink, .. } if *sink >= 30)),
        "some half sunk"
    );
    assert!(
        kinds(|p| matches!(p, Prop::Lean { .. })) >= 2,
        "slabs leaning together"
    );
    assert!(
        kinds(|p| matches!(p, Prop::Reeds { .. })) >= 1,
        "a reed bed"
    );
    assert!(kinds(|p| matches!(p, Prop::Log { .. })) >= 2, "driftwood");
    let solids = layout::shore(&layout::land());
    let (mut round, mut turned, boxes) = (0, 0, 0);
    for s in &solids {
        match s.shape {
            Shape::Round { .. } => round += 1,
            Shape::Turned { .. } => turned += 1,
            Shape::Deck { .. } => panic!("a deck of cover: {s:?}"),
            Shape::Box => {
                // Stalks had the only boxes, and they no longer collide.
                panic!("a ruled box of cover: {s:?}");
            }
        }
    }
    eprintln!(
        "{} solids of cover: {round} round, {turned} turned, {boxes} boxes",
        solids.len()
    );
    assert!(round >= 12 && turned >= 6 && boxes == 0);
}

//! **The Underfall's own map** (`sim::underfall`, and `sim::atlas::of`): a
//! second atlas beside the valley's, chosen by arena id. What it promises is
//! that it composes and can be stood on and walked over, that nothing about
//! the valley moved (every other arena still asks the valley's atlas), and --
//! the Lip's play check (`docs/world/lip/balcony.md`) -- that every mover
//! walks the way down from the Lip's spawn to the lake's shore, and back up
//! the chimney, and that nobody climbs the face anywhere else.

use sim::arena::{ArenaId, COUNT, Material, Solid};
use sim::atlas;
use sim::underfall::layout::{self, FACE, LIP_Y};
use sim::valley;
use sim::{Class, Fx, Input, V3, World};

mod pilot;

const CLASSES: [Class; 2] = [Class::Champion, Class::Elementalist];

fn on_underfall() -> World {
    World::arrive(
        CLASSES,
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
}

fn walk(w: &mut World, to: (i32, i32), jump: bool, frames: u32) {
    let to = (Fx::ratio(to.0, 100), Fx::ratio(to.1, 100));
    for f in 0..frames {
        let (dx, dz) = (to.0.sub(w.players[0].pos.x), to.1.sub(w.players[0].pos.z));
        if sim::math::wide_len(V3::new(dx, Fx::ZERO, dz)).raw() < Fx::ratio(3, 2).raw() {
            return;
        }
        let aim = sim::math::atan2_turns(dz, dx).raw() as u16;
        // A jump is a press, then a release.
        let keys = if jump && f % 40 < 12 {
            Input::W | Input::SPACE
        } else {
            Input::W
        };
        w.advance([Input::looking_at(keys, aim, -1500), Input::new(0)]);
    }
}

#[test]
fn the_stub_composes_as_a_map_of_one_place() {
    let a = atlas::of(ArenaId::UNDERFALL);
    assert_eq!(a.places.len(), 1, "one place");
    assert!(a.doors.is_empty(), "no seams, no doors");
    assert!(
        a.solids.len() > ArenaId::UNDERFALL.get().solids.len(),
        "the Lip's own boxes, and the way down on the map round them"
    );
    assert!(a.placed(ArenaId::UNDERFALL).is_some());
    assert!(
        a.placed(valley::START).is_none(),
        "the valley is not on this map"
    );
    assert!(a.land.is_some(), "with land to draw");
    assert!(!std::ptr::eq(a, atlas::valley()), "a second atlas");
    assert!(std::ptr::eq(a, atlas::underfall()), "and one only");
}

#[test]
fn the_valley_is_every_other_places_map() {
    let mut n = 0;
    for i in 0..COUNT as u8 {
        let id = ArenaId(i);
        if sim::underfall::is(id) {
            assert!(std::ptr::eq(atlas::of(id), atlas::underfall()));
        } else {
            assert!(std::ptr::eq(atlas::of(id), atlas::valley()), "{id:?}");
            n += 1;
        }
    }
    for p in valley::all() {
        assert!(!sim::underfall::is(p.arena), "the valley's places only");
        assert!(std::ptr::eq(atlas::of(p.arena), atlas::valley()));
        assert!(
            atlas::of(p.arena).placed(p.arena).is_some(),
            "{:?}",
            p.arena
        );
    }
    assert!(n > 40);
}

#[test]
fn a_fighter_starts_on_the_lip_and_walks_it() {
    let mut w = on_underfall();
    assert!(w.valley.on, "on a map");
    assert_eq!(w.map_origin(), V3::ZERO);
    for _ in 0..30 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let p = &w.players[0];
    let (x, y, z) = (
        p.pos.x.to_f32_for_render(),
        p.pos.y.to_f32_for_render(),
        p.pos.z.to_f32_for_render(),
    );
    assert!((y - LIP_Y as f32).abs() < 0.1, "on the Lip, 120 m up: {y}");
    assert!(
        z > 20.0 && z < FACE as f32 && x.abs() < 5.0,
        "at the rail: {x}, {z}"
    );
    assert_eq!(w.place_of(0).map(|(id, _)| id), Some(ArenaId::UNDERFALL));

    // Along the rail to the far side and back: level the whole way, and the
    // walls at the sides and the back hold.
    walk(&mut w, (11000, 2000), false, 1800);
    assert!(w.players[0].pos.x.to_f32_for_render() > 105.0);
    walk(&mut w, (11000, -6000), false, 1200);
    for _ in 0..90 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let at = w.players[0].pos;
    assert!(
        (at.y.to_f32_for_render() - LIP_Y as f32).abs() < 0.1,
        "still on the Lip: {at:?}"
    );
    // Straight on at the back wall: it holds.
    for _ in 0..300 {
        w.advance([Input::looking_at(Input::W, 0xC000, 0), Input::new(0)]);
    }
    let at = w.players[0].pos;
    assert!(
        at.z.to_f32_for_render() > -70.0,
        "the back wall holds: {at:?}"
    );
}

// ---------------------------------------------------------------------------
// The play check: every mover walks it
// ---------------------------------------------------------------------------

/// A ledge's top, as a box to land on.
fn top(l: &layout::Ledge) -> Solid {
    layout::boxm(
        [l.x - l.wide / 2, l.y - 2, l.z - l.deep / 2],
        [l.x + l.wide / 2, l.y, l.z + l.deep / 2],
        Material::Sand,
    )
}

/// The Lip's top, as a box to leave from.
fn lip() -> Solid {
    layout::boxm([-130, LIP_Y - 5, -70], [130, LIP_Y, FACE], Material::Grass)
}

/// A small stand on the ground at `(x, z)` metres.
fn on_the_plain(x: i32, z: i32) -> Solid {
    let a = sim::atlas::underfall();
    let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
    let ground = a.relief_at(fx, fz);
    Solid {
        min: V3::new(fx.sub(Fx::ONE), ground.sub(Fx::ONE), fz.sub(Fx::ONE)),
        max: V3::new(fx.add(Fx::ONE), ground, fz.add(Fx::ONE)),
        material: Material::Grass,
        shape: sim::arena::Shape::Box,
    }
}

/// **The way down, for one class**: off the Lip's rail onto the landing,
/// down every ledge (a miss names the step), and across the plain to the
/// lake's near shore.
fn down(class: Class) -> Result<World, String> {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let ledges = layout::ledges();
    let last = *ledges.last().unwrap();
    let mut route = vec![lip()];
    route.extend(ledges.iter().map(top));
    route.push(on_the_plain(last.x, last.z + last.deep / 2 + 6));
    for (k, pair) in route.windows(2).enumerate() {
        let (a, b) = (pilot::local(&w, pair[0]), pilot::local(&w, pair[1]));
        let name = match k {
            0 => "the Lip to the landing".to_string(),
            k if k == route.len() - 2 => "the last ledge to the plain".to_string(),
            k => format!("ledge {} to {}", k - 1, k),
        };
        pilot::jump(&mut w, a, b).map_err(|e| format!("step {k} ({name}): {e}"))?;
    }
    // The plain, to the lake's near shore: 330 m out, the shallows' edge.
    walk(&mut w, (0, 32500), false, 3000);
    let at = w.players[0].pos;
    if at.z.to_f32_for_render() < 322.0 || at.y.to_f32_for_render() > 3.0 {
        return Err(format!("walking to the shore: stopped at {at:?}"));
    }
    eprintln!("{}: down to {at:?}", class.name());
    Ok(w)
}

#[test]
fn every_mover_walks_the_way_down_to_the_lake() {
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        if let Err(e) = down(class) {
            failed.push(format!("{}: {e}", class.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The chimney, climbed by kicking** from face to wall: stood on the
/// landing and walked to the slot at `x`, 2 m from the face; the stick toward the wall just kicked off, and
/// a press as each is touched. `Ok` once standing on the Lip.
fn kick_up(w: &mut World, x: i32, hold: u32, wait: u32) -> Result<(), String> {
    // Stood on the real landing (or the footing along the face), eight
    // metres off the slot, and walked to it.
    let side = 8;
    {
        let p = &mut w.players[0];
        p.pos = V3::new(
            Fx::from_int(x + side),
            Fx::from_int(LIP_Y - 9),
            Fx::from_int(FACE + 2),
        );
        p.vel = V3::ZERO;
        p.grounded = true;
        p.fall_over = p.pos.y;
        p.ledge = sim::state::Ledge::NONE;
        p.health = p.health.max(1000);
    }
    let along = sim::math::atan2_turns(Fx::ZERO, Fx::from_int(-1)).raw() as u16;
    for _ in 0..120 {
        if (w.players[0].pos.x.to_f32_for_render() - x as f32).abs() < 0.5 {
            break;
        }
        w.advance([Input::looking_at(Input::W, along, 0), Input::new(0)]);
    }
    // Which way the stick points: toward the wall to kick off next.
    let mut dir = 1;
    let mut last = 0u32;
    let mut held = 0u32;
    for f in 0..900u32 {
        let p = &w.players[0];
        let y = p.pos.y.to_f32_for_render();
        let z = p.pos.z.to_f32_for_render();
        if p.health <= 0 {
            return Err(format!("died at frame {f}"));
        }
        if p.grounded && f > 10 && y > LIP_Y as f32 - 0.5 && z < FACE as f32 {
            return Ok(());
        }
        if y > LIP_Y as f32 - 1.0 {
            dir = -1;
        }
        if y < (LIP_Y - 12) as f32 {
            return Err(format!("fell to {y:.1} m at {z:.1}"));
        }
        let touching = p.wall_since <= 2 && f >= last + wait;
        let mut bits = Input::W;
        if held > 0 {
            bits |= Input::SPACE;
            held -= 1;
        } else if touching || (p.grounded && f < 4) {
            bits |= Input::SPACE;
            held = hold;
            last = f;
            if p.wall_since <= 2 {
                dir = -dir;
            }
        }
        let aim = sim::math::atan2_turns(Fx::from_int(dir), Fx::ZERO).raw() as u16;
        w.advance([Input::looking_at(bits, aim, 0), Input::new(0)]);
    }
    let p = &w.players[0];
    Err(format!(
        "never got up: at {:?}",
        (p.pos.x, p.pos.y, p.pos.z).0.to_f32_for_render()
    ))
}

/// Tried as a person learns it: a few holds and waits.
fn up(class: Class, x: i32) -> Result<(), String> {
    let mut last = String::new();
    for hold in [0, 2, 5, 10] {
        for wait in [0, 3, 6, 10] {
            let mut w = World::arrive(
                [class, class],
                valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            match kick_up(&mut w, x, hold, wait) {
                Ok(()) => {
                    eprintln!("{} up at x {x}: hold {hold} wait {wait}", class.name());
                    return Ok(());
                }
                Err(e) => last = e,
            }
        }
    }
    Err(last)
}

#[test]
fn every_mover_climbs_the_chimney_back_up() {
    let mid = (layout::CHIMNEY.0 + layout::CHIMNEY.1) / 2;
    let mut failed = Vec::new();
    for class in sim::class::MOVERS {
        if let Err(e) = up(class, mid) {
            failed.push(format!("{}: {e}", class.name()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The control for the test below**: the same harness succeeds three
/// metres inside the chimney's open end and fails three metres outside it,
/// where the second wall is not -- so the bare face fails for want of a wall,
/// and not of a harness. (A world takes no boxes of its own to put a second
/// wall at x = -90, so the chimney's own edge is the control.)
#[test]
fn the_chimney_harness_needs_the_second_wall() {
    for class in sim::class::MOVERS {
        assert!(
            up(class, layout::CHIMNEY.0 + 3).is_ok(),
            "{} inside",
            class.name()
        );
        assert!(
            up(class, layout::CHIMNEY.0 - 3).is_err(),
            "{} outside",
            class.name()
        );
    }
}

#[test]
fn the_face_is_not_climbed_anywhere_else() {
    // Along the footing under the face, east and west of the chimney: one
    // wall alone is not a ladder, and nobody jumps nine metres.
    for class in sim::class::MOVERS {
        for x in [-90, 60] {
            assert!(
                up(class, x).is_err(),
                "{} climbed the bare face at x = {x}",
                class.name()
            );
            // Nor jumped, from the footing at the foot of it, to the Lip.
            let mut w = World::arrive(
                [class, class],
                valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            let footing = layout::boxm([x - 4, 107, FACE], [x + 4, 111, FACE + 4], Material::Stone);
            assert!(
                pilot::jump(&mut w, footing, lip()).is_err(),
                "{} jumped from the footing at x = {x} to the Lip",
                class.name()
            );
        }
    }
}

/// **The spur does not climb**: from every ledge, and from the apron under
/// it, no mover jumps (or catches and climbs) to the ledge above -- the
/// reverse of every step down, the 12 m drop's included. The way back up is
/// the chimney, and only the chimney.
#[test]
fn the_spur_is_not_climbed() {
    let ledges = layout::ledges();
    let aprons = layout::aprons(&ledges);
    let mut climbed = Vec::new();
    for class in sim::class::MOVERS {
        for i in 1..ledges.len() {
            let above = top(&ledges[i - 1]);
            for (what, from) in [("ledge", top(&ledges[i])), ("apron", aprons[i - 1])] {
                let mut w = World::arrive(
                    [class, class],
                    valley::Journey::default(),
                    ArenaId::UNDERFALL,
                    None,
                    1,
                );
                if pilot::jump(&mut w, from, above).is_ok() {
                    climbed.push(format!("{}: {what} {i} up to {}", class.name(), i - 1));
                }
            }
        }
    }
    assert!(climbed.is_empty(), "{}", climbed.join("\n"));
}

/// Stand fighter one at `(x, y, z)` metres and let them fall for four
/// seconds; what it cost, and where they came to rest.
fn dropped_from(x: i32, y: i32, z: i32) -> (i32, V3) {
    let mut w = on_underfall();
    let p = &mut w.players[0];
    p.pos = V3::new(Fx::from_int(x), Fx::from_int(y), Fx::from_int(z));
    p.vel = V3::ZERO;
    p.grounded = false;
    p.fall_over = p.pos.y.sub(sim::tuning::fall_free());
    p.health = 1000;
    for _ in 0..240 {
        w.advance([Input::new(0), Input::new(0)]);
    }
    let p = &w.players[0];
    (1000 - p.health, p.pos)
}

/// **Falls cost what the comments say**: the nine metres off the rail onto
/// the landing are free; a missed step onto an apron is 10 m (25 of 1000)
/// at the usual step and 13 m (100) at the 12 m drop.
#[test]
fn falls_cost_what_the_comments_say() {
    let ledges = layout::ledges();
    let aprons = layout::aprons(&ledges);
    // Walked off the rail, as a person does.
    let mut w = on_underfall();
    let p = &mut w.players[0];
    p.pos = V3::new(
        Fx::from_int(-16),
        Fx::from_int(LIP_Y),
        Fx::from_int(FACE - 3),
    );
    let aim = sim::math::atan2_turns(Fx::ONE, Fx::ZERO).raw() as u16;
    for f in 0..300 {
        let keys = if f < 60 { Input::W } else { 0 };
        w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
    }
    let (cost, at) = (1000 - w.players[0].health, w.players[0].pos);
    assert!(
        (at.y.to_f32_for_render() - 111.0).abs() < 0.1,
        "the landing: {at:?}"
    );
    assert_eq!(cost, 0, "the nine metres off the rail cost nothing: {cost}");
    for (i, apron) in aprons.iter().enumerate() {
        let (a, b) = (ledges[i], ledges[i + 1]);
        // Into the gap after a, onto the apron.
        let (cost, at) = dropped_from(a.x, a.y, a.z + a.deep / 2 + 2);
        assert!(
            (at.y.to_f32_for_render() - apron.max.y.to_f32_for_render()).abs() < 0.2,
            "step {i}: not on its apron: {at:?}"
        );
        let drop = a.y - (b.y - 1);
        let most = 25 * (drop - 9);
        assert!(cost <= most, "step {i}: a {drop} m miss cost {cost}");
    }
}

//! **The Underfall's own map** (`sim::underfall`, and `sim::atlas::of`): a
//! second atlas beside the valley's, chosen by arena id. What it promises is
//! that it composes and can be stood on and walked over, that nothing about
//! the valley moved (every other arena still asks the valley's atlas), and --
//! the Lip's play check (`docs/world/lip/balcony.md`) -- that every mover
//! walks the way down from the Lip's spawn to the lake's shore, and back up
//! the chimney, and that nobody climbs the face anywhere else.

use sim::arena::{ArenaId, COUNT, Material, Solid};
use sim::atlas;
use sim::underfall::layout::{self, FACE, LANDING_Y, LIP_Y};
use sim::underfall::ledge;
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
    assert!(
        (y - LIP_Y as f32).abs() < 0.1,
        "on the Lip, {LIP_Y} m up: {y}"
    );
    assert!(
        z > 20.0 && z < FACE as f32 && (x + 21.0).abs() < 5.0,
        "at the rail, on the spur: {x}, {z}"
    );
    assert_eq!(w.place_of(0).map(|(id, _)| id), Some(ArenaId::UNDERFALL));

    // Back from the broken edge, then along the Lip to the far side and
    // back: level the whole way, and the walls at the sides and the back
    // hold. (Along the rim itself is the bays, which are `tests/lip.rs`.)
    walk(&mut w, (-2100, 500), false, 600);
    walk(&mut w, (8500, 500), false, 1800);
    walk(&mut w, (11000, 2200), false, 600);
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

/// **A stretch of a rock's top, as a box to run on and land on**
/// (`sim::underfall::ledge::core`): the pilot below is a box-to-box harness,
/// and the way down is outlines, so each step is made between the stretches
/// of the two rocks where the way crosses (`x0` to `x1`, metres), the most of
/// each that is rock the whole way across. The real edge is further out than
/// the box's, so the harness takes off early and lands short: it asks more
/// of the way than a person does.
fn stretch(rock: usize, x0: f64, x1: f64) -> Solid {
    ledge::core(
        &ledge::ROCKS[rock],
        (x0 * 100.0) as i32,
        (x1 * 100.0) as i32,
    )
    .unwrap_or_else(|| panic!("{}: no stretch at x {x0}..{x1}", ledge::ROCKS[rock].name))
}

/// **The way down's steps**, each as the stretches of the two rocks the way
/// crosses between (the landing's, the three pillars'), by index into
/// `ledge::ROCKS`: where the gap is four metres.
fn crossings() -> [(Solid, Solid); 3] {
    let at = ledge::of_ledge;
    [
        (stretch(at(0), 9.5, 10.5), stretch(at(1), 10.0, 12.0)),
        (stretch(at(1), 12.5, 14.5), stretch(at(2), 15.5, 16.5)),
        (stretch(at(2), 31.5, 33.0), stretch(at(3), 33.0, 35.0)),
    ]
}

/// The Lip's top, as a box to leave from.
fn lip() -> Solid {
    layout::boxm([-130, LIP_Y - 5, -70], [130, LIP_Y, FACE], Material::Grass)
}

/// A small stand on the ground at `(x, z)` metres.
fn on_the_plain(x: i32, z: i32) -> Solid {
    // A stand 8 m across: a mover that lands short of the middle is on it.
    let a = sim::atlas::underfall();
    let (fx, fz) = (Fx::from_int(x), Fx::from_int(z));
    let ground = a.relief_at(fx, fz);
    Solid {
        min: V3::new(
            fx.sub(Fx::from_int(4)),
            ground.sub(Fx::ONE),
            fz.sub(Fx::from_int(4)),
        ),
        max: V3::new(fx.add(Fx::from_int(4)), ground, fz.add(Fx::from_int(4))),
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
    let cross = crossings();
    let last = ledge::of_ledge(3);
    // The Lip to the landing; the landing, pillar to pillar; the last
    // pillar to the plain, east of it and its apron.
    let mut route = vec![(
        "the Lip to the landing".to_string(),
        lip(),
        stretch(ledge::of_ledge(0), -20.0, -12.0),
    )];
    for (k, (a, b)) in cross.iter().enumerate() {
        route.push((format!("ledge {k} to {}", k + 1), *a, *b));
    }
    route.push((
        "the last ledge to the plain".to_string(),
        stretch(last, 36.5, 38.5),
        on_the_plain(51, 49),
    ));
    for (k, (name, from, to)) in route.iter().enumerate() {
        let (a, b) = (pilot::local(&w, *from), pilot::local(&w, *to));
        pilot::jump(&mut w, a, b).map_err(|e| format!("step {k} ({name}): {e}"))?;
    }
    // The plain, to the bank behind the cover: 90 m out, 35 m short of the
    // herd's home.
    walk(&mut w, (0, 9000), false, 3000);
    let at = w.players[0].pos;
    if at.z.to_f32_for_render() < 88.0 || at.y.to_f32_for_render() > 3.0 {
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
            Fx::from_int(LANDING_Y),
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
        if y < (LANDING_Y - 3) as f32 {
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
            let footing = layout::boxm(
                [x - 4, LANDING_Y - 4, FACE],
                [x + 4, LANDING_Y, FACE + 4],
                Material::Stone,
            );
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
/// reverse of every step down. The way back up is
/// the chimney, and only the chimney.
#[test]
fn the_spur_is_not_climbed() {
    let cross = crossings();
    // Where each gap's apron is (the middle of the gap, `gap_between`).
    let gaps = [11.0, 17.0, 33.0];
    let mut climbed = Vec::new();
    for class in sim::class::MOVERS {
        for (k, (above, lower)) in cross.iter().enumerate() {
            let apron = stretch(ledge::of_apron(k), gaps[k] - 1.0, gaps[k] + 1.0);
            for (what, from) in [("ledge", *lower), ("apron", apron)] {
                let mut w = World::arrive(
                    [class, class],
                    valley::Journey::default(),
                    ArenaId::UNDERFALL,
                    None,
                    1,
                );
                if pilot::jump(&mut w, from, *above).is_ok() {
                    climbed.push(format!("{}: {what} {} up to {k}", class.name(), k + 1));
                }
            }
        }
    }
    assert!(climbed.is_empty(), "{}", climbed.join("\n"));
}

/// The middle of the 4 m gap between a ledge and the next, in metres: along
/// the straight, or across a turn (wherever the two are further apart).
fn gap_between(a: &layout::Ledge, b: &layout::Ledge) -> (i32, i32) {
    let into = |v: i32, c: i32, wide: i32| v.clamp(c - wide / 2 + 1, c + wide / 2 - 1);
    let apart_z = (b.z - a.z).abs() - (a.deep + b.deep) / 2;
    let apart_x = (b.x - a.x).abs() - (a.wide + b.wide) / 2;
    if apart_z >= apart_x {
        let near = if b.z > a.z {
            a.z + a.deep / 2
        } else {
            a.z - a.deep / 2
        };
        let far = if b.z > a.z {
            b.z - b.deep / 2
        } else {
            b.z + b.deep / 2
        };
        (into(b.x, a.x, a.wide), (near + far) / 2)
    } else {
        let near = if b.x > a.x {
            a.x + a.wide / 2
        } else {
            a.x - a.wide / 2
        };
        let far = if b.x > a.x {
            b.x - b.wide / 2
        } else {
            b.x + b.wide / 2
        };
        ((near + far) / 2, into(b.z, a.z, a.deep))
    }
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
/// the landing are free; a missed step onto an apron is 10 m (25 of 1000).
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
        (at.y.to_f32_for_render() - LANDING_Y as f32).abs() < 0.1,
        "the landing: {at:?}"
    );
    assert_eq!(cost, 0, "the nine metres off the rail cost nothing: {cost}");
    for (i, apron) in aprons.iter().enumerate() {
        let (a, b) = (ledges[i], ledges[i + 1]);
        // Into the gap after a (the middle of the 4 m between the two, along
        // the straight or across the turn), onto the apron.
        let (gx, gz) = gap_between(&a, &b);
        let (cost, at) = dropped_from(gx, a.y, gz);
        assert!(
            // On its apron, or on the one above it that reaches under it (the
            // hairpin's two legs overlap) -- never lower.
            at.y.to_f32_for_render() > apron.max.y.to_f32_for_render() - 0.2
                && at.y.to_f32_for_render() < a.y as f32,
            "step {i}: not on its apron: {at:?}"
        );
        let drop = a.y - (b.y - 1);
        let most = 25 * (drop - 9);
        assert!(cost <= most, "step {i}: a {drop} m miss cost {cost}");
    }
}

// ---------------------------------------------------------------------------
// The walk: what each ledge shows, where the way folds, the drops
// ---------------------------------------------------------------------------

/// Is there nothing solid on the straight line `a` to `b`? Asked of the
/// world's own ground, with nobody in it.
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
        arena: &ground,
    };
    sim::aim::line_clear(a, b, &scene)
}

fn at_m(x: i32, y: Fx, z: i32) -> V3 {
    V3::new(Fx::from_int(x), y, Fx::from_int(z))
}

/// A chest, over a floor of `y`.
fn chest(y: Fx) -> Fx {
    y.add(Fx::ratio(125, 100))
}

/// Whether a ledge is on the way back: 12 m or more nearer the face than the
/// furthest the way has been before it, so it looks at the Lip, and the ledges
/// before it stand between it and the herd.
fn on_the_way_back(l: &[layout::Ledge], i: usize) -> bool {
    let before = l[..i].iter().map(|l| l.z).max().unwrap_or(0);
    i > 0 && l[i].z + 12 <= before
}

/// **Every ledge shows the next question** (Q1/Q2): from the spawn and from
/// the front edge of each ledge, standing, a straight line to the herd's
/// middle at a wader's chest is clear -- the herd is in sight the whole way
/// down, animals at 80-100 m -- except on the way back, where
/// the way turns to face the Lip and the ledges it came down stand in front.
#[test]
fn the_herd_is_in_sight_from_the_spawn_and_every_ledge() {
    let w = on_underfall();
    let (hx, hz) = sim::underfall::HERD_HOME;
    let herd = at_m(hx, chest(Fx::ratio(-70, 100)), hz);
    let spawn = w.players[0].pos;
    assert!(
        clear_between(&w, V3::new(spawn.x, chest(spawn.y), spawn.z), herd),
        "the herd is not in sight of the spawn"
    );
    let l = layout::ledges();
    let mut out = Vec::new();
    for (i, ledge) in l.iter().enumerate() {
        let from = at_m(
            ledge.x,
            chest(Fx::from_int(ledge.y)),
            ledge.z + ledge.deep / 2 - 1,
        );
        let seen = clear_between(&w, from, herd);
        let d = (((ledge.x - hx).pow(2) + (ledge.z - hz).pow(2)) as f64).sqrt();
        let back = on_the_way_back(&l, i);
        eprintln!(
            "ledge {i:2}: y {:3}, herd {d:5.0} m off, {}",
            ledge.y,
            if seen {
                "in sight"
            } else if back {
                "behind (on the way back)"
            } else {
                "HIDDEN"
            }
        );
        if !seen && !back {
            out.push(format!(
                "ledge {i} at ({}, {}, {})",
                ledge.x, ledge.y, ledge.z
            ));
        }
    }
    assert!(
        out.is_empty(),
        "no sight of the herd from {}",
        out.join(", ")
    );
}

/// **The way folds back in sight of the Lip** (Q6): leg B runs back toward
/// the face, and from every ledge on it the Lip's rim directly above is in
/// sight (a straight line to the head of a fighter standing at the rim there).
#[test]
fn the_way_folds_back_in_sight_of_the_lip() {
    let l = layout::ledges();
    let w = on_underfall();
    let mut folded = 0;
    for (i, ledge) in l.iter().enumerate() {
        if !on_the_way_back(&l, i) {
            continue;
        }
        folded += 1;
        let from = at_m(ledge.x, chest(Fx::from_int(ledge.y)), ledge.z - 1);
        // A head at the very edge: a person leaning over it to look down.
        let rim = V3::new(
            Fx::from_int(ledge.x),
            Fx::from_int(LIP_Y).add(Fx::ratio(17, 10)),
            Fx::from_int(FACE).add(Fx::ratio(1, 4)),
        );
        assert!(
            clear_between(&w, from, rim),
            "ledge {i} (z {}) cannot see the rim above it",
            ledge.z
        );
    }
    assert!(folded >= 1, "the way folds back for {folded} ledges");
    // It ends on the fold: the last ledge is the one that comes back, and
    // the plain it steps down to runs on out to the herd.
    assert!(
        on_the_way_back(&l, l.len() - 1),
        "the last ledge is the fold"
    );
}

/// **The first sign stands at the foot**: the carcass is on the plain beside
/// the foot of the way down, a few metres from where the prints start.
#[test]
fn the_first_sign_stands_at_the_foot() {
    let land = layout::land();
    let ribs = layout::carcass(&land);
    assert!(ribs.len() >= 6);
    let foot = *layout::ledges().last().unwrap();
    let first = sim::underfall::signs::SIGNS[0];
    let (cx, cz) = (ribs[0].min.x.to_int(), ribs[0].min.z.to_int());
    assert!((cx - foot.x).abs() < 20 && (cz - foot.z).abs() < 30);
    assert!((first.x / 100 - cx).abs() < 20 && (first.z / 100 - cz).abs() < 20);
}

/// **A place to stand and watch the herd from cover**: dry points 25-40 m from
/// the herd's home, on foot, with a solid between them and the herd at chest
/// height (`aim::line_clear` false), and none of the cover standing in the
/// herd's own room (48 x 40 m round home). The named spots, and what is seen
/// from each, are `tests/shore.rs`.
#[test]
fn there_is_cover_to_watch_the_herd_from_at_25_to_40_m() {
    let w = on_underfall();
    let (hx, hz) = sim::underfall::HERD_HOME;
    let herd = at_m(hx, chest(Fx::ratio(-70, 100)), hz);
    let t = w.terrain();
    let mut covered = 0;
    let mut open = 0;
    for x in -60..=60 {
        for z in (hz - 50)..=(hz - 10) {
            let d = (((x - hx).pow(2) + (z - hz).pow(2)) as f64).sqrt();
            if !(25.0..=40.0).contains(&d) {
                continue;
            }
            let floor = t.floor_below(at_m(x, Fx::from_int(1000), z));
            // Dry ground, not the top of a box.
            if floor.raw() < 0 || floor.raw() > Fx::from_int(3).raw() {
                continue;
            }
            let eye = V3::new(Fx::from_int(x), chest(floor), Fx::from_int(z));
            if clear_between(&w, eye, herd) {
                open += 1;
            } else {
                covered += 1;
            }
        }
    }
    eprintln!("stand points 25-40 m from the herd: {covered} covered, {open} open");
    assert!(covered >= 20, "{covered} covered stand points");
    // The herd's room has none of the cover standing in it.
    for s in layout::shore(&layout::land()) {
        let (x0, x1) = (s.min.x.to_int(), s.max.x.to_int());
        let z1 = s.max.z.to_int();
        assert!(
            z1 <= hz - 24 || x1 < hx - 24 || x0 > hx + 24,
            "cover reaches into the herd's room: z to {z1}"
        );
    }
}

/// **The drop table**: every drop a player might take by intent, from the
/// Lip's face to the plain, and what each costs. A deliberate drop is
/// nothing at 9 m and at most 25 of 1000 where a step is a metre over it; a miss onto an apron is `falls_cost_what_the_comments_say`.
#[test]
fn the_drop_table() {
    let ledges = layout::ledges();
    let mut rows = Vec::new();
    rows.push((
        "Lip to the landing".to_string(),
        9,
        dropped_from(-16, LIP_Y, FACE + 4).0,
    ));
    for i in 1..ledges.len() {
        let (a, b) = (ledges[i - 1], ledges[i]);
        let h = a.y - b.y;
        rows.push((
            format!("ledge {} to {}", i - 1, i),
            h,
            dropped_from(b.x, a.y, b.z).0,
        ));
    }
    let last = *ledges.last().unwrap();
    // Off its east end (its south is the hairpin's column).
    let (ex, ez) = (last.x + last.wide / 2 + 12, last.z);
    let plain = atlas::underfall().relief_at(Fx::from_int(ex), Fx::from_int(ez));
    rows.push((
        "last ledge to the plain".to_string(),
        last.y - plain.to_int(),
        dropped_from(ex, last.y, ez).0,
    ));
    for (name, h, cost) in &rows {
        eprintln!("drop {name:26} {h:3} m  costs {cost:3} of 1000");
        assert!(*cost <= 25 * (h - 9).max(0) + 1, "{name}: {cost}");
        assert!(*cost <= 25, "{name}: a deliberate drop costs {cost}");
    }
}

/// **The start is dense** (the owner, 2026-12-08): from the spawn, the herd
/// is watchable from cover within 30 seconds of walking, for the slowest
/// mover. The route is the way down's own (the landing's east end, the centre
/// of each ledge), timed at the class's run speed with a second and a half
/// for the fall off the rail; the plain, which has no hops in it, is walked
/// for real from the foot to the bank behind the cover.
#[test]
fn the_herd_is_watchable_from_cover_within_thirty_seconds() {
    let ledges = layout::ledges();
    let mut worst = 0.0f64;
    for class in sim::class::MOVERS {
        let v = sim::envelope::run_speed(class).to_f32_for_render() as f64;
        let hop = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // Off the rail, across the landing's east end, then every ledge.
        let mut route = vec![(-21.0, 23.8), (9.0, 38.0)];
        route.extend(ledges[1..].iter().map(|l| (l.x as f64, l.z as f64)));
        let mut metres = 0.0;
        for pair in route.windows(2) {
            metres += hop(pair[0], pair[1]);
        }
        let last = *ledges.last().unwrap();
        let exit = (last.x as f64 + 17.0, last.z as f64);
        metres += hop(*route.last().unwrap(), exit);
        let up_to = metres / v + 1.5;
        // The plain, walked: from the exit to the bank behind the cover.
        let mut w = World::arrive(
            [class, class],
            valley::Journey::default(),
            ArenaId::UNDERFALL,
            None,
            1,
        );
        let at = (exit.0 as i32, exit.1 as i32);
        let y = w.terrain().floor_below(V3::new(
            Fx::from_int(at.0),
            Fx::from_int(500),
            Fx::from_int(at.1),
        ));
        w.players[0].pos = V3::new(Fx::from_int(at.0), y, Fx::from_int(at.1));
        let before = w.frame;
        walk(&mut w, (0, 9000), false, 3000);
        let plain = (w.frame - before) as f64 / 60.0;
        let total = up_to + plain;
        eprintln!(
            "{:14} run {v:4.1} m/s: ledges {up_to:4.1} s, plain {plain:4.1} s, spawn to cover {total:4.1} s",
            class.name()
        );
        worst = f64::max(worst, total);
    }
    assert!(worst <= 30.0, "{worst:.1} s from the spawn to the cover");
}

/// **What is on a point under the lid is the shore, from anywhere.** The
/// lid's near rim is ragged, from z 60, and the rent's tongue only reaches
/// z 110 (`rent::OUTLINE`), so some of the dry bank, and the ground west and
/// east of the herd's room, is under rock 135 m up. Asked the floor under such a
/// point from far overhead -- `SHOT_AT` without its height, a creature settled
/// from y 1000 -- the answer is the lid's top, 190 m: that is the lid, and a
/// capture or a placing must ask from under it (a third number, `SHOT_AT=x,z,100`).
/// **But asked from under it, the answer is the shore** -- and it was not at
/// `z` 110..115, west and east of the tongue's tip: the lid's slice over it was a
/// box 1490 m across, whose *middle* is on the mountainside (190 m up), so the
/// terrain read it as a mass standing on the mountain and not a roof
/// (`Terrain::hangs` asks the land under a box's middle), and set a creature
/// placed there on its top whatever height it was asked from. `layout::lid`
/// now runs its slices only to `LID_INNER`.
#[test]
fn what_is_under_the_lid_is_the_shore_from_under_it() {
    let w = on_underfall();
    let ground = w.terrain();
    let from = |x: i32, z: i32, y: i32| {
        ground
            .ground_under(V3::new(Fx::from_int(x), Fx::from_int(y), Fx::from_int(z)))
            .to_f32_for_render()
    };
    // The strip that was wrong: the lid's first slice past the tongue's tip,
    // across the basin's flat floor.
    for x in (-100..=-12).chain(22..=100) {
        for z in [111, 112, 114] {
            let shore = from(x, z, 100);
            assert!(shore < 12.0, "from under the lid at ({x}, {z}): {shore}");
            assert_eq!(
                from(x, z, 1000),
                layout::SHELF_TOP as f32,
                "from the sky at ({x}, {z}) is the lid's top"
            );
        }
    }
    // The cover's spots, the herd's room and the bank: from under the lid,
    // always the ground; from the sky, the lid's top where it roofs and the
    // ground where it does not.
    let (hx, hz) = sim::underfall::HERD_HOME;
    let spots = sim::underfall::cover::SPOTS
        .iter()
        .map(|&(_, x, z)| (x / 100, z / 100));
    for (x, z) in spots.chain([(hx, hz), (10, 90), (-3, 90)]) {
        assert!(from(x, z, 100) < 3.0, "from under the lid at ({x}, {z})");
        let sky = from(x, z, 1000);
        assert!(
            sky < 3.0 || sky == layout::SHELF_TOP as f32,
            "from the sky at ({x}, {z}): {sky}"
        );
    }
    // The herd's own room is the rent's tongue: open sky.
    assert!(
        from(hx, hz, 1000) < 3.0,
        "the herd's room is open to the sky"
    );
}

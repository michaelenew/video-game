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
        } else if sim::harrow::is(id) {
            // The hunters' camp has a map of its own too.
            assert!(std::ptr::eq(atlas::of(id), atlas::harrow()));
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

/// The front of a rock of the way down at `x` metres, in metres.
fn front(rock: usize, x: i32) -> i32 {
    ledge::bounds_cm(&ledge::ROCKS[rock], x * 100 + 37)
        .unwrap_or_else(|| panic!("{}: nothing at x {x}", ledge::ROCKS[rock].name))
        .1
        / 100
}

/// **The way down's route**: where a body walking straight down it is, tier
/// by tier. Off the spur at `x` -21 the way bends a few metres west as it
/// goes, which is where the herd and the hunter's loop are both on the
/// screen (`the_descent_faces_the_shore`): `(x, z, y)` of the middle of each
/// tier's stretch, the plain's at the end, in metres.
fn route() -> Vec<(i32, i32, f32)> {
    let at = ledge::of_ledge;
    // The landing: well inside its front; each terrace: three metres past
    // the front of the one above it; the plain: six past the last.
    let (a, b, c, d) = (-24, -26, -28, -28);
    vec![
        (a, front(at(0), a) - 3, 36.0),
        (b, front(at(0), b) + 3, 27.0),
        (c, front(at(1), c) + 3, 18.0),
        (d, front(at(2), d) + 3, 9.0),
        (d, front(at(3), d) + 6, 0.9),
    ]
}

/// **Where a body stands at the front of each tier**, a metre in from the
/// edge, on the route's line: `(x, z, y)` in metres, the landing's and each
/// terrace's. From here the plain, and the herd on it, is seen over the edge;
/// from further back on a tier the tier's own lip is in the way.
fn edges() -> Vec<(i32, i32, f32)> {
    let at = ledge::of_ledge;
    let xs = [-24, -26, -28, -28];
    (0..4)
        .map(|k| {
            (
                xs[k],
                front(at(k), xs[k]) - 1,
                ledge::ROCKS[at(k)].top as f32,
            )
        })
        .collect()
}

/// The Lip's top, as a box to leave from.
fn lip() -> Solid {
    layout::boxm([-130, LIP_Y - 5, -70], [130, LIP_Y, FACE], Material::Grass)
}

/// **The way down, for one class**: walked. Off the Lip's spur onto the
/// landing, off the landing's front onto the first terrace, and so on down
/// the three of them (each leg names its tier, and what height the body
/// came to rest at), and across the plain to the lake's near shore.
fn down(class: Class) -> Result<World, String> {
    let mut w = World::arrive(
        [class, class],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    let full = w.players[0].health;
    for (k, &(x, z, y)) in route().iter().enumerate() {
        walk(&mut w, (x * 100, z * 100), false, 600);
        // A moment to settle, if it was a fall.
        for _ in 0..70 {
            w.advance([Input::new(0), Input::new(0)]);
        }
        let p = &w.players[0];
        let at = (p.pos.x.to_f32_for_render(), p.pos.y.to_f32_for_render());
        if (at.1 - y).abs() > 0.3 {
            return Err(format!(
                "leg {k} (to {x}, {z}): at height {:.1}, not {y}",
                at.1
            ));
        }
        if p.health < full {
            return Err(format!(
                "leg {k} (to {x}, {z}): hurt, {} of {full}",
                p.health
            ));
        }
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

/// **The foot of a wall of the way down, and the top of it**: two stands
/// for the pilot, at `x0` to `x1`, one on `lower` just out from the front of
/// `above` and one on `above` just in from it.
fn wall(above: usize, lower: usize, x0: i32, x1: i32) -> (Solid, Solid) {
    let f = (x0..=x1).map(|x| front(above, x)).min().unwrap();
    let (ta, tl) = (ledge::ROCKS[above].top, ledge::ROCKS[lower].top);
    (
        layout::boxm([x0, tl - 1, f + 1], [x1, tl, f + 4], Material::Rock),
        layout::boxm([x0, ta - 1, f - 4], [x1, ta, f - 1], Material::Rock),
    )
}

/// **The way down does not climb**: from the foot of each wall, no mover
/// jumps (or catches and climbs) the nine metres to the tier above -- the
/// reverse of every step down. The way back up is the chimney, and only the
/// chimney.
#[test]
fn the_spur_is_not_climbed() {
    let at = ledge::of_ledge;
    // Where each wall is flat enough for a stand: the landing's front at
    // `x` -22..-14, and the terraces' fronts at a few places.
    let walls = [
        (at(0), at(1), -22, -14),
        (at(1), at(2), -4, 4),
        (at(2), at(3), -10, -2),
        (at(1), at(2), 60, 66),
        (at(2), at(3), 40, 46),
    ];
    let mut climbed = Vec::new();
    for class in sim::class::MOVERS {
        for &(above, lower, x0, x1) in walls.iter() {
            let (foot, top) = wall(above, lower, x0, x1);
            let mut w = World::arrive(
                [class, class],
                valley::Journey::default(),
                ArenaId::UNDERFALL,
                None,
                1,
            );
            if pilot::jump(&mut w, foot, top).is_ok() {
                climbed.push(format!(
                    "{}: up from {} to {} at x {x0}",
                    class.name(),
                    ledge::ROCKS[lower].name,
                    ledge::ROCKS[above].name
                ));
            }
        }
    }
    assert!(climbed.is_empty(), "{}", climbed.join("\n"));
}

/// Stand fighter one at `(x, y, z)` metres and let them fall for four
/// seconds; what it cost, and where they came to rest.
fn dropped_from(x: i32, y: i32, z: i32) -> (i32, V3) {
    let mut w = on_underfall();
    // What a *fall* costs: not what a creature that lives where the fighter
    // lands does to somebody standing still (the table's homes move with
    // every rebake).
    w.bred.slain = u64::MAX;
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
/// the landing are free, and so is each step off a tier's front onto the
/// next -- nine metres, landed on rock (`tests/underfall_catch.rs` asks it of
/// every edge there is).
#[test]
fn falls_cost_what_the_comments_say() {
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
    // Off each tier's front, from a metre past it (a step, not a walk).
    let at = ledge::of_ledge;
    for k in 0..3 {
        let x = -8;
        let y = ledge::ROCKS[at(k)].top;
        let (cost, to) = dropped_from(x, y, front(at(k), x) + 2);
        assert!(
            (to.y.to_f32_for_render() - (y - 9) as f32).abs() < 0.1,
            "step {k}: not on the next tier: {to:?}"
        );
        assert_eq!(cost, 0, "step {k}: nine metres cost {cost}");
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
        bred: Default::default(),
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

/// **Every tier shows the next question** (Q1/Q2): from the spawn and from
/// the front edge of each tier, standing, a straight line to the herd's
/// middle at a wader's chest is clear -- the herd is in sight the whole way
/// down, animals at 60-100 m.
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
    let mut out = Vec::new();
    for (k, &(x, z, y)) in edges().iter().enumerate() {
        let from = at_m(x, chest(Fx::ratio((y * 100.0) as i32, 100)), z);
        let seen = clear_between(&w, from, herd);
        let d = (((x - hx).pow(2) + (z - hz).pow(2)) as f64).sqrt();
        eprintln!(
            "tier {k}: y {y:4.1}, herd {d:5.0} m off, {}",
            if seen { "in sight" } else { "HIDDEN" }
        );
        if !seen {
            out.push(format!("({x}, {z}) at {y}"));
        }
    }
    assert!(
        out.is_empty(),
        "no sight of the herd from {}",
        out.join(", ")
    );
}

/// **The descent faces the shore** (the rig, 2026-12-08: at the first take's
/// frame every mover on the route was on the 17 m ledge facing away from the
/// water): walking the last of the third terrace and on across the plain the
/// way the route goes, looking where it walks, the herd's home and the
/// west end of the hunter's loop along the fern edge are on the screen (the
/// 40-degree cone, `aim::in_view_from`, from the fighter's eye, with a clear
/// line to them), and so is the den; the herd is within 70 m of the end of
/// the third terrace; and the way's heading is never more than 35 degrees off
/// the herd's. The stretch is printed.
#[test]
fn the_descent_faces_the_shore() {
    let w = on_underfall();
    let ground = w.terrain();
    let stones = sim::stones::gather(&w.players);
    let players = w.players;
    let effects = w.effects;
    let scene = sim::aim::Scene {
        stones: &stones,
        players: &players,
        effects: &effects,
        quarry: &w.monsters,
        critters: &sim::critter::Critters::NONE,
        bred: Default::default(),
        arena: &ground,
    };
    let (hx, hz) = sim::underfall::HERD_HOME;
    let (dx, dz) = sim::underfall::DEN;
    let lp = sim::underfall::LOOP;
    // The herd at a wader's chest, the loop's west end and the den on the
    // bank at a fighter's.
    let herd = at_m(hx, chest(Fx::ratio(-70, 100)), hz);
    let stalk = at_m(hx + lp[0].0, chest(Fx::ratio(110, 100)), hz + lp[0].1);
    let den = at_m(hx + dx, chest(Fx::ratio(110, 100)), hz + dz);
    let cone = Fx::ratio(1, 9);
    let r = route();
    let x = r[2].0;
    let third = ledge::of_ledge(3);
    // The stretch: the last five metres of the third terrace -- from further
    // back its own lip hides the water: the herd comes into view five
    // metres from the edge, the loop and the den, nearer and lower, two --
    // and the plain on to the cover.
    let f3 = front(third, x);
    let mut stretch: Vec<(i32, f32, bool)> = Vec::new();
    for z in (f3 - 5)..=(f3 - 1) {
        stretch.push((z, 9.0, true));
    }
    for z in (f3 + 2)..=(f3 + 14) {
        stretch.push((z, 0.9, false));
    }
    let mut within_70 = 0;
    for &(z, y, third) in &stretch {
        let yfloor = if y > 5.0 {
            Fx::ratio((y * 100.0) as i32, 100)
        } else {
            ground.floor_below(at_m(x, Fx::from_int(130), z))
        };
        let pos = V3::new(Fx::from_int(x), yfloor, Fx::from_int(z));
        // Walking on, down the way: on the terrace, the next point of the
        // route; on the plain, straight at the herd.
        let bearing = sim::math::atan2_turns(Fx::from_int(hz - z), Fx::from_int(hx - x));
        let yaw = if y > 5.0 {
            sim::math::atan2_turns(Fx::from_int(8), Fx::from_int(-1))
        } else {
            bearing
        };
        let off = sim::math::wrap_turns(bearing.sub(yaw)).abs();
        assert!(
            off.raw() <= Fx::ratio(35, 360).raw(),
            "at ({x}, {z}) the way is {:.0} degrees off the herd",
            off.to_f32_for_render() * 360.0
        );
        // On the terrace, what is nearer and lower is hidden by its lip until
        // the last two metres.
        let near = y < 5.0 || z >= f3 - 2;
        for (what, at) in [
            ("the herd", herd),
            ("the hunter's loop", stalk),
            ("the den", den),
        ] {
            if (!near && what != "the herd") || (what == "the den" && y < 5.0) {
                // (Walking straight at the herd across the plain, the den is
                // off to the side: it was on the screen from the terrace.)
                continue;
            }
            assert!(
                sim::aim::in_view_from(pos, Fx::ZERO, yaw, at, cone, &scene),
                "at ({x}, {z}, {y}) looking along the way, {what} is not in view"
            );
        }
        let d = (((x - hx).pow(2) + (z - hz).pow(2)) as f64).sqrt();
        if third && d <= 70.0 {
            within_70 += 1;
        }
    }
    let (first, last) = (stretch.first().unwrap(), stretch.last().unwrap());
    eprintln!(
        "the stretch: from ({x}, {}) at y {} to ({x}, {}) at y {} (the third terrace's last five metres, then the plain), facing {:.0} degrees (from +x toward +z); {within_70} of {} steps of the third terrace within 70 m of the herd",
        first.0,
        first.1,
        last.0,
        last.1,
        sim::math::atan2_turns(Fx::from_int(8), Fx::from_int(-1)).to_f32_for_render() * 360.0,
        stretch.iter().filter(|s| s.2).count(),
    );
    assert!(
        within_70 >= 3,
        "the herd is within 70 m of the end of the third terrace"
    );
}

/// **The first sign stands at the foot**: the carcass is on the plain beside
/// the foot of the way down -- just out from the third terrace's front -- a
/// few metres from where the prints start.
#[test]
fn the_first_sign_stands_at_the_foot() {
    let land = layout::land();
    let ribs = layout::carcass(&land);
    assert!(ribs.len() >= 6);
    let first = sim::underfall::signs::SIGNS[0];
    let (cx, cz) = (ribs[0].min.x.to_int(), ribs[0].min.z.to_int());
    let foot = front(ledge::of_ledge(3), cx);
    assert!(
        cz > foot + 2 && cz < foot + 14,
        "the carcass at z {cz}, the terrace's front at {foot}"
    );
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
            let floor = t.floor_below(at_m(x, Fx::from_int(130), z));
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
/// Lip's face to the plain, and what each costs: nine metres, nothing, down
/// the whole way (the plain is eight under the third terrace).
#[test]
fn the_drop_table() {
    let at = ledge::of_ledge;
    let mut rows = Vec::new();
    rows.push((
        "Lip to the landing".to_string(),
        9,
        dropped_from(-16, LIP_Y, FACE + 4).0,
    ));
    for k in 0..3 {
        let x = -8;
        let y = ledge::ROCKS[at(k)].top;
        rows.push((
            format!("tier {k} to {}", k + 1),
            9,
            dropped_from(x, y, front(at(k), x) + 2).0,
        ));
    }
    let x = -8;
    let plain = atlas::underfall().relief_at(sim::atlas::lower_land(
        Fx::from_int(x),
        Fx::from_int(front(at(3), x) + 3),
    ));
    rows.push((
        "the third terrace to the plain".to_string(),
        9 - plain.to_int(),
        dropped_from(x, 9, front(at(3), x) + 2).0,
    ));
    for (name, h, cost) in &rows {
        eprintln!("drop {name:30} {h:3} m  costs {cost:3} of 1000");
        assert_eq!(*cost, 0, "{name}: a deliberate drop costs {cost}");
    }
}

/// **The start is dense** (the owner, 2026-12-08): from the spawn, the herd
/// is watchable from cover within 30 seconds of walking, for the slowest
/// mover. The route is the way down's own ([`route`]), timed at the class's
/// run speed with a second and a half for the falls; the plain is walked for
/// real from the foot to the bank behind the cover.
#[test]
fn the_herd_is_watchable_from_cover_within_thirty_seconds() {
    let r = route();
    let mut worst = 0.0f64;
    for class in sim::class::MOVERS {
        let v = sim::envelope::run_speed(class).to_f32_for_render() as f64;
        let hop = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
        // Off the rail, then every tier.
        let mut route: Vec<(f64, f64)> = vec![(-21.0, 23.8)];
        route.extend(r.iter().map(|&(x, z, _)| (x as f64, z as f64)));
        let mut metres = 0.0;
        for pair in route.windows(2) {
            metres += hop(pair[0], pair[1]);
        }
        let exit = *route.last().unwrap();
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
            Fx::from_int(130),
            Fx::from_int(at.1),
        ));
        w.players[0].pos = V3::new(Fx::from_int(at.0), y, Fx::from_int(at.1));
        let before = w.frame;
        walk(&mut w, (0, 9000), false, 3000);
        let plain = (w.frame - before) as f64 / 60.0;
        let total = up_to + plain;
        eprintln!(
            "{:14} run {v:4.1} m/s: the way down {up_to:4.1} s, plain {plain:4.1} s, spawn to cover {total:4.1} s",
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
    // What the sky's answer is over the lid: the bowl's grass.
    let land = sim::underfall::bowl::land();
    let grass = |x: Fx, z: Fx| layout::SHELF_TOP as f32 + land.height(x, z).to_f32_for_render();
    let top = |x: i32, z: i32| grass(Fx::from_int(x), Fx::from_int(z));
    // The strip that was wrong: the lid's first slice past the tongue's tip,
    // across the basin's flat floor.
    // Not under a tree column's boards (`underfall::columns`): a perch is a
    // floor of its own, 12 m up, and from under the lid it is the answer.
    let columns = sim::underfall::columns::columns();
    let under_a_column = |x: i32, z: i32| {
        columns.iter().any(|c| {
            let (dx, dz) = (c.tree.x / 100 - x, c.tree.z / 100 - z);
            dx * dx + dz * dz <= 7 * 7
        })
    };
    for x in (-100..=-12).chain(22..=100) {
        for z in [111, 112, 114] {
            if under_a_column(x, z) {
                continue;
            }
            let shore = from(x, z, 100);
            assert!(shore < 12.0, "from under the lid at ({x}, {z}): {shore}");
            let sky = from(x, z, 1000);
            assert!(
                sky >= top(x, z) - 0.01,
                "from the sky at ({x}, {z}) is the grass: {sky}"
            );
        }
    }
    // The cover's spots, the herd's room and the bank: from under the lid,
    // always the ground; from the sky, the grass where it roofs and the
    // ground where it does not.
    let (hx, hz) = sim::underfall::HERD_HOME;
    let spots = sim::underfall::cover::SPOTS
        .iter()
        .map(|&(_, x, z)| (x / 100, z / 100));
    for (x, z) in spots.chain([(hx, hz), (10, 90), (-3, 90)]) {
        assert!(from(x, z, 100) < 3.0, "from under the lid at ({x}, {z})");
        let sky = from(x, z, 1000);
        assert!(
            sky < 3.0 || sky >= top(x, z) - 0.01,
            "from the sky at ({x}, {z}): {sky}"
        );
    }
    // The herd's own room was the rent's tongue, open sky; since the owner's
    // 2026-12-16 order the pit is roofed (`sim::underfall::roof`), and from
    // the sky it is the roof's top like the rest.
    // (Off the seam between two boxes, which is at x 0.)
    let sky = ground
        .ground_under(V3::new(
            Fx::ratio(2 * hx + 1, 2),
            Fx::from_int(1000),
            Fx::ratio(2 * hz + 1, 2),
        ))
        .to_f32_for_render();
    let over = grass(Fx::ratio(2 * hx + 1, 2), Fx::ratio(2 * hz + 1, 2));
    assert!(
        (sky - over).abs() < 0.01,
        "the herd's room is under the roof: {sky}"
    );
}

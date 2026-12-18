//! **The wreck** (`sim::underfall::wreck`, row `L3-2` of `docs/world/lures.md`,
//! the one round-3 stop kept). That it is on the map and stands clear of
//! everything that grows and of the lid; that a **Novice-sized body** walks
//! it and back out of it; and that each of the Systems lead's eight
//! [`PIECES`](sim::underfall::wreck::PIECES) lies on walkable floor, outside
//! every box, and is a walk from the hulk.
//!
//! **No Novice exists in sim yet**, so the body is the weakest mover: the
//! Champion (its full held jump is the fight-space "jump", 3.9 m), driven by
//! walking and one held jump at a time and nothing else: no dodge, no
//! ability, no second press in the air (so no wall-jump). The walker checks
//! that itself: no airborne rise over [`MOST_RISE`] is ever seen, which a wall
//! kick would break. `a_novice_jumps_about_four_metres` says what the number
//! is, off the real sim.

use sim::arena::{ArenaId, Material, Solid};
use sim::atlas;
use sim::underfall::lures;
use sim::underfall::wreck as s;
use sim::underfall::{growth, layout};
use sim::{Class, Fx, Input, V3, World, valley};

/// The most an airborne body may rise over where it left the ground, metres:
/// the held jump plus a hand's width. A wall kick would add two more.
const MOST_RISE: f32 = 4.2;

fn world() -> World {
    let mut w = World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    );
    // A test of the ground, not of what lives on it: the bred creatures (round
    // four, twenty-nine homes a dozen metres apart on the floor the way down
    // lands on) would wake and hurt a walker that is being asked about a fall.
    w.bred.on = false;
    w
}

fn f(v: Fx) -> f32 {
    v.to_f32_for_render()
}

fn place(w: &mut World, x: f32, y: f32, z: f32) {
    let p = &mut w.players[0];
    p.pos = V3::new(
        Fx::ratio((x * 100.0) as i32, 100),
        Fx::ratio((y * 100.0) as i32, 100),
        Fx::ratio((z * 100.0) as i32, 100),
    );
    p.vel = V3::ZERO;
    p.grounded = true;
    p.health = 1000;
    p.fall_over = p.pos.y;
    p.ledge = sim::state::Ledge::NONE;
}

/// Put the body on the floor at a point, from above it, under the lid.
fn stand(w: &mut World, x: f32, z: f32) {
    let g = w.terrain().ground_under(V3::new(
        Fx::ratio((x * 100.0) as i32, 100),
        Fx::from_int(100),
        Fx::ratio((z * 100.0) as i32, 100),
    ));
    place(w, x, f(g) + 0.05, z);
}

fn at(w: &World) -> (f32, f32, f32) {
    let p = w.players[0].pos;
    (f(p.x), f(p.y), f(p.z))
}

fn aim_at(w: &World, to: (f32, f32)) -> u16 {
    let (x, _, z) = at(w);
    sim::math::atan2_turns(
        Fx::ratio(((to.1 - z) * 1000.0) as i32, 1000),
        Fx::ratio(((to.0 - x) * 1000.0) as i32, 1000),
    )
    .raw() as u16
}

/// The body that plays: walks at a point, and when held up (not moving for a
/// dozen frames) presses jump and holds it for the length of a held jump, then
/// lets go. Nothing else. Fails if it dies, if a jump rises more than
/// [`MOST_RISE`], or if it has not arrived in `frames`.
struct Walker {
    stuck: u32,
    hold: u32,
    leave_y: f32,
    worst: f32,
    rise: f32,
    caught: u32,
    tol2: f32,
    hang: u32,
    best: f32,
    last: (f32, f32, f32),
}

impl Walker {
    fn new(w: &World) -> Walker {
        Walker {
            stuck: 0,
            hold: 0,
            leave_y: at(w).1,
            worst: 0.0,
            rise: 0.0,
            caught: 0,
            tol2: 2.25,
            hang: 0,
            best: 0.0,
            last: at(w),
        }
    }

    fn walk(&mut self, w: &mut World, to: (f32, f32), frames: u32) -> Result<u32, String> {
        for n in 0..frames {
            let (x, y, z) = at(w);
            if (to.0 - x).powi(2) + (to.1 - z).powi(2) < self.tol2 && w.players[0].grounded {
                return Ok(n);
            }
            // Held up: no nearer to the point than a dozen frames ago (a body
            // sliding along a wall is moving and still held up).
            let d = ((to.0 - x).powi(2) + (to.1 - z).powi(2)).sqrt();
            if n == 0 {
                self.best = d;
            }
            if d < self.best - 0.01 {
                self.best = d;
                self.stuck = 0;
            } else {
                self.stuck += 1;
            }
            self.last = (x, y, z);
            if self.hold == 0 && self.stuck > 10 && w.players[0].grounded {
                self.hold = 45;
                self.stuck = 0;
            }
            // Hanging on a lip it caught: let go of the stick a moment (the
            // game climbs a fresh press), then press in.
            let hanging = w.players[0].ledge != sim::state::Ledge::NONE;
            self.hang = if hanging { self.hang + 1 } else { 0 };
            let keys = if hanging {
                if self.hang > 120 {
                    // **Hung under a roof, where there is no top to climb
                    // on to** (`Terrain::room_on_top`): pressing in does
                    // nothing, for ever. It let go of the lip only when the
                    // Brackenmaw came and hit it off (the hunter saw through
                    // walls, and arrived); a body that only walks lets go
                    // itself (2026-12-17: the hunter no longer does).
                    Input::CROUCH
                } else if self.hang % 40 < 4 {
                    0
                } else {
                    Input::W
                }
            } else if self.hold > 0 {
                self.hold -= 1;
                Input::W | Input::SPACE
            } else {
                Input::W
            };
            let aim = aim_at(w, to);
            w.advance([Input::looking_at(keys, aim, 0), Input::new(0)]);
            if w.players[0].health <= 0 {
                return Err(format!("died at {:?}", at(w)));
            }
            if w.players[0].ledge != sim::state::Ledge::NONE {
                self.caught += 1;
                // A catch starts a new rise from the hang.
                self.leave_y = at(w).1;
                self.rise = 0.0;
            }
            if w.players[0].grounded {
                if self.rise > 0.5 && std::env::var("L3_JUMPS").is_ok() {
                    println!(
                        "  jump from y {:.2} rose {:.2}, landed y {:.2} at ({:.1},{:.1}), catch frames {}",
                        self.leave_y,
                        self.rise,
                        at(w).1,
                        at(w).0,
                        at(w).2,
                        self.caught
                    );
                }
                self.leave_y = at(w).1;
                self.rise = 0.0;
            } else {
                self.rise = self.rise.max(at(w).1 - self.leave_y);
                self.worst = self.worst.max(self.rise);
            }
        }
        Err(format!(
            "did not arrive at {to:?}: at {:?} grounded {} ledge {}",
            at(w),
            w.players[0].grounded,
            w.players[0].ledge != sim::state::Ledge::NONE
        ))
    }

    fn tour(&mut self, w: &mut World, name: &str, stops: &[(f32, f32)]) {
        for (k, &p) in stops.iter().enumerate() {
            let r = self.walk(w, p, 1500);
            assert!(r.is_ok(), "{name}: to stop {k} {p:?}: {r:?}");
        }
        println!("{name}: caught a lip for {} frames", self.caught);
        assert!(
            self.worst <= MOST_RISE,
            "{name}: a jump rose {:.2} m, more than a held jump",
            self.worst
        );
    }
}

fn over(a: &Solid, b: &Solid) -> bool {
    a.min.x.raw() < b.max.x.raw()
        && a.max.x.raw() > b.min.x.raw()
        && a.min.y.raw() < b.max.y.raw()
        && a.max.y.raw() > b.min.y.raw()
        && a.min.z.raw() < b.max.z.raw()
        && a.max.z.raw() > b.min.z.raw()
}

#[test]
fn a_novice_jumps_about_four_metres() {
    let mut w = world();
    stand(&mut w, 0.0, 200.0);
    let y0 = at(&w).1;
    let mut top = 0.0f32;
    for n in 0..80 {
        let keys = if n < 40 { Input::SPACE } else { 0 };
        w.advance([Input::looking_at(keys, 0, 0), Input::new(0)]);
        top = top.max(at(&w).1 - y0);
    }
    println!("held jump: {top:.2} m");
    assert!((3.5..=4.2).contains(&top), "the held jump is {top}");
}

#[test]
fn they_stand_clear_of_everything_and_under_the_lid() {
    let land = layout::land();
    let mine = s::solids(&land);
    let mut others: Vec<Solid> = Vec::new();
    others.extend(growth::solids());
    others.extend(layout::shore(&land));
    others.extend(layout::carcass(&land));
    for b in &mine {
        assert!(b.max.y.raw() <= Fx::from_int(layout::SHELF_UNDER).raw());
        assert!(b.material != Material::Water);
        for o in &others {
            assert!(
                !over(b, o),
                "a stop's box overlaps something that grows or lies: {:?} {:?}",
                (f(b.min.x), f(b.min.y), f(b.min.z)),
                (f(b.max.x), f(b.max.y), f(b.max.z))
            );
        }
    }
}

fn cue_named(name: &str) -> lures::Cue {
    *lures::cues().iter().find(|c| c.name == name).expect(name)
}

fn reached(w: &World, name: &str) {
    let c = cue_named(name);
    let (x, y, z) = at(w);
    let (cx, cy, cz) = (f(c.at.x), f(c.at.y), f(c.at.z));
    let r = f(c.reach);
    assert!(
        (x - cx).powi(2) + (z - cz).powi(2) <= r * r && (y - cy).abs() <= r,
        "{name}: feet at {:?}, cue at {:?}",
        (x, y, z),
        (cx, cy, cz)
    );
}

#[test]
fn the_hulk_is_climbed_and_left() {
    let mut w = world();
    let (hx, hz) = (s::HULK.0 as f32, s::HULK.1 as f32);
    stand(&mut w, hx - 1.0, hz - 4.0);
    let mut k = Walker::new(&w);
    k.tol2 = 0.16;
    k.tour(
        &mut w,
        "hulk",
        &[(hx + 0.5, hz - 0.5), (hx + 0.5, hz + 1.8)],
    );
    let (_, y, _) = at(&w);
    assert!(y > 3.0, "on the planked wall: {y}");
    reached(&w, "the hulk's roof");
    k.tol2 = 2.25;
    k.tour(
        &mut w,
        "hulk out",
        &[(hx + 0.5, hz - 0.5), (hx - 1.0, hz - 4.0)],
    );
    assert!(at(&w).1 < 1.5);
}

#[test]
fn the_wreck_is_on_the_map() {
    let land = layout::land();
    let mine = s::solids(&land);
    let a = atlas::underfall();
    assert!(!mine.is_empty());
    for b in &mine {
        assert!(a.solids.contains(b), "a box of the wreck is on the map");
    }
    println!(
        "wreck boxes: {} ({} bytes each, {} total)",
        mine.len(),
        std::mem::size_of::<Solid>(),
        mine.len() * std::mem::size_of::<Solid>()
    );
}

#[test]
fn the_cues_are_named_and_reach() {
    // The wreck's own cue, and the cart's trail's first piece (`underfall_trail.rs`).
    let names: Vec<&str> = lures::cues().iter().map(|c| c.name).collect();
    assert_eq!(names, ["the hulk's roof", "the cart's trail"]);
    for c in lures::cues() {
        assert!(c.reach.raw() > 0);
    }
}

/// **Every piece lies on the floor, clear of every box, and is a walk from
/// the hulk** by a body that only walks and holds one jump.
#[test]
fn the_pieces_lie_on_walkable_floor_and_are_a_walk_from_the_hulk() {
    let land = layout::land();
    let atlas = atlas::underfall();
    let spots = s::pieces();
    let (hx, hz) = (s::HULK.0 as f32, s::HULK.1 as f32);
    assert_eq!(spots.len(), s::PIECES.len());
    for (k, (&(px, pz), p)) in s::PIECES.iter().zip(spots.iter()).enumerate() {
        // Within about 12 m of the hulk.
        let d = ((px as f32 - hx).powi(2) + (pz as f32 - hz).powi(2)).sqrt();
        assert!(d <= 12.5, "piece {k} is {d} m from the hulk");
        // On the floor: the land's own height there, not the top of a box.
        let y = f(p.y);
        let land_y = f(land.height(Fx::from_int(px), Fx::from_int(pz)));
        assert!(
            (y - land_y).abs() < 0.3,
            "piece {k} at {:?} stands at {y}, the floor is {land_y}",
            (px, pz)
        );
        // Outside every solid on the map, a body's height up.
        for b in atlas.solids.iter() {
            let inside = f(b.min.x) - 0.2 < px as f32
                && (px as f32) < f(b.max.x) + 0.2
                && f(b.min.z) - 0.2 < pz as f32
                && (pz as f32) < f(b.max.z) + 0.2
                && f(b.min.y) < y + 1.8
                && f(b.max.y) > y + 0.05;
            assert!(!inside, "piece {k} at {:?} is inside a box", (px, pz));
        }
        // Reachable on foot from the hulk's foot, there and back.
        let mut w = world();
        stand(&mut w, hx - 1.0, hz - 4.0);
        let mut walker = Walker::new(&w);
        walker.tol2 = 1.0;
        let r = walker.walk(&mut w, (px as f32, pz as f32), 2000);
        assert!(r.is_ok(), "piece {k} at {:?}: {r:?}", (px, pz));
        assert!(
            walker.worst <= MOST_RISE,
            "piece {k}: a jump rose {:.2} m",
            walker.worst
        );
        let r = walker.walk(&mut w, (hx - 1.0, hz - 4.0), 2000);
        assert!(r.is_ok(), "piece {k} back to the hulk: {r:?}");
    }
}

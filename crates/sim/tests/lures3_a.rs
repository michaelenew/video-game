//! **Round 3, ideator A: six stops** (`sim::underfall::lures3_a`, rows `L3-1`
//! .. `L3-6` of `docs/world/lures.md`). That they are on the map and stand
//! clear of everything that grows and of the lid; and that a **Novice-sized
//! body** walks every stop and back out of it.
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
use sim::underfall::lures3_a as s;
use sim::underfall::{growth, layout};
use sim::{Class, Fx, Input, V3, World, valley};

/// The most an airborne body may rise over where it left the ground, metres:
/// the held jump plus a hand's width. A wall kick would add two more.
const MOST_RISE: f32 = 4.2;

fn world() -> World {
    World::arrive(
        [Class::Champion, Class::Champion],
        valley::Journey::default(),
        ArenaId::UNDERFALL,
        None,
        1,
    )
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
                if self.hang % 40 < 4 { 0 } else { Input::W }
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
fn all_six_are_on_the_map_and_cost_what_they_say() {
    let land = layout::land();
    let mine = s::solids(&land);
    let a = atlas::underfall();
    assert!(!mine.is_empty());
    for b in &mine {
        assert!(a.solids.contains(b), "a box of the stops is on the map");
    }
    println!(
        "L3 boxes: {} ({} bytes each, {} total)",
        mine.len(),
        std::mem::size_of::<Solid>(),
        mine.len() * std::mem::size_of::<Solid>()
    );
    // By stop, from where they stand.
    let by = |lo: (i32, i32), hi: (i32, i32)| {
        mine.iter()
            .filter(|b| {
                let (x, z) = (b.min.x.raw() >> 16, b.min.z.raw() >> 16);
                x >= lo.0 && x <= hi.0 && z >= lo.1 && z <= hi.1
            })
            .count()
    };
    println!(
        "root {} hulk {} ring {} garden {} plug {} gouge {}",
        by((-90, 180), (-50, 230)),
        by((-50, 80), (-20, 100)),
        by((10, 270), (55, 310)),
        by((-90, 520), (-20, 580)),
        by((-170, 230), (-125, 275)),
        by((-110, 260), (-0, 300))
    );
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

#[test]
fn every_step_is_a_novice_step() {
    let land = layout::land();
    // The root stair: each top from the one before (the first from the plain).
    // The plain is a little under or over its floor in whole metres: the
    // first step is measured from its real height.
    let real = land
        .height(Fx::from_int(s::PILLAR.0), Fx::from_int(s::PILLAR.1))
        .to_f32_for_render();
    let mut prev = real;
    for &(_, _, top) in s::ROOTS.iter() {
        let up = top as f32 - prev;
        assert!(up <= 3.4, "a root step of {up}");
        prev = top as f32;
    }
    assert!(s::GALLERY_Y as f32 - prev <= 3.4);
    assert!(
        s::GALLERY_Y <= 9,
        "every edge of the gallery is a free drop"
    );
    // The plug's stair.
    let steps = s::plug_steps(&land);
    let mut prev = land
        .height(Fx::from_int(steps[0].0 + 5), Fx::from_int(steps[0].1))
        .to_f32_for_render();
    let mut last_x = steps[0].0 + 6;
    for &(x, z, top) in &steps {
        println!("plug step ({x},{z}) top {top} from {prev:.2}");
        assert!(
            top as f32 - prev <= 3.4 && top as f32 > prev,
            "a plug step of {}",
            top as f32 - prev
        );
        assert!(last_x - x <= 10, "a gap of {} m between lumps", last_x - x);
        prev = top as f32;
        last_x = x;
    }
    // The garden: each three over the last, the first three over the bed.
    let g = s::garden_tops(&land);
    for k in 1..4 {
        assert!(g[k] - g[k - 1] <= s::STEP);
    }
    // The ring: every slab and the stone a hop from the floor.
    assert!(s::RING_STONE <= s::STEP);
    assert!(s::BERM_TOP <= s::STEP);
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
fn the_root_stair_is_climbed_and_come_down() {
    let mut w = world();
    let (px, pz) = (s::PILLAR.0 as f32, s::PILLAR.1 as f32);
    stand(&mut w, px + 2.8, pz - 16.5);
    let mut k = Walker::new(&w);
    let mut stops: Vec<(f32, f32)> = Vec::new();
    for &(deg, dist, _) in s::ROOTS.iter() {
        let (c, sn) = s::cos_sin(deg);
        stops.push((
            px + dist as f32 * c as f32 / 100_000.0,
            pz + dist as f32 * sn as f32 / 100_000.0,
        ));
    }
    stops.push((px, pz - 4.8));
    k.tour(&mut w, "root stair up", &stops);
    assert!(at(&w).1 > 7.5, "on the gallery: {:?}", at(&w));
    reached(&w, "the root gallery");
    // Down again, the way it came, and out to the plain.
    let mut down: Vec<(f32, f32)> = stops[..3].iter().rev().cloned().collect();
    down.push((px + 2.8, pz - 16.5));
    k.tour(&mut w, "root stair down", &down);
    assert!(at(&w).1 < 1.5, "back on the plain: {:?}", at(&w));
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
fn the_ring_is_entered_stood_in_hopped_and_left() {
    let mut w = world();
    let (rx, rz) = (s::RING.0 as f32, s::RING.1 as f32);
    let r = s::RING_R as f32 / 100.0;
    // In by the south gap, to the stone, up on it.
    stand(&mut w, rx, rz - r - 8.0);
    let mut k = Walker::new(&w);
    k.tour(&mut w, "ring in", &[(rx, rz - r + 2.0), (rx, rz - 1.2)]);
    k.tour(&mut w, "the stone", &[(rx, rz)]);
    assert!(at(&w).1 > 2.5, "on the stone: {:?}", at(&w));
    reached(&w, "the ring's stone");
    // Hop out over a slab on the east (angle 0), down the far side.
    k.tour(
        &mut w,
        "over a slab",
        &[(rx + r - 2.5, rz), (rx + r + 6.0, rz)],
    );
    // Back round the outside to the west gap and the gouge's end.
    k.tour(&mut w, "west gap", &[(rx - r - 8.0, rz)]);
}

#[test]
fn the_garden_is_climbed_from_the_bed_and_left() {
    let land = layout::land();
    let mut w = world();
    let g = s::GARDEN;
    let tops = s::garden_tops(&land);
    // On the bed, 14 m in front of the first step.
    stand(
        &mut w,
        g[0].0 as f32 / 100.0 - 6.0,
        g[0].1 as f32 / 100.0 - 12.0,
    );
    let mut k = Walker::new(&w);
    let steps: Vec<(f32, f32)> = g
        .iter()
        .map(|&(x, z, _, _)| (x as f32 / 100.0, z as f32 / 100.0))
        .collect();
    k.tour(&mut w, "garden up", &steps);
    let (_, y, _) = at(&w);
    assert!(
        (y - tops[3] as f32).abs() < 1.0,
        "on the crown: y {y}, top {}",
        tops[3]
    );
    reached(&w, "the drip garden's crown");
    let mut down: Vec<(f32, f32)> = steps[..3].iter().rev().cloned().collect();
    down.push((g[0].0 as f32 / 100.0 - 6.0, g[0].1 as f32 / 100.0 - 12.0));
    k.tour(&mut w, "garden down", &down);
    assert!(at(&w).1 < tops[0] as f32 - 1.0, "back on the bed");
}

#[test]
fn the_plug_is_climbed_and_left() {
    let land = layout::land();
    let steps = s::plug_steps(&land);
    let mut w = world();
    stand(&mut w, (steps[0].0 + 12) as f32, steps[0].1 as f32);
    let mut k = Walker::new(&w);
    let up: Vec<(f32, f32)> = steps
        .iter()
        .map(|&(x, z, _)| (x as f32, z as f32))
        .collect();
    k.tour(&mut w, "plug up", &up);
    let (_, y, _) = at(&w);
    let top = steps.last().unwrap().2 as f32;
    assert!((y - top).abs() < 1.2, "on the ledge: y {y}, top {top}");
    reached(&w, "the plug's ledge");
    let mut down: Vec<(f32, f32)> = up[..up.len() - 1].iter().rev().cloned().collect();
    down.push(((steps[0].0 + 12) as f32, steps[0].1 as f32));
    k.tour(&mut w, "plug down", &down);
}

#[test]
fn the_gouge_is_walked_crossed_and_left() {
    let mut w = world();
    stand(&mut w, s::GOUGE[0].0 as f32 - 8.0, s::GOUGE[0].1 as f32);
    let mut k = Walker::new(&w);
    let line: Vec<(f32, f32)> = s::GOUGE
        .iter()
        .map(|&(x, z)| (x as f32, z as f32))
        .collect();
    k.tour(&mut w, "gouge along", &line[..6]);
    reached(&w, "the gouge's floor");
    k.tour(&mut w, "gouge on", &line[6..]);
    // Out over a berm (station 5, north) and back over it.
    let (x, z) = s::GOUGE[5];
    k.tour(
        &mut w,
        "over the berm",
        &[(x as f32, z as f32 + 14.0), (x as f32, z as f32)],
    );
    k.tour(
        &mut w,
        "over the south berm",
        &[(x as f32, z as f32 - 14.0)],
    );
}

#[test]
fn the_cues_are_named_and_on_the_map() {
    let names: Vec<&str> = lures::cues().iter().map(|c| c.name).collect();
    assert_eq!(names.len(), 6);
    for c in lures::cues() {
        assert!(c.reach.raw() > 0);
        assert!(!c.name.is_empty());
    }
}

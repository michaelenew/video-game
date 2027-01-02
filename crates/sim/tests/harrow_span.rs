//! **The Span, built** (`docs/design/plans/camp-shelf.md`; `sim::harrow::span`):
//! a ruined viaduct north of the yard that every class of `MOVERS` crosses with
//! the move its courses teach, and a directed Recruit does not.
//!
//! `span_gap.rs` measured the numbers on the yard's own gap and a lab; this
//! plays them on the real boxes of the camp's map.
//!
//! ```text
//! cargo test --release -p sim --test harrow_span -- --nocapture
//! ```

use sim::arena::cm;
use sim::class::{Class, MOVERS};
use sim::envelope as e;
use sim::harrow::span::{self, D1_EDGE, D2_EDGE, GAP};
use sim::harrow::{self, Kind};
use sim::input::Input;
use sim::salvage::{Piece, Weapon};
use sim::search::Rng;
use sim::{Fx, V3, World};

/// The middle of the deck's width, where the stair is climbed.
const LANE: i32 = -2600;

/// A class's own course, which is what makes the yard's world that class's
/// (`World::yard` seats the course's class).
fn course_of(class: Class) -> usize {
    sim::targetcourses::COURSES
        .iter()
        .position(|c| c.class == class)
        .unwrap_or_else(|| panic!("{class:?} has no course"))
}

fn camp(class: Class) -> World {
    let mut w = World::yard([class], course_of(class));
    assert_eq!(w.players[0].class, class);
    for c in w.critters.iter_mut() {
        *c = sim::critter::Critter::EMPTY;
    }
    w.players[1].health = i32::MAX / 2;
    w
}

fn at(x: i32, y: i32, z: i32) -> V3 {
    V3::new(cm(x), cm(y), cm(z))
}

/// Stand on whatever is at `(x, z)`: the floor, or the top of a block there.
/// (`ground_under` from 60 cm finds the top of a block that holds that height.)
fn put(w: &mut World, x: i32, z: i32, up: i32) {
    let mut pos = at(x, 60, z);
    pos.y = w.terrain().ground_under(pos).add(cm(up));
    e::stand(w, pos);
    w.players[0].falling_from(pos.y);
}

fn feet(w: &World) -> (i32, i32, i32) {
    let p = w.players[0].pos;
    (e::to_cm(p.x), e::to_cm(p.y), e::to_cm(p.z))
}

/// Standing on the far deck or the pad, or hanging from the far lip.
fn across(w: &World) -> bool {
    let p = &w.players[0];
    let (x, y, z) = feet(w);
    // The far deck's own ground and the pad (the pad is 3 m wider each side).
    let there = (D2_EDGE - 100..=span::PAD_END + 100).contains(&x) && (-3100..=-2200).contains(&z);
    let on = there && x >= D2_EDGE + 10 && y >= span::D2_TOP - 15;
    // Hanging from a pier's top (its slab over it, nowhere to climb to) is not
    // a catch of the deck: the hands must be at the deck's top.
    on || (p.ledge.is_some() && there && y >= span::D2_TOP - 260)
}

// ------------------------------------------------------------------ the table

#[test]
fn the_span_stands_where_the_plan_says() {
    assert_eq!(GAP, 1200, "the gap, centimetres");
    assert_eq!(span::D2_TOP - span::D1_TOP, 200, "the far deck is 2.0 m up");
    assert_eq!(span::ROWS.len(), 23);
    // Every box is the Span's, and the comb's piers stand where their slab is.
    for r in span::ROWS {
        assert!(matches!(
            r.kind,
            Kind::Span | Kind::SpanSlab | Kind::SpanPier
        ));
    }
    // The four piers fill a lip's width edge to edge, 66 or 67 cm apart.
    for k in 0..span::PIERS - 1 {
        let slot = span::pier_z(k + 1).0 - span::pier_z(k).1;
        assert!((60..=70).contains(&slot), "slot {slot}");
    }
    assert_eq!(span::pier_z(0).0, span::Z_NORTH);
    assert_eq!(span::pier_z(span::PIERS - 1).1, span::Z_SOUTH);
    // The stair: every step from the floor is inside one held jump (3.9 m)
    // with at least 1.5 m to spare, even over a metre of mound.
    let steps = [
        span::S1_TOP,
        span::S2_TOP - span::S1_TOP,
        span::D1_TOP - span::S2_TOP,
    ];
    for s in steps {
        assert!(s <= 250, "a step of {s}");
    }
    // The through road keeps 4 m or more off the deck's south side.
    let road_z = harrow::land::EAST
        .iter()
        .filter(|p| (span::S1_WEST - 500..=span::PAD_END + 500).contains(&p.0))
        .map(|p| p.1)
        .max()
        .unwrap();
    assert!(
        span::Z_NORTH - 0 < 0 && (span::Z_SOUTH - road_z).abs() >= 400,
        "{road_z}"
    );
}

// ------------------------------------------------------------------ the stair

/// A taught move's script: `(frame after the takeoff, button, hold, pitch)`;
/// space is held from the takeoff.
type Script = &'static [(u32, u16, u32, i16)];

/// The moves each class's courses teach, as `span_gap.rs` found them.
const MOVES: [(Class, Script); 5] = [
    (Class::Champion, &[(1, Input::RIGHT, 2, 0)]),
    (Class::Elementalist, &[(1, Input::RIGHT, 2, 0)]),
    (Class::DualMage, &[(16, Input::RIGHT, 2, 0)]),
    // Her zip is not a script of the air: see `zip` (cast from the lip).
    (Class::BloodMage, &[]),
    (
        Class::ShadowReaver,
        &[(24, Input::LEFT, 2, 0), (87, Input::MIDDLE, 2, 0)],
    ),
];

/// One frame of walking east along the lane, jumping at each face of the
/// stair: the way a person climbs it. `None` above the first deck's top.
fn stair(w: &World) -> Option<u16> {
    let p = &w.players[0];
    let (x, y, _) = feet(w);
    if y >= span::D1_TOP - 15 {
        return None;
    }
    let mut bits = Input::W;
    for (face, top) in [
        (span::S1_WEST, span::S1_TOP),
        (span::S1_EAST, span::S2_TOP),
        (span::S2_EAST, span::D1_TOP),
    ] {
        if x >= face - 170 && x <= face + 30 && y < top && (p.grounded || p.vel.y.raw() > 0) {
            bits |= Input::SPACE;
        }
    }
    Some(bits)
}

/// The walk up the stair from the floor, then the class's move off the first
/// deck's lip; the margin or the failure.
fn cross(class: Class, script: Script, from_x: i32, d: i32, cap: u32) -> Result<u32, String> {
    let mut w = camp(class);
    put(&mut w, from_x, LANE, 0);
    let mut jumped: Option<u32> = None;
    for f in 0..cap {
        let p = w.players[0];
        if class == Class::DualMage && jumped.is_some() {
            e::set_bars(&mut w, Fx::from_int(80));
        }
        let bits;
        let mut pitch = 0i16;
        match stair(&w) {
            Some(b) => bits = b,
            None => {
                let mut b = Input::W;
                let ahead = p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= cm(D1_EDGE - d).raw();
                if jumped.is_none() && ahead {
                    jumped = Some(f);
                }
                if let Some(j) = jumped {
                    b |= Input::SPACE;
                    let a = f - j + 1;
                    for &(at, button, hold, look) in script {
                        if a >= at && a < at + hold {
                            b |= button;
                            pitch = look;
                        }
                    }
                }
                bits = b;
            }
        }
        e::tick(&mut w, Input::looking_at(bits, 0, pitch));
        if across(&w) {
            return Ok(f);
        }
        if w.players[0].pos.y.raw() < cm(-100).raw() {
            return Err(format!("fell at frame {f}, x {:?}", feet(&w)));
        }
    }
    Err(format!("never across, at {:?}", feet(&w)))
}

#[test]
fn every_mover_climbs_the_stair_and_crosses_the_gap_with_the_move_its_courses_teach() {
    let mut failed = Vec::new();
    for (class, script) in MOVES {
        assert!(MOVERS.contains(&class));
        // From the lip's own edge, and from 3.9 m back: the gap with the
        // margin the yard's 15.9 m flight gave (`span_gap.rs`).
        for d in [0, 300] {
            let got = if class == Class::BloodMage {
                // Stand `d` + 1 m back of the lip, cast at the far top, zip.
                zip(100 + d, 50, 6)
            } else {
                cross(class, script, -1500, d, 900)
            };
            match got {
                Ok(f) => println!("{class:?} across at frame {f}, off {d} cm back"),
                Err(why) => failed.push(format!("{class:?} (off {d} back): {why}")),
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

// ----------------------------------------------------------------- the Recruit

/// The Recruit's script in the air, off the first deck's lip: a swing (the
/// left click, bare hands or the spear) and an air-dodge at these frames
/// after the takeoff (0: none).
#[derive(Clone, Copy, Debug)]
struct R {
    spear: bool,
    jab: u32,
    dodge: u32,
}

impl R {
    /// The best the lab found (`span_gap.rs`), bare hands and with the spear.
    const BARE: R = R {
        spear: false,
        jab: 39,
        dodge: 66,
    };
    const SPEAR: R = R {
        spear: true,
        jab: 36,
        dodge: 67,
    };
    const PLAIN: R = R {
        spear: false,
        jab: 0,
        dodge: 0,
    };

    fn bits(self, a: u32) -> u16 {
        let mut bits = Input::SPACE | Input::W;
        if a == self.jab {
            bits |= Input::LEFT;
        }
        if self.dodge > 0 && a == self.dodge {
            bits |= Input::SHIFT;
        }
        bits
    }
}

/// What a run ended as: across, and the farthest the feet got (centimetres
/// along the deck) before they came down short.
struct Ran {
    across: bool,
    farthest: i32,
    /// The highest the feet were once the body was against the far face
    /// (x 2740 or more); 0 if it never was.
    at_the_face: i32,
}

/// The stair, then a jump off the lip `d` cm early with the script `bits`
/// (frames since the takeoff -> buttons) for `frames` frames.
fn recruit_from_the_stair(
    spear: bool,
    d: i32,
    bits: &mut dyn FnMut(u32) -> u16,
    frames: u32,
) -> Ran {
    let mut w = camp(Class::Recruit);
    if spear {
        w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
    }
    put(&mut w, -1500, LANE, 0);
    let mut jumped: Option<u32> = None;
    let mut farthest = 0;
    let mut y_face = 0;
    for f in 0..900 + frames {
        let p = w.players[0];
        let b = match stair(&w) {
            Some(b) => b,
            None => {
                if jumped.is_none()
                    && p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= cm(D1_EDGE - d).raw()
                {
                    jumped = Some(f);
                }
                jumped.map_or(Input::W, |j| bits(f - j + 1))
            }
        };
        e::tick(&mut w, Input::looking_at(b, 0, 0));
        if across(&w) {
            return Ran {
                across: true,
                farthest: feet(&w).0,
                at_the_face: y_face.max(span::D2_TOP),
            };
        }
        let (x, y, _) = feet(&w);
        if jumped.is_some() && y > 0 {
            farthest = farthest.max(x);
            if x >= D2_EDGE - 60 {
                y_face = y_face.max(y);
            }
        }
        if let Some(j) = jumped
            && f - j > frames
        {
            break;
        }
        if y < -100 {
            break;
        }
    }
    Ran {
        across: false,
        farthest,
        at_the_face: y_face,
    }
}

#[test]
fn the_directed_recruit_never_crosses_and_reaches_the_far_face_too_low_to_be_caught() {
    // A body against the far face is caught by the lip if its feet are within
    // the hands' reach under the deck's top (2.3 m, `span_gap.rs`).
    let catch = span::D2_TOP - 230;
    let (mut tried, mut highest, mut worst) = (0, 0, String::new());
    let mut farthest = 0;
    for spear in [false, true] {
        for d in [0, 15, 30, 60, 120] {
            for jab in std::iter::once(0).chain((26..=50).step_by(2)) {
                for dodge in std::iter::once(0).chain((50..=75).step_by(3)) {
                    let r = R { spear, jab, dodge };
                    let out = recruit_from_the_stair(spear, d, &mut |a| r.bits(a), 260);
                    tried += 1;
                    assert!(!out.across, "{r:?} crossed from {d} cm early");
                    farthest = farthest.max(out.farthest);
                    if out.at_the_face > highest {
                        highest = out.at_the_face;
                        worst = format!("{r:?} from {d} cm early");
                    }
                }
            }
        }
    }
    println!(
        "{tried} scripts: the farthest got to x {farthest} (the face stops a body at {}); \
         at the face the highest feet were {highest} cm ({worst}), the catch begins at {catch}: {} cm to spare",
        D2_EDGE - 50,
        catch - highest
    );
    assert!(catch - highest >= 90, "{} cm to spare", catch - highest);
    for r in [R::BARE, R::SPEAR, R::PLAIN] {
        let out = recruit_from_the_stair(r.spear, 0, &mut |a| r.bits(a), 260);
        println!(
            "{r:?}: farthest x {}, feet at the face {}",
            out.farthest, out.at_the_face
        );
        assert!(!out.across, "{r:?}");
    }
}

// ------------------------------------------------------------------ the comb

/// The most of a face that the camp's own solids cover behind a body pressed
/// to `x` of a lip, over every height and place along it, centimetres.
fn most_face(w: &World, x: i32, normal: i32, top: i32) -> i32 {
    let ground = w.terrain();
    let r = sim::tuning::body_radius();
    let h = sim::tuning::body_height();
    let half = sim::tuning::wall_face_wide().mul(Fx::ratio(1, 2));
    let n = V3::new(Fx::from_int(normal), Fx::ZERO, Fx::ZERO);
    let x = if normal > 0 {
        cm(x).add(r).add(cm(2))
    } else {
        cm(x).sub(r).sub(cm(2))
    };
    let mut most = 0;
    for y in (0..top).step_by(10) {
        for z in (span::Z_NORTH..=span::Z_SOUTH).step_by(5) {
            let at = V3::new(x, cm(y), cm(z));
            most = most.max(e::to_cm(ground.wall_face(at, n, r, h, half)));
        }
    }
    most
}

#[test]
fn the_gaps_two_faces_are_never_a_wall_on_the_real_map() {
    let w = camp(Class::Recruit);
    let high = e::to_cm(sim::tuning::wall_face_high());
    let near = most_face(&w, D1_EDGE, 1, span::D1_TOP);
    let far = most_face(&w, D2_EDGE, -1, span::D2_TOP);
    println!("face covered: first lip {near} cm, far lip {far} cm, a wall from {high}");
    assert!(near < high && far < high, "{near} {far}");
}

// ------------------------------------------------------------------- the flail

/// Every button at random while facing `yaw`, `frames` frames; true if the
/// body ever stood on the far deck or the pad, or hung from the far lip.
fn flail(w: &mut World, rng: &mut Rng, yaw: u16, frames: u32) -> bool {
    let mut keys = Input::W;
    for n in 0..frames {
        if n % 8 == 0 {
            keys = Input::W | ((rng.draw() as u32) as u16);
            keys &= !Input::S;
        }
        let pitch = ((rng.draw() as u32) % 12000) as i16 - 2000;
        e::tick(w, Input::looking_at(keys, yaw, pitch));
        if across(w) {
            return true;
        }
    }
    false
}

#[test]
fn a_flail_from_the_trench_the_stair_and_the_descent_never_tops_the_far_deck() {
    // The ricochet and the wall jump: random buttons for 15 s from where a
    // Recruit can be, in every direction the deck's faces allow.
    let starts: [(&str, i32, i32, i32); 9] = [
        ("the trench under the gap", 2200, LANE, 0),
        ("the trench, north side", 2200, -2950, 0),
        ("the trench, south side", 2200, -2250, 0),
        ("the first block", -200, LANE, 0),
        ("the second block", 200, LANE, 0),
        ("the first deck's lip", 1500, LANE, 0),
        ("the descent block", 4900, -2600, 0),
        ("the floor east of the pad", 5600, -2600, 0),
        ("the far deck's own ground, north", 3400, -3100, 0),
    ];
    let mut rng = Rng(0x5EA1);
    let mut tried = 0;
    for (name, x, z, y) in starts {
        for seed in 0..60u32 {
            let mut w = camp(Class::Recruit);
            if seed % 2 == 0 {
                w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
            }
            put(&mut w, x, z, y);
            // Toward the far lip from the west, and the other ways round.
            let yaw = (seed.wrapping_mul(7919) as u16).wrapping_mul(13);
            assert!(
                !flail(&mut w, &mut rng, yaw, 900),
                "{name}, seed {seed}: across at {:?}",
                feet(&w)
            );
            tried += 1;
        }
    }
    println!("{tried} flails of 900 frames: none across");
}

#[test]
fn a_directed_recruit_cannot_climb_the_descent_or_the_far_decks_faces() {
    // From the descent block (2.0 m), at the pad's 7.0 m face; and from the
    // floor at the far deck's sides (9.0 m): run at the face from `back`, jump,
    // the stroke or the dodge at a frame, a second jump as it is touched.
    let mut tried = 0;
    let mut climbed: Vec<String> = Vec::new();
    for (name, x, z, y, yaw, face) in [
        ("descent to the pad", 5100, -2600, 200, 32768u16, 4600),
        (
            "south side of the far deck",
            3400,
            -2000,
            0,
            49152u16,
            -2400,
        ),
    ] {
        for back in (100..=500).step_by(100) {
            for jump_at in [0u32, 6, 12, 20] {
                for extra in [0u32, 10, 20, 30, 40] {
                    for dodge in [0u32, 20, 40, 60] {
                        let mut w = camp(Class::Recruit);
                        let (sx, sz) = if name.starts_with("descent") {
                            (face + back, z)
                        } else {
                            (x, face + back)
                        };
                        put(&mut w, sx, sz, 0);
                        let _ = y;
                        for f in 0..360u32 {
                            let mut b = Input::W;
                            if f >= jump_at && f < jump_at + 40 {
                                b |= Input::SPACE;
                            }
                            if f == jump_at + extra + 20 {
                                b |= Input::LEFT;
                            }
                            if dodge > 0 && f == jump_at + dodge {
                                b |= Input::SHIFT;
                            }
                            if f >= jump_at + extra + 25 && f < jump_at + extra + 28 {
                                b |= Input::SPACE;
                            }
                            e::tick(&mut w, Input::looking_at(b, yaw, 0));
                            if across(&w) {
                                climbed.push(format!("{name}: back {back}, jump {jump_at}, extra {extra}, dodge {dodge}: across at {:?}", feet(&w)));
                                break;
                            }
                        }
                        tried += 1;
                    }
                }
            }
        }
    }
    println!(
        "{tried} directed tries at the faces; {} climbed, first {:?}",
        climbed.len(),
        climbed.first()
    );
    assert!(
        climbed.is_empty(),
        "{} climbs: {:#?}",
        climbed.len(),
        &climbed[..climbed.len().min(8)]
    );
}

// -------------------------------------------------------- the stair, and the fall

#[test]
fn every_face_of_the_stair_is_climbed_from_the_floor_by_a_running_jump() {
    // The three faces (first block from the floor, second from the first,
    // first deck from the second), and the descent block from the floor,
    // each run at from 1 to 8 m and a bearing either side.
    for (name, from_y, face, top, run_from) in [
        ("first block", 0, span::S1_WEST, span::S1_TOP, -1200),
        (
            "second block",
            span::S1_TOP,
            span::S1_EAST,
            span::S2_TOP,
            -200,
        ),
        ("first deck", span::S2_TOP, span::S2_EAST, span::D1_TOP, 200),
    ] {
        for bearing in [-25i32, 0, 25] {
            for back in [150, 400, 800] {
                let mut w = camp(Class::Recruit);
                let (sx, sz) = (face - back, LANE);
                put(&mut w, sx.max(run_from.min(face - 150)), sz, 0);
                let _ = from_y;
                let yaw = (bearing * 65536 / 360) as u16;
                let mut up = false;
                for f in 0..240u32 {
                    let near = (face - feet(&w).0).abs() < 220;
                    let b = Input::W | if near { Input::SPACE } else { 0 };
                    e::tick(&mut w, Input::looking_at(b, yaw, 0));
                    let (x, y, _) = feet(&w);
                    if x >= face && y >= top - 15 || w.players[0].ledge.is_some() {
                        up = true;
                        break;
                    }
                    let _ = f;
                }
                assert!(
                    up,
                    "{name}: {back} cm back at {bearing} degrees, ended at {:?}",
                    feet(&w)
                );
            }
        }
    }
}

#[test]
fn the_fall_from_the_gap_costs_nothing_and_the_way_back_is_short() {
    let mut w = camp(Class::Recruit);
    put(&mut w, -1500, LANE, 0);
    let before = w.players[0].health;
    // Up the stair and straight off the lip: no jump.
    let mut fell_at = None;
    for f in 0..1400u32 {
        let b = stair(&w).unwrap_or(Input::W);
        e::tick(&mut w, Input::looking_at(b, 0, 0));
        if feet(&w).0 > D1_EDGE + 200 && feet(&w).1 < 100 {
            fell_at = Some(f);
            break;
        }
    }
    let fell = fell_at.expect("walked off the lip and landed in the trench");
    for _ in 0..30 {
        e::tick(&mut w, Input::default());
    }
    assert_eq!(w.players[0].health, before, "a drop of 7 m costs nothing");
    // And back to the first block's foot: sideways out of the trench, west,
    // in again.
    let mut frames = 0u32;
    for goal in [(feet(&w).0, -2100), (-900, -2100), (-900, LANE)] {
        while (feet(&w).0 - goal.0).abs() + (feet(&w).2 - goal.1).abs() > 150 && frames < 2400 {
            let (x, _, z) = feet(&w);
            let yaw = sim::math::atan2_turns(cm(goal.1 - z), cm(goal.0 - x)).raw() as u16;
            e::tick(&mut w, Input::looking_at(Input::W, yaw, 0));
            frames += 1;
        }
    }
    println!(
        "fell at frame {fell}; walked back in {:.1} s",
        f64::from(frames) / 60.0
    );
    assert!(frames < 15 * 60, "{frames} frames to walk back");
}

#[test]
#[ignore = "prints each mover's reach off the lip, for the script table"]
fn explore_reach() {
    for (class, script) in MOVES {
        let mut out = String::new();
        for d in (0..=420).step_by(30) {
            out += if cross(class, script, -1500, d, 900).is_ok() {
                "#"
            } else {
                "."
            };
        }
        println!("REACH {class:?}: {out}  (off the lip 0..420 cm back, step 30)");
    }
}

/// The Blood mage's zip from a standing start on the first deck, `back` cm
/// before the lip: the scythe cast (right button held) at the far top, the
/// left button tapped to zip to it, space as she arrives
/// (hunt's `course_plans/blood.rs` ZIP). Did she end on the far deck?
fn zip(back: i32, cast: u32, gap: u32) -> Result<u32, String> {
    let mut w = camp(Class::BloodMage);
    put(&mut w, -1500, LANE, 0);
    // Up the stair first.
    for _ in 0..600 {
        match stair(&w) {
            Some(b) => e::tick(&mut w, Input::looking_at(b, 0, 0)),
            None => break,
        }
    }
    let mark = at(D1_EDGE - back, 0, LANE);
    // Walk to the mark.
    for _ in 0..600 {
        let x = feet(&w).0;
        if x >= D1_EDGE - back {
            break;
        }
        e::tick(&mut w, Input::looking_at(Input::W, 0, 0));
    }
    let _ = mark;
    e::tick(&mut w, Input::looking_at(0, 0, 0));
    for _ in 0..30 {
        e::tick(&mut w, Input::looking_at(0, 0, 0));
    }
    let far = at(D2_EDGE + 30, span::D2_TOP, LANE);
    let plan: [(u32, u16); 6] = [
        (cast, Input::RIGHT),
        (2, Input::LEFT),
        (gap, 0),
        (26, Input::SPACE | Input::W),
        (14, 0),
        (60, Input::W),
    ];
    let mut f = 0;
    for (n, bits) in plan {
        for _ in 0..n {
            let (yaw, pitch) = e::look_at(&w, far);
            e::tick(&mut w, Input::looking_at(bits, yaw, pitch));
            f += 1;
            if across(&w) {
                return Ok(f);
            }
        }
    }
    for _ in 0..200 {
        e::tick(&mut w, Input::looking_at(Input::W, 0, 0));
        f += 1;
        if across(&w) {
            return Ok(f);
        }
    }
    Err(format!("at {:?}", feet(&w)))
}

#[test]
#[ignore = "how the Blood mage's zip was found"]
fn explore_zip() {
    for back in [0, 100, 300, 600] {
        for cast in (10..=60).step_by(10) {
            for gap in [0u32, 6, 12, 24] {
                println!(
                    "ZIPR back {back} cast {cast} gap {gap}: {:?}",
                    zip(back, cast, gap)
                );
            }
        }
    }
}

#[test]
#[ignore = "traces the climb of the descent"]
fn explore_descent() {
    let mut w = camp(Class::Recruit);
    put(&mut w, 4700, -2600, 0);
    for f in 0..200u32 {
        let mut b = Input::W;
        if f < 40 {
            b |= Input::SPACE;
        }
        if f == 20 {
            b |= Input::LEFT;
        }
        e::tick(&mut w, Input::looking_at(b, 32768, 0));
        let (x, y, z) = feet(&w);
        let p = &w.players[0];
        if f % 4 == 0 {
            println!(
                "TR f{f} ({x},{y},{z}) ledge {} act {:?} grounded {}",
                p.ledge.is_some(),
                p.action,
                p.grounded
            );
        }
    }
}

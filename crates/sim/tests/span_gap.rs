//! **The Span's gap, measured** (`docs/design/plans/camp-shelf.md` section 1):
//! what a directed Recruit and every mover do with a gap whose far deck is
//! 2.0 m above the takeoff, and the width that keeps the first out and the
//! second in.
//!
//! No arena can be stood up by a test (`ArenaId` indexes a static table), so
//! the numbers come from three real places, and each says which:
//!
//! * **The lab replay** (`sim::envelope`, the instrument the plan's table
//!   used): a scripted run and jump off the 40 m runway's edge, the whole path
//!   kept, replayed against a ledge 2.0 m above the edge at each gap. The
//!   Recruit's moves do not read the ground, so this is its measure. Its
//!   "caught" rule is **generous** (front at the face, feet within the hands'
//!   2.3 m; it does not ask whether the body is free to act), so it is an
//!   upper bound.
//! * **The yard's west screen**, a real ledge (2.5 m, 0.6 m thick) jumped to
//!   from the floor by a Recruit: the calibration. The replay says 10.5 m for
//!   the same script family at that rise; the game says 9.8 m.
//! * **The yard's own gap**: 12 m, the 3 m top to the 5 m top (+2.0 m), floor
//!   below. Every mover's taught move crosses it, played here also from 3.9 m
//!   further back (a 15.9 m flight), and the Recruit's best does not.
//!
//! The faces' comb is checked against `Terrain::wall_face`, the one rule that
//! makes a face a wall (slid on, jumped off).
//!
//! How the Recruit's scripts were found: `cargo test -p sim --release --test
//! span_gap -- --ignored --nocapture search`.

use sim::arena::{self, Arena, ArenaId, Bounds, Material, Solid, Terrain, cm};
use sim::class::Class;
use sim::envelope::{self as e, Path};
use sim::input::Input;
use sim::salvage::{Piece, Weapon};
use sim::{Fx, V3, World};

/// The far deck's rise over the takeoff, centimetres.
const RISE: i32 = 200;
/// **The chosen gap**, centimetres: the yard's own.
const GAP: i32 = 1200;

// ------------------------------------------------------------------ the Recruit

/// The Recruit's script: run, jump on the last frame (space held), a swing
/// (the left click: bare hands, or the spear) and an air-dodge at these frames
/// after the takeoff (0: none).
#[derive(Clone, Copy, Debug)]
struct R {
    spear: bool,
    jab: u32,
    dodge: u32,
}

impl R {
    /// The best found, bare hands.
    const BARE: R = R {
        spear: false,
        jab: 39,
        dodge: 66,
    };
    /// The best found, with the spear.
    const SPEAR: R = R {
        spear: true,
        jab: 36,
        dodge: 67,
    };
    /// The jump and nothing else.
    const PLAIN: R = R {
        spear: false,
        jab: 0,
        dodge: 0,
    };

    /// The buttons `a` frames after the takeoff (the first is 1).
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

    /// The buttons at frame `f` of a run whose takeoff is `jumped`.
    fn at(self, jumped: Option<u32>, f: u32) -> u16 {
        jumped.map_or(Input::W, |j| self.bits(f - j + 1))
    }
}

fn give_the_spear(w: &mut World) {
    w.players[0].kit.take(Piece::Weapon(Weapon::Spear)).unwrap();
}

/// The script off the lab runway's edge, the feet kept relative to it.
fn lab_path(r: R) -> Path {
    let mut w = e::lab(Class::Recruit);
    if r.spear {
        give_the_spear(&mut w);
    }
    let (edge, top, z) = arena::lab::RUNWAY;
    let (edge, top, z) = (cm(edge), cm(top), cm(z));
    e::stand(&mut w, V3::new(edge.sub(Fx::from_int(30)), top, z));
    let mut jumped: Option<u32> = None;
    let mut out = Vec::new();
    for f in 0..600u32 {
        let p = w.players[0];
        if jumped.is_none() && p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= edge.raw() {
            jumped = Some(f);
        }
        e::tick(&mut w, e::ahead(r.at(jumped, f)));
        let at = w.players[0].pos;
        out.push(V3::new(at.x.sub(edge), at.y.sub(top), Fx::ZERO));
        if at.y.raw() < top.sub(Fx::from_int(25)).raw() {
            break;
        }
    }
    out
}

/// (landed, caught) widest gap in centimetres at a rise, from the replay.
fn lab_reach(r: R, rise: i32) -> (i32, i32) {
    let p = lab_path(r);
    let landed = e::widest(std::slice::from_ref(&p), cm(rise)).map_or(0, e::to_cm);
    let caught = e::widest_caught(std::slice::from_ref(&p), cm(rise)).map_or(0, e::to_cm);
    (landed, caught)
}

/// A Recruit in the yard: the Champion's course world with the seat made a
/// Recruit (the same grid, and the Novice's hands).
fn recruit_in_yard(r: R) -> World {
    let mut w = yard(Class::Champion);
    w.players[0].class = Class::Recruit;
    if r.spear {
        give_the_spear(&mut w);
    }
    w
}

/// The script from the floor, taking off `gap` cm before the west screen's
/// face (top 2.5 m, 0.6 m thick): standing on it, or hanging from it?
fn screen_crossed(r: R, gap: i32) -> bool {
    let mut w = recruit_in_yard(r);
    let floor = w
        .terrain()
        .ground_under(V3::new(cm(-500 - gap), cm(5), cm(-800)));
    e::stand(&mut w, V3::new(cm(-500 - gap - 1200), floor, cm(-800)));
    let mut jumped: Option<u32> = None;
    for f in 0..400u32 {
        let p = w.players[0];
        if jumped.is_none() && p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= cm(-500 - gap).raw() {
            jumped = Some(f);
        }
        e::tick(&mut w, e::ahead(r.at(jumped, f)));
        let p = &w.players[0];
        let (x, y) = (p.pos.x.raw(), p.pos.y.raw());
        let on_top = x >= cm(-505).raw() && x <= cm(-435).raw() && y >= cm(245).raw();
        let hanging = p.ledge.is_some() && x > cm(-620).raw() && y > cm(50).raw();
        if on_top || hanging {
            return true;
        }
    }
    false
}

/// The script from the yard's 3 m top, taking off `d` cm before its lip (the
/// 5 m top's face is then 1200 + `d` cm on): over that top, or hanging from
/// it, at the end?
fn recruit_crossed_yard(r: R, d: i32) -> bool {
    let mut w = recruit_in_yard(r);
    e::stand(&mut w, V3::new(cm(110), cm(300), cm(-800)));
    let mut jumped: Option<u32> = None;
    for f in 0..480u32 {
        let p = w.players[0];
        if jumped.is_none() && p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= cm(500 - d).raw() {
            jumped = Some(f);
        }
        e::tick(&mut w, e::ahead(r.at(jumped, f)));
        let p = &w.players[0];
        if over_the_far_top(&w) || (p.ledge.is_some() && p.pos.x.raw() > cm(1500).raw()) {
            return true;
        }
        if p.pos.y.raw() < cm(-100).raw() {
            return false;
        }
    }
    false
}

#[test]
fn a_directed_recruit_reaches_past_nine_metres_and_not_the_yards_twelve() {
    // The jump alone: the plan's 5.9 landed, 6.7 caught.
    assert_eq!(lab_reach(R::PLAIN, RISE), (590, 677), "plain");
    // Directed: a swing in the air on the way down and the air-dodge late,
    // caught at the lip. The plan's table (the jump and the dodge only) missed
    // the swing, which is worth 2.5 m.
    assert_eq!(lab_reach(R::BARE, RISE), (820, 1089), "bare hands");
    assert_eq!(lab_reach(R::SPEAR, RISE), (730, 955), "spear");
    // Swept about the best, nothing beats it.
    let mut best = (0, 0);
    for jab in 26..=50u32 {
        for dodge in std::iter::once(0).chain(50..=75u32) {
            let (l, c) = lab_reach(
                R {
                    spear: false,
                    jab,
                    dodge,
                },
                RISE,
            );
            best = (best.0.max(l), best.1.max(c));
        }
    }
    assert_eq!(best, (890, 1089), "the sweep's best (landed, caught)");
    // The hands reach another 0.2 m past the body (`ledge_reach`): the bound
    // on what the game lets it hold. The chosen gap clears it by 0.9 m.
    let bound = best.1 + e::to_cm(sim::tuning::ledge_reach());
    assert!(GAP - bound >= 90, "the gap {GAP} vs the bound {bound}");
    // The plan's 9.0 m and 8.8 m are inside it, by more than a metre.
    assert!(best.1 - 900 >= 150 && best.1 - 880 >= 150);
    // In the game, in the yard's own 12 m, none of them crosses.
    for r in [R::BARE, R::SPEAR, R::PLAIN] {
        assert!(!recruit_crossed_yard(r, 0), "{r:?}");
    }
}

#[test]
fn the_games_own_ledge_holds_a_recruit_to_less_than_the_replay_says() {
    // Calibration: the yard's west screen, 2.5 m over the floor it is jumped
    // from. The game lets this script reach 9.8 m (a sweep of its two frames
    // finds no more) and the replay's bound for it is 10.5: it overstates by
    // 0.7 m.
    let r = R {
        spear: false,
        jab: 36,
        dodge: 58,
    };
    assert!(screen_crossed(r, 980), "9.8 m to a 2.5 m ledge");
    assert!(!screen_crossed(R::PLAIN, 900), "the jump alone");
    // Some script of the family crosses 9.4 m (a swing at 38, no dodge), and
    // none of them 10.0: a swing from 30 to 45, a dodge from 50 to 75 or none.
    let family = |gap: i32| {
        (30..=45u32).any(|jab| {
            std::iter::once(0).chain(50..=75u32).any(|dodge| {
                screen_crossed(
                    R {
                        spear: false,
                        jab,
                        dodge,
                    },
                    gap,
                )
            })
        })
    };
    assert!(family(940), "9.4 m");
    assert!(!family(1000), "10.0 m");
    let bound = lab_reach(r, 250).1;
    assert!((980..=1060).contains(&bound), "the replay bound {bound}");
}

// ------------------------------------------------------------------- the movers

fn yard(class: Class) -> World {
    let slug = match class {
        Class::Champion => "sword",
        Class::ShadowReaver => "reave",
        Class::Elementalist => "stone",
        Class::DualMage => "dark",
        Class::BloodMage => "claw",
        _ => panic!("{class:?} has no course"),
    };
    let mut w = World::yard([class], sim::targets::named(slug).unwrap());
    w.players[1].health = i32::MAX / 2;
    w
}

/// Feet at the far top's level or above, over it and past its face.
fn over_the_far_top(w: &World) -> bool {
    let p = &w.players[0];
    p.pos.x.raw() >= cm(1750).raw()
        && p.pos.x.raw() <= cm(2100).raw()
        && p.pos.z.raw() >= cm(-900).raw()
        && p.pos.z.raw() <= cm(-500).raw()
        && p.pos.y.raw() >= cm(495).raw()
}

/// A taught move's script: `(frame after the takeoff, button, hold, pitch)`;
/// space is held from the takeoff.
type Script = &'static [(u32, u16, u32, i16)];

/// The moves each class's courses teach, as they are pressed in the air.
const MOVES: [(Class, &str, Script); 5] = [
    (
        Class::Champion,
        "space and right click together (the spear jump)",
        &[(1, Input::RIGHT, 2, 0)],
    ),
    (
        Class::Elementalist,
        "space and right click together (the updraft)",
        &[(1, Input::RIGHT, 2, 0)],
    ),
    (
        Class::DualMage,
        "right click at 16 (light), bars set at 80",
        &[(16, Input::RIGHT, 2, 0)],
    ),
    (
        Class::BloodMage,
        "left at 24 (the rising rend), middle at 96 looking 50 degrees down",
        &[(24, Input::LEFT, 2, 0), (96, Input::MIDDLE, 2, -9000)],
    ),
    (
        Class::ShadowReaver,
        "left at 24 (the fan), middle at 87 (the blades)",
        &[(24, Input::LEFT, 2, 0), (87, Input::MIDDLE, 2, 0)],
    ),
];

/// A mover's move from the yard's 3 m top, taking off `d` cm before its lip:
/// the far top's face is 1200 + `d` cm on.
fn crossed_yard(class: Class, script: Script, d: i32) -> bool {
    let mut w = yard(class);
    e::stand(&mut w, V3::new(cm(110), cm(300), cm(-800)));
    let mut jumped: Option<u32> = None;
    for f in 0..480u32 {
        let p = w.players[0];
        if class == Class::DualMage {
            e::set_bars(&mut w, Fx::from_int(80));
        }
        let mut bits = Input::W;
        let mut pitch = 0i16;
        if jumped.is_none() && p.pos.x.add(p.vel.x.mul(sim::DT)).raw() >= cm(500 - d).raw() {
            jumped = Some(f);
        }
        if let Some(j) = jumped {
            bits |= Input::SPACE;
            let a = f - j + 1;
            for &(at, button, hold, look) in script {
                if a >= at && a < at + hold {
                    bits |= button;
                    pitch = look;
                }
            }
        }
        e::tick(&mut w, Input::looking_at(bits, 0, pitch));
        if over_the_far_top(&w) {
            return true;
        }
        if w.players[0].pos.y.raw() < cm(-100).raw() {
            return false;
        }
    }
    false
}

#[test]
fn every_movers_taught_move_crosses_the_yards_gap_and_nearly_four_metres_more() {
    // d = 390 is a jump from the far end of the 3 m top: a flight of 15.9 m
    // to the 5 m top's face, 3.9 m past the yard's own, so the chosen gap has
    // that margin (the Span's D1 is long enough to run from).
    for (class, what, script) in MOVES {
        assert!(crossed_yard(class, script, 0), "{class:?}: {what}, 12.0 m");
        assert!(
            crossed_yard(class, script, 390),
            "{class:?}: {what}, 15.9 m"
        );
    }
}

// --------------------------------------------------------------------- the comb

/// The two lips as the plan lays them (centimetres, the floor at 0): the
/// first deck's, x 1540..1600 under a slab 1.6 m thick, and the far deck's,
/// 2500..2560; over piers 50 cm wide at 120 cm pitch, or one solid face.
fn span(comb: bool) -> &'static Arena {
    let (z0, z1) = (-2800, -2400);
    let mut s: Vec<Solid> = vec![
        Solid::cm([400, 0, z0], [1540, 700, z1], Material::Stone),
        Solid::cm([2560, 0, z0], [3700, 900, z1], Material::Stone),
    ];
    for (x0, x1, under, top) in [(1540, 1600, 540, 700), (2500, 2560, 740, 900)] {
        if comb {
            s.push(Solid::cm([x0, under, z0], [x1, top, z1], Material::Stone));
            for k in 0..4 {
                let z = z0 + 120 * k;
                s.push(Solid::cm([x0, 0, z], [x1, under, z + 50], Material::Stone));
            }
        } else {
            s.push(Solid::cm([x0, 0, z0], [x1, top, z1], Material::Stone));
        }
    }
    let solids: &'static [Solid] = Box::leak(s.into_boxed_slice());
    Box::leak(Box::new(Arena {
        id: ArenaId::LAB,
        name: "span",
        creature: None,
        bounds: Bounds::cm((-100000, 100000), (-100000, 100000)),
        floor: Material::Ground,
        regions: &[],
        solids,
        spawns: arena::lab::ARENA.spawns,
        sites: &[],
        rim: None,
    }))
}

/// The most of a face that solids cover behind a body pressed to it, over
/// every height and every place along the lip, in centimetres. `east` is the
/// first deck's lip, facing the gap.
fn most_face(ground: &Terrain, east: bool) -> i32 {
    let r = sim::tuning::body_radius();
    let h = sim::tuning::body_height();
    let half = sim::tuning::wall_face_wide().mul(Fx::ratio(1, 2));
    let (x, normal, top) = if east {
        (cm(1600).add(r).add(cm(2)), 1, 700)
    } else {
        (cm(2500).sub(r).sub(cm(2)), -1, 900)
    };
    let n = V3::new(Fx::from_int(normal), Fx::ZERO, Fx::ZERO);
    let mut most = 0;
    for y in (0..top).step_by(10) {
        for z in (-2800..=-2400).step_by(5) {
            let at = V3::new(x, cm(y), cm(z));
            most = most.max(e::to_cm(ground.wall_face(at, n, r, h, half)));
        }
    }
    most
}

#[test]
fn a_slab_over_a_comb_is_not_a_wall_and_a_plain_face_is() {
    let high = e::to_cm(sim::tuning::wall_face_high());
    assert_eq!(high, 170);
    for east in [true, false] {
        let plain = most_face(&Terrain::bare(span(false)), east);
        assert!(plain >= high, "a plain face covers {plain} (east {east})");
        let comb = most_face(&Terrain::bare(span(true)), east);
        assert!(
            comb < high,
            "the comb covers {comb} cm, a wall from {high} (east {east})"
        );
    }
}

// ----------------------------------------------------------------------- search

/// How the Recruit's scripts were found: every swing frame with every
/// air-dodge frame, bare hands and spear. Read with `--nocapture`.
#[test]
#[ignore]
fn search() {
    for spear in [false, true] {
        let mut best = (0, 0, R::PLAIN);
        for jab in 1..90u32 {
            for dodge in std::iter::once(0).chain(1..90u32) {
                let r = R { spear, jab, dodge };
                let (l, c) = lab_reach(r, RISE);
                if (c, l) > (best.1, best.0) {
                    best = (l, c, r);
                }
            }
        }
        println!(
            "spear {spear}: landed {} caught {} {:?}",
            best.0, best.1, best.2
        );
    }
}

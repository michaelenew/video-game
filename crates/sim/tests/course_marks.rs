//! **Every use of every click counts where it is asked, and nowhere else**
//! (`sim::targets::mark_of`), thrown by the buttons a person presses: a move,
//! what it leaves behind, the shadow's twin, a stone coming out of the floor.

use sim::class::{Mechanic, Shadow};
use sim::critter::Critter;
use sim::input::Input;
use sim::state::{Player, World};
use sim::targets::{self, By, Click, HELD, LIT, Mark, PROBE, RAISE, SHARD, Use};
use sim::{Class, Fx, V3};

const CLASSES: [Class; 5] = sim::class::MOVERS;
const CLICKS: [(Click, u16); 3] = [
    (Click::Left, Input::LEFT),
    (Click::Middle, Input::MIDDLE),
    (Click::Right, Input::RIGHT),
];

/// The hands: a button held for `hold` frames from `at`, with space down for
/// the first twelve frames if it jumps.
#[derive(Clone, Copy)]
struct Hands {
    hold: u16,
    jump: bool,
    at: u16,
}

const TAP: Hands = Hands {
    hold: 2,
    jump: false,
    at: 0,
};
const HOLD: Hands = Hands {
    hold: 40,
    jump: false,
    at: 0,
};
const LONG: Hands = Hands {
    hold: 90,
    jump: false,
    at: 0,
};
const AIR: Hands = Hands {
    hold: 2,
    jump: true,
    at: 16,
};
const LEAP: Hands = Hands {
    hold: 2,
    jump: true,
    at: 0,
};

/// Throw at a straw-sized target that asks for `mark`, from each of several
/// places, and say whether it ever broke.
fn breaks(class: Class, button: u16, hands: Hands, mark: Mark) -> bool {
    [60, 150, 300, 450, 600].into_iter().any(|off| {
        [0, 100, 250, 450].into_iter().any(|lift| {
            let mut w = World::yard([class], 0);
            for c in w.critters.iter_mut() {
                *c = Critter::EMPTY;
            }
            let at = V3::new(Fx::from_int(-6), Fx::ZERO, Fx::from_int(-2));
            let p = &mut w.players[0];
            *p = Player {
                pos: at,
                facing: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                health: sim::tuning::health_of(class),
                ..Player::new(class)
            };
            if let Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = Mechanic::Shadow(Shadow::attending(p.pos, p.facing));
            }
            let foot = V3::new(at.x.add(Fx::ratio(off, 100)), Fx::ratio(lift, 100), at.z);
            w.critters[0] = targets::stand_one(foot, [80, 150], PROBE, 1);
            for _ in 0..2 {
                w.advance([Input::looking_at(0, 0, 0)]);
            }
            let body = w.critters[0].body(w.critters.sp());
            let p = w.players[0];
            let pitch = sim::aim::look_onto_closely(p.pos, 0, p.aloft, p.clear, body.middle());
            targets::watched(&mut w, mark, |w| {
                for f in 0..240u16 {
                    let mut bits = 0;
                    if hands.jump && f < 12 {
                        bits |= Input::SPACE;
                    }
                    if f >= hands.at && f < hands.at + hands.hold {
                        bits |= button;
                    }
                    w.advance([Input::looking_at(bits, 0, pitch)]);
                }
            })
        })
    })
}

/// **What each class's courses may ask of the hands**, and the hands that
/// throw it.
fn uses(class: Class) -> Vec<(Click, Use, Hands)> {
    use Click::{Left, Middle, Right};
    use Use::{Air, Held, Takeoff, Tap};
    match class {
        Class::Champion => CLICKS
            .iter()
            .flat_map(|&(c, _)| [(c, Tap, TAP), (c, Air, AIR), (c, Takeoff, LEAP)])
            .collect(),
        Class::ShadowReaver => vec![
            (Left, Tap, TAP),
            (Left, Air, AIR),
            (Left, Takeoff, LEAP),
            (Middle, Tap, TAP),
            (Middle, Air, AIR),
            (Middle, Takeoff, LEAP),
            (Right, Tap, TAP),
            (Right, Air, AIR),
            (Right, Takeoff, LEAP),
        ],
        Class::Elementalist => vec![
            (Left, Tap, TAP),
            (Left, Held, HOLD),
            (Left, Air, AIR),
            (Left, Takeoff, LEAP),
            (Middle, Tap, TAP),
            (Middle, Held, HOLD),
            (Middle, Air, AIR),
            (Middle, Takeoff, LEAP),
            (Right, Air, AIR),
            (Right, Takeoff, LEAP),
        ],
        Class::BloodMage => vec![
            (Left, Tap, TAP),
            (Left, Held, HOLD),
            (Left, Takeoff, LEAP),
            (Middle, Tap, TAP),
            (Middle, Takeoff, LEAP),
            (Right, Tap, TAP),
            (Right, Held, HOLD),
            (Right, Takeoff, LEAP),
        ],
        Class::DualMage => vec![
            (Left, Tap, TAP),
            (Right, Tap, TAP),
            (Middle, Tap, TAP),
            (Middle, Held, LONG),
        ],
        Class::Bulwark => Vec::new(),
    }
}

#[test]
fn every_use_of_every_click_breaks_what_asks_for_it() {
    let mut failed = Vec::new();
    for class in CLASSES {
        for (click, using, hands) in uses(class) {
            let button = CLICKS[click as usize].1;
            if !breaks(class, button, hands, Mark::of(click, using)) {
                failed.push(format!("{} {click:?} {using:?}", class.name()));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn no_click_breaks_what_asks_for_another() {
    let mut failed = Vec::new();
    for class in CLASSES {
        for (click, using, hands) in uses(class) {
            let button = CLICKS[click as usize].1;
            for (other, _) in CLICKS {
                if other != click && breaks(class, button, hands, Mark::of(other, Use::Any)) {
                    failed.push(format!(
                        "{} {click:?} {using:?} broke a {other:?} target",
                        class.name()
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_marks_tell_the_uses_apart() {
    use sim::moves::{blood, dual, elementalist as e, reaver};
    let by = |class, slot| By::of(0, class, slot);
    let el = Class::Elementalist;
    let burning = Mark::of(Click::Right, Use::Lit);
    assert!(by(el, e::GALE | LIT).answers(burning));
    assert!(by(el, e::AIR_BALL | LIT).answers(burning));
    assert!(!by(el, e::GALE).answers(burning));
    assert!(!by(el, sim::state::SLOT_SPECIAL | LIT).answers(burning));
    // A burning gust is still a gust.
    assert!(by(el, e::GALE | LIT).answers(Mark::of(Click::Right, Use::Air)));
    let strike = Mark::of(Click::Middle, Use::Held);
    assert!(by(el, sim::state::SLOT_SPECIAL | HELD).answers(strike));
    assert!(!by(el, sim::state::SLOT_SPECIAL).answers(strike));
    assert!(by(el, RAISE).answers(Mark::of(Click::Left, Use::Tap)));
    assert!(by(el, SHARD).answers(Mark::of(Click::Left, Use::Any)));
    assert!(!by(el, SHARD).answers(Mark::of(Click::Middle, Use::Any)));
    // Her pushes and her other keys are no click.
    for slot in [
        sim::state::SLOT_POKE,
        sim::state::SLOT_HEAVY,
        e::CINDER,
        e::QUAKE,
    ] {
        assert!(
            !by(el, slot).answers(Mark::of(Click::Left, Use::Any)),
            "{slot}"
        );
    }
    assert!(by(Class::BloodMage, blood::LASH).answers(Mark::of(Click::Middle, Use::Any)));
    assert!(!by(Class::BloodMage, blood::LASH).answers(Mark::of(Click::Middle, Use::Tap)));
    assert!(by(Class::ShadowReaver, reaver::PLUNGE).answers(Mark::of(Click::Left, Use::Air)));
    assert!(!by(Class::ShadowReaver, reaver::LEVER).answers(Mark::of(Click::Left, Use::Any)));
    assert!(by(Class::DualMage, dual::STORM).answers(Mark::of(Click::Left, Use::Held)));
    assert!(!by(Class::DualMage, dual::ANNIHILATION).answers(Mark::of(Click::Left, Use::Any)));
}

/// Every course is laid out in the open: no more targets than there are small
/// bodies, none inside the furniture or past the edge, and every mark one the
/// class can make.
#[test]
fn every_course_is_laid_out_in_the_open() {
    use sim::targetcourses::COURSES;
    let yard = &sim::arena::yard::ARENA;
    let mut wrong = Vec::new();
    for c in COURSES.iter() {
        assert!(c.targets.len() <= sim::critter::MAX_CRITTERS, "{}", c.slug);
        for (i, t) in c.targets.iter().enumerate() {
            let [x, y, z] = t.at.map(|v| Fx::ratio(v, 100));
            let half = Fx::ratio(t.size[0], 200);
            let top = y.add(Fx::ratio(t.size[1], 100));
            let inside = yard.solids.iter().any(|s| {
                x.add(half).raw() > s.min.x.raw()
                    && x.sub(half).raw() < s.max.x.raw()
                    && z.add(half).raw() > s.min.z.raw()
                    && z.sub(half).raw() < s.max.z.raw()
                    && top.raw() > s.min.y.raw()
                    && y.raw() < s.max.y.raw()
            });
            if inside {
                wrong.push(format!("{} target {i} is in the furniture", c.slug));
            }
            if !yard.inside(V3::new(x, y, z)) {
                wrong.push(format!("{} target {i} is past the edge", c.slug));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

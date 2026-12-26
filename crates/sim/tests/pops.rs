//! **The Reaver's marks popping** (`sim::pops`) and **the special bit**
//! (`sim::special`), 2026-12-26.

use sim::class::Mechanic;
use sim::moves::reaver::keys;
use sim::pops::Pop;
use sim::shadow;
use sim::species::ridgeback;
use sim::state::Action;
use sim::tuning as t;
use sim::{Class, Fx, Input, V3, World, special};

fn metres(v: f32) -> Fx {
    Fx::ratio((v * 1000.0) as i32, 1000)
}

fn at(x: f32, z: f32) -> V3 {
    V3::new(metres(x), Fx::ZERO, metres(z))
}

fn east() -> V3 {
    V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
}

fn run(w: &mut World, frames: u32, bits: u16) {
    for _ in 0..frames {
        w.advance([Input::looking_at(bits, 0, 0), Input::default()]);
    }
}

/// A Reaver facing a Bulwark three metres in front of her, `n` marks on him.
fn facing(n: u8) -> World {
    let mut w = World::with_classes([Class::ShadowReaver, Class::Bulwark]);
    w.players[0].pos = at(-6.0, 8.0);
    w.players[0].facing = east();
    w.players[1].pos = at(-3.0, 8.0);
    w.players[1].facing = east().scale(Fx::ONE.neg());
    run(&mut w, 30, 0);
    for _ in 0..n {
        shadow::mark(&mut w.players[1]);
    }
    w
}

const GALLOWS: u16 = Input::SPACE | keys::FINISHER;

/// Gallows drives up, so it is thrown at a body hung where it goes.
fn hang(w: &mut World, bits: u16) {
    if bits == GALLOWS {
        w.players[1].pos.y = metres(3.0);
        w.players[1].pos.x = metres(-2.0);
        w.players[1].vel = V3::ZERO;
        w.players[1].grounded = false;
    }
}

/// Throw the finisher and run until the victim's health first falls: the
/// blow's own damage.
fn blow(w: &mut World, bits: u16) -> i32 {
    let before = w.players[1].health;
    for f in 0..60 {
        hang(w, bits);
        run(w, 1, if f == 0 { bits } else { 0 });
        if w.players[1].health < before {
            return before - w.players[1].health;
        }
    }
    panic!("the finisher never landed");
}

/// What the pops take, frame by frame after the blow: the victim's health
/// beside the same world's with nothing popping, so her shadow's copy and
/// anything else that lands is in both.
fn falls(w: &mut World, frames: u32) -> Vec<(u32, i32)> {
    let mut without = w.clone();
    without.pops = Default::default();
    let mut out = Vec::new();
    let mut was = 0;
    for f in 1..=frames {
        run(w, 1, 0);
        run(&mut without, 1, 0);
        let gap = without.players[1].health - w.players[1].health;
        if gap > was {
            out.push((f, gap - was));
        }
        was = gap;
    }
    out
}

#[test]
fn a_full_tally_pops_five_times_a_gap_apart_four_alike_and_the_fifth_more() {
    let mut w = facing(t::mark_cap());
    let own = blow(&mut w, keys::FINISHER);
    let mut plain = facing(0);
    assert_eq!(own, blow(&mut plain, keys::FINISHER), "the blow is its own");
    assert_eq!(w.players[1].marks, 0, "spent by the blow");
    let pops = falls(&mut w, 60);
    let gap = u32::from(t::mark_pop_gap());
    let frames: Vec<u32> = pops.iter().map(|p| p.0).collect();
    assert_eq!(frames, (1..=5).map(|k| k * gap).collect::<Vec<_>>());
    let took: Vec<i32> = pops.iter().map(|p| p.1).collect();
    let (mark, fifth) = (t::mark_pop_worth(), t::mark_pop_fifth());
    assert_eq!(took, [mark, mark, mark, mark, fifth]);
    assert!(fifth > mark * 2, "the fifth is clearly more");
}

/// A mark is the same small number whatever spends it (the owner, 2026-12-26):
/// no share of the blow is in it.
#[test]
fn a_mark_is_worth_the_same_whatever_spends_it() {
    for bits in [keys::FINISHER, GALLOWS] {
        let mut plain = facing(0);
        let own = blow(&mut plain, bits);
        for n in 1..=t::mark_cap() {
            let mut w = facing(n);
            assert_eq!(blow(&mut w, bits), own, "the blow is only the finisher's");
            let spent = n - w.players[1].marks;
            let took: Vec<i32> = falls(&mut w, 60).iter().map(|p| p.1).collect();
            let want: Vec<i32> = (1..=spent)
                .map(|k| {
                    if k == t::mark_cap() {
                        t::mark_pop_fifth()
                    } else {
                        t::mark_pop_worth()
                    }
                })
                .collect();
            assert_eq!(took, want, "{n} marks");
            assert!(t::mark_pop_worth() < own, "small beside the blow");
        }
    }
}

#[test]
fn gallows_pops_what_it_spends_and_keeps_the_rest() {
    let mut w = facing(5);
    blow(&mut w, GALLOWS);
    let kept = (5 * t::gallows_keeps() / 100) as u8;
    assert_eq!(w.players[1].marks, kept);
    let pop = w.pops.iter().find(|p| !p.empty()).expect("nothing popping");
    assert_eq!(pop.first(), kept + 1);
    assert!(
        (pop.first()..=5).all(|k| !pop.special(k)),
        "no fifth is spent, so no \"!\""
    );
    assert_eq!(falls(&mut w, 60).len(), usize::from(5 - kept));
}

#[test]
fn a_victim_who_dies_on_the_second_pop_has_the_rest_counted_and_nobody_else_pays() {
    let mut w = facing(5);
    let mut probe = w.clone();
    let own = blow(&mut probe, keys::FINISHER);
    let pops = falls(&mut probe, 60);
    w.players[1].health = own + pops[0].1 + 1;
    let reaver = w.players[0].health;
    blow(&mut w, keys::FINISHER);
    let mut seen = 0;
    for _ in 0..40 {
        run(&mut w, 1, 0);
        seen += w.pops.iter().filter_map(Pop::popped).count();
        assert!(w.players[1].health >= 0);
    }
    assert_eq!(w.players[1].health, 0);
    assert_eq!(seen, 5, "all five are counted out");
    assert_eq!(w.players[0].health, reaver);
    assert!(w.pops.iter().all(Pop::empty), "and then they are gone");
}

#[test]
fn pops_land_through_a_guard_and_a_dodge() {
    let mut plain = facing(5);
    blow(&mut plain, keys::FINISHER);
    let want = falls(&mut plain, 60);
    for action in [
        Action::Guard { held: 40 },
        Action::Dodge {
            left: t::dodge_frames(),
        },
    ] {
        let mut w = facing(5);
        blow(&mut w, keys::FINISHER);
        w.players[1].action = action;
        assert_eq!(falls(&mut w, 60), want, "{action:?}");
    }
}

#[test]
fn a_pop_is_not_a_blow() {
    let mut w = facing(5);
    blow(&mut w, keys::FINISHER);
    let mut mirror = w.clone();
    mirror.pops = Default::default();
    for f in 0..30 {
        run(&mut w, 1, 0);
        run(&mut mirror, 1, 0);
        // Everything but his health is what it would have been without them.
        // (Until her shadow's copy lands, a frame or two on: it throws a
        // body further the more hurt it is.)
        let (a, b) = (w.players[1], mirror.players[1]);
        assert_eq!(a.action, b.action);
        assert_eq!(a.stun_total, b.stun_total);
        assert_eq!(a.frozen, b.frozen);
        if f < 8 {
            assert_eq!(a.vel, b.vel);
        }
        assert_eq!(a.taken, b.taken);
    }
    assert!(w.players[1].health < mirror.players[1].health);
}

#[test]
fn two_reavers_on_one_body_each_have_their_own_fall() {
    let mut w = facing(0);
    let pop = |by: usize, marks: u8| Pop::new(by, 1, marks, 0).unwrap();
    w.pops[0] = pop(0, 2);
    w.pops[1] = pop(2, 3);
    let before = w.players[1].health;
    let total = pop(0, 2).total() + pop(2, 3).total();
    run(&mut w, 60, 0);
    assert_eq!(before - w.players[1].health, total);
}

/// A Ridgeback holding still with its head in front of her.
fn hunting(marks: u8) -> World {
    let mut w = World::hunt([Class::ShadowReaver, Class::Bulwark]);
    let mut beast = w.monster().copied().expect("a hunt has a creature");
    let head = ridgeback::SPECIES.shape(ridgeback::HEAD);
    let mid = head.min.x.add(head.max.x).mul(Fx::ratio(1, 2));
    beast.pos = V3::new(mid.add(metres(3.0)), Fx::ZERO, Fx::ZERO);
    beast.yaw = Fx::from_raw(1 << 15);
    beast.doing = sim::monster::Doing::Prowl;
    beast.brain.think_left = u16::MAX;
    w.monsters[0] = Some(beast);
    w.players[0].pos = at(0.0, 0.0);
    w.players[0].facing = east();
    w.players[1].pos = at(-12.0, 8.0);
    run(&mut w, 20, 0);
    for _ in 0..marks {
        w.monsters[0].as_mut().unwrap().mark();
    }
    w
}

/// The Reave on it: the blow's damage, what its health loses after, the frames
/// those fell on, and the world as the blow left it.
fn on_the_beast(marks: u8) -> (i32, Vec<(u32, i32)>, World) {
    let mut w = hunting(marks);
    let health = |w: &World| w.monsters[0].unwrap().health;
    let before = health(&w);
    let mut own = 0;
    for f in 0..60 {
        run(&mut w, 1, if f == 0 { keys::FINISHER } else { 0 });
        own = before - health(&w);
        if own > 0 {
            break;
        }
    }
    assert!(own > 0, "never landed");
    let struck = w.clone();
    let mut without = w.clone();
    without.pops = Default::default();
    let mut was = 0;
    let mut pops = Vec::new();
    for f in 1..=40 {
        run(&mut w, 1, 0);
        run(&mut without, 1, 0);
        let gap = health(&without) - health(&w);
        if gap > was {
            pops.push((f, gap - was));
        }
        was = gap;
    }
    (own, pops, struck)
}

#[test]
fn a_creatures_marks_pop_and_the_blow_weighs_them() {
    let (plain, none, unmarked) = on_the_beast(0);
    assert!(none.is_empty());
    let (own, pops, struck) = on_the_beast(5);
    assert_eq!(own, plain, "the blow is its own");
    let worth = |raw| t::creature_worth(Class::ShadowReaver, raw);
    let (mark, fifth) = (worth(t::mark_pop_worth()), worth(t::mark_pop_fifth()));
    let took: Vec<i32> = pops.iter().map(|p| p.1).collect();
    assert_eq!(took, [mark, mark, mark, mark, fifth]);
    // The blow weighs what the marks will take, so it staggers as before.
    let (m, u) = (struck.monsters[0].unwrap(), unmarked.monsters[0].unwrap());
    assert!(m.strain > u.strain * 2 || m.doing != u.doing);
}

// ---------------------------------------------------------------------------
// The Champion's true link says it was special
// ---------------------------------------------------------------------------

/// Open, and press again `at` frames into the window. Every frame's special
/// bits together, and whether a true link was thrown.
fn second_link(at: u16) -> (u64, bool) {
    let mut w = World::with_classes([Class::Champion, Class::Bulwark]);
    let step = |w: &mut World, bits: u16| {
        w.advance([Input::aimed(bits, 0), Input::aimed(0, 1 << 15)]);
    };
    for _ in 0..90 {
        step(&mut w, Input::W);
    }
    step(&mut w, Input::LEFT);
    let mut special = w.special;
    while sim::state::tempo(&w.players[0]).unwrap().now < at {
        step(&mut w, 0);
        special |= w.special;
    }
    let mut true_link = false;
    for f in 0..60 {
        step(&mut w, if f == 0 { Input::LEFT } else { 0 });
        special |= w.special;
        if let Mechanic::Forms { fury, .. } = w.players[0].mechanic {
            true_link |= fury.true_link;
        }
    }
    (special, true_link)
}

#[test]
fn a_true_links_blow_is_special_and_no_other_is() {
    let (ordinary, was_true) = second_link(1);
    assert!(!was_true);
    assert_eq!(ordinary, 0);
    let (beat, was_true) = second_link(t::beat_from() + 1);
    assert!(was_true);
    assert_eq!(beat, special::fighter(1));
}

#[test]
fn a_fifth_cash_in_while_four_are_popping_takes_its_marks_in_one_blow() {
    for queued in [3, 4] {
        let mut w = facing(5);
        // Cash-ins already on their way out of a body that is not his.
        for place in w.pops.iter_mut().take(queued) {
            *place = Pop::new(2, 0, 5, 0).unwrap();
        }
        let before: Vec<Pop> = w.pops.to_vec();
        let own = blow(&mut w, keys::FINISHER);
        assert_eq!(w.players[1].marks, 0, "spent either way");
        if queued < 4 {
            assert_eq!(own, reave_alone(), "a place left: it pops");
        } else {
            let whole = reave_alone() + Pop::new(0, 1, 5, 0).unwrap().raw_total();
            assert_eq!(own, whole, "no place: the marks land with the blow");
            assert!(
                w.pops
                    .iter()
                    .zip(&before)
                    .all(|(a, b)| a.by() == b.by() && a.on() == b.on()),
                "and the four are left to finish"
            );
        }
    }
}

fn reave_alone() -> i32 {
    let mut plain = facing(0);
    blow(&mut plain, keys::FINISHER)
}

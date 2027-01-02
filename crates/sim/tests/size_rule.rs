//! The size rule (docs/context/creatures/knockdown-by-kind.md): a bred animal
//! shorter than a fighter wounds and flinches one and cannot floor them; one as
//! tall or taller can. Each blow is forced on a woken animal and the first
//! frame it lands on a standing fighter is read.

use sim::breed::build::MoveKind;
use sim::breed::homes::FIRST_HUNT;
use sim::breed::world;
use sim::state::{Action, ImpactRecovery};
use sim::{Class, Fx, Input, V3, World, tuning};

/// (kind, the move that floors under the rule when tall) for the route kinds
/// and the small ones the rule is about.
const SMALL: [usize; 6] = [0, 1, 2, 5, 11, 22];
const BIG: [(usize, MoveKind); 4] = [
    (4, MoveKind::Rush),
    (7, MoveKind::Rush),
    (23, MoveKind::Rush),
    (FIRST_HUNT, MoveKind::Charge),
];

/// How each contact ended: (wounded, flinched, floored).
fn contacts(kind: usize, want: MoveKind) -> Vec<(bool, bool, bool)> {
    let moves = world::moves_of(kind).0;
    let index = moves
        .iter()
        .position(|m| m.is_some_and(|m| m.kind == want && m.damage > 0))
        .unwrap_or_else(|| panic!("kind {kind} has no {want:?}"));
    let spec = moves[index].unwrap();
    let mut base = World::bred_hunt([Class::Champion; 2], kind, 14);
    for _ in 0..90 {
        base.advance([Input::default(); 2]);
    }
    let slot = base.bred.slot_of(kind).expect("woke");
    let mut seen = Vec::new();
    for angle in 0..8 {
        for d in 1..=8 {
            let mut w = base.clone();
            let l = w.bred.live[slot];
            let at = l.pos();
            let ang = l.facing().raw() + angle * 8192;
            let dir = V3::new(
                sim::fixed::cos_turns(Fx::from_raw(ang)),
                Fx::ZERO,
                sim::fixed::sin_turns(Fx::from_raw(ang)),
            );
            let spot = at.add(dir.scale(Fx::from_int(d)));
            w.players[0].pos = V3::new(spot.x, at.y, spot.z);
            w.players[0].vel = V3::ZERO;
            w.players[0].health = w.players[0].health.max(1);
            let full = w.players[0].health;
            {
                let l = &mut w.bred.live[slot];
                l.act = 3;
                l.index = index as u8;
                l.act_a = 0;
                l.dist = spec.reach.raw();
                l.struck = 0;
                l.stun = 0;
                l.grace = 100;
            }
            for _ in 0..(spec.startup + spec.active + spec.recovery + 4) {
                w.advance([Input::default(); 2]);
                if w.bred.live[slot].struck & 1 != 0 {
                    let p = &w.players[0];
                    // A swimmer is never floored, of any size (the ford guard's water).
                    if p.swimming() {
                        break;
                    }
                    seen.push((
                        p.health < full,
                        matches!(p.action, Action::HitStun { .. }),
                        p.impact_recovery() != ImpactRecovery::None,
                    ));
                    break;
                }
            }
        }
    }
    seen
}

#[test]
fn a_blow_from_something_shorter_than_a_fighter_wounds_and_flinches_but_never_floors() {
    for kind in SMALL {
        let (_, h) = world::size_of(kind);
        assert!(h < tuning::body_height(), "kind {kind} is not small");
        let moves = world::moves_of(kind).0;
        let want = [MoveKind::Rush, MoveKind::Charge, MoveKind::Stomp]
            .into_iter()
            .find(|w| moves.iter().flatten().any(|m| m.kind == *w && m.damage > 0))
            .expect("a shoving move");
        let seen = contacts(kind, want);
        assert!(!seen.is_empty(), "kind {kind}: no blow landed");
        for (wounded, flinched, floored) in seen {
            assert!(wounded, "kind {kind} did not wound");
            assert!(flinched, "kind {kind} did not flinch");
            assert!(!floored, "kind {kind} floored a fighter");
        }
    }
}

#[test]
fn a_blow_from_something_as_tall_as_a_fighter_or_taller_still_floors() {
    for (kind, want) in BIG {
        let (_, h) = world::size_of(kind);
        assert!(h >= tuning::body_height(), "kind {kind} is not tall");
        let seen = contacts(kind, want);
        assert!(!seen.is_empty(), "kind {kind}: no blow landed");
        assert!(
            seen.iter().all(|&(wounded, _, _)| wounded) && seen.iter().any(|&(_, _, f)| f),
            "kind {kind}: {seen:?}"
        );
    }
}

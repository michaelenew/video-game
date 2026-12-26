//! **A stone creature's attack is told in words as it is drawn**: a
//! first-time player reading `obs` is told the windup counting down, as for
//! every other creature, and what is on the floor -- the stamp's shivering
//! ring, the crack's line, the hurl's slab and its mark -- and whether they
//! stand on it. Before this, a bred creature in a move was only "in a move",
//! so a blind walk could not be asked whether the warning was read.

use play::Session;
use sim::V3;
use sim::breed::stone::{self, Attack};
use sim::breed::world;
use sim::fixed::Fx;

/// Wake the first Underfall kind with this attack beside the fighter and
/// start the attack toward them, the way the brain would (as the game's
/// `SHOT_STONE` picture hook does); the line `obs` prints for it a few frames
/// into the windup. `None` when no kind in the table has the attack.
fn told(attack: Attack) -> Option<String> {
    told_after(attack, "step 5").map(|(line, _)| line)
}

/// [`told`], with the command run once the attack has begun given: the
/// creature's `obs` line, and what the command replied.
fn told_after(attack: Attack, command: &str) -> Option<(String, String)> {
    // The first kind with this attack that the novice is shown: a small one
    // against a wall may be none of what `obs` lists (the Underfall's first
    // spade-wearer is a metre long, at the west wall, once its table was
    // re-stocked, 2026-12-22), and that is the observation's to say, not this
    // test's to fail on.
    (0..world::KINDS)
        .filter(|&k| has_attack(k, attack))
        .find_map(|k| told_of(k, attack, command))
}

/// Whether Underfall kind `k` is a stone kind of the land whose conjure is this
/// attack. Of the land, because [`told_of`] writes the blow straight into the
/// record, and a swimmer resting under the water comes up to a blow's depth
/// before it begins one (`sim/tests/water_dive.rs`).
fn has_attack(k: usize, attack: Attack) -> bool {
    {
        let g = world::genome_of(k);
        let (moves, n) = world::moves_of(k);
        let Some(spec) = moves[..n]
            .iter()
            .flatten()
            .find(|m| m.kind == sim::breed::build::MoveKind::Conjure)
        else {
            return false;
        };
        let aimed = match attack {
            Attack::Stamp => spec.reach.mul(Fx::ratio(1, 4)),
            _ => spec.reach,
        };
        g.organ.magic == sim::breed::Magic::Stone
            && g.form.medium == sim::breed::Medium::Land
            && g.mind.swarm.count == 0
            && stone::pick(g, aimed, spec.reach) == attack
    }
}

/// [`told_after`] for one kind: `None` if the observation lists nothing of it.
fn told_of(kind: usize, attack: Attack, command: &str) -> Option<(String, String)> {
    let mut s = Session::new();
    s.run("start underfall novice");
    let home = {
        let w = s.world();
        world::home_in(kind, w.map_origin(), &w.terrain())
    };
    s.world_mut().bred.live = [world::Live::EMPTY; world::LIVE];
    s.world_mut().players[0].pos = V3::new(home.x.add(Fx::from_int(3)), home.y, home.z);
    let mut awake = false;
    for _ in 0..40 {
        s.run("step 15");
        if s.world().bred.slot_of(kind).is_some() {
            awake = true;
            break;
        }
    }
    assert!(awake, "creature {kind} never woke");
    let slot = s.world().bred.slot_of(kind).unwrap();
    let (moves, n) = world::moves_of(kind);
    let (index, spec) = moves[..n]
        .iter()
        .enumerate()
        .find_map(|(i, m)| {
            m.filter(|m| m.kind == sim::breed::build::MoveKind::Conjure)
                .map(|m| (i, m))
        })
        .unwrap();
    let target = s.world().players[0].pos;
    let w = s.world_mut();
    let l = &mut w.bred.live[slot];
    let at = l.pos();
    let turns = sim::math::atan2_turns(target.z.sub(at.z), target.x.sub(at.x));
    l.facing = turns.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    l.act = 3;
    l.index = index as u8;
    l.act_a = 0;
    l.act_b = 0;
    l.dist = match attack {
        Attack::Stamp => spec.reach.mul(Fx::ratio(1, 4)).raw(),
        _ => spec.reach.raw(),
    };
    l.struck = 0;
    l.brain.rest = u16::MAX;
    let reply = s.run(command);
    let obs = s.run("obs");
    Some((
        obs.lines()
            .find(|l| l.starts_with(&format!("b{kind} ")))?
            .to_string(),
        reply,
    ))
}

#[test]
fn a_stone_windup_is_told_with_what_is_on_the_floor() {
    let mut any = 0;
    for (attack, floor) in [
        (Attack::Stamp, "the floor shivers in a ring"),
        (Attack::Crack, "a line churns along the floor"),
        (Attack::Hurl, "a mark on the floor"),
    ] {
        let Some(line) = told(attack) else {
            println!("no Underfall kind has the {}", attack.name());
            continue;
        };
        println!("{line}");
        any += 1;
        assert!(
            line.contains(&format!("WINDUP {}", attack.name())),
            "the windup is counted down: {line}"
        );
        assert!(line.contains(floor), "the floor is told: {line}");
    }
    assert!(any >= 2, "the Underfall has stone attacks to tell");
}

/// **A stone windup wakes a running command**, as every creature's windup
/// does: in the round-2 walks a stamp and two hurls began inside long `do`
/// commands, and the walker met them only as a blow.
#[test]
fn a_stone_windup_wakes_a_watch() {
    let mut any = 0;
    for attack in Attack::ALL {
        let Some((line, reply)) = told_after(attack, "watch 5s") else {
            continue;
        };
        any += 1;
        assert!(
            reply.contains("woke: windup"),
            "the {} woke the watch: {reply}\n{line}",
            attack.name()
        );
        assert!(
            reply.contains(&format!("WINDUP {}", attack.name())),
            "the windup event names the attack: {reply}"
        );
    }
    assert!(any >= 2);
}

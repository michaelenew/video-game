//! **The Underfall's swarms, as the renderer draws them** (bred creatures,
//! round 4; `sim::breed::swarm`, `sim::breed::world`).
//!
//! A swarm is one record -- the creature's own `Live`, in the snapshot while
//! it is awake and the table's while it rests (`Pool::body_of`), whose count
//! and spread are its genome's -- and **many bodies on the screen**:
//! every member's place is a pure function of that record, the frame and the
//! floor, so nothing about them is stored and a rollback re-derives them. This
//! is the one place that turns the records into the members a frame draws:
//! the game spawns a fixed pool of [`MAX_MITES`] boxes at startup and moves
//! them to what [`mites`] writes.
//!
//! Nothing here allocates, and its cost is what `tests/swarm.rs` measures:
//! the pool's most, with all four of the Underfall's swarms awake at once
//! (430 members), is a small share of the eighth of a frame `view` is given.
//!
//! **A swarm is hit anywhere it is, with one health.** The members are drawn;
//! a blow is tested against balls over the whole of the ground they are spread
//! on ([`sim::breed::world::balls`]), so a member is never killed alone and a swarm that dies stops being
//! drawn as many ([`sim::breed::world::swarm_of`]).

use sim::breed::place::Place;
use sim::breed::world::{self, SWARM_TOTAL};
use sim::state::World;

/// The most members drawn at once: every swarm of a place, awake or resting.
pub const MAX_MITES: usize = SWARM_TOTAL;

/// One member of a swarm, as it is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mite {
    /// Where it hovers, the world's coordinates, metres.
    pub at: [f32; 3],
    /// Which way it faces, in turns from `+x` toward `+z`: the swarm's own
    /// heading, turned a little by which member it is, so a cloud is not a
    /// grid of boxes all pointing one way.
    pub yaw: f32,
    /// Which kind's swarm it belongs to (its colour, its size).
    pub kind: u8,
}

/// Every member of every swarm in `w`, awake or resting, written into `out`: as many as
/// there are (at most `out.len()`). Returns how many. The creature of a swarm
/// that is dead has none, and is drawn as the one body it is.
pub fn mites(w: &World, ground: &dyn Place, out: &mut [Mite]) -> usize {
    if !w.bred.on {
        return 0;
    }
    let now = w.frame as i32;
    let mut at = [sim::V3::ZERO; sim::breed::mind::MAX_SWARM];
    let mut n = 0;
    let origin = w.map_origin();
    for kind in world::drawn_in(w.arena).filter(|&k| world::swarms(k)) {
        let Some(l) = w.bred.body_of(kind, origin, ground) else {
            continue;
        };
        // One at rest out of sight of everybody costs nothing.
        let near = |p: &sim::state::Player| {
            sim::math::wide_len(p.pos.sub(l.pos())).raw() < world::SEEN_FROM.raw()
        };
        if w.bred.slot_of(kind).is_none() && !w.players[..w.present()].iter().any(near) {
            continue;
        }
        let Some(record) = world::swarm_in(&l, ground) else {
            continue;
        };
        let count = record.fill(now, ground, &mut at);
        let heading = l.facing().raw() as f32 / 65536.0;
        for (i, p) in at[..count].iter().enumerate() {
            let Some(m) = out.get_mut(n) else {
                return n;
            };
            // A twist of up to an eighth of a turn either way, from the index.
            let twist = ((i as u32).wrapping_mul(2_654_435_761) >> 20) as f32 / 4096.0 - 0.5;
            *m = Mite {
                at: [
                    p.x.raw() as f32 / 65536.0,
                    p.y.raw() as f32 / 65536.0,
                    p.z.raw() as f32 / 65536.0,
                ],
                yaw: heading + twist * 0.25,
                kind: kind as u8,
            };
            n += 1;
        }
    }
    n
}

/// **A stone creature's attack, as the floor markers draw it**
/// (`sim::breed::stone`, `game::beast::signs`): up to two [`Telegraph`]s,
/// the same shape a species' windup is drawn from, so the markers that tell a
/// bite tell a stamp, a crack and a hurl.
///
/// - **Stamp**: the disc that shivers (a fighter moving on it staggers), and
///   inside it the centre the slab comes up at, which turns red when it does.
/// - **Crack**: the line, from the body outward, filling along its length.
/// - **Hurl**: the landing mark, and the lane the slab crosses to it.
///
/// What is drawn is what is tested: the sizes are the cue's, which are the
/// hit's (`stone::hit`, `strike::hit_on`).
pub fn stone_marks(cue: &sim::breed::stone::Cue) -> [Option<sim::monster::Telegraph>; 2] {
    use sim::breed::stone::Attack;
    use sim::fixed::Fx;
    use sim::math::V3;
    use sim::monster::Telegraph;
    let tell = |anchor: V3, radius: Fx, along: V3, sweep: Fx, live: bool| Telegraph {
        kind: u8::MAX,
        anchor,
        radius,
        low: Fx::ZERO,
        high: Fx::ZERO,
        along,
        sweep,
        progress: cue.progress,
        live,
    };
    let east = V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO);
    match cue.attack {
        Attack::Stamp => {
            let field = cue
                .field
                .filter(|_| !cue.live)
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, false));
            let core = cue
                .core
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, cue.live));
            [field, core]
        }
        Attack::Crack => [
            cue.line
                .map(|l| tell(l.from, l.half, l.dir, l.length, cue.live)),
            None,
        ],
        Attack::Hurl => [
            cue.field
                .map(|(at, r)| tell(at, r, east, Fx::ZERO, cue.live)),
            cue.line
                .map(|l| tell(l.from, l.half, l.dir, l.length, cue.live)),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::breed::stone::{Attack, Cue, Line};
    use sim::fixed::Fx;
    use sim::math::V3;

    fn cue(attack: Attack) -> Cue {
        let p = V3::new(Fx::from_int(3), Fx::ZERO, Fx::ZERO);
        Cue {
            attack,
            frame: 10,
            progress: Fx::ratio(1, 2),
            live: false,
            field: (attack != Attack::Crack).then_some((p, Fx::from_int(2))),
            core: (attack == Attack::Stamp).then_some((p, Fx::ONE)),
            line: (attack != Attack::Stamp).then_some(Line {
                from: V3::ZERO,
                dir: V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO),
                length: Fx::from_int(6),
                half: Fx::ratio(1, 2),
            }),
            slab: None,
        }
    }

    #[test]
    fn each_attack_marks_the_floor_in_its_own_shape() {
        let stamp = stone_marks(&cue(Attack::Stamp));
        assert!(stamp[0].is_some() && stamp[1].is_some());
        assert_eq!(stamp[0].unwrap().sweep, Fx::ZERO);
        let crack = stone_marks(&cue(Attack::Crack));
        assert!(crack[0].unwrap().sweep > Fx::ZERO && crack[1].is_none());
        let hurl = stone_marks(&cue(Attack::Hurl));
        assert!(hurl[0].unwrap().sweep == Fx::ZERO && hurl[1].unwrap().sweep > Fx::ZERO);
        // When the blow is out the stamp's disc is gone and its centre is red.
        let mut live = cue(Attack::Stamp);
        live.live = true;
        let m = stone_marks(&live);
        assert!(m[0].is_none() && m[1].unwrap().live);
    }
}

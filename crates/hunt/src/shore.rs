//! **The Brackenmaw hunted on the Underfall's shore**, as the game has it
//! there: the place's own world, the animals about, dry ground under both,
//! the hunter come 26 m from where the fighter stands (`play`'s `start
//! underfall_shore`). `fight --arena underfall` is not this: it puts a hunt
//! into the bare place, on the ledge 45 m over the plain, and the script
//! walks off the edge and fights on with the tenth of its health the fall
//! leaves it.
//!
//! What it adds to a hunt in the creature's own arena: a chase that ends, a
//! way home, a break-off (it leaves at 35% and does not fight back from
//! there), water, and other animals. The script is the same one
//! ([`crate::Hunter`]).

use sim::species::{SpeciesId, brackenmaw};
use sim::{Class, Fx, Input, V3, World};

/// Where the fighter stands, on the map, unless told (`--at x,z`); the hunter
/// comes from [`OFF`] metres down the map from there.
pub const SHE: (i32, i32) = (-6, 260);
const OFF: i32 = 26;

/// How one ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    Killed,
    /// Beaten to its break-off and limping home, which is how a fight on the
    /// shore is won: it does not fight back from there, and following it to
    /// its den to finish it is not in the script.
    SentHome,
    Died,
    /// Neither in the time.
    Open,
}

/// What one hunt came to.
#[derive(Clone, Copy, Debug)]
pub struct Shore {
    pub end: End,
    pub frames: u32,
    pub left: i32,
    /// Its health when it was over.
    pub its: i32,
    /// Times it went home with its fight left.
    pub gave_up: u32,
    /// Health lost, by what the fighter was near: the hunter's blow, a bred
    /// creature's, or neither (a fall, her own magic).
    pub by_it: i32,
    pub by_others: [(u8, i32); 8],
    pub by_none: i32,
    /// Frames with the fighter afloat, and wading past the knee.
    pub afloat: u32,
    pub wading: u32,
}

fn on_ground(w: &World, (x, z): (i32, i32)) -> V3 {
    let (x, z) = (Fx::from_int(x), Fx::from_int(z));
    let top = w.terrain().ground_under(V3::new(x, Fx::from_int(60), z));
    V3::new(x, top, z)
}

/// One hunt. `others`: with the place's animals, or with none.
pub fn hunt(
    class: Class,
    kit: Option<sim::salvage::Carry>,
    seed: u32,
    others: bool,
    limit: u32,
    at: (i32, i32),
) -> Shore {
    let mut w = World::arrive(
        [class; 2],
        sim::valley::Journey::default(),
        sim::arena::ArenaId::UNDERFALL,
        None,
        1,
    );
    w.players[1].health = 0;
    if let Some(kit) = kit {
        w.recruited(0);
        w.players[0].kit = kit;
    }
    let (she, it) = (on_ground(&w, at), on_ground(&w, (at.0, at.1 - OFF)));
    let p = &mut w.players[0];
    (p.pos, p.vel, p.grounded) = (she, V3::ZERO, true);
    p.fall_over = she.y;
    let m = w.monsters[0].as_mut().expect("the hunter");
    m.brain.rng = seed | 1;
    m.pos = it;
    m.yaw = Fx::ratio(1, 4);
    m.health -= 1;
    m.pursuit.cool = 36_000;
    let card = crate::plans::card(SpeciesId::BRACKENMAW).expect("its card");
    let mut bot = crate::Hunter::of(card, 0, seed, crate::jump_apex(class)).governed();
    let mut out = Shore {
        end: End::Open,
        frames: 0,
        left: 0,
        its: 0,
        gave_up: 0,
        by_it: 0,
        by_others: [(0, 0); 8],
        by_none: 0,
        afloat: 0,
        wading: 0,
    };
    let mut home = false;
    for frame in 0..limit {
        if !others {
            w.bred = Default::default();
        }
        // The shore is the pit's own ground (`clock::in_the_pit`), so a Recruit here runs
        // the pit's clock (`sim::underfall::clock`): its passes and pursuit are the pit's
        // threat, not this hunt's, and come at her after some three and a half minutes.
        // The script is of the Brackenmaw only.
        for l in w.bred.live.iter_mut() {
            if sim::breed::quarry::is(l) {
                *l = sim::breed::world::Live::EMPTY;
            }
        }
        bot.watch(&w);
        let input = bot.act(&w);
        let was = w.players[0].health;
        let struck_from: Vec<(u8, Fx)> = w
            .bred
            .live
            .iter()
            .filter(|l| l.here() && l.alive())
            .map(|l| (l.kind, l.pos().sub(w.players[0].pos).flat_len()))
            .collect();
        w.advance([input, Input::default()]);
        out.frames = frame + 1;
        let p = &w.players[0];
        let lost = was - p.health;
        let m = w.monsters[0];
        if lost > 0 {
            let its = m.is_some_and(|m| {
                matches!(m.doing, sim::monster::Doing::Active { .. })
                    && m.pos.sub(p.pos).flat_len() < Fx::from_int(12)
            });
            let near = struck_from
                .iter()
                .filter(|(_, d)| *d < Fx::from_int(10))
                .min_by_key(|(_, d)| d.raw());
            if its {
                out.by_it += lost;
            } else if let Some((kind, _)) = near {
                if let Some(slot) = out
                    .by_others
                    .iter_mut()
                    .find(|(k, n)| *n == 0 || *k == *kind)
                {
                    *slot = (*kind, slot.1 + lost);
                }
            } else {
                out.by_none += lost;
            }
        }
        let ground = w.terrain();
        out.afloat += u32::from(sim::water::afloat(p, &ground));
        out.wading += u32::from(
            ground
                .water_depth_at(p.pos)
                .is_some_and(|d| d > sim::tuning::water_knee()),
        );
        let going = m.is_some_and(|m| m.alive() && brackenmaw::going_home(&m));
        if going && !home {
            let m = m.expect("going");
            if m.health * 100 <= m.sp().health() * 35 {
                out.end = End::SentHome;
            } else {
                out.gave_up += 1;
            }
        }
        home = going;
        out.left = p.health.max(0);
        out.its = m.map_or(0, |m| m.health.max(0));
        if p.health <= 0 || lost < -400 {
            out.end = End::Died;
            break;
        }
        if out.end == End::SentHome {
            break;
        }
        if out.its == 0 {
            out.end = End::Killed;
            break;
        }
    }
    out
}

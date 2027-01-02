//! **What a fighter did with a creature's recovery**: blows thrown, blows landed
//! and the time spent within reach of it. [`crate::exchange`] tells it, one
//! recovery at a time, and [`tally`] means it over a fight.
//!
//! *Within reach* is a question asked of a snapshot, not a thing in it: would
//! the blow, thrown from where the fighter stands with them turned to the
//! nearest part of the animal, touch it? For a swing it is asked of the blow's
//! own volume (`state::hitbox`, every active frame) against the animal's posed
//! body, by the rule the sim strikes it with. A blow the crosshair places has
//! no volume until it is aimed, so it goes by the move's declared reach and the
//! fighter's body radius ([`Ruler`]).

use sim::breed::quarry;
use sim::breed::world::{self, Live, MAX_BALLS, contact};
use sim::math::{segment_gap, wide_flat_dist};
use sim::state::{Action, Hitbox, Player, hitbox};
use sim::{Class, Fx, V3, World, aim, moves};

/// How a blow's reach was measured.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ruler {
    /// The volume the sim hits with.
    Volume,
    /// The move table's reach and the fighter's body radius.
    Declared,
}

/// The blow with damage in it that is out this frame.
fn out(p: &Player) -> Option<(u8, u16)> {
    match p.action {
        Action::Active { kind, left } if moves::get(p.class, kind).damage > 0 => Some((kind, left)),
        _ => None,
    }
}

/// The blow that came out between these two frames, if one did.
pub fn threw(before: &Player, after: &Player) -> Option<u8> {
    let (kind, left) = out(after)?;
    (!out(before).is_some_and(|(k, l)| k == kind && l >= left)).then_some(kind)
}

/// A blow already out before this frame, and not yet spent on anything.
pub fn still_out(before: &Player) -> bool {
    out(before).is_some() && !before.hit_used
}

/// The blow a fighter is measured by: the last they threw as this class, else
/// what the class has on its first click.
pub fn measured_by(p: &Player, last: Option<(Class, u8)>) -> Option<u8> {
    last.filter(|(class, _)| *class == p.class)
        .map(|(_, kind)| kind)
        .or_else(|| moves::clicks(p.class).iter().find_map(|c| c.kind))
}

/// Would `kind`, thrown from here and turned to it, touch the animal?
pub fn within(w: &World, p: &Player, kind: u8, l: &Live) -> (bool, Ruler) {
    let m = moves::get(p.class, kind);
    let swing = m.aim() == aim::Kind::Swing && m.strikes();
    let ruler = if swing {
        Ruler::Volume
    } else {
        Ruler::Declared
    };
    let (now, origin) = (w.frame as i32, w.map_origin());
    let mut balls = [(V3::ZERO, Fx::ZERO); MAX_BALLS];
    let n = world::balls_in(l, now, origin, &w.terrain(), &mut balls);
    let gap = |b: &(V3, Fx)| wide_flat_dist(p.pos, b.0).sub(b.1);
    let Some(near) = balls[..n].iter().min_by_key(|b| gap(b).raw()) else {
        return (false, ruler);
    };
    if !swing {
        let reach = m.reach.add(sim::tuning::body_radius());
        return (gap(near) <= reach, ruler);
    }
    let to = near.0.sub(p.pos);
    let mut probe = *p;
    if to.flat_len() > Fx::ZERO {
        probe.facing = V3::new(to.x, Fx::ZERO, to.z).normalized();
    }
    let from = aim::hand_origin(p.pos, probe.facing, m.hand);
    probe.aim_path = aim::Path {
        from,
        to: from.add(probe.facing.scale(m.reach)),
    };
    probe.stoop = Fx::ZERO;
    let touches = |h: Hitbox| {
        if !h.flat && !quarry::is(l) && world::swarm_of(l).is_none() {
            return contact::blade(l, now, origin, h.from, h.to, h.radius).is_some();
        }
        balls[..n].iter().any(|(c, r)| {
            let gap = if h.flat {
                wide_flat_dist(h.flat_nearest(*c), *c)
            } else {
                segment_gap(h.from, h.to, *c, *c)
            };
            gap <= h.radius.add(*r)
        })
    };
    let hit = (0..=m.active).any(|left| {
        probe.action = Action::Active { kind, left };
        hitbox(&probe).is_some_and(touches)
    });
    (hit, ruler)
}

/// One recovery: what was thrown and landed in it, and the frames within
/// reach of the frames it was seen to last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opening {
    pub thrown: u32,
    pub landed: u32,
    pub in_reach: i32,
    pub seen: i32,
}

fn secs(f: f32) -> f32 {
    f / 60.0
}

impl Opening {
    pub fn text(&self) -> String {
        format!(
            "you threw {} blow{} and {} landed; you were within reach for {:.1} s of the {:.1} s",
            self.thrown,
            if self.thrown == 1 { "" } else { "s" },
            self.landed,
            secs(self.in_reach as f32),
            secs(self.seen as f32),
        )
    }
}

fn sum(all: &[Opening]) -> Opening {
    all.iter().fold(Opening::default(), |s, o| Opening {
        thrown: s.thrown + o.thrown,
        landed: s.landed + o.landed,
        in_reach: s.in_reach + o.in_reach,
        seen: s.seen + o.seen,
    })
}

/// The mean blows landed a recovery.
pub fn mean(all: &[Opening]) -> f32 {
    sum(all).landed as f32 / all.len().max(1) as f32
}

/// The recoveries of a fight, meaned.
pub fn tally(all: &[Opening]) -> String {
    if all.is_empty() {
        return "thrusts landed per recovery: none, it had no recovery".into();
    }
    let (s, n) = (sum(all), all.len() as f32);
    format!(
        "thrusts landed per recovery: mean {:.1} over {} recover{} (blows thrown per recovery {:.1}; in reach {:.1} s of {:.1} s)",
        mean(all),
        all.len(),
        if all.len() == 1 { "y" } else { "ies" },
        s.thrown as f32 / n,
        secs(s.in_reach as f32 / n),
        secs(s.seen as f32 / n),
    )
}

/// The animal's health as landed blows: `blows` is how many landed in its
/// recoveries and left it standing, and what they took between them.
pub fn budget(health: Option<i32>, blows: (u32, i32)) -> String {
    let what = "the animal's whole health budget";
    match (health, blows) {
        (None, _) => format!("{what}: not exposed (its health is kept a plate at a time)"),
        (Some(h), (0, _)) => format!(
            "{what}: {h} health; damage per landed blow not exposed (none landed in a recovery and left it standing)"
        ),
        (Some(h), (n, damage)) => {
            let each = damage as f32 / n as f32;
            format!(
                "{what}: {h} health / {each:.1} damage per landed blow = about {:.0} landed blows needed",
                (h as f32 / each).ceil()
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recovery_says_what_was_thrown_what_landed_and_how_long_in_reach() {
        let used = Opening {
            thrown: 3,
            landed: 2,
            in_reach: 48,
            seen: 72,
        };
        let idle = Opening {
            seen: 72,
            ..Opening::default()
        };
        assert_eq!(
            used.text(),
            "you threw 3 blows and 2 landed; you were within reach for 0.8 s of the 1.2 s"
        );
        assert_eq!(
            idle.text(),
            "you threw 0 blows and 0 landed; you were within reach for 0.0 s of the 1.2 s"
        );
        assert_eq!(
            tally(&[used, idle]),
            "thrusts landed per recovery: mean 1.0 over 2 recoveries (blows thrown per recovery 1.5; in reach 0.4 s of 1.2 s)"
        );
    }

    #[test]
    fn a_budget_is_told_only_from_what_was_read() {
        assert!(
            budget(Some(900), (4, 120)).ends_with(
                "900 health / 30.0 damage per landed blow = about 30 landed blows needed"
            )
        );
        assert!(budget(Some(900), (0, 0)).contains("damage per landed blow not exposed"));
        assert!(budget(None, (4, 120)).contains("not exposed"));
    }
}

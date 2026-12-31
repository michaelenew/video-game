//! Generated animals keep their own per-fighter records. A player can
//! already be winding up a different move by the time a blade gets there.

use sim::breed::world::Live;
use sim::{World, shadow};

/// One body's loss of health in one frame. Follow bodies across slot
/// changes. A replacement (even a sibling) hasn't taken its predecessor's hit.
pub fn damage<'a>(
    before: &'a World,
    after: &'a World,
) -> impl Iterator<Item = (&'a Live, &'a Live)> {
    before
        .bred
        .live
        .iter()
        .filter(|b| b.alive())
        .filter_map(|b| {
            let a = after
                .bred
                .live
                .iter()
                .find(|a| a.kind == b.kind && a.member == b.member)?;
            (a.health < b.health).then_some((b, a))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Swing(u8),
    Echo(u8),
    Effect(u8),
    Mark,
}

impl Source {
    pub fn attack(self) -> Option<u8> {
        match self {
            Self::Swing(k) | Self::Echo(k) | Self::Effect(k) => Some(k),
            Self::Mark => None,
        }
    }
}

/// Evidence for a particular hand on a damaged body. Don't guess from
/// proximity or whichever action happens to be running. Some effects
/// (e.g. a lingering fire) leave no per-body record of their source.
pub fn source(who: usize, before: &World, after: &World, b: &Live, a: &Live) -> Option<Source> {
    let bit = 1 << who;
    let player = &after.players[who];
    if a.swung & !b.swung & bit != 0 {
        return player.action.attack_kind().map(Source::Swing);
    }
    if a.seared & !b.seared & bit != 0 {
        // Only one sear bit per owner. Both copies of a Shuriken carry
        // the same move, but two different throws would be ambiguous.
        let mut effects = after.effects.iter().flatten().filter(|e| {
            usize::from(e.owner) == who && e.class == player.class && e.kind.once_a_pass()
        });
        let kind = effects.next()?.slot;
        return effects
            .all(|e| e.slot == kind)
            .then_some(Source::Effect(kind));
    }
    if shadow::going_off(a.tally.cashed, a.tally.cashed_for).is_some()
        && usize::from(shadow::cashed_by(a.tally.cashed)) == who
    {
        return Some(Source::Mark);
    }
    let echo = shadow::of(player)?;
    if echo.echo_used
        && !shadow::of(&before.players[who])?.echo_used
        && damage(before, after).count() == 1
    {
        return Some(Source::Echo(echo.echo));
    }
    None
}

# Frozen after waking on the Underfall (worker I, 2026-12-16)

**Reproduced**, through `play`, and as a test (`crates/sim/tests/underfall_wake.rs`,
`#[ignore]`d until the fix lands).

`start underfall novice` (any class), `do approach m0`, then `step 300` four
times beside the Brackenmaw until `you died -- you wake at -21,24 in 2.5 s`;
two more `step 300` and the body is at the spawn with full health. Every key,
`do goto`, jump and dodge then does nothing: `stuck: no way on from here: 0
landings tried from 1 places`. The planner is right: the body is not being
simulated at all.

**Cause** (`crates/sim/src/state.rs`, `World::advance`, the `Phase::RoundOver`
arm, the lost-hunt branch for `crate::underfall::is(self.arena)`, from commit
e7b09b78 "Underfall: the hunter is stepped by the place..."). When the pause
ends (`left == 0`) the arm stands every seat back up (`stand_back`) and
`return`s, but unlike its two siblings it never leaves the phase:

- the won branch sets `self.phase = Phase::Fighting`;
- the range/den branch calls `self.calm()`, which sets `Phase::Fighting`;
- the Underfall branch sets nothing, so the phase stays
  `RoundOver { winner: QUARRY, left: 0 }`, and every following frame takes
  the same arm: `stand_back` again, `return`. Nothing else runs, for ever.

A fall or a kick on the *quiet* Underfall is not affected (no hunt, `peaceful`,
`stand_back` straight away), which is why it only shows once the Brackenmaw has
been roused. It is on `claude/world-systems` before the Underfall merge too
(the branch already carried e7b09b78's state.rs), so it was never the kit, the
drops or the morph.

**Whose**: the place's (the Underfall lead's), in the engine's `World::advance`.
Not fixed here. The fix, checked once and reverted: after the `stand_back` loop
in that branch, `self.phase = Phase::Fighting;` (the herd stays, as the comment
says). With it the ignored test passes; un-ignore it with the fix.

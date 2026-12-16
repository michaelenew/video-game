# Systems lead — status

Seat made by the owner 2026-12-16. Owns: the Novice, looting, whether a
survival subsystem is needed, the morph's evolution (eats only every so
often; the Underfall shows the player it is fed). Branch `claude/world-systems`.

## Running

- Worker C (Sonnet, worktree): cut C = decision 0108 — A's equipment + a
  carried mend, a bare Novice between helpless and self-sufficient, loot
  found without luck, and a plan for moving armour/mend into the sim
  (today `play` applies them, so tapes do not reproduce). Branch
  `claude/world-systems-c`, `start underfall novice-c`.
- Morph worker (Sonnet, worktree): brief 02, two different cuts X / Y of
  the morph's evolution (eats every so often; found in the wreck; a
  discoverable sign in the Underfall that it is fed). Branch
  `claude/world-systems-morph`, `start underfall morph-x` / `morph-y`.
- Share (coordinator, 2026-12-16): at most 2 Sonnet + 2 Haiku at once.
  Haiku for blind walks and chores; Sonnet builds and judges.
- Full `cargo test --workspace` on head 6ea882c3+: passed (246 result lines, 0 failed, exit 0).

## Done

- Brief 01; cuts A (148b100f) and B (3c711090), both on this branch as
  `start underfall novice-a` / `novice-b`; four blind walks
  (`docs/world/systems/walks-01.md`), decision 0108.

## Decided

- Looting is equipment that changes your clicks, plus a carried mend
  (0108). B's lend clock is dropped.
- Survival subsystem: not needed yet (0108) — walkers asked for healing,
  which a mend answers; nobody asked for hunger or cold.
- Novice movement floor (coordinator): walk, 3.9 m held jump, at most one
  plain dash. Both cuts: walk 7 m/s, held jump ~4.0 m, one dodge (3.5 m in
  A loosely, 7.4 m in B; C measures it once).
- Carried things follow `sim::keep` (the bag outside World, use as input).
  0 World bytes so far.

## Next

- Blind walks of C (mixed with A as the control), Haiku and Sonnet.

## Needs from other seats

- Rig: (1) `do dodge` ends after 2 frames; `raw x+dodge 6` gives the real
  21-frame dodge. (2) `goto` walks testers into the Brackenmaw (4/4 walks):
  a way to keep clear of a named creature. (3) `obs` lists loot only on
  screen. (4) `score` says DOES NOT REPRODUCE for anything `play` applies
  outside the sim (our armour/mend, until C's plan lands).
- Underfall: 3/4 walkers were pinned under 6-9 m walls and could not get
  back up to the wreck with a plain jump + dodge (walks 1, 3, 4).
- Engine: none yet.

## Open questions for the owner

- None blocking. (0108's survival call is provisional; the owner may
  overrule it.)

# Systems lead — status

Seat made by the owner 2026-12-16. Owns: the Novice, looting, whether a
survival subsystem is needed, the morph's evolution (eats only every so
often; the Underfall shows the player it is fed). Branch `claude/world-systems`.

## Running

- Brief 01 (`docs/world/systems/brief-01-novice-and-looting.md`): two Sonnet
  workers in worktrees, competing first cuts of the Novice + looting
  (branches `claude/world-systems-a`, `-b`). Holds both fleet slots.

- Cut A in: `claude/world-systems-a` 148b100f, `start underfall novice-a`.
  Novice = Champion body, one plain swing at 40%; spear/maul remap lmb,
  jerkin/mail soak 25/50 %, all wear out. 0 World bytes. Gaps: armour and
  bare damage are applied in `play` around `advance`, not in sim (would need
  to be an input for netcode); full suite not re-run after its last edit; no
  morph. Waiting on B before blind walks.

- Cut B in: `claude/world-systems-b` 3c711090, `start underfall-b`.
  Novice = Champion body under an input mask (sword, jump, dodge); finds
  lend a masked button back for a few uses or 20 s (lance rmb, mallet mmb,
  traces E = Rush), resin pot mends 400; pack of 2. All four checks green,
  0 bytes. Gap: the mend writes health from `play` (needs a "use" input).
- Merge worker: A + B into one build on `claude/world-systems-mix`, start
  lines `novice-a` / `novice-b`, fixing `do attack` picking masked buttons.
  Then blind walks: 4 (A and B x Haiku and Sonnet), two at a time.
- Movement (both): walk 7 m/s, held jump ~4.0 m; dodge reported 3.5 m (A,
  loose) vs 7.4 m (B) -- to be measured once on the mix.

- Mix merged onto this branch (6bd1218f): `start underfall novice-a` /
  `novice-b`; play helpers no longer press buttons the Novice lacks. The
  merge worker could not run `cargo test --workspace` whole (disk full from
  worktree builds; freed 56 GB since): sim+play tests, versus-check (51,
  TIMING OK) passed. The full suite is still owed before an offer.
- Blind walks round 1: slot 1 A/Haiku, slot 2 B/Sonnet (running). Round 2:
  A/Sonnet, B/Haiku.

## Next

- Read both workers' self-played walks; then blind walks of both cuts mixed
  in one build, half Haiku / half Sonnet testers, per model.
- Then: the morph's evolution (feed cooldown; a discoverable cue in the
  Underfall), and the survival-subsystem call with evidence from the walks.

## Decided

- Novice movement floor (coordinator, 2026-12-16): walk, a 3.9 m plain
  held jump, at most one plain dash. The Underfall is sized to it; both cuts
  must meet it and report their movement numbers. Any shortfall goes to the
  coordinator at once.

- Carried things start from the existing precedent (`sim::keep`, owner
  2026-10-19): the bag is the player's game's, outside `World`; use is an
  input. No bytes taken without a bytes plan to the coordinator.

## Needs from other seats

- Rig: the `play` text game must show a tester an item on the ground, what
  they carry, and how to use it. Workers will add the least needed; the rig
  lead should review it.
- Engine: none yet (no `World` bytes requested).

## Open questions for the owner

- None yet.

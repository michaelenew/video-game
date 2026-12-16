# Systems lead — status

Seat made by the owner 2026-12-16. Owns: the Novice, looting, whether a
survival subsystem is needed, the morph's evolution (eats only every so
often; the Underfall shows the player it is fed). Branch `claude/world-systems`.

## Running

- Brief 01 (`docs/world/systems/brief-01-novice-and-looting.md`): two Sonnet
  workers in worktrees, competing first cuts of the Novice + looting
  (branches `claude/world-systems-a`, `-b`). Holds both fleet slots.

## Next

- Read both workers' self-played walks; then blind walks of both cuts mixed
  in one build, half Haiku / half Sonnet testers, per model.
- Then: the morph's evolution (feed cooldown; a discoverable cue in the
  Underfall), and the survival-subsystem call with evidence from the walks.

## Decided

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

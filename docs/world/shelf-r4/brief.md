# Shelf round 4 brief: the open plain

**The owner, 2026-12-23:** "The 'up' draw is one thing the world should offer.
Not everywhere though. The open areas need to be interesting as well."

**The job.** A round of throwaway lures for the open ground on the roof,
between the climb's exit (-24, 574), the tower (-126, 612), the mountain's foot
(-333, 583) and the sinkhole (`play`'s landmark "lid hole"; find its place).
Nine of nine blind walkers called that ground long and empty. **Not another
climb**: nothing here is worth more than a hop up. Things to do, find, watch,
or be hunted by, on flat ground. Many cheap ones, dense, then blind walks, then
delete what nobody went to.

**What the walks say works** (`../playtests/2026-12-23_shelf`, `_creatures`;
`2026-12-23_edge` on `origin/claude/world-underfall`): the country seen through
the hole; the Brackenmaw stalking the herd with nobody asking it to; a blood
and drag trail, which people follow; the worn way, followed by all. What does
not: things that look like a prize and are not (the tower's red root).

## Build eight to ten, at least two of each kind

1. **Watch / be hunted.** Animals doing something on their own, some harmless,
   one that comes for you. Creature owns species: use kinds that exist, change
   no species. Find the cheapest honest way to have them live on the roof (the
   bred pool, `breed::homes`; the herd and `crate::meadow`; a pack), and note
   that places are looked up by (x, z) and the cavern's floor is under the roof
   at the same (x, z).
2. **Tracks and marks that lead somewhere.** Prints, drag marks, grazed or
   trodden lines, bones, dung, a line of things dropped. Every trail ENDS at
   something worth it. (`underfall/signs.rs`, `trail.rs`, `cart_trail.rs`.)
3. **The ground itself.** A window in the roof with the country under it; a
   seep or pool; a ring of hollows made by raised rims; grass that hides you or
   something else (`underfall/cover.rs`); a hump that shows the next thing.
4. **Something to find or take, paid at once.** A take needs a slot in
   `World::loose` (eight, all used by the wreck): do not add bytes; if it
   cannot be done without, pay with a sight, a scene, or a scare instead, and
   write the need down.

Rules of thumb: something to notice every ten seconds of running from the exit
in ANY direction a walker is likely to take, thinner far out. Each lure is seen
from the last. No two alike in outline. Ask of each shape "what made this?".
Nothing pretends to be a prize or a way up. At most one sign of a maker.

## Hard rules

- CLAUDE.md whole; `../shelf-r1/brief.md` "Hard rules"; nothing at x > -36
  except data the sinkhole's side already needs (say so); leave the mountain,
  its rest shelf, the tower and their tests alone.
- **No new bytes in `World`, no change to a species, to `aim`, to shared
  collision, to the Oven's shape or to any versus place.** A small additive
  change in a file another lead owns (a table row, a home with a height) may be
  made on this branch so it can be walked, but list each one, with why: its
  owner is asked before it is offered.
- **It must show in the game and in the testers' picture**, or it is not
  built. A thing only the simulation knows is not a lure. The drawing of new
  forms is the Look lead's: use materials and forms that already draw well
  (turf, broken rock, logs, bones, ferns, water; see `look17/top`), and list
  what wants redrawing. No smooth ochre lumps, no planks.
- Each lure in its own file or table row, so a cut is one deletion.
- A cue for each in `underfall::lures` (seen / reached), so the logs say what
  each walker saw and passed. Cues are never in what a tester reads.
- Nothing traps, in the corner test's sense; frame budgets hold; report solids,
  drifts and the step time on the plain before and after.

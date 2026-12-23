# Shelf round 2: the mountain pays

Evidence: `../shelf-r1/results.md`, `../shelf-r1/walks/` (four blind walks).
The owner's wants and the hard rules are `../shelf-r1/brief.md`; they still bind.

## The cut (the lead's call, 2026-12-22)

| Lure | Evidence | Call |
| --- | --- | --- |
| Mountain + Hanging Stair | all four went for or ended near the mountain; the Champion wanted the frame on top and could not find the stair's start | **keep, and make it pay** |
| Peg | two of four tried it; both asked for a visible first step | **keep, give it one** |
| Tumble | two walkers stood on it (y 201); neither named it | keep as ground on the way |
| Tussock mat | no remark | keep as ground cover, not counted as a lure |
| Drover, Hawser, Bobbers, Welling | no remark from anyone | **delete** |

Caution on the deletes: the walkers had only 2 to 4 minutes each on the roof,
and nobody came within 130 m of the Welling, so it was never really seen. They
are cut because the method cuts what nobody goes to; git keeps them.

## Build

0. **First, check the start.** At e4f277e6 both walkers pressed forward from
   `start shelf` and fell off within 2-4 s; at f09e1107 the same press moved
   the fighter 1.5 m and stopped. The Underfall's rebuilt summit was merged
   between the two. Find where the climb really lets a player out now, which
   way they face, and what is one to five metres ahead. If the scenario is
   wrong, fix it, and say that those falls were the scenario's. If a real
   player stepping out would also fall, say so with positions: it is the
   Underfall lead's ground (x > -36), so report it, do not change it.
1. **One mountain.** The Underfall's `summit::PEAK`/`RISE` and `shelf::peak`
   both stand here now. The Shelf's is the one that stays; the Underfall lead
   deletes theirs. Until then make sure nothing is doubled in the place or in
   `play`'s landmarks, touching their files as little as possible.
2. **The stair starts where it can be seen.** From the exit, a player sees the
   first step of the way up the mountain and can tell it is one. The 360 m
   between is not an empty walk: something to do about every ten seconds.
   How is yours to solve; a way up that begins well short of the mountain is
   allowed.
3. **The mountain can be climbed** by every mover in `sim::class::MOVERS`, by
   jumps and dashes on things that sway or move, never a slow climb, with a
   catch under every drop. The Novice takes a first class at the first broken
   rock by the exit, so this is the first thing that class lets them do; say
   how far the plain Novice gets.
4. **It pays at the top, at once**: something the player gets (use a reward
   that already exists in the sim or the Systems lead's work on the line; do
   not invent a system) and a sight of the next pull.
5. **The peg's first step** is on the ground and visible. No drover.
6. **Lure cues** for what remains (`sim::underfall::lures`), so a walk's log
   says what was on screen, reached and passed.

## Prove

Every mover climbs the mountain to the reward in a test that drives real
input or the movement search, not a distance estimate; nothing traps; the spur
sight and the exit's sight of `summit::BROKEN[0]` stay clear; budgets hold.
Pictures from the fighter's camera: the exit, the first step, half way, the
top. Look at them, and ask of each "what made this shape?".

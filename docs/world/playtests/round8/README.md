# Round 8 blind walks: does the walker head for the fall and try to go up?

Build: claude/world-underfall at c8156be9 + fmt (the course merged, the wreck on the landing). `start underfall novice`, slot 1 Sonnet, slot 2 Haiku, 2026-12-19. Both audits passed (warnings: the harness hand-back only). Logs: /tmp/blind-logs/slot{1,2}-20261219T154921-run1.log (not kept in git).

| | Sonnet (slot 1) | Haiku (slot 2) |
| --- | --- | --- |
| played | 10:14, not dead, hp 49 | 10:05, not dead, hp 1000 |
| took the wreck's gear | maul, jerkin, mail; both salves | jerkin, spear, mail; both salves |
| headed for the fall | yes, at frame ~13400 (after the wreck and the fights) | yes, at frame ~12400 (`goto -1 540`, then `-1 640`) |
| reached the course's foot | yes: (0, 537.6), y -3, on the lake bed among the foot's spires | yes: walked through it along the bed at x ~0 to (-0.3, 637.6) |
| tried to go up | jumped and crouched on the spot looking up (frames 15414-15504); later tried a slope elsewhere | no; stood under the fall looking up (frame 29691) |
| highest point | the lake bed (y -3); 8.5 m on a slope far east | the lake bed |

**Answer: both head for the fall; neither climbs a single stone.** 0 of 2.

## Why (the lead's reading)

- **The foot is entered from below.** Both walked the bed between the foot's stones at water level (x ~0), so they stood in a forest of spires taller than a jump. Sonnet's eye there (`sonnet-at-the-foot.png`): tall grey pillars, no low first step in view; the obs called it "a bluish broad mass, ahead, 6-44 m away, at least 11 m tall". It read as a wall.
- **There is no first step from dry ground.** The way to the fall is mostly water (the owner's note: more land, round 9), so the walker arrives at the foot wading, and the course's lowest stand is not where the walker is.
- **The stones up the fall read, from the wake spot, as "wreckage tumbling down it"** (Sonnet). The column of stones is seen; it is not read as a way.
- Haiku asked to "name landmarks I could walk to": `course` and `crag` were on its landmarks line, but nothing said the course was a way up.

## Other faults both met (not this round's question)

- The ledge under the landing cannot be climbed back: the gear left on the landing is lost after the first drop (both). The no_traps test walks the ramps; a walker's `goto` does not find them.
- The camera pitches hard during an attack (down for Sonnet, up for Haiku): the walker cannot see what hits it (the Rig lead's camera-on-attack change; reported again).
- Long walks with nothing in them (frames ~14000-35000 for both).
- Haiku saved a tape to the lead's scratchpad path, which it read from the harness's environment text (not from the game): reported to the Rig lead.

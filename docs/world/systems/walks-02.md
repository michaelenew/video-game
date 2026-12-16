# Systems round 2 — cut C, with cut A as the control (build f6e13cc9)

| # | cut | model | slot | outcome |
| --- | --- | --- | --- | --- |
| 6 | C | Sonnet | 3 | wagon found at once; spear+mail+2 salves; **killed the Brackenmaw** (spear broke near the end, bare hands finished it); healed twice; lowest 407 |
| 5 | A (control) | Haiku | 2 | geared in 17 s; never attacked; hunted and **died** at f12137, no heal |

## Walk 5 — A control, Haiku

- Loot found at f420 by turning (A has no wagon cue). Took all four, the
  swap rule read clearly ("set the spear down").
- Never attacked. `goto` walked it into the Brackenmaw three times; pinned
  by walls; mail coat broke; killed by a rake from behind at 60 -> 0 hp.
  First death of either round.
- Verbatim: "Heal. Trying to recover HP after frame 8817; no salve or rest
  found." "The loot, the herd and the dodge/armour mechanics read clearly."
- Rig: HUD label showed the Brackenmaw at 112 m while `obs` hid it (line of
  sight); `goto` into the creature again.

## Walk 6 — C, Sonnet (36,126 frames)

- Walked straight to the wagon (the cue worked: "I walked to the wagon,
  frame 0 to 217"). Spear, mail, salve. `take` grabbed the jerkin when it
  meant the salve (nearest wins) and set the mail down; swapped back.
- First exchange took 519 off the Brackenmaw. Retreated, mended 615->965,
  came back later: spear carried the fight from 5272 to ~1900, cracked,
  splintered; **bare hands finished it** (1928 -> dead). Mended after.
  The whole arc 0108 asked for: gear decides it, runs out late, bare Novice
  not helpless, heal used at the right moments.
- "Killing the 7000-hp brackenmaw with a spear that broke, then with bare
  hands, was the best moment."
- Wishes: pick which item `take` grabs; see blows left without `gear`;
  compare a piece before swapping. Stuck: dropped a 9 m ledge, could not
  get back to the wagon or the maul (Underfall); long empty walk to the
  lake; look pitch drifting to the ground (rig).

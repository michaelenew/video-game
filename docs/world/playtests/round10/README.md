# Round 10 blind walks: the Underfall, as the Novice, with the Engine's water

The success test is the same as round 9's: do walkers use the land, step onto
the course on their own and climb it, and how far.

**Result: 0 of 2 climbed. Neither stood on the apron.**

| Walker | Played | Audit | Furthest toward the fall | Used the land | Climbed |
| --- | --- | --- | --- | --- | --- |
| Sonnet, slot 1 | 10:18 | passed | (-0.3,585), swimming under the fall | partly, to (-40,380), then swam | no |
| Haiku, slot 2 | 10:02 | passed | (24,236), in the shallows | no; never left the landing basin's end | no |

## Sonnet

- **Walked the main dry way.** It ran `do goto -30 300`, then `-40 380`, and
  `goto` took it there on land. From the end of that, it asked
  `goto -100 500` and `-60 420`. Both were refused honestly: "deep water
  ... goto does not swim".
- **Swam the rest.** It then held `w` into the lake and swam the last 200 m to
  the fall. At 0.3 of a walk that took about 4,500 frames.
  - `sonnet-at-the-end-of-the-dry-way.png` shows its view.
  - The green land carries on ahead-left, low and thin, under the fall.
  - The course's foot is a grey stack at the fall.
  - It did not read the land as the way on.
- **Met the foot from the north-west, in water.** At (-13,548), feet in
  water at y -1.1, it faced the foot's low boulders: "a long low mass,
  5-23 m away, about 6 m tall" (`sonnet-at-the-foot-from-the-west.png`).
  - It jumped at them twice. They are 6-7 m over the bed, a wall from the
    water.
  - The two first steps are on the apron, 10-15 m south of it and out of
    that view.
- **Swam on under the fall**, where the falling water held it, then swam back.

## Haiku

- It never set out for the fall.
- After the gear and the first fights, it spent frames 7925-28499 trying to
  `goto -34 34`, back up to the wreck, from the landing basin. Each try ended
  "stuck: no nearer the goal".
  - The slab stair (`underfall/scramble.rs`) is 40 m west of that line.
  - `goto` does not find it unless pointed near it.
- It ended in the shallows at (24,236), fighting the herd.

## What this says

- **The dry way stops being read as the way.** Somewhere about z 380 the
  main way turns, narrows or drops below a reading as land. A walker who has
  followed it will press on in the straight line and swim. The land should
  carry on plainly toward the fall in the walker's view: broad, higher than a
  sliver, with no stretch where it reads as water.
- **The foot faces the north and west with a wall.** The low boulders stand 6-7
  m over the bed, which from the water is a wall. A swimmer or a walker who
  comes round that side meets no step. Either the foot's boulders on that
  side come down to steps out of the water (within the 0.8 m climb-out, then
  Novice rises), or the apron wraps round to that side.
- **The way back up to the wreck is not found by a walker who wants it.** The
  stair is real and tested, but it is off the line a walker takes. A
  walker's first try is straight at the wreck. If it is meant to be found,
  it wants to be on or beside that line, or seen from it.
- **Rig's:** `goto`'s "stuck: no nearer the goal" gives the walker nothing to
  go on (both walkers said so).

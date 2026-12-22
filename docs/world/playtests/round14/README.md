# Round 14: four blind walks, Underfall, Novice (2026-12-22)

Head 0fa064ea (Underfall 642ff15f and 33581f9c); the first walk on 24106dcb. Audits pass, all played 10:00 or more, none
was sent back. The files beside this one are each walk's report and the tester's own words. Slot 3's run also has a
fork at its very end, so "ended at f326" there is the fork, not the walk.

| Walk | Model | Went | Highest | Out through the roof | Died |
| --- | --- | --- | --- | --- | --- |
| slot 1, 19:34 | Haiku | wreck, herd, fall, the course's foot, a tree | y 79 | no | no |
| slot 1, 22:55 | Sonnet | wreck, crag, the pillar, the surface, back down the hole by jumping | y 190 | yes, frame 28492 | by its own jump |
| slot 2 | Haiku | wreck, fights, the course's foot, crag, lake | y 88 | no | no |
| slot 3 | Haiku | wreck, crag, lake herd, stuck on the crag's steps | y 83 | no | no |

**The place**
- One of four climbed the pillar to the roof. It saw the stair of floating stones from the top of the crag, asked
  `climb course`, and called finding sky the best part. Slot 2 asked `climb course 30s`, got to y 51 when its 30 s were
  up, and went elsewhere.
- The surface: "mostly empty flat grey", "the dull stretch"; the big peak's first ledge was too high for it.
- The crag took more time than anything else: three of the four went there, and two were stuck on its steps, both ways.
- Three of the four watched the brackenmaw hunt or feed at length; two called it, or the small fights, the best part.
- Nobody named anything to do at the lake.

**The rig** (not evidence about the place)
- Slot 3 had walked up to y 26 on the crag; `go -34 34` (the wreck, 330 m back) then took it UP, to y 57, 65 and 79
  over three asks, not down, and `go down` brought it back only 2 to 14 m at a time. The worst bot fault left.
- "New" stops for lakestilts 350 m off, even with `wake new=off`; `take <name>` refused a piece in reach because another was nearer. Being fixed.
- Two testers took their own body, seen from above, for a thing ("a blue cylinder").
- `go waterfall swim` wanders among the step stones. The status line says "free air" when afloat.
- `look at near` is refused though `do attack near` works.
- Two could not see what they were fighting: the look dropped to the floor (being fixed), or a wall filled it.
- walks.py misread two of the three walks at first (a tester who started again, one who forked, at the end). Fixed.

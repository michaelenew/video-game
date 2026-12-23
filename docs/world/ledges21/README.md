# Every ledge of the climb can be grabbed (the owner, 2026-12-23)

"Some of the disks on the climb up the waterfall have ungrabbable ledges ... Every ledge needs to be grabbable", then: "A ledge can
be grabbed because it's a ledge." **The rule changes, in the engine; no stone is re-shaped to make room for a hanging body.**

`sweep_still_stones.txt`, made by `sweep.rs.txt` (a `sim` example): a Champion's body flown at each edge from 16 bearings, 0.3 to
0.5 m out, 0.2 to 0.9 m short of the top, 6 to 7 m/s in, W held. Still stones only.

| | edges | held |
| --- | --- | --- |
| foot boulders (flared) | 112 | 0 |
| spire | 16 | 0 |
| shore plates (the body is in the water) | 240 | 0 |
| foot's hung rounds | 112 | 79 |
| the line's rounds | 832 | 559 |
| shelf slabs / resting slabs / lookout | 256 / 160 / 16 | 218 / 160 / 16 |

Not done: the swaying stones; a rising or faster body; the reason for each refusal. (A first sweep that dropped the body further
out gave far less: it never reached the stones.)

## Why the line's still stones refuse a hand (first counts, 2026-12-23)

26,400 flights at 75 still stones of the line (16 bearings, 11 approaches, stick in and none; the Novice). Of the 6,903 refused at the edge:

- **5,403: rounding.** A body pushed flush against a face ends up to 1 mm inside its own radius, and `Terrain::ledge_near` reads that as
  already over the top. The rule, not the stone.
- 1,419 took hold of another edge instead, mostly the stone's own lump below it.
- 36 went through the height window in one step; 34 had no headroom beside the edge; 8 were out of reach with nothing holding; 3 were rising.

A further 4,702 flights never reached the edge at all, being jumps too short; those say nothing about the rule. Held and climbed: 14,400.

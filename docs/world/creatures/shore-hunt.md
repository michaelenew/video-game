# The Brackenmaw hunted on the shore

2026-12-23. `fight --shore [--alone] [--at x,z] [--each]` (`crates/hunt/src/shore.rs`): the scripted hunter,
its hands held to a person's, against the Brackenmaw where the game has it, 26 m apart on the shore's
dry ground at (-6, 260), with the place's animals or (`--alone`) without. A hunt is **won** when the creature
is killed or beaten to its break-off (35%) and limps home. `--knob <id>=<raw>` tries a number and keeps nothing.

`fight --arena underfall` is not this hunt, and its "0 of 40" meant nothing: it starts on the ledge 45 m up, the
script walks off, and fights on with a tenth of its health.

**Mended the same day** (creature lead): the pounce stops at its mark and does 60, not 90. The shore is now
32, 29, 31, 38, 32, and for the Novice 17 bare and 32 in spear and jerkin; the feel log has both tables.
What follows is how it was found.

## Won of forty

| | Champion | Reaver | Elementalist | Blood mage | Dual mage | Novice, bare | Novice, spear and jerkin |
|---|---|---|---|---|---|---|---|
| its own arena (to the death) | 34 | 17 | 26 | 38 | 28 | 23 | 36 |
| **the shore, as it is** | **0** | **1** | **23** | **6** | **16** | **0** | **0** |
| the shore, its pounce at 16 m/s for 30 | 24 | 7 | 29 | 33 | 26 | 3 | 7 |

With and without the animals the rows are the same to within a second or two.

## Why

1. **Its pounce goes twice as far there.** The same move carries it 4.5 m in its arena and 8.4 m on the shore
   (the mean of a hundred or more of each, a Champion). A creature pulls up short of the wall it is kept
   inside (`Monster::walk`, "It pulls up short of the wall"): from 30 m/s its stopping distance is most of that
   arena, so there the launch is nearly always cut. The Underfall has no wall near. It lands past her, and
   the second it then stands open, the best opening there is, is spent out of reach: she is over 5 m off for 73% of its
   openings on the shore and 54% in the arena, and lands a third as many blows. Every number of it was
   set in the arena.
2. **The shallows.** Half of that fight is in water past the knee, where she walks at three quarters and it does
   not slow. It drifts there; nobody chooses it.
3. Not the animals, at this place. Inland they are: at (40, 130) they took 660 of a Champion's 1000 health, at (60, 180) 417, at
   (-60, 110) 383, at (-46, 181) 220: whichever of the bred creatures live there, two or three kinds a hunt.

The row at 16 m/s is a trial and not a proposal of a number: the creature is its lead's. What would hold in both
places is a pounce that stops at its mark, as its hit already lands there.

# Fleshed bodies 24 and 29, seen moving

**The fall below is not in this head** (aa7ec3f5 on look20/flesh; the lead, 06:35Z). Seen in its film:
as 29's and 24's legs fold, the body RISES and hangs over the ground for most of a second with its
forelegs tucked, before it rolls. The fold swings a shin under the floor and the last lift then raises
the whole animal by as much. The body must only ever come down; a leg is laid along the floor instead.
Row 4 ends as scraps.

Six kinds now have grown bodies: 4, 7, 17, 24, 29, 31. Rows 7, 17 and 24 wear flesh. **29 is on its old boxes in this head**: fleshed, it hit the Reaver about twice as hard, and Creature is looking at that; the pictures of 29 below are of the fleshed one (8385dbf5).

## What was wrong, and the rules that mend it (`bredskin.rs`, the bake only)

- **A box inside another got no skin of its own** (row 24's thighs and hip masses). The trunk's
  skin beside a hip mass now goes with the mass, and the mass's skin beside its limb goes with the
  limb, fading out so there is no seam.
- **Row 29 in Inflate** was not the hip: the test printed the striking part's name for a bare face.
  The bare face is the **shoulders'** rear one, where they meet the barrel, in the middle of the
  trunk. The nearest skin was the flank, standing 8 cm off the box and carried further off by the
  swell: 0.87 m against 0.855 m. A trunk's skin is now drawn in on to its box past 1 cm (by 70 % of
  the excess). The hip masses keep their size and do not swell, in the body as in the skin.

No limit moved. All six kinds pass `bredskin::` and were baked again. The test now names the right
part.

## Colour (`look::brood`, judged in the game)

A head's school mask is a cap on the crown; a solid magic part darkens into the animal at its lower
half; the dark side mask is now one of four faces by the genes. Row 4 is **still pale**: lowering
the cave's lightest body colour failed the neighbour-colour test, and was put back.

## The fall (`view::wild::fall`)

Standing legs fold at hip and knee, the body comes down on them, the neck and head last, then it
goes over. A heavy one is slower. A swimmer goes belly up and floats or sinks by its size.

## Pictures

All from the game, `--underfall --p1 champion`, the fighter's own camera, the fighter driven by
`DEMO=1 SHOT_PRESS`, `SHOT_SLOW=1`: one simulation frame a picture. The videos hold frames 50 to 139
one by one at real speed, then every third frame.

| picture | what | what is still wrong in it |
| --- | --- | --- |
| `row29_walk_and_fight.mp4`, `row29_fight.jpg` | from 14 m, it comes in and fights | the head is still yellow on top, a smooth dome; the eyes are flat discs stuck on; at frame 220 a pale flat sheet spans a raised limb and the flank (skin grown across two limbs that touch at rest, and stretched); close in, it covers the fighter |
| `row7_walk_and_fight.mp4`, `row7_fight.jpg` | the many-legged one | it mostly stands; the rear ball is smooth and as loud as the head; grey see-through smudges round its head at frames 120 to 145 (not traced); filmed before the colour rules |
| `row24_walk_and_fight.mp4`, `row24_fight.jpg` | across the reeds | it sits half in the water and does not walk; small details cannot be judged |
| `row17_walk_and_fight.mp4`, `row17_fight.jpg` | the small one | 0.8 m long: nothing but its outline can be judged |
| (on that branch) `falls.mp4`, `falls.jpg` | rows 29, 24, 7, 4 held where they stand, then dead | row 4, a wide one, ends as a flat heap of pieces; the fold is a hinge, not a slump; the carcass of 29 lies with its legs out straightish |

The row 7 film was taken before the colour change and the fall; 29's was taken after both.

**Not seen: a sustained walk close to.** In these runs the creatures stand, then rush. So whether
feet slide is not judged. The skin goes where the simulation's boxes go, so a slide would be the
gait's. No tear was seen at a hip or a knee.

`falls` was taken with a throwaway edit (`SHOT_BRED_MOVE=dead,run`: die at frame 80 and count on),
not committed.

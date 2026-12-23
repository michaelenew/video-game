**Not in the game (the lead, 2026-12-23): kept as `rim17.patch`** until the drawing can go with it. Better beside the exit and the broken rock; but a pale panel now shows on the far side, from below the edge reads as fine teeth, and there are more seams where a point exactly on the line has no ground.

# The torn rim of the fall's hole (round 17)

Novice, Xvfb 1280x760, lavapipe, release, the spots of
`../look15/summit/README.md` (`l_rock_after` stands at z 561.3: 561 is now a
seam between two rows, and a fighter put exactly on a seam drops through).

## What changed (solid only; nothing in `crates/game`)

- `rent::FALL_TORN`: the hole's outline torn, a point every 2 to 3 m.
- Round the fall's hole (`z` 495 to 584, `x` -46 to 36) the lid and the infill
  are cut in rows 1 to 3 m deep to that line, not 5 m to `FALL_HOLE`.
- Where the rent's edge is the hole's (the notch), the rim is the lid's alone.
- Boxes: lid 353 -> 386, infill 106 -> 149 (+76). `tests/rent.rs` holds the lid
  under 400.
- A step near the hole: 21 to 23 us before, 19.6 to 20.9 us after (best of
  seven, the machine shared: no difference that shows).

## Still wrong

- **The rim is still axis-aligned**: square-cornered teeth at 1 to 3 m, not
  turned rock.
- **Pale panels** (one in `g_edge_after`, one in `l_rock_after`):
  `forms::cavern::throat` draws a 55 m lit face on every infill box near a
  hole, and a short box sticking out shows as a pale sheet. **For the Look
  lead:** round the fall's hole draw the throat from `rent::FALL_TORN`, or do
  not light the short faces.
- `h_below`: the throat is torn in outline but finely ribbed, a rib a box.
- A point exactly on a seam between two rows has no ground under it, as at
  every seam of the roof already; there are now more seams by the hole.
- The stones, the pale column and the flat ground are as before.

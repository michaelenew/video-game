# The climb out of the water, seen (2026-12-24)

Films at real speed (one simulation frame in three, 20 a second), and the same frames as stills. All on the Underfall's lake, the
recruit, the fighter's own camera turned where "from the side" says. The climb was filmed with Engine's longer times stood in
(`water_out_quick` 24, `water_out_slow` 40, patched for the build and put back); the drawing goes by the share of
`out_frames()`, so it fits whatever they set.

| film | what |
| --- | --- |
| `climb_low_from_behind` | low stone (top 0.39 m), 32 frames, walking on and stopping (`SHOT_AT=-14,544,0` facing 180) |
| `climb_middle_from_the_side` | 0.44 m, 33 frames, then standing still (`-24,540,0` facing 0) |
| `climb_high_from_behind` | 0.62 m, 36 frames, standing after (`20,494,0` facing 180) |
| `swim_from_the_side` | five seconds of the crawl in deep water (`-20,590,0` facing 180) |

## What it was, and what was mended

- **The "walking swim".** Water 1.6 to 2.6 m deep drew a swimmer as a blend of the wade and the crawl: upright, legs striding.
  The Underfall's lake is about 2 m. The simulation holds her at the surface from 1.6 m, so the blend now ends 0.2 m past it
  (`view::wade::EASE`).
- The climb was the ledge's; now `view::ledge::haul`. Seen in the first films and mended: knees and shins went into the rock
  (kept out now, tested at three heights), hands held short of the rim (laid further on), the knee came over too early.

## What is still wrong

- She is half see-through through much of the climb and the swim from behind: the game fades the own body under the crosshair.
- As the climb starts the hands are a little over and short of the drawn rim for a few frames (side film). The drawn stone and
  what is solid may not agree at the rim; not measured.
- The knee over reads as a high step on to the edge more than a knee laid on the bank.
- No water runs off her.
- Only stones: no bank of land that is climbed (the shores found walk out through the shallows). "Running on after" is in
  `climb_low_from_behind`; the high bank is only filmed stopping.
- The crawl's legs hardly show under the water; from behind it can read as upright, because the body is seen end on.
- `climb_high_from_behind` was filmed before the wade mend: its approach is the old half-walk.

## Kit's columns of light

`look::beacon`: none within 25 m, whole by 40, thinned to a thread far off, in `novice.rs`, `tended.rs` and `keep.rs` (whose
gold columns over loose gear were the yellow poles by the wagon). `first_view_columns.jpg` is the first view.

Still wrong: a short pale green upright remains by the hunter; it is there unchanged with and without this, too short and wide
for a column of light, and not identified. No column was looked at from 30 to 60 m, where it comes in.

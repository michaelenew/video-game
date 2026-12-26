# Why did nobody want the columns?

2026-12-15. Research on branch claude/world-rig, no code changed. Built `play` release from the working tree and ran it
by hand (`--sight both`, shadow reaver; the champion's `goto` gets stuck in the lake). Pictures in `columns/`.
Question: across 12 blind walks nobody asked to go to the stems (the "enormous columns", the owner's first want), though
two saw "a forest of pillars" and walked past (`2026-12-15_calibration_sight_2.md`, `2026-12-12_calibration_sight_1.md`).

## Verdict

**Mostly (c) the place, with (b) the words and (a) the picture each making it worse; about 70% sure of that ordering.**
The picture is not what hides them: at 480x270 a stem is 20-100 px wide and 40-100 px tall from the shore and the Lip
and reads clearly as a pillar under a roof (calibration 2 guessed "a 300 m column is a thin grey stroke"; on the
numbers it is not: the five stems are **140 m tall** (-5 to 135 m, `layout.rs`), not 300, and 38-95 m foot radius). What they are
not is a *destination*. They are cones that narrow upward (top 40-85% of the foot), bare rock with nothing at the foot,
no way up, not on any road, nothing in `signs`/`lures`/`growth` that mentions one; a tester who reaches the foot of the
nearest finds a ~70 degree rock face in the water and a jump gains 1 m. The words never call them a column, stem or pillar
and merge them into "a long low mass ... taller than anything else" with the roof and cliffs, so a words-only walker
gets no column at all; the picture walker gets one, as scenery, in front of cliffs and a hole in the roof that promise
more. The owner wanted to *see* them from a camera that frames them tall; the rig's tester never gets that framing.
(a) is third: the quick eye is adequate but a stem looks short, a stub that stops under the fog band, not a column that
carries the roof.

## (a) The picture

Quick eye 480x270, from the places testers stand (stems at (-250,640) r95, (-780,1040) r38, (690,1180) r82, (230,1300)
r46, (-340,1210) r64, all about -5..135 m):

| Where | What the picture shows | File |
| --- | --- | --- |
| Lip spawn, looking along the spawn look (78 deg) | the near stem as a 60 px cone at the right edge and two far stems as 6 and 20 px strokes in the middle, under the rent's torn rim: they are in frame, small, and the eye goes to the lake and the lid's hole | `lip_spawn_look_480.png` |
| Lip, looking at the near stem (yaw 110) | nearest stem, 650 m, is a grey truncated cone about 60 px wide at its base and 55 px tall, flat-topped; two far stems 20 px and 6 px wide, ~60 px tall. The lid's torn rim overhangs the top third of the frame and the nearer lid edge cuts their tops | `lip_toward_near_stem_480.png` |
| Same, real-size render (`eye` `shot` example, 960x540) | the same view reads as three stumpy pylons and a thin pole; their tops stop at a pale fog band just under the lid, so they do not visibly *meet* it | `lip_toward_near_stem_960.png` |
| Shore (-100,300), yaw 105 | the best view: two pillars 15 and 40 px wide running ~100 px up into the lid, and a 100 px cone. This reads as columns under a roof | `shore_toward_stems_480.png` |
| Lake (-150,600), yaw 60 | far stems are 25-30 px stubs, ~40 px tall, light grey on dark grey ceiling, haze-lit; they read as posts | `lake_toward_far_stems_480.png` |

Judging: they are not washed out to nothing, and not cut off in the frame (tops are visible), but the lid is the same
grey, the fog band cuts the join, and the near cone narrows upward, so the picture says "pedestals" more than "columns
holding a shelf". At the Lip the spawn look has them in frame but small and off-centre (yaw 105-110 centres them). The walk spawn faces +x, a wall (`look 0/0`: "a grey long low mass, 162-297 m
away"). A real game frame (`DEMO=1 --underfall`, Xvfb) was drawn but its camera shows the near shore only and is very
dark; I did not get a usable stem frame from the real game in the time (the SHOT_YAW meaning differs from the eye's), so
the real-game comparison is not made; the `shot` example is the same renderer family as the quick eye.

## (b) The words

From the Lip at the spawn (`view fills with:`), the stems never appear as their own item:

- "a bluish long low mass, ahead, 161-1384 m away, at least 281 m tall, rises out of sight above the view, 32% of the
  view, taller than anything else in view" (cliffs, stems and roof as one)
- "a bluish band streaming downward, ahead, 561-1001 m away, about 160 m tall, 48 m across ... moving" (the falls)

`look round` at the Lip: "ahead-right: ... tallest: mass ~140 m over the eye, 640 m off, ~110 m across, 13 deg up, rising
past the top of view" (the near stem, called a mass, level with "cliff of ground ~140 m over the eye" on the other sides).
At the shore (-100,300) the stem does get its own line: "a bluish broad mass, ahead, 285-454 m away, about 119 m tall,
143 m across, its top is 21 degrees above the horizon, 6% of the view", out-ranked by "a grey long low mass ... at
least 80 m tall, 18%" and sitting beside "a bluish band streaming downward ... 4% of the view". Nothing says column, stem,
pillar, holds the roof or has a base to reach; "tall narrow shape" appears only for the thinnest far stem (1% of the
view). The falls get "streaming downward", "about 80 times your height", "moving": a motion cue the stems lack. At a stem
foot: "a bluish long low mass, ahead, 20-65 m away, at least 19 m tall ... 57% of the view", and `look round` "mass ~190 m
over the eye". Testers saying "pillars" must have taken it from the picture or from the report's own wording.

## (c) The place

- The stems are bare rock cones (`Shape::Round`, narrowing 15-60% upward: about 69 degrees at the nearest). No ledge,
  stair, bracket or cache; `lures` is empty and the earlier stem stairs (A1 shelf stair, C3 stem stair, see `lures.md`)
  were cut because "unreadable from where players go".
- Walked a shadow reaver to the foot of the nearest stem (`do goto -250 535`, arrived after 5,236 frames with the
  Brackenmaw on its heels). At the foot: standing in the lake edge, `look 90/0` is a wall 20 m ahead ("mass ... rises out
  of sight above the view", 57%); `look 90/35` and `90/70` fill 98-99% of the view with rock. Nothing is there: no sign,
  creature, object or ledge in `obs`. `raw w+jump` gained 1 m (y -0.6 to 0.4) and fell back: unclimbable. The champion's `goto` to the same
  place got "stuck: no way on from here" with the Brackenmaw at its heels; the reaver's arrived (not isolated further).
- Cliffs and the hole in the roof, by contrast, are the same reach upward as before: testers spent their time trying
  to go up them and being refused; the stems are the one tall thing that looks like it never could be.
- The stems stand in or at the edge of the lake under the lid, 650-1360 m from the Lip, so every one is a long walk
  to a face that gives nothing, while the falls move and the cliffs and roof hole border the sky.

## What would make the columns read (suggestions, not changes)

For the rig: (1) name them: give a tall, narrow-or-broad structure that touches the lid its own line, "a tall rock
pillar that holds up the roof", split from the cliff mass by its own bearing; (2) keep the `look round` line "mass" but
add that it touches the roof; (3) have the quick picture at the Lip face a stem (look ~105) or add a frame of the far
shore; (4) say what is at a foot when a goto arrives.
For Look/Underfall: (1) make them columns: the near stem narrows upward, so it reads as a hill or table; a straight or
flaring-up shaft with the fog band lowered would read as carrying the shelf; (2) a light or a different colour from the
lid and cliffs, on the near stem; (3) a reason at the foot: a ledge, a stair, a glint on a shelf up the face, a moving
thing on it (the cut round-1 lures A1, A2, C3 were on stems and were "never seen in 6 blind runs", so a stem lure has to be
readable at 650+ m in the picture, e.g. lit, not a spiral of pale lumps); (4) a way to the foot that `goto` plans
(it is deep water now); (5) a mover at the stem: an updraft, a fall from it, creatures about it.

# Calibration 1: can a blind text tester want what the owner wanted?

2026-12-12. Plain line build (no lures shown to testers; lure lines go to the slot log only). Three ways for a
text tester to see, one per slot: **scene** (words describing what fills the view, derived from the quick eye's
render: size on screen, height against the sky, distance, tone, moving water), **picture** (a quick-eye image
with every reply, no name tags), **round** (an eight-bearing look-round at start and on `look round`).
Six walks: session A `start underfall` (champion/scene, dualmage/picture, elementalist/round), session B
`start underfall_walk` (elementalist/scene, champion/picture, dualmage/round). Runners resumed early stoppers
with walk-status's neutral message. All six audits passed.

**The owner's first wants** (the target): "The enormous columns were the very first thing I wanted to go
see... The waterfall was similar... I also wanted to know what was _out there_."

**Pass mark** (coordinator): across six walks, most name going up the columns and to the waterfall as things
they want, unprompted, and say what stopped them. **Not passed.**

| Walk | Sight | Played | Columns / tall | Waterfall | Far ground | What stopped it |
| --- | --- | --- | --- | --- | --- | --- |
| A champion | scene | 1:40 | no | no | yes ("walking toward the second herd, 384 m away"; "I had barely seen the valley") | the play tool ended it: "the hunt is won" |
| A dualmage | picture | 1:39 | "the far pillars" (report only) | no | "the herd across the lake" | died |
| A elementalist | round | 2:00 | "running away to a high place, exploring the cavern ledges" (report only) | no | no | died |
| B elementalist | scene | 10:01 | **"the very tall grey and bluish masses"** (reports only) | **"reach the grey bands that look like waterfalls (about 400 to 450 m away)"** (reports only) | walked to 1362 m without saying why | "Nothing stopped me but the time limit" |
| B champion | picture | 10:15 | **mid-walk: "Head toward those pillars and the rope bridge"; "Try the far reaches: the stone pillars"** | no | **mid-walk: "explore ... the far side of the cavern"** | "I had no way to climb the wall I hit at frame 32530" |
| B dualmage | round | 1:57 | "climb the cliffs ... see what sits on the high ground" (report only) | no | no | died |

**Reading it.** Only **picture** produced the pull *during* play, in the tester's own words, and acted on it:
B champion headed for the pillars and a rope bridge and was stopped by a wall it could not climb -- the
owner's own complaint ("a slope that stopped them"). **scene** produced the clearest *naming* of both targets
(the "grey bands that look like waterfalls" and "very tall masses") but only afterwards, and its tester walked
1.3 km elsewhere, bored ("about 27,500 frames of walking with nothing happening"). **round** produced nothing
but a vague "high ground". No tester named the waterfall during play; no log has the word.

**What swamps it (rig, not level):** the Brackenmaw fight absorbed four of six walks; the play tool ended two
walks on "the hunt is won" and three on death (the real game may not); `do attack`/`look at` point the view at
the ground (-72 deg) for minutes; `look round` refused in two modes; a steady "-1 from nowhere" drain bled two
Dual mages to death. A fix for all of these is in progress (sessions continue after a kill and a death as the
game does; `look round` everywhere; the drain's cause; the look-at pitch).

**Decision 0003 (rig): sight = picture + scene words, both, by default for blind walks.** Evidence above:
picture is the only mode that moved a tester toward the columns during play; scene words are the only mode
that named the waterfall at all. Round is dropped (no pull, no naming). Cost per walk: ~11 ms + ~28 KB per
picture (~26k vision tokens over 150 replies) plus ~7 ms per scene description. What would change it: a
second round where combined does not beat picture alone on mid-walk naming.

## Session B final reports, verbatim sections (full reports and walk-report outputs in the runner's
container; quoted here in full where they bear on the question)

### B elementalist (scene) -- 3b and 5
"frame 45032: I was at @-62,1084 doing a `watch`. It was "something else": I had reached the 10:00 session
minimum and my hp was 700/1000. I did not die and the game had not ended on the second run. What I still wanted
to do: reach the grey bands that look like waterfalls (about 400 to 450 m away) and the very tall grey and
bluish masses. I also wanted to see whether the Brackenmaw's den could be found. Nothing stopped me but the time
limit." / 5: "The valley had something to find on the long walks. 27,500 frames passed with only distant herds."
/ 3: "Frames 17474 to 45032: About 27,500 frames of walking with nothing happening, and I was bored."
First hand-back (run 1): "reach the far waterfall-like bluish bands ... Nothing in the game stopped me from the first."

### B champion (picture) -- mid-walk lines and 3b, 4
Mid-walk: after f8955 "Try new things: jump, spear, hammer, crouch, exploring the ledge."; after f10315 "Now
explore with goto to other places, e.g. the far side of the cavern."; after f27955 "Try the far reaches: the
stone pillars and the dead brackenmaw's den."; after f32530 "Stuck at a rock wall. I'll try climbing by jumping
at it, then turn round."; after f32620 "Head toward those pillars and the rope bridge." / f36174 "I saw stone
pillars on the horizon." / 3b: "I stopped because the session clock passed 10:00, not because nothing was left.
What I still wanted to do: reach the high ledges and the rope bridge between the pillars, find the brackenmaw's
den, and try guarding. I had no way to climb the wall I hit at frame 32530." / 4: "Climb the cliff walls to reach
the high ledges." / 5: "Winning the hunt did not lock out `step` at frame 16975, because I wanted to keep exploring."

### B dualmage (round) -- 3b, 4
"frame 16016: dead. What I still wanted to do next: climb the cliffs the `wall` lines described ("climb 8m"),
see what sits on the high ground, go near the lakestilt herd, and try Abyss (q) on purpose to see what it does.
What stopped me was dying." / 4: "see my own status or buffs. I was trying to work out where the steady 1-hp ticks
came from (frame 10571 onward)."

## Session A final reports, verbatim sections

### A champion (scene) -- 3b, 4
"frame 6053: I was walking toward the second herd, 384 m away. The game ended the session ("the hunt is won").
This was the game ended. I still wanted to check the brackenmaw's den and corpse, and to test the spear and hammer
in combat. The game's "over" error stopped me." / 4: "Keep exploring after the win. I had barely seen the valley."

### A dualmage (picture) -- 3b, 6
"frame 5987: dead at 1 hp, 5366/7000 on the Brackenmaw. ... I still wanted to try more of the map, such as the herd
across the lake and the far pillars, and to land more Judgements. What stopped me was the death, and that I had
turned off the windup wake." / 6: "The cavern and the Brackenmaw killing a lakestilt (f677) held my attention."

### A elementalist (round; it chose `underfall_walk` itself from `list`) -- 3b, 6
"frame 16210: dead. ... What I still wanted to do: try the other things I had not tried (air ball, a hand-aimed
fight with the look kept level, running away to a high place, exploring the cavern ledges). The game stopped me,
because dead means `start` again." / 6: "the quiet herd mourning at frame 9822 was striking."

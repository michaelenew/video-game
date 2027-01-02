# First-hour baseline: three audited blind walks (2027-01-02)

Scope: `start underfall novice`, sealed dispatch, no hints, no taste, three testers (slots 1-3, model claude-sonnet-5-5), sight mode `both`,
build of `claude/first-hour-evidence` (same line as `claude/world-engagement-plan-x5amk6`). All three audits PASS (tool use, prompt). Each ran 10:00+
of game time (the rig's minimum: **every tester's "I stopped" at about 10:00 is the rig's minimum, not a free choice**, so where they stopped
says nothing about boredom). Reports and the testers' own words:
[round folder](../../world/playtests/2027-01-02_first_hour_baseline/). Limits: three model testers; a probe of the build, never evidence about people;
completion is not enjoyment; they read words plus the `eye` picture, not the game's renderer or sound.

## What each walk reached (from the run logs, checked against the reports)

| Step of the route | Slot 1 | Slot 2 | Slot 3 |
| --- | --- | --- | --- |
| Loot at the wagon | spear, mail; no salve found | spear, mail, one salve | spear, jerkin, mail; no salve |
| Walk to the fall | ~7000 frames, needed `wake new=off` | same | same |
| The climb (lifts) | reached the top after ~45 s of stalling | top at f10937 | top at f13458 |
| Met the six summit hunters / class choice | **never** (walked 679 m away across the plateau) | Reaver, f11749 | Champion, f15183 |
| Teacher and a lesson | no | sword-style course done | sword course done; hammer course abandoned (bot swung the wrong button) |
| Quarry found | no (small fights only) | f22404 by wandering | f26270 by wandering |
| Quarry fought | no | won, took -147 once | won at hp 243/1000 (lowest) |
| Plate and notch | no | plate f23311, notch f25361 | plate f28280, **never found the hunter** |
| Deaths | none | none | none |

**Nobody died, so the loss-and-retry step is unobserved in the baseline** (the scripted pilot covers it, see measures). Nobody saw the hunter's
"over the rise" line (no such reply in any log): both who found the quarry did so by walking.

## In the testers' own words (quotes; frame numbers as they gave them)

- Slot 1, stuck at the climb (f7704-10426): "Nothing said that glowing slabs are lifts or that the gap was meant to be jumped." On the plateau
  (f19145-31509): "long empty plateau walks with no idea where to go. The golden beam ... never got closer." Close fight (f32363): "a screen of only red body.
  I could not see what it was doing." Would go on: "Yes, somewhat ... The ride up the lifts was the best part." Stopped because "the 10 minutes ... were up".
- Slot 2: "The first 'steps end here' message felt like a dead end." On choosing: "The class change stripped that gear, and I did not see it coming."
  Quarry: "The big one's charge showed an amber floor line, which I dodged sideways ... It asked me to dodge and press." After the notch (f25361): "find out what the marker,
  the hunter and 'Bring back what you find' lead to." Then ran into map-edge walls, 6 minutes: "most of the time I ran into map-edge walls."
- Slot 3: "I waited about 1200 frames on lifts, with only the time cap and no feedback about when they would stop." On the hammer course: "the bot kept swinging the sword
  while the targets wanted the middle button." Fight with the quarry: "the dodge-and-punish rhythm was satisfying once I saw it." On the plate (f28280-36649):
  "I had the plate and no idea where the hunter by the road was ... about 8000 frames." Wish: "a single 'dodge now' cue" (it found dodging ~8 frames before a stomp worked).
- All three would "go on", each for the lifts and/or the dodge fight; all three complained of the long empty walk to the fall and the unmarked lifts.

## My reading (kept apart from the quotes)

1. **Lost, most often:** the lifts (3 of 3 stalled 1-3 minutes; the climb tool says "steps end here" and never names a lift); the top of the fall for slot 1 (no sign of the hunters; it left
   the camp area); the road back for slot 3 (the marker showed only near, and the plate's "by the road" had no direction).
2. **Could not say what hit them:** slot 1 fighting inside a large body's legs; slots 2 and 3 understood the quarry's charge (amber floor line) on the first or second try. The
   baseline text tester was told each hit's bearing and size, so this understates a picture-only player.
3. **Bored or curious, in their words:** bored by the walk to the fall and by plateau walks; curious about the golden beam and what "bring back what you find" leads to.
   **Nobody attached any line to the sense of advancement** except slot 2's surprise at losing gear; the class choice was made by `take` twice in minutes 11-15 with one line of speech each.
4. **What the rig cannot carry:** a human-speed feel of the climb; the opening cutscene; the picture of the lifts (glowing slab) as the game draws it; sound. The bot `fight` cannot hit high targets or the
   wrong-button course (tester-side rig weakness, not a game fault: the hammer course stall is the bot's).
5. **Mendable this week:** add "loss and retry" by a tester-free prompt only by a separate labelled study (not done here); a tester cannot be made to die.

## Not done in this baseline (honest gaps)

- Taste-varied walks (labelled prompted, outside the baseline): not yet run; see [the evidence page](evidence.md) for state.
- A second baseline round would show spread; three walks show three different routes already, which is the finding.

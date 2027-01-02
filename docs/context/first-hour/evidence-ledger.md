# The first hour's time ledger (2027-01-02)

**The ruler for the owner's target** (docs/context/intent/first-hour-length.md, on the line, not yet on this branch: "45 to 55 minutes before the class advancement, which should include any expected retries"; and the owner's own "5 minutes for all the content we have").
Where each minute of game time went in every walk this branch ran plus the scripted pilot. Produced by `python3 rig/walk-ledger.py <run log>...` (rig/walk-ledger.py: the stretches and the events that end each), and for the pilot by the LEDGER block `tell journey <class>` prints (same stretches).
Minutes:seconds of game time (frames / 60). `-` = not reached. Limits: model testers, 10:00-minimum walks (a walk that ends at 10:00 is cut by the rig, not finished), three to six walks per condition; the pilot knows the way.

## Stretches
**The order changed on 2027-01-02** (the class is earned by the hunt, [what the tools assume](evidence-order-dependencies.md)); the tester tables below were all walked in the **old** order, where `summit` ended with the class taken and `plate` with the notch. In the new order: summit (to leaving with the column), camp, hunt (to the plate lifted), plate (to the class taken), notch (the same press, 0:00), and `choice@`, the class's time from the wake, is the number set against 45 to 55.
Old order: wreck (wake to 40 m from the wagon) · walk (to the fall's approach, z 530) · climb (the stones and lifts to the top, y 188) · summit (to the class taken) · camp (from arrival in Harrowgate to the first sight of the quarry: the lessons, wandering and finding it) · hunt (to the plate lifted) · plate (to the notch). Deaths counted from the game's death event.

## Blind walks starting at the wreck (`start underfall novice`)
| Walk | wreck | walk | climb | summit | camp | hunt | plate | to class taken | played | lesson at | deaths |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| baseline 1 | 0:40 | 1:13 | 2:27 | - | - | - | - | never | 10:01 | - | 0 |
| baseline 2 | 0:21 | 1:37 | 1:04 | 0:14 | 2:47 | 0:26 | 0:34 | 3:16 | 10:04 | 3:23 | 0 |
| baseline 3 | 0:22 | 1:39 | 1:43 | 0:29 | 2:43 | 0:56 | - | 4:13 | 10:11 | 4:20 | 0 |
| taste: demanding | 0:49 | 1:00 | 1:39 | - | - | - | - | never | 10:30 | - | 0 |
| taste: wanderer | 0:27 | 1:28 | 4:00 | - | - | - | - | never | 10:02 | - | 0 |
| taste: scene lover | 1:07 | 0:43 | 1:32 | 0:24 | - | - | - | 3:46 | 10:01 | 3:53 | 0 |
| repeat 1 | 1:05 | 0:40 | 1:37 | - | - | - | - | never | 10:07 | - | 0 |
| repeat 2 | 0:43 | 1:21 | 2:24 | - | - | - | - | never | 10:12 | - | 0 |
| repeat 3 | 0:33 | 1:32 | 2:48 | 3:14 | - | - | - | 8:07 | 10:03 | 8:19 | 0 |

## Walks starting in the camp (`start harrowgate <class>`; labelled, skip the Underfall)
| Walk | camp | hunt | plate | played | deaths |
| --- | --- | --- | --- | --- | --- |
| camp-start Champion | - (no quarry seen) | - | - | 10:02 | 0 |
| camp-start Reaver | 2:19 | 0:38 | 0:20 | 10:02 | 0 |
| camp-start Elementalist | 5:43 | 1:01 | 2:41 | 10:02 | 0 |
| screen-only Champion | - | - | - | 5:13 (not met) | 0 |
| screen-only Reaver | 2:34 | 0:30 | 0:22 | 10:01 | 0 |
| screen-only Elementalist | 1:49 | - (fought, left it alive) | - | 10:01 | 0 |

## The pilot (`tell journey champion`, it knows the way)
**New order (2027-01-02), the Recruit with the wreck's spear:** walk 1:43 · climb 0:55 · summit 0:22 (hearing the captain out is 20 s of it) · camp 0:18 · hunt 1:48 (scripted defeat and retry inside) · plate 0:27 · **class taken at 5:33** · notch 0:00. Deaths 1, retries 1 (both scripted). The five classes differ by 2 s (5:33 to 5:35): the hunt is one fight now. Solo (no morph) the hunt ran longer, 2:31, and the class came at 6:16.
**Old order, for comparison:** wake to the fall's foot 1:41 · climb 0:56 · summit 0:05 · camp (lesson and the road, to the crest) 0:32 · hunt to the plate 1:17 (it includes the scripted defeat at 216.8 s and the retry) · plate to notch 0:17. **To the class taken 2:42; to the notch 4:47. Deaths 1, retries 1 (both scripted).**

## Reading it against 45 to 55 minutes
- **The new order's only reading is the pilot's 5:33**, a tenth of the lower target; no tester has walked it. The rest of this section is the old order.
- **Class taken, four walks that took it: 3:16, 3:46, 4:13 and 8:07; the pilot 2:42.** That is 5 to 18 % of the lower target, and the owner's own "about 5 minutes" matches. Walks longer than 10 minutes to the class are cut off; five of nine never took it in ten minutes.
- **The climb is the biggest fixed stretch**: 1:04 to 4:00 in the testers, 0:56 the pilot, and it includes a 1 to 4 minute stall on the lifts in every tester walk (worst-ten #2).
- **"The long walk" the testers complained of is 0:40 to 1:39 of game time** (about 2,400 to 6,000 frames). It feels long because nothing happens in it, not because it is long on the clock: it needs a reason to be there more than it needs to be shorter.
- **Deaths and retries: none in any of the fifteen tester walks**; the pilot's single defeat is scripted. So the target's "expected retries" has no observed number today.
- To meet 45 to 55 the first hour needs roughly ten times more content between the wreck and the class; the ledger is how each new beat will be read: which stretch grew, and whether a retry cost minutes.

## Engagement, not length: moments to act (added 2027-01-02, after the owner: "45 to 55 minutes is a benchmark, not a quota ... a short time can feel like a long time")
Per stretch, **threats / blows taken**: a THREAT is a creature's wind-up within 15 m (a moment the tester had to act to avoid harm; from the tester's `ev ... windup ... d<m>` lines), a BLOW is `ev hit` (falls included) or, in screen mode, "you are struck". Screen-only walks scrub the wind-up line, so their threats are `-`. `python3 rig/walk-ledger.py --counts --md <logs>`. A walk that never takes a class stays in the `summit` stretch (the plateau) until 10:00.

| Walk | wreck | walk | climb | summit | camp | hunt | plate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| baseline 1 | 0/1 | 0 | 0 | 5/7 | 0 | 0 | 0 |
| baseline 2 | 0/1 | 1/0 | 0 | 0 | 0 | 7/1 | 0/1 |
| baseline 3 | 0/1 | 1/0 | 0 | 0 | 0 | 13/5 | 0/1 |
| taste: demanding | 0 | 0 | 0 | 15/8 | 0 | 0 | 0 |
| taste: wanderer | 0 | 0 | 0 | 11/9 | 0 | 0 | 0 |
| taste: scene lover | 0 | 0 | 0 | 1/0 | 0/1 | 0 | 0 |
| repeat 1 | 0 | 0 | 0 | 6/3 | 0 | 0 | 0 |
| repeat 2 | 0 | 0 | 0 | 11/7 | 0 | 0 | 0 |
| repeat 3 | 0 | 0 | 0 | 3/0 | 0 | 0 | 0 |
| camp-start Champion | 0 | 0 | 0 | 0 | 0/1 | 0 | 0 |
| camp-start Reaver | 0 | 0 | 0 | 0 | 0 | 7/1 | 0/1 |
| camp-start Elementalist | 0 | 0 | 0 | 0 | 0/1 | 9/0 | 0/1 |
| screen-only Champion | -/0 | -/0 | -/0 | -/0 | -/0 | -/0 | -/0 |
| screen-only Reaver | -/0 | -/0 | -/0 | -/0 | -/0 | -/0 | -/1 |
| screen-only Elementalist | -/0 | -/0 | -/0 | -/0 | -/0 | -/1 | -/0 |

Reading it: **in the Underfall proper (wreck, walk, climb) across the nine wreck-start walks there were two threats in total (one each in two walks) and one blow taken in three walks** (a hard landing or a crawler); the threats and blows cluster on the plateau after the top and at the quarry (7 to 13 threats in a won hunt). That is the owner's "little threat or challenge" measured. Limits: counts come from the text tester's `ev` lines, which carry wind-ups the screen would show only as pose; a cell of 0 for a stretch the walk never entered is not a measurement; blows include falls; the screen-only walks' blows are the only thing comparable there.

# Three screen-only walks from camp (2027-01-02)

**2027-01-02, later: every number here was taken on the hunt before the Fights lead's offer (merged 2db8a19).** The animal has **433** health now (it was 379 in these walks; 285 was an unmerged step between), takes 85% of a blow outside its recoveries and 150% inside them, and its other heavy moves mark the floor: [the fight sheet](../creatures/fight-sheet.md), [the mode](evidence-screen-mode.md). The blows quoted (23, 2, 6, 12, 1; the stones' 1 to 7) are the old guard's; none has been walked again.

Labelled **screen-only** ([the mode](evidence-screen-mode.md): `--sight screen`, bots refused in a fight, reaction log, pose sentences for the first quarry only), sealed start `harrowgate <class>`, unchanged dispatch. Audits PASS ×3. Reports: [folder](../../world/playtests/2027-01-02_first_hour_screen_only/).
Limits: model testers; the fight is told in clean sentences, easier to tell apart than silhouettes, so this tests the warning's idea, not the picture; the reviewer's two standing limits (on-foot evasion logged only for the Charge lane; the reply hold leaves 14 of 34 recovery frames on Bite and BackKick) apply; slot 1 did not meet the 10:00 minimum after four resumes (ran out of effort, not because of the game).

| Class | Time | Reached the quarry | Lost / hp | What it did about the warning | Reaction log |
| --- | --- | --- | --- | --- | --- |
| Champion | 5:12 (NOT MET) | no: the lessons, then 12 minutes of walls and ledges | none / full | n/a | 0 |
| Shadow Reaver | 10:01 | yes, f9282, by walking west after the lessons and the camp | none / bar full through the fight (one fall later) | read the violet lane turning red, dodged the charge twice (`a+dodge`, `d+dodge`); read "head hangs, frill down" as the time to hit (first blow 23, the next 2, other phases 6, 12 or 1); killed it, plate, notch | 0 early, 0 chained |
| Elementalist | 10:00 | yes, f6408 | none / about three-quarters only from a 17 m fall | read the lane (violet then red) and sidestepped the charge; stones did 1 to 7 a hit, so the fight "dragged" and it ran away at three-quarters bar; not killed | 0 early of 71; 1 chained answer |

**Nobody lost the quarry fight, so "what hit them", "what they did differently after" and "was the advice read" remain not observed.** The Reaver took no blow in the fight at all.

## What they said (quotes)
- Reaver: "It charged along a lane I could see on the ground. After each charge its head hung and I could hit it for more (23 on the first blow). I won without losing health." "Reading its moves, dodging the charge and hitting it when its head hung gave me a reason to keep going."
- Elementalist: "the creature's charge lane had a clear warning I could react to"; "the dazed creature (head hanging, frill down) ... should have an obvious finisher, since stones did tiny damage"; "I never found what 'the job' was."
- Champion (no fight): "I found nothing alive outside the practice courses ... The 'camp' I had seen was the training yard props."
- All three: the cut only lands "while moving" (reaver), blades hit only at 7 to 8 m while the course starts you 12 to 20 m away; the `go` bot stalls at ledges just over a jump.

## My reading
1. **The warning reads in words.** Two of two who met the quarry read the lane and avoided the charge with no number, frame count or move name; the drooped head and frill was read as an opening by the one whose blows could use it. For the charge, what the picture must carry is the violet-to-red lane, the lowered head with a forefoot raking, and the drooping head after: all three were used by testers as cues.
2. **The fight is still easy for a reader.** No blow was taken by the Reaver; the Elementalist took none either. Caution: the sentences are cleaner than a screen, and the reaction limit (15 frames) leaves the tester as much time as a person.
3. **A class whose hit is tiny against a 379 hp body (433 now) cannot punish the opening**: stones did 1 to 7; the fight ended by the creature leaving, not by a win. A problem for the fight lead, not the rig.
4. **Discovery from camp is still the bottleneck**: in six camp-start walks (three earlier, three here) three never left the lessons or found nothing; the two who reached the quarry did so west, after walking. A `harrowgate_hunt` placed start (below) removes that for fight reading only.
5. **A rig defect to fix:** the fight rule refused `go c1` on practice targets ("a fight: from here it is your own presses") in the Champion walk and the Elementalist's, because targets count as creatures; it should not.

## What ate the Champion's effort (5:12 of 10:00, never met a living creature)
From the run log and the report: (1) **the lessons, 0:07 to 0:51 of game time**, about 44 s of it spent turning to face a target (`look at` turns slowly, so targets ended up behind it or at its feet) and on two targets that would not register (an overhead hammer target, a spear target at 3 m); (2) **the remaining 4 minutes of game time, 145 commands in all, walking away from the only place anything could happen**: three `go` legs outward through shallow water, then `go` stalls at 4 m ledges just over a held jump (four times), hops at a steep wall, and a flooded valley crossed back to the yard. It never saw the hunter: the **only marker the log ever lists is the training teacher's**; the hunter's marker (about 35 m from where it arrived, behind its starting view) never appeared in its view. So this is a finding about the camp (nothing in the first ten minutes points at the hunter after the lessons end; "Course complete" starts another course; `take previous` returns to the arrival spot, which it took for the camp) and about the `go` bot (stalls at ledges just over a jump), not about the screen mode. The effort limit that stopped it was the tester's own, four resumes in.

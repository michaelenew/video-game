# Fighting the quarry from camp (sealed start `harrowgate <class>`), 2027-01-02

Scope: the coordinator asked for a tester who fights the quarry and is made to retry after a loss. **The sealed protocol cannot make anyone lose.** The rig's own offer is
`start harrowgate <class>` (arrive at camp after the first job, with a class), a scenario name only; the prompt was unchanged in form, so this is a sealed start, but **a different scenario from the
[baseline](evidence-baseline.md)**, labelled so. Three classes, three audited walks (all PASS, 10:00+ game time, model claude-sonnet-5-5): [reports](../../world/playtests/2027-01-02_first_hour_camp_start/).
Six-walk limits apply: model testers, words plus an `eye` drawing, a probe, not evidence about people; the 10-minute minimum ends each walk.

| Class | Found the hunter and heard "over the rise" | Fought the quarry | Lost / hp lowest | Plate and notch |
| --- | --- | --- | --- | --- |
| Champion | no (stayed on the lessons and camp the whole time) | no | none / 1000 | no |
| Shadow Reaver | yes, at f7373 (after ~2 minutes of wandering, via the marker) | yes, f9560-10640 | none / 614 (one tailsweep -136) | both, f11886 |
| Elementalist | marker only met after the fight, f33596 | yes, found the herd by walking, f21202-24186 | none / 923 (a 77 fall; **0 hp lost to the quarry**) | plate f24246; notch at the end, f33878 |

**Nobody lost the fight and nobody retried.** The answer to "what they tried differently the second time" is therefore *not observed*, and "was the one line of advice read" is *not observed* (the advice only shows after a fall).

## What the two who fought said (quotes)
- Reaver: "The amber floor strip on the charge (frame 9560) was very clear, and I could dodge that. The stomp, backkick and tailsweep had no floor mark I noticed." "reading the windups and dodging was engaging."
- Elementalist: "It telegraphed each attack: an amber lane on the floor for a charge, and a windup line in obs for a stomp or tailsweep. I dodged each one ... and then used `fight b65` between attacks"; won a 379 hp fight **with no hit taken**, ~2900 frames.
- Champion (no fight): "I walked about 35000 frames and saw no creature and no enemy, only targets"; the lessons' high targets needed a jump-swing the bot could not make; "Have a way back to camp."
- All three, at the end: wanted a direction after "the country's yours / Bring back what you find".

## My reading
1. **Challenge:** against these testers the quarry is not a challenge. Caveat: the text tester is given the windup's name and frame count (`WINDUP charge 40/66f`) and the amber lane, which a person watching a screen does not get as numbers; this probably flatters the tester. Whether a person reading only the picture is hurt more is unknown here.
2. **Clear:** the amber lane on the floor teaches the charge in one look (2 of 2). The other moves (stomp, backkick, tailsweep) carry no floor mark the tester noticed; the one hit the Reaver took came from one of them.
3. **Discovery from camp:** one of three found the quarry on a direct line from the hunter; one found it by wandering; one never left the lessons. The hunter's direction is given only at the hunter, who is marked only near.
4. **The lessons as a trap:** one tester spent the whole ten minutes in the practice courses because the bot cannot hit overhead targets and nothing sends it on; the Elementalist could not tell whether fire or wind shots landed on pinned far targets.
5. **The retry step still needs a way to get beaten**: a tester who fights at a deliberate disadvantage (no dodges) is a different protocol, not done here. The pilot's scripted defeat (217 s in `tell journey`) is the only look at it.

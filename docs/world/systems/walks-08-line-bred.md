# Walks 08 -- the Novice with the morph, on the line with bred creatures (2026-12-17)

Scenario `start underfall novice morph`, line at cfbc23a4 (bred creatures in World).

## Walk 26 (Haiku: does a newcomer understand it?) -- 10:01 of game time

**Did they understand it?** Mostly. They took pieces and parts, opened the cage with a meal,
read "it fills as you fight", fought until hunger reached 4 of 4, fed again, and saw the
morph change ("wing... it can fly", grown 69 percent). They did not know why some takes
failed, and could not plan around the Brackenmaw.

**The morph and the bred creatures.** The morph eats them: a lakestilt talon from the
lakestilt herd was its second meal, and that is the meal that grew it toward flight. Hunger
filled by fighting the herd (first kill frame 2390, 4 of 4 at frame 5148, about 1.5 minutes
of fighting). The morph struck the herd itself (8 blows by the first kill). The Brackenmaw
was never fought.

**What went wrong**
- **A Novice who dies wakes as a plain fighter.** All three deaths: woke with no armour, no
  salves, bare hands. This is the bug the Rig lead traced; worker W is fixing it (keep worn
  gear and salves). The morph survived each death.
- **`take` refused parts at 0.5-1.7 m** ("nothing_near"), and a salve at 1.7-2.9 m. Worker X
  is finding why; whatever `take` refuses, it will say the true reason.
- **The Brackenmaw chased them for about 4 minutes and killed them three times**
  (frames 8779-22992). Dodges, running, water, trees and walls did not shake it. After the
  third death they stayed on the high ledge and watched for 6 minutes. More survival
  evidence (recorded, not built): a Novice has no way out of a predator's attention.
  For the creature lead: does the Brackenmaw ever give up a chase?
- **`goto` walked them into the Brackenmaw** three times (frames 474, 7849, 9640). For the rig lead.
- **Lakestilt jabs "from nowhere you can place"**, about 15 times. For the creature and rig leads.
- **Intents woke on every new small creature** during the herd fight. For the rig lead.

**Would they go on?** "Partly": the morph is interesting, the Brackenmaw made the plain
unplayable for a Novice.

## Walk 27 (Sonnet: does it work?)

Not yet run: it waits for worker V to free the Sonnet slot.

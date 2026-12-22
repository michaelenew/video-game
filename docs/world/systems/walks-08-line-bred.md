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

## Walk 27 (Sonnet: does it work?) -- head c9e05c03 (V's three jobs merged), 10:01

**Does it work?** Yes. The loop held for ten minutes without a death: a tooth opened the cage
(frame 870); the feather and horn were refused, "not hungry" (the meal gap works); hunger
filled by fighting the lakestilt herd and a talon was the second meal (frame 4962, it
"flies", an edge on the blows); a third meal, the hornback horn, came at frame 26652 during
the Brackenmaw fight. Three meals in ten minutes, a few minutes of fighting apart.
"Would I go on? Yes ... feeding the morph and watching its stage names was a real loop."

**The morph and the bred creatures.** It eats them (the lakestilt talon), and fighting the
herd is what fills it. The herd bolts, so filling it is slow ("chasing it took thousands of
frames"). The Brackenmaw is fought and survives: it "limps away to its den" twice, and was
seen "lying still, flank heaving" -- it does give up a chase when hurt (cf. walk 26).

**What went wrong, mine**
- **`feed` said "nothing here to feed" until a few metres from the cage**, while the help
  says "near the cage". The words should say how near.
- **`take` of the maul and the mail coat first only walked toward them**; a second `take`
  took them. T's take-on-arrival should have done it in one. To check.
- **Survival:** ended at hp 173 with no armour or salves after the three salves at the
  wreck were used; "heal without salves, or find more" was a wish. Recorded, not built.

**For other leads**
- `do attack` held the look about 60 degrees down, the view top-down for most fights (rig).
- "Hit from nowhere you can place, silently", about -44, repeatedly (frames 27613-30959)
  (creature / rig).
- Wishes: say which target the morph attacks (the owner's call on the morph fighting);
  see the morph's growth (only "flies" in words); a way up to the sky hole (Underfall).

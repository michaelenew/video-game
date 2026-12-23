# Offer 07 -- the last of the systems branch before parking (2026-12-23)

Tested head a1e277ff, on line 03883a8c (merged in, built and gated together). First sent at
377594fa on line 6395e4b7; the Rig lead's last offer then conflicted in `play`'s `loot_c.rs` and
`morph.rs`. Their rule is kept: nothing is told of a part, piece or cage never on the screen. A new
test holds it for `feed` and the cage. `feed` still walks to a morph that is out and hiding.

1. **The morph stays close, and hides when something is after you** (`tend::walk`, used by both the
   game and the rig). The cause of "stands quite far away from me almost always": it counted any
   living creature as a fight, and in the Underfall one is always alive. Now it stays about 2 m off
   and watches you, sometimes goes to sniff something, tucks in behind you when a creature is near,
   and runs behind cover when one is after you; it waits a beat, then comes out. Fed out of reach
   while it hides, the game says it is hiding and how far. Drawn and told only: a fight does not
   read it.
   Pictures: `shots/morph_near_at_peace.png`, `shots/morph_hiding.png` (from a build before the
   last merges; the rock is low, so part of the morph shows).
2. **Feeding the Brackenmaw's claw does something.** The valley's morph ate only parts of the bred
   creatures, so the claw left the bag and nothing changed or was said. (Read from the code; that
   the owner was in the valley is our guess.) Now every meal goes by one rule, and it gulps, swells,
   makes a sound and says what it took. Pictures: `shots/trophy-brackenmaw.png`,
   `shots/trophy-underfall-morph.png`.
3. **A Novice takes a first class at the top of the climb**, by the broken rock. A panel lists five;
   `1`-`5` marks one, `X` takes it, walking away declines. In the rig: `start underfall
   top novice`, then `take` and `take <class>`. The five ideas weighed: `top-reward.md`.
   Picture: `shots/top_offer.png`.

**Proof, by the lead**: `./scripts/gate.sh` PASS in 471 s at a1e277ff: 3192 passed, 0 failed, 41 ignored; versus
pins among them; format, lint, browser check and frame budgets ok. No new `World` bytes.

**Does not work, or was not run**
- No blind walk of any of the three (no new workers, by the wind-down).
- The class keys were never pressed in the real game; only the panel was seen. The rig and the
  tests take the class.
- A 60 m drop starts under 2 m east of the rock's middle, and the drawn lid reaches past where it
  is solid.
- Nobody has listened to the new sounds. No picture of a refused meal.
- A grown morph does not sink low when it hides; a very large one often finds no cover and only
  backs off. It steers simply and can clip a corner.
- The valley's morph lends no virtue, and never did: that has to move into `World`.
- The rig's old wander on a first `go` has no known cause; a `top` start plays one frame first.

**Defaults in force, the owner's to change**: each first class is today's whole kit; it is taken
once, with no way back; the Novice's weapon, armour and salves are left at the rock, while its
share of health, its morph and its bag are kept; Champion is offered though it is the Novice's own
body, and the Bulwark is not; nothing new opens onward from the top; no healing for the other
classes; the morph does not fight beside the player; wreck pieces not taken are gone after a
Restart.

**Wants**: the creature lead to confirm the Brackenmaw's and Lakestilt's stand-ins as meals; the
look lead an effect when the class changes; a first fight on the surface.

**First job when woken**: blind walks (Sonnet and Haiku) of `start underfall top novice`, and of
the morph at peace and in danger.

**TIME**: three Sonnet workers, building about 13 min (the morph), 20 min (the meal) and 25 min
(the top), by their own reports. This checkout today: 32 builds, 27.2 min. No BUILD ALERT.
Three gates today: one killed by a container restart, 446 s, 471 s.

**I followed these principles for this:** D1 (three jobs, each its own commits), D2 (one head on
the current line), D4 in part (pictures from the game, not of every state), D5 and D6 (this page,
with what was not run). D3's blind walk set aside on the coordinator's wind-down.

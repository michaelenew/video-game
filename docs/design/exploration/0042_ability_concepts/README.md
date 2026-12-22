# 0042 -- Ability concepts: three per class, early, mid and late

Status: **concepts and concept art, 2026-12-22. Nothing built, nothing decided.**
It follows [0041, the ability layer](../0041_the_ability_layer.md). One Sonnet worker
per class, from the lead's [brief](BRIEF.md). In the first round each worker
invented three or four competing candidates per tier and picked one, and the lead
reviewed the picks. In the second round each worker painted the picks, and the
lead reviewed the art. The Bulwark (off the roster) and the Engineer (no kit yet)
are not included.

**The owner's correction (2026-12-22):** a late ability is late because it is
*big*. "Conditions are a separate thing, and we can make abilities conditional at
any power level when thematic, engaging, and fun." The brief and each class
note carry it.

Each class note has every candidate, the picks and why, the
currency/tie/aim/counterplay of each, and a Round 2 section with the images.
Each image is drawn by the `.html` page of the same name beside it: a canvas
painting with a brush-dab pass, rendered headless.

| Class | Early | Mid | Late |
| --- | --- | --- | --- |
| [Champion](champion.md) | **Lists**: one press stakes an 8 m ring; inside it his blows reach further, and every third ring the stake into a ring-wide shockwave | **Quicksilver**: the three weapons melt into one; distance to the target picks hammer, sword or spear, and each link throws a silver wave past its reach | **Remembrance**: on a 60 s cooldown, a ghost of an old champion repeats every blow for 8 s at giant scale; the Count only sets its size |
| | ![](champion_early.jpg) | ![](champion_mid.jpg) | ![](champion_late.jpg) |
| [Elementalist](elementalist.md) | **Rockslide** (earth): her standing stones rear up at the head of a rubble wave; more stones, bigger slide | **Tornado** (wind): cast at a spot, it walks toward the nearest body and swallows her stones as weapons. Beside it: **Ringstones** (earth), one press rings every stone with 5.5 m of slow and pulsing stagger | **Falling Heaven**: she stamps, eight new stones tear up and fly, and come down as meteors on the aimed spot (the owner's ruling: no stones needed). Second late: **Firestorm** (fire) |
| | ![](elementalist_early.jpg) | ![](elementalist_mid.jpg) ![](elementalist_mid2.jpg) | ![](elementalist_late.jpg) ![](elementalist_late2.jpg) |
| [Dual mage](dual_mage.md) | **Seeking Motes**: landed strikes spawn motes; the key looses them one at a time, curving into the target; a light and a dark landing together burst | **Penumbra**: a 12 m disc, half light, half dark, where every strike she lands bursts 3 m. Beside it, the owner's idea: **The Reaching Dark**, she sprints 18 m and dark hands erupt behind her, rooting what they catch | **The Conjunction**: two suns cross the sky and meet where she stood |
| | ![](dual_mage_early.jpg) | ![](dual_mage_mid.jpg) ![](dual_mage_hands.jpg) | ![](dual_mage_late.jpg) |
| [Shadow Reaver](shadow_reaver.md) | **Tithe**: the lotus made bigger, paid in *seals* banked from cashed marks | **The Hungry Dark**: her shadow pours out as a living stain, eats a marked foe's marks bite by bite, and comes home fat | **Already Done**: she sinks into her shadow; every marked body on the field is struck at once by a storm of cuts while she walks away |
| | ![](shadow_reaver_early.jpg) | ![](shadow_reaver_mid.jpg) | ![](shadow_reaver_late.jpg) |
| [Blood mage](blood_mage.md) | **The Spreading Sickness**: one press blooms every pool into a 5 m rotting circle that bleeds and slows | **The Great Reap**: one scythe spin cuts a 12 m ring; every plant of hers in it bursts into thorns | **The Red Harvest**: a blood moon fills from spilled blood, then her ground erupts into thorn forest |
| | ![](blood_mage_early.jpg) | ![](blood_mage_mid.jpg) | ![](blood_mage_late.jpg) |

## Round 3: the owner's notes (2026-12-22)

The owner reviewed rounds 1 and 2 and sent four classes back:

- **Champion:** "Dont like the high level for champion, try again. Think more
  aran (maplestory)." Zenith is replaced by Remembrance, and the whole kit gains
  the **Count**, a hit counter with thresholds. The Count sits beside momentum
  and may overlap it: **the owner must rule** on folding it in, keeping both, or
  dropping it (see champion.md). Zenith's text stays in the note; its image was
  overwritten.
- **Shadow Reaver:** "Too literal ... Go more assassin cross ... your shadow is
  literally alive." Tithe kept; Thread and the Headsman's Hour are replaced.
  The worker picked Let Slip (a 9 m shadow giant) for late; the lead swapped in
  Already Done, because Remembrance is already a giant echoing its owner's
  swings. Let Slip is kept as runner-up.
- **Dual mage:** the early ability becomes the owner's "magic missiles":
  Seeking Motes. Afterimage is kept as runner-up.
- **Elementalist:** "each one is one element and more like a natural disaster
  ... Meteors definitely work though, a+ on that." Cascade and Henge are
  replaced by Rockslide and Tornado; Falling Heaven stays, and Firestorm is
  offered as a second late ability.

New aim needs: the Tornado (a sustained steer) and Seeking Motes (a curving
path) each need an addition to `aim.rs`; the Hungry Dark's run may too.

## The owner's rule: big moves, low execution floor (2026-12-22)

"Henge is cool but too intricate. Abilities need to be lower execution floor,
big moves. At low levels and against monsters they're stronger because they are
big and do more damage. At high levels the abilities become a strategic
investment to remove options or capitalize on poor positioning because high
level opponents will generally dodge." Falling Heaven is the model: area denial
against a good player, the follow-up on a stunned one, and timed to a
creature's open window for the most damage. (Also recorded in
[0041 §2](../0041_the_ability_layer.md).)

The test for a pick, then: **one press, one obvious big effect; the skill is
when and where**. The lead's read of the current picks against it:

| Pick | Fits? | Why |
| --- | --- | --- |
| Falling Heaven | Yes | The model. |
| Firestorm | Yes | A zone: denial at high level, damage against a creature. |
| Rockslide | Yes | One press, a wall of rock down a line. |
| Seeking Motes | Yes | Homing: easy to land on a creature, dodgeable by a good player. |
| Already Done | Yes | One press; the 1.2 s glow is the dodge window, so at high level it punishes standing still. |
| The Conjunction | Mostly | Big and readable; the swelling with hits is extra bookkeeping. |
| The Red Harvest | Mostly | Big; filling the moon first is a gate. |
| Quicksilver | Mostly | Distance picks the weapon for you; but it is a changed core, not a big move. |
| Tornado | No, as written | Live steering is execution. Fix: cast it at a spot and let it wander toward the nearest body, or drift along the cast line. |
| The Hungry Dark | Borderline | One press on a marked foe is fine; the eat-then-recall is a second decision. |
| Tithe | Borderline | Banking seals is bookkeeping before the big effect. |
| Remembrance | No, as written | 50 landed blows to open, and it ends at a Count under 10: a skill gate. Fix: a cooldown, with the Count only making the echo bigger. |
| Lists | No | Three timed blows inside a ring: execution. |
| Wake | No | A ribbon her strikes must ignite: intricate. |
| Gather, Strings | No | Pool and cord management: intricate. |

The ones marked No are candidates for another round under this rule.

**Round 4 (the same day)** answered the No column: Lists and Remembrance were
reworked to one press each (no timing, no gate); the Tornado walks on its own;
Henge came back as Ringstones; Wake became Penumbra; Gather and Strings became
the Spreading Sickness and the Great Reap. Every pick in the table above now
passes. The Lists and Remembrance pictures still fit; Quicksilver's does not
show its new silver wave.

**The owner's calibration, the same day:** "More the level I'd go for is
something like henge, but in a decent circle around each structure. Easier to
execute, bigger, but still a bit of interplay with the clicks." So the floor is
low, not zero: an ability may lean on what the clicks put in the world (her
stones, his marks, a pool), as long as it fires easily and lands big. With that
calibration the borderline picks (the Hungry Dark, Tithe) pass, and the
fill-up steps of the Conjunction and the Red Harvest are fine.

**And the range:** "the range for abilities is between 0 interaction (meteors)
and roughly the henge proposal I made. Not all abilities need to be integrated
(e.g. meteors arent and they rock)." Henge in circles is the *ceiling* of
interplay with the clicks, not a requirement: an ability with no tie at all is
fine.

## The lead's review of the art

Round 2: the strongest pictures were The Conjunction, Falling Heaven, The Red
Harvest and Zenith. The weakest are Gather and Strings: the pool still reads as a table top
and the knight as an abstract shape after three passes. The worker had stopped
improving, so they were left as they are. Across the set, figures are
silhouettes or mannequins rather than painted people. These are concept
pictures of the *effects*, not of the cast.

Round 3: the Tornado, the Firestorm, the Hungry Dark and Already Done read well
after one revision each. The Rockslide still reads more as a dust cloud than a
wave of rock, and Remembrance's ghost has clip-art armour and a robot-like helm;
both are the weakest of the new set.

## Open points the workers raised

- **Aim kinds.** Effects that act on many of her things at once (the Blood
  mage's Harvest, a Bloom) fit none of the six cleanly. The picks avoid the gap.
  Reckoning and Homecoming would widen "at the mechanic" beyond the lotus.
- **Keys.** Abilities sit on `Q`, `1`, `2` and so on beside today's mechanics.
  The Hour is on `1` and the Sentence stays on `E`. Zenith's and Quicksilver's
  keys follow 0041's AB-1.
- **Strong candidates not picked**, each worth a round of its own: Long Night
  (Reaver: every shadow in the place becomes hers), Genius Loci (Elementalist:
  the place's own school answers), Syzygy (Dual mage: the two beings stand up
  as titans), Reckoning (Champion: the fight's scars erupt in order) and the
  Red Hand Entire (Blood mage: a clotted-blood colossus).

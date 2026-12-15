---
status: built 2026-12-15, unplayed
started: 2026-12-15
depends: 0039_class_advancement.md (section "Shadow Reaver"), 0014_shadow_reaver_marks_and_throws.md, ../kits/shadow-reaver.md
---

# 0040 -- The Reaver, better at what she is: setups and cash-ins

## The brief

From the owner (2026-12-15, quoted in 0039): the Reaver is a setup assassin and "the marks
don't carry an entire class, so it ideally would have either more ways to set up, more ways
to cash in, or both." From play: the Plunge should stagger more readily; the marks should be
easier to read, five should be unmistakable and should hold a little longer and then go all
at once; and `Q` and `E` should do something, one of them a Death-Mark-style setup. Whatever
is built should be shown with animation and art, obvious and impactful.

## The plan (written before building)

0039's proposals are a menu. Chosen, and why:

| 0039 proposal | Chosen? | Why |
| --- | --- | --- |
| A mark that deals again part of the damage dealt during its duration | **Yes: the Sentence, on `E`** | The owner asked for it by name. It is a setup of *time*, not of marks: it makes the next few seconds of the fight worth more, and it is the one setup that does not need the shadow, so the class has a setup when the shadow is at her heel. |
| The echo lays marks | **Yes** | One number connects the new setup to the old one: the Sentence going off is two shadow-blade marks, so a Sentence into a tally is the combination to find, and it makes the echo a thing to be read rather than only a number. |
| Five is special: a hold, then all at once | **Yes** | The owner's. A full tally holds `mark_full_hold` (4 s, against 2 s a mark), every further mark restarts it, and when it runs out all five go together. Presented as a bright, bigger, turning ring and a crown, a flicker in the last 40 frames, and the five flying apart when it breaks. |
| Each finisher cashes differently | **Partly: Gallows carries; the Plunge staggers** | A 1v1 game has nobody for the Plunge to spread to, so "spreads" is set aside. Gallows pays 70% of the bonus and leaves half the marks, so choosing it is choosing to keep the setup alive. The Plunge's identity is the stagger. |
| The Plunge staggers more readily | **Yes** | The owner's. Any Plunge that gets through staggers (30 frames); one that catches him in the middle of a swing of his own is 44. A stagger is no longer shortened by a hitstun landing in it (the Plunge's ring, the shadow's copy), which was what removed the prize before it could be seen. |
| A parked shadow is a trap; a cut that hangs; a fuse; shadows as places to step | **Set aside** | Each wants its own effect, art and tests, and each would be a second new system on top of the Sentence. They are the next things to build, in that order: the parked shadow strikes whoever walks into its reach, because it uses the shadow the class already has. |
| Cash for movement or safety; execution; the arrival cashes | **Set aside** | Each changes how safe a finisher is, which should be judged after the Sentence and Gallows have been played, not stacked on them. |

`Q` stays the Guillotine lotus: it already is the setup-by-place the 0039 list describes
(blades that hang open and chase the shadow), and it marks. `E` was the Executioner, a big
overhead that did not cash the marks and so had no place in a setup-and-cash kit. **It is the
same slot, the same frames and the same animation** -- 16 + 4 + 26, the whole body dropped
behind a descending cut -- retuned from 185 damage to 120, and now a Sentence: landing it
(not blocked, not parried) puts the death mark on the body. The Reaping's five copies
(`copy_action`) already bring that cut down on a full tally, so the picture of the Reaping
is also five Sentences. Keeping the slot kept the baked clip (the clip's length is the
move's length; `anim`'s test rejects a mismatch).

## The numbers

| Knob (Oven, "Shadow Reaver") | Value | |
| --- | --- | --- |
| `Marks, a full tally holds for` | 240 frames | 4 s; a mark fades every 120 |
| `Plunge, stagger on any hit` | 30 | the cash-in's own stagger |
| `Plunge, stagger added on one caught mid-attack` | 14 | caught in a wind-up or a blow |
| `Gallows, share of the cash-in it pays` | 70% | |
| `Gallows, share of the marks it leaves` | 50% | rounded down |
| `Sentence, runs for` | 240 | 4 s |
| `Sentence, echoes this share of what she dealt` | 40% | |
| `Sentence, marks the echo lays` | 2 | |
| `Sentence, the echo is seen for` | 30 | |
| `E`, damage | 185 -> 120 | |

**What counts as "what she dealt".** The sim banks what the sentenced body loses while the
mark runs (`Player::sentence_pool`: his health last frame minus this, an increase banks
nothing), whoever's it was. In a duel that is her blows, her shadow's, her blades and
whatever the arena did to him; with more than two fighters it is also what the others did.
The alternative -- attributing every one of twenty-two damage paths to an owner -- is the
better rule and the larger change; the pool is one place and the rollback sees it
(`sentence`, `sentence_by`, `sentence_pool`, `sentence_hp`, `sentence_pop`, `mark_broke` are
in the snapshot and its hash). The echo is damage, not a hit: no stun, no knockback, through a
guard. It ends if he dies or she does.

## Not done

- **The Sentence on the creature.** It lands on it as a blow; no mark is laid. Nothing about
  the creature's health fits the pool without a second look at what its parts do.
- **Gallows' launch** (0039: "launches and carries") is the drive up that already existed.
- A new Sentence animation. The Executioner's cut serves; it should be rewritten shorter if
  the move is ever sped up, which wants its own `anim` bake.

## Questions for play

| ID | Question |
| --- | --- |
| **REAVER-20** | Is four seconds long enough for a Sentence to matter and short enough to be a read? Is a 46-frame move, minus twelve on block, too much to commit for a setup? |
| **REAVER-21** | Does the 4 s hold on five make the tally too easy to keep? Left alone it still goes, but a Reaver who lands a fifth mark late in a fade now has twice the time to find the finisher. |
| **REAVER-22** | Is Gallows, at 70% and half the tally, ever the choice over the Reave? |
| **REAVER-23** | A stagger that a hitstun no longer shortens changes every stagger in the game (parry, Clash, cash-in): the longer one is kept. Intended, but it is global. |

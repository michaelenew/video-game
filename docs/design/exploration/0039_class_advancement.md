# 0039 · Class advancement: novices, classes and subclasses

Status: **ideas, recorded 2026-12-15.** Nothing here is decided or built. The
owner's own words come first in each section, marked as theirs; everything after
them is theory crafting to react to.

## 1 · The idea, in the owner's words

> Ideas for a few subclasses are floating around.
>
> For the elementalist, an ice lightning version would be a cool aesthetic. Some
> ideas for interesting combos are freezing your own lightning into a staff, the
> lightning jumping between ice structures, and skating on the ice. Probably a
> more blaster focused version.
>
> I think the bulwark defensive and heavy playstyle needs to be rolled up as a
> champion subclass.
>
> For the reaver, a trickster subclass where they make actual identical copies
> (multiple of them) of themselves and can swap with them instead of dashing to
> the shadow.
>
> For the blood mage, going back to the bloodwright's subclasses of a melee
> focused one (probably this current version) and a puppeteer type one is one
> direction.
>
> For the dual mage, I like the idea of different styles of dancing or martial
> arts inspiring the subclasses. Since the idea is dodging your own attacks, how
> you do so shapes the attacks you can launch.
>
> Fleshing this out further and making a "novice" version of each would be a
> great way to draw the user through the story, like class advancement in lots of
> rpgs.

## 2 · Where this lands among what is already open

Two sections of [intent.md](../intent.md) are open, and this idea speaks to both.

- **§4 Progression.** Three shapes were in play: sidegrades, gear with an early
  ceiling, and **unlocking new parts of the character -- the owner's
  favourite**. Its stated limit was the tight input budget and the Elementalist,
  whose kit is so built on interplay that no part of it can be swapped out.
  Advancement answers that limit from the other end: nothing is *swapped*. A
  novice is the class with parts *not yet there*, and a subclass is a branch
  that is a whole kit in its own right.
- **§5 Story and "forward".** There is no sense of forward yet. A job change is
  one of the oldest answers in the genre: the player is drawn on by *becoming*
  something, and every step is a scene somebody can write (a trainer, a trial, a
  place you are let into). It gives a storyteller hooks without asking the
  builder to write the story.

The genre it borrows from, for anyone looking it up: **"job advancement"** in
*MapleStory* (Beginner, then a first, second, third and fourth job) and
**Ragnarok Online** (a literal *Novice* class, then a first class, then a second
class with two branches, e.g. Swordsman to Knight or Crusader). Ragnarok's shape
-- one class, two branches -- is the shape the owner's ideas already have.

### The three tiers, as proposed

| Tier | What it is | Rough role |
| --- | --- | --- |
| **Novice** | The class's one law with the fewest buttons | The first hours; teaches the idea |
| **Class** | Today's kit's common ground: the law plus its clicks | What the tutorial halls teach |
| **Subclass** | Two branches per class, each a full kit | Where mastery lives; what versus uses |

Whether "class" is a tier of its own or the novice goes straight to a subclass
is open (Q2). Five classes and two branches each is ten subclasses: the five
kits that exist today are most of five of them, so the new work is roughly
**five new kits and five novices**, and novices are subsets, so they are cheap.

### One rule that would hold every branch together

Each class already has a **law** -- one sentence that every move obeys:

| Class | Its law |
| --- | --- |
| Elementalist | What she builds is a verb: every element does something different to her stones |
| Champion | Momentum: what he carries between blows is the class |
| Shadow Reaver | She has a second body, and the fight is where it is |
| Blood mage | Nothing she changes stays whole: what she cuts bleeds, and what bleeds grows ([0038](0038_blood_mage_the_world_bleeds.md)) |
| Dual mage | Her magic is aimed at her: she dodges her own spells onto the enemy ([0037](0037_dual_mage_the_razor_edge.md)) |

**Proposal: a subclass keeps its class's law and changes what it is about** --
the object, or how it is paid for. Both branches of a class then still read as
that class from across the arena, the novice teaches the one thing both
branches share, and the law is what the advancement trial tests.

## 3 · The classes

### Elementalist: earth and fire, and ice and lightning

The kit already left this door open: "Earth is always equipped ... ice, air, and
lightning are the specialisation axis for later"
([kits/elementalist.md](../kits/elementalist.md) §Element loadout).

**Today's branch -- earth and fire (a builder).** Stones are the board, fire
lights them, wind moves things around them. A **placer**: her power is where
she put things five seconds ago.

**The new branch -- ice and lightning (a blaster).** Ice takes earth's place as
what she builds; lightning takes fire's place as what acts on it. The
difference in kind is that **ice is quick to make and quick to lose**: thin,
fast, many, and gone in seconds. She is spending structure, not banking it, which
is what pushes her toward the blaster the owner described.

The owner's three combos, and what each could be:

- **Lightning jumps between ice structures.** Ice is a conductor. A bolt that
  meets one of her ice structures leaps on to the next one in range, and on to
  anybody near each. Her ice becomes a wiring diagram drawn on the arena, and
  aiming is choosing the first node. The jump would ask the question
  `aim::chain_next` already answers for the Dual mage's storm ("nearest within a
  reach, nothing solid between, not yet struck"), widened to her structures --
  one change in `aim.rs`, true of both.
- **Freezing her own lightning into a staff.** A held bolt, caught and frozen
  mid-flight, becomes something she carries: a structure in her hand rather than
  on the floor. While held it changes her clicks into a quicker blaster's (the
  staff as the auto), and it can be **thrown** or **shattered** -- planted as a
  conductor wherever it lands, or broken for a burst. It costs a structure slot
  like any stone, so carrying it is a choice against building.
- **Skating on the ice.** Ice laid on the floor is a surface: on it she keeps
  her speed and turns wide rather than stopping. Her movement becomes laying a
  road and riding it -- which keeps the class rule (a movement tool's reach is
  paid for in execution, never in waiting): you have to have drawn the road,
  and drawn it well. Enemies on it slide too, which is a second use.

**The novice Elementalist:** earth only. One structure slot, raise and push.
It teaches the one idea both branches share: *what you build is where you fight*.

### Champion: the weapon master, and the Bulwark rolled in

Today the Bulwark is set aside ([README](../README.md) §1: "too far behind the
other five, with no clear way yet to make it fit"). Rolling it up into the
Champion is a way to fit it.

The symmetry that makes it work: **the Champion stores momentum by hitting;
the Bulwark stored weight by being hit** (blocking, [bulwark-v2.md](../bulwark-v2.md)).
One law -- *what you carry between blows is the class* -- with two ways of
filling it.

- **Weapon master (today's Champion).** Sword, hammer, spear; momentum built by
  landing; Rush to close.
- **Shield (the Bulwark's playstyle).** The shield is one of his weapons, or all
  of them: blocking fills the meter, and his finishers are how the shield's
  weight comes out (the Slam, the thrown shield). Rush becomes a shield charge.

The open part is movement (Q5). CLAUDE.md is plain that the Bulwark is not a
mover and no course is sized to it. As a Champion subclass it would share the
Champion's body and jump, which puts it back among the movers. The proposal:
**the heavy branch pays for its weight in the fight, not on the course** -- it
moves like a Champion, and what is heavy is how it trades blows. That is the
only version in which the roll-up actually solves the Bulwark's problem rather
than moving it.

**The novice Champion:** one weapon, three hits, no momentum.

### Shadow Reaver: the shadow, and the trickster

**Today's branch -- the shadow.** One dark body she sends, and dashes to.

**The new branch -- the trickster.** Several copies of herself, **identical**,
and she **swaps** places with one rather than dashing.

What changes, and why it is a real branch rather than a reskin:

- **A swap is instant and a dash travels.** The shadow's dash passes through
  space and hits on the way; a swap does not, so the trickster's damage has to
  live in the copies or at the arrival, not the path.
- **Identical is the point.** In versus the opponent has to read which one is
  her. That is a new kind of skill check in this game -- a shell game -- and it
  needs a rule for how she can be told apart, because a read with no tell is a
  coin toss. Candidates: copies do not cast, so the one that casts is her;
  copies flinch differently when struck; striking a copy pops it.
- **What a copy does while she is elsewhere** is the design decision (Q7):
  stands still where thrown, repeats her last action, or mirrors her inputs a
  beat late. The third is the richest -- her own combo returning from two other
  angles -- and the hardest to read.
- The marks could carry over: swapping to a copy cashes the marks round it, so
  the swap is the finisher, the way the arrival is today.

**The novice Reaver:** one shadow that stands where it was thrown, and a swap
to it. It teaches *the fight is where your second body is* without the aiming.

### Blood mage: the reaper, and the puppeteer

The owner's Bloodwright (their own 5e class, [0038](0038_blood_mage_the_world_bleeds.md))
had a melee branch and a puppeteer branch.

**Today's branch -- melee (the reaper).** 0038 settled that she is "a brawler,
not a summoner -- a farmer sits behind tending plants". That was a verdict on
*this* branch, not a ban on the other: the puppeteer is where the version of her
that works through others gets its own kit.

**The new branch -- the puppeteer.** Her law is unchanged -- whatever she changes
bleeds -- but she works the blood *inside* things rather than what spilled out.
Seeds already in the archive of this class: 0009's **Marionette** (a victim's own
blood lifting them off the floor), 0016's **thralls**, and the hearts that send
them out.

The risk is the one 0038 named: a summoner sits behind and waits. The proposal
that keeps her in the fight is **strings, not orders**: she holds a tether to
what she is working, and *her own movement drives it* -- step left and the puppet
is hauled left, swing and it swings. She is a fighter whose fists are somebody
else. Cutting a string, or getting between her and the puppet, is the counter.

**The novice Blood mage:** the law alone. Cut, stain, teleport to a stain.

### Dual mage: styles of the dodge

The owner's rule: **how she dodges shapes the attacks she can launch.** Her
spells are aimed at her and come from behind, through where she stood
([0037](0037_dual_mage_the_razor_edge.md)); so the *path* of her dodge is the
*path* of the attack. A style is a geometry of dodging:

| Dodge | Inspired by | What it makes her attacks |
| --- | --- | --- |
| **A line** (today) | Capoeira's *ginga*, a hop the way she holds | Lances and beams down the line she left |
| **A circle** | Baguazhang, walking a circle round the opponent, every strike from a turn | Arcs and rings: strikes that curve in from the side and close round a target |
| **A spin, on the spot** | The Sufi whirling dervish; Kathak's spins and stamps | Bursts outward from her in every direction, stamps that strike the floor |
| **Rising and falling** | Ballet's leaps; Kalaripayattu's jumps and drops | Strikes from above and below: she leaves the ground and the spell passes under |
| **The smallest move** | Taijiquan, soft yielding into hard striking | Redirection: she barely moves, and her own spell is *turned* rather than dodged |

The sources and the imagery for most of these are already gathered in
[0017](0017_dual_mage_imagery.md) §4. Two branches would be chosen from these,
probably the two most different: **the line** (what she is today) and **the
circle**, or the circle and **the spin**, since a dodge on the spot is the
opposite of a dodge across the arena.

**The novice Dual mage:** one bar, one hand, one hop. It teaches *you are
standing where your own spell is about to be*.

## 4 · Advancement: how a player moves up

Proposals, all open:

- **Advancement is earned by skill, not by grinding.** intent §4 is firm that
  high-level play is gated by skill. So a step up is a **trial**, never a
  number: a fight or a course that tests exactly what the next tier adds (the
  trickster's trial is a fight you can only win by swapping; the skater's is a
  course you can only cross on ice).
- **The valley already has the tiers.** Creatures come on five tiers behind
  waystones ([valley.md](../valley.md)). Novice through tiers 1-2, the class at
  tier 3, the branch at 4-5 lines up with how hard the fights already get.
- **The trial is where the story goes.** Who sets it, where, and why, is the
  storyteller's door (intent §5): a trainer in Hearth per class is the least that
  works.
- **Versus uses whole subclasses.** A novice is never in versus; a versus pick is
  a branch. This keeps intent's line that what is earned in the world does not
  change who wins a matchup -- a branch is a sidegrade, not an upgrade.
- **Tutorial halls follow the tiers.** Each class has a hall today
  ([tutorials.md](../tutorials.md)); the novice's rooms are its first rooms, and
  each branch gets advanced rooms of its own.

## 5 · Open questions

- **Q1.** A novice of each class (as the owner said), or one shared novice that
  chooses a class at the first advancement (as Ragnarok does)?
- **Q2.** Three tiers (novice, class, subclass) or two (novice, then straight to
  a branch)?
- **Q3.** Can a player change branch later, or class? Freely in town, by a trial,
  or never?
- **Q4.** How many branches per class: two, or two now and room for a third?
- **Q5.** The Champion's shield branch: does it move like a Champion (and so join
  the movers, and every course), or keep the Bulwark's exemption?
- **Q6.** Ice and lightning: does she keep wind (air), or is it two elements per
  branch (earth/fire, ice/lightning) with air shared, or dropped?
- **Q7.** The trickster's copies: what do they do when she is not in them --
  stand, repeat, or mirror late? And what is the tell that tells her apart?
- **Q8.** The puppeteer: what can she puppet -- enemies, creatures, her own
  thralls, the dead -- and is a string a thing an opponent can cut?
- **Q9.** The Dual mage: which two styles?
- **Q10.** Names. None above are proposed as final.

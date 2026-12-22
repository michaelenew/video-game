---
status: round 1 (ideas), awaiting the lead's review. Nothing built.
started: 2026-12-22
depends: BRIEF.md, ../0041_the_ability_layer.md, ../0039_class_advancement.md, ../../champion.md, ../../kits/champion.md
---

# 0042 -- Champion: three abilities

## The class in four lines

Read from the class documents, so the abilities below stay inside its law:

- **Three buttons, three weapons**, a three-hit string where every hit is a free
  choice of weapon. **The Beat**: a press in a narrow sweet spot of the window
  (6 frames, a third of the way along) is a *true link*, 20% more damage.
- **Momentum**: a meter fed by every landed blow, more for a changed weapon and a
  true link; every finisher spends all of it. A blow taken costs 30%.
- **The air is the class.** Hit them up, be where they land. **Rush** (today `E`)
  is the reposition, and a third hit that lands refunds it.
- **The Clash**: a finisher meeting any blow wins it. **Break**: he is the class
  that puts a creature on the floor.

The unassigned `Q` is a free slot. The shield is a Champion subclass, never slow
and defensive (0039), so nothing below is a stance he waits in. The first class
stage is **one weapon, three hits, no momentum**, so the *early* ability may use
only that. Readiness shows on the **gold coil** that rides his right arm
(`art/champion/outfit.py`): it already climbs the sleeve between moves, so an
ability that is ready simply runs hotter and brighter there, and the cape in his
team's colour lifts as it does.

A note on the late tier: it is late because it is **big** (the scale of the
largest moments of a fight, the weight and reach of a late boss's melee), not
because it carries a condition. A condition appears below only where it earns its
place, and each candidate says whether it has one and why.

---

## Early: the first ability, learnt in one fight

### Candidates

**E1 -- Lists.** *A duellist drives a stake and the ground around it becomes a
duelling ring that keeps time.*
- **Does:** he drives a stake at the crosshair's spot (up to 14 m). It claims a
  5 m ring for 8 s. The stake pulses a gold ring outward **exactly on the Beat's
  sweet spot** of whoever is fighting inside; in the ring the sweet spot is twice
  as wide (6 to 12 frames). **A blow landed on that widened sweet spot rings the
  stake**, and three rings (a full ring of them) split the ground in a shockwave
  from the stake: a 5 m burst that throws up everyone in the ring, the planter's
  payoff and a reason to fight inside it rather than beside it. Rings are counted
  for the planter only, and are lost if the stake breaks. The stake has a little
  health and can be broken.
- **Tie:** *anchored* (it acts on the clicks' own rhythm, on a thing the loop
  stands in). **Currency:** time survived, a 20 s cooldown, starts the fight
  spent. **Aim:** grounded.
- **Picture:** a ring of gold chalk-dust springs from a single driven stake, and
  every pulse is a drumbeat that two small figures in the ring are swinging on.
- **Facing it:** the ring helps whoever is in it, so a rival can step in and use
  the wider beat too: the planter chose the place and the time, not who profits.
  Break the stake (three blows), or stay out for the 8 s. A creature version: a
  beast that claims a wallow, a nest or a pool; its own moves strengthen inside it,
  which teaches players to pull it out.

**E2 -- Answer.** *A flick of the weapon that turns a blow back.*
- **Does:** a braced half-second (like the Rush's brace). A blow taken in it is
  turned: it does nothing, the attacker flinches, and for 1.5 s his next press is
  a true link whatever its timing. 14 s cooldown, wasted if nothing hits it.
- **Tie:** *opened*. **Currency:** time survived. **Aim:** none (a stance), a
  swing for the turn.
- **Picture:** a clang of white light on the weapon, the attacker thrown back and
  the Champion already stepping into the gap.
- **Facing it:** bait it; it is half a second long, and a patient opponent waits
  it out. Weakness: it overlaps with the Clash he already owns, so it is the least
  distinct candidate.

**E3 -- Springboard.** *Throw the weapon down, climb off it, and arrive swinging.*
- **Does:** a standing leap of about 8 m up and 6 m forward; at the top his first
  air hit is a free true link and counts as the string's second hit, so an
  air-third follows. 12 s cooldown.
- **Tie:** *opened* (the air game). **Currency:** time survived. **Aim:** none
  of the six fits a leap; closest is a short `racing` read of direction.
- **Picture:** a rising arc, the weapon's head dragging gold sparks along the floor.
- **Facing it:** the leap is a long, readable arc: punish the landing, or be
  elsewhere. A creature version: a great cat's pounce that starts a combo.

### Pick: **E1, Lists**

The Beat is the heart of this class's core loop and was changed from play on
2026-10-20 to make a rhythm; a player finds it by feel and not from a menu, and
the stake is a *metronome they can see and hear*, and ringing it three times is real power, not only a lesson. Using it well teaches the beat
and the sweet spot, which is the one thing about the three clicks that is hard to
learn from a description. It works with one weapon and no momentum (the first
class stage), reuses the duelling lore (the old cities' champions fought in
*lists*), and starts the fight empty. Its weak spot is that it helps both sides;
that is deliberate (fair ground) and tuned by the ring size, not removed.

---

## Mid: the subclass plateau, a new way to play for a while

### Candidates

**M1 -- Quicksilver.** *The reforge idea from the old notes: the gold coil goes
liquid and the three weapons become one that takes the shape of the distance.*
- **Does:** for 10 s the weapon is quicksilver. Which weapon each swing is comes
  from the distance to the target under the crosshair (hammer inside 2.5 m, sword
  to 5 m, spear beyond). The three buttons keep their string order (hit 1, 2, 3)
  but you no longer *pick* the weapon: **you pick the range**. A link thrown from
  a different band from the last link counts as a changed weapon and a true link
  (full momentum bonus) automatically, and a blow thrown on a seam between bands
  (within 0.5 m of a threshold) is slow by 6 frames.
- **Tie:** *shaped* (it replaces the choice the clicks ask, giving them a spacing
  objective). **Currency:** hits: charged by six true links, starts empty, 10 s
  once spent. **Aim:** swing, for every blow.
- **Picture:** a mercury blade pours from spear to sword to hammer mid-arc as he
  steps in and out, a ribbon of silver across a gold-lit floor.
- **Facing it:** the form is legible, since the flow flickers at a threshold: an
  opponent chooses the distance and so chooses the weapon. Stand on a seam and he
  is slow; stay close and he is a hammer. Versus note: it makes distance, the
  most readable thing in the game, the whole fight. Creature version: a
  shape-shifting beast whose limbs switch at distance.

**M2 -- Stand of Arms.** *The three weapons are set in the ground and the Rush
draws them.*
- **Does:** earn a charge from each third hit that lands (max 3, starts empty).
  A press plants the weapon of his last blow at the crosshair spot (up to 18 m)
  for 20 s. A Rush that passes through a planted weapon draws it, and the run ends
  in that weapon's first-or-second-link finisher for free: Crescent, Shockwave or
  Repel, from where the run stops; a spear also vaults him 8 m up.
- **Tie:** *anchored* and *fed*. **Currency:** things in the world. **Aim:** grounded.
- **Picture:** three weapons standing in the field like gravestones, and a gold
  streak connecting them.
- **Facing it:** the planted arms are targets and read from across the field;
  cut the route, break them, or stand where the finisher lands. Not chosen: it
  sits close to the Elementalist's stones (a thing placed then used), which the
  class should avoid, and it makes the Champion stationary-minded.

**M3 -- Encore.** *The fourth hit: the string refuses to end for as long as the
rhythm is true.*
- **Does:** a link thrown on the Beat three times in a row opens a fourth link,
  one unique to each weapon (a spear's vault-thrust, a hammer's second quake, a
  sword's mirrored cut), and a fourth on the Beat opens a fifth, up to six. 8 s
  of the buff once started; a missed beat ends it.
- **Tie:** *opened* (the rhythm itself). **Currency:** hits. **Aim:** swing.
- **Picture:** a chain of blows ringing like a bell, each a little brighter.
- **Facing it:** it answers the old open question (does the chain want a
  fourth hit). Counterplay is breaking the rhythm: a blow stops it. Not chosen:
  it is more a mechanic than an ability, and it makes the champion's already
  nineteen moves harder to hold in the head.

**M4 -- Tether.** *The spear toss that was never built: a chain that holds a
body at the end of the spear.*
- **Does:** throw a spear on a chain at a fighter or creature within 20 m; for
  6 s they are bound to him within 12 m (they may move but cannot leave the
  circle). His hits pull the chain in a metre; a Rush along it is a free 'run-through'.
- **Tie:** *anchored*. **Currency:** time survived. **Aim:** skillshot.
- **Picture:** a bright chain pulled taut across a ruined floor.
- **Facing it:** hit the chain to break it; being tethered is unfun in a fighting
  game if you cannot escape, and it duplicates `Heaven-piercer`.

### Pick: **M1, Quicksilver**

It is the one that changes *what the clicks are for*. The core loop asks a
Champion "which weapon do I start, connect and finish in", and Quicksilver
replaces that with "what distance do I stand at", turning the class's range
bands from an idea into the entire game for ten seconds. It is a rhythm change
(step in, step out) that fits a class that is good at moving, rewards the beat
(its charge is true links) and has an authored seam weakness to play against. It
is also the owner's own reforge idea from the original notes, which is a reason
to try it first.

---

## Late: spectacle, big for its own sake

Late means *enormous*: the weight and reach of a late boss's moves, a fight's
whole stage in play. Some candidates carry a condition and some do not; the
condition is argued where present.

### Candidates

**L1 -- Zenith.** *For one breath the whole armoury falls from the sky.*
- **Does:** he drives upward 18 m in half a second (his Clash is live for the
  first 10 frames, so he cannot be punished on the rise) and hangs for up to 3 s.
  Three colossal ghost arms form around him: a sword 14 m long, a hammer with a
  6 m head, a spear 22 m. His three buttons **release one each**, once, in any
  order, at where the crosshair is on the ground (about 25 m reach): the sword
  cuts a line 25 m long; the hammer breaks a 12 m crater and knocks down everyone
  in it; the spear is a 30 m lance that pins. Where two or three land on the same
  body, damage is multiplied (by 1.5 and 2). Each arm lands 20 frames after its
  click, behind a floor shadow, so the three are laid out like a hand of cards.
  After the third (or at 3 s) he falls straight down on the last point as a Plunge.
- **Its condition, and why it has one:** it costs **the whole momentum bar**, and
  the bar must be full. That is not a gate for its own sake: it is the class's own
  currency, so the biggest thing the Champion does is what a fully built momentum
  does. It also answers the owner's first-mover rule, since a fighter who has not
  landed a long clean run cannot cast it, and one blow taken (30% off) loses it.
  With a cooldown instead of the bar it would be front-loadable, so the bar is
  doing real work here. (A cooldown variant, on the same moves with smaller arms,
  is an easy second tuning if the bar proves too slow to fill.)
- **Tie:** *shaped* (the three clicks become three colossal arms, and the aim is
  *where they overlap*) and *fed*. **Currency:** bar. **Aim:** grounded, for each
  arm; none for the rise.
- **Picture:** a small gold-white figure at the top of a column of light, three
  huge translucent weapons hanging round him like a halo of tools, three bright
  shadows already sliding across a dark floor. Seen from behind and below.
- **Facing it:** the three shadows are telegraphs of about 0.9 s and the radii are
  known, so a mover at the class's 25 m reach can leave them; and while he hangs
  he is in the air, where an air-capable fighter can hit him, and **three blows
  taken in the hang cancel the arm still unreleased**. Creature version: a great
  beast on the rise of its final phase, bringing three limbs down on three shadows.

**L2 -- Reckoning.** *The arena itself, scarred by the fight, answers at once.*
- **Does:** every finisher leaves a scar (a crater, a cut, a spear hole), up to
  eight, lasting 40 s each. One press and every scar erupts in the order it was
  made, ending on the nearest one to the target as a ring of broken ground that
  throws up all it touches. Each scar's blast is a copy of the finisher that made
  it, at 60% size.
- **Its condition:** it needs scars, which is a state of the world the fight
  built. The condition earns its place because it makes the Champion's *earlier*
  finishers part of the late ability, and the opponent can read what is stored.
- **Tie:** *anchored*. **Currency:** things in the world. **Aim:** `At the
  mechanic` fits (the scars are the mechanic), though as defined it names only
  the lotus; a small change to `aim.rs`.
- **Picture:** the whole field lights up from beneath in gold seams that join up
  and burst skyward from every scar in turn, a dark ruined stage beneath a small
  figure.
- **Facing it:** the scars are visible, so an opponent can occupy or avoid them;
  it is weak against a Champion who has been landing nothing. Creature version:
  an old creature whose old strikes are all in the ground. Strongest candidate not
  picked (see the end).

**L3 -- Sundering.** *No condition: a huge move, paid for with a long cooldown
and a long commitment.* The weight of a late boss's best-known move.
- **Does:** a cooldown ability (45 s, starts spent). A 1.2 s wind-up, with the
  weapon (whichever he last used) lifting over him with a growing glow, then a
  single colossal blow of the weapon's shape: a sword's 20 m cut that travels
  across the arena and leaves a scar the floor keeps; a hammer's 15 m crater with
  a rising ring; a spear's 35 m thrust that runs the full length of the arena.
  A press during the wind-up lets him change which of the three it becomes, so
  the last weapon is not a trap. After it, 40 frames of recovery.
- **Tie:** *opened* (the huge blow wants an opponent already staggered by the
  clicks, or it is easily avoided). **Currency:** time survived, 45 s. **Aim:**
  grounded for the crater, skillshot for the cut and thrust.
- **Picture:** the weapon, huge and lit from behind, held over the Champion's head
  like a bell about to ring; the arena's dust lifting in a ring.
- **Facing it:** the wind-up is the longest in the game, so it can be read from
  anywhere, and its recovery is the opponent's turn. It is also a plain,
  unsurprising ability: fewer choices than Zenith.

**L4 -- Last Word.** *A knocked-down enemy hears the whole sentence.*
- **Does:** usable only on a target on the floor (a full-meter finisher knocks a
  fighter down; a Break puts a creature off its feet). A 40 m rush across the
  arena, then a nine-blow set (three per weapon) that does not let the target up,
  and a final leap and crater, about 4 s long.
- **Its condition:** the target must be down. The condition earns its place by
  tying the late ability to the class's own role of putting things on the floor.
- **Tie:** *opened*. **Currency:** bar. **Aim:** `racing`, then swing.
- **Picture:** a gold line through the field, then nine silver arcs overlapping
  on a single body.
- **Facing it:** a long fixed combo is a "kill confirm", which the owner dislikes
  as spectacle with no choices in it.

### Pick: **L1, Zenith**

It is the largest and most legible of the four, and it stays the Champion's own:
**momentum from hitting is the class's whole currency, so the biggest thing it
does is what a fully built momentum does.** It asks the most of the clicks (a
full bar comes from a long clean fight), then turns the three clicks into three
colossal arms, so the player is not watching a movie: they choose where each of
the three goes and how they overlap. Its weight is the sort of melee moment a late
boss makes of a tall weapon set against a small arena: reach, shadow, delay, the
ground undone. And it ties the class's three weapons together in one picture,
which none of the others do. The bar is the condition because it earns its place
as stated above; if the lead prefers a late ability without one, **L3 Sundering**
is the clean unconditional alternative.

---

## The three together

| | Early: Lists | Mid: Quicksilver | Late: Zenith |
| --- | --- | --- | --- |
| Tie | anchored | shaped | shaped, fed |
| Currency | time survived | hits | the bar, all of it |
| Aim | grounded | swing | grounded (x3) |
| What it asks of the clicks | find the beat | choose the distance | choose where three overlap |
| Shows on the body | the coil runs hot | the coil is liquid | the coil is white; cape lifts |

The three use three different currencies on purpose: a cooldown at the start
(survive to the first beat), a charge at the mid-game (earned by playing the beat),
and the whole of the class's own bar at the end (built by playing well).

## What I did not pick, and the one I would keep

**Reckoning** is the strongest candidate left over: it makes the *fight itself*
a source of scale (a field of earlier blows answering at once), draws that scale
from what the Champion has done rather than what he is, and fills a late-game
screen from the ground upward. It lost because the Champion's biggest moments
should be about his body and his three weapons, not a placed object; but it could
well be a second late ability for a branch (the Shield, perhaps, whose bashes would
leave scars of their own).

## Open for the lead

- **The inversion** (0041 AB-4) is not decided; these three are written against
  the class contract "momentum from hitting", and Zenith and Quicksilver in
  particular do not depend on which subclass the clicks belong to.
- **`E` is Rush** and is not touched. The three picks would take `Q`, `1`
  and `2` (or any slots chosen).
- **A numbers pass** is not done: sizes and durations above are for scale and
  are to be tuned in the Oven, not claims.

---

## Round 2: concept art

Each is a painted 1600 x 900 illustration, made in a self-contained canvas page
beside it (`champion_<tier>.html`) with a painterly finishing pass over it. The
Champion keeps his look from `art/champion/outfit.py`: the deep-blue doublet, the
red cape, pale breeches and riding boots, and the gold coil on the right arm.

### Early: Lists

![Lists](champion_early.jpg)

*The stake is driven, the ring of gold chalk-light is laid and the Champion
catches the Beat inside it: the stake rings, a shockwave of broken ground cracks
out across the lists, and his sword's sweep is already coming round. Dusk in a
wild valley, standing stones and a broken arch beyond.*

### Mid: Quicksilver

![Quicksilver](champion_mid.jpg)

*Rushing in at dawn against a rival waiting by the sun, the weapon has gone
to crisp chrome mid-morph: a hammer's head slides up the shaft toward a spear's
point, hard sky-and-ground reflections on its skin and clear mercury beads flung
off the arc behind it.*

### Late: Zenith

![Zenith](champion_late.jpg)

*Small and high in a break of light in a cold storm, the Champion hangs backlit
as a dark silhouette. The three weapons are spectral steel, translucent with a
cold blue-white core, solid edges and a ghostly trail from their motion. The
sword (14 m) has already landed, standing in a shockwave and flung stone; the
hammer (a 6 m head) is a heartbeat from impact, its floor shadow darkening and
dust already lifting round it, a lone rival looking up from the shadow; the spear
(22 m, leaf-bladed) waits, its line already drawn on the ground. Past, present
and future of one breath.*

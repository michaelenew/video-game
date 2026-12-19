# Magic in the body plan -- the design (for the owner's read)

The owner, 2026-12-19, on seeing the silhouette sheet: "I need the creatures magic system
incorporated into the body planning. Blood, light, dark, elemental, shadow, and shape
changing. In monsters these would manifest in attacks and behaviors. Attacks need some
visible structure (limbs, effects, etc) to indicate what kinds of magical strikes they have,
and the indicator components themselves need some variety (it shouldn't be exactly the same
indicator for earth magic everywhere). This probably requires a design and consistency pass.
I think it's best to split class magic along their natural boundaries then give monsters a
system for using each individually or in combination, not unlike how they can mix and match
attack patterns based on the other parts of their body composition."

This is the design, written by the Creature lead from three worker documents in this folder:
the class kits' rules (`schools-from-kits.md`, a Sonnet, every rule quoted with file:line), a
naturalist's ideas (`ideas-A.md`) and a fight designer's (`ideas-B.md`), two Haiku. **No gene
is added until the owner has read this and the sheet.** References below as `K§n` point into
`schools-from-kits.md`.

## 0. The short version

- **Eight schools.** Seven are the classes' own, cut where the kits cut them: **stone, fire,
  air** (the Elementalist), **light, dark** (the Dual mage), **blood** (the Blood mage),
  **shadow** (the Shadow Reaver). The eighth, **shape**, is an animal's reading of the
  Champion's one shifting weapon: a part whose shape, and so its reach, changes in the middle
  of a strike.
- **Water is not a school yet.** No kit has it (K§6.1); a school with no class rules would be
  invented, not shared. Water-dwellers keep the body's water medium. The owner's call (§9).
- **A creature's magic is chosen from its body, then its look, then its attacks** -- in that
  order. A tail-club animal gets its stone in the tail; a long-necked one gets its light in a
  crest on the high head. The magic is planned with the body, not painted on after it.
- **Every school has at least four looks** (organ, limb or effect), and the look is picked by
  which parts the body has room in, so earth is a crusted forelimb on one animal, a
  mineral tail-club on another and a seam-lit back ridge on a third.
- **Every magic attack shows twice**: on the body (the indicator swells, lights, lifts) and on
  the ground (a churn, a line, a ring, a stain) for at least a human reaction before it lands,
  and it names its answer. This is the classes' own pattern.
- **One primary school and at most one accent per animal; one school per body region; three
  indicators at most.** Combinations the kits define are kept; some are refused (§4).
- **Light and dark come paired** -- in the world (the owner) and in the Dual mage's bars. An
  animal with one is drawn to, or carries, the other; they are never refused together.
- **What transfers from a class is the tell, the residue and the answer -- never the class's
  resource.** The Elementalist's slot cap, the Blood mage's grey and the Dual mage's bars are
  a player's economy; an animal pays in its own body instead (§2).
- **Cost:** about 2 bytes of genome (static, not in the World), up to 3 parts and 2 moves a
  body, and **no new World bytes** if residues use the existing effects pool (§8).
- **Today the game draws none of the creature magic** (K§4): the gland exists in the
  simulation and has no picture. A design that is not drawn is not a design the player sees;
  the first build step is the drawing.

## 1. Principles

1. **The animals follow the players' rules** (the owner, lead brief: "the animals need to
   follow the same rules as the players"). Every creature effect in §5 names the class rule it
   shares, quoted.
2. **Tell, residue, answer.** From each class rule an animal takes three things: how it is
   telegraphed, what it leaves in the world, and what answers it (K§6.9). These are what the
   player has already learned; a stone creature that warns like Quake and leaves rough
   ground like Fissure is read at once.
3. **An animal pays in body, not in a bar.** A creature has no mana. Its price is a cost a
   naturalist would recognise (ideas A): the fire animal is spent and slow after a breath, the
   blood animal bleeds itself, the shadow animal is fragile while its outline is away.
4. **Body first.** The school is drawn from the body's room and limb kinds (ideas B, C6). The
   look is drawn from that school's list by which parts exist. The attacks are drawn from the
   looks. So the same school reads differently on different bodies by construction.
5. **One language per school, varied inside it.** Each school owns a shape grammar and a lit
   colour (ideas B, R1-R2); its four or five looks all speak it. The player learns "faceted
   and grey-with-ember-seams means stone" once, then meets it as a club, a crust, a ridge.
6. **On the body and on the ground.** As the classes do (K§3, point 5): a body pose plus a
   floor mark, both at least `HUMAN_REACTION_FRAMES` before the hit (M1).

## 2. The schools

For each: the class rule it shares; the language; what an animal does with it (attacks and
behaviours); the looks; how the look is chosen; the animal's cost.

### 2.1 Stone (Elementalist, earth)

- **Shares.** Quake: "shakes through a slow, visible wind-up: anyone moving through it
  staggers, anyone standing still is fine. Then it erupts ... and leaves a stone at its
  centre" (E2:116-118). Fissure's churn and racing crack (E2:97-98). Rough ground (E2:64-66).
  Stones are "contested, not owned" (EK:398-399). **K§1.1.**
- **Language.** Faceted, stacked, quarried; grey, with ember seams when lit.
- **Attacks.** *Stamp* -- a foreleg lifts and holds, the ground round it shivers (the Quake
  disc), then a slab erupts; standing still is safe. *Crack* -- the limb's seams light, a line
  churns out along the floor in the direction the player can read, then breaks (the Fissure;
  ideas A's favourite: the line's direction is the second tell). *Hurl* -- a strike limb cups
  a slab against the chest and throws it; the slab stays as a stone anyone can use.
- **Behaviours.** Raises a stone between itself and a ranged fighter and fights from behind
  it. Dens in a ring of its own raised stones. Walks heavy, and stops still to listen.
- **Looks (5).** Crusted forelimbs (needs a Both or Strike pair); a mineral tail-club (needs a
  tail); a seam-lit dorsal ridge (needs a back); burrowing spades glowing at the seams (needs
  digging limbs, or `Burrow`); stone plates on the shoulders (needs Plates hide).
- **Chosen by:** tail with a club tip > dig limbs > strike limbs > ridge back > plates, the
  first the body has. **Cost:** slow -- a long recovery after a stamp, and heavy, so it cannot
  climb.

### 2.2 Fire (Elementalist)

- **Shares.** "The fire gathers in her hands, brighter and tighter the longer she holds"
  (E2:83-84); Cinder spray "a hanging cloud of sparks ... on the floor a low burning patch"
  (E2:157-159); "Fire on a stone lights it" (E2:58-62). **K§1.2, K§2.**
- **Language.** Tapering, venting, flame-tipped; the ember palette, emissive.
- **Attacks.** *Spit* -- a throat sac swells and glows, then a gob bursts at a fixed distance
  (the thrown ember, "a firework rather than a shot", E2:156-158). *Breath* -- flank vents open
  one after another toward the mouth, then a short cone; leaves a burning patch. *Flare* --
  the whole body brightens, then a ring of cinders races out (the fire ring, E2:147-149).
- **Behaviours.** Leaves scorch marks where it walks (a trail the player can follow and
  read). Lights any stone it passes (it shares the field with stone animals). Basks near heat
  and avoids water.
- **Looks (5).** A throat sac (needs a throat: a Forward head); ember vents along the flanks
  (needs a torso long enough); heat-shimmer horns (needs a Crown); a cinder-shedding tail
  tip (needs a tail); glowing gill slits behind the jaw (any head).
- **Chosen by:** throat sac on a forward head > tail > crown > flanks. **Cost:** spent after a
  breath -- the glow goes out and it must rest before the next (the bombardier beetle's
  reload).

### 2.3 Air (Elementalist)

- **Shares.** "The air gathers for a medium wind-up -- dust rising in the footprint -- then one
  hard gust" (E2:133-134). "Gale ... pushes stones" (E2:172-174). No damage of its own unless
  through fire (E2:162-164). **K§1.3.**
- **Language.** Long, vaned, fanned; pale blue-white, translucent.
- **Attacks.** *Gust* -- dust rises in the footprint, a bellows sac swells, then a push with no
  damage that throws the fighter a body width (the answer: leave the footprint). *Dive* -- a
  flier rises and holds, wings drawn back, then stoops along the line it held. *Shove* -- it
  gusts a stone into the fighter (the Elementalist's own air combo, E2:174).
- **Behaviours.** Circles above the fighter's line; keeps its distance and pushes rather than
  bites; rides updrafts (the world's air, §7).
- **Looks (4).** Wing-fans (needs wings); a bellows throat sac (needs a forward head); a vane
  tail (needs a tail); feathered frills that lift (needs a Frill or Crest).
- **Chosen by:** wings > tail > frill > throat. **Cost:** light and frail -- little health, a
  push but no bite.

### 2.4 Light (Dual mage, light)

- **Shares.** Light's verbs in the kit are **shove, burn ground, ward** (K§1.6): the light auto
  shoves; sigils write "consecrated ground ... anybody else standing in one burns"
  (DK:290-294); a light burst "is a thing you aim past somebody". Light always paired with dark
  (DV2:44-45; the owner). **K§1.6.** (Today's creature gene only lights the place; the kit's
  verbs are unused -- this design takes them.)
- **Language.** Radial, haloed, faceted; a warm hue the player's own light does not use (§6).
- **Attacks.** *Sunburst* -- a halo brightens and rays are drawn on the floor, then a flash that
  shoves and blinds dark-sighted eyes. *Sigil* -- it marks a disc on the floor that burns
  whoever stands in it and wards the animal standing on it (the fighter's answer: step out;
  the ring is drawn at exactly the radius that burns). *Lance* -- a thin line drawn on the floor,
  then a burst at its far end (aim past).
- **Behaviours.** Lures with its light (the angler; ideas A); keeps its light between itself
  and the fighter so it is hard to look at; drawn to dark animals and to the dark parts of a
  place (paired).
- **Looks (5).** A halo over the head (needs room above the head: a Neck or a Crest); a lure on
  a stalk (needs a forward head); lantern sacs along the flanks; a crystal crest (Crown);
  facet plates (Plates).
- **Chosen by:** a long neck or crest gets the halo > forward head the lure > plates the facets
  > lanterns. **Cost:** it is seen -- it cannot hide while lit; and its glow fades after a
  sigil, as the Dual mage's bar falls.

### 2.5 Dark (Dual mage, dark)

- **Shares.** Dark's verbs are **drag, drain, tether, root, curse** (K§1.6): "the dark auto drags
  whoever it catches a short way toward her and returns a trickle of health"; the tether "holds
  on" until the pair are further apart than the leash; the root is "hands out of the floor".
  **K§1.6.**
- **Language.** Shapes with holes -- cut-out plates, absent eyes, a hollow throat; deep violet
  read by its holes, not its colour (§6).
- **Attacks.** *Tether* -- a dark line is drawn from the mouth to the fighter; it holds and
  drains until the fighter breaks the leash (the answer: distance). *Drag* -- tendrils reach out,
  then pull the fighter a short way in. *Root* -- the floor under the fighter darkens, then holds
  them for a beat (the answer: move off the patch).
- **Behaviours.** Hides in the unlit parts of a place and steps out of them; drinks the light
  round it (today's gene) so lit animals and lamps dim near it; follows lit animals (paired).
- **Looks (4).** Void-cut plates (needs Plates or Shell); an ink sac and fins (needs fins or a
  water medium); a hollow, eyeless head (any head with Feelers or no eyes); tendril feelers
  (Crown Feelers).
- **Chosen by:** plates > fins/water > feelers > the head. **Cost:** slow in the light -- light
  hurts it (the Dual mage's light purges dark's curse, DK:284-288).

### 2.6 Blood (Blood mage)

- **Shares.** "Every cast is a cut she makes in herself" (BV:10-11); "Every hit she lands spills
  the target ... the pool's size is the damage dealt" (BV:96-99); pools drain at a fixed rate
  and merge (BV:101, 106); the spike "takes long enough to be seen coming" (BK:499); the answer
  is "Do not stand in blood. Keep moving" (BV:280-283). **K§1.4.**
- **Language.** Wet, soft, weeping seams; crimson, glossy.
- **Attacks.** *Eye-squirt* -- an eyelid swells with a pink ring, then a red fan sprays (the
  horned lizard; ideas A's favourite). *Haemorrhage bite* -- the jaw opens and a pouch swells;
  the bite spills the fighter into a pool. *Thorn* -- it presses a seam to the floor and a
  spike stands, slow enough to see, and stays as a thorn plant for a while.
- **Behaviours.** Heals from blood on the floor -- it walks to pools its hits spilled (and to a
  kill's) and stands in them; follows a wounded fighter's trail; avoids a fight when whole and
  presses one when the fighter bleeds.
- **Looks (5).** Weeping seams along the back; a swollen throat pouch (forward head); veined
  fins or frill (fins or Frill); a blade-tail with a blood groove (a Blade tail tip); eye
  sinuses (any head with eyes).
- **Chosen by:** blade tail > pouch on a forward head > frill/fins > seams. **Cost:** every
  magic attack costs it health, as every cast cuts the Blood mage; it is strongest wounded.

### 2.7 Shadow (Shadow Reaver)

- **Shares.** A second body: "It is at your shoulder, or it is out on the field" (SK:65-66); the
  copy is "blocked, ducked and spaced by exactly the rules your own swing is. It cannot be
  parried" (SK:119-121); marks on the victim fade if you get away (SV2:68-69). **K§1.5.**
- **Language.** Doubled, lagging, displaced outlines; near-black lit just enough, read by its
  *copy*, not its colour (§6).
- **Attacks.** *Stalk* -- its shadow moves to the landing point first and stands there a beat,
  then the body follows in one line (the dash; the answer is before it, not during). *Echo* --
  its shadow, left somewhere else, copies its bite from where it stands. *Marks* -- each hit from
  the shadow marks the fighter; three marks and the body pounces; marks fade with distance.
- **Behaviours.** Keeps out of the fighter's view; leaves its shadow on a perch to watch while
  the body hunts; a lagging outline the player sees before the body.
- **Looks (4).** Lagging limbs (a Walk or Both pair drawn twice, a beat apart); a ghost flank (a
  long torso); a shadow tail that stays where the body was (needs a tail); smoke frills (Frill or
  Crest).
- **Chosen by:** tail > legs > frill > flank. **Cost:** glass -- little health, and while its
  shadow is out the body is weaker.

### 2.8 Shape (the Champion's form, an animal's way)

- **Shares.** The Champion's one weapon of gold liquid that "runs into the shape of whichever
  weapon threw it" (CK:450-454): three shapes "unlike the other two at a glance", each with its
  own reach (CK:460-471); "Let the form change during a move's active frames, changing the
  move's tail" (champion.md:92). **K§1.7.** There is no class rule for a whole body changing;
  this school takes only what exists: **a part that changes shape, and so reach, mid-strike.**
- **Language.** An unstable outline; gold, liquid, running.
- **Attacks.** *Reform strike* -- a limb runs gold through the windup and changes from a short
  hammer-paw to a long spear-claw on the hit (the answer: read the shape before it lands). *Swap
  tail* -- a club tail runs into a whip mid-swing (longer, faster, less damage). *Brace* -- the
  body's gold settles into plates for a few seconds (a guard), then melts back.
- **Behaviours.** Changes its working part to suit the fight -- long at range, heavy up close;
  stands still while it reforms (its window).
- **Looks (4).** Gold-running forelimbs; a gold tail; a liquid crest that reforms; gold veins in
  the hide that settle into plates.
- **Chosen by:** strike limbs > tail > crest > hide. **Cost:** while it reforms it cannot move,
  and the new shape holds only a few seconds (CK:488-493). Whole-body metamorphosis stays
  outside this school (the cut kept it for later).

## 3. How a look is chosen

1. The body is built (as today).
2. The school is drawn **first from the place, then from the body** (the owner, 2026-12-19:
   "magic should be clustered, not scattered. An earth place tends to have more earth and less
   other magic. This helps a place to have a theme and the world feel larger and less
   monotonous"). A place names a **dominant school** (or the light+dark pair) among its
   describing numbers (§3a). A magical kind takes the dominant school if its body has room for
   any of that school's looks; otherwise, or by a minority share, it takes the place's
   **neighbour** school, and those kinds den at the place's edges; any other school is rare or
   absent. Within the school, the body still chooses the look.

### 3a. Clustering: every place has a theme

| Share of a place's magical kinds | School |
| --- | --- |
| about two-thirds (knob) | the **dominant** school |
| about a quarter (knob) | the **neighbour** school, denning at the edges |
| the rest, at most one or two kinds | rare: any other school the place's light and water allow |
| none | a school the place's own rules forbid (no fire in a flooded place; no light where nothing pairs it) |

The shares are generator knobs, checked by a test on the baked table; a place reads as its
school because most of what the player meets there shows it.

**The Underfall: stone, with light and dark at its edges.**
- *Stone dominant.* The Underfall is a pit made by the ground giving way: the owner's opening has
  "a big earth thing attacks from underground ... the ground collapses" (backlog item 3). Its way
  up the falls is stalagmites, boulders and floating stones (backlog item 5), which are earth
  magicked and holding (§7). So its animals are stone: crusted limbs, quarried backs, cracks
  racing across the floor. It is also the school the classes define most fully (Quake, Fissure,
  rough ground), so it is the first school built end to end.
- *Light and dark the neighbours.* The roof's crystals glow by light magic (the owner), and
  light always comes paired with dark: lit lurers and light-drinkers live near the crystal
  patches and the two holes in the roof, at the pit's edges.
- *Rare:* fire (the pit is wet), air (it is roofed). *None:* none forbidden outright.

**The great wood: air, with shape at its edges.**
- *Air dominant.* The wood is tall and open-canopied (height 95 in `places.md`), with updrafts
  that are, by §7, air magicked into sustained jets. Its animals are fliers, vane-tailed gliders
  and gusting browsers.
- *Shape the neighbour.* The owner: "some things (trees, maybe some stones, etc) ... can change
  shape to match the champion's shape shifting". Gold-running, reforming animals live among the
  oldest trees, at the wood's edges and round the great tree.
- *Rare:* stone, light/dark. *None:* fire (a wood would burn; refused until the owner wants a
  burnt wood).
3. For the school, the looks are tried in its order (§2, "chosen by"); the first the body has
   room for wins, with a seeded chance to take the second, so two animals of one school and one
   body plan can still differ.
4. Each look brings its attacks (one or two) and its behaviour; the brain's existing table adds
   the behaviour as it adds ambush or den guarding today.
5. The sheet (§10) is drawn from exactly this rule, so what the owner sees is what the
   generator would make.

## 4. Combining schools

**Rules** (from ideas B, C1-C3, kept):
- **One primary school, one accent at most.** The primary has two looks and two attacks; the
  accent has one look and one attack.
- **One school per body region** -- head, throat, back, limbs, tail. Two schools never share a
  part.
- **Three indicators at most** on one body.

**Kept, because the kits define them** (K§2):

| Pair | What the animal does | Class rule |
| --- | --- | --- |
| stone + fire | its stones light; a lit stone burns who stands on it and bursts when shoved | E2:58-62 |
| air + fire | its gust through its own fire comes out burning, and deals double | E2:162-164; EK:177-178 |
| stone + air | it gusts its own stones into the fighter | E2:171-174 |
| light + dark | **paired**: its light sets off its dark's marks at once (the purge) | DK:284-288; DV2:52-55 |
| blood + any | its hits spill pools, which it drinks | BV:96-99 |

**New combinations** (no class has them; marked as invented): shadow + blood (the shadow's marks
bleed), shape + stone (a limb that reforms into a stone hammer), air + light (a flier that dives
out of the sun).

**Refused** (in the spirit of the contradiction table):
- **fire + water-medium:** a fire animal does not live in the water (its glow goes out).
- **shadow + dark as primary and accent:** both read as "dark outline"; the player cannot tell
  which attack is coming. (Either alone is fine.)
- **shape + shadow:** both break the outline; refused.
- **blood + fire on the same part:** both want the throat sac.
- **stone + flier:** too heavy to fly (the existing heavy-wings rule).
- **light without a way to pair:** a light animal must have dark somewhere in its place (§7) --
  a place rule, not a body rule.

**Overruled from the ideas:** ideas B refused light with dark. The owner's world rule pairs them,
and the Dual mage's two bars are one class; they are kept together.

## 5. Consistency table: every monster effect and the class rule it shares

| School | Monster effect | Class rule shared | Ref |
| --- | --- | --- | --- |
| stone | stamp: the ground shivers, still is safe, then a slab | Quake's wind-up and eruption | E2:116-118 |
| stone | crack racing along the floor | Fissure churns, then a crack races out | E2:97-98 |
| stone | the slab stays and anyone may use it | stones are contested, not owned | EK:398-399 |
| stone | rough ground after a crack | rough terrain | E2:64-66 |
| fire | spit bursts at a fixed distance | the thrown ember, a firework | E2:156-158 |
| fire | breath leaves a burning patch | Cinder spray's burning patch | E2:157-159 |
| fire | flare: a ring of cinders races out | the fire ring | E2:147-149 |
| fire | a stone it touches is lit | fire on a stone lights it | E2:58-62 |
| air | gust: dust in the footprint, then a push with no damage | Updraft's wind-up, no lift | E2:133-134, 171 |
| air | shoves a stone | Gale pushes stones | E2:172-174 |
| light | sunburst shoves | the light auto shoves | DM:332-333 |
| light | sigil burns who stands in it, wards its maker | consecrated ground | DK:290-294 |
| light | lance bursts at the far end | light bursts at the far end of the line | DM:323-325 |
| dark | tether holds and drains until the leash parts | the tether and its leash | DM:323-325; effects.rs Tether |
| dark | drag pulls a short way in | the dark auto drags | DM:332-333 |
| dark | root: hands out of the floor | the Grasp's root | DK:299-300; DK:111 |
| light+dark | light sets off dark's marks | the purge | DK:284-288 |
| blood | every magic attack costs it health | every cast is a cut | BV:10-11 |
| blood | its hits spill pools the size of the damage | every hit spills the target | BV:96-99 |
| blood | pools drain and merge | pools drain at a fixed rate; they merge | BV:101, 106 |
| blood | the thorn is slow enough to see | the spike takes long enough to be seen | BK:499 |
| blood | answer: do not stand in blood, keep moving | counterplay | BV:280-283 |
| shadow | the shadow copies its bite from where it stands | the copy from wherever it is standing | SK:101-102 |
| shadow | the copy is dodged like the body's own | blocked, ducked and spaced by the same rules | SK:119-121 |
| shadow | marks on the fighter, fading with distance | marks from the field; they fade | SV2:64-69 |
| shape | a part changes shape, and reach, mid-strike | the form changes during a move's active frames | champion.md:92 |
| shape | three shapes, unlike at a glance | sword, hammer, spear | CK:460-471 |
| shape | the shape holds a few seconds, then melts back | keeps its shape for three seconds | CK:488-493 |

## 6. Colour: violet is spent three times

Dual dark, the Reaver's shadow and Blood's essence are all violet in the game today (K§3). For
animals, the difference is carried by **shape and motion first**: dark is *holes* (cut-outs, a
hollow throat), shadow is a *copy* (a lagging second outline), blood is *wet* (glossy crimson,
weeping). The Look lead should be asked whether blood's essence can stay crimson on animals and
leave violet to dark, and whether animal light can take a warm amber the player's cream light
and the Champion's gold do not use. These are palette calls; this document only flags them.

## 7. Magic in the world itself (backlog item 6, the owner's "like magnetism")

The owner: "You can magickize natural elements, then they'll stay that way for a while and
slowly lose their magickization over time ... some rocks that are completely solid midair, and
some that are kind of like a mostly deflated balloon ... light and dark always come paired in
this world ... Blood and shadow magic seem inherently animal to me."

Rules for creatures and places to agree on:
1. **Charge fades.** A magicked thing holds a charge from full to empty at a steady rate, as an
   Air ball shrinks (EK:60) and a pool drains (BV:101). A floating stone at full charge is solid
   in the air; half-charged it bobs when pushed; empty it falls.
2. **Animals charge the world.** A stone animal's dens raise floating stones; a fire animal's
   haunt has lingering, oddly shaped fire; an air animal's roost has updrafts. **So a place's
   magic is where its animals live** -- the ecology places both. This gives the "teeming" places
   their visible magic for free, and the player learns to read an animal's haunt from its stones.
3. **Light and dark come paired.** Where there is light magic there is dark nearby: the
   Underfall's crystals glow by light, so something in it drinks light -- dark animals, or dark
   crystals the Look lead draws. A light animal is only placed where dark is.
4. **Blood and shadow are animal only.** They do not appear in nature. They leave traces --
   pools that drain, marks that fade -- but nothing in the world holds them.
5. **Shape is the world's too, slowly.** Some trees and stones are part-shaped (the owner); a
   shape animal's haunt has them.
6. **Magic clusters by place** (the owner, 2026-12-19). A place's dominant school is in its
   ground as much as its animals: the Underfall's floating and raised stones, the wood's
   updrafts and reforming trees. A place's describing numbers (light, water, cover, height,
   food, magic) name its school, and the creature generator and the place builders read the
   same number, so the animals and the land agree (§3a).

This section is for the Underfall and Look leads too; it is offered as the rule, not built.

## 8. What it costs (estimate, not measured)

- **Genome:** `Organ::magic` grows from one `Magic` to `primary, accent: School` (4 bits each)
  and a look choice per school (3 bits each) -- about 2 bytes, in the baked table only. No World
  bytes.
- **Parts:** up to three indicator parts a body (caps: 48 parts); the guard (`build::budget`)
  and the extremes tests hold it.
- **Moves:** up to three magic moves a body (primary two, accent one) against the 20-move cap.
- **World bytes:** residues (pools, lit stones, sigils, roots, marks) go through the **existing
  effects pool** (96 slots, peak use measured at 44), so no new World bytes; a creature's own
  shape state (shape school) is one byte inside the `Live` record -- **16 B are left under the
  engine lead's 512**, so that is the budget.
- **Frame:** a magic attack is a move like any other; its residue is an effect like the player's;
  coarse test first for anything that scans. Estimated negligible; to be measured.
- **The real cost is drawing:** the game draws no creature magic today (K§4). Each look is a
  part to draw, and each residue an effect the player already has a material for (§5 reuses the
  player's effects). The first build round is mostly `crates/game`.

## 9. For the owner to decide (answered 2026-12-19)

The owner: "Design looks good." The proposals stand: water is held; shape is a part only; the violet schools are told apart by form; no lightning for animals until the owner says. The one change is clustering (§3a, §7.6).

The questions as they were put:

1. **Water:** a school (with rules we would invent: drowning, pushing currents, cold), or not?
   The kits have none; the creatures already swim.
2. **Shape:** as written (a part that reforms mid-strike), or also whole-body changes (an animal
   that turns into another when hurt) -- which the kits do not define.
3. **Lightning:** the Dual mage's storm owns it; should a dark animal be able to call it, or keep
   lightning the player's?
4. **Colour:** the violet three-way split (§6), with the Look lead.

## 10. The sheet

`docs/world/creatures/magic/sheet.png`: for each school, its looks drawn on three bodies --
a four-legged walker, a long-necked browser, and a many-legged trunk -- so the owner can see
the same school take different forms on different bodies, and the choosing rule decide which.
Boxes, as the silhouette sheets are, with the indicator parts in the school's colour.

## 11. Built, round 1: the genes, the clustering and a re-bake (2026-12-19)

What this round made, and the calls it had to make where the design was silent. No attack,
effect or drawing was built: a creature shows its school as parts on its body (the sheets,
`sheet_underfall.png` and `sheet_wood.png`, draw them), and its one conjured move is still the
class kind's (`organ::expression`); shape conjures nothing yet.

- **The genome.** `Organ::schools` is a primary and an accent (`School`: none, stone, fire,
  air, light, dark, blood, shadow, shape) and a look index a school. It is off for the cast and
  the examples, adds nothing to any fingerprint, and with a primary on, `Organ::magic` is
  that school's kind (`School::magic`, none for shape) so every behaviour that reads the kind
  still does.
- **The look.** One pure function, `organ::choose_look`: the school's "chosen by" order, the
  first look the body has room for, the next with `SECOND_CHOICE` (a quarter), never in a region
  already taken. The orders are section 2's, with two looks the prose did not place: light's
  crystal crest comes after the lure and before the facets, blood's eye sinuses before the seams.
  A primary wears two looks (the chosen one, and the next that is in a region neither school
  has), an accent one: at most three indicator parts a body, each cut from a part the body
  already has (`look.<school>.<look>`, `organ::indicators`).
- **Decoration.** An indicator weighs nothing, stands on nothing and is neither what strikes nor
  what is struck, so posture, the body's extent, the kit's measures of mass and clearance, a
  creature's hit balls and bound, and the search's silhouette ignore it (`strike::decoration`); a school adds parts, and no move, bone or leg
  (`tests/schools.rs`, at every extreme).
- **Refused** (`habitat::CONTRADICTIONS`, with their reasons): an accent that repeats the
  primary or has none; two schools in one region; shadow with dark; shape with shadow; fire in a
  water medium; blood with fire on one part; stone with wings. Light with dark is allowed and
  tested. One more that section 4 did not name: **a clinger that guards a den**, which climbs
  back to the den instead of dropping (the first bake kept one and `tests/bred_world.rs` found it).
- **Places.** `Habitat::magic` is a `PlaceMagic`: a dominant school, a neighbour set, a rare set,
  a forbidden set. The Underfall: stone; light and dark; fire and air; none forbidden. The
  Great Wood: air; shape; stone, light and dark; fire forbidden. Fit scores the dominant and the
  neighbour 1, the rare nine tenths, a school the place names nowhere three fifths, a forbidden
  one nothing, and the search never keeps it.
- **The shares are three Oven knobs**, baked (`breeding.*(generator)`): of a place's kinds,
  **two fifths are magical** -- a place has animals first, but at two thirds of those showing
  the place's school, two fifths is what makes a place read as its school at a glance and still
  leaves most of what the player meets in a place as animals; of the magical, **two thirds
  dominant** and **a quarter neighbour**, the rest rare (one or two).
- **How the search keeps them.** The first phase is the old search, on its old stream of dice,
  and finds the kinds that have no school. A second phase, as long again, finds the magical ones
  (and offers only those) in an archive of their own (a slot a cell, a body plan and a school). Then the magical take
  the places of the lowest-scoring plain kinds (never a wanted cell, never a swarm while there are
  three or fewer), each class from its own schools' bodies under the same caps and the same
  near-copy distance.
- **Dens.** Neighbour-school kinds are pulled to a place's edge when they den
  (`ecology_place::EDGE_PULL`): a soft preference that only chooses among the spots the body
  suits.

**Not built, and the next round's:** every attack and behaviour the schools promise (sections 2
and 5); the residues and the effects; the drawing in `crates/game` (the indicator parts are on
the body, and the game draws a body's parts as it draws all of them, with no school's colour,
glow or swell yet); light's pairing rule
for a place (section 7.3) as anything but the Underfall's neighbour pair.

## 12. The looks are spread, and the body is pulled toward them (2026-12-19)

The owner, on the sheets: "the indicator components themselves need some variety (it
shouldn't be exactly the same indicator for earth magic everywhere)". Round 1 gave the
Underfall nine stone kinds and seven of them wore the same pair, a crusted forelimb and a
dorsal ridge: the club, the spades and the plates were rare because few bodies had the parts,
and the ridge (which any body has) was every body's second look. **Both of the two remedies
were built**, in the rule and never in the table.

- **A spread rule in the search.** In one place, of the kinds that wear a school, no look is
  the look the genes *chose* for more than a third of them (`breed_look_share`, rounded up:
  nine kinds, three), nor worn at all by more than three fifths (`breed_look_wear`, rounded up:
  nine kinds, six; eight, five). Two knobs, not one, because a primary wears two looks of its
  school (the chosen one and a second part) and nine kinds wearing two looks each is eighteen
  wearings, more than five looks can give at three each. The rule is `search::crowds`: the
  magical picks of a place's table (`Magical::fill`) refuse a body that would crowd a look, as
  `MIN_APART` refuses a near-copy. The magical archive keeps the best body of **each look** a
  cell, plan and school (it kept one a school), so there is something to choose from.
  `tests/generate.rs` holds the baked table to the same rule
  (`the_baked_table_spreads_its_looks_within_a_place`) and to the Underfall's stone wearing
  four of its five looks.
- **The primary's second look is chosen, not derived.** `Schools::second` is the look the
  search picked, the least worn the body has room for outside the regions already taken
  (`pick_spread`); `SECOND_DERIVED` (the default, so every earlier table is what it was) is the
  old rule. `choose_look` stays what section 3 says; `pick_spread` is the same candidates
  (`organ::candidates`), the least-worn first and the order breaking a tie, with the same
  `SECOND_CHOICE` on the die.
- **A school pulls the body toward its rarer looks** (principle 4, "body first"). When the
  search makes a magical child, at `breed_look_pull` (0.6, three in five) it takes the school's
  look that the place's archive wears least and, if the body has no room for it, *grows* what it
  needs (`organ::grow`: a tail with a club tip, a pair turned to spades, plates for a hide, a
  forward or raised head, a crown, wings, a blade tail, eyes, a longer torso, a walking or
  striking pair) and lets the generator's own repair, the contradiction rules and the habitat
  judge the result like any other body. The table of needs is `organ::growth`, one entry a
  look.
- **Knob values were chosen against the whole gate.** A pull of 0.75 spread the looks well and
  moved the Underfall's ecology so that a huge hunter was denned where
  `chase_ends`' running fighter is always in reach of it; 0.85 broke
  `the_dozen_is_chosen_for_variety_not_just_for_score`. 0.6 with a wear share of 0.55 keeps
  every test as it was and puts all five of the Underfall's stone looks on its nine stone kinds.
- **Not done:** the choice of school itself (section 3a) is untouched, and no look is
  forced onto a body that cannot wear it.

## 13. Built, round 2: stone end to end (2026-12-19)

The first school with attacks, tells, hits and a drawing: `stone.md` is what was built and what
it found (stone creatures did not use their move in the world, and the game drew none of it).
Stamp, crack and hurl by look, the looks' written mapping, the one change to this design (the
stamp's disc is centred where the slab comes up, not under the creature), what is stubbed (the
crack's rough ground, the slab that stays; the spread of section 12, merged after, gave the
Underfall a spades kind and two club kinds) and the
seven knobs. `look-wants.md` is what the plain drawing leaves to the Look lead. Fire, air, light,
dark, blood, shadow and shape are still the genes of round 1.

## Principles followed for this

D1 (planned, no gene before the owner's read), D6 (what is invented is marked as invented; the
overruled idea is named); M1 (every attack telegraphed on body and ground for at least a human
reaction), M2 (readable by shape first, colour second), M3 (each attack names its answer).
L1-L13 set aside: no place is built; §7 is a rule offered to the places' leads.

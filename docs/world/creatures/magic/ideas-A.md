# Magic in the body plan: ideas, naturalist angle (A)

Status: ideation only, unbuilt, not in the game. Nothing here is decided. This is a menu for
the owner to cut from. The angle is the one the owner asked for in the prompt: how would an
animal that had evolved with each kind of magic use it, and what would it look like doing so?

Context read: the genome in `crates/sim/src/breed/mod.rs` (Tail and TailTip, Crown, Back,
Hide, Tip, Jaw, Burrow, Medium, Build) and the player kits in `docs/design/` (Elementalist v2,
Blood mage, Shadow Reaver v2, Dual mage v2). The player kits supply the flavour and the
vocabulary of "essence", "pools", "bars", "stones"; this doc does not copy their mechanics.
A creature is an animal first and a caster second.

## Five rules for this menu

1. **The windup is an organ, not a particle.** A player reads a magic attack the way they
   read a crocodile opening its mouth. If the tell is only an effect that "glows", it is
   not readable across a busy fight. Every attack below names the body part that moves first.
2. **Each school has its own shape of organ.** Earth is not "stone everywhere". Earth has a
   crust, a club, a ridge, a spade and a gizzard, and each one sits on a different part of the
   body and is cut from a different genome part. Variety comes from the placement, not from
   recolouring one object.
3. **An organ costs the animal something in its own body.** Mass, water, heat, blood, air,
   a gap in the swallowed stones. Nothing is free, and the cost is also a tell: a creature
   that is short of something shows it.
4. **A school's organs need a host part.** A tail club needs a tail. A ridge needs a back.
   The "does not suit" column matters as much as the other one, because it is what stops
   every creature from getting every organ.
5. **Two schools per animal is the default ceiling.** Two organ sets compete for the same
   body budget. Combinations are listed below, with refusals.

## How a school reaches the genome (sketch, not a spec)

- A school is a set of looks plus a set of attacks. Each attack is a move from the creature's
  table, declared with its windup part and its school. The school then adds a visible organ,
  the look, to the body in the part the move is made from.
- A creature gets a school by having the organ. No organ, no school. A school with an organ
  but no move is a display, used for courting and warning only.
- Two schools in one animal means two organ sets on two different parts, or on one part with
  a rule about which wins. The cheapest rule is: the body part that makes the strike wears
  the strike's school, and the other school shows as a hint on another part.

---

## 1. Earth (stone, mineral, grit)

Analogues: trapdoor spider (ambush from under the floor), horned lizard, pangolin (scale
armour), chicken and ostrich grit (the gizzard stones that grind food and can be thrown up),
armadillo (buried in soil).

**Attacks**

- **Spade stamp.** The forelimbs rise, and the mineral seams on the forearm crackle and
  brighten. The stamp drives a fissure along the floor, visible for a beat before it runs
  out. Dodge by stepping across the fissure's line, or by jumping the moment it reaches your
  feet. Windup: forelimb raised, seams lit. The fissure's direction is the second readable.
- **Gizzard volley.** The throat bulges and rattles (stones moving). The creature hacks up a
  spread of stones, a fan of three to six, which bounce. Windup: the throat bulge, a sound
  before the spray. Strong against a dodging fighter, weak against a crouched one.
- **Club sweep.** A tail club with mineral studs swings low. The studs glint in the windup
  with a specular flash that comes just before the swing, and the swing's arc is the
  readable part. Windup: studs flash, tail coils.

**Behaviours**

- **Trapdoor ambush.** The body sinks into a mound with only the crystal ridge showing, and
  waits. It erupts from under the floor at a fighter who walks over its patch. Visible
  tell: the ridge tips shift one at a time as it tracks.
- **Denning and sealing.** It packs stone into the mouth of its den and sits behind it. A
  creature that has sealed its den does not move, but its spade-seams glow when a fighter
  gets close.
- **Crab-cracking feeding.** It grinds hard-shelled prey with the gizzard stones and the
  jaw, slowly. Feeding is a stationary state that the player can interrupt, and it is
  noisy, which is a tell.

**Looks** (five, each on a different part)

1. **Stone-crusted forelimbs.** A mineral crust over the front pair, with glowing seams that
   light in the spade stamp's windup. Suits: any body with a front leg pair. Does not suit:
   finless or limbless bodies, or a body whose front limbs are wings or fins.
2. **Mineral-studded tail club.** Studs on a club tip, with the glint flash as the tell. Suits:
   a tail with a Club tip. Does not suit: tail-less bodies, sting-tailed bodies (a sting
   cannot carry a club), or a creature that is all tail-fin.
3. **Dorsal crystal ridge.** A row of crystal along the back that tips in sequence during the
   ambush. Suits: a Ridge or Plates back. Does not suit: a Sail (a membrane cannot carry
   crystal without tearing), a Fur hide, or a shell back that is closed.
4. **Burrowing spades.** Enlarged claw tips on a limb pair, glowing at the seams. Suits: a
   limb with a Claw or Hook tip and a burrow capacity. Does not suit: sucker-footed
   creatures (suckers cannot dig), and creatures that never go underground.
5. **Gizzard throat-bulge.** A visible crop in the neck, full of stones, which bulges and
   rattles before the volley. Suits: any neck. Does not suit: a creature with no neck and a
   jaw set low in the body, where the bulge cannot be seen from a fighter's camera.

**What it costs the animal**

- The stones are finite. Each volley spends gizzard stones, and the creature must eat grit
  again to refill, which means feeding on the ground. A creature that is out of stones has
  a visibly flat throat and must go to the grit beds.
- The crust is mass. A crusted animal is slower over the ground and turns slower in a
  dodge, so the earth school trades speed for hold.
- The burrow is a place that is also a trap: a creature that has spent time underground
  cannot leave the ground for a few seconds, which the player can use.

---

## 2. Air (wind, pressure, sound)

Analogues: frog vocal sac (the throat balloon), bat echolocation, hummingbird dive (the
pressure of a stoop), flying squirrels and gliders, the snap of a wing (the air cracks
behind the bird), owl wing-fringe for silent flight.

**Attacks**

- **Wing-snap gust.** The wings are held wide, the feather edges shiver, then clap together
  and drive a cone of air forward. Strong, short, pushes fighters back and off balance.
  Windup: wings lift and the edges shiver. A gust is readable as dust lifting in front of the
  creature a beat before the clap.
- **Vocal shriek.** The throat balloons into a sac and the shriek makes a ring that expands
  outward, slow enough to step through. Stuns anyone it catches within the ring's width.
  Windup: the sac inflates and the ring is drawn on the floor as a faint ripple first.
- **Stoop.** It climbs a spiral (visible as a dust or feather spiral) then drops on a
  fighter, leaving a pull-vortex behind it for a second. Windup: the climb, and the spiral.
  Dodge by leaving the stoop line, not by standing under it.

**Behaviours**

- **Glide patrol.** Hunts the upper valley, gliding in long arcs above the reach of ground
  fighters. It stays up while it can see prey, and drops at the moment its line is clear.
- **High roosting.** Sleeps on the highest reachable perch. A roosting creature is hard to
  reach, so a fighter who climbs gets a stoop on the approach.
- **Courting display.** Rides a stoop-and-pull for a mate. A display that makes the air
  noisy is a warning to rivals in earshot.

**Looks**

1. **Wing-fan membrane.** Wings that are wide and fringed at the edges, the fringe the tell.
   Suits: any winged body, or a fin that can flatten to a wing. Does not suit: a Shell back
   (a shell cannot unfold) and a fully walking body with no wing pair.
2. **Throat balloon.** A vocal sac in the neck that inflates for the shriek. Suits: any
   neck. Does not suit: a creature whose neck is a Tail-like stalk, or a jaw-only head with
   no throat.
3. **Ear frill.** A ruffle at the back of the head, which ripples in the wind and in the
   gust's windup. Suits: a Frill crown. Does not suit: a Horns crown (horns do not ripple)
   and a Plates hide.
4. **Hollow-bone sacs along the spine.** Air sacs that inflate in a ridge along the back,
   showing in the windup as a row of lifting bumps. Suits: a Sail or Ridge back. Does not
   suit: a Shell back or a Fur hide that covers them.
5. **Tail fan.** A flattened tail tip that opens and closes, used to steer the stoop.
   Suits: a plain or Blade tail tip. Does not suit: a Club (a club cannot fan) and a Sting.

**What it costs the animal**

- Breath. A shriek or a gust empties the sac, and the creature must refill before it can
  shriek again. A creature with a visibly empty sac is vulnerable for a few seconds.
- Loud magic gives it away. Every shriek is heard, so a creature that uses the vocal sac
  reveals its position to everything in earshot, which is a cost in a hunt.
- Fragility. A punctured sac deflates the school's attacks for the rest of the fight. The
  player can see this: a torn membrane is a flat wing edge.

---

## 3. Fire (heat, chemistry, ember)

Analogues: bombardier beetle (two chemicals mixed in a chamber, a hot puff with a pop),
fire-bellied toad (flashing the bright belly as a warning), fire ants (a sting that
burns), the heat-brooding of some snakes, smoke from a volcanic burrow.

**Attacks**

- **Bombardier spray.** The tail tip curls under the body. Two chambers are mixed with a
  pop, and a short scalding puff comes out of the tip, a cone of steam at close range.
  Windup: the tail tip curls and reddens; a faint steam leaks first. Dodge by leaving the
  cone's line at close range, because at range it is harmless.
- **Belly flash.** Toad posture: the body rises, the flanks inflate, and the belly, which is
  bright red and orange, shows. A flare of heat and light that stuns and blinds anyone
  looking straight at it. Windup: flanks inflate, belly lights. The player is blinded if
  they look in the right direction. Dodge by turning the camera.
- **Ember lob.** A hot seed or coal is hacked from the throat and lands in an arc, then
  burns a patch of floor for a few seconds. Windup: throat glow, and the coal's arc is a
  visible line before it lands.

**Behaviours**

- **Warning display.** Shows the belly to rivals to keep them off. The display is a stand-off
  that the player can join or refuse.
- **Brooding.** Lies on a hot spot to warm its young or its eggs, and does not move while
  brooding. A brooding creature is slow to react but its belly is hot, so it is easy to find.
- **Territory burning.** Scorches a patch of ground with a slow ember that spreads. A burned
  patch is a place the creature does not go, and the player can use that.

**Looks**

1. **Heated tail tip.** A tip that glows at the curl windup. Suits: a tail with a Sting or
   Blade tip (the tip is the chamber). Does not suit: a tail-less body, or a Club (the club
   is mineral and cannot carry the chambers).
2. **Belly plates.** Underside plates in ember colours, which flash in the belly flash.
   Suits: a Plates hide, or any underside plate. Does not suit: a Fur hide (fur hides a
   belly flash), and a Shell back with a closed underside.
3. **Throat glow.** A sac in the throat that brightens before the ember lob. Suits: any
   neck. Does not suit: a body with no neck.
4. **Flank bellows.** Side flaps that inflate in the belly flash's windup. Suits: a body
   with flanks (a Ridge back's sides). Does not suit: a Sail, which is a membrane and not a
   flank.
5. **Smoke-tuft crest.** A crest of heat-singed feathers or fibres, which puffs smoke in the
   windup. Suits: a Crest crown. Does not suit: a Frill (a frill is too thin to carry smoke)
   and a bare Horns crown.

**What it costs the animal**

- Water. Every spray or belly flash dries the creature, so a fire creature must drink.
  A creature with a dry, cracked hide is short of water and visibly weaker.
- Heat. A fire creature cannot cool fast. After a sequence of attacks the animal overheats
  and must retreat to cool, which the player can see as a red-to-dark fade in the belly.
- It burns its own. Ember lobs can burn the creature's own bedding, so a creature near its
  den cannot use fire without risk to its young.

---

## 4. Water (pressure, bubbles, jets)

Analogues: archerfish (the water-jet spit), pistol shrimp (a snapped claw makes a bubble
that flashes and bangs), cuttlefish and squid (the jet and the fin), the sucker of an
octopus, the undertow of a fast-moving shoal.

**Attacks**

- **Jet spit.** The gill slits flare and a column of pressurized water is spat in a line.
  Accurate at range, weak at close range. Windup: gill flare and the mouth filling; the
  line's path is the readable.
- **Snap bubble.** A claw is cocked, and a stream of bubbles forms along it. The claw snaps
  shut and the bubble collapses in a flash and a bang at contact. Windup: the cocked claw
  and its bubble stream. Dodge by stepping out of the claw's arc, not the bubble's.
- **Undertow pull.** The fins sweep, and a vortex drags a fighter toward the creature.
  Windup: the fin sweep, drawn as a pale drift on the floor.

**Behaviours**

- **Pool ambush.** Waits in a pool, half-buried in silt, and jets at a fighter who comes to
  the edge. The silt cloud is a tell.
- **Bubble courting.** A bubble-ring display for a mate. Rings rise and burst, and rivals
  read them as a warning.
- **Sucker feeding.** Holds prey on its suckers and feeds slowly. The player can break a
  hold, and the creature must re-latch.

**Looks**

1. **Cocked snapper claw.** A claw that cocks and bubbles. Suits: a Claw or Hook tip on a
   limb. Does not suit: a Fin tip and a Sting tail.
2. **Gill-slit jet.** Flaring slits along the neck or head that show in the spit's windup.
   Suits: any neck. Does not suit: a head with no neck and a fully armoured Shell.
3. **Sucker fringe.** Suckers on a tentacle or a limb tip that clamp on the floor or the
   prey. Suits: a Sucker tip. Does not suit: a Club tail.
4. **Fin sweep.** A broad fin that sweeps for the undertow. Suits: a Fin tip. Does not suit:
   a Sting tail or a Claw.
5. **Silt-pool plating.** Hide plates that flatten and dig into silt for the ambush. Suits:
   a Plates hide. Does not suit: a Fur hide.

**What it costs the animal**

- Water. Jets and bubbles are spent from the body's own reservoir, so the creature needs a
  pool to refill. Out of the water, a water creature has nothing to spit.
- Dryness. A water creature that is left dry for long becomes sluggish, visibly stiff.
- Gill cost. Jetting uses the gills, and a creature that jets too often cannot breathe
  well, which shows as a heavy gasp.

---

## 5. Light (bioluminescence, lure, flash)

Analogues: anglerfish (the lure on a stalk), firefly (a flash pattern used to find mates),
comb jelly (rows of light that run down the body in sequence), counter-illumination (a
squid that glows its underside to match the surface and cannot be seen from below),
the lantern of a lantern shark.

**Attacks**

- **Lure flash.** The lure, on a stalk, dims and flares in a rhythm that pulls the fighter's
  eye. The flare is the blinding part. Windup: lure dims in a slow count, then flares. Dodge
  by looking away on the flare, or by coming at it from the side.
- **Photophore lance.** A row of lights along the flank strobe in sequence down the body,
  then fire a bright, coherent beam along the line of the row. Windup: the strobe runs from
  head to tail; the beam's line is the readable. Strong against a fighter who stands in
  the row.
- **Dazzle burst.** The whole body dims (counter-shading) and then lights at once. A flash
  that stuns the whole area. Windup: body dims to near-black, then a flash. Dodge by
  turning from the body.

**Behaviours**

- **Lure hunting.** Stands still on the floor with the lure out, and waits for prey or a
  fighter to come to the light. The player can see the lure as a beacon from a distance.
- **Counter-illumination.** Glows its underside to match the sky, so it cannot be seen from
  below. Hides from a fighter below, and is seen from above.
- **Synchronised flashing.** Flashes in a rhythm for courting, and rivals flash back. A
  pack that flashes in step is a warning or an offer.

**Looks**

1. **Lure on a stalk.** A stalk from the head or crown with a glowing tip. Suits: a Horns
   crown (a horn can carry a lure) or a Tail tip used as a stalk. Does not suit: a Frill
   (too soft to hold a stalk) and a Club.
2. **Photophore row.** A line of lights along the flank. Suits: a long body with segments.
   Does not suit: a short, round body with no flank, and a Shell back that covers the flank.
3. **Head lantern.** A light on the crown or the forehead. Suits: a Crest or Frill crown
   (the lantern sits on the crest). Does not suit: a Horns crown, which has no flat place.
4. **Glowing sucker rings.** Light in the rings of the suckers, which flash when the sucker
   clamps. Suits: a Sucker tip. Does not suit: a Hook or Claw tip.
5. **Counter-lit underside.** An underside that glows to match the sky, which the player can
   see as a pale belly. Suits: a body with an underside, any Plates or Fur hide (the hide
   carries the light, if it is thin). Does not suit: a Shell back with a closed underside.

**What it costs the animal**

- Attention. Light draws predators and rivals as well as prey. A flashing creature is
  easy to find, and this is a fight cost.
- Energy. Every flash is paid for, so a creature that has flashed hard is dimmer for a
  while. The player can see the dim as a sign of spent light.
- A lure is tissue. A lure that is torn or eaten is not regrown in the fight.

---

## 6. Dark (ink, void, gulp)

Analogues: cuttlefish and squid ink (a black cloud that hides the escape), gulper eel (a
jaw that opens far past the size of the head), dark-adapted deep-sea fish (black pigment
that absorbs light), the velvet worm (a sticky slime, not a light trick), hagfish-style
slime that clogs the gills.

**Attacks**

- **Ink cloud.** The mantle contracts and the body darkens, then a black cloud is blown out
  and sits in the air, blocking aim and sight. Windup: the mantle folds and the body goes
  dark. The cloud is a volume the player can see, so the area is the readable.
- **Gulp.** The jaw dilates into a dark void, pulling the light and the nearby fighters in.
  Windup: the jaw unhinges and the dark at the mouth widens. Dodge by stepping out of the
  void's pull, the way a shadow would pull you in.
- **Shade stalk.** It moves inside a patch of its own dark, which stays still while it
  moves. It strikes from the patch. Windup: a pool of dark forms under it and then runs
  ahead; the strike comes from the pool.

**Behaviours**

- **Cave hunting.** Hunts in the dark where its eyes work better than the fighter's. It
  avoids light, and it is hard to spot in a cave.
- **Hiding.** Sits in its ink, or under its dark patch, and waits. A creature in a dark patch
  is only visible when it moves.
- **Gulp feeding.** Eats large prey whole, slowly, with the jaw stretched. The player can
  interrupt a gulp, and the creature must spit out what it has not swallowed.

**Looks**

1. **Ink sac.** A sac under the belly or in the mantle that fills and empties. Suits: a
   body with an underside, or a Shell back with an opening. Does not suit: a closed Shell
   and a Fur hide (ink cannot be released through fur).
2. **Expandable gulp jaw.** A jaw that stretches, with the dark mouth as the tell. Suits:
   a Jaw type that can open wide, or a neck that can stretch. Does not suit: a Claw-jaw and
   a Tail-tip creature with no mouth.
3. **Velvet black hide.** A hide that absorbs light, with a dark pigment in the skin. Suits:
   a Fur or Plates hide (fur holds the dark best). Does not suit: a Sail (a membrane is
   too thin to hold pigment).
4. **Mantle folds.** A dark mantle over the back that folds and contracts for the ink.
   Suits: a Sail or Ridge back. Does not suit: a Shell back (the shell cannot fold).
5. **Light-eating eyes.** Eyes that are pure black with no reflection, and the tell is that
   the eyes take the light. Suits: any head. Does not suit: a head with no eyes (the eyes
   are the tell).

**What it costs the animal**

- Sight. A creature in its own dark cannot see well, so it hunts by sound or by contact.
  A dark creature is slow to see a fighter who is not in its patch.
- The ink is finite. A creature that is out of ink cannot hide, and it shows a flat, paler
  mantle.
- A gulp that is too big costs the creature its stability. A creature mid-gulp is open
  and slow to close, which is the moment to strike.

---

## 7. Blood (bleeding, leech, slime)

Analogues: horned lizard (it squirts blood from the eye sinus at a predator, a real
defence), vampire squid (it releases a cloud of mucus and light particles, not blood, but
the same defensive logic), leeches (attach and feed on blood), the hagfish's slime, the
bloodsucking fly (a sharp proboscis).

**Attacks**

- **Eye squirt.** The eyelid swells and a jet of dark blood is squirted out of the eye
  sinus, a short fan of wet spray that blinds and bleeds. Windup: the eyelid swells, a
  pinkish ring shows around the eye. The spray is readable as a red fan on the floor.
- **Leech lash.** A proboscis comes out of the mouth and latches on, a thin tongue of tissue
  that drains blood as it holds. Windup: the mouth opens and the proboscis appears. A held
  fighter loses blood over time; the player can break the hold, the way a leech is pulled
  off.
- **Bleeding spike.** A limb tip splays, and a red line runs along the tail or the limb, the
  blood that comes out as a spike of clotted blood. Windup: a red line runs along the limb.
  The spike is a short blood-coloured lance. Dodge by leaving its line.

**Behaviours**

- **Blood-meal feeding.** Latches onto a fighter who is already wounded, and drains.
  Feeding is a hold that the player can break.
- **Scent-marking.** Leaves a smear of blood on the ground around its den, which rivals read
  as territory. The smear is a patch the player can avoid.
- **Vein-showing display.** Shows its veins in a courting display. The veins are a bright
  network under the hide, which the player can read as an invitation or a warning.

**Looks**

1. **Eye-sinus gland.** A swollen eye with a pinkish ring. Suits: any head with eyes. Does
   not suit: a head with no eyes, or a Fur hide that covers the eye.
2. **Proboscis.** A thin tube from the mouth, which latches. Suits: a Jaw type that can
   project, or a neck. Does not suit: a Claw-jaw, which cannot project a tube.
3. **Vein network.** A visible network of blood vessels under a thin hide, which shows in the
   display. Suits: a thin hide, or a Plates hide with gaps. Does not suit: a Fur hide, which
   hides the veins, and a Shell.
4. **Bleeding horn.** A horn or crown tip that drips blood in the windup. Suits: a Horns
   crown. Does not suit: a Frill or a Crest.
5. **Mucus webbing.** A web between the limbs or fins, which can be released as a slime
   cloud that carries blood. Suits: a body with fins or limbs that can web. Does not suit: a
   Shell back.

**What it costs the animal**

- Blood is body. Each spray, each leech lash, each spike costs the creature health, and it
  regrows slowly. A creature that has bled heavily is pale, and it is slower to heal.
- A leech-latched creature is also feeding a rival. The leech lash is a trade: the
  creature gains blood from the fighter, and it is held in place while it feeds.
- A bleeding animal leaves a trail. Its blood on the floor is a tell for rivals, and for
  the player, that it has been hurt.

---

## 8. Shadow (decoy, silhouette, false eye)

Analogues: eyespots on butterfly wings and moth wings (false eyes that startle a predator),
the flounder (flattens and lies on the floor), the mimic octopus's decoy display (it pretends
to be a different animal), the cuttlefish's false shadow (a dark patch it can send out), the
hawkmoth's startle display.

**Attacks**

- **Shadow lunge.** A dark patch under the creature separates, rises, and lunges as a second
  body. The real body strikes from behind it. Windup: a dark patch forms under the body and
  lifts. Dodge by reading which of the two is the real one: the decoy is flatter.
- **Eyespot startle.** False eyes on the back or the wing open, and a flash of pale light
  stuns anyone looking at them. Windup: the eyespots widen; the flash is the readable.
- **Flatten and fold.** The body lies flat as a paper sheet, then folds up and strikes from the
  fold. Windup: the body flattens and the fins fold back. The strike comes from the fold,
  which is a tell.

**Behaviours**

- **Decoy hunting.** Looks like another creature to draw prey in, and then strikes.
- **Patch hunting.** Sits in shade, where it is hard to see, and waits.
- **False-display courting.** Shows its eyespots to rivals or mates. The eyespots are a
  warning as much as a courtship.

**Looks**

1. **Eyespots.** False eyes on the back, the wing or the hide. Suits: a Sail or Ridge back
   (the sail is a broad surface), or a wing. Does not suit: a Shell (a shell has no surface
   to paint) and a Fur hide (fur covers the eyespot).
2. **Detachable shadow patch.** A dark patch in the hide that lifts and moves. Suits: a
   Plates hide with gaps, or a flattened underside. Does not suit: a Shell.
3. **Flattened hide edge.** A frill-like edge on the body that can flatten and fold for the
   fold strike. Suits: a Frill crown (the frill is the edge), or a flank. Does not suit: a
   Horns crown and a Club.
4. **Counter-shaded gradient.** A hide that is darker on top and paler on the underside,
   which makes the body look flat. Suits: any hide. Does not suit: a body with an unusual
   underside.
5. **Cloak fins.** Fins that fold and open to make a silhouette. Suits: a Fin tip. Does not
   suit: a Claw or Sting.

**What it costs the animal**

- Stillness. A shadow creature has to stay still to keep its decoy, and it cannot move
  while it is holding the shape. A moving decoy is a clumsy one.
- Shade. A shadow creature works only in shade. In sunlight its decoy is weak, and the
  player sees the patch as a shape with no depth.
- The decoy costs body. Holding a second shape is paid in the body's own reserve, so a
  creature that has spent its shadow is pale and slow.

---

## 9. Shape changing (morph, regrow, mimic)

Analogues: mimic octopus (it copies a lionfish, a flatfish or a sea snake), cuttlefish
(colour and skin texture change in waves), chameleon (colour shifts with mood and light),
stick insect (it becomes a twig), starfish and lizards that regrow a lost part, the puffer
fish (it swells to double its size to block a predator).

**Attacks**

- **Limb morph strike.** A limb reshapes into a weapon the body does not normally have, a
  club or a spear, and strikes with it. Windup: a ripple runs along the limb and its shape
  changes in front of the player. The new shape is the readable: the player sees a club
  where a claw was.
- **Swell.** The body swells to double its size in a wave that starts at the head, which blocks
  a strike and pushes fighters back. Windup: a wave in the skin, starting at the head.
  Dodge by moving before the wave reaches the body, because after it, the body is too big
  to pass.
- **Regrow stroke.** A lost part grows back mid-fight as a weapon, with a stump that bulges
  first. Windup: the stump bulges and a new shape starts to show. The regrowth is slow, so
  the strike is delayed, and the player can wait it out.

**Behaviours**

- **Mimic passing.** Takes the shape of a rival to pass a border or a den. Rivals read it as
  a friend, and the player can read it as a trick if the shape is wrong.
- **Camouflage hunting.** Matches the floor and hides in plain view, then moves when prey
  comes close.
- **Wave courting.** Ripples its colour and shape in a wave for courting. The wave is a
  display that reads as an invitation, and a rival reads it as a warning.

**Looks**

1. **Chromatophore hide.** A hide with colour cells that shift across the body in waves.
   Suits: any hide with a flat surface (a Plates or thin hide). Does not suit: a Fur hide
   (fur hides the cells).
2. **Shape-shifting tail tip.** A tail tip that can change between club, blade, sting and
   plain. Suits: a tail. Does not suit: a body with no tail, which has no tail tip to
   change.
3. **Sheddable limb.** A limb that can be dropped and regrown. Suits: a limb pair, and a
   tail. Does not suit: a Shell back and a body with one limb only.
4. **Extending neck.** A neck that can stretch or shrink, changing the reach. Suits: any
   neck. Does not suit: a Shell back, which has no room for a neck.
5. **Retractable crown.** A crown that folds down or extends, for a display and a strike.
   Suits: a Horns or Crest crown (the horns retract, the crest flattens). Does not suit: a
   Frill, which cannot fold without tearing.

**What it costs the animal**

- Energy. Each shape change is paid for. A creature that has changed often is tired and
  has less reserve for the next change.
- Visible tell. Every change is a ripple first, so the morph's windup is always readable,
  and a creature in the middle of a change is open.
- Shape holds. A held shape costs more than a passing one. A creature that holds a
  weapon shape too long has spent its reserve and slumps back.

---

## Combinations: two schools in one animal (striking)

Each is one creature. The first school named is the one the strike is made from. The second
school shows as a hint on another part.

1. **Anglerfish squid: light and dark.** A lure flares on a stalk, and when the fighter
   looks at it, the mantle folds and an ink cloud goes out from under the flare. The lure is
   the windup for the ink, not for the lure's own flash. Reads as "a light you look at, then
   nothing you can see". Organs: Horns crown with lure, Sail or Ridge mantle folds, an ink
   sac under the belly.
2. **Volcanic burrower: earth and fire.** Stone-crusted forelimbs with seams that glow hot
   in the spade stamp's windup, and a gizzard volley of stones that are hot coals. The
   spade's fissure is also a line of heat for a few seconds after. Organs: Claw-tipped
   forelimbs, a Ridge of crystal that glows, a throat that bulges with hot stones.
3. **Shadow pool: blood and shadow.** A shade decoy that bleeds on strike. The patch lifts
   and lunges like the shadow lunge, but the lunge leaves a red trail and the decoy's edges
   drip. Reads as a dark shape with a wound on it, the wound being the real body. Organs:
   a Plates hide with gaps, a bleeding horn, the decoy's patch.
4. **Pistol bat: water and air.** A snapped claw makes a bubble that flashes and bangs, and
   the snap is followed by a wing-snap gust from the same wing. The windup is the bubble
   stream and the wing lift together. Organs: a Claw tip on the wing-side limb, a wing fan
   with a fringe, gill slits on the neck.
5. **Mimic lure: shape changing and light.** A mimic that copies another animal's lure, so
   the lure's flash comes from the shape the body took, not from its own organ. The morph
   is the windup and the flash is the strike. Organs: a chromatophore hide, a shape-shifting
   tail tip used as a lure stalk, photophores that show along the flank.
6. **Stone mimic: earth and shape changing.** A creature that changes its hide to match the
   stone it sits on, with a crust that grows over the body in a wave. The crust is the
   windup and the spade is the strike. Organs: a crusted hide that can ripple, a Club tail
   that can take a spade's shape, a crystal ridge that grows in the morph.
7. **Smoke bellows: fire and air.** The flank bellows of the belly flash push out a heat
   gust and ember in a cone, and the smoke-tuft crest is pushed flat by the gust. Windup is
   the flank inflation and the crest rising together. Organs: Flank bellows, a Crest crown
   that carries smoke, a throat glow.
8. **Bleeding lantern: blood and light.** Veins under a thin hide glow in the photophore
   pattern, so the animal's blood shows as light. A bleeding creature is brighter, which is
   a tell that it has been hit. Strike is the eye squirt, a red fan lit from inside.
   Organs: a vein network that lights, a photophore row along the flank, an eye-sinus gland.

## Combinations to refuse (and why)

1. **Light and dark as one beam.** A creature that fires a beam of light that eats light.
   The two cancel where they meet, and the windup is a blank. A blank windup cannot be read,
   so the player has no tell. Refuse. Keep light and dark in separate moves, or in the
   combination above, where they follow each other in time.
2. **Fire and water in one body.** A heat organ and a jet organ in the same creature. The
   fire dries the water organs, and the jet cools the fire, so each cancels the other's
   reserve. The body has nothing stable to show. Refuse as one body; a volcanic geyser
   creature can be a hazard instead, placed in the world rather than carried.
3. **Blood that changes its shape.** A creature whose blood can morph. The shape and the
   blood are two state changes at once, and the windup would show both, which reads as
   noise. Refuse. Shape changing can carry a blood-coloured hide, but not a changing blood.
4. **Shadow and light in one organ.** A photophore that is also a shadow: it lights and
   darkens the same patch. The same indicator says two things, and the player cannot tell
   which is coming. Refuse. Keep them on separate parts: the lure is light, the patch is
   shadow.
5. **Earth and air as a flying stone-thrower.** A stone-crusted body with wings. The crust
   is mass, the wings need lightness, and the two cannot share a body without one failing.
   The flight would look like a rock falling. Refuse for flight. A stone-crusted creature
   can glide, which is a different organ set and fits the mass.
6. **Three schools in one animal.** A creature with earth, fire and light, all visible at
   once. Each school takes a part and an indicator, and three indicators in one body cannot
   each be read. Refuse. Two per animal is the ceiling; a third school shows as a hint,
   not as a full organ.

## Notes for the owner

- The strongest pattern in this menu is that each school's tell is a different *kind* of
  organ: earth is a crust and a club, air is a membrane and a sac, fire is a chamber and a
  belly, water is a claw and a jet, light is a lure and a row, dark is a sac and a patch,
  blood is a gland and a vein, shadow is a decoy and an eyespot, and shape changing is a
  ripple. The player can name the school from the silhouette before the attack lands.
- The "does not suit" column is what makes a genome roll produce varied creatures. Most of
  the looks above are gated on a genome part, so a Shell-backed creature gets fewer schools
  and a Sail-backed creature gets others. That is the point.
- Nothing here is tuned. The windup timings, the cost numbers and the reach of each attack
  are for the Oven to decide later; the doc says only what each one should look like and
  what it should cost in the body.
- Not yet checked against the existing monster design rules (`docs/design/monster-design.md`)
  or the bestiary; a read of those is the next step before any of this is built.

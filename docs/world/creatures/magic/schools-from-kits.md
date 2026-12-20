# The schools of magic, as the class kits state them

Factual ground for the owner's ask of 2026-12-19: put the creatures' magic into body
planning -- blood, light, dark, elemental, shadow, shape changing -- as attacks and
behaviours, with a visible structure that tells what kind of strike is coming, and variety
in the indicator for each school. This file is **research, not design**: what the kits say,
what the game draws, what the C3 gene does. Nothing here is decided.

**References.** `file:line`, paths under `docs/design/` unless they start `crates/` or
`docs/world/`. Abbreviations: **E2** `elementalist-v2.md`, **EK** `kits/elementalist.md`,
**BV** `blood-mage.md`, **BK** `kits/blood-mage.md`, **SV2** `shadow-reaver-v2.md`, **SK**
`kits/shadow-reaver.md`, **DV2** `dual-mage-v2.md`, **DM** `dual-mage.md`, **DK**
`kits/dual-mage.md`, **CK** `kits/champion.md`, **ORG** `crates/sim/src/breed/organ.rs`,
**MAIN** `crates/game/src/main.rs`.

## 0. The short version

- The kits cut magic into **seven** schools along the classes' own seams: **stone, fire, air**
  (the Elementalist, one class and three elements that already combine), **blood** (Blood
  mage), **shadow** (Shadow Reaver), **light** and **dark** (the Dual mage, one class, two
  forces that are always paired).
- **Water is not in any kit.** Ice exists once, as an archived Ice blast the build never
  made (EK:651, EK:951). See section 6.
- **Shape changing is not a school the kits define.** The only thing in the class docs is
  the Champion's weapon, drawn as gold liquid that runs into a sword, hammer or spear
  (CK:450-454). Nothing says what a *creature's* shape change would do. See section 6.
- The C3 magic gene (ORG) already has **seven kinds, exactly these seven** (`Magic::Stone,
  Air, Fire, Blood, Shadow, Light, Dark`, ORG:32-49). Its expressions are small, and **the
  game crate draws none of them** (section 4).
- Three schools wear **violet** in the game today (Dual dark, the Reaver's shadow, Blood
  essence). That is the main look collision to resolve (section 3).

## 1. The schools and their rules

### 1.1 Stone (Elementalist, earth)

Earth is the base the other two build on: "**Earth is always equipped** -- it is what
generates structures. A second element slots alongside it." (EK:416-417).

- **Cost.** A slot, not health or mana. "**Cap of three on the field.** Spawning a fourth
  collapses the oldest. That cap is the resource -- structures are spent by being consumed in
  combos, and hoarding them costs you new ones." (EK:320-322). Structures "have no clock"
  (EK:325-326). The held forms cost *time and distance*: "She crawls while she holds ... and
  she cannot jump or dodge." (E2:78-79); "every tenth of a second of charge costs about seven
  tenths of a metre of the gap" (E2:12-14).
- **Leaves in the world.** Stones: "They are solid, and they move. A stone stops whoever walks
  into it, holds up whoever stands on it, and is pushed by whatever arrives where it already
  is" (EK:329-331); "they **climb out of the floor** over about a quarter second, because they
  are earth" (EK:324-325). Plus **rough terrain**: "A patch of broken ground that slows
  whoever crosses it. Fissure's scar leaves it; so does the break-through." (E2:64-66), four
  seconds (EK:554-555). Standing on them is the point: "Terrain you cannot get on top of is
  only cover." (EK:336).
- **Telegraph.** Quake is the model: "shakes through a slow, visible wind-up: anyone *moving*
  through it staggers, anyone standing still is fine. Then it erupts ... and leaves a stone
  at its centre." (E2:116-118). "The telegraph is the point" (EK:562). Fissure "**churns and
  does not erupt**" while held (E2:97-98), then a crack races out. Raise: stones "climb out of
  the floor".
- **What answers it.** Standing still in the Quake patch (EK:568-569). Leaving a Fissure's
  reach, or a stone in the lane (E2:92-93). Stones are "**Contested, not owned.** Enemies can
  use them as cover, destroy them, and displace them" (EK:398-399) -- and "earth builds the
  field and fire decides who may use it" (E2:61-62).
- **Aim rule that matters for a creature:** "No structure is ground: the ray goes through the
  Elementalist's stones" (CLAUDE.md, aiming table). A creature's slab must not move where
  the next one lands.

### 1.2 Fire (Elementalist)

- **Cost.** Time (the Strike's hold, above); Cinder spray is "backup fire" with no slot
  (E2:166). Fire pillar "does not require a structure" (EK:584-585).
- **Leaves in the world.** The pillar "stands long after her recovery frames are over"
  (EK:581-582); Cinder spray "In the air it leaves a hanging cloud of sparks a couple of metres
  across for a couple of seconds; on the floor it leaves a low burning patch." (E2:157-159).
  The only effect in the game "with no foot on the ground" (`EffectKind::Embers`,
  `crates/sim/src/effects.rs`). Fire ring: "a ring of fire races outward ... brief" (E2:147-149).
- **Telegraph.** "The fire gathers in her hands, brighter and tighter the longer she holds,
  visible across the arena." (E2:83-84). "The opponent sees *that* she is charging and how far
  it reaches, not where it lands." (E2:90-91). A thrown ember "**bursts at a fixed distance
  along the crosshair**" -- "a firework rather than a shot" (E2:156-158).
- **Answers.** "close and hit her while she crawls, leave the range, or put a stone in the
  lane" (E2:91-92). Wet footing is the creature candidate's counter (candidates.md MG-02).
- **Interacts.** The lit stone (section 2). Magma (Flame spitter, EK:644-646) is archive-only.

### 1.3 Air (Elementalist)

- **Cost.** A cast, "at the cost of a cast rather than a slot" (E2:136-137). Air has no
  resource of its own.
- **Leaves.** Almost nothing: "Nothing lifts." (E2:171). Updraft is "a column of air about two
  body widths across, centred on her" that "blows for its life" (E2:128-129,
  `EffectKind::Updraft`); the Air ball is "a ball ... that **shrinks at a steady rate**"
  (EK:57-61); Downdraft's landing leaves "a ring of air ... shoves everyone nearby away a body
  width or two, no damage" (E2:142-144).
- **Telegraph.** "The air gathers for a medium wind-up -- dust rising in the footprint -- then
  one hard gust." (E2:133-134). The Air ball is held and "grows, visibly" (EK:58-59).
- **Answers.** Leave the footprint (a body "lifted beside her has one dodge and no guard",
  E2:137-138). The push has no damage of its own; fire is what makes it bite (below).
- **Interacts.** "**Gale** ... **pushes stones** it passes" (E2:172-174); through fire it is
  fire (section 2).

### 1.4 Blood (Blood mage)

- **Cost.** Her own health. "Every cast is a cut she makes in herself" (BV:10-11); health she
  loses "turns **grey**: a segment of the bar that is no longer hers but can still be
  reclaimed" (BV:56-58); it "**fades** on its own, slowly, at a fixed rate" (BV:59-60). "**A cut
  can never kill her.**" (BV:84). Built kit, 2026-11-06: the scythe is free and "only the spike
  costs (5%)" (BK:133); on bare ground "she pays the whole price in her own blood" (BK:134).
  Risk and reward are one: "The more grey she carries, the stronger she is." (BV:61), and the
  blade "is drawn at the length it hits at" (BV:66-67).
- **Leaves in the world.** **Pools of the *other's* blood**: "Every hit she lands spills the
  target." "The pool's **size is the damage dealt**" (BV:96-99). "**Pools drain at a fixed
  rate**" (BV:101); "**They merge.**" (BV:106); "**Cap of four**" (BV:108); "**They are
  effects, not structures**" (BV:111). "**Her own blood never pools.**" (BV:118). "**The
  creature bleeds too.** A Ridgeback on its side makes the largest pool in the game" (BV:114-115).
  The built kit adds a ground and a plant: the spike "stands as a plant (`class::Garden`,
  three at once)" (BK:226-227), "Every stain is one kind ... crimson gone to violet and lit from
  inside" (BK:485-489), thralls and hearts (BK:399-411), and "**the world bleeds**" -- a bite in
  a wall or floor spills there (BK:182-183, 241-246).
- **Telegraph.** The spike: "the cast is the telegraph and a placement the other player cannot
  see coming is a trap rather than a decision" (BV:236-238); "the spike takes long enough to
  be seen coming" is a test (BK:499). Reap: "Slow enough to read and punish" (BV:184-185).
  Her blade is longer when she is more open (BV:62-68), readable by both players.
- **What answers it.** "**Counterplay.** Do not stand in blood. Keep moving, so the pools she
  makes are small and far apart and gone before she can use them. Punish her while she is
  grey: a Blood mage with a long blade is a Blood mage with a short bar" (BV:280-283). Plants are broken only by her own scythe (BK:228-229).
- **Interacts.** Pools are a heal, a door and a weapon: "A pool is a heal or a door" (BV:49-50).
  Guarded, the head "glances off" (BK:181). A creature on its side takes x1.4 (BV:137-138).

### 1.5 Shadow (Shadow Reaver)

- **Cost.** A body, not a bar: "A second body that is never away. It is at your shoulder, or it
  is out on the field." (SK:65-66). Sending it trades the small bonus of holding it "for reach
  and for the tally" (SK:109-110). The price of the dash is the shadow's rest: "nothing on
  right click sends it until then" (SK:16-18). The class is "glass" (SV2:102-107). Sending it
  is the cost; nothing is spent from a bar.
- **Leaves in the world.** The shadow itself, standing out there ("Waiting", SK:78); on the
  victim, **marks**: "**Every hit the shadow lands from the field puts a mark on the target.**"
  (SV2:64-65), "drawn **on the victim**, as pips both players can read" (SV2:70-71), fading one
  at a time (SV2:68-69). The lotus: "Twelve blades erupt from the shadow along curving paths,
  hang open, and then chase it home" (SK:282-283).
- **Telegraph.** The shadow is a standing, visible second body; "They hang at full extension
  for about two thirds of a second. That is the window a victim has to leave." (SK:294-295).
  The marks are the tell for the burst: "a fighter watching his own marks climb knows what is
  coming and where from." (SV2:71-72).
- **What answers it.** "The copy is blocked, ducked and spaced by exactly the rules your own
  swing is. It cannot be parried" (SK:119-121). The marks "fade ... so a target who gets away
  from the shadow slowly cleans himself" (SV2:68-69). The arrival crossing is invulnerable
  (SV2:11-13), so the answer is before it, not during.
- **Interacts.** The shadow *copies her swings* "from wherever it is standing" (SK:101-102),
  turned to "the nearest body inside the move's reach" (SK:112-114); "Only the dash opens
  the window" (SV2:91-93; later superseded to any hit, SV2:23-26 note). The Guillotine lotus
  "erupts *at* it" (SK:123-125).

### 1.6 Light and dark (Dual mage)

One class, two forces, **always paired by construction**: "**Dark** and **Light**, each from
empty to full, side by side." (DV2:44-45); "Two beings that would each kill her alone, and she
is what keeps them apart." (DV2:18-19).

- **Cost.** Her own health, as a function of the gap: "The burn. Health drains at a rate that
  grows with the same excess, capped, and never past one health." (DV2:56-57). Both bars fall
  on their own: "Calm. Both bars fall slowly on their own, always." (DV2:58-59). A major
  "spends the whole of its bar" (DK:113; DM:121).
- **Leaves in the world.** **Light:** sigils: "The Smite, the Descent, Sanctuary and
  Judgement's field write consecrated ground ... Standing in her own she is **warded** ...
  Anybody else standing in one burns" (DK:290-294); Judgement's "wide low-damage **field**"
  (DK:801-803). **Dark:** a curse on the body: "Drawn as dark motes circling the body, one per
  stack" (DK:281-282); a root, "hands out of the floor" (DK:299-300); a tether that "**holds
  on**" and drains (`EffectKind::Tether`, `crates/sim/src/effects.rs`). The curse and purge
  were taken off her clicks in 2026-11-04 (DK:134-136), so treat them as the kit's first
  statement, not its last.
- **The two are different in kind, not colour.** "**The dark auto drags whoever it catches a
  short way toward her and returns a trickle of health. The light auto shoves**" (DM:332-333).
  Lance: "light bursts at the far end of the line, dark tethers what it hits" (DM:323-325).
  Eclipse (dark): "Heals a fraction of the damage dealt." (DK:819-820).
- **Telegraph.** Everything comes "from behind her, through where she stands, at what she is
  looking at" (DK:99-100), light off her right shoulder, dark off her left (DK:102-103). Which
  force is carried "is a thing the player sets deliberately and can read off her own
  animation" (DM:304-306). The two bars are two wings, "dark on the left and light on the
  right" (DV2:113-117; DK:443-447).
- **What answers it.** Dark drain needs her to stay close: the tether parts "the moment the two
  of them get further apart than `tuning::tether_leash`" (`crates/sim/src/effects.rs`, Tether).
  A light burst "is a thing you aim **past** somebody" (same file, `LanceBurst`). The sigils
  are avoided by standing outside the radius, drawn "at exactly the radius that burns"
  (MAIN:6674-6678 comment).
- **Interacts.** The struggle: "Outside it, **the higher bar rises and the lower falls**"
  (DV2:53-55). Both at once: the chord "**Annihilation**" (DK:112). Light on dark: the purge
  (section 2). Lightning is the Dual mage's: the storm chains "on the body nearest it and on to
  the next (`aim::chain_next`)" (DK:109).

### 1.7 Shape changing (Champion): what exists

Exactly one thing: the **weapon**. "One weapon, shape-shifting (2026-10-13). The class was
always meant to have *one* weapon that changes shape ... a golden, mercurial liquid that coils
up her right arm between moves and, in the middle of a move, runs into the shape of whichever
weapon threw it. Nothing about play changed" (CK:450-454). Three shapes, "unlike the other two
at a glance" (CK:460-463): sword (medium), hammer (short, top-heavy), spear (longest) (CK:465-471),
"All three are the same gold" (CK:473-474). Timing: five frames in (CK:479-486), "keeps its
shape for three seconds" then "melts back slowly" (CK:488-493). Mechanically it is the **form
swap**: "Let the form change during a move's active frames, changing the move's tail"
(champion.md:92), "shape answers *where can I reach*" (champion.md:63-70). It has no cost, leaves
nothing in the world, has no counter beyond reading the silhouette. It is a different kind of
thing from the other six: a body changing, not an effect placed.

## 2. Cross-school interactions the kits define

| Pair | Rule (quoted) | Ref |
| --- | --- | --- |
| fire + stone | "**Fire on a stone lights it.** ... A lit stone glows at the seams for a while, burns whoever stands on it, and **bursts into burning debris when anyone shoves or breaks it**" | E2:58-62 |
| fire + stone, every contact | "Every fire she makes lights every stone it touches, for as long as they touch" (pillar, tornado, embers, carpet, ring) | EK:126-132 |
| fire + air | "Air shots through it ignite. An Air bolt comes out as fire ... A Gale comes out burning, a firestorm disc that leaves embers" ; "A Gale or an Air bolt flown through fire is drawn in the fire material and deals double" | E2:162-164; EK:177-178 |
| air + stone | "**Gale** ... **pushes stones** it passes ... so a Gale shoving a lit stone into somebody is the class's air combo, built from three things she placed" | E2:171-174 |
| air + fire (landing) | "Into any fire area ... the fire goes out and a ring of fire races outward from her ... a lingering area concentrated into one instant" | E2:146-149 |
| air + stone (landing) | "A lofted stone in the column comes down as a meteor; a grounded one is pressed into the floor and leaves rough terrain" | E2:151-152 |
| stone + stone | Fissure's scar and break-through leave rough terrain, "the setup the Strike wants" | E2:64-66, 103-105 |
| stone + body | "break through": the stone "**breaks down** as she passes ... and where it stood is rough terrain"; a lit one "leaves burning ground instead" | E2:179-183 |
| light + dark (bars) | "Outside it, **the higher bar rises and the lower falls**"; "That is the hill" | DV2:52-55 |
| light + dark (cast) | "A cast raises the bar of the force she is *carrying* by more"; both forces goaded alike by the chord | DV2:47-50; DK:124-125 |
| light on dark | "A light spell that lands on a curse sets every stack off at once" (purge) | DK:284-288 |
| dark + root | Dual chain "**binds** the first body (the Grasp's root)" | DK:111 |
| blood + creature | "The creature bleeds too ... a pool under a toppled creature is a door onto its back" | BV:114-117 |
| blood + world | "Whatever she cuts bleeds -- a fighter, a creature, the floor -- and where blood falls something grows" | BK:143-144 |
| blood + stone (explicitly none) | a plant is "in the stones' field in her slots -- solid, a foothold ... but **never written back from it**, so nothing kicks, lights, shoves or breaks one but her scythe" | BK:227-229 |
| shadow + shadow | The shadow copies her swing from where it stands; "Every hit the shadow lands from the field puts a mark" | SK:101-102; SV2:64-65 |
| blood + pool + blink | "Dodge with the crosshair on a pool and she is *there*" -- **cut 2026-11-04**: "The teleport to a stain is cut"; shift now swims on her ground | BV:44, BK:159 |

**What no kit defines:** any pairing across classes (fire with blood, shadow with light, air with
dark). The only mixing the kits specify is **inside** the Elementalist (stone, fire, air) and
**inside** the Dual mage (light, dark). Blood and shadow are each self-contained; Blood goes out
of its way to avoid touching stones (BK:227-229). Any cross-school combination for creatures
is therefore new design, not derivation.

## 3. What each school's tell looks like in the game today

All from the player effects drawn in `MAIN` (`effect_piece`, MAIN:6117) and the materials
built at MAIN:3039-3222.

| School | Shape | Colour and material | Where |
| --- | --- | --- | --- |
| **Stone** | low slabs and column "rubble", a shivering disc for Quake, a row of slabs for rough terrain | grey (0.62, 0.60, 0.56), "the stones' own material, so rough terrain reads as earth rather than as an effect" | MAIN:5948-5950, 6245-6252, 6294, 3172 |
| **Lit stone** | the same rock "glowing at the seams ... Bright enough to read as a stove from across the arena" | emissive ember texture (`fx::ember_texture`) | MAIN:3183-3190 |
| **Fire** | a flame column (two volumes), a ball for embers, a ring of fire pieces | orange, emissive (2.0, 0.75, 0.15), flowing flame texture | MAIN:6122, 6305-6310, 3046-3056 |
| **Air** | a translucent whirl column, a flat disc for the ring, a ball for the air ball | pale blue-white (0.88, 0.94, 1.0) a=0.6, "barely-there"; `wind_skin` swaps to fire when lit | MAIN:5913-5915, 5990-5992, 3214 |
| **Blood** | a pool as "a shadowy figure the size the hit test reads", a standing flame of essence, a heart, translucent thralls, a thorn plant | crimson (0.55, 0.05, 0.12), glossy; essence "crimson gone toward violet, lit from inside" (0.42, 0.05, 0.34) | MAIN:6640, 3058-3112 |
| **Shadow** | flat spinning shuriken discs with a streak; whirl and burst pieces | "dark violet steel", trail `SHADOW_TINT` (0.48, 0.40, 0.90), near-black `Shade` lit just enough | MAIN:6817-6840, 6851, 3085-3091 |
| **Light** | a ball ("star" mesh), a thin disc ring with eight turning orbs for a sigil, a disc for Judgement | near-white, hot, emissive (5.0, 4.4, 6.4); trail tint cream (1.0, 0.95, 0.80); wing light (1.0, 0.95, 0.78) | MAIN:6230, 6468-6485, 6678, 3127, 6854 |
| **Dark** | a chain of beads for the tether, dark plates and hoops | deep violet (0.16, 0.06, 0.26) a=0.92, barely lit emissive (0.55, 0.12, 0.95); wing dark (0.38, 0.14, 0.62) | MAIN:6628-6633, 3161, 3151 |
| **Shape (Champion)** | liquid coil to sword, hammer or spear silhouette | gold "Gilt", (1.0, 0.86, 0.45) | CK:450-493; MAIN:3205-3213 |

Observations that bear on "a monster's look should rhyme with the class's":

1. **Violet is spent three times**: Dual dark (deep violet), the Reaver (violet steel and tint),
   Blood essence (crimson to violet). A creature's shadow, dark and blood organs will be
   confused by colour alone; shape and motion have to carry the difference. The Dual mage
   already knows this and says so: its two forces are "the only pair of skins in the game that
   exist to be told apart from each other rather than from the floor" (MAIN:5932-5934).
2. **Light is near-white and cream; the Champion's gold and the sun-disk are close to it.** A
   light creature will want a hue the player's light does not use, or a different shape.
3. **The elementals are told apart by shape and texture, not just colour**: stone is a hard
   slab, fire a flowing texture, air a pale whorl. That is the existing precedent for variety
   inside one school.
4. **Shape already splits within a school.** Blood alone has a pool (flat), a spike plant
   (tall), a heart (round, beating), a thrall (a figure), a head and chain; fire has a column,
   a ball and a ring. The owner's "variety, not the same indicator for earth everywhere" is
   already how the player's own effects work.
5. **A creature's indicator should tell the part and the kind**: the player's own tells are an
   effect on the floor (Quake patch, Fissure line, rough beads) *and* a body pose (gathering
   in the hands, E2:83). The C3 gene has the body pose and the cue, not the floor effect.

## 4. What the creature magic gene does today

`Organ::magic` (ORG:72, C3), cut at `docs/world/creatures/generator/cut-round-1.md:49`: "A kind
(elemental, blood, shadow, light, dark, transformation) plus the organ that shows it an animal's
way ... built from effects the classes already use". The module doc is explicit about two
omissions: "The Champion and the Bulwark have none, so there is no kind for them; and the cut's
'transformation' has no class behind it, so it is not a kind (a creature that changes when it
is hurt is metamorphosis, which the cut kept for a later round)." (ORG:19-23; cut-round-1.md:63).
The owner's standing rule it follows: "the animals need to follow the same rules as the players"
(`docs/world/lead-brief.md:88-92`).

Each kind is one `Conjure` move (the organ part `gland.<kind>`) built by
`build.rs:2534-2536`, reach by `build/organs.rs:20-31`, delivery by `strike.rs:1072-1110`, damage
by `build.rs:2430-2437`, brain by `brain.rs:418-440`. Example creatures exist as
`archetypes.rs:1034-1046` (SLABBER, GUSTER, EMBERER, BLEEDER, SHADE, FLASHER, DRINKER). **Of the 66
entries in `bred::TABLE` three carry magic: a Shadow with a glow (`bred.rs:91`) and two Stone
(`bred.rs:1516`, `:1591`); 63 are `Magic::None`.**

| Kind | Gland does (`ORG:expression`) | Rule it cites | Stub (what is not real) | Mechanics |
| --- | --- | --- | --- | --- |
| **Stone** | floor ahead churns through the windup, then a slab comes up and hits what stands on it (ORG:112-117) | E2 Quake: "shakes through a slow, visible wind-up ... then it erupts ... and leaves a stone at its centre" | "the stone left standing: the world has no structure a creature raises" | `Delivery::Area`, a ground-targeted hit sphere at `slab_at` (strike.rs:1084, 2141); `CastCue` carries the floor spot (actor.rs:616-633) |
| **Air** | a gust round the body, wide, a rap (ORG:118-123) | "Gale -- more knockback; pushes stones" | "the push: a hit here carries no knockback" | `Delivery::Area(conjure_burst)`; damage /3 (build.rs:2437) |
| **Fire** | cinders thrown along the floor, a short spray (ORG:124-129) | "M -- Cinder spray"; "Fire on a stone lights it" | "the burning: nothing here takes fire" | `Delivery::Thrown`; also marks the creature as one that "heats" (habitat.rs:347) |
| **Blood** | a spray that spills the other, the creature takes some back (ORG:130-135) | BV:"Every cast is a cut ... every hit spills the other fighter onto the floor"; "the only heal in the class" | "the pool and the healing: the world owns health, so only the share is named" | `Delivery::Thrown`; `blood_heal(dealt)` via `tuning::breed_blood_heal` (ORG:249-254) |
| **Shadow** | clouds its outline and is a few metres on, in a line, short of a solid (ORG:136-141) | SV2 identity: "she crosses the gap in one invulnerable line, arrives at the shadow" | "the invulnerable frames: nothing here makes a body untouchable" | damage 0, the creature blinks (`step_in`, actor.rs:639-660), chosen by the brain when a gap is far (brain.rs:418-430); `Cue::Veil` |
| **Light** | a flash of light-scale: lights the place round it, blinds eyes made for the dark (ORG:142-147) | DM "Dark and Light, each from empty to full" -- the light being | none | `Delivery::Area(conjure_burst)`; `Lamp` and `Lit` (ORG:196-235); `senses.rs` blinds dark-sighted eyes (senses.rs:197) |
| **Dark** | an eye that drinks the light round it, dimming the place (ORG:148-153) | same line; "the dark auto raises Dark" | none | damage 0; always-open `Lamp{drinks:true}`, wider through the cast (actor.rs:562-590); opens when something is near (brain.rs:432-438) |

**Honest readings of that table**, because the "none" stubs hide two weak links.
- **Light and dark cite the Dual mage's *bars*, not an effect.** The kit contains no "lights the
  place" or "drinks the light" rule. What the Dual kit's light and dark *do* is shove, burn
  ground, tether, drain and curse (section 1.6). The creature version is the owner's
  light-and-dark pairing (backlog item 6, lines 52-55) applied to a creature's glow. It is a
  reasonable invention, but it is not the class's rule, and the kit's own verbs (pull, root,
  ward, burn, tether) are unused by creatures.
- **The "indicator structure" the owner asks for is only partly present.** The body has a part
  named `gland.<kind>` (ORG:93-95) and the `Conjure` pose "swells" it, but the *game crate does
  not draw any of it*: I found no caller of `Actor::cast()` or `Actor::lamps()` outside tests
  (`sim/tests/breed.rs:2854-2867`), and no `gland`, `CastCue` or `Magic::` in `crates/game`,
  `crates/view` or `crates/play`. So the stone's floor churn, the gust ring and the lamps exist as
  sim data with no picture. The only drawn tell is the part's own pose.
- **Only one tell shape per kind exists, and it is a body pose** (`swell`, `lift`, `neck_pitch`;
  strike.rs:1072-1110). The player's equivalents also leave a thing on the floor (rough beads,
  pools, sigils, marks); the creature's cast leaves nothing.

## 5. (Folded into sections 1 and 4.)

Cost, residue, tell and answer for every school are the four bullets in section 1; what the gene
does with each is the table in section 4.

## 6. Gaps

1. **Water.** Not in any kit. EK:416-418 lists "ice, air, and lightning" as "the specialisation
   axis for later", and an **Ice blast** is written in the archived kit ("A quick cone.
   Structures caught in it are knocked forward", EK:651-656) but is "unbuilt" (EK:951) and not
   in v2's input table (E2:36-48). Water exists in the *world* (`Place::water`; swimmers; Blood
   mage's "swim" on her own ground, BK:159) but as terrain, not as magic. Creature candidates
   exist and were not kept: frost-gland (MG-03), pool-pulse (MG-12), rain-maker (OT-23),
   ice-chiller (OT-24) (`docs/world/creatures/generator/candidates.md:149, :158, :142, :143`). If the owner wants water as a school it has **no class rules to inherit**;
   the nearest are earth (a floor effect), air (a push) and Blood's pool (a floor disc that
   drains).
2. **Lightning.** Elementalist "later" axis (EK:417); the Dual mage's storm already uses it
   (DK:109). Not named by the owner, but it lives under *dark* in the kit, not under the
   elementals.
3. **Shape changing.** Defined only as the Champion's weapon (section 1.7), and the Champion has
   no creature gene (ORG:19-21). Nothing says what a creature's form change costs, tells,
   leaves, or what answers it. Existing material: the morph in `world.md:150-156` is a
   *companion that grows when fed*, not magic; metamorphosis was "kept for a later round"
   (cut-round-1.md:63; candidates.md LS-07, MG-09 transform-skin, MG-10 transform-limb at
   :155-156); backlog item 6 only says "trees, maybe some stones ... can change shape to match
   the champion's shape shifting" (`docs/world/backlog.md:55-56`). The Champion's own *form
   swap* (hammer, sword, spear changing the move's reach and tail mid-move, champion.md:92-105)
   is the only mechanic with a creature-shaped reading: a part whose silhouette and reach swap
   mid-strike.
4. **Light and dark as creature magic.** The kit gives them *verbs* (shove/burn/ward versus
   drag/drain/tether/curse); the gene gives them *ambient light*. The kit has no
   place-lighting rule. The owner's "light and dark always come paired" is a world rule from
   backlog item 6 and is not a class rule, though the Dual mage's paired bars are the
   nearest.
5. **"Like magnetism" (backlog item 6, lines 43-58)** has no kit and no code: "You can
   magickize natural elements, then they'll stay that way for a while and slowly lose their
   magickization over time ... some rocks that are completely solid midair, and some that are
   kind of like a mostly deflated balloon". It is the owner's rule for the *world*; the nearest
   kit mechanics are a stone that stands without a clock (EK:325-326), an Air ball that shrinks
   at a steady rate (EK:60) and Blood pools draining at a fixed rate (BV:101). "Blood and
   shadow magic seem inherently animal to me, so maybe they don't appear in nature" (backlog
   :56-58) is consistent with both being bodies in the kits (blood is the other's body's,
   shadow is a second body).
6. **Combining schools in one creature.** The owner wants mix-and-match "not unlike how they
   can mix and match attack patterns". `Organ::magic` is **one** `Magic` (ORG:72); the move list
   gets one `Conjure` (build.rs:2534-2536). Nothing in code combines two. The kits' combos
   (section 2) exist only within the Elementalist and the Dual mage.
7. **Per-school indicator variety.** Each kind has one gland and one pose. The kits show how
   much variety a single school actually has on the player's side (blood has five distinct
   shapes, section 3, point 4), and the Elementalist's three elements share a *mechanic*
   (Raise, Strike, Updraft) rather than a shared indicator. There is no creature-side
   catalogue of indicator shapes per school yet.
8. **Colour.** Violet is used by three schools (section 3, point 1).
9. **The cost column is class-specific and does not transfer.** Stone's slot cap, Blood's
   grey and Dual's bars are the player's resources; a creature has none of them
   (ORG:129-135 notes "the world owns health"). What carries over is the *tell*, the *residue*
   and the *answer*, which is where this file's quotes are most useful.

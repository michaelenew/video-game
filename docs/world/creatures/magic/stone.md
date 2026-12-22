# Stone magic, end to end (the first school built)

`design.md` section 2.1 said what a stone animal does. This is what was built, what the game
draws, what was found on the way, and what is stubbed. Code: `crates/sim/src/breed/stone.rs`
(attacks, cues, hits), `crates/sim/src/breed/world.rs` (`stone_cue`, `Shiver`),
`crates/sim/src/state/bred.rs` (the exchange), `crates/view/src/wild.rs` (`stone_marks`),
`crates/game/src/wild.rs` and `crates/game/src/beast.rs` (the picture),
`crates/look/src/magic.rs` (the colour). Tests: `crates/sim/tests/stone.rs`.

## 1. What the creatures did before

**In the world, a stone creature used its stone move rarely, and it was the same move for every
look.** A creature's one conjured move (`MoveKind::Conjure`, gland swollen, floor ahead churns,
a slab at `strike::slab_at`) was in the kit and the brain weighed it, but:

- the brain only offered it when the target stood in the band the *unaimed* move was measured
  over (`verdict::Reading::near .. beyond`, e.g. 8.5 to 11.8 m for the row-20 huge one), when the
  slab in fact comes up wherever it is aimed up to its reach. Nine baked stone kinds, a fighter
  standing 8 m off for 1800 frames: **before, one kind cast it once and eight never did**; after
  the band was fixed, one cast it six times, one once, and seven never did (they chose their bite,
  spit, rush or curl, or are prey that runs from a fighter, or are small flockers that do not
  hunt). Fixed in `brain.rs`: a stone Conjure is offered from nought to its reach plus its mark.
  How often a stone creature then stamps, cracks or hurls is its row's temper, not this work's.
- it was the same slab whatever the body wore (ridge, plates, forelimb alike).
- **the game drew none of it**: nothing outside tests called `Actor::cast()`; the floor markers
  were the species' (`Monster::telegraph`) and the bred creatures were boxes tinted by row.
- hits did register in the world's frame (`Pool::step` -> `Blow` -> `trade_with_the_bred` ->
  `apply_hit`), for every move including this one; a fighter's melee, effects and shots land on
  the bodies as balls (`bred_swung_at`, `bred_reached`). `tests/stone.rs` fights it both ways.

## 2. The three attacks, by look

A look brings its attack (`stone::Attack::of_look`):

| Look (`look.stone.*`) | Attack | Class rule it copies |
| --- | --- | --- |
| dorsal ridge, shoulder plates, tail club | **Stamp** | Quake |
| burrowing spades | **Crack** | Fissure |
| crusted forelimb | **Hurl** | a thrown thing (the Elementalist's slab in a hand) |

**What the body wears picks the attack, not the gene that says stone**: the indicators
(`organ::indicators`, up to two stone looks, the primary's and a second), each one's attack,
the same attack once. A body whose stone has no school written on it (older rows) has the stamp,
which is what every stone creature did.

**Two stone looks with different attacks: it picks by range.** Stamp is the near one, crack the
middle, hurl the far (`Attack::rank`). A body with two uses the nearer when the target it aimed
at is within `stone.near` (half) of its reach, the farther beyond that (`stone::pick`). The
distance is what the brain already stores in the record (`Live::dist`), so the choice costs no
state. Today's table: the Underfall has stamp-only kinds (ridge, plates) and hurl+stamp kinds
(forelimb and ridge); the Great Wood has a crack+stamp kind (ridge and spades). **No Underfall kind
wears spades or a tail club**, so the crack is checked in the world on the Wood's kind and, for the
club, at the actor on a body made to wear it.

### Stamp (Quake)

- **Body:** the ridge (or plates, or tail club) swells and its seams warm from grey to ember
  through the windup (`look::magic::stone_tell`); the body hunches over the gland as the
  conjure always did.
- **Ground:** a disc (`stone.disc`, 2.5 times the eruption's width) shivers for the whole windup
  with the eruption's own disc inside it, red once it is out.
- **Answer, as Quake:** anyone *moving* on the disc staggers, once, harmlessly (the Quake's own
  stagger and still-speed knobs, `elementalist.quake.*`); anyone standing still is fine. The
  slab comes up at the centre only, so step out or stand still away from the centre.
- **Adjusted from the design:** the disc is centred where the slab comes up (its reach ahead, or
  where it was aimed), not under the creature's own feet, because a slab under its own body hits
  nothing and a stamp is a thing it does *at* you. A tail club slams where the creature faces, not
  behind it: the club is what swells, the target is the same (no turning round).

### Crack (Fissure)

- **Body:** the spades' seams warm and swell as above.
- **Ground:** the **whole line is on the floor from the first frame** of the windup, pointing at
  where it was aimed, so the direction is the second tell (ideas A), with a fill that runs along
  it through the windup. It breaks along its length through the strike frames.
- **Answer:** leave the line (it is `stone.crack_width` of the eruption's radius to either side,
  about a metre across) -- or jump it: it is low (`strike::SHOCK_HEIGHT`).
- **Stub, honestly:** the rough ground a crack leaves (design 2.1, E2:64-66). The effects pool
  has `EffectKind::Rough` and `effects_reach` already admits an owner past the players, but a
  creature-owned effect needs the pool's slot, the move table and the `pvp()` gate thought
  through (a hunt is not a PvP match); not built, no World bytes spent.

### Hurl (a thrown slab)

- **Body:** the crusted limb swells and warms, and a slab is **cupped at the chest** through the
  windup, growing in the hand.
- **Ground:** the landing mark, and the lane the slab crosses to it, from the first frame.
- **Flight:** `stone.hurl_flight` frames (20) from the strike on -- longer than the move's own
  active frames, so a thrown slab is a thing in the air for a third of a second and not a
  flash. The blow is where the slab is, strung between frames so nothing passes through. It is
  stopped by what is solid on its lane (`Place::room`, which is `aim::room_along`).
- **Answer:** sidestep off the lane or the mark; or block it (it is an ordinary blow through
  `apply_hit`).
- **Stub, honestly:** the slab does not stay as a stone anyone can use (E2's stones are
  contested). The world has no structure a creature raises (`organ.rs`, `Expression::left`); the
  slab lands and is gone.

## 3. How it is built, and why a layer

**The kit is not changed.** The generator measured every baked creature's kit (its windup, its
reach, the stamp's slab) and `tests/generate.rs` checks the table scores what it says. A crack
or a hurl as a different kind of move would move those scores for every stone row and the table
would need a re-bake that another worker is doing. So the move is still the one `Conjure` and the
attacks are *played over it*: the cue, the hit, the damage and the shiver are all `stone.rs`
functions of the genome, the move's frame and the distance aimed. Cost: the generator reads the
stamp's geometry for a stone creature's reach however the creature plays it. A later round that
re-bakes anyway can make them separate moves (`MoveKind::Stamp`, `Crack`, `Hurl`) and delete
`stone::pick`.

**Aiming is not new.** A creature's line to a fighter is the brain's bearing and distance; how far
a lane goes is `Place::room` (`aim::room_along`); nothing here casts a ray (`tests/one_aim.rs`).

**State.** None added. The stamp's once-a-fighter stagger reuses `Live::struck` during the windup
(nothing else sets it before a blow) and clears it the frame the slab comes up, so a fighter
staggered at the centre is still hit by it. **Pool: 496 B before and after. World: unchanged.**
The `Stepped` the frame returns grew by the shivers (not state).

## 4. Told for a reaction (monster-design M1)

Every baked stone kind has a 46-frame windup (`tests/stone.rs` reads each one and prints it): 31 frames more than
`HUMAN_REACTION_FRAMES` (15). The floor is marked on every frame of it (46 of 46, from the first), the body's tell grows monotonically to full, and no blow is out before the strike.

| Attack | Ground mark, frames before the hit | Body tell | Hit lands |
| --- | --- | --- | --- |
| Stamp | 46 (disc and centre) | indicator swells and warms to frame 46 | slab at the centre, 15 active frames |
| Crack | 46 (whole line) | spades swell and warm | whole line, 15 active frames |
| Hurl | 46 (landing mark and lane) | limb swells; slab grows in the hand | slab in flight, 20 frames |

## 5. What the game draws now

Plainly, no art pass (what the Look lead would want is `look-wants.md`):

- a creature's `look.stone.*` parts in the stone's grey, swelling by a third and warming to ember
  through a windup, a material a live slot;
- the floor marks through `beast::signs`' own markers (two sets a bred slot), shaped as above;
- the slab, a box in the hand and in the air.

No new material type: `tests/warm.rs` is unchanged and passes.

## 6. Knobs (the Oven, group "Stone creatures")

`stone.disc` 2.5, `stone.near` 0.5, `stone.crack_width` 0.33, `stone.crack_damage` 0.75,
`stone.hurl_damage` 0.75, `stone.hurl_flight` 20 frames, `stone.hurl_size` 0.5. The stamp's
stagger and still-speed are the Quake's.

## 7. The builder (backlog 8)

The Underfall has one sign of intent: the ordered spiral of rock treads up the hill at
(-160, 380), and the den at its east foot, unexplained. The owner asked what built it. **The
maker is a baked kind, found by its traits, not by its row** (`habitat::builds`): a stone animal
whose first look is the crusted forelimb (the Hurl's), Large (three metres and more of body),
that fights what it meets rather than running, on land, no scavenger, no swarm. Today that is
one kind and one only, the Large browsing stone animal (`large/browse/charge`, 3.2 m, blind,
feels the floor, a sail, hooves, shell, hurl then stamp): a slow herbivore that sets stones, not a
hunter, which is what keeps the sign a mystery and not a threat.

- **By rule.** The search gives that kind the den gene (`search::give_the_builder_its_den`, after
  everything is chosen, so no other row moves: the diff of `bred.rs` is that one row and its
  description, "guards a den"), at the leash that reaches the farthest tread of the way beside the
  den (`habitat::builder_leash`, `spray::work_reach`). The ecology places it by the same trait
  (`ecology_place`, "the builder dens by its work") at the good ground nearest the foot of the
  den's way (`spray::BUILDER_DEN`, home (-98, 349)). The place is a named point on the hill, the
  kind is not named. A re-bake that moves the rows finds it again; if no kind is a builder the
  rules do nothing.
- **Behaviour is the existing genes**: `den` (it dens there, chases to its leash, goes home),
  `fear: Fight`, a low aggression (0.26), blind with `vibration` (it feels a body moving on the
  floor to 20 m, nothing else). So a passer-by on the west way, or anyone who keeps 20 m off it,
  is not noticed (`tests/builder.rs`: a walker thirty metres off wakes it and nothing follows),
  and a fighter at its door is met. No new code in the brain.
- **Is it big enough?** The treads are 6 to 7 m across and rise 2.7 to 3 m over the one before: the
  maker's body is about a tread's rise. It is the largest hurler the table has (none is Huge); a
  Huge hurler would read better and is a want for the next search.
- **Picture**: `stone/builder-by-its-spiral.jpg`, from a fighter's height 12 m off its home, facing the den and
  the first treads (`SHOT_AT=-90,338,3 SHOT_FACE=118 SHOT_FRAME=120 --underfall --no-growth`). Honest read: the
  box-drawn creature stands at the foot of the den's way with the stepped treads climbing behind it, but it is a
  dark purple figure at the edge of the frame, lost against the grass, and nothing in the picture ties it to the
  stones. It reads as "something lives here", not yet as "the thing that made this": that wants the creature's
  art and a few more signs of its work (backlog 8).
- **What a player sees**: a big blind beast with a crusted forelimb at the foot of the way to the
  den, standing among the stones; nothing says it built them.

Principles followed for this: the standards' D1-D7 only in part (a creature, not a place); M1-M3
unchanged (it is an existing stone kind with the same told attacks); the sign stays unexplained
(`underfall-sections.md`). **Not done**: its leash covers the den's way and the front way, not the
north way (a test holds that); its feeding ground in the ecology report is still the spill, far
from the hill; the ecology table was edited by hand for this one row (`ecology_baked.rs`), because
`cargo run -p sim --bin ecology` at the head this was built on panics (no den for a wall mutant,
U39m) and, with a fallback added so it runs, moves every other home in the basin; that fallback is
in `ecology_place.rs` and the full re-bake is a decision for the lead.

## Principles followed for this

M1 (every attack told on the body and the ground for 46 frames, three times a reaction), M2 (the
tell reads in silhouette first: the part grows before it glows), M3 (each names its answer and a
test walks it, and walks failing it); D6 (what is stubbed is named: rough ground, the slab that
stays, a spade or club kind in the Underfall); L1-L13 not applicable, no place was built.

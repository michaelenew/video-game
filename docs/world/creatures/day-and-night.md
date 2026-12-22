# Day and night for the animals

2026-12-22. Reading only, no code changed. The owner's direction (backlog item 10, 2026-12-19): animals
get a nocturnal or diurnal side in their genome, and the world gets a day and a night, so that a hunt can be
planned for one or the other. This page says what exists already, what a clock would cost, and the cheapest
first step. Every claim cites the file it was read from.

## 1. The clock

**What exists.** There is no time of day anywhere in the simulation. The only clock is `World::frame`
(`crates/sim/src/state.rs`, a `u32` counting frames). It is already in the rollback snapshot, so every
rollback replays it exactly. Nothing reads it as a time of day.

**What a cycle costs.** If day is a function of the frame number (for example, `frame % cycle_length` against
a set of day and night bands), it costs **zero bytes**: the frame is already there, and the rule is a pure
function of it, so a rollback cannot disagree. A cycle that a journey can start, stop or shift (a rest that
skips the night) needs a few bytes: an offset `i32` for the cycle's start, and a flag if it can be paused.
That is a `World` field, so it counts against the 26,624 B cap (`tests/world_bytes.rs`; the world is about
25,456 B now, `breed/world.rs`), but well inside it.

**Who owns it.** The clock belongs to Engine / Systems, not to the Creature lead: it is a `World` field and
a rule every system reads, the same as `frame`. The Creature lead reads it through one function (for example
`light_at`, see section 4) and never keeps a clock of its own. A creature that kept its own timer would drift
on rollback, which is the same mistake as the wound healing that the code deliberately does not do
(`Pool::wounds`, "a sleeper has no clock").

## 2. The gene

**What exists.** The behaviour genes are `breed::mind::Mind` (`crates/sim/src/breed/mind.rs`), and the
closest thing to a nocturnal gene is already there: `Senses::dark` ("sight in the dark, and blinded by light").
It is a true/false bit. A `dark` creature sees when the place is dim at its own position, and is dazzled
(cannot see) where it is lit. A normal creature needs the fighter to stand in light at least `breed_dim`.
The rule is in `breed/senses.rs` around line 195.

So "nocturnal" is, today, `dark = true` with `eyes` set. "Diurnal" is `dark = false`. The gap is that there
is no third word: nothing says "hunts at dusk" or "sleeps by day", and no gene says when the animal is awake.

**Where it lives.** The genome is baked into the table (`breed/bred.rs`, `TABLE`). A gene is a few bits in
that table, read once into the derived half of a kind (the `Actor`, kept per thread, 33.8 KB a kind). **It is
zero bytes in the 512 B `Pool`** (`breed/world.rs`: the four awake records and the bit maps are the only
state). A new gene costs nothing in the snapshot; it costs the table and the derived cache.

**What a gene would change, in order of how cheaply each can be done:**

- **When it is awake at home.** Today a kind is awake when a fighter comes within `bred_near` (45 m) of its
  home, and rests beyond `bred_far` (70 m), decided in `Pool::tend` (`breed/world.rs`). A time-of-day gene
  would gate that: a nocturnal kind does not wake by day unless a fighter is within a short distance. This is
  one `if` in `tend`, fed by the clock.
- **How keen its senses are.** Sight already depends on light (`dark`, above). Hearing (`Senses::hearing`) and
  smell (`Senses::smell`) do not depend on light, so a nocturnal creature could be made to rely on them by day
  and on sight at night. This is a change to the sense weights, not to the world.
- **Aggression.** `Mind::fear` (the `Fear` enum) already decides fight or flee. A time gene can change the
  fear setting by hour, so a creature that fights at night flees by day. Simplest as a second `Fear` value
  chosen by the clock, not a new field.
- **Where it feeds.** `breed::homes` gives each kind a home by its haunt (shallows, wall, floor). A feeding
  ground by night could be a second point in the same table (`homes::feeding_ground` already exists for one
  point); the rest of the day would stay at home.

## 3. What a sleeping animal is

**What exists.** Two states, and a third one is not needed yet. **Dormant** is a row in `breed::homes`: a
fixed point on the map, no position in the snapshot. **Awake** is one of four `Live` records, which walk,
fight and can be hit (`Pool::tend`). Going from one to the other is decided by distance alone, from the
fighters' positions (section 1 of `breed/world.rs`'s comment).

**Is "asleep" a third state, or dormant-by-time?** The honest answer is **dormant-by-time**, which is cheaper.
A sleeping animal is a dormant one whose wake distance is shorter by day (or longer by night, for a nocturnal
kind). That needs no fourth state and no new bytes. A true third state, "awake but lying still at home, senses
dulled", would be a `Live` with `act = standing` and a flag, which costs bits in a record that is already 116 B
(the `Live` has no spare room: the Pool is 496 of its 512 B); the owner should decide whether that is worth a slot.

**What a sleeping awake-slot would do**, if one is wanted: it lies at home, senses dulled (for example, `dark`
creatures blinded further, or the hearing radius halved), and it wakes on a hit (the blow goes through
`Pool::hurt`; whether a sleeper is woken by it today was not checked here) or a noise above a threshold (`crate::noise` is the place
noises are made, `monster::Heard`).

## 4. The Underfall's light, and its two holes

**What the code says.** The Underfall is a roofed pit. The roof is built in `crates/sim/src/underfall/roof.rs`
with exactly two holes, `rent::FALL_HOLE` (the great fall's old leak) and `rent::NEW_HOLE_BACK` to `rent::FRONT`
(the hole the player fell through), both in `underfall/rent.rs`. The doc comment says daylight comes down those
two and nowhere else.

**What the simulation does with it.** Nothing yet. The light the creatures see is `Place::light`
(`breed/place.rs`), and the Underfall's implementation returns one constant, `breed_gloom` (`tuning.rs`), at
every point: a stub, and the place's own comment says so ("the holes in the lid that daylight comes down, and
the crystals' own light, are not modelled"). The crystal table (`underfall/crystals.rs`) is drawn by the look
side and read by nothing in `sim`. The shaft under the fall hole is a rule in the crystal table, not a light
value.

**What a day/night would look like here.** The holes are the sky. Light at a point under a hole would be
`day_level * shaft(x, z)`, where `shaft` is one for points inside a hole's outline (projected down) and falls
off toward the walls; the clock scales `day_level` from full at noon to zero at night, and the crystals' gloom
stays a constant. The shaft moves with the day only if the hole's projection moves with the sun, which the
owner has not asked for; the simple version is a constant shaft that is bright in the day and gone at night.
So the Underfall **does need** a clock for this, but not a moving sun: a day with a bright shaft and a night
with only the crystals is enough for the hunts the owner described.

**Does the Underfall need one at all?** It is the place the creatures are made for, and it is roofed. If the
animals are to be nocturnal there, the Underfall must have a night at all. If it stays gloom always (as the
roof gives it now), a day/night only changes the open places (the Wood, the valley), which have `Place::light`
of one by default. The owner should decide which.

## 5. Stealth

**Stealth is a mode only in the sense that a sleeping animal allows it.** No stealth system exists, and none
is needed to start. Two things a sleeping animal gives for free once section 3 exists: a fighter who comes
within the day wake distance wakes nothing, so an egg at a home can be approached unseen; and a fighter
who approaches a dormant creature on a night when it is asleep does not disturb it until the wake distance.

The eggs are not in the bred pool. Eggs exist in the Keep and the Lakestilts (`crates/sim/src/keep.rs`,
`breed/archetypes.rs` line 1083, `state.rs` "Eggs and trophies"), so the stealth question for eggs belongs to
those systems, and a day/night gene would need to be read there too.

## 6. The cheapest first step

No clock in the World, and no change to any `Live` or `Pool` byte:

1. Add the gene to the table as a `Clock` enum (`Day`, `Night`, `Dusk`, `Any`) in `breed/mind.rs`, default
   `Any`. Zero bytes in the pool; its effect is nothing yet, because nothing reads it.
2. Add a test (`crates/sim/tests/`, a new file) that counts the share of each `Clock` value per place from the
   table and prints it -- a reading, not a quota (the owner: tools, not "N per place"); once the genes are set
   it can hold the shares a place's theme asks for, as the magic shares are held. This is the question the owner will ask first ("will a night expedition meet
   different animals?"), and it can be answered with no clock.
3. Leave the gene inert until a clock exists: `tests/knobs.rs` and `tests/feel.rs` must not change.

This is inert, one `enum` and one test, so it can land before the owner decides anything in section 7.

## 7. Open questions for the owner

1. **Does the Underfall have a night?** Roofed and gloomy all the time now; a day with a shaft and a night
   with only the crystals is possible.
2. **Is the day real time or a sliver of the frame?** A full cycle in minutes (a hunt planned in one
   afternoon) or hours (the world turns slowly)?
3. **Does a sleeping animal have a third state** (lying still at home, awake in the slot) or only a
   different wake distance by time?
4. **Are eggs in the bred creatures at all?** Today they are in the Keep and the Lakestilts, not the Underfall's
   dozen; a stealth egg-raid needs one of those.

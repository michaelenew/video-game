# The creature generator: what the vocabulary says today

Research snapshot, 2026-12-17, read-only. The generator is `crates/sim/src/breed/`
(`Genome` in `mod.rs`). Sources: `docs/design/exploration/0022` (crossbreeding),
`0032`, `0033`, `0035`, and `docs/design/bestiary.md`. Line numbers are `file:line`
in the working tree. Where a design document disagrees with the code, the code is
cited.

Two facts frame everything below:

- **A genome is not in the world.** `Genome` is not referenced by `monster.rs`,
  `state.rs` or any world type. The creatures a player fights are hand-written
  `species::Monster` tables (`crates/sim/src/species/`, 16 registered ids). The
  generator reaches the world through `keep.rs` (`archetypes::of_species`, `drops`,
  `TrophyKind`), `morph.rs`/`cross.rs` (feeding), and the game crate's
  `crates/game/src/bred.rs` (drawing).
- **The generator never reads a sense.** Its brain samples the target's position
  and velocity directly, delayed by a reaction time. It does not call
  `perception.rs`.

---

## 1. What the genome can say today

Every axis is a value in a fixed enum or a 0..1 slider (`Fx`, 16.16 fixed point).
The table counts values, not combinations.

### 1a. Body plan (majors)

| Axis | Values | Code (file:line) | Notes |
| --- | --- | --- | --- |
| Stance | Level, Upright, Lowslung, Limbless (4) | `breed/mod.rs:92` | Limbless is forced to exist only when there are zero limb pairs (`plan.rs:505-512`). |
| Head | Forward, Raised, Low, Merged (4) | `mod.rs:117` | **One head, one neck.** Merged = no neck. |
| Segments | thorax (bool), abdomen (bool), tail (None/Level/Drooping/Raised) | `mod.rs:155`, `Tail` at `mod.rs:139` | **At most three body segments** (torso, thorax, abdomen) and **one tail**. |
| Limb pairs | up to 4, one per station: Fore, MidFore, MidHind, Hind | `mod.rs:167`, `STATIONS=4` at `mod.rs:188` | **Max 8 legs or limbs.** Each station holds one pair or none. |
| Limb role | Walk, Strike, Both, Wing (4) | `mod.rs:192` | Wing is only legal at Fore/MidFore (`plan.rs:517`); a hind wing becomes Walk. |
| Limb build | Column, Sprung, Raptorial, Spindle, Stub, Wing, Spade (7) | `mod.rs:216` | Spade = digger's foot (burrowing, see 1f). |
| Limb tip | Pad, Hoof, Claw, Talon, Blade, Feather (6) | `mod.rs:250` | |
| Limb length, girth | sliders, share of body length / 0..1 | `LimbPair` `mod.rs:274` | |

### 1b. Minors (graft onto any plan)

| Axis | Values | Code | Notes |
| --- | --- | --- | --- |
| Jaw | Grinder, Teeth, Fangs, Beak, Mandibles, Maw (6) | `mod.rs:291` | Only jaw sets `Diet` (`mod.rs:~300`). |
| Crown | None, Horns, Crest, Feelers (4) | `mod.rs:333` | Horns add Gore (+Charge). **Feelers have no simulation effect**; the only reader is `game/src/bred.rs:293` (antennae drawing). |
| Tail tip | Plain, Club, Blade, Sting (4) | `mod.rs:347` | Club = TailSweep, Blade = TailSpear, Sting = Sting. |
| Hide | Skin, Fur, Plates, Shell, Chitin, Feathers, Slick (7) | `mod.rs:365` | Plates and Shell are the only armour; Shell adds Shed (`build.rs` move derivation). Plates/Shell raise the flight weight (`plan.rs:689`). |
| Back | Plain, Ridge, Sacs, Burden (4) | `mod.rs:392` | Ridge: QuillFling or SpikeSpray; Sacs: WebShot+Screech or Inflate; Burden: Shrug. |

### 1c. Sliders (magnitudes, 0..1)

| Slider | What it does | Code | Inertia (`Slider::inertia`) |
| --- | --- | --- | --- |
| size | body length, see 1d | `mod.rs:423`, `build.rs:58` | 1/3 |
| mass | bone density and bulk; flight needs it low | `mod.rs:427` | 1/3 |
| pitch | how upright the torso is | `mod.rs:423` | 1/3 |
| speed | top speed for its size | `mod.rs:423` | 2/3 |
| reaction | reaction speed | `mod.rs:423` | 2/3 |
| aggression | attacks rather than waits; shortens the pause between moves (`brain.rs` `commit`) | `mod.rs:423` | 1 |
| tempo | quick over heavy moves | `mod.rs:423` | 1 |
| guard | tendency to guard and parry (`Guard`, `Parry` need it) | `mod.rs:423` | 1 |

### 1d. Size range

| Measure | Value | Code |
| --- | --- | --- |
| Smallest | **0.4 m** nose to rump (size = 0) | `build.rs:58`, `length_m` = 0.4 * 2^(6.5 * size) |
| Largest | **about 36.2 m** nose to rump (size = 1) | same |
| Doublings | one per 1/6.5 of the slider | `pow2` at `build.rs:32` (eighths table) |

Archetype sizes, computed from the formula (not checked against the species tables):

| Archetype | size | length (m) |
| --- | --- | --- |
| Gnawer | 0.24 | 1.2 |
| Hornback | 0.50 | 3.8 |
| Mantis | 0.54 | 4.6 |
| Veilstalker | 0.475 | 3.4 |
| Pair | 0.38 | 2.2 |
| Mireback | 0.735 | 11.0 |
| Ridgeback | 0.78 | 13.4 |
| Sandmaw | 0.80 | 14.7 |
| Siegeshell | 0.94 | 27.6 |

The Sandmaw's design text says "eleven metres" (`species/sandmaw/mod.rs`). The formula gives 14.7 m
at its archetype size. `tests/breed.rs:157` (`the_body_is_sized_like_the_table`) checks
hips within a fifth of the table, not total length. This discrepancy is unresolved.

### 1e. Senses

| Sense | In the genome? | How it is used | Code |
| --- | --- | --- | --- |
| Sight | **No** field | The brain's target sample is perfect position and velocity. No line of sight, cone or blindness. | `brain.rs:~100` (`glance`), `believes` |
| Hearing | **No** | The only sound-like thing is the **Cry** a move gives as its tell (`Cry`: Bellow, Roar, Hiss, Screech, Chitter, Rattle, Rumble, Click). It feeds readability in `verdict.rs:138` (a cry is heard from the first frame of a windup). It is not a sense. | `strike.rs:1203`, `verdict.rs:138` |
| Smell, vibration, touch | **No** | Nothing. The species Sandmaw uses `felt` and `sees_nobody` (`perception.rs:118`, `:61`), hand-written only. | `perception.rs` |
| Perception filters | Hand-written species only | `FightDecl::perceives` per species. **The breed brain does not call `perception.rs`.** | `perception.rs:55-118` |
| Reaction delay | Yes (global) | Decisions use the newest sample at least `HUMAN_REACTION_FRAMES` (15) old, projected along its velocity. | `brain.rs:4`, `tuning.rs:502`, glance interval `tuning.rs:5002` (`breed_glance`) |

### 1f. Ways of moving

| Way | Genome says | Code | Notes |
| --- | --- | --- | --- |
| Walk, trot, gallop, bound, run, hop | by leg count and build (Sprung, hopper) | `locomotion.rs:48` (`GaitKind`), `at()` `:189` | 1 pair: Walk/Run/Hop. 2 pairs: Walk/Trot/Bound/Gallop. |
| Six-leg and eight-leg gaits | Tripod (6, fast), Tetrapod (8, fast), Wave (slow, 6 or 8) | `locomotion.rs:48-66`, selection `:189-245` | Only with 3 or 4 grounded pairs. |
| Belly crawl | Crawl: legs too weak, belly on the floor | `GaitKind::Crawl`, `Posture::bellied` | `plan.rs:637` `weak_legs` |
| Slither | Limbless bodies, and bodies with no walking pair | `locomotion.rs:205` | |
| Fly | Wing pair with positive lift margin (`flies`) | `locomotion.rs:530` (`flight`), `wingbeat` `:542`, `plan.rs:683` (`flight_margin`) | Only the Galewing flies in the cast (`tests/breed.rs:132`). |
| Climb up or down a ledge | legged bodies; `Build` profile | `climb.rs:23` (`build`), `:139` (`meets`), `:153` (`frames`) | **Ledges only, not walls.** |
| Burrow | Limbless (always, `plan.rs:723`) **or** `digs()`: spade pair on the fore half, size <= 0.6, not upright, legs strong enough (`plan.rs:669`) | `Caps::burrows`, moves `Burrow` and `Erupt` (`build.rs:2080-2084`) | |
| Swim, wade, climb walls, cling to ceiling | **No** | none | No water gait, no vertical-surface contact. |

### 1g. Postures

| Item | Meaning | Code |
| --- | --- | --- |
| Balance | centre of mass over feet; shift, reach, pitch, wing-walking, drag (`posture.rs:1-30`) | `posture::posture` `:1298` |
| Posture fields | `pitch`, `root`, `stations` (attach, reach, extension, grounded, wing_walks, wing_lean, hangs), `drags`, `hop`, `neck_rise`, `bellied`, `balanced`, `support` | `posture.rs:40-107` |
| Wing walking | A wing can carry weight on its wrist (Pterosaur-like) | `StationPose::wing_walks`, `WING_PLANT` `:256` |
| Stance per build | `splayed(stance, build)` | `posture.rs:261` |

### 1h. Attack and strike kinds

49 move kinds, `MoveKind` at `build.rs:2032-2092`. Each has base startup, damage and pace
(`MoveKind::base`, `build.rs:2107`). Derivation from the genome is `moves()` at `build.rs:2330`.

| Source of the move | Moves (kinds) |
| --- | --- |
| Jaw | Bite (Teeth/Fangs/Mandibles), Peck (Beak), Plough (Grinder at size >= 0.8), Swallow and Tongue (Maw) |
| Crown | Gore (Horns), Charge (Horns, or mass >= 0.6 with speed) |
| Tail | TailSweep (Club), TailSpear (Blade), Sting (Sting), TailTrip (Plain, Level, size < 0.6) |
| Limb build | Stomp (Column fore), BackKick (Column hind, 2+ grounded pairs), Rake (Sprung, Spade), Scythe, Lunge, Parry (Raptorial), LegStab (Spindle), WingFlare (Wing, or wings that cannot fly) |
| Wings | Stoop, Downwash, Buffet, FeatherVolley (Feathers), TalonPass (Talon on the ground) |
| Jumping | Pounce, Leap (Sprung grounded); Ambush (Fangs and Pounce) |
| Body | RearSlam (Level), BellyFlop and SacSlam (Lowslung), RiseBite, BreachDive, Spit, Lash (Limbless), Shoulder (size < 0.5, not limbless), Shake (mountable), Burrow and Erupt. **Rush** is added by `strike::kit` only when nothing in the set reaches mid or long range (`strike.rs:2110`). A close move is added when nothing reaches close (`strike.rs:2114`). |
| Back and hide | SpikeSpray, QuillFling (Ridge), WebShot, Screech, Inflate (Sacs), Shrug (Burden), Shed (Shell), Spew and Wallow (Slick), Guard (guard >= 0.4) |

Delivery (`strike.rs:91`): **Swept** (the striking parts), **Area** (radius a share of body
length), **Thrown** (out to reach), **None** (guard, leap, wallow).
Aim (`strike.rs:1069`): what the move is aimed at. Each move is classified into one of 12
player-facing answers by `strike::answer` (`strike.rs:248`): Dodge, Jump, Sidestep,
LeaveLane, Cover, Crouch, HitFirst, LeaveBack, BackOff, Flank, Hold, OffTheMark
(`strike.rs:34`). The verdict measures each move's lane (Front, Side, Rear, Above, Around,
Aboard, `verdict.rs:48`) and range (`verdict.rs:73`).

### 1i. Behaviours and drives

The brain is `breed/brain.rs`. Its decision is `Brain::think` (`brain.rs:167`), which returns
`Choice::Hold`, `Choice::Strike{index,bearing,distance}`, or `Choice::Go{share,turn}`
(`brain.rs:47`). The drive, the frame-to-frame pose, is `Drive` (`drive.rs:45`).

| Behaviour | Present? | How | Code |
| --- | --- | --- | --- |
| Attack what can land | Yes | Only moves whose reach and lane fit the target now. Weighted pick by appetite. | `brain.rs` `think` |
| Do not repeat the same move | Yes | | `brain.rs` `think` |
| Pause after a move | Yes | `breed_pause * (1 - aggression)` | `brain.rs` `commit`, `tuning.rs:5008` |
| Close in | Yes | When it has moves that reach less far than the target stands. | `brain.rs` `think` |
| Circle | Yes | When too close for anything it has. | `brain.rs` `think` |
| Face the target | Yes | Turns when the bearing is over 1/6 turn. | `brain.rs` `think` |
| Burrow toward, then come up under | Yes (burrowers) | `under()` steers, then erupts within reach. | `brain.rs` `under` |
| Herd, pack, hunt together | **No** | Packs are hand-written (`species/gnawers`, `species/hornback`, `species/lakestilts`). `archetypes::vary` makes individual variety, used only by `breedcheck` (`bin/breedcheck.rs:292`). | `archetypes.rs:655` |
| Flee, retreat, hide | **No** | | |
| Ambush from cover | **No** | `Ambush` (`strike.rs:855`) is a low lunge, a move, not a wait. Nothing lies still out of sight. | |
| Guard post, territory, sleep, feed in the wild | **No** | | |
| Diet changes behaviour | **No** | `Diet` is used only for feeding growth in `rear.rs:147`. | `rear.rs:147` |

### 1j. Diet and habitat

| Item | Today | Code |
| --- | --- | --- |
| Diet | Grazer (Grinder), Carnivore (Teeth, Fangs, Beak), Omnivore (Mandibles, Maw). Used by the rearing ward only. | `mod.rs:~300-322`, `rear.rs:147` |
| Habitat | None in the genome. Where a creature lives is the arena or valley's business (`species/*`, `docs/design/atlas.md`). | none |
| Water | None | none |

### 1k. Life stages, growth and trophies

| Item | Today | Code |
| --- | --- | --- |
| Life stages | Egg, Hatchling, Rebel, Tame (4) | `rear.rs:18` |
| What a hatchling is | the adult genome scaled down (`HATCHLING_SIZE`); **no change of form** | `rear.rs:112-124` |
| Growth | by food tier and by fights won; `vigor` adds up to a tenth of the size slider | `rear.rs:104-110`, `rear.rs:127-190` |
| Crossing | `breed()` two genomes | `cross.rs:288` |
| Grafting a trophy | `graft()`, one trophy per generation | `cross.rs:392` |
| Feeding | `feed()` a morph | `cross.rs:541`, `morph.rs` |
| Mutation | `mutate()` | `cross.rs:791` |
| Trophies | 15 kinds: Feather, Horn, Fang, Beak, Claw, Hoof, Talon, Plate, Shell, Pelt, Chitin, Quill, TailTip, Sac, Tooth | `cross.rs:78`, `TrophyKind::ALL` `:116` |
| Trophies a creature drops | up to 6 per genome | `archetypes.rs:606` (`drops`) |
| Colour | not a gene: blended from the cast's colours by nearness | `game/src/bred.rs:332` (`colour`), `:309` (`affinity`) |

### 1l. The cast the generator can rebuild

Eleven archetypes (`archetypes.rs:462`, `CAST`): Ridgeback, Mantis, Galewing, Broodmother,
Siegeshell, Pair, Veilstalker, Mireback, Sandmaw, Hornback, Gnawer. The litmus test is
`tests/breed.rs:90` (`the_cast_rebuilds_from_its_genomes`). Not in it: the Gnats, Sentinel,
Warden, Lakestilts and Brackenmaw species (`species/mod.rs:99-121`).

---

## 2. What it cannot say

Verdicts: **can** (where), **partly** (how), **cannot**.

| Request | Verdict | Why, and where |
| --- | --- | --- |
| Many-legged crawler (centipede, >8 legs) | **cannot** | `STATIONS = 4` pairs, `MAX_LEGS = 8` (`build.rs:67`). Six and eight legs are possible (Tripod, Tetrapod). |
| Limbless body (snake, eel, worm) | **partly** | A limbless body exists (`Stance::Limbless`, the Sandmaw) and slithers (`locomotion.rs:205`). But **every limbless body burrows** (`plan.rs:723`), and the Burrow and Erupt moves are added. A surface-only snake is not expressible. |
| Swimmer that lives in water | **cannot** | No water gait, no water in the genome. Wading exists only in the hand-written Lakestilts. |
| Wall or ceiling clinger | **cannot** | Climbing is for ledges (`climb.rs`). Nothing contacts a vertical face. |
| Swarm (many tiny bodies acting as one) | **cannot** | One body per genome. Packs are `Species::pack_only` tables (`critter.rs`, `species/gnawers`). |
| Burrower | **can** | Spade pair on the fore half, size <= 0.6 (`plan.rs:669`), or any limbless body (`plan.rs:723`). The brain goes under and erupts (`brain.rs` `under`). |
| Eyeless hunter by sound, vibration or smell | **cannot** (in the generator) | No senses at all. The Sandmaw does it by hand (`species/sandmaw/mind.rs`, `perception.rs:61` `sees_nobody`, `:118` `felt`). |
| Very small body (under 0.4 m) | **cannot** | Floor at 0.4 m nose to rump (`build.rs:58`). Critters are a separate system (see section 3). |
| Legless flier | **cannot** | Wings are limb pairs, so a body with wings is not Limbless (`plan.rs:505`). Repair gives a flier a grounded pair (`plan.rs:540`). |
| Colony (a queen and brood as parts of one creature) | **cannot** | No multi-body genome. Brood logic is hand-written for the Broodmother (`species/broodmother/mind.rs`). |
| Ambush from cover (lie in wait out of sight) | **cannot** | No hide-and-wait state. `Ambush` is a move (`strike.rs:855`). |
| Light-making (bioluminescence) | **cannot** | No emission channel. Colour is blended from the cast (`bred.rs:332`). |
| Shells and armour plates | **can** | `Hide::Shell`, `Hide::Plates` (`mod.rs:365`). They add Shed, and make flight harder (`plan.rs:689`). They are not separate parts with their own health. |
| Metamorphosis and life stages with a different body | **partly** | Egg, Hatchling, Rebel, Tame exist (`rear.rs:18`), but a hatchling is the adult scaled down (`rear.rs:112`). No form change. |
| Sensing organs as a choice (eyes on stalks as a sense) | **partly** | `Crown::Feelers` exists but does nothing in the sim. |
| Diet changing behaviour in the wild | **cannot** | Diet only affects rearing (`rear.rs:147`). |
| Habitat (desert, lake shore, forest) | **cannot** | Not in the genome. |
| Herd or pack behaviour in the brain | **cannot** | `archetypes::vary` gives variety; the brain has no flock or herd logic. |
| Flight with a non-flying body that glides | **cannot** | Only `Role::Wing` with a positive `flight_margin` flies. A wing that cannot lift is a WingFlare. |

---

## 3. Hard limits a new axis would hit

**The World snapshot.** `size_of::<World>()`, measured with
`cargo test -p sim --test world_bytes -- --nocapture` (debug build, the sum of fields is 23,282 of 23,296):
**23,296 bytes**. The cap is `SNAPSHOT_CAP = 26 * 1024` = **26,624** (`crates/sim/tests/budget.rs:142`).
Headroom is about **3,300 bytes**. Two design documents quote 26,192 and 26,400 bytes
(`docs/world/creatures/notes/machinery.md`, `docs/world/creatures/after-the-hunt.md`); those figures are
stale. The largest fields today are `effects` 8,064, `players` 5,760, `ground` 2,048,
`critters` 1,924, `lore` 1,156 (`world_bytes.rs`).

- **Monster** is 216 bytes per body, `MAX_MONSTERS = 2` (`monster.rs:52`): 432 bytes for the herd.
- **Critter** is about 60 bytes (inferred: the `critters` field is 1,924 bytes, and 1,924 / 32 = 60, for
  `MAX_CRITTERS = 32`, `critter.rs:52`). `docs/design/critters.md` says 48 bytes and ten slots. Those are stale.
- A breed genome costs **0 snapshot bytes** while it stays in `Genome` form. Putting one in the world costs
  one `Monster` slot (216 bytes, two slots in total), because the world has no other place for it.

**The skeleton.** A creature rig is `beast::Body` (`beast.rs`):

| Limit | Value | Code |
| --- | --- | --- |
| Bones | 40 | `beast.rs:47` |
| Parts | 48 | `beast.rs:50` |
| Breakable parts (own health) | 12 | `beast.rs:55` |
| Legs | 8 (`MAX_LEGS`, two per station) | `build.rs:67` |
| Moves per kit | 20 (`MAX_MOVES`) | `build.rs:2233` |
| Sphere hits per move | 48 (`MAX_SPHERES`) | `strike.rs:1926` |
| Wants per plan | 48 (`MAX_WANTS`) | `plan.rs:50` |
| Repair fixes | 8 (`MAX_FIXES`) | `plan.rs:462` |

**Silent truncation.** Past a cap, the builder does not fail. `bone()`, `part()` and `leg()` drop the
item and return the last index (`build.rs:251-257`, `:260-266`, `:319-~330`). `MoveSet::push`
drops a move at 20 without a message (`build.rs:2256`). A new axis that adds bones or parts
past 40 or 48 will produce a body with missing pieces and **no error**. Check the counts before
trusting a new body.

**The player's skeleton** is the 21-joint rig (`view::skeleton`, `CLAUDE.md`). It is not the creature
rig. A creature's bones come from `breed::build` and `beast.rs`, and are drawn by `game/src/bred.rs`.

**Critter or monster.** A `Monster` carries a full skeleton and a species. A `Critter` is a box on its
feet, pack-driven, with no skeleton (`docs/design/critters.md` section 1). A new body type must choose:
a full skeleton (2 slots, 216 bytes each, bones capped at 40), or a critter (32 slots, 60 bytes, no
bones). The breed generator knows only the first.

**Float-free.** `crates/sim/src/breed/*.rs` contains no `f32` or `f64` (checked). Values are `Fx`
16.16 (`crate::fixed`). Randomness is splitmix64 `Rng` (`breed/mod.rs`), seeded so two peers agree.
Any new axis must stay integer. `tests/no_floats.rs` enforces this for the crate.

**Knobs.** Every magnitude in the generator is a tuning knob. `tuning.rs:4989` begins the breed
section (`breed_glance` `:5002`, `breed_pause` `:5008`, `breed_run_lengths` `:5014`). A number written
into `breed/` is a violation of `CLAUDE.md` (`tests/knobs.rs`).

**How a genome becomes a drawn body.**

1. `breed::build::body(g)` (`build.rs:536`): bones, parts, legs in metres, from the genome and posture.
2. `breed::build::body_driven(g, q, drive)` (`build.rs:548`): the same body, bent by a `Drive` (gait or move).
3. `game/src/bred.rs`: `anatomy(g)` (`:47`) and `build_of(g, length)` (`:218`) read the genes as the growing's
   knobs (feathers, plates, talons, a scythe), and pass them to `crate::grown` for flesh.
4. Colour from `bred.rs:332`.

There are **no baked clips for a crossbred body**. Motion is procedural (`drive.rs`), which the design
calls BREED-9 (`0022` section 9, half closed). The hand-written species use baked tables
(`species/*/baked.rs`).

**Other limits.**

- The generator is not yet a source of living creatures. Only the archetypes, the trophies and the rearing
  path touch the world. `keep.rs` picks archetypes by species id (`keep.rs:250`, `:305`). `archetypes::vary`
  (`:655`), the doc's "a spawned creature is the archetype varied", has no world caller; only `breedcheck` uses it.
- The Sandmaw length mismatch in section 1d is unresolved.
- `0022` §9 leaves open: pace of eggs (BREED-8), food by tier (BREED-10), and a hatchling in a fight (BREED-11).

---

## 4. Summary of the biggest gaps

1. **No senses.** The brain has no sight, hearing, smell or vibration; it reads the target from a delayed glance. Ambush, stalking and eyeless hunting cannot be expressed.
2. **No water, no walls, no ceilings.** Swimmers, wall clingers and ceiling dwellers have no path.
3. **Body count is capped at 8 legs, 4 limb pairs, 1 tail, 1 neck, 40 bones, 48 parts,** and overflow is silent.
4. **One body per genome.** Swarms, colonies and herds are hand-written, not generated.
5. **Limbless means burrower.** A surface snake or eel cannot be made.
6. **Diet and habitat do not shape behaviour.** Only rearing reads diet.
7. **Feelers and shells are cosmetic or partial.** Feelers do nothing in the sim; shells are not separate parts.
8. **No life-stage body change.** A hatchling is a smaller adult.
9. **Breed is not in the world.** A genome has no place in the snapshot; a creature in the world is a hand-written `Monster` (2 slots).
10. **Snapshot headroom is about 3.3 KB,** and the design documents quote stale numbers.

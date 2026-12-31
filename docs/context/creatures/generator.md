# The creature generator

A genome is discrete genes (stance, head, body segments, up to four limb pairs) plus sliders, plus `Form`, `Mind` and
`Organ` (body forms, senses and behaviour, glows and magic). Everything below is integer, deterministic and in
`crates/sim/src/breed/`. Back to [creatures](../creatures.md). State: BUILT (2026-12-17 to 2026-12-24).

## Code map

| Job | File (`crates/sim/src/breed/`) |
| --- | --- |
| The genome | `mod.rs` `Genome` |
| Body boxes from a genome | `build.rs` (`build_body`), `posture.rs`, `plan.rs` (repair so a cross stands up) |
| Motion and moves | `locomotion.rs` (gaits), `strike.rs` (moves and hits), `drive.rs`, `actor.rs` (stepped through time) |
| Crossing, trophies, mutation | `cross.rs` (`breed`, `graft`, `mutate`) |
| Hand-written genomes | `archetypes.rs`: `CAST` (the 11 monsters as genomes), `EXAMPLES` (23, one per gene), `LAKESTILT`, `BRACKENMAW` stand-ins |
| Judging | `habitat.rs` (`fit`, `plausible`, `reads`), `shape.rs` (silhouette and twins), `verdict.rs` (is each move readable and answerable) |
| Search that bakes the table | `search.rs` (`CONFIG`, `run`, `emit`) |
| Brain, senses, temperament | `brain.rs`, `senses.rs`, `mind.rs`; chase rules in `crates/sim/src/pursuit.rs` |
| Organs, magic, stone attacks | `organ.rs`, `stone.rs` |
| Menace genes (`Genome.menace`: narrow trunk, hump, low heavy head, jaw, horns, tusks, spines, beak) and the flesh gene `menace.flesh`, off for every baked row (ON BRANCH claude/world-first-hunt) | `mod.rs` `Menace`, `build.rs`, `build/flesh.rs`; `tests/menace.rs`, `tests/flesh.rs` there |
| Surface table: open-country search with a threat score and a stance variety key, flesh on (ON BRANCH claude/world-first-hunt) | `surface.rs`, `bred_surface.rs`, `cargo run --release -p sim --bin surface`, `tests/surface.rs`; design `surface.md` there |
| Special bodies | `swarm.rs`, `herd.rs`, `climb.rs`, `rear.rs`, `girth.rs` (kept out of rock), `marks.rs`, `quarry.rs`, `morph.rs` |

## Contacts from the moving body

Owner direction, 2026-12-30. Judge the exact frames of warning, contact and
recovery. A blow must look earned. The shape that moves must be the one that
can hurt the player and the one a blade can strike.

For individual generated animals, [the contact code](../../../crates/sim/src/breed/world/contact.rs)
uses the oriented parts of `world::boxes` that place the skin joints. The first
quarry's lowered head and splayed legs now move in the simulation. A visual
recoil cannot displace the windup, strike or recovery. Against a hunter, only
the move's attacking parts count, with a rounded vertical hurt capsule.
Between consecutive active frames, interpolate the relative world positions
and rebuild perpendicular axes for the moving part. A leg crossing vertical
can reverse two axes without changing shape. Never interpolate projected
coordinates across that flip. Sample every 10 cm of estimated relative
travel up to 48 samples per frame. A new attack starts
at its first active pose. Check an actual sidestep against this rule.
Sweep only between vulnerable frames. A dodge ending clear of the
striker is safe even if the previous pose crossed it. Ending inside
the striker can take a hit on the first unprotected frame.

A back kick stays over the forefeet that support its windup. Carry the
balance correction through release. Reverting to the original lean once
the kick began moved the whole animal forward farther than the hoof went
back. Cap the hind hoof's lift at a standing hunter's height on release.
Two fifths of a long leg can carry the whole kick overhead. Check the
[planted pair and rear contact](../../../crates/sim/tests/bred_contact.rs)
and [drift through tall generations](../../../crates/sim/tests/motion.rs).

For `Rush`, [the windup](../../../crates/sim/src/breed/strike.rs) lifts the
head where the neck allows and rakes with a supporting forefoot. A third
pair of walking legs frees the other forefoot for a second rake. The ford
hunter (4) and its relative in the wood (37) rear on the first rake and
dip low on the second. For `Stomp` they reach one hoof beyond the other.
When turning into that leg they finish turning on the downswing, so the shin
clears a hunter in front during the hold. The den scavenger (7) and its
relative (47) fold low, then rear on the legs behind the lifted front pair
before `BellyFlop`. [Check the poses](../../../crates/sim/tests/bred_contact.rs)
and the long neck’s rush (15). On the main way inspect
[footfalls](../look-and-sound.md#generated-creatures-in-contact)
at the waterline and behind foliage. The steep bank can put one foot above
the rock even when the mark is on the ground.

When the hips are higher than two standing fighters, the distal foot
and tail tip deliver the stamp and sweep. The upper leg and base of
the tail still receive blows. In the [duel](../../../crates/sim/tests/duel.rs)
at two metres the Ridgeback struck a jumping fighter with its upper
leg on frame 489 and its tail root on 1407. Check both a moving
answer and a stationary victim whenever the striking parts change.

A leaper turns until its target is within the windup arc before repeating a pounce.
Check the [cast duels](../../../crates/sim/tests/duel.rs) with a stationary
fighter and a sidestep. The [brain](../../../crates/sim/src/breed/brain.rs)
uses the same delayed glimpse for the leap and the turn toward it.

A normal lunge stops at the projected chest and hips before the exchange.
Use one continuous spine, since independent joint pushes trap a hunter in
the seams. A jump, a dodge during its invulnerable frames or a move meant to
pass through can still clear it. The animal cannot shove a hunter through
scenery or off a ledge to make space. Check downhill contact as well as flat
ground. Read distance to `world::stands`, since the charge travels beyond
the point where the animal began.

Blades and thrusts use capsule distance to the oriented part. The trunk
and skull have rounded corners. The frill follows an oval inside its joint.
A probe at the edge of the old square collar could still be half a metre
from visible skin. Flat move
footprints, thrown effects, shockwaves, swarms and the burrower's plates
have their own rules. `blow_out` remains a spherical **estimate** for a
limb. Use [the real exchange](../../../crates/sim/src/state/bred.rs)
and the tests below for damage timing. Skin blends round corners.
The rig checks representative contacts and cannot prove that every triangle
and every attack coincide. Recheck changed skins and kits in motion.

- `./scripts/cargo.sh test --release -p sim --test bred_contact -- --nocapture`
  reports the first hunt and Underfall active parts by frame.
- `./scripts/cargo.sh test --release -p sim --lib body_contact` checks the
  ordinary approach, deliberate dodge and jump over the back.
- `./scripts/cargo.sh test --release -p view --test first_hunt_spent`
  compares the exposed head with its guarded pose.
- `./scripts/cargo.sh test --release -p game --bin game bredskin::contact -- --nocapture`
  samples [the actual first hunt skin](../../../crates/game/src/bredskin/contact.rs)
  at the moving sword, hammer, spear and charge, plus a vertex on the muzzle,
  hind hoof and sweeping tail through every active frame. Compare the
  Underfall island stalker's bite, tail trip and pounce. Circle the quarry
  from 16 headings at the tell, release and recovery and measure from the
  first contact to the closest weighted vertex. Recheck motion and
  silhouette, especially on uneven ground and in a crowd.

## Commands

- `cargo run --release -p sim --bin generate`: run the search and rewrite `bred.rs`. **Do not run casually** (see the
  stale-table fault on the main page).
- `cargo run -p sim --bin breedcheck` (modes after `--`): none or `cast`; `bred [underfall|wood|all]` (the table as
  boxes, for the sheet scripts); `boxes <egg> <donor> <trophy> <every> <seed> <gens>` (lineages); `feathers`, `mantis`,
  `drift`, `herd`; `moves [name]`, `film <name>`, `strides <name>`, `blows`, `gaits`, `kit`; `--flesh-off`.
  Read the header of `crates/sim/src/bin/breedcheck.rs`.
- `cargo run --release -p sim --bin ecology`: re-run the food web and dens (`ecology_baked.rs`); pictures with
  `python3 scripts/ecology-sheet.py`.
- `cargo run --release -p hunt --bin bredfight -- --kind 10`: the scripted hunter against table rows (`--by <level>`,
  `--class`, `--crowd`, `--reach`). `--bin opening` measures what attacks a beginner on the Underfall.
- Tests: `crates/sim/tests/{breed,generate,bred_world,bred_wood,bred_abilities,schools,stone,ecology,flesh}.rs`.

## In the world

- A creature is a small `Live` record in the snapshot plus a derived body outside it; read the CLAUDE.md section on
  bred creatures before touching `world.rs` (a newly read field must be loaded in `load`, a new position goes in
  `Pool::shift`, the pool's ceiling is 1 KiB).
- `world.rs`: `LIVE` = 8 awake, `KINDS` (Underfall) and `WOOD_KINDS`, wake and rest by distance, resting bodies drawn
  at home, slain stays slain (one bit a kind), wounds outlast rest.
- `homes.rs`: one home a kind, by haunt read off the genes (shallows, wall foot, floor; grove, burrow, clearing, wild).
  The Underfall's homes are overridden by the ecology's dens (`ecology_baked.rs`).
- The Underfall is stocked by `crate::underfall::stock` (`crates/sim/src/underfall/mod.rs`): bred pool, the
  Lakestilts' herd through the Meadow, and the Brackenmaw.
- Documents: [into-the-world.md](../../world/creatures/generator/into-the-world.md),
  [teeming.md](../../world/creatures/generator/teeming.md) and [afford.md](../../world/creatures/generator/afford.md)
  (what many animals cost), [fights.md](../../world/creatures/generator/fights.md),
  [opening.md](../../world/creatures/opening.md), [den-rule.md](../../world/creatures/den-rule.md),
  [hunts by skill level](../../world/creatures/hunts-2026-12-24-people.md) (fine for a beginner, easy for a practised player).

## Habitat and place

- **Where it is:** `habitat.rs` `Habitat`, eight numbers a place (light, water, cover, height, food and where it is,
  roof, footing) plus `PlaceMagic`. Two places only: `UNDERFALL` and `GREAT_WOOD` (`PLACES`), each with a `Want` list
  of cells to fill. The numbers come from [places.md](../../world/creatures/generator/places.md).
- **How the Underfall got cave animals:** dark (light 10), wet, roofed at 135 m, carcass and fall-thrown food, stone as
  the dominant school with light and dark at the edges. The search scores how senses, medium, grip and mouth suit
  those numbers; homes and ecology dens then place the winners.
- **Where it is not:** the builder, the flesh pass and the skin never read a place, so no body is shaped by a cave
  except by selection. Light in play is one gloom everywhere (the roof holes and crystals are not modelled). Coats only
  keep clear of the floor's and the lake's colours. **There is no habitat for open daylight country** (the hunters'
  camp); a new place needs a new `Habitat`, its wants, home tables and a bake.

## Vocabulary and design notes

- [vocabulary-today.md](../../world/creatures/generator/vocabulary-today.md) (2026-12-17, predates the added genes),
  [cut-round-1.md](../../world/creatures/generator/cut-round-1.md), [candidates.md](../../world/creatures/generator/candidates.md)
  (ideas), [vocabulary-for-forty.md](../../world/creatures/generator/vocabulary-for-forty.md) (built: long neck, lean,
  sail and frill).
- [first-proof.md](../../world/creatures/generator/first-proof.md): four rounds of the search and what it could not do.
- Design: explorations [0022](../../design/exploration/0022_crossbreeding.md) (genome),
  [0032](../../design/exploration/0032_growing_crossbreeds.md),
  [0033](../../design/exploration/0033_hand_edited_crossbreeds.md),
  [0035](../../design/exploration/0035_bred_as_the_game_breeds.md) (growing and breeding plausibly).

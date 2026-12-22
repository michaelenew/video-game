# Breed spike: can the breeder grow a moving body from a description?

Measured 2026-12-06 with a throwaway test (a copy of `crates/sim/tests/strides.rs`
plus spike functions; not committed, copy kept in the session scratchpad).
Pictures are side-view hulls of the built boxes at four phases of the slowest
gait, plus a top view, drawn by a throwaway script: `breed-spike-a-adult.png`,
`breed-spike-a-young.png`, `breed-spike-b.png` in this folder.

## Short answer

The plan's sentence ("grow a body and a gait from a description; twelve
thousand bodies pass its checks") is half true and mostly misleading.
- True: the bodies pass. I re-ran 500 fresh families (3,000 bodies never seen
  before): all pass, 58 s
  (`FAMILY_FROM=2000 FAMILIES=500 cargo test -p sim --test strides bred_bodies`).
- Misleading: those bodies are random offspring of the eleven existing cast
  (cross two, graft a trophy, mutate). Nobody asked for them. "Passes" means
  "balanced, legs do not cross, attacks are readable", not "is the animal you
  wrote". Nothing reads words. A person has to turn the description into a
  genome by hand, and the checks will pass bodies that do not match it.

## What breed takes in and gives out

In: a `Genome` (`sim::breed`, public fields). Not text, not a shape:
- Majors (discrete): stance (Level / Upright / Lowslung / Limbless); head
  (Forward / Raised / Low / Merged); segments (thorax, abdomen, tail kind);
  four limb stations (Fore, MidFore, MidHind, Hind), each None or a pair with
  role (Walk/Strike/Both/Wing), build (Column, Sprung, Raptorial, Spindle,
  Stub, Wing, Spade), tip, length and girth.
- Minors: jaw, crown, tail tip, hide, back.
- Eight sliders 0..1: size, mass, pitch, speed, reaction, aggression, tempo, guard.
Other ways in: `cross::breed(a,b)`, `cross::graft(egg, trophy)`, `mutate`, and
`archetypes::*` (the eleven cast as genomes). `plan::repair` and `plan::settle`
then pull the sliders toward what the plan "wants", overriding what you wrote.

Out (deterministic, fixed point, no allocation):
- `plan::assess`: plausibility 0..1, danger tier 1..5, capability flags
  (flies, charges, pounces, guards, burrows, mountable, swallows, weak legs).
- `posture::posture` and `build::body_in`: a skeleton (21 bones for a
  quadruped, 27 for six legs), boxes (21 and 28, with weak-point flags),
  legs (hip/knee/foot), length, hip height, top, half width.
- `locomotion::repertoire`: gaits by speed (Walk, Trot, Gallop, Bound, Tripod,
  Tetrapod, Wave, Crawl, Slither, Hop, Fly) with m/s, stride, cycle frames,
  duty, per-foot phase; `locomotion::drive(phase, turn)` is the pose at any
  phase and `build::body_driven` the body in it.
- `build::moves` and `strike::kit`: a derived move set (kind, startup, active,
  recovery, damage, reach, brain weight) and each move's body motion.
- `verdict::judge`: are the moves readable and distinct.
- `actor`, `brain`, `climb`, `rear`: a creature stepped through time (walk, turn
  at a size-limited rate, play a move, climb a ledge), a simple fight brain, and
  egg, hatchling, rebel, tame.

"Moving body" there = skeleton + boxes + legs + gaits + a derived attack kit,
all as data. It is not a drawn model: `game::bred` / `game::grown` (Bevy, not
run here) skin it; the Blender scripts in `art/` need Blender, which this
machine does not have.

## What I did, with times

- Cold build of `breedcheck`: 53 s, once. Test recompile afterwards: 4 s.
- Building and checking a genome: about 0.05 s for everything (plan 30-50
  microseconds, body 30-60, gait 6-10, moves 2-6). Iteration is seconds; about 15
  sweep runs and two pictures took roughly 25 minutes of my time.
- Checks run are the four in `tests/strides.rs`: walk (`faults`: legs do not
  cross, feet under hips unless a sprawling build, only feet on the floor, mass
  over the feet, feet travel; 16 phases), carriage, attacks, readability.
- There is no "can it turn" check. The walk check always drives with turn = 0.
  `actor` does turn a body at a size-limited rate, but nothing checks the legs
  while turning. That part of "can it stand, walk, turn, gait" is unproven.

### (a) Tall wading herd animal, 4 m at the shoulder, plus young

Genome I wrote: Level stance, head Low (also tried Raised), drooping tail, two
pairs (Fore and Hind) Both/Column/Hoof, length 1.0, girth 0.1, Grinder jaw
(grazer), Skin, speed 0.2, size 0.6.
- First try, Spindle legs ("long and thin"): passes every check, but the build
  sprawls like a spider: half span 1.9 m on a 3.8 m body, 7.4 m at 4.6 m shoulder.
- Column legs: shoulder 3.9 m, hips 4.25 m, body 6.0 m long, top 4.7 m (head
  Low) or 5.7 m (Raised). Passes walk, carriage, attack and reading checks.
  Plausibility 0.77, tier 2. Walk 4.4 m/s, stride 2.0 m, cycle 27 frames, then
  Trot 7 m/s. The picture is a boxy torso on a hexagon arch of bent legs, head a
  small block, neck a stub. It is a standing-up animal, not a heron or giraffe.
- Young at half the length: size 0.45 gives 3.0 m long, hips 2.2 m. Passes.
  It is the adult scaled (the size slider is exponential, half length is minus
  0.154), same proportions: no big head, long-legged calf.
- Moves it was given unasked: Stomp (135 damage), BackKick (126), Shake. The
  young also gets TailTrip and Shoulder. The kit is derived: a herd grazer
  comes out as a fighter.
Could not be done: a long neck that dips to drink (no neck gene, only the
four `HeadKind`s, no drink pose); 4 m at the shoulder on a short body (length
and height both follow one size slider); thin legs (girth 0.1 was settled to
0.32); shallow water and wading (no water anywhere in breed; a wade gait would
be new code in `locomotion.rs`); a herd (no social behaviour).

### (b) Low six-legged ambush hunter, 1.2 m high, 4 m long, creeps then side-on rush

Genome: Level stance, Low head, Level tail, three pairs (Fore Both/Sprung/Claw,
MidFore Walk/Sprung/Claw, Hind Walk/Sprung/Pad), Fangs, speed 0.6, aggression
0.7, size 0.525, leg length 0.2.
- The Lowslung stance (the word "low") gives a sprawl about 4 m wide on a 3.8 m
  body (spider-like). Level stance with short legs gives the right silhouette.
- Result: 4.26 m long, hips 1.22 m, top 1.54 m, half width 0.35, six legs.
  Passes all four checks, plausibility 0.90, tier 3. Best height seen: 1.37 m
  top at 3.8 m long. I did not reach 1.2 m overall.
- Gaits: Wave (creep) 1.45 m/s, 19 frame cycle; Tripod 6.5 m/s, 8 frame cycle.
  That is a real "creeps then runs" pair, from the speed and leg slider alone.
- Moves: Bite, TailTrip, Rake, Pounce (12.8 m reach), Leap, Ambush, Shake.
  There is no sideways rush: Charge, Rush and Pounce all go forward and no
  lateral move kind exists in `MoveKind`.
- The picture reads as a sturdy low crawler with a long tail: the head is a
  large block and the legs fold under the body.

### (c) Cloud of small glowing flying things

Not a breed body. A genome is one skeleton with at most four limb pairs, built
at tens of microseconds each; a swarm is dozens to hundreds of independent
things. The right machinery is the critter machinery (bestiary A1/A2,
`docs/design/critters.md`; critters are on `aim::first_along`'s list) for
small bodies and their brains, with the glow as an effect, and `sim::drift` if
only a drifting path is wanted. I did not run any of that; it is from the
docs. A single winged thing could be a breed body (Galewing is one); a cloud
could not.

## What breed cannot give

Words in, body out; a neck of a chosen length; fins, trunk or other shapes the
enums lack; a wading or swimming gait; a sideways move; moods or herd
behaviour; a young that is not just a scaled adult; colour as a gene (it is
blended from the cast by nearness); sound; a drawing beyond boxes; any move
you wrote yourself (the kit comes from limbs and jaw); a fight to M1-M6 (only
a basic brain); a place in the level and its spawns; and proof the body matches
the page (the spindle wader passes everything).

## What a developer adds by hand after

1. The genome from the page, by reading `archetypes.rs` and sweeping.
2. Shape fixes the checks cannot see: neck, head, proportions. Exploration 0033
   shows every stage of every line needed `game::touch` hand edits.
3. Anything the page needs that breed lacks (a gait, a drink or lie pose, a
   sideways move, a young): new code in `locomotion.rs` / `build.rs` plus tests.
4. The drawing: `game::bred` knobs, or a Blender build script under `art/`.
5. Place it: spawns, `tests/spawns.rs`, the camcheck, the D1-D7 report.

## Estimates (Sonnet-worker hours, page to a body that walks in the game)

- Genome that passes the checks, with a picture: 1 to 2 h per animal.
- A recognisable cousin of the page that walks in the game: 4 to 8 h
  (including a render and a spawn, which I did not run).
- With the page's own gait, neck, young and sideways move done right: 15 to 30 h,
  mostly new locomotion and move code.
Where a worker gets stuck: believing "checks pass" means "matches the page";
fighting `settle`, which silently rewrites sliders (print the genome after
repair); Lowslung and Spindle sprawl; size tying length to height; a derived
fight kit on a peaceful animal; no body picture tool without Blender (I
projected the boxes myself); the full strides sweep costing about 0.02 s a body.

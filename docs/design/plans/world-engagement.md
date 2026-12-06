---
status: plan, proposed 2026-12-06 -- nothing here is built; waits on the owner's word (§10)
asked: the owner, 2026-12-06 -- "make a world that's compelling in which to exercise those mechanics"
---

# A world worth loading: levels by height, built by a fleet that plays it

The mechanics are the strength of the game. This is the plan for the world
they are exercised in: five small worlds stacked by height, each with a story
that folds back on itself, built over several weeks by a fleet of agents who
design it, build it, **play it**, and say what they wish it had.

The order of work is the owner's: **the playtesting comes first**, because
everything after it is steered by it. A fleet that cannot play well, or cannot
see, will polish the wrong things for weeks.

What this plan does not do: decide a progression system (the owner: not yet),
or write the story (intent.md §5 asks for a storyteller and says a story
written to plug the hole is worse than none -- §3 gives the *shape* a story
has to fit and how one gets chosen).

---

## 1 · What "engaging" means here, so it can be chased

The owner's words: *how does it feel to enter a new area, how does it feel to
encounter a new monster, does it capture the fear and excitement and wonder.*
The reference is James Cameron's Avatar crossed with Monster Hunter. Taken
apart, that is six things the fleet is held to. Each is something a playtester
can report on and a tape can show.

| | Pillar | What it looks like in play |
| --- | --- | --- |
| W1 | **You see it before you fight it** | A creature is first met living its life -- feeding, sleeping, moving with its herd, fighting something else -- from a distance, with a choice about whether to go nearer. Never a boss waiting in a room. |
| W2 | **The world answers a touch** | Things light, close, scatter, call or follow when you pass. Avatar's forest is memorable because it reacts. |
| W3 | **Scale you have to tilt the camera for** | Every level has something far bigger than the fight spaces: a tree, a shaft, an animal, a fall. Seen early (level-design L2), reached late. |
| W4 | **A hunt is prepared, not entered** | Tracks, sounds and remains tell you what is ahead and what it does, before it does it to you. Monster Hunter's half. Sound before sight. |
| W5 | **The way folds back** | An hour of hard-won ground ends at a door, lift or drop that opens onto somewhere you already know. The relief of that is half of what a soulslike is. |
| W6 | **The next level is always in view** | From each level you can see the one above and look down on the one below. Wanting to go up is the progression system until there is one. |

These get IDs so reports and reviews can name them, the way L1-L13 and M1-M6
are named today. If the fleet finds a seventh, it is added here.

---

## 2 · The levels

Five small worlds, stacked. Most of the raw ground exists already (the valley
is one map of 37 places; the Great Wood, the Deep, the High Plane, the Sky
Road and the Needle are all built as places). What does not exist is any of
them as a *world*: a place with a reason to cross it, things living in it, and
a way through that folds back.

**The Needle is the spine.** It is a 315 m shaft that already stands in the
valley and already has lifts. Every level touches it. Each level's story ends
by waking the Needle's door on that level, and the door is both the way up
and the shortcut home. Its root goes down, which is the way into the earth.

```
   355 m  ── 5 · THE CROWN ──────  ruins on the Needle's dome; the answer
   300 m  ── 4 · THE HIGH PLANE ─  table mountain and floating islands; wind
 60-200 m ── 3 · THE WOOD ───────  a forest lived in on three floors
   0-60 m ── 1 · THE VALE ───────  Hearth, the river, the road to the Saddle
  0…-300 m ─ 2 · THE DEEP ───────  warrens, caverns, the crystal shore
              (the Needle's shaft runs through all five)
```

**The order is a fork, not a ladder.** The Vale is first. Beating it opens
both the Wood (up) and the Deep (down), in either order. The High Plane needs
both. The Crown is last. A fork is cheap to build and is the soulslike thing:
when one way has you stuck, there is another.

**"Unlocking" needs no progression system.** The valley already has waystones
lit by what has been beaten (`Gate::Waystone`, the `beaten` bits in the
snapshot's journey). A level is unlocked by a win, and what carries over is
what the player learned. That holds until the owner decides on progression,
and nothing below gets in its way.

### 1 · The Vale -- the ground floor

*Home, and the first time something huge looks up from grazing and does not
care about you.*

- **Feeling:** safety that thins as you leave town. Curiosity, then respect.
- **What is there:** Hearth, the river, the meadows, the pinewood, the road up
  to the Saddle. The herds and packs already roam it.
- **Its creatures:** Gnawers, the Hornback herd, the Mireback, the Ridgeback.
  The level ends with the **Siegeshell** -- "a walking hill; break its anchors
  before it reaches the wall" is already the premise of world.md §7:
  something is walking toward the town.
- **What makes it a world rather than a road:** today every creature is a room
  off the climb. Here they are met on the land (W1), the road is one of
  several ways, and what the animals are doing tells you something is wrong
  upstream (W4) before the Siegeshell is seen on the skyline (W3).
- **How it folds back:** the Saddle, the far end of the road, turns out to
  look straight down on Hearth; a way down from it lands you by the town
  gate. The Needle's lower door opens beside the square.
- **Job in the whole:** teach how to read an animal. Everything later assumes it.

### 2 · The Deep -- under the earth

*Fear first. Then, at the bottom, the most beautiful room in the game.*

- **Feeling:** dread on the way down -- you hear things before you see them
  and you cannot see far. Then awe: the caverns and the crystal shore are lit
  by what lives there.
- **What is there:** the Deep today is a pit with three maze floors and a
  cavern under a 47 m vault. It becomes a real underground (§5): tunnels that
  run *under* the Vale, a shaft you can look down, water.
- **Its creatures:** the **Sandmaw** belongs here more than anywhere (a worm
  that hunts by ear: stand still to vanish) and the **Broodmother** (a spider
  and her clock of sacs). One new one, built for the dark.
- **Its own rule:** light and noise. Light is something you bring, find or
  wake (W2); noise is what finds you. Both systems exist in the simulation
  (perception and hearing, hazards.md); neither has been made the subject of
  a place.
- **How it folds back:** the classic descent. The bottom lift comes up inside
  Hearth's well.
- **Job in the whole:** the fear the owner asked for. It is also where "the
  thing walking toward the town" gets its first real explanation, from below.

### 3 · The Wood -- a forest on three floors

*Wonder. This is the Avatar level.*

- **Feeling:** being small in something alive, and being watched.
- **What is there:** fourteen grown trees, 100-200 m tall, already on the map.
  It becomes three floors: the dark forest floor, the branch roads, the crown
  in the sun. You enter at the bottom and the world is *up*.
- **Its creatures:** the **Pair** (two cats; one is always behind you) and the
  **Veilstalker** (the animal you never see: read what it touches). Both are
  already about being hunted, which is what a forest is for.
- **Its own rule:** the forest reacts (W2) -- it lights where you step at
  dusk, goes quiet when the Veilstalker is near, and the canopy's animals
  give away what is moving below. The Veilstalker fight stops being an arena
  and becomes the whole forest floor.
- **How it folds back:** up by the branches, with drops and a lift back to the
  floor; the crown of the tallest tree reaches the Needle's middle door.
- **Job in the whole:** the place people take screenshots of.

### 4 · The High Plane -- islands and wind

*Exhilaration, with your stomach in it.*

- **Feeling:** exposure. intent.md §3 is written for this level: it should
  always feel more dangerous than it is.
- **What is there:** the table mountain 300 m up, the Sky Road's 22 islands,
  the Crown and the High Line as hard side routes, updrafts and drifting
  platforms (`sim::drift`, the vents).
- **Its creatures:** the **Galewing** ("bring it down, or ride it up") is the
  level in one line. Riding is the level's verb: one new creature here should
  exist mostly to be ridden somewhere.
- **Its own rule:** wind and things that move you. A fall is a short trip to
  an updraft, not a death (the fork above keeps this honest: nothing here is
  a rage game).
- **How it folds back:** the islands are a ring; the last one drops onto the
  first. The Needle's dome is in sight the whole time (W6).
- **Job in the whole:** the payoff for the movement kits. The mechanics'
  strongest side, given room.

### 5 · The Crown -- the top

*Small, quiet, and you can see everything you walked.*

- **Feeling:** arrival. Then one duel.
- **What is there:** the ruins on the Needle's dome, 353 m up. Deliberately
  the smallest level: one approach, one fight, one view.
- **Its creature:** the **Mantis** -- a duellist that guards, parries and
  reads what you repeat. After four levels of animals, the last thing is
  something that fights the way you do.
- **Job in the whole:** the end the player cares about that intent.md §5 says
  a sandbox still needs. What it *means* is the storyteller's.

### Side content: where it hangs

Each level leaves hooks for things that are not the main way, added once the
main way is good (§8, phase 4):

- **Breeding** is the side mechanic that exists (`sim::breed`, eggs and
  trophies already drop in the world, and each player raises a morph). The
  world gives it a reason: each level has eggs found nowhere else, a nest
  that has to be reached, and something a reared creature can do there (carry
  you, light the dark, track).
- **Side quests** are a creature met out of place, a track that leads off the
  road, a tempered rematch. No quest log is needed for the first of these;
  a cairn-like marker and a `beaten` bit carry them.
- **Optional climbs pay** (level-design L11): the Crown island and the High
  Line are the model.

---

## 3 · Story: a shape, and a way to choose one

intent.md §5 leaves the story open on purpose. This plan fixes only the shape
the levels need, and it is the soulslike shape -- told by the place, not by
dialogue. There is no dialogue or quest system in the game today and the first
pass does not need one.

- **Each level asks one question and answers it at its end.** The Vale's is
  already written: what is walking toward the town? Each answer is the next
  level's question.
- **The answer is in the ground**: remains, ruins, what the animals are
  fleeing, what the Needle is. A player who does not care still gets a good
  hunt; one who does gets to put it together.
- **Folding back is also the story's shape**: the last thing you learn on a
  level changes what the first thing you saw meant.

**How one gets chosen:** in week 2 a storyteller on the fleet writes three
one-page spines that fit the five levels above, each with the five
question-and-answer pairs. The owner picks one, mixes them, or says none --
in which case the levels ship with their places and creatures and the story
stays open. No level's build waits on it.

---

## 4 · The playtest rig -- first, because everything is steered by it

### 4a · The honest limits

An agent is not a person at a keyboard, and two differences decide the design:

1. **An agent thinks in seconds; the game runs at 60 frames a second.** It
   cannot press a dodge on a 15-frame warning by thinking about it.
2. **An agent's report of a feeling is a claim, not a measurement.**

The rig is built around both rather than pretending otherwise.

### 4b · Three layers of control: this is how agents are good at the game

The simulation is deterministic and has no clock of its own: it advances when
told to. So **the world waits while an agent thinks**, and an agent plays
through three layers:

| Layer | Who | What it does |
| --- | --- | --- |
| **Reflexes** | Code. Exists, in `crates/hunt` | The per-class "hands" (which button throws which move, how to aim it via `aim::look_onto`), the per-creature plans, the movement search for jumps. All of it sees the world a quarter-second late (`REACTION = 15` frames), like a person. |
| **Intent** | The agent | "Circle left and punish the next charge." "Climb that tree." "Break its front foot." "Wait and watch it." An intent runs until something worth a thought happens. |
| **Events** | The rig | What wakes the agent: a wind-up it has not seen before, a hit taken, something new in view, arrived, stuck, a partner's call, two seconds passed. |

A new tool, `crates/play`, exposes this: a process that holds a `World` and
speaks lines of text. Step, observe, set an intent, send raw inputs for a
stretch, ask for a picture, save the tape. An agent can always drop to raw
inputs (hold these keys, look there, for N frames) for anything the reflexes
do not cover.

**Getting better is a loop with a rule.** When a playtester says *"I wish I
could reliably dodge through the Hornback's turn"*, a developer adds that as a
reflex. The rule: **a reflex may only do what a hand could** -- it keeps the
reaction delay, a cap on inputs a second, and aim that arrives over time
rather than snapping. The sparring bot already works this way (late eyes,
imperfect hands, sparring.md). Without the rule the fleet tunes the world for
a machine and the owner loads something unfair.

**Skill is tested, not assumed.** Before an agent's opinion of a place counts:

1. It passes its class's tutorial hall. The halls already score every move
   with a check (`sim::tutorial`); that is a ready-made exam.
2. It climbs the kill ladder, tier 1 upward, and its tapes are scored by the
   hunter's report that exists (`cargo run -p hunt --bin replay`).
3. What it learned goes in a **playbook** in the repository, one page per
   class and per creature, written by players for players. Veterans read it.
   Blind testers (4d) do not.

### 4c · Seeing

Three kinds of sight, because they cost very differently:

| | What | Cost | For |
| --- | --- | --- | --- |
| **Words** | What this fighter can see and hear right now, built from the game's own sight test (`aim::in_view`): no eyes in the back of the head, no creature behind a rock | Instant | Every decision |
| **A quick eye** | A small, plain picture from the fighter's camera, drawn on the processor from the same boxes and land the simulation stands on. New; today only top-down maps are drawn this way (`look`'s examples) | Milliseconds | Every decision that wants one |
| **The real picture** | The actual game, from the fighter's camera, at chosen frames of a tape. Today this is a fresh launch under a software graphics driver at 20-300 s a shot | Slow now; see below | Judging how a place *looks*: arrival, first sight of a creature, a death |

The real picture needs one piece of work: **one launch that plays a tape and
writes many frames** (stills, strips, short clips), instead of a launch per
shot. With that, a playtester's session ends in a film strip of its key
moments, and a different agent -- who did not play -- looks at it cold.

**The first measurement of the whole plan:** time the real picture on the
machines the fleet will run on. If they have graphics cards it is seconds and
used freely. If not, it is rationed to the moments that matter and the quick
eye carries the rest. This decides how the fleet is laid out and is worth
knowing on day one.

### 4d · Fidelity: what makes a playtest worth believing

- **Blind testers.** Wonder and fear only happen once. A blind tester gets
  the play tool and nothing else: no source, no design documents, no
  playbook entry for the level, no memory of earlier runs. Fresh agents are
  cheap, so **every new area gets a first-timer every time it changes.** This
  is the fleet's largest advantage over a human test team, and it is lost the
  moment a tester can read the level's own design.
- **Veterans.** Other testers keep notes, read the playbook, play in pairs
  and threes, and answer the other question: is it still good the tenth time,
  and with friends?
- **Playing together.** A world already seats up to eight. The rig seats
  several agents in one world with a text channel between them standing in
  for voice. The world steps when every seat has an intent.
- **Behaviour beside testimony.** Every claim in a report points at a frame of
  a tape, so anyone can replay it. And the tape is measured on its own: Did
  the tester stop and look? Leave the road to look closer? Back away? Come
  back prepared? How long before they saw the goal? Where did they get lost,
  die, give up? A tester who writes "awe" and never turned the camera did not
  feel awe.
- **Calibration against the owner.** The owner plays a slice and records it
  (`Y`). The same slice goes to the fleet. Where their reports match the
  owner's, the fleet is trusted on its own; where they do not, that kind of
  judgment stays with the owner. Repeated at every owner check (§8). This is
  the only ground truth there is: the point is something the owner wants to
  load.

### 4e · The report, and the wish board

Every session ends in the same short form:

- what I did, in order, each line with a frame number;
- the moments: arrival, first sight, first fight, first death -- what I
  expected, what happened, a picture;
- where I was lost, bored or stuck;
- **"I wish I could ..."** and **"it would be cool if ..."**;
- would I go on? why?

Wishes go to one board in the repository. Designers sort them: do now, later,
no (with the reason written down -- a refused wish is as useful as the feel
log's reverted experiments). A wish heard from three testers outranks one
heard from a designer. This is where side quests and side mechanics come
from; they are not planned in advance past the hooks in §2.

---

## 5 · Going down: the world becomes a stack of floors

Today the ground between places is one height for every spot on the map, and
every body is held on or above it (`Atlas::relief_at`; the clamp in
`arena`'s resolve). Nothing can exist under the surface. The Deep gets round
this by being a pit dug 140 m into the map with a lid of boxes on top, which
is why it cannot run under anything, and the bottom of the world is fixed at
-100 m.

**The change:** the land becomes a stack of **floors** instead of one sheet.
Each floor has its own ground height and, where it has one, its own roof
height. A body is on one floor at a time; where a floor has a hole -- a cave
mouth, a shaft, the edge of the High Plane -- a body passes to the floor
below or above.

Why this shape, and not more boxes:

- **It is the level structure.** A level is a floor. The High Plane becomes
  a floor whose underside is the Vale's sky; the Deep, a floor whose roof is
  the Vale's ground. Up and down are the same mechanism.
- **It keeps what is cheap.** Every ground question still gets one answer
  for one spot -- on the floor being asked about. The simulation stays
  free of floating point, allocation and unbounded searches.
- **It has a precedent in the code.** Places can already be stacked by a
  height `band`; this makes that the rule rather than the exception.

What it touches, so nobody is surprised: the ground queries in
`arena::Terrain` (all of which take the floor), what counts as a ceiling
(`Terrain::hangs`, and through it the camera's `eye_under`), the bottom of
the world, the land's drawn mesh (a hole needs a cut), and light -- the
renderer is sun-only and a cave needs its own. Aiming needs no second model:
the one raycast meets terrain, and terrain now includes a roof.

It is proven on one case before it spreads: **a tunnel that runs under the
Vale's road, walked by all five movers, with the camera behaving under its
roof.** `tests/valley.rs` already walks every road and catches a position
left behind by a change of frame; it grows to cover a change of floor.

---

## 6 · Keeping versus quick to build

Everything compiles into one program today, and there is no switch that leaves
the world out. Weeks of world-building put three things at risk:

1. **Build time.** *Measure it now* (a clean build and a one-line-change
   build, for versus work) and write the numbers down as a budget. The
   simulation crate has no dependencies and builds fast; keep world content as
   data tables in their own modules so a change to a level does not rebuild
   the combat. If the budget is broken, the fix is a `world` switch on the
   build (on by default) so `--no-default-features` gives a versus-only game;
   it is cheap to add and worth adding in week 1 so it never rots.
2. **The snapshot.** Rollback saves the whole world up to twelve times a
   frame, so it is capped at 26 KiB -- and about 25.5 are spent. The world
   plan gets an allowance (story and unlock state as a handful of bits, not
   structures), and anything larger that only one level needs goes in the
   region each fight already lays out for itself (the lore).
3. **Behaviour.** Versus is "pinned bit for bit" by tests today. Those tests
   are the tripwire: **no world change may move a versus pin.** One command,
   `scripts/versus-check.sh` (new), builds versus and runs exactly those; it
   is the first thing the integrator runs on every merge.

The fleet works on a `world` line of branches. `main` stays what the owner
plays versus on until the owner merges.

---

## 7 · The fleet

Sonnet workers, each a session with one job. One level is one team.

| Role | Does | Sees |
| --- | --- | --- |
| **Level lead** (one per level) | Holds the level's intent (§2), plans it to L1-L13, sorts the wish board, decides what is built next | Everything |
| **Creature designer** | New creatures and what existing ones do when not fighting (W1), to M1-M6 | Everything |
| **Developer** (two or three per level) | Builds; owns the checks (`fmt`, `clippy`, tests, the walk, `camcheck`) | Everything |
| **Blind playtester** (fresh each time) | First contact. Reports and wishes | The play tool only |
| **Veteran playtesters** (a standing squad of three or four) | Skill, co-op, the tenth visit; writes the playbook | The play tool and the playbook |
| **Critic** | Looks at film strips and tapes of sessions it did not play; checks claims against behaviour (4d) | Tapes, pictures, reports |
| **Storyteller** (one, across levels) | §3, then keeps the levels' telling consistent | Design documents, pictures |
| **Rig keeper** (one or two, across levels) | The play tool, the reflexes, the pictures; answers "I wish I could" from players about *playing* | Everything |
| **Integrator** (one) | Merges; runs the versus check and the full suite; keeps the line green; says no | Everything |

**One loop, about a day long:** build a slice → blind first contact →
veterans → critic → wish board → lead sorts → build. A level's team repeats
it until the level's exit test passes (§8).

**One recommendation on models:** workers on Sonnet as asked, but the five
level leads and the integrator are the places where a weak judgment costs a
week of everyone's work. Consider a stronger model for those six seats only.

**Standing rules for every worker** (they are the repository's, restated so a
new session cannot miss them): the three standards and their report; the one
aiming model; ask the terrain; every magnitude a knob; no floats, no
allocation; the Bulwark is not a mover.

---

## 8 · The phases

Times are for a fleet running continuously. Each phase has an exit test; a
phase is not left on a date.

### Phase 0 · The rig (week 1)

Build §4: the play tool, the words, the quick eye, tapes to film strips, the
exam and the ladder, the report form, the wish board. Measure the real
picture's cost. Measure the build (§6) and add the versus check.

**Exit test** -- with the play tool alone, no source:

- an agent passes a class's tutorial hall;
- an agent kills the Gnawers and the Hornback bull, and the hunter's report
  says it fought like a person (reaction and inputs inside the caps);
- an agent walks from Hearth to the Saddle and describes it;
- two agents bring down the Ridgeback together, talking;
- a critic, given only the film strip, describes the same session;
- **the first calibration:** the owner plays twenty minutes of the valley as
  it is today, the fleet plays the same, and the two sets of notes are laid
  side by side.

### Phase 1 · The stack of floors (weeks 1-2, beside phase 0)

§5, proven on the tunnel under the road; the bottom of the world lowered;
cave light in the renderer.

**Exit test:** the tunnel walked by five movers; `tests/valley.rs` green with
a change of floor in it; every versus pin unmoved.

### Phase 2 · One level, finished: the Vale (weeks 2-3)

The whole fleet on one level, so the loop and the standard are set once
before there are five teams. A small whole over a large half (delivery D2).

**Exit test:** blind testers, unprompted, (a) notice a creature before it
notices them and choose how to approach, (b) see the Siegeshell from far off
and say what they think it is, (c) find the way that folds back and say so,
(d) say they would go on. And **the owner plays it and wants to see the next
level.** If the owner does not, the fleet stays here.

The storyteller's three spines land in this phase (§3).

### Phase 3 · Up and down (weeks 3-6)

Three teams in parallel: the Deep, the Wood, the High Plane. The Crown is
small and follows the Plane. Each level repeats phase 2's loop and exit test
with its own questions (the Deep: did a tester slow down and listen? the
Wood: did they look up? the Plane: did a fall feel worse than it was?).

**An owner check every week:** half an hour of play, recorded; a verdict per
level; the calibration renewed.

### Phase 4 · The side of the road (weeks 5-8, overlapping)

Breeding given a place in each level; side hunts; tempered rematches; the
wish board's "later" pile, in the order the testers ranked it. This phase is
deliberately unplanned beyond its hooks: it is built from what the players
asked for.

### The goal

A few weeks in, the owner starts the game in Hearth, and an hour later is in
the Wood or the Deep by their own choice and does not want to stop.

---

## 9 · What could sink this

| Risk | What is done about it |
| --- | --- |
| The fleet tunes the world for machines | The reflex rule (4b); the hunter's report on every tape; calibration against the owner (4d) |
| Agents report feelings they did not have | Claims tied to frames; behaviour measured from the tape; critics who did not play |
| Blind testers stop being blind | They are sessions with one tool and no repository. Checked by the integrator, not trusted |
| Five teams, five games | One level finished first (phase 2); the six pillars; one storyteller; one integrator |
| The snapshot runs out (about 0.5 KiB spare) | An allowance set in phase 0; world state as bits; per-level state in the lore |
| "Living" creatures cost too much (two monsters and 32 small bodies live at once, one hunt at a time) | Sleeping creatures are already a function of the frame number, drawn without being simulated. Ambient life (W1) is built the same way and only wakes into the simulation near a player |
| Versus slows or shifts | §6: a budget, a check, pins |
| Real pictures are too slow to use | Measured on day one; the quick eye does not depend on it |
| The story is filler | It is optional by construction (§3) |

---

## 10 · What the owner decides before this starts

1. **The five levels and the fork** (§2): right list, right order?
2. **The Needle as the spine**: yes?
3. **Story** (§3): three spines to choose from in week 2, or leave it out for now?
4. **Stronger model for the six lead seats** (§7): yes or all Sonnet?
5. **The owner's time**: twenty minutes for the first calibration, then half
   an hour a week. The plan leans on this more than on anything else in it.

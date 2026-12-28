# Intent: what the owner wants, and how they want it built

This page is the owner's direction, one or two lines each, newest ruling winning. Quotes are the
owner's words. A line marked MINE is the coordinator's reading, not the owner's. Each entry points
to the fuller record. Read the section that bears on the work in hand before briefing anyone.

**Where the full record is:** the accepted plan,
[`docs/design/plans/world-engagement.md`](../design/plans/world-engagement.md) (dated rulings from
§2g on); the game's identity, [`docs/design/intent.md`](../design/intent.md); the first hour,
[`docs/world/first-hour/direction.md`](../world/first-hour/direction.md); the coordinator's log,
[`docs/world/status/coordinator.md`](../world/status/coordinator.md) (grep a date or a word).

## 1. How we build (method)

- **Build the thing that builds the thing.** "We write a generator for creatures. We will do the
  same for places, leaning on the lessons of the underfall. If the generated creature isn't good
  enough for a first fight, we improve the generator." (2026-12-27; first said 2026-12-17, plan
  §"the creature generator".) Never hand-shape one instance; improve the generator and show its output.
- **Point at done work; do not ask for it again.** Before asking anyone to search for or build
  something, look it up in this index. (2026-12-27: the reason this index exists.)
- **Animals are judged with their full skin.** "Animal proposals are judged with full skin."
  (2026-12-27.) Box or skeleton pictures are for debugging only. See [creatures](creatures.md).
- **Generated animals are to reach the quality of the hand-written ones,** so every judgment and every hand
  tuning of one is recorded for calibration (2026-12-27):
  [`calibration.md`](../world/creatures/generator/calibration.md).
- **The index states the current state only.** "The index is not a history"; what is stale in the repository is
  cleaned up, not catalogued (2026-12-27). [MAINTAINING.md](MAINTAINING.md).
- **The camera pulls in as the eye nears the floor, not at an angle** (2026-12-27): "it doesn't pull in at 0 degrees
  but as the camera itself gets close to the floor. The intent is that the camera never is inside the floor, but it
  is still possible to look up." ON BRANCH `claude/world-engine`: [engine/camera.md](engine/camera.md).
- **Code quality is isolation first, then self-documentation; stale prose is a bug; the core is an engine the game
  is built on** (2026-12-27). The owner's words and what follows from them: [code-health.md](code-health.md).
- **Someone owns operational efficiency, or everyone does** (2026-12-27): [code-health.md](code-health.md).
- **Build by algorithm, then tune.** A place is filled by rules with knobs, as the great wood was,
  then adjusted. See [places](places.md).
- **Many cheap throwaway ideas, tested, then cut.** "Throw a bunch of things at the wall, spawn
  agents to see what was interesting... cut all the stuff that didn't work." (2026-12-12.)
  [`docs/world/lures.md`](../world/lures.md).
- **The smallest GOOD change.** Do what was asked, add nothing unasked (no second system, no rework
  nobody asked for); but "the smallest possible change and the smallest good change are different,
  and we need good" (2026-12-27). What a player sees is drawn, not a word of text.
- **Script first for courses.** "A known fast script around which the targets are placed. No out and
  back." No machine search. See [first hour](first-hour.md).
- **No part is complete until it is performant.** Plan §7f; budgets in [engine](engine.md).
- **Evidence before a call.** Pictures and films are sent to the owner as work lands, with faults
  listed; the owner cannot open branch paths, so files are sent, not paths.
- **Save often.** Every step that works is committed and pushed.

## 2. How we talk and brief (communication)

- **Plain full sentences with an actor.** "I will send you a still when ready", never clipped lines
  or coined shorthand ("fifth courses", never "fifths"). The owner calls the clipped style
  "AI pseudoprose" (2026-12-27). Player-facing text is an instruction with a plain verb.
- **Precise diction and exemplars in briefs.** Quote the owner's words first, unchanged; use exact
  terms; give one right and one wrong example; mark readings MINE.
  [`docs/world/first-hour/courses/dictionary.md`](../world/first-hour/courses/dictionary.md).
- **Do not turn an observation into a counted rule.** "Signs of intent" is a tool in the box, not a
  quota per place (2026-12-19).
- **Old hard rules were guards.** "No cooldowns", "everything skill-gated" guarded against power
  over skill; argue from the purpose, not the wording (2026-12-20).

## 3. What the game is

- **The fantasy is the hunt.** "Your objective is to hunt monsters"; Monster Hunter-like
  progression in regions tacked together; a kingdom for contrast (2026-12-23, plan §"the fantasy is
  the hunt"). Hunts are "inspired by whaling expeditions" (2026-12-25).
- **The player is a low-level recruit** of a hunters' expedition, guided by a chain of command; not
  a prisoner (2026-12-23).
- **The near goal:** "an hour of gameplay that I want to play and find compelling, then make that
  hour something my brother will want to play too" (2026-12-23).
- **You build a character and fight with it.** No class switching in play; fast switching is a
  developer feature (2026-12-24).
- **No waste.** No redundant moves; advancement is a difference in kind, never "bigger"
  ([`docs/design/intent.md`](../design/intent.md) §1).
- **Abilities are big moves with a low execution floor;** intricacy stays in the clicks (2026-12-22).
- **"No bulwark ever. It isn't a real class."** It appears nowhere; no movement is sized to it.
- **Combat looks the same both ways:** a hit is drawn the same on a player as on an animal; one code
  path (soft guideline; the coordinator decides what applies to both) (2026-12-25).
- **Animals follow the classes' rules of magic;** people learned magic from creatures.
  [`docs/world/creatures/magic/`](../world/creatures/magic/).
- **Not decided; do not build:** a gathering system, monster training, hunter ranks, a survival
  subsystem, breakable walls gated by hit size (a future idea), live world change.

## 4. The world and its places

- **Start from what draws the player in; design new.** Existing valley places and old creatures are
  mechanics proofs. "Expect to more than 10x the creatures, each more detailed" (2026-12-06).
- **Hearth and the valley are scrap.** "Hearth sucks... not hearth, and not the valley. We will pick
  the valley apart for scrap to make a better world" (2026-12-26). Put nothing new there.
- **The pull is "what's up there / out there",** resisted by challenges, paid at once (2026-12-12).
  Reward going up; show climbs just out of reach with something visible on top (2026-12-19); but
  "not everywhere... the open areas need to be interesting as well" (2026-12-23).
- **The opening is the Underfall:** a roofed pit; one objective, the waterfall, then up and out in
  10 to 15 minutes; restricted free roaming (plan §2g and §"the Underfall is the intro").
- **"The mainline path needs to be blindingly obvious."** A dying hunter giving orders; no gate on
  the exit.
- **Start dense;** add space only where things crowd. "Interesting rather than big."
- **Natural terrain has a natural shape;** no box edges. **Ground is intricate:** grass, bushes,
  trees, boulders. "Real life is intricate."
- **A climb is paced, not shortened:** checkpoints, stretches that carry you; a clean run about one
  minute (2026-12-23). No slow climbing: "climbing means jumping and dashing." **Every ledge is
  grabbable.**
- **Teeming and alive.** Reuse animal kinds within a place, cluster social ones; a standing pool
  that refills; some animals not hostile (2026-12-24).
- **Water rulings, the columns as giant trees, crystals on the ceiling:** plan §2g.

## 5. The first hour (see [first-hour](first-hour.md) for state)

- **THE OBJECTIVE (2026-12-27): "We need the first hour of gameplay complete and tight, that is our objective right
  now, and everything including and after the 'recruit...' is the first hour of gameplay."** What is paused is only
  the intro scene, "as in everything before 'recruit, you're alive. Good'". "The class choice is after that, as is
  the monster under the underfall that is part of gameplay."
- **The recruit is its own class** (2026-12-27): "The recruit is its own class, otherwise this turns to spaghetti.
  Code and concept need to be 1:1, and the game needs a proper system for changing one class to another (class
  advancement is this, the progression is not arbitrary)."
- **The game told in prose, both ways, so agents can judge feel without the owner** (2026-12-28). The fault: "neither
  you nor the subagents have good sense for spatial problem solving ... a lot of time and iteration to rediscover
  basic concepts like 'put it higher'. The courses canonical paths are pretty meh ... pauses and the use of two moves
  where one would do"; on creatures "The AIs fixate on true details but miss the intuitive picture: is this about
  right, what does the body plan say about the movement". The answer: "some intermediate layer, a prose to game
  element transformer and the inverse". "The prose mode needs to have flags for various things being evaluated, among
  them screen placements for things that are rendered ... evaluate how the screen looks at each moment in prose
  without an image. We use sensible defaults and opt in or out flags". "True spatial distances also need to be in
  play." "Your proposal is to offer a logic puzzle. That is good. I also need it to offer a novel ... A game is the
  story its motion tells, moment to moment including the impact a move has ... That description is the feel, and a
  tight loop without me in it, where I set the intent, you clarify the feel, then the AI can self correct ... on
  every front: creatures, moves, story". The test: "some reason to believe that the 'how will it feel when someone
  plays it' question will be in the affirmative". "It needs to be low token cost." STATE: [streams.md](streams.md).
  The unit is the VERB, not pairs of moves: "Verbs are better, and the net of the verbs as a story is part of the
  moment to moment feel. 'demanding', 'punishing', 'precise', 'interesting', 'basic', 'boring', 'engaging', etc.
  Another part is the visuals: a jump over a pit feels different than a jump over the floor, even if both are a kill
  plane. The third part is the world itself, what the geometry forces and allows, what the creatures forecast and
  demand in response, and what the world does in response to you." A synthesis of the best outside writing on game
  design, feel, storytelling and engagement is ORDERED ("distilled, recorded, and applied to our current rig
  workstream. This is the time to get this right"), and anything in it broader than this stream is reported to the
  owner "with a plan for how it plays into what we're doing".
- **Refactoring is queued until there is real feedback** (2026-12-28): "Queue the refactoring. This is a moment to
  incur some tech debt. Some of what we built may get scrapped, so let's get it live now and refactor after we get
  real feedback". The queue is [code-health.md](code-health.md) "Hot spots"; new work still follows the standard.
- **Room on the network for more classes** (2026-12-27): "Add a little extra room in the network for classes. It
  will be needed when and if we tackle subclasses." OWED by the engine seat ([engine/open-work.md](engine/open-work.md)).
- **The class is chosen at the top of the waterfall** (2026-12-27): "Yes I do want class choice at the top of the
  waterfall".
- **THE CURRENT GOAL (2026-12-27): the first hunt and the training courses, then playtest.** "let's get the first
  hunt and the first few training courses done ... then I think we can reasonably turn it loose for playtest to see
  how it lands, so we've got the intro to the classes and the first of the core cycle of the hunts in place."
- **The challenge courses are the class tutorials** (2026-12-27): "The challenge courses will become the actual class
  tutorials, with an incentive to practice of getting gold on all of them." They teach "the main class mechanics (so
  shadow reaver jump out of dash, structure jump, third attack holds for champion, dash to scythe, and dual mage
  jump out of chain and its holds) and the general fine points of each of the classes (so long vs short clicks,
  jump vs not attacks, and so on)" ("Dash to scythe is the blood mage"), and "all the concepts from the old tutorials covered at some point in one of
  the challenge courses."

- **Order of play (2026-12-26):** the pit, class choice at the top of the waterfall, you appear at
  the kingdom with no journey, challenge courses, one small fast first hunt. The intro scene is
  PAUSED, not dropped.
- **Challenge courses** are timed target courses at "a camp outside city walls"; all clicks given
  at once; best times kept; medals gold, silver, bronze "with gold at the best bot time", drawn.
- **What a basic course (the first four) may need:** clicks and "anything that is click +
  something" (jumping attacks, shadow dash, updraft). No ability (Rush, the pole vault). The Dual
  mage's both-buttons move stays off the courses. Anything needed is explained on screen.
- **A fifth course per class** "with some moderate challenge to complete it at all"; hard courses
  "need to explain how to do the movement".
- **Elementalist courses must be dynamic,** never short and static.
- **The first hunt** is "the player's license to go explore"; its quarry is generated, "a generic
  and simple exemplar fight", with a few smaller ones of its kind around. The owner's pick of
  2026-12-27 is seed 33:5 ("between a dinosaur and a mantis").
  Its look, in the owner's words: "looks better with the frill all the way around. It reads more triceratops";
  the eyes "aren't on the frill"; the head "a little lower so the frill is vertical. This is a charging beast so
  give it horns. Its shoulders are large but its hind legs are smaller, like a buffalo or something that digs,
  implying it may (may) rear and slam too. Other than that, I think it looks fine for a first cut" (2026-12-28).
  THE ORDER in that is two things only: tilt the head and frill down, and add horns. The shoulders and hind legs are
  the owner describing the animal as it is, not a change: "All you were supposed to do was lower its head and frill,
  as in tilt them down, and add horns ... It should have been one number tweak (head pitch) and a few minor
  inclusions for horns. Should be fast. And no color change." (2026-12-28, after the coordinator briefed a rebuild.)
- **Generated animals in open daylight** should lose the insect and spider forms, which "read
  strange" there and "feel repetitive more quickly"; a review to cluster like animals and add
  missing body types (lizards, crocodilians, moles) is owed "at some point" (2026-12-27).

- **The owner played the Underfall and the waterfall climb (2026-12-28).** What works, in their words: "the underfall feels
  quite good now. There's a sense of wonder and interest finding animals that turn towards you, and it makes the walk feel
  shorter as you see what they'll do and try to skirt or fight them"; "I love the idea of reusing the champion's weapons as
  a solo thing so the player gets to touch it in isolation"; "little outposts of interest"; the climb "feels nice good to
  do, not too punishing but a little sense of risk"; "nothing is a setpiece, a waterfall you see in the distance is a
  promise, not a pretty picture" (their "no waste", for the world). What is OWED from it, in their words: the monsters'
  "spacing doesn't feel natural. Like there's a monster every couple of meters ... there are no species clusters"; "The
  shelves at the start need to be made into more of a collapsed rubble pile per our proposed intro"; "introduce the bag
  system a little better"; "I wasn't clear on how to get the morph"; the seed pods "a more obvious way to utilize them for
  someone just touching the game" (they jumped into one over the edge only because they knew what it was); "The
  transition up through the hole of the waterfall is quite framy too, whole game slows down as I move through the hole".
- **The eight kinds of fun, defined for this game** (2026-12-28): "That would be excellent to define for this game, so that
  all design decisions stem from it." A ranking is PROPOSED to the owner, not settled.
- **Creature modes** (2026-12-28, FLOATED, not ordered): a rage state as "a binary change that qualitatively means 'more
  fighty' but changes the fight in a way that is more than just a dial. It might have a place, it might be on some
  creatures or all, and there might be other modes per creature too: in heat, territorial, guarding a child, etc. This
  might help to give depth, as long as we keep it intelligible."
- **Structure jump course** (2026-12-28): "I don't care on the structure jump, pick what you think is right per the intent
  of teaching the player how to play the class and we'll playtest it." The coordinator's pick: the jump carries her up to
  a high place she could not otherwise reach, with the target close by there. **A check of a finished course by machine is
  allowed**: "Testing a finished course is fine." (Searching for a route by machine is still not.)

## 6. What the player sees (see [first-hour](first-hour.md), [look-and-sound](look-and-sound.md))

- **Damage numbers:** one stream on the body struck ("the waterfall"); from Ragnarok Online take
  only the start position and the shared path. A "!" marks something the player registers as their
  own skill. "No new numbers locations until I say so." Running total: one per player, top of
  screen. [`docs/world/numbers/special-hits.md`](../world/numbers/special-hits.md).
- **Generic hit signs stay simple;** no thrown debris on ordinary hits.
- **Hints** sit in the lower middle above the move tiles and read as plain instructions.
- **Characters and their look:** [`docs/design/cast-look.md`](../design/cast-look.md) holds the
  owner's rules.

## 7. How the fleet is run (see [operations](operations.md))

- **Leads only steer; work is done by cheaper workers.** New leads use the model the owner named on
  2026-12-27 (recorded in the coordinator's log). The coordinator makes "reasonable conservative
  decisions", says so, and the owner may overrule.
- **Usage:** stop at 90% of the five-hour window and 98% of the week; read the meter only on turns
  that already happen. If a lead fails on a usage limit, stop everything and tell the owner.
- **Builds:** any build over ten minutes is reported as a BUILD ALERT the same turn.
- **Pull requests to main only when the owner asks;** the full page test runs before main.
- **When a permission check refuses an action, do not work around it;** tell the owner.
- **Deleting local files in the cloud containers is allowed** (never anything on GitHub; save
  unpushed work first).

## Keeping this page true

Add a line the same turn the owner gives direction, with the date and their words. When a ruling
replaces an older one, change the old line; do not leave both.

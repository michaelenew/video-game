# Intent: what the owner wants, and how they want it built

**2026-12-30, owner.** [Fights worth coming back to](intent/fight-feel.md) governs fair contact, attack animation, physical impact and encounter review.

**Owner playthrough, 2026-12-30.** [First job and the freedom to hunt](intent/first-job.md) supersedes the early player ability grant. The owner decides when to restore abilities. **Owner direction, 2027-01-02:** [the focused week](intent/focus-week.md) sets the order of work and what waits. After playing it (2027-01-02): 45 to 55 minutes to the advancement, the first hunt earns the class as the Recruit, a more threatening Underfall: [the owner's words](intent/first-hour-length.md).

**2026-12-30, owner.** [Living design intent](../design/intent.md) governs character and world decisions. [Player affinities](operations/affinities.md) govern how we vary perspectives over time.
This page is the owner's direction, one or two lines each, newest ruling winning. Quotes are the
owner's words. A line marked MINE is the coordinator's reading, not the owner's. Each entry points
to the fuller record. Read the section that bears on the work in hand before briefing anyone.

**Where the full record is:** the accepted plan, [`docs/design/plans/world-engagement.md`](../design/plans/world-engagement.md) (dated rulings from
§2g on); the game's identity, [`docs/design/intent.md`](../design/intent.md); the first hour, [`docs/world/first-hour/direction.md`](../world/first-hour/direction.md); the coordinator's log, [`docs/world/status/coordinator.md`](../world/status/coordinator.md) (grep a date or a word).

## 1. How we build (method)
- **2026-12-30, owner.** [Coordinator mandate](coordinating.md). “The top level chat is the coordinator unless I (the owner, user, whatever) assign it a different role” and “the coordinator owns the right roles and sign-off procedure being enforced.” Standing personas apply across changes. “This is a game, the bar is interest and quality, and the default is that the agents achieve those as far as they can without me. I will specify when I am okay with half measures, it should never be assumed.” [Scope every note](MAINTAINING.md#scope-every-note).
- [2026-12-29 opening review](intent/intro-review.md) assigns a standing sound lead and records the owner’s direction on danger, surprise, churned earth and collapse.

- **2026-12-29, owner.** [Standing principles and exact words](principles.md) govern repository memory, contextual text, the wreck, combat roles and class progression.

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
- **Someone owns operational efficiency, or everyone does** (2026-12-27); **2027-01-02, "The page test is a bottleneck ...
  The imperative should be in the repo to prevent exactly this scenario: waiting on builds and tests instead of working":** [code-health.md](code-health.md#operational-efficiency) (his words in full, the rules, the times; targets proposed).
- **Build by algorithm, then tune.** A place is filled by rules with knobs, as the great wood was,
  then adjusted. See [places](places.md).
- **Many cheap throwaway ideas, tested, then cut.** "Throw a bunch of things at the wall, spawn
  agents to see what was interesting... cut all the stuff that didn't work." (2026-12-12.)
  [`docs/world/lures.md`](../world/lures.md).
- **The smallest GOOD change.** Do what was asked, add nothing unasked (no second system, no rework
  nobody asked for); but "the smallest possible change and the smallest good change are different,
  and we need good" (2026-12-27). Show by default. Apply the [contextual text rule](principles.md).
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

- **Opening exchange** The owner wants the tail to fight back before capture. On [the return sweep](first-hour/intro-scene.md#the-return-sweep) the Champion meets the blow with Clash and the Reaver baits, dodges and earns Lever. See the [ruling and rehearsal](first-hour/intro-scene.md#before-the-pin). **Opening film (2026-12-28)** “The rule for the cutscene is that it should be a recording of a real fight. Not every move and detail must be set, but it must be a real monster and real abilities we intend to build, and we should build the parts of them we need to use in the cutscene. That includes the real creature, its burrowing, all the mid high level abilities used, and so on”. See [fight and outstanding mechanics](first-hour/intro-scene.md).
- **THE OBJECTIVE (2026-12-27): "We need the first hour of gameplay complete and tight, that is our objective right
  now, and everything including and after the 'recruit...' is the first hour of gameplay."** The earlier pause covered only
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
  the kingdom with no journey, challenge courses, one small fast first hunt. The owner on 2026-12-28 scheduled the full intro, character builder, abilities and remaining world work after the playable handoff. See [first-hour delivery](roadmap/first-hour-delivery.md) for their words.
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

- **The owner played the Underfall and the climb (2026-12-28).** Works: "a sense of wonder and interest finding animals that
  turn towards you"; the Champion's weapons reused solo; "little outposts of interest"; the climb "not too punishing but a
  little sense of risk"; "a waterfall you see in the distance is a promise, not a pretty picture". OWED, their words:
  monsters' "spacing doesn't feel natural ... a monster every couple of meters ... no species clusters" (group kin with open ground between, `homes::KNOTS`); "The shelves at
  the start need to be made into more of a collapsed rubble pile per our proposed intro"; "introduce the bag system a
  little better"; "I wasn't clear on how to get the morph"; seed pods need "a more obvious way to utilize them for someone
  just touching the game"; "the hole of the waterfall is quite framy ... whole game slows down".
- **Feel, fun, failure, juice, medals, the rig, the morph, what follows the first hour** (2026-12-28): RULED, on
  its own page: **[intent/feel-and-fun.md](intent/feel-and-fun.md)**. **Creature modes** (rage, in heat, territorial, guarding young) are FLOATED: [roadmap](roadmap.md) 5.
- **Structure jump** (2026-12-28): "pick what you think is right per the intent of teaching the player how to play the
  class". Picked: she lands somewhere high, the target close by. **"Testing a finished course is fine"** (no route search).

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

- **Review and delivery (2026-12-28).** Keep [gameplay and cinematic objectives](streams.md) moving in parallel. “Make sure all the game design work from the Index is on gameplay threads. Make sure you're making good use of prose to judge and refine the opening cutscene” “Make sure changes are exercised (used) by agents to verify their correctness, including the prose harness and building any new needed tools on the harness.” Review pictures alongside runs. The owner authorizes merging this work to main as it passes review.
- Leads steer and workers implement, explore and verify. The coordinator makes “reasonable conservative decisions”, says so, and the owner may overrule.
- **Builds:** any build over ten minutes is reported as a BUILD ALERT the same turn.
- **Pull requests to main only when the owner asks;** the full page test runs before main.
- **When a permission check refuses an action, do not work around it;** tell the owner.

## Keeping this page true

Record enduring owner direction in the same turn, with the date and relevant words. Follow [the scope rules](MAINTAINING.md#scope-every-note). Replace superseded guidance.

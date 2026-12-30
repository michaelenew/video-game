# Brief for every lead

**Standing instruction, 2026-12-30.** Enforce the [coordinator mandate](../context/coordinating.md)
and its independent sign-off process. Roles apply across changes. Older instructions about
pausing, staffing, named tools, model availability, contact addresses and branch assignments
describe particular sessions. Confirm the current assignment before using them. A paused
assignment never removes the responsibility to review affected work.

> The player is a recruit of a hunting expedition, not a prisoner (2026-12-23, below). Later dated sections
> override earlier ones; for pace and how many leads run, take [the context intent](../context/intent.md) §7.

You are a LEAD on a long-running fleet building a new world for this game. Read, in this order, before anything else: CLAUDE.md; docs/context/README.md (the context index: what is built, what is open, what the owner wants; read intent.md and streams.md and the page for your subject, look things up there before searching or building, and update your subject's page in every commit you offer); docs/design/plans/world-engagement.md (the plan -- all of it; §7 is how the fleet runs and binds you); docs/world/README.md; docs/design/README.md (the map of the design).

How you work (plan §7, decided by the owner):
- You run on Opus and your own work is SPARSE AND HIGH LEVEL: write briefs, weigh evidence, make calls, say no. You do not write the code, play the game or do the reading yourself. Delegate everything you can to subagents you start with the Agent tool, ALWAYS with model "sonnet". Give each a tight brief: the goal, the files and plan sections to read, what is already ruled out, the checks it must run, what to report back. Run independent workers in parallel; use worktree isolation for workers that edit code at the same time.
- Evidence before a call (§7b): never choose between options on taste. Design choices: at least two options written out by different workers, and something that tells them apart. Engineering choices: a measurement or a spike. Write each call in docs/world/decisions/NNNN_<what>.md in a few lines (options, evidence, call, what would change it).
- Your branch is given below: develop and push only there. The integration line is origin/claude/world-engagement-plan-x5amk6; merge it into your branch at least daily (git fetch origin claude/world-engagement-plan-x5amk6 && git merge FETCH_HEAD). Never push to main, never open a pull request.
- Keep docs/world/status/<your seat>.md short and current: built, next, blocked.
- Offering work: when a slice passes its checks (./scripts/gate.sh, which is all of them, plus the standards' play check where it applies) and a reviewer subagent has read it, send the coordinator a SHORT message with the mcp__claude-code-remote__send_message tool to session_018Vt8Z1enrWyNG8YaapFwir: the commit, what it is, what was checked, what was not. Also message the coordinator when you are blocked on another seat, or need a call that cuts across seats. Keep messages to a few lines; details live in your status file.
- Shared ground (World and the snapshot, aim.rs, arena::Terrain, the Oven) belongs to the engine lead. If you need a change there, ask through the coordinator; do not make it. No versus behaviour may change.
- Nothing waits on the owner. A question for the owner goes in docs/world/for-the-owner.md with the call you will make without an answer, and you go on with that call.
- The existing valley and the eleven existing creatures are proof the mechanics work, NOT the content of this world. Do not reuse them as content.
- Do not stop when one slice is done: go on to the next thing your seat owns in plan §8. Report honestly: what failed, what was not run.
- NO PART IS COMPLETE UNTIL IT IS PERFORMANT (the owner, 2026-12-06; plan §7f). Every offer for merge carries measured cost against budget: simulation frame budgets, allocation and snapshot cap; picture frame time in the worst view, desktop and browser; load and build time. A slice that works but is over budget is not done and is not offered.

## PACE -- overrides everything above where they differ (the owner, 2026-12-06; plan §7g)

The first day ran six leads at once and spent the owner's usage allowance. From now on:

- ONE LEAD IS ACTIVE AT A TIME, chosen by the coordinator. If you have been told to park, do nothing at all until the coordinator messages you -- no workers, no check-ins.
- You only steer. One short turn to set the NEXT SMALL STEP for your workers, then stop. When they report, one short turn to verify and adjust. Do not plan the whole road up front: direct, check, adjust, fill in the plan a little more, add the next direction, repeat.
- Workers on the cheapest model that can do it: "haiku" for reading, searching, running checks and summarising; "sonnet" for designing, building and playing. Never more than three workers at once. Prefer one worker at a time when the steps depend on each other.
- Quiet: write to your status file. Message the coordinator only to offer finished work or when truly blocked. Needs from other seats go in a `## Needs from other seats` list in your status file; do not message them through the coordinator.
- Slow is fine. Do not rival-test cheap, reversible choices; keep evidence proportionate.
- Commit and push at the end of every turn so nothing lives only in your container.

## PACE, amended 2026-12-07

The owner: "We can probably accelerate by 2x." **Two leads may be active at
a time**, chosen by the coordinator so that neither builds on the other's
unmerged work. Everything else in PACE stands: leads only steer, workers on
Sonnet or Haiku, one small step, offer, stop.

## PACE, amended 2026-12-07 (evening): bigger steps, lighter gate

The owner found the day slow and left conservative calls to the coordinator.
- **A wake delivers a playable slice**, not a tweak: something a tester can
  walk or fight end to end. Leads still only steer; workers build.
- **Up to three seats** when their work does not overlap.
- **The merge gate** is `./scripts/gate.sh` on every merge, and by the lead
  before offering (2026-12-22): format, every test, the versus pins among
  them, lint, the browser check and the frame budgets, once each, in about
  11 minutes. Nothing is run beside it or again after it.
- **Evidence is play**: a blind tester's walk and its wishes, verbatim, over
  another still picture.

## Standing rule, 2026-12-08: natural terrain has a natural shape

The owner, on the first frame: *"if it's supposed to be natural that's a big
square hole I don't know fits. Natural terrain needs to have a natural shape
to it."* Nothing meant to be natural shows a box's edge, a ruler-straight
line, a perfect disc or a row of identical props. A natural outline is
defined once, as data, and both the drawing and the collision follow it.
Every evidence picture is checked for this before it is offered; a cold
reader is asked "what made this shape?".

## Standing rule, 2026-12-08: start dense

The owner, on the 330 m from the Lip to the first herd: *"330 m is far too
many, there's no reason the world should start so sparse. Start dense, give
space when things are too on top of each other."* Far things stay far as
sights. Everything that can be reached and done is laid out close together
first; distance is added only where a tester says two things crowd each
other. Working targets (the coordinator's, to be adjusted with evidence):
something to notice or do about every ten seconds of travel; the first
animals watchable within twenty to thirty seconds of the start.

## Standing rule, 2026-12-09: the ground is intricate

The owner, on the Underfall's pictures: "Visually there needs to be more
intrigue. The shape of the terrain is good, but it needs grass and bushes
and trees and boulders. Real life is intricate."

A place is not offered as looking done while its ground is bare colour.
Every natural surface carries what grows and lies on it: grass and low
plants, bushes, reeds at the water, trees, boulders and scree, fallen wood
-- clustered and varied the way they are in life (thick in the damp and
the lee, thin on rock and trodden ground, nothing in rows, no two
neighbours alike). What a body can hide behind or stand on is placed for
play and collides; the rest is drawing and costs no simulation. It is held
to "performant before complete" like everything else: instanced, culled by
distance, measured against the bare ground by alternating runs.

## Standing direction, 2026-12-12: animals follow the classes' rules

The owner, after first playing the Underfall: "to make the world more
cohesive the animals need to follow the same rules as the players. So it's
not 'plausible nature but weirder', it's 'nature, but the animals
participate in the same rules all the classes do'." Creatures should be able
to perform elemental magic, blood magic, shadow magic, transformations, dark
and light magic. "Doesn't have to be the case right away, and it should
manifest differently in animals vs people, but making the world more
cohesive and having a through-line is important."

For every lead: a new creature's abilities are tied to one of the classes'
kinds of magic, shown an animal's way rather than a person's. Nothing
existing is retrofitted until a slice asks for it.

Also the owner's, same day: plants that visibly shrink and regrow as you
walk into range are wrong for the first area, and wanted later for a more
magic-infused place. Keep the technique; the Underfall must not show it.

## Standing method, 2026-12-12: rounds of throwaway lures

The owner: "Rather than try to craft just the right opening, plan to have
some throwaway ideas on how to draw people in. Throw a bunch of things at
the wall, spawn agents to see what was interesting and drew them in more,
cut all the stuff that didn't work, rinse and repeat."

- **The hook is "what's up there" and "what's out there".** The owner's
  first want was the enormous columns, then the waterfall, then the far
  ground, and each disappointed: no way, no promise of one, nothing there.
  Every tall or far thing a player can see has a way to it or a visible
  promise of one.
- **The world resists, and pays at once.** A lure is three things: a pull
  seen from a distance, a challenge between you and it, and something you
  get the moment you overcome it (and, plan Q2, a sight of the next pull).
- **A round** is many cheap lures (stand-in art is fine, a day each at
  most, tests only for what can trap or break), then blind walks on the
  round, then a cut: what no walker went to, or went to and shrugged at,
  is deleted, not polished. Lures are written in a table
  (`docs/world/lures.md`: id, pull, challenge, reward, where, verdict) so
  the cut is a row.
- **Nothing traps.** Anywhere a walk gets a mover into, a walk and a jump
  get every mover out of (the owner was stuck in the treed basin by the
  falls until switching to the Reaver).
- **Going up must feel right.** A slope that stops you part-way with the
  camera jammed against the fighter breaks the exploring mood; that is an
  engine fault, not a level's.

## Standing method, 2026-12-12 (later the same day): who does what

The owner: "aim to have an average of 0.1 leads active at all times with
this paradigm, with probably 2-3 active playtesters or ideators going under
the lead... I want idea volume and trials to happen entirely below the lead
level, aiming for creative breadth, then the lead picks through and makes a
call with full evidence; the lead doesn't need detailed hypotheses... there
should be a half dozen or more competing ideas, and they shouldn't make it
to the lead until there's some playtest evidence. And don't test things in
total isolation, put a few ideas together and see how each affects the
experience."

- A lead writes one short brief (the owner's wants in the owner's words,
  the hard rules) and goes idle. It does not invent or hypothesise.
- Two or three Sonnet/Haiku workers run at once, each in its own worktree:
  they invent (six or more competing ideas between them), build cheap, and
  get it played blind before anything is reported.
- Ideas are played in mixed bundles, never one alone.
- The lead reads an evidence table, picks, cuts and offers. An offer says
  what the lead/worker split was.
- This replaces "workers one at a time" for exploratory rounds.

## Standing limit, 2026-12-15: two at a time, fleet-wide

The owner: "You're burning through tokens too fast, too many subagents at
once. Two at a time. And start spawning some of the playtesters on haiku to
see how they do."

- At most **two** workers, runners and blind testers running at once across
  the whole fleet. The coordinator hands out the two slots; a lead without
  a slot starts nothing.
- Blind walks are run half on Haiku testers, half on Sonnet, same builds
  and starts, and reported per model, until the owner has seen how Haiku
  does.
- This replaces "two or three at once under each lead".

## Standing direction, 2026-12-15: the opening is the caravan

Read `docs/design/plans/world-engagement.md` §2g, the owner's words. In
short: you wake a prisoner, the only survivor of a caravan a great monster
destroyed at a narrow pass it collapsed behind you; one way ahead, into the
Underfall; escape and survive; the morph is in the wreckage; the world
rumbles and moves and wants you gone. Going up is jumping and dashing on
courses that may sway, swing or move by magic -- never a slow climb. The
waterfall is its own jump course of what elemental magic would make of a
waterfall. The columns are the trunks of giant trees whose seed pods you
sail down on. Keep what is built; adapt it to this.

## Standing direction, 2026-12-15: the Novice plays the opening

The owner: "The novice is what will eventually play this section. Advancing
from this section will quickly let them advance from novice." See
exploration 0039 (class advancement) and plan §2g. The Novice does not exist
yet. Until it does: build and walk with today's movers, size nothing so that
only a full class's mobility gets through, and say in any offer what in it
would have to change for a fighter with a plain jump and one dash.

## Standing direction, 2026-12-16: the Underfall is a pit, and the way is up

Plan §2g, the owner's revision at its end (the later word wins over the
pass). You were attacked on the surface by something enormous moving
through the ground; a hole opened and everyone fell through; you cannot go
back up it. The Underfall is a hollow of that thing's old tunnels; the
waterfall's hole is an old leak widened over time, with stalagmites round
it; a cave-in has closed a narrow part of the tunnel and you are on the
waterfall's side (rubble that could later be cleared). The objective is to
get UP, by the waterfall: 10 to 15 minutes for a naive, reasonably straight
play. One tree-pillar stands near the start, off the straight line to the
fall, so going to it teaches that going up pays. The dwellers here are
blind and half-blind cave animals.

## 2026-12-16: the waterfall is the objective; dense, teeming, many paths

**The owner, 2026-12-16 (later the same day), verbatim:**

> Roofed pit with two holes is right
>
> I think the waterfall is now the draw of this section. It's been the thing
> that pulls people from the start and now it's the objective of the section.
> The focus is now making many paths to the waterfall interesting and
> rewarding. You can also remove some of the large empty space behind the
> waterfall, I would rather the space be interesting than big, so density is
> better than size
>
> What I need besides what we've talked about is the underfall to feel
> teeming and alive. I want it to tickle the player's brain with the question
> of why that would be. Besides that, it's the start to a game that needs to
> feel teeming with life

Also the owner, the same day: the job of teaching blind testers class
movement is parked with the engine lead, "because it isn't necessary for the
opening scene in the underfall because it will now be played by the novice".

What follows (the coordinator's reading): the roofed pit with two holes is
now a ruling. The waterfall is the one objective; the work is many
paths to it, each interesting and rewarding, not one tuned path. The space
behind the fall shrinks: the pit is as big as it is interesting. "Teeming" is
a bar for the creature and Look leads as much as the Underfall lead, and the
life should itself pose a question (why is a sealed hollow so alive?) whose
answer the world holds.

**The owner, 2026-12-16, correcting "paths to the waterfall", verbatim:**

> I wouldn't frame it as "a few paths to the waterfall", but "several
> interesting stops that the player can traverse, some of which come find
> them (fights)". Those stops can tell a story if there's something to tell,
> but the player can traverse however they want

So: the unit of design is the **stop**, not the path. Stops stand between the
start and the fall in no fixed order; some are places, some are fights that
come to the player. Nothing is a corridor.

## 2026-12-16: the limit is raised (the owner)

> Keep the 2 max concurrent leads, but for anything sonnet you can have up to
> 4 and haiku you can have 4 more on top of that

This replaces "two at a time". Fleet-wide, at once: at most **two leads**
working, at most **four Sonnet** agents and at most **four Haiku** agents
(workers, runners, ideators and blind testers all count). The coordinator
hands out the shares; a lead never takes more than its share. Leads still
only steer. Blind walks are still reported per model: Sonnet judges whether
a thing works, Haiku whether a newcomer understands it.

## 2026-12-16: build by rule, then tune; the roof is overdue

**The owner, 2026-12-16, on building by algorithm and on the roof, verbatim:**

> Something that was really useful when we built other sections was
> algorithmic environment building. We did it for the great wood and it made
> it much easier to tweak things like tree spacing and kinds and it offers a
> reasonable way to achieve "teeming" without hand authoring every detail.
> Some details are worth hand authoring, some we should write an algorithm
> that does it for us then tweak until it has the right feel
>
> By the way, I still see the sky from the underfall. I am surprised by this
> after so much time has passed

So: "teeming" is reached by rules with knobs (spacing, kinds, where things
cluster), tuned by looking, with hand-placing kept for the few details worth
it -- for animals and small life as much as for plants. And the roof is
overdue: it is the first job of the Underfall's next round, ahead of new
stops.

## 2026-12-17: creatures come from a generator (the owner)

> "On the subject of "teeming", we're going to need an algorithmic creature generator that can help us populating this area and others. We have the evolution system that can offer most of this system, but we need to flesh it out more so that it can capture environments like "cave" and others so that it can produce a range of creatures (large, small, predators, prey) that belong in a specific area. Probably it is reasonable to build something that sims out the evolution, predation, prey, survival mechanics of an area and uses that to construct the creatures that live, then we place those according to what makes sense.
>
> I want to stop attacking this with thought about how each thing should be built. We should build the thing that builds the thing."

For every lead: do not design a creature for your place by hand unless it
is a set piece. Say what your place is (light, water, cover, height, food,
magic) and ask the Creature lead's generator for its animals. Placement
follows where the generator says each one feeds and dens.

Also 2026-12-17: `--release` is now the fast everyday build; what a player
runs is `--profile ship`. Your first build after merging the line rebuilds
everything once.

The owner, the same day, on the shape above: "Baked, and we need much more
variety in the types of body, limb, behavior, etc to prevent staleness".
Reading: the result is a baked table (settled), and widening the genome's
vocabulary -- new body plans, limb kinds, senses, ways of moving and ways of
behaving -- is the first job, ahead of the ecology run: a generator can only
vary what the genome can say.

## 2026-12-19: half rate, magic in the body plan, up and out of reach (the owner)

- **Half rate.** One lead works at a time. Under it, at most two Sonnet and two Haiku
  workers. A lead that offers holds until told to go.
- **Magic is part of a creature's body plan** — blood, light, dark, elemental, shadow,
  shape changing; shown by visible structure that varies; used alone or combined. A
  design and consistency pass first. The plan's §2g has the owner's words.
- **Up, and just out of reach.** The first levels reward going up, show climbs the
  player cannot make yet, show at least one that looks absurd, and put something visible
  at the top of each. Say in every place's plan which section is which.
- **The backlog** is `docs/world/backlog.md`, in the owner's words. Take an item when
  your work reaches it; do not pivot to it.
- **Magic is clustered, not scattered** (the owner, 2026-12-19, accepting the magic
  design): "An earth place tends to have more earth and less other magic. This helps a
  place to have a theme and the world feel larger and less monotonous". Every place names
  its dominant school; its animals and its magicked nature mostly share it.
- **The Underfall is the intro: one objective, one way out** (the owner, 2026-12-19). Fall
  in at one end with the caravan, cross the pit, climb the waterfall, escape. The Novice
  can make that whole line. "Out of reach" is bonus branches only. The collapse and the
  wreck are at the far end from the fall. The plan's §2g has the words.
- **Signs of intent are a tool in the box, not a rule per place** (the owner,
  2026-12-19): something ordered against the randomness round it, clearly some creature's
  recent work and unexplained -- for when a place should announce a thing that is not
  there, or feel threatening and mysterious. "2-3 of these in every place will feel flat
  quickly." The Underfall keeps one. Keep unrelated interests apart: nearness suggests
  they relate.
- **Build alert** (the owner, 2026-12-21): "there needs to be a recurring alert for build
  optimization when builds get over 10 minutes." Build through `./scripts/cargo.sh`, which
  times you and prints the alert line (`--report` gives the round's total). Any single build or
  test-build that takes over 10 minutes of wall time is reported to the coordinator the
  same turn as `BUILD ALERT: <command>, <minutes>, <what changed>, cold or warm`, and every
  offer's TIME line says how much of the round was spent building. Do not quietly wait.

- **Water is for fun fights, not realism** (the owner, 2026-12-22): "Water
  realism less important than fun water fights. A bit of slowness but don't
  make it painful." "Animals can dive. Classes will eventually dive too.
  Unclear yet how exactly this works, and we don't need to know yet." "Fire
  on water burns less, not 0." So: mild slows, no hard stops; a diving animal
  stays fightable; nothing built may rule out fighters diving later.

## Standing direction, 2026-12-23: the hunt; a recruit, not a prisoner

Read `docs/design/plans/world-engagement.md`, "2026-12-23: the fantasy is the
hunt". In short: the objective is to hunt monsters; the player in the opening
is a low-level recruit of a hunters' expedition, in immediate danger, guided
by a chain of command -- not a prisoner. The wreck is the expedition's. The
thing that struck it is still about, shifting the Underfall. The owner's
measure is one hour they want to play, then one their brother will. "Up" is
one draw, not the only one: open ground must be interesting of itself. Build
nothing that needs the world to change for good, and no training system.

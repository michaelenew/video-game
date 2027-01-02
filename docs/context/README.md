# Context index: start here

**Required first read for every contributor · [Design intent](../design/intent.md).**
Make a character worth cultivating and mastering in a world worth crossing for its own sake.
Three clicks give each class depth from simple controls. Earned abilities expand strategy
and spectacle. Preserve free movement, fair challenge, discovery, coordinated hunts and
competitive play. Read the whole argument before deciding how to make those aims coexist.
[Vary player affinities](operations/affinities.md) across reviews and protect unbriefed play.

**Current player direction · [First job and the freedom to hunt](intent/first-job.md).**
A simpler Recruit earns a stronger core class. Keep the added ability layer out of player hands
until the owner restores it. Camp is safe, with optional training before venturing out to hunt.

**The top-level chat is the coordinator unless the owner explicitly assigns another role.**
Read and enforce the [coordinator mandate](coordinating.md), [standing responsibilities](coordinating.md#standing-responsibilities)
and [required sign-off](coordinating.md#required-sign-off) before acting. Apply the roles across
every change. The coordinator owns staffing, creative judgment and the decision to accept or
return work. Make the game interesting and excellent. Iterate without waiting for owner QA.
Only the owner may authorize a half measure. Technical success alone leaves creative review open.

**Every agent starts with [standing principles](principles.md).** Maintain this Index and
commit every important fact and direction with its scope. Read the rules on showing
before telling, contextual prompts, the wreck, combat roles and real class advancement.

[Gameplay design threads](roadmap/gameplay-threads.md) assigns the first hour, all 38 research items and eight calibration proposals to gameplay leads, with player observations to check.

This is the index for whoever coordinates this project, and for any lead. The project is too large
to hold in one head: by the end of 2026 it was more than half a million lines. So this index holds
**one line and a pointer** for each thing, and each page under it does the same one level down.
Read only as deep as the work in hand needs.

**The rule this index exists for:** before you ask anyone to search for, design or build
something, find it here. If it is built, point at it. If it is not here and you find it exists,
add the line.

**[Components](components/README.md) (the owner, [2027-01-02](intent/components.md)):** look it up first (`python3 scripts/components.py find <word>`). every meaningful piece is listed on its own with its state, what it depends on and what uses it, from the day it is made; a paused scene never hides a working system.

[Scope every note](MAINTAINING.md#scope-every-note). Keep roles independent of current work,
and project work independent of whoever or whatever happens to execute it.

## Read these first, every time

[Game sound](sound.md) covers effect sources, the live mix, listening checks and review evidence.

[Opening review](intent/intro-review.md) covers pace, danger, reveal, ground breakage, effects and the required playtest evidence.
[Live ambush](first-hour/quarry.md) covers the solo upper-bowl hunt, the lure and how to try it.
[Underfall predator](intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29) — playable tail lure, ground movement and ambush before further staging.
[Ground break](first-hour/ground-break.md) covers the moving tail, furrow, intact turf and collapse into the Underfall.

| Page | What it answers |
| --- | --- |
| [intent.md](intent.md) | What the owner wants and how they want it built, in their words, newest ruling winning. |
| [intent/feel-and-fun.md](intent/feel-and-fun.md) | **What makes this game good to play, as the owner ruled it (2026-12-28):** what the game is for, failure, commitment, juice, the numbers, medals, creatures' warnings, what the prose rig must do. Read before designing anything a player touches; the evidence is [`docs/design/feel-and-engagement.md`](../design/feel-and-engagement.md), which opens with where the game applies it and where it is weak. |
| [Integration handover](integration-handover.md) | Last reviewed builds, evidence and next checks for each stream. |
| [streams.md](streams.md) | Player outcomes, existing work, open checks and owner decisions. |
| [branches.md](branches.md) | Which branches hold work `main` does not: live, dormant, merged. |
| [MAINTAINING.md](MAINTAINING.md) | How every agent keeps this index true: what to edit before each commit, how to write an entry, what to do when git reports a conflict here. |

## If you are coordinating

| Page | One line |
| --- | --- |
| [coordinating.md](coordinating.md) | How to take the coordinator's seat from nothing: what to read, what the seat decides, how leads and workers are used, how to talk to the owner. |
| [roadmap.md](roadmap.md) | What comes next: agreed and ordered, owed, proposed, floated but not decided, parked. |
| [code-health.md](code-health.md) | The owner's standard for code (isolation, self-documentation, an engine under the game), who owns operational efficiency (the engine seat, the coordinator when it is empty), every check's measured time and target, and the hot spots owed a clean-up. |
| [documents.md](documents.md) | Every document in the repository with its state, and the traps in them. |
| [operations.md](operations.md) | How work is run and checked: every script, the checks before a push and before `main`, the blind-playtest rig, the leads and their branches. |

## The subject you are working on

| Page | One line |
| --- | --- |
| [creatures.md](creatures.md) | Every animal and what makes them: the generator, body detail ("flesh"), the grown skin, hand-built monsters, magic, tools that draw sheets. |
| [places.md](places.md) | Every place and what makes places: the Underfall, the Shelf, the camp, the valley (scrap), terrain, the standards a place is built to, tools for looking at one. |
| [first-hour.md](first-hour.md) | What a new player meets: the opening, [waking orders](first-hour.md#waking-orders), class choice, the challenge courses, hints, medals, the first hunt, damage numbers, bars and the screen. [Practice in Harrowgate](creatures/first-hunt.md#repeating-the-exchange) with `--harrowgate --p1 reaver`. |
| [classes.md](classes.md) | The five classes and combat: kits, clicks and abilities, aiming, feel, the bots that play them. |
| [look-and-sound.md](look-and-sound.md) | How things look and sound: colour and sky, the painted look, characters, animation, hit effects, sound, screenshots. |
| [engine.md](engine.md) | The machinery: the crates, the deterministic simulation, the camera, budgets, the browser build. |
| [code/README.md](code/README.md) | The code map: every crate and module, what it holds, the items to search for, every flag and tool, which test enforces which rule. |

## The other maps (older, still true for what they cover)

- [`CLAUDE.md`](../../CLAUDE.md): the rules that are load-bearing enough to have tests.
- [`docs/design/README.md`](../design/README.md): the map of the design specifications.
- [`docs/design/plans/world-engagement.md`](../design/plans/world-engagement.md): the accepted plan
  for the world, with the owner's dated rulings.

## How this index is kept true

**[MAINTAINING.md](MAINTAINING.md) is the whole procedure; read it once.** In short: every change
that builds, finishes, pauses or drops something, every piece of direction from the owner, and
every lesson that would have saved time, edits its line here **in the same commit**. The index says
what is true now, in one or two lines with a state and a pointer. `python3 scripts/check-context.py`
(run by `./scripts/gate.sh`) fails when a pointer leads nowhere. When git reports a conflict in
this folder, two threads have diverged on a truth: settle which is true, never keep both.

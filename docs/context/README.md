# Context index: start here

This is the index for whoever coordinates this project, and for any lead. The project is too large
to hold in one head: by the end of 2026 it was more than half a million lines. So this index holds
**one line and a pointer** for each thing, and each page under it does the same one level down.
Read only as deep as the work in hand needs.

**The rule this index exists for:** before you ask anyone to search for, design or build
something, find it here. If it is built, point at it. If it is not here and you find it exists,
add the line.

## Read these two first, every time

| Page | What it answers |
| --- | --- |
| [intent.md](intent.md) | What the owner wants and how they want it built, in their words, newest ruling winning. |
| [streams.md](streams.md) | Which streams of work are open, who holds each, their state, what waits on the owner. |

## Then the subject you are working on

| Page | One line |
| --- | --- |
| [creatures.md](creatures.md) | Every animal and what makes them: the generator, body detail ("flesh"), the grown skin, hand-built monsters, magic, tools that draw sheets. |
| [places.md](places.md) | Every place and what makes places: the Underfall, the Shelf, the camp, the valley (scrap), terrain, the standards a place is built to, tools for looking at one. |
| [first-hour.md](first-hour.md) | What a new player meets: the opening, class choice, the challenge courses, hints, medals, the first hunt; damage numbers, bars and the screen. |
| [classes.md](classes.md) | The five classes and combat: kits, clicks and abilities, aiming, feel, the bots that play them. |
| [look-and-sound.md](look-and-sound.md) | How things look and sound: colour and sky, the painted look, characters, animation, hit effects, sound, screenshots. |
| [engine.md](engine.md) | The machinery: the crates, the deterministic simulation, the camera, budgets, the browser build. |
| [operations.md](operations.md) | How work is run and checked: every script, the checks before a push, the blind-playtest rig, the leads and their branches. |

## The other maps (older, still true for what they cover)

- [`CLAUDE.md`](../../CLAUDE.md): the rules that are load-bearing enough to have tests.
- [`docs/design/README.md`](../design/README.md): the map of the design specifications.
- [`docs/design/plans/world-engagement.md`](../design/plans/world-engagement.md): the accepted plan
  for the world, with the owner's dated rulings.

## How this index is kept true

It is only worth having if it matches the repository. So:

1. **A change that builds, finishes, pauses or drops something updates its line here in the same
   commit.** That means the subject page, and [streams.md](streams.md) if a stream's state changed.
2. **Direction from the owner goes into [intent.md](intent.md) the same turn,** with the date and
   their words.
3. **A new tool, generator, test or document that others will want gets a line** on its subject
   page, with the command that runs it and any known trap.
4. **Each entry is one or two lines:** what it is, its state, a pointer (a document, or a file and
   the name of the item). Detail belongs in the document pointed to, or in a deeper page under
   `docs/context/<subject>/`.
5. **States:** BUILT (on the working line), ON BRANCH `name`, PAUSED, OWED, SCRAP, SUPERSEDED BY.
6. **When you find the index wrong, fix it then,** and say so in your report.

Whoever merges work checks that the offer touched this index where it should have. A lead's offer
that builds something a player or another agent will use, and does not update its line here, is
sent back.

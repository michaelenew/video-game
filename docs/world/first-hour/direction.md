# The first hour: from the top of the waterfall to the second click

The owner, 2026-12-26, after the intro's fight had its pieces on the line:

> "I think this is good progress, but we can pause on the intro scene work
> for now. I don't think it will be ready this week and I think we can get
> the gameplay up the class selection, and a tutorial done. Then maybe a
> first hunt. For now we can skip the 2 day journey back to the kingdom, you
> just appear there, then there's one small hunt waiting for you to test
> your new abilities, then you get the second click.
>
> The tutorials need to be gradual and the missions fast right now to keep
> the player engaged and feeling like they're moving forward"

## What that asks for, in order (the coordinator's reading)

1. **The pit to the top, as it is.** The recruit wakes in the Underfall and
   climbs out by the waterfall. Built; the bowl is where they come out.
2. **The class choice at the top.** The relief party's camp beside the
   fall's hole; five hunters, one a class; walk up to one, one line each,
   confirm once. `docs/world/intro/script.md`, scene 4. The class's first
   click comes with it.
3. **No journey.** You appear at the kingdom.
4. **A tutorial there, gradual.** One thing at a time; each step short.
5. **One small hunt,** waiting for you, to try what you were just given.
   Fast: minutes, not a quarter of an hour.
6. **The second click,** given for it.

"Click" is one of a class's three attack buttons; the owner, 2026-12-23:
"we need the 3 click system introduced one piece at a time".

## What is paused

The intro's scene: the tail, the ground that breaks, the cart, the irons,
the five abilities, the cameras. All of it is on the line behind
`--quarry`, `--heave`, `--cart` and developer keys, and stays there. Nobody
builds on it until the owner says.

## The two rules for everything here

- **Tutorials are gradual.** One new thing a step.
- **Missions are fast,** so the player feels they are moving forward.

## Changed by the owner the same day: challenge courses, not one click at a time

> "Let's switch this around actually.
>
> I don't think we introduce clicks one at a time, I think we have
> "challenge courses" that teach different skills. I've had this idea in my
> head for a while, something similar to the target break in smash, but with
> many courses per class. The objective is to do it as fast as possible, and
> certain courses require certain abilities to be used (i.e. only break for a
> certain attack or damage kind), or have dummies that can take multiple
> hits, etc.
>
> Giving them all the clicks, then walking them through a course for each
> click, then a course that introduces basic combos might be a good way. If
> we just give people a timer and record their scores it triggers that
> competitive mindset."

**What this replaces (the coordinator's reading).** Steps 2 to 6 above stand
except for the clicks: on choosing a class you have **all** of its clicks.
The lesson is a set of short timed courses of targets to break: one for each
click, then one for basic combinations, many for each class in time. A
target may break only to a named attack or kind of damage; a dummy may take
several hits. A clock runs, your best time is kept and shown. "The second
click" as a reward is gone, and so is a class with only some of its buttons;
the older rule that no class's tools are locked stands again. The small hunt
after the courses is kept unless the owner says otherwise, now fought with
the whole class.

## Where the courses stand: a camp outside a city's walls, not Hearth, not the valley (the owner, 2026-12-26)

> "The courses would be back at a camp or city, not something to set up on
> the road."

> "Nope. Hearth sucks. Make it a camp outside city walls so we don't have to
> build an entire city, but not hearth, and not the valley. We will pick the
> valley apart for scrap to make a better world."

**The coordinator's reading.** A new place: a hunters' camp under the walls
of a city we do not build -- its wall and gate seen, nothing inside. The
courses stand there. Nothing of the first hour is in Hearth or anywhere on
the valley's map; the valley is kept only as parts to take from. Until the
owner names it, the city is the script's Harrowgate.

## How courses are built and tuned (the owner, 2026-12-26)

> "we do need to figure out how the challenge courses are going to be built and tuned. The early courses I think the bots should be fine, and the
> mechanics jitter effect is probably good to test leniency for completion. I want to make sure they highlight interesting parts of the kit though, so
> they need elements that will send you back to the start or a checkpoint so if you fail a certain section you get to retry"

The method that follows from it: [courses-method.md](courses-method.md).

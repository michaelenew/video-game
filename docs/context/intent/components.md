# Components: every meaningful piece is listed on its own, with its state and what it depends on

Owner direction, 2027-01-02. Scope: the whole project and this index, standing.

The owner, after the pass breaker's ground was built as a smooth swell while plates of broken earth
(`sim::heave`) already existed, indexed only as part of the paused intro scene:

> The plates miss highlights a recurring issue. Many times we have sub workstreams that play into
> multiple major workstreams. I find this not infrequently on other projects too. I think it has to do
> with the underlying code and project structure, e.g. I don't think most projects would insist their
> cutscenes are essentially filmed gameplay.

> I think the solution needs to be a diligent categorization of components and workstreams or
> components. Building the plates is as much a workstream and component as the intro cutscene or any of
> its other subcomponents (camera work, etc). We should have listed the intro cutscene, camera work,
> plates, etc. As separate components each with their own status and their own dependencies. Then we
> could have linked the plates work to the pass breaker gameplay work, and the underfall experience work
> and the intro cutscene work both to the pass breaker monster work.

> Each chunk ought to be nuclear and meaningful, with at least the potential each item could become part
> of multiple workstreams. Note the criteria cannot be that multiple active or planned workstreams
> require it, because at the time the plates were added their only associated top level workstream was
> the cinematic.

State: a [proposal for the catalogue](components-proposal.md) is with the coordinator (2027-01-02); the catalogue is being built, (a components page under this index when it lands;
[streams](../streams.md)). The coordinator's reading, marked as such: a component is the smallest piece
that means something on its own and that some other work could use (a system, a creature, a place, a
tool, a scene); it is listed when it is made, whoever first needed it; its entry carries its own state,
what it depends on and what uses it; a workstream's entry names the components it uses, so a state such
as "paused" on a scene never hides a working system inside it.

## The water beast (the same message)

> I'm not a fan of the virus for the water monster. I'd prefer it be something with fins.

Scope: the Underfall's deep-water animal. State: its picture was its box body with no grown skin;
a finned body is owed before it is shown again.

## Keep it light: descriptions first, links are an admin tool (the owner, 2027-01-02, later)

> Don't over rotate on the index. It needs to demonstrably solve today's issue and be maintainable.
> Modules should be added much more frequently than they are modified, and generally these should be
> high level and conceptual - this is what X does. The explanation of a module should make relatively
> clear what it could support, or at least that it is worth looking into. The links themselves are not
> incredibly important, they are an admin tool so that when we pick up a high level workstream we can
> say "oh yeah so let's build X then Y then Z". Dependencies wouldn't have helped today, only clear
> centralized descriptions of each module would have, because we need to be able to make the link where
> there was none from reading the modules list.

Scope: the component catalogue, standing. What follows from it (the coordinator's reading): the
catalogue is judged by one thing, whether a reader who has only the list finds the piece they should
build on; an entry is a plain, high-level line of what the piece does and what it could support; an
entry is written when the piece is made and seldom touched after; links are optional notes for planning
a workstream and no check fails on them.

## The one relationship to keep: "consists of" (the owner, 2027-01-02, later still)

> I think the relationships we need to capture in the index are "consists of". The point is that we
> make good decisions about atomic components, then stack those into bigger features. We should never
> need to rediscover that one large thing consists of several small things.

Scope: the component catalogue, standing. The coordinator's reading: the one link an entry carries is
the list of smaller pieces a bigger thing is made of (a feature, scene or stream lists its parts);
"what is this a part of" is worked out by the tool from those lists; other dependency notes stay
optional.

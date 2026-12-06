# Creature lead -- status

Branch `claude/world-creatures`. Plan §3. Updated 2026-12-06.

## Built
- Nothing yet.

## Next (running now, started 14:49 UTC)
- Underfall food web: three designers apart -> critics and blind readers -> merge (`creatures/web-underfall.md`).
- First three species (lights, waders, the hunter): two designers apart per page set, C1-C8.
- Researchers: how a creature is built today and what it costs; how far `sim::breed` gives a moving body from a description (spike).
- The line's clock: `creatures/notes/line-timing.md`.

## Blocked
- Nothing. Asked the coordinator for: the Underfall lead's slice needs; the engine lead's capacity numbers.

## Agreed with the Underfall lead (via coordinator, 14:50)
Phase 1 slice, target end of week 1: lights as small bodies; wader herd that wades, drinks, stampedes; one hunter whose take is visible whole; the Strider as a far walker (a function of the frame number, no fight). Placements due ~2 days.
Engine lead (14:51): no creature acts on another today; the Phase 1 take is a scripted move targeting a chosen young (a small body), reusing pack scatter. 2/32/1 limits stay until the many-lives spikes land. Capacity numbers to follow.
Underfall lead (14:52): waders as critters (3-4 m, up to 10, real up close), a frame-number herd far off that wakes into them; one monster slot left free. The take: a scripted death declared by the hunter's move. Open: one pack brain (`World::pack`) for two critter herds (lights + waders) -- engine lead deciding; I owe evidence on which way the lights need. A Picture lead owns how animals are drawn; this seat owns what they are.

## Standing rule (owner, via coordinator 14:55; plan §7f)
No part is complete until it is performant. The creature line gains a cost gate at every stage: a species' simulation cost (frame budget, no allocation, snapshot bytes, a rollback burst with it live) and drawn cost (worst view, desktop and browser, no pipeline compiled mid-play) are measured before it moves on. Every worker brief says so.
Engine lead (14:56): `still_for` (u16 per fighter) lands with the map selector in 2-3 days; the lights' play effect is mine on top of it. Species id block, mood byte, young-as-kinds: with the engine lead.
Engine lead (14:57): ids by block (64-95 Underfall, 96-127 Shelf), handed out by this seat in `creatures/ids.md`; mood byte folded into many-lives, memo stopgap for Phase 1; young as kinds agreed.

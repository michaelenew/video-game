# Creature lead -- status

Branch `claude/world-creatures`. Plan §3. Updated 2026-12-06 14:59 UTC.

## Built
- Underfall web: three drafts, critic, two blind readers; base chosen (decision 0102).
- First three species: two sets of pages, critic, two blind readers; chosen and merged by rule (0103): the **Brackenmaw**, the **Lakestilts**, the **Motes**.
- Lights brainless in Phase 1 (0101). Breed is a skeleton starter only (0104, `notes/breed-spike.md`).
- `notes/machinery.md`: how a creature is built today, limits, costs. `notes/line-timing.md`: the clock.
- Species id table `creatures/ids.md` (64-95 Underfall, 96-127 Shelf).

## Next (running)
- Stage 1 PASSED for the Brackenmaw, Lakestilts, Motes (Underfall lead, 15:16). Three non-blocking fixes running.
- `creatures/web-underfall.md`, merged; then a fresh blind reading against B and C alone.
- Body pipeline (coordinator's ask): three routes measured on the Lakestilts in worktrees -- extend breed / body families / hand-built. Then the choice and the per-species cost.
- Then: stage 2 for the three (bodies), cost-gated (plan §7f); the Strider as a far walker.

## Agreed with other seats
- Underfall lead: slice by end of week 1 -- lights, a wader herd (small bodies), one hunter with a visible take, the Strider as a far walker. Placements ~2 days.
- Engine lead: waders in the one pack; lights a pure function (0 bytes); the hunter a pack-less monster; take via `pack::hurt` (mine). `still_for` per fighter in 2-3 days. Ids by block. Mood byte in many-lives; memo stopgap for Phase 1. Young as their own kinds.
- Picture lead owns how animals are drawn; this seat owns what they are.
- Engine lead on the Strider (15:21): back = axis-aligned slabs following a path, yaw stepped, seams up to 0.5 m (a few days, after map selector, still_for, many lives); true rotation only if a play check shows the seams; moving foot hazards from the same frame function, exposed by engine, authored here. Settle size with the Underfall lead (they assumed ~60 m tall).
- Capacity today (engine, measured): 432 B spare; monster 216 B, 15-35 µs/frame, 2 slots; critter 60 B, 1-1.5 µs, 32 slots, one species, one pack; one hunt; far animals 0 B. Advance budget 347 µs; a full-pack hunt 44-86 µs. Phase 1 designed inside 2/32/1.
- Standing rule: no part complete until performant; cost gate at every stage of the line.

## Rule for every worker brief
Spikes stay as worktrees: results committed under `claude/world-creatures` or left unpushed. No worker pushes any other branch (a stray `claude/world-creatures-body-route-1` is with the coordinator to list for the owner).

## Blocked
- Stage 2, Lakestilts: engine lead building a stopgap (COUNT 14->17, ids 14-16) -- expected within hours; static `cut` on CritterKind answer to follow.
- Nothing.

## From the Shelf (15:23, decision 0002 on the line)
The Shelf is an island that has not let go; skyfalls are old animals walking to the lip and going over. Its first animal met below is a ~40 m carrion glider ("the Vane") -- judged thin; the Shelf lead will come here to strengthen it. Reconcile with the web's Sailwing (the great one that comes down to the skyfalls). On file: the runner-up's idea that the Motes are hatchlings of something above.

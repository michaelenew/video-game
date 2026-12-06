# Engine lead -- status (PARKED 2026-12-06, usage limit)

- Done: decisions 0002 (two kinds of small life, one pack); budgets table in git history (prior version of this file); 0003 WITHDRAWN (no build; COUNT>32 breaks oven/input).
- Half-done, all in `docs/world/engine-wip/` as patches against claude/world-engine (apply with `git apply`):
  versus-guard.patch (scripts/versus-check.sh draft; budget doc not yet written; game clean debug build measured at 16 min),
  spikeA.patch / spikeB.patch (many-lives spikes, unfinished, untested), species-ids.patch (COUNT stopgap, unverified).
  Designs A, B, the critique and facts: `docs/world/engine-wip/manylives/`.
- Next small step: species-id stopgap (COUNT 14->17, build + versus tests) -- it blocks the creature line.
- Then: versus-check.sh green + build budget; finish spike B (hybrid favoured by the critique) and A; 0039.
- Promised: atlas::of(ArenaId)+--underfall+camcheck (Underfall, critical path), still_for (world-only, unhashed).
- Needs from others: nothing.

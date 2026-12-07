# 0002 · The play tool's protocol: terse text lines, with B's wake report

**Seat:** rig. **Date:** 2026-12-06. **Plan:** §4b.

## Options
- **A** (`rig/play-a`): plain text commands, compact one-line-per-body observations,
  `;` chains commands in one send, a `task` checklist in the halls, "task missed (did not land)".
- **B** (`rig/play-b`): one JSON object per line each way; every reply self-describing
  (`woke {reason, detail}`, `can`, structured errors with hints), a full observation on every reply.

## Evidence
Two fresh Sonnet testers, neither shown the source, each played both on the same three tasks
(Reaver vs gnawers, Champion vs hornback, the Champion's tutorial hall), in opposite orders.

| | A | B |
| --- | --- | --- |
| Fights won | 4/4 | 4/4 |
| Sends, fights (t1 / t2) | 48 / 26 | 11 / 22 |
| Hall tasks done (t1 / t2) | 7 / 5 | 3+ / 7 |
| Reply bytes (t1 / t2) | 46 KB / 24 KB | 130 KB / 123 KB |
| Preferred for two more hours | both testers | -- |

Both testers had to write a filter to read B at all. Both praised B's `woke` object, its errors
and its `fight` intent; both lost sends to A's `do next` (a walker, not "next room") and to
having no structured event line. Combos (tap-tap-hold) cost B five or six sends; A did one in one.

## Call
A is the base. Taken from B: a `woke: <reason> <detail>` line on every reply that ran time
(with hostiles left), structured error lines (`error <code>: message -- hint`), the `fight`
intent's behaviour and wake list, `goto x z`. Changed from both: an observation only when asked
or on wake, chained `raw` steps print events only, `next` becomes "go to the next room".
Every input -- intents and raw alike -- goes through the hand governor, so every tape passes the audit.

## What would change it
Blind testers on the merged tool losing sends to ambiguity that a schema would have prevented.

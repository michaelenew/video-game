# 0001 · Where the Underfall lives

**Options** (researcher's report, 2026-12-06, with file references):
- **A.** A far island on the valley's own map. Gets the land renderer free, but
  edits the shared layout, shifts box indices and is seen by every valley test.
  It disturbs the valley.
- **B.** A second map: its own `Plan` and `Land`, composed by the existing
  `Atlas::compose` (which already takes any plan), chosen by arena id through
  a new `atlas::of(id)`; ~21 callers that now name `atlas::valley()` are
  routed through it. Started by its own flag, `--underfall` (web `?underfall`).
- **C.** A bare arena (`--arena underfall`): no engine files, but 64 boxes,
  relief bumps only, and the renderer draws a bare arena as a flat floor -- a
  100 m Lip and a lake cannot be seen.

**Evidence:** the land renderer only draws when the world is on a map
(`stream.rs:300`), so C cannot show the one picture Phase 1 is judged on.
A touches the valley, which the brief forbids. B touches neither the
valley's content nor its hash; its cost is one routing change, which is
the engine lead's (`state.rs`, `valley/open.rs`, `stream.rs`, `land.rs`).

**Call:** B. The Underfall's content is written in its own module
(`sim::underfall`) as a `Plan`, tested on its own (it composes, every way
is walked) before the switch exists. Until the engine lead's `atlas::of`
lands, its pictures come from a CPU eye view drawn from the same plan
(crates/look example) -- labelled as sketches, never as L10 evidence.

**Would change it:** the engine lead finding the routing costs more than
a week, or a per-frame cost from a second atlas; then A, placed last on
the valley's map with no door, is the fallback.

**Also found:** the stream draws 600-700 m at most, the sky dome is 480 m
and the far plane about 1 km; a 1.5 km basin cannot be seen whole today.
Asked of the coordinator (who owns the renderer?) -- see status.

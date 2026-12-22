# 0004 · An honest timing gate

**Asked:** the engine lead (2026-12-07), after `sim/tests/budget.rs` `a_frame_of_simulation_fits_its_budget` failed
about 1 run in 3 alone on a 2.10 GHz Xeon (4 cores): 391-397 µs against 347 µs (`FRAME_NS/48`), worst "in a chase far
from home" and "in the valley's cliffs". **For the owner.** **Status: decided -- A + D, by the coordinator for the owner, 2026-12-07; B in reserve.**

## What the gate is measuring

600 `World::advance`, averaged, best of 3, worst case asserted, on the **wall clock**. The comment says a wall clock
"can only be trusted with a wide margin". The ShadowReaver chase is 190-205 µs on a quiet core of this machine, so the
real margin is 1.7x, not the 5-40x the budget is meant to have (`docs/world/budgets/frame.md`). A wall clock is
wrong in two different ways on a shared core, and the fixes differ:

1. **Preemption** (another process takes the core for a slice): bursty, hits one run and not the next.
2. **Uniform slowness** (a slower or throttled core, a noisy neighbour on the host): every run is slower by the same factor.

## Evidence (this machine, release, ShadowReaver, 7 runs each of best-of-3)

| Measure | Idle | 6 busy `yes` processes (4 cores oversubscribed) |
| --- | --- | --- |
| Wall ns/frame, chase | mean 201 k, cv 11.7 % (range 189-259 k) | mean 361 k, cv 18 % (range 201-405 k) |
| **Thread CPU ns/frame**, chase (`CLOCK_THREAD_CPUTIME_ID`) | 192 k, cv 0.6 % (a second idle run) | **192 k, cv 1.3 %** (range 190-197 k) |
| Wall chase / fixed integer loop (separate slices) | 22.6, cv 7 % | 22.4, cv 21 % (range 13-26) |
| Wall chase / calibration, interleaved every 20 frames | 14.6, cv 6.5 % | 13.6, cv 23 % (range 6.7-17) |

With only 2 `yes` on 4 cores nothing moved (chase 189 k, cv 1.4 %): the cores are not contended enough to show it.

Reading it:
- **Thread CPU time removes preemption entirely.** Under a load that took the wall number to 405 k (past the 347 k
  limit, which is the reported failure), CPU time stayed at 192 k within 1.3 %.
- **A calibration ratio does not fix preemption.** Its mean is stable (22.6 idle, 22.4 loaded: the ratio does carry
  across a uniformly slower core), but per run it is as noisy as the raw number, because the calibration and the frame
  are not preempted together. Interleaving the two every 20 frames did not help.
- **Uniform slowness is real here too.** One idle run set measured 290 k (cv 2 %, range 275-293 k, nothing else
  running) and the next, minutes later, 192 k. CPU time does not fix that: it is the core being slow, not busy. I did
  not have the calibration loop running during that episode, so I cannot show the ratio absorbing it.
- Not run: instruction counting via `perf` (not installed). `valgrind --tool=callgrind` is installed and was used for
  the profile; the chase is about 3 M instructions per frame (cliffs about 1.2 M) and is exactly repeatable.

## Options

- **A. Judge the frame's thread CPU time, not the wall.** `clock_gettime(CLOCK_THREAD_CPUTIME_ID)` on Linux/macOS
  (an `extern "C"` in the test; `sim` itself gains nothing), `Instant` elsewhere. Fixes cause 1, costs nothing, keeps
  the number and the budget exactly as they are.
- **B. Calibration ratio.** Time a fixed integer workload on the same core and scale the budget by it
  (`budget x calib_here / calib_reference`). Fixes cause 2 only, and a slow core then gets proportionally more time,
  which is a deliberate loosening on slow hardware; the reference has to be committed and re-measured.
- **C. Count instructions** (callgrind or perf counters) in an optional mode. Exact and machine independent, but needs
  valgrind (50x slower) or perf, and says nothing about cache or memory behaviour on the target.
- **D. Report timing separately in `scripts/versus-check.sh`.** The script's one PASS/FAIL line mixes the pins (a
  versus behaviour changed) with a clock. Run `budget` timing as its own line, `TIMING: MISS (machine)` or similar,
  that does not fail the pins; the allocation and 26 KiB checks stay with the pins, as they are deterministic.

## Recommendation

**A and D together; B only if a slow core still trips the gate afterwards.** A removes the part of the noise that is
provably the machine rather than the code, with the budget unchanged and the evidence above; D stops a timing miss
on a slow machine being read as a pin moving. If the remaining failures are the uniform kind (a throttled or shared
core running everything 1.5x slow), add B as the second check with a committed reference and a hard ceiling, so
that it cannot excuse an accidental quadratic.

## What would change it

- A failure with CPU time well under budget on a quiet machine: the code grew; look at the profile, not the gate.
- A failure on CPU time on a CI core that is uniformly slow: add B.
- A platform with no thread CPU clock (the browser build does not run this test): fall back to wall time with the
  best-of-3, as today.
- Headroom: separate from the gate, the chase has 1.7x, not 5-40x. Many lives (0039) need savings in the chase path
  (the terrain `sample`, 137 uncached points per frame at roughly 11 k instructions each, is about half of it).

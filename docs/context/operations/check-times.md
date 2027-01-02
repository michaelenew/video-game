# Where the page test's time goes, and what was done about it

Measured 2027-01-02 on a four-core, 15 GB cloud container with no graphics card (the same kind of machine as the
coordinator's). Scope: `scripts/web-smoke.sh` and the steps in `crates/web/*.mjs`. The rules and the table of every
check's time are in [code-health.md](../code-health.md#operational-efficiency); this page is the evidence under them.

## The steps, what each protects, and what it costs

| Step | What it protects (from the step's own comments) | Drawn, full form (coordinator, 2027-01-02) | Not drawn, quick form (here) |
| --- | --- | --- | --- |
| page build | a browser can compile the module; the commit is baked in | 750 s (published profile) | 260 s warm, 7 min 28 s of cargo cold (quick profile) |
| plain page | it starts, the controls come from the manual, the town is in sun (2026-12-26), sound starts on a click (2026-12-23) | 152 s | 99 s (this one is drawn in both forms) |
| replay saved | Y downloads a replay of the fight the page was in | 138 s | 30 s |
| replay judged | the harness reproduces the page's replay bit for bit | 93 s | 82 to 124 s: this is a cargo compile of the judge, not judging |
| front menu | every way in (story, hunt, versus, valley) comes back to the menu and the browser's memory stays bounded (2026-12-28) | 864 s | 289 s |
| painted look | a painted look's shaders compile in a browser (2026-12-24) | 156 to 181 s | 112 to 127 s (drawn in both) |
| two tabs in a room | two pages meet over WebRTC and play on | 238 to 269 s | 37 s |
| two tabs by the menu | a room made in the menu is joined from the menu | not timed, over 6 min | 274 to 303 s |
| a room that cannot form | the failure says why | not timed | 24 to 30 s |

Steps total (build excluded): about 57 min drawn, 16.5 min not drawn.

## What was measured to find out where the time is

Each on the quick-form page, one browser, `?board=tabs` (straight into a fight), time to "opening: cover lifts":

- **A drawn page waits for the software renderer; it does not use the processors.** One page alone: 87 s. Two at once:
  85 s each. Three at once: 89 to 91 s each. The same page with every draw call skipped: 18 s, and two at once 26 s.
  So independent drawn steps cost nothing extra to run side by side (memory allows three: a browser is 1.5 to 3.3 GB here).
- **Reusing the compiled module does not help.** A persistent browser profile (the page's module cache kept between
  loads): 20 s against 18 s with a fresh browser, not drawn. Not worth a change.
- **A smaller window does not help.** Frames in 20 s: 18 at 1280x760, 19 at 900x700, 26 at 450x350. The drawing is
  not bound by pixels here.
- **Drawing is where a step's time goes**, not the game: 138 s against 30 s (replay), 250 against 37 (room), 864
  against 289 (front menu), for the same clicks.

## What was done (BUILT, `claude/check-times`)

1. **The page test runs on a commit in a worktree of its own**, so the line never waits for it
   ([how](../code-health.md#running-the-page-test-without-freezing-the-line)).
2. **Three lanes side by side**, `WEB_LANES` (default: one for each 5 GB of memory, at most three; 1 is the old order).
   Quick form, measured: the steps took 397 s by the clock; one at a time they took 989 s.

## Proposed, not done (each needs the coordinator's word; none removes a check)

- **Judge built beside the page build**, so "replay judged" is a run and not a compile: about 80 s off the lane.
- **Replay, room, menu and diagnosis undrawn in `--full`** as they already are in the quick form: what this stops
  showing is the drawing during those four steps (a fault in a scene drawn only there; the plain page, the painted look
  and the front menu's first frames stay drawn, so every scene the player reaches is still drawn once). Saves about
  (138 - 30) + (250 - 37) + the menu step's drawn part.
- **The front menu is the longest lane** at 864 s drawn. Its length is the four ways in one after another in one page,
  which is the property it protects (memory across repeated ways in), so it is not split.

## Not verified

(see the end of this page, filled in when the drawn run ends)

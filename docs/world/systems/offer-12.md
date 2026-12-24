# Offer 12 -- a friend whose game is still loading is waited for (2026-12-24)

Tested head 65f8986e, on line c0cefc62 (merged in, built and gated together).

**The fault.** Two pages in one room found each other and then said "a direct connection between your networks would not open". Nothing was wrong with the network. A page stands still while it prepares its graphics, on a slow machine for half a minute. The game allowed 30 seconds to connect and counted them by the clock on the wall, so they were gone before the page took its third step. Timed on the page: found at about 80 s, stood still, gave up at 120.9 s after one try.

**The mend** (`crates/net/src/lobby.rs`, `meet.rs`), read by Engine, who found two more faults in the first try:
- The 30 seconds count only while **both** ends are awake.
- A line that was answered but is not open after 10 s awake, or that the browser gave up on, is thrown away and tried again. Before, one failure ended it.
- Somebody who wakes to find the room went on without them drops the lines they had begun and comes in as a new arrival.

**How long may a friend take to load?** As long as they like before they first reach the room. Once they have reached it and then stand still:
- if your game is the room's host (the lower of two random numbers, so about half the time with two), any length: they are let out after 15 s and back in when they wake;
- if theirs is, **two minutes**, and then you are told.

**What the page tells you meanwhile**
- After 5 s of silence: "Found your friends. Waiting for their game to finish loading…"
- When the host has let them out: "Your friend's game has gone quiet: still loading, or closed. They will be let in when it is back."
- After the two minutes: "Your friend's game stopped answering. If it is still loading, or they closed it, open the link again when they are in."
- The network is blamed only when both were awake for the whole 30 s.

**Proof, by the lead**
- `./scripts/gate.sh` PASS in 913 s at 65f8986e: 3553 passed, 0 failed, 56 ignored; frame budgets ok.
- `crates/net/tests/slow_page.rs`, seven tests on a clock of their own: either of two frozen for 10, 40 and 90 s, quick machine and slow; three people in every order, frozen at every fifth of a second; a friend who never returns; a network that really refuses, still told in 30 s. The 40 s test fails on the old code at both ends (41.1 s and 31.2 s).
- **The page**, built fresh, `PAGE BUILT FROM 65f8986e`: every step passed, first time: load, sound, replay (judged bit for bit), front screen, two tabs meeting by link, a room made and joined from the menu, a room that cannot form saying why. **The script's exit code was 1**, for one reason: I had begun the next change in the source while it ran, and its last line refuses a page that is not of the source as it stands. The next offer's run will be clean.

**Still wrong**
- A line that opened and then closed before the match began used to end the meeting at once. It is now tried again, so somebody whose friend closes the page at that moment waits up to two minutes to be told.
- The desktop's direct `--peer` has the same counting now, but no test of a frozen page.
- The check does not retry, and does not name the step in one line: `web-smoke.sh` stops at the step that failed, whose own last lines say what was wrong.

**Not run**: two real machines over a real network; three real pages.

**TIME**: the lead, 55 minutes to the head, checks after it. BUILD ALERT: none on this job.

**I followed these principles for this:** D1 (one fault), D2 (one rule for the page and the desktop), D3 (the page run until two tabs met), D5 and D6 (this page). D4 does not apply: there is nothing to look at but words.

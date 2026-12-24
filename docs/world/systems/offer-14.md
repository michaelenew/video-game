# Offer 14 -- a hit is seen: numbers, the struck body, thin bars; and the rest of the HUD (2026-12-24)

Tested head 54188a2a, on line 639cc698 (merged in, built and gated together). Look's half is their 40bed2f7.

**1. A hit is seen, by default.** The owner: "fighting well and missing every shot feel mostly the same until the thing dies." `--hits off` (`?hits=off`) is the game as it was; `body`, `stream` and `rise` show the halves.
- **The numbers move as Ragnarok's do**: big at the struck place, a hop, a drift to the right, shrinking away. A heavy blow's is orange and hangs a moment.
- **One stream on any body** ("on the ridgeback the numbers scatter a lot"): one start and one path. The owner had guessed the cause: the hop and the drift grew with the animal.
- **Never large beside a far body**: at most half its size as seen, near or far, down to 13 px.
- **The killing blow is red and larger, and the total jumps once.**
- **The yellow total is always above its bar**, which leaves room for it at the top of the screen.
- **The bars over animals are thin**, and keep off your own fighter.
- **The struck body answers** (Look): a line, rings and shards where the blow met it, a tint and a shove, on every animal.
- The crosshair ticks for a hit and opens slightly for a miss.
- **A fault of ours, found on film and mended:** each new size of a number made every bar, number and tick vanish for one picture. A test holds it.

**2. The rest of the HUD**: the slice a hit took is dimmer; at phone width your bar has the whole row when nobody is opposite; the score stands on a dark plate.

**3. "[Shift] dodge"** is said when the teaching animal's flash lands on somebody who has not dodged, at two hits and never again, and waits while the hunter speaks. Tested against the animal itself, and seen: [`dodge-hint.jpg`](../hud/dodge-hint.jpg).

**4. Whatever can be taken stands under one golden light**, not three colours. A walker had taken the climb's blue crystals for loot. [`docs/world/loot/`](../loot/README.md)

**5. The page checks** that click have a time limit and say which step they were at.

**Show the owner**: `docs/world/hits/both_ridgeback_nine.gif`, `both_kill_string.gif`, beside `before.gif`; `docs/world/hud/dodge-hint.jpg`.

**Proof, by the lead**
- `./scripts/gate.sh` PASS in 957 s at 54188a2a: 3643 passed, 0 failed, 58 ignored; frame budgets ok.
- `web-smoke: exit 0`, `PAGE BUILT FROM 54188a2a`, every step. And a hunt of gnawers in the browser with nothing asked for: numbers and thin bars are there, no console error ([`page_hit.jpg`](../hits/page_hit.jpg)).

**Still wrong**
- Every blow answers with the cut for now, a hammer's too. The other kinds, and Look's own answer to a kill, follow.
- Fast light numbers lie partly on one another just as they start.
- **With a pack crowded round you, the bars that keep off your fighter stack in the air, well away from their animals** ([`page_pack.jpg`](../hits/page_pack.jpg)). With the fighter very high on the screen a bar can still touch them.
- On a small animal still made of boxes, Look's burst sits a little high.
- A blow at a pack puts a number on each animal struck.

**Not run**: a person playing it; Look's burst was not caught in the browser's pictures (it is in the desk films); numbers in a room of several players; the HUD at 480 wide since these changes. Look's page once hung after Play, about one run in four, on a build without any of this; the cause is not known.

**TIME**: one Sonnet worker, about 3 hours over the day; the lead about 90 minutes tonight. BUILD ALERT: none in tonight's work.

**I followed these principles for this:** D1 (how a hit is seen; the small HUD items ride with it by order), D2 (one count of blows feeds the numbers, the total, the tick and Look's reaction), D3 (filmed in the running game; the vanishing came out of that), D4 (films and stills opened and judged, faults listed), D5 and D6 (this page).

In a headless browser, moving the mouse once it is captured threw the view up at the sky, as Play once did; seen only there, under heavy load, and not looked into.

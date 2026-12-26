# Offer 13 -- the HUD: the top left, one face, tiles with a mouse on them (2026-12-24)

Tested head 14807b27, on line d9f77eeb (merged in, built and gated together).

**1. The top left** (the owner: "making the top left look better and make more sense. You don't get to change classes, so the class display can stay but shouldn't give the vibe you can click it")
- The class name is a label: gold small capitals over the bar, no box. It is not a button either: clicking it does nothing outside dev mode.
- One piece with it, the health bar: a heart, a bronze frame with rounded ends, a dark back, a lit upper edge. What a hit just took stays lit, then drains. Under a quarter the bar and its frame go red. Nothing flashes.
- In versus the other fighter has the same piece, mirrored at the top right with their class's name, and the score between them has each number in its side's colour.
- The class's own meters come up under the bar with a word each: Momentum, Tempo, Balance, Heart.
- Before and after, whole screen and close up, at 1280x760, 390x760 and 480x285: [`docs/world/hud/topleft/`](../hud/topleft/). Show first: `before-full-1280x760-crop.jpg`, `after-full-1280x760-crop.jpg`, `after-hit-1280x760-crop.jpg`, `after-low-1280x760-crop.jpg`, `after-versus-1280x760.jpg`; phone width `after-full-390x760.jpg`.

**2. "You don't get to change classes"** is now true. Alone, Tab changed your class in the middle of any game, and one press ended a recruit. It works now only where a class is chosen: the halls, a match's pick, a room of friends, dev mode. **For the owner to overrule.**

**3. The rest of the list**
- One face: the health label, score, "Hit:", hill clocks, online line and creature list are in Alegreya. Its figures are all one width now, so a changing number does not jump.
- The fade behind the hunter's words is a third of the screen and darker behind the speaker's name.
- Tiles show a small mouse with the button filled, and `E` in a key cap.
- Versus from the front screen does not ask for your class a second time. **The cost:** nor does it ask between rounds, against the bot. Asking there and not at the start needs a change in the simulation. A room of friends is asked as before.
- Small screens: the meters keep clear of the tiles, and the longest line leaves no single word alone.
- A line for the dodge is ready and says nothing yet: it waits for Creature's teaching animal.

**Proof, by the lead**: `./scripts/gate.sh` PASS in 644 s at 14807b27: 3566 passed, 0 failed, 57 ignored; frame budgets ok.
**The page**: `web-smoke: exit 0`, `PAGE BUILT FROM 14807b27`, every step: load, sound, replay judged bit for bit, front screen, two tabs by link, a room made and joined from the menu, a room that cannot form saying why. The HUD in the browser: `docs/world/hud/page-recruit.jpg`.

**Still wrong**
- The slice just lost is very bright for its half second.
- At 390 wide your bar is short even with nobody on the other side.
- The score is small on pale sand; empty meters are plain dark lines, and "Hit:" sits apart from them.
- Tiles name the plain click only, not a held button, a jump attack, or `Q` and `E` but for Rush.
- The old window behind "Everything else" keeps its old looks. Alone, the creature list is no longer seen at all; Hunts has taken its place.

**Not run**: pictures of a match of three or four, a hill match, the Blood mage's grey health; a person playing it.

**TIME**: one Sonnet worker, 95 minutes in three goes; the lead about 40 beside other work. BUILD ALERT: none since the 12.1-minute one already sent.

**I followed these principles for this:** D1 (the HUD and nothing else), D2 (the bar's draining slice is the creatures' own rule, used again), D4 (every picture opened and judged at three sizes, faults listed), D5 and D6 (this page). D3 is the page check and the pictures: nobody has played it.

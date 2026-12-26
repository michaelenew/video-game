# Offer 11 -- the smaller HUD, and the front door put right (2026-12-24)

Tested head 3ba1dbd0, on line 88753163 (merged in, built and gated together). **It holds [offer 10](offer-10.md) and replaces it**: take this one only.

**1. A fault in offer 10, fixed.** With the menu up, the game stood still even while a room waited for its friends, and a waiting room meets people only while the game runs. Two tabs in one room waited for ever. A game with a room open is no longer stopped.
Checked in the browser: a room made from one tab's menu was joined from another's, and both said they were in a group. The same check failed before the fix. Opening a room's link directly in two tabs works too (`room-smoke.mjs`).

**2. The smaller HUD** (step 2 of [the plan](../front-door/README.md)). Dev mode keeps everything that was there.
- **Gone:** the 0 (a versus match keeps its score), the three-line readout, the kit sentence, and the recruit's two meters and "Hit:" pips.
- **A tile a click**, bottom centre, as the mouse lies: the weapon's name and two words. The recruit starts with "Bare hands, short swing" and two empty tiles. A move held back dims its tile. The Champion has a fourth for Rush.
- **One line over the tiles, only when it is true:** what can be taken here, a salve held, the Blood mage's stored spell, the Bulwark's weight, and in versus how far a blow launches you.
- The names and words come from the simulation (`sim::moves::clicks`, `Carry::click_words`), and a test holds them to what each button throws. Nothing new in the `World`.
- Pictures: [`docs/world/hud/`](../hud/README.md). Best: `recruit-spear.jpg`, `champion.jpg`; before: `before-recruit.jpg`.

**3. Behind the Stopped screen there is no HUD**, so nothing runs into its words. **A hunt was picked and started by clicks** on the desk: `docs/world/front-door/built/hunt-started.jpg`.

**Proof, by the lead**: `./scripts/gate.sh` PASS in 699 s at 3ba1dbd0: 3447 passed, 0 failed, 54 ignored; versus pins among them; frame budgets ok.

**Still wrong**
- At 480 wide the Champion's meters and the Blood mage's heart meter run into the first tile.
- The meters and pips still have no words.
- Tiles name the plain click only: not a held button, a jump attack, or `Q` and `E` (but for Rush).
- Versus asks for a class twice; the old window behind "With a friend" and "Everything else" keeps its old looks.
- The health bar's label and the versus score are still in the old face.

**Not run**: pictures of the tiles for the Elementalist, Reaver, Dual mage and Bulwark; the tiles in the browser, except as the room check loaded them; a phone-sized landing; a person playing any of it.

**The owner's to judge:** the two words on each tile are the worker's (`crates/sim/src/moves.rs`, `clicks`). Offer 10's assumptions stand.

**TIME**: one Sonnet worker, 57 minutes; the lead about 35 beside it. BUILD ALERT: none in this job.

**I followed these principles for this:** D1 (step 2, and one fault), D2 (one list of words, held by a test), D3 (the room check run until it passed; a hunt walked by mouse), D4 (pictures opened and judged, faults listed), D5 and D6 (this page).

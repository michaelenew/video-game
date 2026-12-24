# Offer 10 -- the hunter's words on a black fade; a front door (2026-12-24)

**Replaced by [offer 11](offer-11.md)**: a friend could not join from the menu in this one.

Tested head b1f6fb5d, on line 1b124ce5 (merged in, built and gated together). It merges with line 88753163 without a conflict; that pair has not been gated. After b1f6fb5d the branch has only this page, pictures, and a click position in `crates/web/menu-smoke.mjs`.

**1. The hunter's words** (the owner: "Do a black fade up from screen bottom, whole width, choose better font")
- A black fade rises from the bottom edge across the whole width and is clear by about a quarter of the height. No box. "Senior Hunter" in gold small capitals, his words centred under it.
- The face is **Alegreya**, a book face with a pen in it, under the SIL Open Font License (`crates/game/assets/fonts/OFL.txt`). Weighed against Vollkorn (heavier) and Spectral (thinner on the dark): [`faces.jpg`](../voice/faces.jpg).
- Size: 57,772 bytes for both files, about 35 KB compressed. The whole page is 54.0 MB, 21.4 MB compressed.
- While he speaks, the kit line, the wagon's creak, the readout and "The Underfall" are put away. Health, crosshair and creature bars stay.
- The same face now sets the kit line, the place's name, the rock's offer and the round banner. **Not** the health bar's label, score or meters: numbers that change every frame still use the old one. The HUD job is next.
- Pictures: [`docs/world/voice/`](../voice/README.md). Best: `after-first.jpg`, `after-longest.jpg`, `page-first.jpg` (the browser). Before: `before-first.jpg`.

**2. The front door**, steps 1 and 3 of [the plan](../front-door/README.md)
- **Started with nothing asked for, the game opens on a landing screen** over the live Underfall: Play, Hunts, Versus, With a friend, More, Settings, Quit. Play is the recruit in the Underfall. The valley is under More.
- **Back works, and Esc is the same step.** In a game, Esc stops it (unless somebody else is in it): Back to the game, Start again, Settings, Everything else, Leave.
- **Dev mode is a switch in Settings.** `H`, `V` and `N` work only in dev mode. The other letter keys are as they were.
- Links, rooms and command lines go straight to what they ask for, as before.
- **A crash found on the way and fixed:** going from the Underfall to the valley from inside the game stopped the program. It could not be reached before by a menu.
- Pictures: [`docs/world/front-door/built/`](../front-door/built/README.md).

**My assumptions, for the owner to overrule:** Play always starts the recruit afresh and remembers nothing; five classes are offered (not the Bulwark); the title says "Arena" until there is a name.

**Proof, by the lead**: `./scripts/gate.sh` PASS in 780 s at b1f6fb5d: 3433 passed, 0 failed, 53 ignored; versus pins among them.
- **Desk, by mouse:** every screen opened; Play; Versus into a fight; the valley and back out to the landing.
- **Browser** (built one commit earlier: one sentence on the Leave screen differs): landing, Play, the hunter's first line, Esc; a replay saved; a room made from the menu.

**Still wrong**
- Behind the Stopped screen the old HUD shows through and runs into the words, worst in the town.
- Versus asks for a class twice: on the screen, then in the match's own twelve-second pick.
- "With a friend" and "Everything else" open the old window with its old looks.
- On a tall phone the last word of the longest line sits alone; at 480 wide the speaker's name is 12 px.
- A kit message that runs out while he speaks is never seen.

**Not run**: a hunt started by clicking it (a test opens games one from inside another; no hunt was clicked); a second player joining from the menu in the browser: my check ran out of time twice, once through my own wrong click and once with two pages open on this slow renderer; a replay's judging; the landing on a phone-sized page; a person playing any of it.

**TIME**: one Sonnet worker, 50 minutes, on the words; the front door by the lead, about 95 minutes with builds.
`BUILD ALERT: cargo test -p game -p manual, 14.5 minutes, HEAD b9da3e58, 4 files changed, 14 insertions(+), 2 deletions(-) (crates/game), cold (377 crates)`

**I followed these principles for this:** D1 (two jobs, each named), D2 (one way to open anything; one place for the face), D3 (walked by mouse on the desk and in the browser; the crash came out of that), D4 (pictures opened and judged, faults listed),
D5 and D6 (this page). D7 is about kits and does not apply. No person has played it.

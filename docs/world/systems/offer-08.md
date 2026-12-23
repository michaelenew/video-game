# Offer 08 -- the winner keeps the kit; three plans (2026-12-23)

Tested head 4ef8cbc5, on line ba882a21 (merged in, built and gated together). The commits after it are documents only.

1. **A Novice who wins the hunt keeps its weapon, armour and salves** (`World::quiet`). It lost them all and was told "you have a class now"; two blind walkers
   met it today. **A fall on a jump course** stripped the kit the same way (`World::step_course`) and is fixed with it. Tests: two in `sim/tests/novice_death.rs`; both
   fail without the fix.
2. **Plans, for the owner to choose from; nothing built:** the three clicks one at a time, with six blind walks
   ([`intro-clicks/`](../intro-clicks/README.md)); the front door and the HUD ([`front-door/`](../front-door/README.md)); losing a fight ([`lost-fight/`](../lost-fight/README.md)).

**Proof, by the lead**: `./scripts/gate.sh` PASS in 601 s at 4ef8cbc5: 3335 passed, 0 failed, 42 ignored; versus pins among them; format, lint, browser check and frame
budgets ok. No new `World` bytes.

**Not run**: a blind walk of the fix. The words after a won hunt are as flat as they were.

**TIME**: this checkout's gate built for 193 s. BUILD ALERT (sent when it came): the browser build, 12.2 minutes, cold, for the pictures of the page.

**I followed these principles for this:** D1 (a plan before each build), D2 (one small fix), D4 (the pictures in `front-door/today/` were opened and judged), D5 and D6 (this page). D3's play check
is the gate and the two tests; no new place or creature is in it.

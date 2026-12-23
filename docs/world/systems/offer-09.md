# Offer 09 -- a health bar over every creature; a lost hunt says nothing (2026-12-23)

Tested head a7149df8, on line 1f675880 (merged in, built and gated together).

The owner: "just give everything a health bar that lives in clear view and moves with the thing. Otherwise it gets hard to tell what you're damaging."

1. **Every creature that can be hurt has a bar over it that moves with it**: monsters, each animal of a herd or pack, bred animals, and one for a swarm. `view::bars` says which, where and how full
   (no allocation, nothing new in the `World`); `game::bars` paints it.
   - **Clear view:** painted on the screen, not in the world. It always faces you, stays one size, and nothing covers it. A wall or a hill between you and the animal does hide it, so it gives nobody
     away. When the animal's top is off the screen, its bar waits at the edge.
   - **A hit moves it:** the slice just lost stays lit for about half a second and then drains, never narrower than 3 pixels, and the bar flashes. So 26 off 7000 can be seen. Frames run again by the netcode do not flash
     twice (tested).
   - **Quiet until it matters:** an unhurt small animal has a thin, dim bar; hurt or attacking, a full one. None past 40 m unless it is after you.
2. **The old fixed bar is gone.** It said the same thing further from where you look, and only for some. Its second line, how close a creature is to being knocked down, is now a thin line under the new
   one. **What goes with it:** one bar for all that is left of a pack. The bar of the other fighter in versus is unchanged.
3. **A lost hunt no longer says "the ... stands".** Nothing else about losing is changed: the owner has [three ways](../lost-fight/README.md) to choose from.

**Pictures**, with what is still wrong with each: [`docs/world/bars/`](../bars/README.md). Best first: `brackenmaw_15m.jpg`, `small_5m.jpg`, `lakestilts.jpg`; before: `before_bred_no_bar.jpg`.

**Proof, by the lead**: `./scripts/gate.sh` PASS in 588 s at a7149df8: 3354 passed, 0 failed, 43 ignored; versus pins among them; format, lint, browser check and frame budgets ok. Measured by the worker: `view`'s half of a frame is 0.3 microseconds for one monster and 49 with bred creatures and a swarm.
The painting and the sight checks in `game` were not measured.

**Still wrong**
- A herd struck all at once is a pile of bars, and which is whose is guesswork.
- A swarm's one bar hangs inside a much wider cloud.
- The Brackenmaw's bar is two to three times as wide as the animal at 15 to 25 m.
- In a crowd, an unhurt animal whose bar would lie on another's shows none, so "everything" is not quite true there.
- A huge animal nearly off the screen leaves its bar in a corner, where it looks like part of the HUD.

**Not run**: the page in a real browser (its type-check passes); a fight played by a person; a picture of a bar hidden by a hill, though that is what the code does. The pictures' harm was set by a capture hook, not by blows.

**The owner's to change by eye**: every size, distance and time is a named number at the top of `crates/view/src/bars.rs`. They are not in the F7 panel.

**TIME**: one Sonnet worker, 40 minutes, builds included. No BUILD ALERT.

**I followed these principles for this:** D1 (one job), D2 (one rule for all, end to end), D4 (every picture opened and judged; faults listed), D5 and D6 (this page). D3's play check is the gate and the pictures from
the fighter's own camera; no person has played it.

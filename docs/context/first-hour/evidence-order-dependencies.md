# The evidence tools and the class order (2027-01-02)

Owner: "Recruit alone" (the first hunt is fought by the Recruit and earns the class). **BUILT 2027-01-02 in the evidence tools, on the Camp lead's simulation half**
([first hour](../first-hour.md), [classes](../classes.md)). The game's half (drawn hunters, prompts, flash) is the Camp lead's.
Scope: `crates/play`, `crates/tell`, `crates/tend` tests and `rig/`.

**The order every tool now assumes:** summit (hear the captain out, X, leave **as a Recruit**), camp, hunt, plate lifted, class taken at a camp hunter (one X: class, flash, notch). Nothing is chosen at the summit.

| Tool | What it does now |
| --- | --- |
| `play`, `start underfall novice` | At the captain, once he is done (20 s after his hail), `obs` shows the sim's own line `[X] Go with the column` and `take` leaves; the reply says "the relief party reaches Harrowgate". The tester arrives a Recruit, loot and morph kept. |
| `play`, the camp | `obs` lists the camp's five hunters within 30 m. On a hunter's mark with the plate, `take` (or `take <class>`) is the class (the game's line is `X  Hand over`): "You become the <Class>.", then "cuts a notch", on the frame of `World::became`. |
| `tell journey <class>` | Takes the wreck's spear, hunts as the Recruit (a scripted defeat, then a win), lifts the plate, walks to the class's hunter; "I become the <Class>." at `became`. The lesson comes after the class, because the teacher gives a Recruit none. `--skip-lesson` and `--solo` work; `--bank` loses its watch on the bank, as it did before this change. |
| LEDGER block, `rig/walk-ledger.py` | wreck, walk, climb, summit (to the leave), camp, hunt (to the plate lifted), plate (to the class taken), notch (0:00, the same press). `choice@` is the time of the class from the wake: the number set against 45 to 55 minutes. The script still reads logs of the old order. |
| `tell exchange recruit` | The real Recruit with the spear. Naming a class gives the same hunt and says so first: for a class's own fight use `--tape`. |
| `tell first-hour` | Staged at the captain, a live arrival and walk to the first warning as the Recruit, then a second staged start for the one X. |
| `tell screentext` | Counts the leave line (observed, from the sim) and the hand-over line `X  Hand over` (mirrored from the game). The hunters' lines, "Show the plate", "First notch" and the release line are gone. |

## Starts
| `start ...` | What it is |
| --- | --- |
| `recruit_camp` | "the Recruit in camp": on the road in, hunt laid, no plate (`sim::harrow::start::recruit_camp_start`) |
| `recruit_hunt` | "the Recruit at the roadside hunter": 2 m from the roadside hunter, no plate, looking west over the rise |
| `recruit_hunter <class>` | "the Recruit at the hunter with the plate": on that hunter's mark, one `take` from the class |
| `harrowgate <class>`, `harrowgate_hunt <class>` | unchanged: graduated starts, for a class's own fight |

`recruit_camp` and `recruit_hunt` also take the word `recruit`, so `walks.py ready recruit_hunt recruit` pins one.
**All three were bare-handed** (recorded before 2027-01-02's kit save): `recruit_camp_start()` now holds the spear and a camp line carries the kit (`recruit_camp_start_bare()` for the old start), so a new hunt from it is the armed Recruit of the [fight sheet](../creatures/fight-sheet.md).

**Trap found (2027-01-02):** `harrowgate_hunt` set the body facing west but the look east (321 degrees, toward the teacher), so the three [placed walks](evidence-placed-hunt.md) did not begin looking over the rise. Fixed for both placed starts and held by `play/tests/first_hunt_proof.rs`.

**Where the rig is ahead of the game (read in the source 2027-01-02, not seen in a picture; the Camp lead's to settle):**
- The game draws the speech block's prompt only while somebody speaks (`game/src/voice.rs`), and the captain has stopped when leaving opens, so `[X] Go with the column` looks never to be drawn, though X works. The rig shows it.
- ~~The game marks the teacher and offers "X  Train with the captain" to a Recruit, who is given no lesson; the rig hides both.~~ Settled 2027-01-02: a Recruit now has the course `first_cuts` there, and the rig (`obs` marker, `at_teacher`, `take`) shows and starts it as the game does (`crates/play/tests/step_up.rs`).

**Weapons never break** (owner: "No breaking weapons, ever"): `gear` and `obs` say a weapon is whole; the blows-left count is gone.

**Owed:** a re-baseline of the blind walks through the new beat; none has been walked in this order.

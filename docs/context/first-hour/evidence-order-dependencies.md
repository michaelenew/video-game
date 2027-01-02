# The evidence tools and the class order (2027-01-02)

> **Historical wording (noted 2027-01-02, the Camp lead):** where this page says 'the roadside hunter', 'Show the plate' or 'two presses', those were true of the game when the walks were made; step A removed that hunter and the choice (the way to the hunt is now the lit stakes and the plate is one `take` at a camp hunter; `Go with the column` is fixed in code). The placed starts still stand at that hunter's old spot (-91,40) as a position only.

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

## Felled in the first hunt: what an observed retry looks like (read in the sim, 2027-01-02)
- **Stood up the next frame, no pause:** `World::stand_back` puts the seat on the camp road (`harrow::ARRIVAL`, (-62, 24)), **whole** (1000), class, weapon, salves and morph kept (`Carry::kept_through_death`). The round does not end.
- **One line:** `breed::world::downed_by`, on that one frame, by the move the animal was in: Charge "Step out of the purple lane, ...", Rear slam "Back off when it rears, ...", Stomp "Keep clear of its forefeet, ...", anything else "Dodge its charge, then strike while it is spent." The game shows it for 12 s and turns the view down the road back.
- **The animal is whole at once:** the road is about 160 m from its mark and nobody is within `FirstResetFar` (120 m), so its health is full and its chase cleared. Left between 35 m (`FirstHuntLeft`) and 120 m it mends only `FirstMendHp` (3) a second. Either way it walks home.
- **In a walk's log:** `ev dead you died -- you stand up on the camp road, whole. On the screen: "..."`. Until this was added `play` said only "put back at -62.0,24.0", with neither the line nor the turned view: an earlier log's death has to be looked for under those words.

## Starts
| `start ...` | What it is |
| --- | --- |
| `recruit_camp` | "the Recruit in camp": on the road in, hunt laid, no plate (`sim::harrow::start::recruit_camp_start`) |
| `recruit_hunt` | "the Recruit at the roadside hunter, a guard's spear in hand": 2 m from the roadside hunter, no plate, looking west over the rise. **Armed by the real road:** before the first reply it wakes at the wreck, takes the spear with the ordinary Take, hears the captain out and leaves by `wreck::Camp::leave`; the walks between are `Stand` events. All of it is on the tape from the `underfall` start, so it replays; it begins at frame 1204 (`rig/walk-ledger.py` counts from there). |
| `recruit_hunt_half` | `recruit_hunt` with half the bar gone (500 of 1000; the reply says "at half health"), to see a death and the retry. The half is taken by the game's own fall at the hunter's feet, a `Stand` on the tape, so `tell exchange --tape` reads the same fight. It costs about three seconds and nothing else: health aside, the world is the armed start's. Begins at frame 1375. **Only the first try is at half:** standing up is whole |
| `recruit_hunt_quarter` | the same with a quarter left (250 of 1000; "at a quarter health"). Begins at frame 1408 |
| `recruit_hunt_bare` | the same place bare-handed, from the saved camp start, frame 0. **This was called `recruit_hunt` until later on 2027-01-02**, so the three [Recruit walks](evidence-recruit-hunt.md) are its rows |
| `recruit_hunter <class>` | "the Recruit at the hunter with the plate": on that hunter's mark, one `take` from the class |
| `harrowgate <class>`, `harrowgate_hunt <class>` | unchanged: graduated starts, for a class's own fight |

`recruit_camp`, `recruit_hunt` and `recruit_hunt_bare` also take the word `recruit`, so `walks.py ready recruit_hunt recruit` pins one.
**Armed or bare (2027-01-02, after the camp line's kit save):** `recruit_camp_start()` now holds the spear, so `recruit_camp` and `recruit_hunter` are armed (the spear is left behind at the class anyway); `recruit_hunt` is armed by the wreck's take; `recruit_hunt_bare` keeps empty hands by using `recruit_camp_start_bare()`. The three [Recruit walks](evidence-recruit-hunt.md) recorded before the kit save were bare-handed.

**Trap found (2027-01-02):** `harrowgate_hunt` set the body facing west but the look east (321 degrees, toward the teacher), so the three [placed walks](evidence-placed-hunt.md) did not begin looking over the rise. Fixed for both placed starts and held by `play/tests/first_hunt_proof.rs`.

**Where the rig is ahead of the game (read in the source 2027-01-02, not seen in a picture; the Camp lead's to settle):**
- The game draws the speech block's prompt only while somebody speaks (`game/src/voice.rs`), and the captain has stopped when leaving opens, so `[X] Go with the column` looks never to be drawn, though X works. The rig shows it.
- ~~The game marks the teacher and offers "X  Train with the captain" to a Recruit, who is given no lesson; the rig hides both.~~ Settled 2027-01-02: a Recruit now has the course `first_cuts` there, and the rig (`obs` marker, `at_teacher`, `take`) shows and starts it as the game does (`crates/play/tests/step_up.rs`).

**Weapons never break** (owner: "No breaking weapons, ever"): `gear` and `obs` say a weapon is whole; the blows-left count is gone.

**Owed:** a re-baseline of the blind walks through the new beat; none has been walked in this order.

## Owed when the Camp lead's b36e0533b reaches the line (2027-01-02)
The game now offers "X Train with the captain" only to a class with courses (`sim::targets::has_lesson`). `crates/tell/src/screentext.rs` `yard_prompt` (about line 620) still offers it to a Recruit: use `has_lesson` there. Their test shows a newly advanced class does get its first course at the teacher; the armed-walk testers who stood at the teacher as a Recruit, before advancing, found nothing, and after advancing found a course.

**Phantom hunter text removed (2027-01-02, from the Camp lead):** `play` (observe.rs) told 'Your hunter by a glowing marker' and 'Your hunter points over the rise...' near the old roadside hunter's spot (-91,40), and `tell screentext` counted that line; the game draws and says neither (step A removed the hunter). Both gone; the placed hunt starts (`recruit_hunt*`, `harrowgate_hunt`) still stand there as a position and now show the lit stakes to the tester, as the game does, so **walks of those starts made before this commit had no lit way and a line the game does not say**.

**East arrival (2027-01-02, line 6db6d2dea):** `start recruit_arrival recruit` is the Recruit armed with the spear on the east rise (`harrow::ARRIVAL`), opening as the game's first view does (west, 0.22 rad down over the camp); `recruit_camp` is the bend (`harrow::ROAD`) where defeat and a reload stand; `recruit_plate` is the Recruit with the plate on the herd's ground. The walks made on `recruit_camp` before this (L to O, R1 to R4, S1, S2) began at the bend, not on the rise.

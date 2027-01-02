# Three screen-only walks from the placed hunt start, on the Fights offer (2027-01-02)

> **Historical wording (noted 2027-01-02, the Camp lead):** where this page says 'the roadside hunter', 'Show the plate' or 'two presses', those were true of the game when the walks were made; step A removed that hunter and the choice (the way to the hunt is now the lit stakes and the plate is one `take` at a camp hunter; `Go with the column` is fixed in code). The placed starts still stand at that hunter's old spot (-91,40) as a position only.

**Labelled: placed start + screen-only mode.** `start harrowgate_hunt <class>` (the fighter stands beside the roadside hunter, facing the rise; skips discovery of the hunter) with `--sight screen` ([the mode](evidence-screen-mode.md)), on the merge of the line with the Fights lead's offer (1aecd8e): recoveries 64 to 118 frames, the animal 433 health, no guard. Build: commit `c03be0e`. Audits PASS ×3; reports and per-walk `build.txt` (the commit and the kept binary): [folder](../../world/playtests/2027-01-02_first_hour_screen_placed_hunt/). Classes are not the Recruit (the Recruit start waits on the Camp lead's step A); model testers are a probe.

**Correction (2027-01-02, found after):** the start turned the body west but the **look** east, toward the teacher (each log's first line says `look 321/0`). The tester saw the camp side first, so "from the hunter's feet, facing the rise" below is not what was tested, and the 5 to 6 minutes of finding are partly this fault's. The fight rows are unaffected. The start is fixed; the finding time is owed again.

## Reading each fight: the observed row (the fight sheet's columns)
Each walk's log was rebuilt into a tape with `rig/walk-tape.py` on its own kept binary and **matched the walk at every command that carries a frame and place** (194, 136, 141); `tell exchange --tape` then reads it. Designed row for comparison: [fight-sheet.md](../creatures/fight-sheet.md) (10 to 15 windows used, 29 thrusts in them, length 42 to 166 s).

| | Champion | Shadow Reaver | Elementalist |
| --- | --- | --- | --- |
| Found the herd (first sight of b65) | 5:32 | 5:12 | 6:28 |
| 1 warned moves faced / avoided | 10 (4 never struck) / 5 | 4 / 3 | 6 (1 never struck) / 5 |
| avoided by | 5 dodge | 3 dodge | 2 dodge, 2 off the mark, 1 distance |
| 2 dodge pressed, frames after the warning | charge at 16 | charge at 16 (not avoided), stomp at 43 | charge 16 to 37 |
| 3 blows landed / in recoveries | 15 / 4 | 32 / 7 | 56 / 17 (fissure) |
| 4 landed per recovery (charge) | 1.0 of 2.0 thrown | 3.0 of 3.0 | 2.8 |
| 5 hits taken | 1: stomp 158, thrown and floored | 1: charge 350 of 750 health, thrown and floored | 0 |
| 6 length, first warning to its fall | 27.6 s | 13.9 s | 23.1 s |
| Reaction log (early presses / chained) | 0 of 57 / 0 | 0 / 0 | 0 of 11 / 0 |

## My reading
1. **From the hunter's feet it still took 5 to 6 minutes of game time to find the herd.** The line "Over the rise, grazing by the stream" carries no bearing; the quarry lies west, the fighter faces west, and all three went east, north and south first, stuck on walls and slopes, and one went to the teacher instead of the hunter. Their words: "I wanted a landmark or bearing on the screen"; "`go hunter` was rejected"; "the hunter gave no direction". **This is the single biggest cost in the first hunt** and it is the same finding as worst-ten #3/#4, now measured with discovery of the hunter removed.
2. **The fight, once found, took 14 to 28 s of contact against the designed 42 to 166 s.** Three model testers won it with at most one hit taken each, thrown and floored once in two of three. All three read the violet lane, the disc and the fan from words and dodged (5, 3 and 5 avoided); the Reaver dodged the charge at 16 frames after its warning and was still caught when the lane turned red (350 of 750, thrown and floored). The fight is still short for these classes; the numbers are for Champion, Reaver and Elementalist kits, **not the armed Recruit the row is designed for**, and the tool shows the Reaver and Elementalist landing 32 and 56 blows where the designed spear needs about 29 in recoveries.
3. **What they said they could not tell:** how long a tell gives before the violet turns red ("read how many swings or how much time a tell gives me"); the warning's opening window (no timer or sound); "which weapon I am holding". Words they liked: "the violet lane was very readable", "dodge the violet shape, wait for it to hang its head, then hit" (all three).
4. **Limits:** model testers (probe); the three classes are not the Recruit; the wind-up sentences are cleaner than silhouettes; a tester who reacts exactly at the reaction limit (16 frames) cannot be told from one who anticipated; the hunt is the only fight measured; no tester died, so retry is still unobserved; log and tape match only on the same build (kept per walk now).

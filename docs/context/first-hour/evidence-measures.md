# First-hour rig measures (2027-01-02)

Scope: the scripted route of `tell journey <class>` on this build. **A pilot that knows the climb and the quarry is not a player**: these numbers
show what the game puts in front of someone and how the timing falls, not how long a person takes (the blind walks took 2 to 3 times as long).
Raw outputs: [baseline folder](../../world/playtests/2027-01-02_first_hour_baseline/) (`rig-*.txt`).

## Route clock (`tell journey champion`, full and `--solo`)
**New order (2027-01-02, the Recruit hunts with the wreck's spear):** first step of the fall 103 s, roof 159 s, leaves the summit 180 s, windup 203 s, scripted defeat 241 s, first blow 265 s, kill 296 s (hit in 11 of 13 openings, no damage taken), plate 298 s, class and notch 320 s, lesson 332-337 s. Replays from zero (frame 20219).
**Old order, the class's hunt:** wake 0.4 s, first step of the fall 101 s, roof 157 s, class 162 s, teacher lesson 171-176 s, quarry seen 194 s, windup 197 s, **defeat 217 s** (deliberate: walks into its blows),
retry seen 235 s, first blow 241 s (24 s after the fall), kill 269 s (hit 12 of 14 openings), plate 271 s, notch 287 s. Reloads and a from-zero replay match (frame 17225).
The whole route is 4.8 minutes when nobody is lost; the blind testers' game times were 10+ minutes without finishing.

## Dead time (`tell walk underfall`, wake ledge to the fall's foot)
1:41, 37 new things (22 a minute), longest stretch with nothing new 14 s; the fall is on screen 72 % of the walk. The pilot walks straight; testers took 2 to 5 minutes of game time on the same walk and
**all three complained of it**. `tell run` on the whole journey: 144 s walking and standing in 12 stretches "with nothing happening", the longest 32 s, then 62 s more.

## Fairness of failures (`tell fair champion`, the crossing course)
A good run: 0 failures. Good run jumping 8 frames early: 4 failures, 4 of 4 with a named cause, redo 2.7 s mean (8.1 worst). 20 frames late: 1 failure, 10.7 s. **A beginner-skill run: 362 failures, only 4
(1 %) with a named cause, 358 with no fix worked out**; redo 0.7 s mean, 11.4 s worst. (A scripted clumsy hand, a probe.) For the first hunt, the failure is the defeat: 20 s from first hit to the fall, then 24-26 s back to a first blow, 53-60 s to the kill; the game names the cause in one line ("Keep clear of its forefeet...").

## The new count: every line of text the screen showed (`tell screentext`)
New tool, `crates/tell/src/screentext.rs`, 9 unit tests. Each line is tagged observed (a sim/view function called), mirrored (game-only composer restated with file and line) or STATIC.

**New order (2027-01-02), lesson included:** Champion 96 lines (62 / 11 / 23) in 337 s, Reaver 100 (62 / 15 / 23), Elementalist 99 (63 / 13 / 23), Blood 104 (66 / 15 / 23), Dual 97 (63 / 11 / 23): the OTHER lines fell from 30-32 to 23 with the hunters' lines, "Pick a hunter", "First notch" and the release line gone; two prompts came, `[X] Go with the column` and `X  Hand over`. **Composed is not drawn:** the first of the two is likely never on the screen ([why](evidence-order-dependencies.md)). The table and the two paragraphs under it are the old order.

| class | route s | lines | QUANTITY | TIMING | OTHER |
| --- | --- | --- | --- | --- | --- |
| Champion | 287 | 106 | 63 | 13 | 30 |
| Shadow Reaver | 298 | 115 | 68 | 17 | 30 |
| Elementalist | 284 | 127 | 82 | 15 | 30 |
| Blood mage | 309 | 114 | 64 | 18 | 32 |
| Dual mage | 301 | 90 | 47 | 13 | 30 |

About 18-27 lines a minute, 6 OTHER a minute. Most QUANTITY is damage numbers. 16 of the 30 OTHER are button tiles re-shown after each speech; distinct OTHER texts are 17-18 per class: Maren's four lines, the place banner,
the captain's three, one cover card, the roadside hunter's two, "First notch", and a one-line class blurb. Those are what should become pictures first (story speech and directions: "Over the rise, grazing by the stream" is
the **only** direction to the quarry, and **no blind tester saw it**). TIMING lines are key prompts, the defeat advice (one of four sentences) and one line per lesson course.
Cannot see: layout, font size, fade; menus; the morph prompts (none fire on this route); `camp_note` (the kit notes 'Taking the Spear.', 'Your weapon is cracked', 'The spear splinters.', set at main.rs:9242-9736): **confirmed dead by reading, 2027-01-02** (written and cleared, read by nothing; not removed) — a player is never told their weapon cracked; `morph_note` is drawn (tended.rs:297) in a panel this route never opens; nine summit lines a slow player hears that the fast route skips; twelve opening-film captions before the wake.
Run: `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu ./target/release/tell screentext <champion|reaver|elementalist|blood|dual|all> [--all]`.

## Can a hunt be narrated yet? **It could not; now it can (`tell exchange`).**
The text below, up to the next heading, is what was missing on 2027-01-02 morning. Built the same day: see the next section.
`tell run` over the journey's hunt says 51 times "the Sword struck nothing" and 5 blows landed; the quarry is not in it. The narrator is player-centred (`narrate.rs`: a creature is only a box for the space reader). The only creature
sentences are `journey.rs`'s own: first windup named once, "recovers ... there is an opening", openings hit/total, kill time. Needed for a creature as opponent: (1) its **warning**: which move, how many frames of notice, from where, was it on screen; (2) the **move**: reach and direction against the fighter, telegraphed floor mark or none; (3) its **recovery**: the opening window in seconds and whether the player's blow used it; (4) the **outcome of each exchange**: a blow turned (by mail, by dodge, by block), taken in full, or avoided, with hp before and after; (5) the knockdown and getting up, once that work lands. The `play` text tester already gets several (windup frames, `ev hit` bearing and amount, `armour turns N`), so the parts exist; the missing piece is a `tell` reader that joins them per exchange.

## A fight can be narrated now: `tell exchange`
`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu ./target/release/tell exchange <class> [--solo] [--skip-lesson] [--save FILE] | tell exchange --tape FILE`. Modules `crates/tell/src/exchange.rs` and `fall.rs` (the fall), tests in both and `tests/exchange.rs`. One line per exchange:
the creature's **warning** (move, frames of notice, distance, bearing off the look, on screen or not, floor mark), its **move** (reach, gap, on the mark, landed), its **recovery** as an opening (window in seconds and whether your blow landed in it) and the **outcome** (what armour took, taken in full, felled, hp before and after, hit-stun). A blow that throws the fighter adds the **fall**: THROWN, FLOORED, then ROSE, ROLLED OUT or RIGHTED IN THE AIR, timed from the blow, and how far into the window the recovery was pressed. Then a summary per try, with times thrown and floored, seconds on the floor, early and late recoveries.
On the scripted first hunt (rerun 2027-01-02 with the knockdown in; the [baseline folder](../../world/playtests/2027-01-02_first_hour_baseline/)'s `rig-exchange-*.txt` are from before it):

| Class | Try 1 (scripted loss) | Try 2 |
| --- | --- | --- |
| Champion | 9 exchanges, hit 6, floored 2 (1.5 s down), felled | 18 exchanges, hit 1, openings used 13 of 18, first blow 0.1 s after first warning |
| Reaver | 3, hit 3, floored 2 (1.5 s), felled | 16, hit 1, openings 7 of 16, 2.7 s |
| Elementalist | 10, hit 6, floored 2 (1.5 s), felled | 5, hit 0, openings 5 of 5, 2.5 s |

The Reaver's and Elementalist's try 1 opens with the charge at 19 m (the Champion's at 11 m, a miss): 65 frames (1.1 s) of notice, a 12 m floor line, 350 (35 %) when it lands. Fast moves give little notice: bite 22 f, tailsweep 38 f, stomp 41 f, rearslam 68 f.
**Thrusts landed per recovery (2027-01-02, `crates/tell/src/opening.rs`).** Each RECOVERY says the blows thrown, the blows landed and the seconds within reach; each SUMMARY means them, and a line under it gives the animal's health over the damage of a landed blow; `tell journey`'s LEDGER ends with the hunt's mean.
Scripted Champion: 0.0 over 8 recoveries in the scripted loss, 0.8 over 18 in the win (in reach 0.4 s of 0.8 s); 379 health / 12.2 a blow = about 32 landed blows. *Within reach* asks whether the blow last thrown would touch the animal from there, turned to it: `state::hitbox` for a swing, the declared reach plus body radius for a blow the crosshair places.
**The Recruit hunts in the journey (2027-01-02):** `tell exchange recruit` is a real Recruit with the spear. Its win: 1.3 thrusts landed a recovery over 7 (3.0 after the Charge, 1.0 after a Stomp or Tail sweep, where 4 and 2 fit), 41 blows landed for 433 (9 in recoveries, 32 outside), 34.6 s, no hit taken; over both tries 0.6 over 16. Below the sheet's 2 to 4 a window: the pilot wins by striking outside them. Any other fight, a tape: `tell exchange --tape FILE` on what `play`'s `save <path>` writes. The blind rig refuses a tester's `save`, so rebuild it: `python3 rig/walk-tape.py /tmp/blind-logs/slotN-*.log --bin <that walk's play> --out FILE` sends the log's commands to `play` and sets frame and place beside the log's, saying at which command they part (exit 1).
**Keep each walk's `play` and its commit:** `slotN-play.bin` is overwritten by the slot's next walk. Checked 2027-01-02: the 03:45 slot 2 walk replays exactly (226 commands) on its own pinned binary and parts at command 143 on that morning's 06:35 build; a tape needs a `tell` of the same commit too.
**The observed row (2027-01-02, `crates/tell/src/observed.rs`).** After each SUMMARY, `tell exchange` prints `OBSERVED ROW`: the six columns of the [fight sheet](../creatures/fight-sheet.md) counted from that try, one line each, what was worked out marked `[inferred]`. Only the allowed window, a recovery's full length and the blow's length come from the move tables.
**Build `tell` and `play` from the same commit**: a tape from a stale `play` plays back as another fight, and the tool opens with a WARNING when it does.
**Gaps (the tool prints its own "inferred" list):** reach is measured from the body but compared with the gap to the middle, so no "out of reach" verdict is given; "landed" is inferred from hp or armour change, not the sim's `struck`; recovery is the move's spec, not a brain flag;
floor mark's kind is named, not its colour; a blow on armour is unit-tested only (no armour in the class runs); the scripted hunter never presses a recovery, so used ones are seen in the tests alone; the sim keeps a fall's strength and the wariness after it private, and **a bred creature has no fall at all**, only a flinch; a blow that leaves no health has no fall either ("felled"); per-creature splitting is by kind, incidental crawlers on the route add noise; not validated for crowds.

## Keeping a walk's build so its fight can be read later (2027-01-02)
A blind walk's tape replays only on the `play` build it was walked on, and the slot's next walk overwrites `slotN-play.bin`. `python3 rig/walks.py collect <dir>` now copies the pinned binary to `<logs>/keep/<run>-play.bin` and writes `<run>-build.txt` beside the report (the commit the round was made ready at, and the replay command). Walks collected before this (every round in this page's earlier sections) did not keep theirs, so **no past blind walk has an observed fight row**; the next ones will.

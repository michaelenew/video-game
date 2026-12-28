# Fair and punishing, as numbers, for the mechanic courses (2026-12-28)

Computed by `cargo run --release -p tell -- fair --all-mechanic` (`crates/tell/src/fair.rs`), from `tell why` and
nothing else; about a minute. No pass marks and no verdicts: these are the numbers, to be read against the
owner's ratings (docs/design/juice-failure-calibration.md, "Fair and punishing are two numbers").

The mechanic courses, one per class where there is one: Champion `crossing` (spear jump; `finisher` after it asks
for blows, not a movement), Dual mage `span` and `chain_jump`, Blood mage `zip`, Shadow Reaver `dash_jump`
(dash to the shadow, jump as you arrive), Elementalist `structure` (raise two stones, jump as they rise).
`tell fair <class|slug> [--skill good|beginner]` prints one class or course; with no `--skill` it adds the
handmade tapes.

| course | source | failures | named cause and fix | fix not worked out | one-press fix found | redo s mean / median / worst | longest wait to next attempt s | narrowest window, frames (failures with one; of one frame) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| crossing | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| crossing | good run, jump -8 frames | 4 | 4 of 4 (100%) | 0 | 1 | 2.7 / 1.2 / 8.1 | 0.0 | 3 (1; 0) |
| crossing | good run, jump +20 frames | 1 | 1 of 1 (100%) | 0 | 0 | 10.7 / 10.7 / 10.7 | 0.0 | no window |
| crossing | beginner skill run | 362 | 4 of 362 (1%) | 358 | 0 | 0.7 / 0.6 / 11.4 | 0.0 | no window |
| span | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| span | good run, jump -8 frames | 1 | 1 of 1 (100%) | 0 | 0 | 11.0 / 11.0 / 11.0 | 0.0 | no window |
| span | good run, jump +20 frames | 1 | 1 of 1 (100%) | 0 | 0 | 11.0 / 11.0 / 11.0 | 0.0 | no window |
| span | beginner skill run | 6 | 3 of 6 (50%) | 3 | 0 | 4.0 / 2.7 / 11.2 | 0.0 | no window |
| chain_jump | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| chain_jump | good run, jump -8 frames | 1 | 1 of 1 (100%) | 0 | 0 | 6.1 / 6.1 / 6.1 | 0.0 | no window |
| chain_jump | good run, jump +20 frames | 1 | 1 of 1 (100%) | 0 | 0 | 6.1 / 6.1 / 6.1 | 0.0 | no window |
| chain_jump | beginner skill run | 377 | 4 of 377 (1%) | 373 | 1 | 0.6 / 0.6 / 7.9 | 0.0 | 12 (1; 0) |
| zip | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| zip | good run, jump -8 frames | 0 | none to name | 0 | 0 | none | none | no window |
| zip | good run, jump +20 frames | 4 | 4 of 4 (100%) | 0 | 1 | 1.2 / 0.7 / 3.0 | 0.0 | no window |
| zip | beginner skill run | 98 | 4 of 98 (4%) | 94 | 0 | 2.4 / 2.4 / 3.9 | 1.1 | no window |
| dash_jump | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| dash_jump | good run, jump -8 frames | 1 | 1 of 1 (100%) | 0 | 0 | 7.0 / 7.0 / 7.0 | 0.0 | no window |
| dash_jump | good run, jump +20 frames | 1 | 1 of 1 (100%) | 0 | 0 | 7.0 / 7.0 / 7.0 | 0.0 | no window |
| dash_jump | beginner skill run | 1 | 1 of 1 (100%) | 0 | 0 | 240.0 / 240.0 / 240.0 | 0.0 | no window |
| structure | good skill run | 0 | none to name | 0 | 0 | none | none | no window |
| structure | good run, jump -8 frames | 1 | 1 of 1 (100%) | 0 | 0 | 3.2 / 3.2 / 3.2 | 0.0 | no window |
| structure | good run, jump +20 frames | 1 | 1 of 1 (100%) | 0 | 0 | 3.2 / 3.2 / 3.2 | 0.0 | no window |
| structure | beginner skill run | 1 | 1 of 1 (100%) | 0 | 0 | 240.0 / 240.0 / 240.0 | 0.0 | no window |

Sources: "good skill run" is `hunt::course` Skill::Good (60 x 90 frame limit); "beginner skill run" is Skill::Beginner
(60 x 240 frame limit, so a 240.0 s redo is a run that never got past the course); "good run, jump N frames" is the
good tape with every jump press moved N frames (`tell why <slug> --shift N --press jump`), a copy, nothing on disk touched.

## The columns

- **failures**: times the course sent her back to a checkpoint (a fall, the wrong target, a clock) plus one if the tape
  ended with the course unfinished.
- **named cause and fix** (the fair number): failures where `tell why` names a cause (too early, too late, too short,
  wrong direction, wrong target, ran out of time) AND either a one-press fix or the plain sentence that no single
  change fixes it. A failure whose fix was never worked out counts as not named.
- **fix not worked out**: `why` runs the replay search on the first three failures of a run only (each is hundreds
  of replays). The rest are unsearched and count against the share. In every run above all searched failures are
  named, so the beginner rows' 1% to 4% is the search cap, not a finding that the account is silent: read it as
  "named for the first three of N". Share among the searched failures: 100% on every row except `span` beginner
  (3 of 3).
- **one-press fix found**: failures where one press moved up to 30 frames, held up to 24 frames longer, or the aim
  turned a quarter, would have got past the failing point.
- **redo s mean / median / worst**: `why`'s "Redo N s": seconds from the restart to the failure, over the run's failures.
- **longest wait to next attempt**: `why`'s "back in control N s after the fall", the largest over the failures.
- **narrowest window**: the width in frames of the shifts of the blamed press that work, the narrowest over the failures
  that have one; in brackets, how many failures have a window and how many of those are one frame wide (the
  `frame-perfect tricks` count). Only a moved-press fix has a window; a hold or a turn has none.

## What it cannot measure

- The retry time is always 0.0 s (1.1 s once, on `zip` beginner): the course restarts her in the same frame, so the
  wait to the next attempt here is the course's, not a player's (no death animation, no menu, no reading time).
- The success test for a ledge-less fall (`chain_jump`, and a gap with no floor within 24 m) is loose: "she was
  somewhere nearer the target than she left it", not "she arrived".
- A failure the cause classifier has no word for, or one outside its facts (a fall for a reason that is not a press,
  a hold or an aim), is counted as not named, and "no single change fixes it" is counted as named.
- Beginner rows are a bot's repeated attempts (362, 377 failures), not a person's: a person adapts, the bot repeats the
  same attempt, so the count of failures is a ceiling and the redo mean is for the early, easy part of a course.
- The `dash_jump` and `structure` beginner runs have one failure each, "ran out of time" at the limit: she never
  failed a section, so the redo is the whole 240 s.
- The window is for one press at a time; a failure needing two changes has none. A window of 3 or 12 frames is at
  60 frames a second; whether that is wide enough for a person is not computed (that takes a person).
- Whether the player understood the account is not measured; only that it names a cause and a fix.
- The handmade tapes are two shifts of the jump (-8 and +20) only; a shift of another button or size is `tell why --shift`.

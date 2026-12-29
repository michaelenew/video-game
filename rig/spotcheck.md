# The spot check: do three fresh readers say the same right thing?

The owner (2026-12-28): "Multiple agents should generally say a right thing ... every so often multiple
agents get the same thing and we expect correct outcomes each time. ... where there is a split in
interpretation ... there would be more than 1 right answer. We need to be intentional about those moments."

One narration goes to three fresh cheap readers with one prompt. The prompt is the narration and a short list
of questions. The right answers are read from the simulation while the run is replayed (`narrate::Facts`),
never from the narration's words, so a narration that says the wrong thing fails. The program cannot call a
model, so it prepares and scores; the readers run through the Agent tool.

## Run it

1. Prepare: `./scripts/cargo.sh run --release -p tell -- spotcheck prepare champion 2 --out target/spot/c2`
   (or `--tape FILE`; the usual narration flags apply). It writes `narration.txt`, `prompt.txt`,
   `questions.json`.
2. Start three Agent calls, each `subagent_type` `prose-reader` (or, where it is not visible, general-purpose with `model: haiku`), and give each **only the
   contents of `prompt.txt`** as its prompt: nothing else, no repository path, no hint. They must be fresh
   (three separate calls, not a resumed one), and need no tools. Save each reply as `a.txt`, `b.txt`, `c.txt`.
3. Score: `./scripts/cargo.sh run -p tell -- spotcheck score target/spot/c2 a.txt b.txt c.txt`
   (`--min-agreement 0.8 --min-correct 0.8` exits 1 below those fractions).

The score prints, per question, the three answers, whether they agree and whether they are right; then
agreement N of M, correct N of M exact questions, the split questions apart, and the tokens the narration and
prompt cost (characters over four). Add what the Agent tool reports for each reader.

## THE ONE MEASUREMENT

For a fresh session that can see the `prose-reader` agent (`.claude/agents/prose-reader.md`: haiku, one harmless tool (`ToolSearch`; the system refuses an agent with none),
no CLAUDE.md; agent definitions are read at session start, so an older session cannot). Two courses, one prompt,
three readers.

0. Once, to check the reader really has no tools: one Agent call, `subagent_type` `prose-reader`, prompt "List
   every tool you can call, by name, or say none." In the measured run its only callable tool was the hand-back (it did not list `ToolSearch` at all): it must name nothing that reads files or runs commands. Throw
   the reply away; if it names a tool, stop and fix the agent file before measuring.
1. `./scripts/cargo.sh run --release -p tell -- spotcheck prepare-pair champion:2 reaver:1 --out target/spot/pair`
   (each course is `class:n` or a course slug). It prints the prompt's size in tokens.
2. Three Agent calls, separate and fresh, each `subagent_type` `prose-reader`, **prompt = the contents of
   `target/spot/pair/prompt.txt` and nothing else**. Save the replies as `target/spot/pair/a.txt`, `b.txt`,
   `c.txt`. Note the usage the Agent tool reports for each call.
3. `./scripts/cargo.sh run -p tell -- spotcheck score target/spot/pair a.txt b.txt c.txt`
   (the files are read as given: pass `target/spot/pair/a.txt` etc.).

The prompt numbers each account's lines `1| ...`; questions are `A1..` (account A) and `B1..` (account B). Each
split question is marked `[judgement]` and the reader adds a line `cites: <line numbers>` naming the lines that
decided its answer; exact questions have none.

**Report**: per course, agreement and correctness (the score prints `course A:` and `course B:`, then the
totals); for each split question the lines each reader cited and whether they overlap (so which sentences made
one reader say engaging and another lackluster); and the cost. The cost is the Agent tool's reported tokens for
ONE reader call divided by two courses, set beside the 75,000-token figure of a general-purpose reader, and beside
the same reader on ONE course (`prepare champion 2 --out target/spot/c2`, one `prose-reader` call with that
`prompt.txt`) so the saving of the pair is measured, not assumed.

## The questions

`exact` ones have a known answer (a name in its spellings, a count, a number within a tolerance), read from the
simulation and not from the words. **The default text tells only what was unusual about a beat** (2026-12-28, the
owner: the rig reads "very mechanical"; the bands are in `crates/tell/src/bands.rs`), so each question is asked of
what the default text says, as follows.

| Question | Lives on | Known answer |
| --- | --- | --- |
| Which move or effect broke target N | the head of the blow's line (`with the X`) and, for a break from outside, `broke by the X` | the move out at the blow, or `narrate::breaker` |
| Did she fall into a pit; when | the line of the fall | `course[seat].falls` |
| How many moves struck nothing; which first | the `struck nothing` lines | the narrator's count of misses |
| Which target, if any, is called a speck or small | a target's `(a speck)` or `(small)` clause (the default tells size only of a target that is one) | `Facts::small`: the first target told so, or `none` |
| **Did anything break that the move did not touch?** Name the target (for example `target 9`), or answer none | the plain sentence of a blow's beat, `Target N broke though the X did not reach it: its volume ended Y m short, ...` (or `In the same frame, target N broke too, though ...`) | `Facts::outside`: **every** target told this way; the question is `exact` and any one of them is right (`accepted` in `questions.json`), `none` when there is none. Many can qualify (champion 2: 5, 9, 8, 10, 7, 11, 6, 12, 13) |
| What the sheet names as quicker in the first slower stretch | the `(sheet: X, ...)` clause, told only where something was quicker | the first stretch the short form told as slower |
| The longest told pause | `They then walked/stood N s` (told only when longer than the course's median pause, or 1 s with fewer than 3) or the folded `the longest N s` | the longest pause the narration tells |

The old question "which target had the fewest pixels" read a pixel count the default no longer tells; it became the
speck-or-small question above. `split` ones are scored for agreement only and say why in `why` (taste: engaging or
lackluster; a pause too long). A fault of a wrong exact answer is the narration's wording or the question's: read the
three answers against `questions.json` `read`, and fix the one that misled.

## What agree and correct mean (2026-12-28)

An exact answer is **correct** when, after case and punctuation are set aside, it contains an accepted answer as
whole words (brackets kept: "The Plunge (via its shadow ring)" names both `plunge` and `shadow ring`), or, for a
number, is within the tolerance. Two exact answers **agree** when they name the same accepted answer; so "the shadow
ring", "The Plunge (via its shadow ring)" and "The shadow ring (the Plunge's shadow ring)" agree and are correct for
`["plunge", "shadow ring"]`, and "walking, 0.3 s, 0.2 s less" is correct and agrees with "walking". An answer that
maps to no accepted answer agrees only if equal after normalising. A split question is scored for agreement only,
and agree there means equal after normalising ("Engaging" and "engaging" agree; "lackluster" differs). The score
prints, per exact question, the accepted answers each reader matched, and the number right per reader. The sheet question asks for
just X: the words after `sheet:` up to the first comma.

## Cost

Each reader started through the Agent tool carries about 75,000 tokens of fixed overhead (measured 2026-12-28),
however short the prompt. Use the cheapest route available to start a reader.

## What it costs, and when to run it (measured 2026-12-28, a fresh session)

One `prose-reader` call: a pair of courses (prompt about 3,500 tokens) cost 10,948, 10,589 and 11,061 tokens
(about 5,450 a course); a single course cost 7,269. So three readers on two courses is about 33,000 tokens, against
about 450,000 with general agents. Pair result: agreement 17 of 17, correct 14 of 14 for every reader. Most of the
7,000 to 11,000 a call is fixed overhead.

**The rule: a spot check is run every so often (after a change to the narrator's wording or questions, and before the
owner is asked to rate a stretch), never on every commit.** Replies come back as hand-back messages and are
saved to `a.txt`, `b.txt` and `c.txt` by hand.

Open question for the prose pass: all three readers said "engaging" on both courses this time (the hammer course
split two to one in an earlier run). Both accounts end with a clear run length and a count of blows, which may push
every reader one way. Check whether the closing lines steer the judgement, and put the judgement question to a
deliberately poor run (the beginner's) to see that readers can say "lackluster".

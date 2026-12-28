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
2. Start three Agent calls, each `subagent_type` general-purpose with `model: haiku`, and give each **only the
   contents of `prompt.txt`** as its prompt: nothing else, no repository path, no hint. They must be fresh
   (three separate calls, not a resumed one), and need no tools. Save each reply as `a.txt`, `b.txt`, `c.txt`.
3. Score: `./scripts/cargo.sh run -p tell -- spotcheck score target/spot/c2 a.txt b.txt c.txt`
   (`--min-agreement 0.8 --min-correct 0.8` exits 1 below those fractions).

The score prints, per question, the three answers, whether they agree and whether they are right; then
agreement N of M, correct N of M exact questions, the split questions apart, and the tokens the narration and
prompt cost (characters over four). Add what the Agent tool reports for each reader.

## The questions

`exact` ones have a known answer (a name in its spellings, a count, a number within a tolerance):
what broke a target; whether she fell into a pit; how many moves struck nothing, and which first; which target
was fewest pixels when announced next; what the sheet names as quicker in the first slower stretch; the longest
told pause. `split` ones are scored for agreement only and say why in `why` (taste: engaging or lackluster; a
pause too long). A fault of a wrong exact answer is the narration's wording or the question's: read the three
answers against `questions.json` `read`, and fix the one that misled.

## What agree and correct mean (2026-12-28)

An exact answer is **correct** when, after case and punctuation are set aside, it contains an accepted answer as
whole words (brackets kept: "The Plunge (via its shadow ring)" names both `plunge` and `shadow ring`), or, for a
number, is within the tolerance. Two exact answers **agree** when they name the same accepted answer; so "the shadow
ring", "The Plunge (via its shadow ring)" and "The shadow ring (the Plunge's shadow ring)" agree and are correct for
`["plunge", "shadow ring"]`, and "walking, 0.3 s, 0.2 s less" is correct and agrees with "walking". An answer that
maps to no accepted answer agrees only if equal after normalising. A split question is scored for agreement only,
and agree there means equal after normalising ("Engaging" and "engaging" agree; "lackluster" differs). The score
prints, per exact question, the accepted answers each reader matched, and the number right per reader. Q6 asks for
just X: the words after `sheet:` up to the first comma.

## Cost

Each reader started through the Agent tool carries about 75,000 tokens of fixed overhead (measured 2026-12-28),
however short the prompt. Use the cheapest route available to start a reader.

# The reader: a cheap model that judges a narration against a stated feel

The narrator (`crates/tell`, `cargo run --release -p tell -- course champion 1`) turns a recorded
run into a short scene with the measured cause inside each sentence. The reader is given **only two
texts**: the feel that was meant, and that scene. It has no tools and has not seen the game, so it
can only say where the numbers differ from the words. Plan: `docs/design/exploration/0047_the_game_told_in_prose.md`.

## How to run it

1. Write the intent in about 150 words, in plain words, as the owner would say it (a file, `intent.txt`).
2. Narrate: `./scripts/cargo.sh run --release -p tell -- course champion 1 > narration.txt`
   (or `-- run some.replay`). `--detail` for every blow; `--no-screen` and the others to leave a reader out.
3. Print the prompt: `./scripts/cargo.sh run -p tell -- reader-prompt intent.txt narration.txt`
   (add `--profile heavy` for the feel words, below).
4. Start an Agent with `model: haiku` and no tools, and give it **only the printed prompt**: nothing from
   the repository, no other message. Its answer has two parts, A (where the narration differs from the
   intent, under five lines) and B (engaging or lackluster, and at which beat it goes slack).
5. The worker who built the thing corrects and reruns narrator and reader, for a fixed number of rounds,
   without the owner. A reader only judges what the narration measures: a feel with no measure in the
   scene is for the owner or a blind tester.

## The template

This is the text `tell reader-prompt` prints (the program's own copy is `tell::reader::TEMPLATE`; a test
holds this file to it). `{intent}` and `{narration}` are replaced; `{checklist}` is empty, or the
feel-word section below.

```text
You are the reader of a game scene. You have not seen the game, and you have no tools. You have only two texts: INTENT, the feel the designer meant, and NARRATION, a scene written by a program from a recorded play, with every claim measured. Judge only from those two texts. Do not guess at anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: another reader given the same texts must be able to give the same answer. Where the narration itself says that a split in reading is intended, there is more than one right answer on purpose: say that the narration intends the split, and name the readings.

Answer in exactly two parts.

PART A. In under five lines, say where the narration differs from the intended feel. Quote the measured thing that differs (a distance, a size on the screen, a time) and say what the intent wanted in its place. If it does not differ, say so in one line.

PART B. Is the scene as told engaging or lackluster? Answer with one word, then name the beat where it goes slack, by the time it is told at (for example "at 7.2 s") and in a few words why. If it never goes slack, say so.

{checklist}INTENT
------
{intent}

NARRATION
---------
{narration}
```

## The feel words and the target profile

The vocabulary is `crates/tell/data/feel.txt`: the four target profiles (heavy and committed; fluid and
responsive; kind controls in a demanding world; exact controls), each with what it promises and what counts as a
fault inside it, and every feel word with its measurable cause, split words kept split (fair against
punishing; boring because mastered against boring because opaque). It also names the **measures** the owner
asked to attach in addition to the words (seconds lost per failure, frame-perfect tricks, tedious sections, and
a few more): fair, punishing and demanding are axes, roughly, so a number goes beside the words. **The tool
only names them; none is computed yet, and the reader never works one out.** **It is a hypothesis, to be
corrected against the owner's own ratings**; edit one entry at a time. It was revised from the primary pages
(section A of the research page, 2026-12-28): a figure the page could not read is removed or said to be a
hypothesis, and only a figure it read is given as one. Name the profile the intent is aiming at:

    tell reader-prompt intent.txt narration.txt --profile heavy        # heavy, fluid, kind or exact

The prompt then puts that profile first under "FEEL WORDS", with each word read under it, because a word like
"heavy" is praise in one profile and a fault in another. `--checklist FILE` still adds the owner's own list.

## Precision: one right answer, said plainly

The owner's first want of the rig is precision (2026-12-28): several readers given the same texts should say the
same right thing, and a spot check (another worker's) will give the same stretch to several. So every prompt tells
the reader that where a question has one right answer it says it plainly in the fixed format, and where the
narration itself says a split in reading is intended, there is more than one right answer on purpose and the
reader names the readings. The narrator does not yet mark an intended split; until it does a split is always a
finding.

## Ranking two narrations, never scoring one

`tell reader-prompt --compare a.txt b.txt [--kind moment|course|fight|attack|body|between] [--profile name]` prints a
prompt that gives the reader two narrations of the same kind and the section D checklist for that kind
(`crates/tell/data/checklists.txt`, numbered, floor lines marked; the sixth kind, `between`, is the moments between
actions: how long the player can stand still, the rhythm between demands, whether every reachable place pays). It asks, for each line and each narration,
yes / partly / no / the narration does not say, then which narration is ahead on which lines and the two or
three lines that separate them most. **There is no total and no score**: the published evidence supports
comparing, not an absolute verdict on enjoyment. It also asks, as Part B asks, whether each scene as told is
engaging or lackluster and at which beat it goes slack. `--compare a.txt --intent intent.txt` judges one
narration against the intent instead. The two templates, as the program prints them (`tell::reader::COMPARE_TEMPLATE`
and `COMPARE_INTENT_TEMPLATE`; a test holds this page to them):

```text
You are the reader of two narrations of the same kind of game scene. You have not seen the game, and you have no tools. Each narration was written by a program from a recorded play, with every claim measured. Judge only from the texts below. Do not guess at anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: another reader given the same texts must be able to give the same answer. Where the narration itself says that a split in reading is intended, there is more than one right answer on purpose: say that the narration intends the split, and name the readings.

The narrations are of one kind: {kind}. The target feel is given first, because several lines reverse between profiles. Judge both narrations under that feel.

{profile}For EACH line of the checklist, answer for narration A and for narration B with exactly one of: yes, partly, no, the narration does not say. Quote the measured thing that decides it. A line marked [FLOOR] holds under every profile: a narration that fails one ranks below one that passes it, whatever else is true. "The narration does not say" is a finding about the narration tool, not a no: report those lines together, separately.

Then answer, in this order:
1. Which narration is ahead on which lines (by number). Do not add up a total. Do not give a score.
2. The two or three lines that separate them most, with the quoted figures.
3. Is each scene as told engaging or lackluster? One word each, then the beat where it goes slack, by the time it is told at (for example "at 7.2 s"), and in a few words why. If it never goes slack, say so.

CHECKLIST ({kind})
------------------
{checklist}
NARRATION A
-----------
{a}

NARRATION B
-----------
{b}
```

```text
You are the reader of a game scene. You have not seen the game, and you have no tools. You have the INTENT, the feel the designer meant, and one narration of kind {kind}, written by a program from a recorded play, with every claim measured. Judge only from those texts. Do not guess at anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: another reader given the same texts must be able to give the same answer. Where the narration itself says that a split in reading is intended, there is more than one right answer on purpose: say that the narration intends the split, and name the readings.

The target feel is given first, because several lines reverse between profiles.

{profile}For EACH line of the checklist, answer for the narration with exactly one of: yes, partly, no, the narration does not say. Quote the measured thing that decides it, and say whether the INTENT asks for that answer. A line marked [FLOOR] holds under every profile. "The narration does not say" is a finding about the narration tool, not a no: report those lines together, separately.

Then answer, in this order:
1. Which lines the narration meets the INTENT on, and which it does not (by number). Do not add up a total. Do not give a score.
2. The two or three lines where it differs from the INTENT most, with the quoted figures.
3. Is the scene as told engaging or lackluster? One word, then the beat where it goes slack, by the time it is told at (for example "at 7.2 s"), and in a few words why. If it never goes slack, say so.

INTENT
------
{intent}

CHECKLIST ({kind})
------------------
{checklist}
NARRATION
---------
{a}
```

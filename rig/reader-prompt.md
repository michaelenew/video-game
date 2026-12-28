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
   (add `--checklist FILE` once the feel-word list below exists).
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

## The checklist of feel words (not written yet)

A list of feel words, each with the measurable cause that makes it true (for example "heavy: the impact
freeze in frames, the number's size, the sound's weight"), will arrive later from the rig lead. Paste it
into a file and pass it as `--checklist FILE`; the prompt puts it above the intent under "FEEL WORDS" and
tells the reader to judge the intent's words against the narration's numbers. Until it exists the
prompt has no such section.

# 0047 -- The game told in prose, and a reader that judges it

Status: **a plan, 2026-12-28. Nothing here is built.** It answers the coordinator's ask
(from the owner's words in [intent](../../context/intent.md), "The game told in prose, both ways").

**In short.** Build a **narrator**: a program with no model in it that replays a recorded run and writes what
happened as a short scene, each beat carrying measured things: true distances, where things sit on the screen, time
spent, and what the world did in answer. Build its **sister** for a creature: a body plan read back with
proportions. Then a cheap **reader** (a small model) is given two texts only, the intended feel and the narration,
and says where they differ. Most of the parts exist. What does not exist is the one thing that makes them a
narrator: nothing turns a replay into dated prose. The first slice is about six worker-hours and would have caught the
three faults of today, each from a number the narrator prints and nobody read.

## 1 · What exists (a survey, read from the code today)

| Need | What is there | How close |
| --- | --- | --- |
| A run to read | `sim::replay::Tape` (`to_text`, `from_text`, `play(feed, watch)`): the `watch` closure is handed `(before, inputs, after)` for every frame | The hook a narrator needs. |
| Runs nobody hand-writes | `hunt::course::run(number, skill, limit)` records a tape of a good run; `hunt --bin targets --save DIR` writes them; `sim::search` is a seeded hill-climb over a few numbers and timed inputs; `play/src/path.rs` searches rehearsed landings | Yes: an agent never writes an input script. The search gives a lower bound on time, not the shortest run. |
| A move's frames and volume | `sim::moves::get/table` (startup, active, recovery, reach, radius, hitstop); `state::hitbox(&Player)` is the live capsule | Close; no link to a frame of a run. |
| True distances | `sim::V3`/`Fx` maths; `fightspace::pointed_reach(class)` is a class's yardstick | Small reuse only. |
| Screen placement | `eye::raster::Canvas::project(point) -> (x_px, y_px, depth)`, a world point to pixels with no graphics card; `aim::in_view` says yes or no only; `view::bars`, `view::hits`, `view::hud` hold the screen layout as pure functions | The projection and the layouts exist; the step that feeds them (the game crate's `Projected`) lives only in `crates/game`. |
| A live text view | `play/src/observe.rs`: bodies, bearings, distances, what is in view, and `detect(before, cues)` events (hit, windup, kill) | **About half a narrator**: wording, events, distances. It speaks only as a tester spends time, and lacks damage numbers, screen fractions, pixel sizes, overlaps, and any reading of a pause. |
| What the world did | No event log: only snapshots. `sound::cue::cues(before, after)` and `view::hits::Hits::frame` and `observe::detect` each diff a tick. Impact freeze is `Move::hitstop`. Damage numbers are made in `view::hits`, not in the simulation. | A narrator diffs each tick, as those three do. |
| A body | `breed::build::proportions(&Genome)` (torso, neck, tail, limbs, head size), `body(g)` (boxes), `breedcheck describe` | Head height, shoulder height and neck angle are not named fields; they come from the boxes. |

## 2 · The design

One new crate, **`tell`** (depends on `sim`, `view`, `eye`, `sound`; nothing depends on it), so the engine files do
not change and the narrator is the one place that turns a run into words. It has four readers of a frame pair and
one writer:

- **Space** (`--space`): from her to the target; how far a blow's volume ended from the thing it struck (the capsule's
  nearest approach to the target's middle); height of the target against the fighter.
- **Screen** (`--screen`): each thing that matters, projected with the camera the player has: where it sits as
  fractions of the width and height, how many pixels across it is, whether it is off screen, and what overlaps what
  (the hit number, the hint bar, the fighter's own body).
- **Time** (`--time`): frames idle, a move running, a pause before a press, and "two moves where one covers it",
  checked against the class's own frame table.
- **World** (`--world`): the freeze on a hit, the number that rises and from where, the sound cue.

All four are **on by default**; `--no-space` and the others turn one off, and `--px N` sets the size under which
a thing is called a speck (default 12). The writer keeps beats only: a blow, a target coming up next, a pause longer
than 0.4 s, a thing that appears or leaves the screen. Quiet frames are one line, "He then walks 0.7 s with nothing
happening."

Output looks like the coordinator's example, **with the cause beside the claim**: "At 2.4 s he taps the hammer; the
head ends 0.3 m from the post; the post breaks; a '14' rises 40 px above the post." A line that says "heavy" with no
measure is a fault of the narrator.

**The sister** (`tell --body <genome|kind>`): the plan read back as proportions against a short table of real
archetypes (horse, rhinoceros, wolf, heron, crocodile): head height over shoulder, neck angle off level, limb length
over torso, where the weight sits (the boxes' mass centre), then what the plan says about movement ("a head carried
27 degrees above level on a four-legged charger").

**The reader** is a Haiku, with no tools and nothing but two texts: the owner's paragraph of intended feel and the
narration. It answers in under five lines where they differ. The worker that built the thing corrects and reruns
narrator and reader, up to a round count, without the owner. The owner writes the intent once, and changes it when
the feel changes.

## 3 · The smallest first slice, and the three faults it would have caught

Slice one: `tell` over a tape, with Space and Screen for targets and blows, Time for gaps, the body sister for
head height, and `--reader` as a script that sends the two texts to a Haiku. No new engine code except a
public `Projected` made from `Canvas::project`.

The faults are as the owner and the coordinator described them; **the figures in these lines are made up to show the kind of line, not measured** (the slice must print the real ones).

| Fault of today | The line that would have shown it |
| --- | --- |
| The Champion finisher's spear hits a target that does not look near it | Space: "the spear's volume ends 2.9 m from the target's middle (reach 2.4, radius 0.4)". Screen: "the target is 410 px from the spear's tip". |
| The structure-jump target was a 5 pixel speck, never on screen | Screen, at the beat when it becomes the next target: "the next target is 5 px across, 1 % of the screen, above the top edge". |
| A quarry's head carried too high for its body | Sister: "head 1.9 m over shoulder 1.1 m (ratio 1.7; a horse is 1.3, a heron 2.2); neck 61 degrees above level on a four-legged charger". |

These are what the owner described, and the three are measurements, so the narrator needs no taste to catch them.
**It must be run on the three real cases before it is called done**: the slice is accepted if it prints those lines
on the actual runs and bodies.

## 4 · Cost

- **Worker-hours** (a Sonnet worker, the lead steering): the crate and Space/Time, 2 h; Screen and the
  `Projected` step with tests against `eye`, 2 h; the body sister, 1 h; the reader script and the three real cases,
  1 h. About six. Then each further flag is under an hour.
- **Tokens a use**: the narration is written terse. A 20 s run is about 40 lines (1,500 tokens) to read. The reader
  gets that plus a 150-word intent: about 2,000 tokens in, 150 out. Cents a loop. The narrator itself costs no tokens,
  as it has no model.
- **Machine time**: replaying a tape is the frame cost of the simulation; projecting a few points a frame is far
  under a picture (the testers' picture is the dear thing, and it is not drawn).

## 5 · What it cannot judge

How a motion looks between its measured frames (the curve of an animation, whether a silhouette is beautiful),
colour and light, sound quality, surprise, and whether a thing is fun to repeat. It can say a number floats 40 px over
the post; it cannot say 40 px feels right. The reader is only as good as the owner's paragraph, and it will agree
with a prose that avoids the measured things. So **two checks stay with the owner or a blind tester**: the first
time a new look is shown, and anything the narrator reports as "as intended" that a person then finds wrong, which
becomes a new line the narrator learns to print.

## 6 · Questions for the owner

1. The speck size: is 12 px (about 1.5 % of the screen's height) the line, or smaller?
2. Which sheet of real animals for the sister: the five above, or others?
3. May the first intent paragraphs be the coordinator's, from the owner's words, until the owner rewrites them?

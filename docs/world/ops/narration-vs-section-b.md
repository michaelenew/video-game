# What section B says a narration must state, against what `tell` prints today

Section B of [`docs/design/feel-and-engagement.md`](../../design/feel-and-engagement.md) lists, for a moment, a
stretch, a fight with each attack, and a creature's body, what a narration must state. This page sets every line
beside what `tell` prints now (the default form of `tell course <class> <n>`, `tell run <tape>` and
`tell body <name|seed>`; `--detail` adds figures but not new lines, except where marked). STATE is **printed**,
**partly** (printed with a hole, said in the Note) or **not printed**. Nothing missing is built here; this is the
list of what to build, in the order the lines are in the report. Read at 2026-12-28 from the code, not from a run
of every class.

The three rules first.

| Rule of section B | STATE | Note |
| --- | --- | --- |
| The unit is a verb with its surroundings, never a bare verb | partly | Each beat is one sentence of verbs, picture, world; a verb with no object (a jump with no target) is told as a stretch with its distance and drop, not as a verb on an object. |
| Framing is written down | partly | What is under and around her (floor, ledge, pit, air, wall, roof) and the target's place and size on her screen are printed. Depth of a drop in body lengths and whether the bottom shows are not. |
| What happened is kept apart from the reading of it | partly | The narration states events and measures and attributes no motive to a creature; it does not mark an interpretation as one because it makes none. |
| Says which of three time scales it describes | not printed | Every narration is the scale of one run. |

## One gameplay moment

| Layer | Line | STATE | Note |
| --- | --- | --- | --- |
| Verbs | Which verb, on what object | printed | "struck target 3 with the Thousand Cuts"; a jump is told as a stretch. |
| Verbs | How much of the verb's range the demand used | not printed | The stretch is set beside the verb sheet's quickest, not as a share of the verb's maximum. The sheet has the maxima. |
| Verbs | How long she was committed with no correction possible | partly | A miss prints "held the fighter 0.17 s from the press to the end of its recovery"; a blow prints it only with `--detail`. |
| Verbs | Whether hidden help decided the result | partly | Jump buffer, wall-jump buffer and ledge catches are counted per beat and in the last line. The simulation does not report coyote time or nudges; dash, flurry and zip buffers are not read. |
| Verbs | Whether there was a second option that could have been right | not printed | |
| Picture | What was on screen, and for how long, before she had to act | partly | For the target a blow lands on: "in clear view for 0.87 s before the press". Not for a jump's landing, a gate, or a creature's attack. |
| Picture | What was beneath and around the body | partly | Floor, ledge, pit with kill-plane depth in metres, air with height, nearest wall and its distance, roof or open sky. Not in body lengths; not whether the bottom can be seen. |
| Picture | Whether the consequence of failing was visible beforehand | not printed | |
| Picture | What the cue looked like and whether it has meant the same verb before | not printed | The hint bar's overlap with a target is printed; the cue's look is not. |
| World | What the geometry left possible at that instant | partly | The surroundings clause and the sheet's quickest verb; not a list of what else was possible. |
| World | What the creature was doing | partly | In `course` and `run` creatures are only a body a blow can land on. `tell walk` tells what a creature in view did toward her: came to face her, came on at so many m/s, lifted its head, ran; not what it intends. |
| World | What came back: where the response was drawn | printed | The number's start, rise and place against the target's top, off-screen and overlap flags (`--detail` has the full path). |
| World | Frames after contact, channels, whether they agree in size | partly | The freeze in frames and the sound weight are printed; the number's size is printed; no line says whether they agree with each other. |
| World | How long the evidence stayed readable | not printed | |
| World | On failure: what was lost, and seconds of play to repeat | partly | A failed course run ends with `tell why`'s lines: the course's own `Why` (fell, wrong target, slow), the seconds from the restart to the failure and how much of it was easy ground, and the cause and the one-press fix. Not printed for a fight or a versus run. |

## One stretch of a course

| Layer | Line | STATE | Note |
| --- | --- | --- | --- |
| Verbs | The verbs in order with the object that asked for each, told as a sentence | printed | The story clause at the front of each blow, miss and gate beat. |
| Verbs | Which use was the first, whether later uses differ in kind (the turn), where the last use is | printed | "the first use of the jump", "a use ... unlike the earlier ones", "the closing use" (`--no-development` turns it off). |
| Verbs | Which job the stretch has: introduce, bring back, cement | not printed | |
| Verbs | The other verbs and objects each verb met | not printed | |
| Verbs | A verb introduced and never asked for again, or asked before it was introduced | not printed | The counts exist per verb in the development pass; they are not summed. |
| Verbs | The rhythm of time between demands at running speed | partly | Pauses over 0.4 s are told ("They then walked 0.5 s ... with nothing happening"); the rhythm is not summarised. |
| Picture | Whether the next target or goal was in view, unobstructed, before it was needed | printed | On coming up (its place on the screen, what covers it) and as it comes onto or leaves the screen. |
| Picture | Whether a far landmark shows where the stretch is going | partly | `tell walk` (2026-12-28) prints it for a walk: each beat says which landmarks are on the screen, how far, their height as a share of the screen and in pixels, grown or shrunk since the last beat, and the next landmark the route promises. `course` and `run` still do not. |
| Picture | How framing changes along the stretch | partly | The surroundings clause is told when its kind changes. |
| Picture | Who appears to have put each sign there | not printed | |
| World | How the verb is made necessary (space, clock, reward) | partly | "it asks for the sword" for a target; not whether the course needs the verb. |
| World | Whether the first instance of each demand is free to fail | not printed | |
| World | Where progress is saved and how much is repeated after a failure | partly | `tell why` prints the seconds repeated from the checkpoint to the failure; where the checkpoint is is not printed. |
| World | How long the player can stand still at each point | printed | "no limit on standing still" when nothing forces her, a section clock or a probe of the world when something does (`--no-safety`). A falling or collapsing box does not exist in the simulation. |
| World | What a run without the verb achieves | partly | Each stretch is set beside the quickest verb on the sheet and a slower use is named; a run without the verb is not run. |
| World | Whether there is more than one line through | not printed | |
| World | For a timed course, at what point the medal can no longer be reached | partly | With `--detail` the clock and the next medal time are told at each blow; the point of no return is not worked out. |

## One fight, and each attack in it

`tell` narrates a yard course and a recorded run; it does not narrate a creature's fight. Every line here is not
printed unless it says otherwise.

| Layer | Line | STATE | Note |
| --- | --- | --- | --- |
| Verbs | For each attack, what the player had to do (where, with which tool, in how wide a window) | not printed | |
| Verbs | Whether a simulated player with human reaction time could avoid it | not printed | |
| Verbs | Which of the player's habits each attack takes away | not printed | |
| Verbs | Whether the answer was a choice between tools or one required | not printed | |
| Verbs | The player's own commitment when struck | partly | A fighter's own recovery after a move is printed for misses; being struck is not narrated. |
| Picture | The warning pose in plain body terms, and its length in fractions of a second | not printed | |
| Picture | Whether that pose is shared with another attack | not printed | |
| Picture | Whether the motion shows the reach, and the drawn area matches the area that hurts | not printed | The overlay rule (`state::hitbox`) holds this for fighters; no creature line reads it. |
| Picture | In which body part the warning sits and whether it was in the player's view | not printed | |
| Picture | Whether anything attacked from off screen | not printed | |
| World | The creature's opening afterwards and for how long | not printed | |
| World | Which rungs of the ladder of answers were reached | not printed | |
| World | Whether a no-flinch state had its own visible sign | not printed | |
| World | What is different about the creature at the end | not printed | |
| World | Whether the outcome was open and the end visibly approaching | not printed | |
| World | Where the fight sat in a build, peak and rest cycle | not printed | |
| World | The lead-up, and whether its signs changed what the player did | not printed | |
| World | Events nobody scripted from two systems meeting, and whether their cause was on screen | not printed | |

## One creature's body (`tell body`)

| Layer | Line | STATE | Note |
| --- | --- | --- | --- |
| Verbs it promises | What the body is built to do, read from its levers (far over near segments, thickness, elbow lever, shoulder over hip) | printed | The figures are read off the skeleton; the rules that turn them into promises are one marked-approximate constant (`body::BUILD`). The elbow lever is the near over the far segment, because the skeleton has no elbow joint. |
| Verbs it promises | Scale and proportion together | not printed | Size alone pushing the build toward the heavy is not worked out. |
| Verbs it promises | Whether the fight keeps each promise | partly | The genome's move list is checked against each promise by kind of move; the fight itself is not run. |
| Picture | One dominant real animal type, then the departures | printed | "Dominant animal", "Departures", and a finding when three animals are needed. |
| Picture | Head size against the body | partly | Head top over shoulder top in metres and as a ratio; the head box's size is not stated. |
| Picture | Eye size against the head, muzzle length | not printed | |
| Picture | Limb thickness against length | printed | |
| Picture | The dominant angles of the outline, young and gentle against adult and dangerous | partly | The neck angle and the head box's pitch are printed; the outline's other angles and the reading are not. |
| Picture | Head carriage | printed | With a judgement when it is outside the range of the animal its stance names. |
| Picture | First impression on sight | not printed | |
| World | A sentence each for how it stands, walks, turns and gets its mouth to the ground | not printed | |
| World | Whether it could live in its place with no hunter present | not printed | |
| World | Which slot it fills in the fight and in the progression | not printed | |
| World | Which parts are visible places to strike and what is lost when each breaks | not printed | |
| World | Where its warnings can live on a body this size | not printed | |

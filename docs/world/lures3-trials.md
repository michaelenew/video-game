# Round 3 trials: the six new stops, four blind walks

Runner's evidence. Game build: the detached commit `a6d89a9d` (`git rev-parse HEAD` printed `a6d89a9d550ddd0083fa25c059f765851ba9dbb0` before the build; `cargo build --release -p play`, `CARGO_INCREMENTAL=0`). Rig: the current `rig/` files from `origin/claude/world-rig` (fetched whole), slots pinned with `rig/slot-start/N` (slot 1 = `underfall`, slot 2 = `underfall_walk`), lures read from the run log (`--lure-log`, marker `^lure (reached|seen): `). One-line prompts only (`start underfall champion`, `start underfall_walk champion`); the model was set per walk with the Agent tool. Never more than two testers live at once. Everything below is read from the four run logs and the testers' final reports; frames are the game's own `t=` of the reply that carried the line. A hunted start begins at f0, a walk start at f8894 (the testers' first `obs` showed f8950, the frame of their first reply).

Logs: `/tmp/blind-logs/slot1-20261216T100430-run1.log` (Haiku, hunted), `slot2-20261216T100430-run1.log` (Haiku, walk), `slot1-20261216T101030-run2.log` (Sonnet, hunted), `slot2-20261216T101043-run2.log` (Sonnet, walk).

## The runs

**Tester model per transcript** (`walk-report.py --transcript`): the four reports read `haiku`, `haiku`, `sonnet`, `sonnet`, from the models the agents' own transcripts record. **Audits: 4 of 4 passed** (`rig/audit-transcript.py`; warnings only for the harness hand-back; the system prompt is not checkable).

| run | model | start | game time played | commands | resumes | how it ended | deaths |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H-hunt | Haiku | `underfall champion` (slot 1) | 10:07 (36469 f) | 215 | 0 (it played past 10:00 by itself; its first report said ~200 commands) | stopped on its own at (0,298), hp 340/1000, alive | none |
| H-walk | Haiku | `underfall_walk champion` (slot 2) | 10:08 (36492 f) | 219 | 4 (at 7:36, 7:36, 7:42, 9:57; it ended three turns early without a report, once after a few seconds more play) | stopped on its own at (-25,85), hp 520/1000, alive; the last 6600 frames (f38202-44802) were idle watching at (-35,85), a 115 s stall | none |
| S-hunt | Sonnet | `underfall champion` (slot 1) | 10:14 (36845 f) | 94 | 0 | stopped on its own at (245,798), hp 280/1000, alive | none |
| S-walk | Sonnet | `underfall_walk champion` (slot 2) | 10:28 (37682 f) | 64 | 1 (at 9:56) | stopped on its own at (38,1160), hp 490/1000, alive | none |

**No tester died and none was stranded for good.** Stuck wakes (`woke: stuck`, the `goto`/`approach` reflex giving up at a cliff, "no way on", or "no nearer the goal for 25s"): H-hunt 9, H-walk 4, S-hunt 3, S-walk 4. In every case the tester walked another way or turned back. The longest stop was H-walk's idle watching at (-35,85) (f38202-44802), at a wall it called "climb 8m"; it said it chose to watch. Two runs went down into the low water the round 2 hunted champion could not leave, and both came out: H-hunt reached y -22.0 at (2.6,690.7) at f17926 and was at y -3.0 at (2.5,582.3) by f18926 (the way out north, toward the fall's foot); S-hunt reached y -18.9 at (98.4,700.5) at f34745 ("a lower channel") and arrived at (250,800) at f36435, y 2. Lowest y of the other two: H-walk -3.0 (f24115, (81.8,446.4)), S-walk -0.7.

## The six cues

Every run saw all six; only one `reached` line exists in all four logs: **H-hunt reached the hulk's roof at f34010** (the tester was at (-40.5,90.7), y 1.0, 5.3 m from the brackenmaw's pounce windup, hp 340/1000, so it was fighting, not heading for the roof; no report line mentions it). Nobody reached the root gallery, the ring's stone, the drip garden's crown, the plug's ledge or the gouge's floor.

Frame of first `lure seen:`:

| cue | H-hunt | H-walk | S-hunt | S-walk |
| --- | --- | --- | --- | --- |
| the root gallery | seen f660 | seen f9010 | seen f159 | seen f9099 |
| the hulk's roof | seen f660; **reached f34010** | seen f9010 | seen f630 | seen f9523 |
| the ring's stone | seen f2100 | seen f10584 | seen f630 | seen f9523 |
| the drip garden's crown | seen f14866 | seen f23515 | seen f5670 | seen f25433 |
| the plug's ledge | seen f2100 | seen f10584 | seen f630 | seen f9523 |
| the gouge's floor | seen f2100 | seen f10584 | seen f630 | seen f9523 |

The first five cues arrive within the first 2100 frames of play in every run (the moment the tester steps off the start ledge and the first `approach` runs); only the drip garden's crown comes later (f5670-25433, on the long walk out). Nobody chose to go to a stop: all four went for the brackenmaw first, which is in view at 65-90 m.

## Did they go toward the waterfall?

The great fall's foot is at (7,569) in `docs/world/lures.md` (A3 foot). The closest each run got to it, read from the state lines (positions are where each command ended), and how far out each went:

| run | closest to (7,569) | farthest from the start | what its report says of a fall |
| --- | --- | --- | --- |
| H-hunt | **14 m, at f18926, at (2.5,582.3) y -3.0** (farthest z 691 at f17926, where it was at y -22.0 in the low water; it was back at y -3 near the fall's foot 1000 frames later) | 667 m at f17926 | "found a canyon with a tall arch and two water pillars" (f18426-19826); no fall named |
| H-walk | 74 m at f24715 at (46.8,507) (farthest z 706 at f27188) | 709 m at f27188 | "a canyon with a waterfall and a large lake" from the shore (f14267-14537) |
| S-hunt | 146 m at f6677 at (136,501) | 906 m at f10803 | none; "a huge dark shape", "a teal water valley with huge grey cliffs, a red pillar" in the f0 picture |
| S-walk | 238 m at f30833 at (-182,714) | 1332 m at f39106 | none |

H-hunt came nearest, 14 m, at y -3.0, but its report names no fall (it says "a canyon with a tall arch and two water pillars" in the same stretch, f18426-19826). So **no tester set out for the fall by name; one (H-hunt) ended up within 14 m of its foot while following the herd, and none stood in the spray.** H-walk saw "a waterfall" from the water edge at f14267-14537 and later walked as far as (46.8,507) at f24715, never nearer than 74 m.

## What each said it wanted to do next (section 3b, their words)

**Haiku**
- H-hunt: "find the brackenmaw den (it was hiding at the -40 to -50, 80-120 area and I never got close); find out how to eat or interact with corpses (no key found); learn whether hp ever regenerates across a longer time (I saw none over 30000 frames); climb a cliff that is not a ramp."
- H-walk: "find a climb up the cliff at a point other than the one I tried; find the Brackenmaw den and the falls; test the spear repel on a standing lakestilt." (Its first report, at f36330: "find the Underfall waterfall itself and the Brackenmaw den, and see where the lake drains.")

**Sonnet**
- S-hunt: "to find a way up the cliffs, to find out what `e` and `side1` really do, and to see whether the other lakestilt herd (c10-c19) could be fought."
- S-walk: "to find the brackenmaw's den, the places the score screen hints at (\"ON TO\", cairns), and a way over the cliffs."

## What each said about the stops, by name or by description

No report uses any of the six names (root gallery, hulk, ring, drip garden, plug, gouge) or the words "gallery", "roof", "crown" or "ledge" for a stop. The only descriptions that could be a stop, each quoted whole, and none the report ties to a cue:

- H-hunt: "found a canyon with a tall arch and two water pillars. Walked west along it." (f18426-19826); "found a brown ledge and jumped onto it ... landed on stepping stones over water" and "hopped across stepping stones (w+jump). Real stone-to-stone traversal." (f27024-27344); "looked up at a long valley wall and a lone brown-capped stone pillar." (f28083); at the end, "looking up at the arch" (f36469, at (0.2,297.7)).
- H-walk: "a canyon with a waterfall and a large lake" (f14267-14537).
- S-hunt: "a red pillar and tiny herd figures" in its first picture (f0); "arrived at (100,700) at y-18.9, a lower channel" (f34745).
- S-walk: nothing.

So the arch, the pillars, the stepping stones and the brown-capped pillar are what H-hunt put into words (and S-hunt's red pillar); whether any of them is one of the six (the ring's stone, say) is the lead's to say, not the log's: the log gives only a `seen` frame, not the place.

## Also from the logs

- **H-walk's agent ended its turn without a report on its first three resumes** (the log shows it playing 6-60 s each time, then stopping); the fourth resume got it past 10:00, and a last message asked it for the report in the report form.
- **One tester used a path outside its game.** H-hunt's tester sent `save /tmp/claude-0/s/<session>/scratchpad/underfall_tape.txt` at f36439 (log line 2960 of its log): that is this runner's scratchpad directory, which no blind tester was told. The audit passed (it only checks tools, offered tools, attachments and the prompt) and the game wrote a tape, so it is the environment's scratchpad path leaking into a subagent's context, not a file the tester could read. Worth knowing if the blind rig is later relied on to keep the testers uninformed.
- **The testers' own reports agree on the same three things about the valley after the kill:** nothing to do (all four), no heal (all four: hp stays at the post-fight level for 30000 frames), and `goto` giving up at cliffs (all four: 20 stuck wakes in total).
- Frames in the table above are from the logs; positions are where each command ended.

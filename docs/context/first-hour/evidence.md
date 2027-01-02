# First-hour evidence without human testers (started 2027-01-02)

Scope: the route from the wake at the wreck to the first notch, on the line `claude/world-engagement-plan-x5amk6` as of
the evidence branch `claude/first-hour-evidence`. Asked by the owner ([the focused week](../intent/focus-week.md)): is the
first hour challenging, clear and compelling? **None of this establishes enjoyment.** A simulated taste is a probe, never evidence about
people; completion is not enjoyment; prose cannot judge a picture; the testers' picture is `crates/eye`, not the game's renderer.

## What the rig can carry today

- One game, `start underfall novice`, carries a tester the whole way: the wreck and its loot, the climb (`go`, `climb`), the captain at the summit (`take`
  once he is done leaves, still a Recruit), Harrowgate, the west-road hunt, the plate, a camp hunter (`take` is the class and the notch), then the teacher
  (`crates/play/src/lib.rs`, `loot_c.rs`, `observe.rs`). The scripted pilot `tell journey <class>` does the same route in about 20 s
  of compute and matched its replay (frame 20219, 2027-01-02, new order).
- Not carried (no sense to carry it with): pictures as the game draws them, sound, the opening cutscene, human pacing.
- **Trap (2027-01-02):** an empty pinned toolchain in a fresh container; the command that works is in [the build notes](../../world/budgets/build.md).

## Results

- **Baseline walks (done):** [three audited blind walks](evidence-baseline.md).
- **Taste probes (done, prompted, not baseline):** [three tastes](evidence-tastes.md).
- **Repeat baseline (done):** [six-walk spread](evidence-repeat.md).
- **Camp-start fight walks (done, different scenario, labelled):** [three classes](evidence-camp-start.md); nobody lost, so no retry was seen.
- **Rig measures and the text count (done):** [measures](evidence-measures.md); tool `tell screentext`.
- **The one page (done):** [ten worst moments](evidence-worst-ten.md).

- **A fight can be read (done):** `tell exchange <class>` narrates each exchange (warning, move, recovery, outcome); see [measures](evidence-measures.md#a-fight-can-be-narrated-now-tell-exchange).

- **Screen-only walks (done):** [three walks from camp](evidence-screen-walks.md); [the mode](evidence-screen-mode.md) (`play --sight screen`, run with `walks.py ready --screen`), built and independently reviewed; sizing: [evidence-screen-only.md](evidence-screen-only.md). The heavy moves' floor discs and fan are told and drawn since the Fights lead's offer was merged (2027-01-02; built, review owed); the three walks came before it.

- **Wording note:** 'roadside hunter', 'Show the plate' and 'two presses' in these pages are history (step A removed them); each page says so at its top. The `Your hunter` marker and 'Over the rise...' line the testers saw in placed starts were `play`/`tell screentext` text with no game source, now removed.
- **Placed start (built, not yet walked):** `start harrowgate_hunt <class>` stands the fighter 2 m from the roadside hunter, facing the rise (the look too, since a fix on 2027-01-02); the world is otherwise `harrowgate`'s. It skips discovery, so any walk from it is labelled a placed start. Tests in `crates/play/tests/first_hunt_proof.rs`. Still open: the screen-mode fight rule counts practice targets as a fight (refuses `go c1`).

- **Time ledger (done; the ruler for the owner's 45 to 55 minutes):** [where the minutes went](evidence-ledger.md) in all fifteen tester walks and the pilot, via `rig/walk-ledger.py`; `tell journey` prints the same block.

- **The new order (the hunt earns the class; BUILT in the tools, not yet walked blind):** [what each tool assumes, and the Recruit's starts](evidence-order-dependencies.md): `recruit_camp`, `recruit_hunt`, `recruit_hunter <class>`.

- **Placed-hunt walks on the Fights offer, with observed fight rows (done):** [three screen-only walks](evidence-placed-hunt.md): 5 to 6 minutes to find the herd even from the hunter's feet; the fight itself 14 to 28 s.

- **Recruit walks on the join, corrected start (done):** [three screen-only walks](evidence-recruit-hunt.md): the herd found in 10 s; the first advancement seen; the bare-handed hunt 153 s when won, 440 to 490 s and the reset when not.

- **Seven armed Recruit walks read together (done):** [evidence-recruit-hunt.md](evidence-recruit-hunt.md) (last section): 26 % of landed blows inside the animal's recoveries; hits came from tail sweeps and stomps (position), not the charge; nobody died; the half-health start and the stand-up are built and unobserved.
- **The `recruit_camp` walks were blind to the lit way (found 2027-01-02, fixed):** the tester's picture drew no stakes or banner and the start looked the wrong way; both now match the game; the new pair followed it at once (herd in view at 14 s in both; one took the class at 2:13; the other lost the animal to its reset). [evidence-recruit-hunt.md](evidence-recruit-hunt.md) (last section).
- **Everything the game draws at camp is now in the tester's picture, with a tripwire on the game's source (2027-01-02):** [evidence-recruit-hunt.md](evidence-recruit-hunt.md) (last section); `crates/play/tests/camp_marks.rs`. Where each first charge hit landed (N, O) is in the section before it.
- **Four blind walks of today's camp with no lit way (`--way none`, done):** [evidence-no-way.md](evidence-no-way.md): three of four found the hunt unmarked (22 s, 37 s, 2.5 min), one never did; 12 to 43 s in camp; nothing in camp held them; two return legs were led by text the game does not draw (fixed).
- **Four blind walks from the east arrival, no lit way (done):** [evidence-east-arrival.md](evidence-east-arrival.md): 26 to 128 s in camp; two of four found the herd in under six minutes, none said how; the camp held nobody; ring followed once seen.
- **Four blind walks after the captain round (done):** [evidence-captain-round.md](evidence-captain-round.md): 18 to 41 s in camp before the herd; 3 of 4 found the herd in 50 to 70 s by the road `take previous` leaves them on; nobody says the captain pointed; 3 of 4 wanted what a veteran has, and pressed buttons on it; 2 of 4 never reached the high course targets; an unexplained "you died" to look at.
- **Four more armed walks after tail sweep 200 / stomp 220, and how a model tester's reading of a tell differs from a person's (done):** last two sections of [evidence-recruit-hunt.md](evidence-recruit-hunt.md); 93 % of warned moves avoided is a ceiling. A `recruit_hunt_tenth` start (one tenth of the bar) was walked: no hit taken, no death; nine armed walks, none died, and a careful model tester cannot give the stand-up or second try.

Open: a tester who is actually beaten and retries (the sealed protocol cannot force one).

# Context: how work is run and checked

Apply [required sign-off](coordinating.md#required-sign-off) to every offer. Process limits govern concurrent work only. Keep all relevant review responsibilities covered.

There is no CI that tests anything: every check runs on the working machine, through `scripts/`.
Builds are slow on a cold container, so the scripts share compiled libraries and take turns. Work
is run as a fleet of lead sessions on their own branches, merged by one coordinator into one line.
Testers who have never seen the repository play the game through a text interface.

Deeper page: [branches and fleet logs](operations/branches.md). The machinery itself is in [engine](engine.md).

- [Record the eight-seat opening rehearsal](../world/intro/scene/README.md) with `SCENE_TAPE="$PWD/opening.replay" cargo test --release -p sim --test scene -- --nocapture`. The replay checks each frame and can be watched with `--replay opening.replay`.

## Before you push, and before main

1. `./scripts/cargo.sh fmt --all`, then `./scripts/gate.sh` (last line PASS or FAIL). That is format, every test, versus pins, lint, the browser type-check, frame budgets. The workspace has no warnings and the gate fails on one (`CARGO_BUILD_WARNINGS=deny`). The compiler is pinned (`rust-toolchain.toml`, 1.100.1, the version the cloud containers ship), because the gate fails on any warning and a newer stable brings lints an older one does not (2026-12-28: 1.101 saw two that 1.100 passed). To move it: a deliberate commit that changes `channel`, fixes what the new clippy says, and passes the gate; a machine with another version downloads the pinned one once (about 0.7 GB).
2. `gate.sh` leaves out `crates/play`'s tests unless `play`, `eye`, `tend`, `hunt`, `regions` or `sound` changed (`GATE_PLAY=1` forces them). **Whoever merges runs `./scripts/test-all.py -p play`.**
3. It skips test programs that already passed byte for byte; the coordinator's merge gate runs everything (`GATE_ALL=1`), per [build.md](../world/budgets/build.md).

   To rerun named integration tests after a workspace build, use
   `./scripts/test-all.py --workspace --only lip,first_hunt_proof`.
   This avoids unrelated links. The ordinary gate type-checks examples
   in lint. The [full gate](../world/budgets/build.md) also links them.

   The gate forwards the [runner](../../scripts/test-all.py)'s minute
   reports. Check `target/gate-tests.log` before starting a second build.
   If interrupted, rerun with `--changed` to reuse eligible completed
   programs from the last [checkpoint](../world/budgets/build.md#recovering-work-after-an-interruption).
   The runner saves two required programs for
   after the parallel workers finish. `sim budget` includes the per-frame
   limit at crowded homes. `view swarm` includes the all-awake drawing
   limit. Both run one test at a time even under `--changed`. A miss
   still fails the required checks. The three separately reported timing
   tests keep their own pass. At `427433e1b` the crowded-home check cost
   389 µs under load and 225 and 320 µs on two isolated runs. Keep the
   347 µs limit and investigate slow frames even if a repeat passes.

   The [swarm drawing test](../../crates/view/tests/swarm.rs) also uses
   the [frame clock](../../crates/sim/tests/clock/frame_clock.rs). Its
   one-eighth frame limit applies to thread time on Linux and macOS,
   and wall time where thread time is unavailable. Check it again on
   an idle machine when investigating a slow frame.

4. A browser change: `./scripts/web-smoke.sh`, and look at the screenshot. **Before main: `./scripts/web-smoke.sh --full`** (the quick form skips drawing in several steps). `--full` runs on a commit in a worktree of its own, so the line may move meanwhile; quote its `TESTED <hash>` line ([how](code-health.md#running-the-page-test-without-freezing-the-line); where its time goes: [check-times](operations/check-times.md)).
5. Anything new a person will load is also held to level-design, monster-design and [delivery](../design/delivery.md), and the report names the principle IDs.

Run the [roof refusal regression](../../crates/play/tests/rig_faults.rs) with `./scripts/test-all.py -p play --only rig_faults`. Each spot needs one 120-view scan. Fork its last picture before each command so all three attempts start from the same world with the final view remembered.

## Building

- Use `./scripts/cargo.sh` exactly like `cargo`. One build at a time machine-wide; it seeds a worktree's libraries.
- **A new container is cold (20 to 30 minutes).** `./scripts/warm.sh --state`; until `warm`, only `-p sim` is worth building.
- **A build over 10 minutes is a BUILD ALERT**, reported the same turn. `./scripts/cargo.sh --report` gives today's build time.
- Never point `CARGO_TARGET_DIR` at another checkout. No `game` build unless pictures are needed.

## The scripts (`scripts/`)

| Command | What it does |
| --- | --- |
| `./scripts/cargo.sh <cargo args>` / `--report` | Cargo, warm-seeded, timed, one build at a time. |
| `./scripts/gate.sh` | Everything a change passes, once each. |
| `./scripts/test-all.py [-p crate] [--only a,b] [--changed] [--timed]` | Test programs in parallel; prints the ten slowest. |
| `./scripts/versus-check.sh` | Only the tests whose failure means versus behaves differently. |
| `./scripts/warm.sh [--wait|--state]` | Compile the outside libraries once. |
| `./scripts/seed-target.sh [--give|--to D]` | Share compiled libraries between worktrees (cargo.sh calls it). |
| `./scripts/clean-targets.sh [--go]` | List, or delete, build output that can be remade. |
| `./scripts/one-build.sh` | Fail if tests and game ask for different library features (in the gate). |
| `./scripts/setup-tools.sh web|shot|browser|broker|desktop|art|all` | Install optional tools. Start it in the background early. |
| `"$(./scripts/game-bin.sh)" <args>` | The cache key includes both embedded Story tapes, camera tracks and subtitles. GLB models load at runtime (simulation runs at half speed; `GAME_BIN_EXACT=1` to measure). |
| `./scripts/screenshot.sh [out.png] [seconds]` | Headless screenshot (`SHOT_FRAME=N`, `DEBUG_OVERLAY=1`). Use for hand-over pictures. TRAP (2026-12-28): on a container whose processor has `avx512_vnni` but no `avx_vnni` the software graphics driver dies with an illegal instruction and no picture can be taken; `./scripts/setup-tools.sh shot` says so. Mesa has no CPU override and the image's SwiftShader cannot draw to a window; ask for another container. |
| `./scripts/places.sh target/p 'x,z[,y][@yaw,pitch];...' [args]` | Several places from one game start, for looking only. |
| `./scripts/reel.sh <name> <display> <frames> <interval> [VAR=v] -- [args]` | Frames, a GIF and a contact sheet. |
| `cargo test --release -p manual` | Check the reference and browser help against the controls and capture tools. Training uses 8 for the idle dummy. Keep [withheld powers](intent/first-job.md) out of player controls and help, including the browser sandbox. The reference covers SHOT_TRACK, bowl-capture.sh and bowl-resume.py. |
| `python3 scripts/contact-sheet.py <input.gif|video> <out.png> [--frames START:END] [--every N]` | Listed in the manual alongside the film tools. Timestamped chronological frames for visual QA; GIF labels follow encoded delays, video labels use ffprobe presentation timestamps. Frame ranges are zero-based and end-exclusive. |
| `./scripts/profile.sh [log] [seconds] [args]` | Frame cost under a software GPU. |
| `./scripts/web-smoke.sh [--full] [shot.png]` | Build, load and drive the browser page. The replay step waits for the cover-lift signal, then ten animation callbacks (bounded at 120 seconds) before saving; the tape's existing minimum-frame check still decides whether enough game ran. |
| `./scripts/room-desktop.sh` | A desktop build joins a page's room through a local broker. |
| `./scripts/p2p-localhost.sh [--headless]` | Two networked clients on one machine. |
| `./scripts/play.sh` | The text game (see below). |
| `./scripts/dev.sh`, `./scripts/help.sh` | Game with hitboxes and the Oven open; every key, flag and variable. |
| `scripts/play-windows.cmd`, `scripts/play-macos.command` | Double-click launchers for players. |
| `./scripts/bake-bred.sh [kinds|all]` | Bake the grown skins of the bred creatures. |
| `scripts/{bred,breed,ecology,magic}*.py` | Draw contact sheets of creatures, their motion and ecology. |
| `scripts/sleeper/*.py` | Build the giant sleeping lizard's model and terrain (`valley/sleeper.bin`). |
| `art/blender.sh`, `art/<class>/build.py` | Character models are built, never edited ([art/README.md](../../art/README.md)). |

Also `python3 rig/ops/times.py [day]` (where build and check time went) and `./rig/ops/behind.sh` (which lead branches are behind the line).

### Contact sheet for an existing recording

Use this when comparing a captured GIF or video with playtest or replay observations:

```sh
python3 scripts/contact-sheet.py docs/world/hits/champion_beat.gif /tmp/champion.png
python3 scripts/contact-sheet.py capture.mp4 /tmp/frames.png --frames 120:240 --every 3 --columns 5
```

The sheet labels each source frame with its zero-based frame number and presentation time in seconds. `--frames A:B` selects `[A, B)` exactly; omit either endpoint for the beginning or end. `--every N` samples within that selected range before retaining image data; video frames are selected and resized during ffmpeg decode. GIF frame times come from cumulative encoded delays, so variable-delay GIFs are not assigned a guessed frame rate. Other inputs require `ffmpeg` and `ffprobe`; GIFs require Pillow.

## Player perspectives

[Rotate player affinities](operations/affinities.md) across studies. Preserve unbriefed baselines, distinguish prompted evidence and consider broader coverage at major decisions.

## Blind playtests (BUILT)

- **What:** an agent whose only tool is one line in to the `play` game, with no repository access. Full rules: [rig/README.md](../../rig/README.md). Recipe for `play`: [play.md](../world/playbook/tools/play.md).
- **Testers start only this way:** `python3 rig/walks.py ready <scenario> [class...]`, then send the printed calls; then `walks.py status` and `walks.py collect <dir>`. No hints in the prompt.
- Three slots, one tester each. Add `--hands` when judging jumps. A walk under 10 minutes of game time is resumed with the exact message printed.
- Each walk is audited (`rig/audit-transcript.py`); exit 1 voids the testimony. Judge what the tester did in the log beside what it wrote.
- Generated tester files: edit `rig/blind-playtester.body.md`, run `python3 rig/make-testers.py`. Servers are in `.mcp.json`.
- Results live in `docs/world/playtests/`. The testers' picture is `crates/eye`, not the game's renderer; the README lists what it does not show.
- [Observed walks](operations/observed.md) capture gameplay and reports when tool isolation is unavailable. They cannot satisfy the blind audit.

## The fleet

- **Plan:** [world-engagement.md](../design/plans/world-engagement.md) §7. **Every lead reads [lead-brief.md](../world/lead-brief.md)**, whose later dated sections override earlier ones on pace.
- **Leads only steer; workers on cheaper models do the work.** How many run at once has changed often; take the coordinator's latest order, not the brief's.
- Confirm the current integration branch for each assignment. Reconcile changes before review. The coordinator owns promotion.
- An offer to the coordinator: commit, what it is, what was checked, what was not, measured cost, build time. Nothing is complete until it is performant.
- Shared ground (`World`, `aim.rs`, `arena::Terrain`, the Oven) belongs to the engine seat.
- The owner asked (2026-12-26) for the smallest focused change that fully meets the quality bar, pictures before full checks, and each offer listing its files and why ([coordinator log](../world/status/coordinator.md)).
- Seat logs and what each branch holds: [operations/branches.md](operations/branches.md).

## Publishing and session start

- `.github/workflows/pages.yml`: push to `main` publishes the browser build to GitHub Pages. `launcher.yml`: publishes the two launchers to a release. **Neither tests anything.**
- `.claude/hooks/session-start.sh` (cloud sessions only) installs ALSA headers and starts `warm.sh` in the background. If it is doing nothing useful, tell the owner (CLAUDE.md).

## The coordinator's own practice (written 2026-12-27; not documented elsewhere)

- **Merging:** take whole commits by exact hash. A lead's gate stands only if its head holds the line unmoved
  (documents and scripts apart); otherwise gate the join yourself in a scratch clone with `GATE_ALL=1 ./scripts/gate.sh`.
  Read the result before merging. Run `./scripts/test-all.py -p play` when taking an offer on a lead's gate. One gate
  at a time on a machine.
- **Looking before merging.** Inspect the evidence, request revisions and record the decision.
  Deliver polished results and requested previews. Keep routine critique within the team.
- **Briefing a new assignment:** read the end of its log in `docs/world/status/`, then brief it with the owner's words first
  and a pointer to the index page for its subject.
- **This index:** check that each offer touched `docs/context/` where it should have; edit
  [streams.md](streams.md) in the merge.

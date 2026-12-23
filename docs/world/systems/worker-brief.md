# What every Systems worker does (2026-12-22)

Read this, then `CLAUDE.md` (its rules are hard), then your job.

- **Branch**: `git fetch origin claude/world-systems && git checkout -b <yours> origin/claude/world-systems`.
  Push to your own branch only. No pull request. Commit trailer: the lead's, given in your job.
- **Build**: only through `./scripts/cargo.sh`, never with `CARGO_TARGET_DIR` set. Four workers share
  four cores, so **every** build or test command takes the one lock:
  `flock /home/user/video-game/target/one-cargo.lock ./scripts/cargo.sh ...` (the same in front of
  `./scripts/test-all.py` and `./scripts/game-bin.sh`). Waiting on it is normal: run it in the
  background and read code meanwhile. Never hold the lock for anything that is not a build or a test.
- **`-p` the crate you touched**; no `game` build unless a picture is needed.
- A line starting `BUILD ALERT` goes into your report word for word.
- **While working** run the tests of what you touched (`./scripts/test-all.py -p sim --only <names>`).
  Before reporting: `fmt --all`, clippy on the crates you touched, every test of those crates, and
  `./scripts/versus-check.sh` if you touched `crates/sim`. Not `gate.sh`: the lead runs that once.
- **No new `World` bytes** without asking first: stop and report the bytes and why.
- **The simulation decides, the picture tells.** Nothing outside `advance` may change an outcome.
- **Never build** healing for other classes, or the morph fighting beside the player: the owner's calls.
- Leave no scratch files in the repository. Never touch the main checkout's `target/release/play`.
- **Report**: short and plain. What you found, what you changed (commit), tests by name, checks with
  exit codes, pictures' paths, what does not work or was not run, minutes spent building.

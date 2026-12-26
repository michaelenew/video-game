# Look workers' common brief, 2026-12-22

Read first: CLAUDE.md, docs/design/delivery.md, docs/world/lead-brief.md. This is Look work: how things are DRAWN.
- Change nothing in crates/sim, play, net, versus, or tuned.rs. Report what belongs there instead.
- Colours and their constants live in crates/look, judged lit, every channel <= 1.0. No per-frame allocation. A new material or mesh layout goes on game::warm. std::env/fs/net/process/thread only in platform.rs. Animation on the sim frame.
- Guard changes so other arenas stay pixel-identical (ArenaId::UNDERFALL where it applies). Drawn things must agree with what is solid.
- Natural terrain has a natural shape. Judge as a player would, from the fighter's camera.

Building (four workers share four cores):
- Work only in your own worktree and on its branch. Never set CARGO_TARGET_DIR.
- Every cargo or game-bin call goes through the queue, from your worktree's root:
  `/home/user/video-game/target/look-queue.sh ./scripts/cargo.sh ...` and `BIN=$(/home/user/video-game/target/look-queue.sh ./scripts/game-bin.sh)`.
  It waits its turn. Run it in the background with a log and do other reading meanwhile. Group your edits: each build costs everyone.
- The "before" binaries: /home/user/video-game/target/look15-head-bin.txt (HEAD) and look15-underfall-bin.txt (HEAD + Underfall's round 14) hold a wrapper path once built; the warm-up build is first in the queue. Copy the real binary the wrapper execs to `target/before_game` in your worktree, because the pool keeps only four. Keep at most two game binaries.
- Pictures: Xvfb on your own display number (beam :41, stones :42, summit :43, bodies :44), 1280x760x24, WGPU_BACKEND=vulkan DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg SHOT_YAW=radians SHOT_PITCH=p game --underfall --novice. SHOT_YAW is the camera. SHOT_AT order is x,z,y in map metres. Same command before and after. LOOK at every picture with Read.
- A shader or mesh can fail silently: check by picture.
- Delete only files you made yourself in this job. If anything is refused, stop and report; do not work around it.

Done means: the change; a test for any rule you add; fmt, clippy -p of touched crates, their tests (release); before/after pictures (JPEG quality 88 or PNG under 1.2 MB) in docs/world/look18/<job>/ with a README that says for EVERY picture what is still wrong in it; frame cost before/after (scripts/profile.sh, or same-spot frame times; say how noisy); waterfall and pinewood pictures compared before/after against the noise of two before-runs. Commit in small steps on your branch with the trailer below. Do NOT push, do not open a PR, do not run gate.sh (the lead does).

Trailer:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh

Report in under 500 words, plainly: what changed and why, commits, pictures and what is still wrong, cost, tests run with results, anything not done or not verified, any BUILD ALERT line verbatim, and `./scripts/cargo.sh --report` first line. No model names in commits or code.

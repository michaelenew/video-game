# The targets of the challenge courses

**The owner** (docs/world/first-hour/direction.md): timed courses like the target break in Smash, many a
class; some targets break only to one attack, some take several hits. "I'd prefer we spend time on the
challenge courses for now." This is the next thing they will play.

Read `crates/sim/src/targets.rs` and `targetcourses.rs` (Systems' rules; not ours to change), then how a small body
is drawn (`crates/game/src/critters.rs`), the HUD's mouse glyphs, `crates/look` for colours, `docs/world/hits/README.md`.
Write `crates/game/src/targets.rs`: it draws what the table and the critter say and decides nothing.

## The one rule
**A target wears its marks as a stack of round faces, one for each blow left, the next one on top.** A player at a run
must know from 15 m, in a third of a second, which button; and whether one blow or several.

| | |
| --- | --- |
| Face | a round painted board, tilted to the runner's side; on it the mouse with the asked button lit (left, middle, right), as large as fits. One colour a button, told apart in the dark and by a colour-blind eye: the side of the mouse that is lit, and the shape of the board's edge, say it too |
| Held | a heavy raised ring all round the face |
| In the air | the target hangs from a float: a paper balloon or a kite with a tail, inside or just above its box |
| Take-off | a broad arrow up on the face |
| Straw | a straw figure, no face: anything breaks it |
| Heavy | squat, iron-bound timber; its stack all of one button; a band bursts at each blow |
| In order | the stack in different buttons |
| Mending | the stack on a green coil; after a blow the coil closes as `timer` runs down, so the time left is seen; then the faces spring back |
| A wrong blow | it shakes (`shaking`), and its top face swells once: "this one" |
| A blow that counts | the top face breaks off in two large halves; the next is there at once |
| Broken | the whole comes apart in two or three LARGE pieces that tumble and are gone within half a second |
| Standing up | a new wave springs up out of the ground in a quarter of a second, and is seen doing it |

The owner's standing rules: nothing thrown in little blocks; hits stay simple; no full-screen flash; no parallelogram slashes.
Animation runs off the snapshot's own frames (`clock`, `slot`, `timer`, `perch`), never the renderer's clock: a rollback must not pop.

## Rules
- Inside the target's box (`targets::body`): what is seen is what is struck. The float may stand above it.
- Meshes made while loading and kept; no mesh, material or allocation a frame; new material kinds in `game::warm`.
- Colours in `crates/look` with a sheet of all kinds (an example that draws them, as `skies` does). Nothing in crates/sim, play or net.
- No empty meshes. No new uniform buffers on Paint. Never raise a test's limit. A new flag or SHOT_ goes in the manual.
- First step: all kinds in one row, seen from the fighter's camera at 5, 15 and 30 m, in the yard. Commit, picture. Then the motion, filmed
  with the scripted runner on the Champion's four courses. Then the page (`--one-light --no-still` for its light).
- Measure a frame in the yard before and after.
- Builds one at a time through /home/user/video-game/target/look-queue.sh and ./scripts/cargo.sh; one game at a time. Commit at
  every step; do NOT push. Delete only what you made; stop only what you started, by id. If a permission is denied, stop and say so.
- Commits end with
  Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh

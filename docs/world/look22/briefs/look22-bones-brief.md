# The great bones, and four faults in the valley (worktree summit, branch look22/bones)

Read CLAUDE.md, then `crates/sim/src/shelf/open/{bones,hole,marks}.rs` (which box is what) and
`crates/game/src/forms.rs`, `forms/summit.rs`, `bowl_holes.rs`, `cave.rs`, `storey.rs`.
Before pictures: `docs/world/look22/joined/final_*.jpg`; how they were taken is in the manual's `SHOT_` entries.

1. **The great bones** (-204, 556; seen in final_03 as pale stacked blocks). The ribs, spine, skull and jaw
   of an animal far bigger than any seen. Draw each rib as ONE tall tapering curve through its six boxes,
   leaning in; the spine as knuckled vertebrae; a skull with sockets and a jaw. Weathered bone, not white:
   grey-tan, darker and mossy at the foot, sunk in the grass; one rib snapped, with a ragged end.
   The flat chips round it are bone splinters and broken rock. The drawing must sit on the boxes: a player
   walks between the ribs and must not meet or lose a solid the eye cannot see.
   The two small ones (-110, 18) and (-114, 22) (`marks::skeleton`) are picked skeletons of the same bone.
2. **The shadow at (-150, 560)**: find what casts it. If the thing is real (a tower), leave it cast but
   say so; if the shade is just far heavier than elsewhere in the bowl, bring it to the bowl's own shade.
3. **The dark slab on the saddle's right slope** (final_06, from (-230,-60)): find what it is; make it rock.
4. **Down the new hole** (final_09): the lower walls go nearly black. They should darken with depth but keep
   their beds readable, and the lake should show a pool of daylight under the hole. No new lights:
   colour by depth, and the one place the storey's light is mixed.

Rules: nothing in crates/sim, play or net. Colours only in crates/look. No empty meshes, no new uniform
buffers on Paint, a new material kind goes in game::warm. Never raise a test's limit. Say how many triangles you add.
Builds one at a time through /home/user/video-game/target/look-queue.sh and ./scripts/cargo.sh; at most
one game running; long things in the background. Commit at every step on look22/bones; do NOT push.
Pictures from the player's own camera into docs/world/look22/bones/, before and after, near and far
(bones from 6 m, 20 m and 60 m). Look at every picture yourself and say what is still wrong.
At the end: game, look and view release tests, `cargo check -p game --target wasm32-unknown-unknown`,
format, clippy on game and look. Delete only what you made. Stop programs only by the id you started.
If a permission is denied, stop and say so.
Commits end with:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh

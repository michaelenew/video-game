# Brief: the seed pods, drawn so a new player jumps into one

Worker: Sonnet. Worktree `/home/user/video-game/.claude/worktrees/summit`, branch `look22/pods`
(main a98af26c plus Underfall's low pod, 5616e38c). Work only there; leave every other worktree alone.

## The ask (the owner, from play)
"The seed pods are also a little hard to figure out; I ended up jumping into one (over the edge, to my
nervousness) only because I knew what it was and what it was supposed to do, but a more obvious way to
utilize them for someone just touching the game would be ideal."

Wanted: every seed pod drawn so a new player SEES it and reads "jump into me". No text, no prompt.
RIGHT: in a picture from the fighter's own camera at 15 m, a stranger points at the pod first.
WRONG: a recolour that still sits inside the trunk's range of tans.

## Today
`crates/game/src/pod_stopgap.rs` (the stopgap, "to be thrown away whole"): a tan pear (emissive a little)
on a 70 m two-piece rod to the tip of a limb. In `docs/world/trunks23/pod-low.png` (also on
claude/world-underfall) it is about 40 px across on a tan trunk and reads as bark; the rod reads as a stray rope.
The three pods are at map metres (x, height, z): A (-118.1, 66.2, 598.5), B (-126.4, 45.9, 549.0),
C (-104.5, 4.2, 635.6: low over the nose of the root stair; the one a first-time player meets).
Their catch is in `sim::glide` and is NOT to change.

## What to build: THREE OPTIONS, each a different idea, all drawing only
My ideas, not orders; improve on them if a picture says so:
1. **A lantern.** Colour and light alone: a hue far from bark, rock, the crystals and the loot gold (read
   `crates/look` for the Underfall's colours and test the hue against them), bright enough to hold in the
   dark, a short stem to the nearest bough instead of the rod.
2. **It swells as you come under it.** Option 1's look, plus the pod grows and brightens as the fighter nears
   (a smooth function of distance, in `crates/look`, drawn each frame from the snapshot; nothing kept in the
   simulation).
3. **A seed already gliding.** A pod with a fringe (wings/skirt like a maple or dandelion seed) that drifts
   gently as if in a glide, plus the glow and the short stem: the shape says "this carries you".

## Rules (binding, from CLAUDE.md)
- DRAWING ONLY. Nothing in `crates/sim`, `net`, `play`. No new fields in the snapshot. Time-driven motion
  (the drift) is a function of the frame number the renderer already has; it must not pop on a rollback.
- Colours and the swell curve are decided in `crates/look` (a small `pod` module, pure functions, with a test);
  `game` only draws. `pod_stopgap.rs` may be rewritten; keep its one line in `main.rs`.
- No empty meshes; no new uniform buffers on Paint; a new material kind goes on `game::warm`'s list
  (`crates/game/tests/warm.rs`); no new point lights (the Underfall already pays for the crystals' pool);
  no full-screen flashes; a pod's cost small (a few hundred triangles each, three pods).
- Smallest change that does it. Do not touch anything else (the trunk, the rod's limb, the camera, the sky).
  If you think something else should change, write it as a one-line note in your report; do not build it.
- Do not raise a test's limit to pass. rustfmt only the files you edit (`rustfmt --edition 2024 <file>`).
- Build: `./scripts/game-bin.sh` (plain; no wrapper). One cargo at a time. `df -h .` first: under 3 GB free, stop
  and report (`./scripts/clean-targets.sh` says what can go; delete only what you made).

## Pictures (the point)
From the FIGHTER'S OWN CAMERA in the Underfall's light, judged lit, in the game (not a mock-up).
For pod C (and one of A or B): at 15 m, at 5 m, and from directly beneath it, for each of: today's pod
(before) and options 1, 2, 3. Use `--underfall`, `SHOT_AT` (map metres in the place the game stands in),
`SHOT_YAW`, `SHOT_PITCH`, `SHOT_FRAME`, or `./scripts/places.sh target/p 'x,z[,y][@yaw,pitch];...' --underfall`
(several places in one start; for looking only: each picture you hand over comes from a fresh start).
Find how `docs/world/trunks23/pod-low.png` was framed (the fighter stands on the water south of the root
stair). Keep the same camera for every option so they can be compared. Make one contact sheet per distance
(before | 1 | 2 | 3). Save in `docs/world/look22/pods/` as `15m_sheet.jpg`, `5m_sheet.jpg`, `under_sheet.jpg`
plus each single picture (jpg, quality 85, under 400 KB).
Judge them yourself first against RIGHT/WRONG; say plainly which option wins at 15 m and why.

## Commits and report
Commit each working step on `look22/pods` (message ends with the two lines
`Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>` and
`Claude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh`). Do not push.
Run `./scripts/cargo.sh test --release -p look -p game` and
`./scripts/cargo.sh clippy --release -p game -p look --all-targets` once at the end (gate.sh is mine to run).
Report: commit hashes; every file under `crates/` you changed and why; the pictures; what is wrong or
ugly; what you did NOT check. Never fabricate a result.

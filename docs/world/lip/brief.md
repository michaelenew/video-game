# Brief: the Lip and the basin's sightlines (designers, working apart)

You are one of three DESIGNERS for the Underfall lead. Each works alone with a
different voice (named in your prompt) on the same brief. Do not read
`docs/world/lip/` beyond this file.

## Read first
CLAUDE.md (whole); `docs/design/plans/world-engagement.md` §1, §2a-2d, §3d,
§7f; `docs/design/level-design.md` (L1-L13); `docs/design/delivery.md`;
`docs/world/decisions/0001_where_the_underfall_lives.md`. For movement,
`docs/design/courses.md` and `cargo run --release -p sim --bin frametable`.
The story is not chosen: place nothing story-specific (fallen matter, bones,
lights and water going into the ground are fine).

## What is fixed (starting numbers; change one only with a written reason)
- Eye on the Lip about 120 m above the lake's surface.
- The Shelf: a lid of land whose underside is ~330 m above the lake, edge
  ~900 m from the Lip, carried on stone stems. Overhead, in view always.
- The great fall: off the Shelf's edge, ~330 m, into the lake 700-800 m out.
- The basin ~1.5 km across; the lake is the middle (the Plunge).
- The Strider (~60 m tall) walks a circuit passing 600 m-1.5 km from the Lip.
  It is a creature, not geometry: mark its walk on the plan.
- Waders (3-4 m, a herd of up to 10) at the lake's near shore. One hunter
  (a full creature) takes a young wader there while the player watches from
  a spot of the player's choosing, at no cost to them (§2d 6:00).
- The way down: "a run of ledges that asks for a jump and a wall and nothing
  more", sized to `sim::class::MOVERS` (never the Bulwark), L3/L4 camera room,
  L8 cheap to fail. It is minute 1-3 of §2d.
- Everything §2d puts at 0:00 is seen from the Lip: far, middle, near (Q1).

## Deliver
1. **Paper**: a plan view with distances (an image you generate, or ASCII), the
   Lip's footprint, the way down (each ledge: height, gap, wall, with the mover
   numbers it is sized from), the lake edge where the take happens (herd,
   the hunter's cover and approach, at least two watch spots), and where the
   shade crosses. For the Lip, the bottom of the way down and the lake edge:
   the far, middle and near question (Q1) and how the answer plants the next (Q2).
2. **A Plan the eye view can draw**: a new module `crates/sim/src/underfall/`
   giving `pub fn atlas() -> &'static sim::atlas::Atlas` (OnceLock over
   `Atlas::compose` of the Underfall's own `Plan` and `Land`). It must not
   touch the valley's map, its tests or its hash. Add an `underfall` arm to
   `atlas_of` in `crates/look/examples/eyeview.rs`, and a test
   `crates/sim/tests/underfall.rs` that it composes. Shelf and stems may be
   boxes or land, whichever reads. If the eye view lacks a way to draw a
   stand-in (the Strider, the waders), add a repeatable `--pole x,y,z,h,r`
   option to it, drawn in a flat stand-in colour and called a stand-in.
3. **Pictures** (`cargo run --release -p look --example eyeview -- underfall ...`,
   960x540), each from where the follow camera would be (behind and above a
   fighter standing there -- find the camera's offset in the sim's camera
   module, e.g. `camera::eye`): the Lip looking at the fall; the Lip looking
   along the Strider's walk; the Lip looking down the way down; the bottom of
   the way down; each lake-edge watch spot. They are sketches (L10), say so.
   Save PNGs under `docs/world/lip/<voice>/` (under 300 KB each) and LOOK at
   every one with the Read tool; redo any that do not show what you meant.
4. **Cost** (the owner: no part is complete until it is performant; the
   Lip's view is the level's worst view): the number of boxes and land tiles
   within 1.5 km of the Lip, and the largest number in any one view.
5. A write-up `docs/world/lip/<voice>.md`: the idea in three sentences, the
   plan, the pictures inline, the Q1 table, the cost, and what you are least
   sure of.

## Checks
`cargo fmt --all`; `cargo clippy -p sim -p look --all-targets` with no new
warnings; `cargo test -p sim --test underfall`; `cargo test -p sim --test valley`
and `--test atlas` still pass (you must not have touched the valley).
Commit in your worktree (message "Underfall Lip: <voice>", ending with
`Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and
`Claude-Session: https://claude.ai/code/session_018Vt8Ywx8XTBQgso6614ZAJ`).
Do not push. Report: worktree branch, commit, the picture paths, the cost
numbers, and anything that did not work.

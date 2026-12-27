# The Look stream: where it stands (read 2026-12-27)

The Look lead (formerly the picture lead) draws the world, creatures' skins, hits, light and the
intro film. Its log is [status/look.md](../../world/status/look.md), about 500 lines, newest first;
the newest head entry is 2026-12-26 13:35Z and **is behind the coordinator's log**, which records
later merges. Back to [look-and-sound.md](../look-and-sound.md).

## State

- **PARKED** (coordinator, 2026-12-26 17:10Z, when the intro's scene was paused): save, offer what is
  green, stop. It was woken for course drawing afterwards. No work of it is in flight that the log names.
- **On the working line**: the runs from motion capture, one code path for hits on fighters and
  creatures (offers 38-41), the fighter's shadow on the web page (42), course targets showing which
  click breaks them (43) and three more target marks, the camp under the city wall drawn.
- **ON BRANCH `claude/world-picture`**: its own status notes and pictures; the branch has diverged
  from the line (compare files, do not merge it whole).

## The intro, PAUSED by the owner 2026-12-26

- A film of scene 2 behind `--introfilm` (`crates/game/src/introfilm.rs`, `introcut.rs`,
  `introcast.rs`, `introland.rs`); pictures `docs/world/intro/`. Built on stand-ins; do not polish.
- The open valley over the pit (river, cliffs, holes) is BUILT; pictures `docs/world/look22/joined/`.

## Creature skin and flesh rounds

The rounds are folders `docs/world/look14` to `look22`, one per working window:

| Round | What it did |
| --- | --- |
| look14, look15 | bred creatures' colours by school of magic, the climb's stones and summit, swimmer |
| look16, look17 | splashes, colour second pass, the Shelf's rocks, blood trail, swim motion faults |
| look18, look19 | the first grown bred bodies (`look19/grown/`: kinds that look no better as skin are left as boxes), swimming stroke, ledge-hang hands |
| look20, look21 | skins for fleshed kinds, the pit's roof as rock, the great trunk; parked patches in `look21/PARKED.md` |
| look22 | the hit (body reaction), intro film, motion-captured running, course targets |

- Skins still wanting work (log's list): kinds 26, 32, 23, 15, 6, and row 30's skin; a herd's legs.
  Which are done beyond the nine in `BAKED` is what `crates/game/src/bredskin.rs` says.
- The quarry's tail skin (dark horn; a pale plate means cracked): BUILT 2026-12-26,
  [quarry/](../../world/creatures/quarry/design.md) (the Creature lead's).
- Before a skin download is added: the web page is about 52 MB and animals may add 10 MB without
  asking (the coordinator's rule in the log).

## Open faults the log names

- A browser draws only one distant light; `game/src/onelight.rs` keeps the sun there. Nothing beyond
  70 m casts a shadow on the page. Frame time on a real graphics card: not measured.
- Pit: hard-edged shadow near (-150, 560), pale blocks beyond; dark slab on the saddle's right slope;
  lower hole walls nearly black.
- Climb and roof: the roof's cost was to be cut; long crystals and strata unfinished (state not verified).
- Camp: things nearly black seen from the far end, pink fence posts, outlines through canvas; small
  course targets at 20 m read by colour more than by the button shown.
- Hits: hazards, slams and lingering bites show nothing on a fighter; every creature's blow is drawn blunt.
- Waterfall: the owner found it a rigid wall; a redraw was planned (`docs/world/look19/fall/`); state
  not verified.

## Rules this stream works by

- Offers are gated commits by hash from a branch cut from the line, never the lead's working head.
- A page load with every offer that touches a mesh (an empty mesh only fails in the browser).
- Send the owner the pictures, and say plainly what was not looked at.

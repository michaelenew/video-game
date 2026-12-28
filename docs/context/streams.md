# Work streams: who holds what, and its state

One entry per stream of work: what it is, its state, where its record is, and what is owed. This is
the page that goes out of date fastest. **Change it the same turn a stream's state changes** (an
offer merged, a stream paused, a question answered). Last brought up to date: 2026-12-27.

The working line is the branch `claude/world-engagement-plan-x5amk6`. `main` is behind it (last
merge 2026-12-26). Each lead works on its own branch and offers a whole commit; the coordinator
checks and merges. Each lead keeps its own log under
[`docs/world/status/`](../world/status/); read the log's last entries before waking a lead.

## Active on 2026-12-27

| Stream | Held by | State | Record |
| --- | --- | --- | --- |
| **First hunt and the creature generator** | First hunt lead, branch `claude/world-first-hunt` (not merged) | The owner picked seed 33:5 as the quarry's starting body. Being built: body detail ("flesh") by rule for any genome; then habitat for open country; then threat traits. The tool that stands any animal in daylight with its grown skin is on the branch. | [creatures](creatures.md); `docs/world/first-hour/first-hunt/` on the branch |
| **Close camera** | Engine lead, branch `claude/world-engine` | Merged: parts of an animal between camera and fighter are drawn away; the Champion's weapon fades near the lens. Offered, not merged: looking up on the ground keeps a third-person arm (the floor shortens it, not an angle; the aimed eye moves); and (e49800c15) a low stack beside the fighter is looked over, so he stays on screen in the trial's second part. Open: the fade for the other classes' weapons; the steep downward view against a big body is unmeasured. | [engine](engine.md); [`status/engine.md`](../world/status/engine.md) |
| **Morph in Play** | Systems lead, branch `claude/world-systems-morph` (not merged) | Built 2026-12-28: at heel from the first second, no egg, a visible step and a ring and column of light each feeding. Owed: the camera zoom (Engine seat), the owner's look at a playtest. | [morph-in-play](../world/systems/morph-in-play.md) |
| **Courses: fifth course per class, hints** | Systems lead, branch `claude/world-systems-fifths` (not merged) | Four basic courses per class, medals, hints and wording are on the line. Fifth courses for four classes are filmed on the branch. Open: a hint shows before its target is next; the hint bar overlaps the fighter in three courses (awaiting the owner's choice of position). | [first-hour](first-hour.md); [`status/systems.md`](../world/status/systems.md) |
| **The game told in prose** (a narrator that reads a run or a body back as prose with screen placements and true distances, and a reader that judges it against a stated feel) | Rig lead, branch `claude/world-rig` | PLAN WRITTEN 2026-12-28 ([0047](../design/exploration/0047_the_game_told_in_prose.md)); BUILT ON BRANCH (`crates/tell`): the narrator with the verb sheet, stretches, safety, plan, help and development hooks; `tell verbs`, `body`, `reader-prompt --profile / --compare`; the vocabulary `data/feel.txt` (a hypothesis to correct against the owner's ratings); [what it prints against section B](../world/ops/narration-vs-section-b.md). `tell walk underfall` built 2026-12-28 (a walk told as a scene, the owner's "moments between action"; first run read by nobody yet). Spot check (`tell why`, `tell spotcheck`, [rig/spotcheck.md](../../rig/spotcheck.md)) built and run for real with the lean `prose-reader` (2026-12-28; the default narration tells only what was unusual, and says plainly when a target broke though the move did not reach it). Owed to Systems: "Target 5 broke though the Hammer did not reach it (the simulation does not say what broke it)" on the hammer course, found by `tell`, not yet explained. Owed: the lines that page marks not printed; the stood-and-fleshed body; the owner's answers. | [intent](intent.md) section 5

## Parked (lead idle; work on the line unless said)

| Stream | State | Record |
| --- | --- | --- |
| **Underfall** (the opening place) | Built and playable; load time was cut. Idle. | [places](places.md); [`status/underfall.md`](../world/status/underfall.md) |
| **Shelf** (the tier above) | Early; idle. | [`status/shelf.md`](../world/status/shelf.md) |
| **Look** (art, creature skin, attack looks) | Idle. Did the grown skin and the "fuller bodies" pass of 2026-12-24. | [look-and-sound](look-and-sound.md); [`status/look.md`](../world/status/look.md) |
| **Creatures** (the generator's design) | Idle; owns the generator's documents. | [creatures](creatures.md); [`status/creatures.md`](../world/status/creatures.md) |
| **Rig** (blind playtests, build and operations) | Woken 2026-12-28 for the prose narrator (see Active). Still owed: a screenshot tool install fix, worktree cleanup, a warm-up measure. | [operations](operations.md); [`status/rig.md`](../world/status/rig.md) |
| **Intro scene** (cutscene, the thing under the ground) | PAUSED by the owner 2026-12-26; parts are on the line behind developer switches. | [first-hour](first-hour.md); [`docs/world/intro/script.md`](../world/intro/script.md) |

Parked leads have not been told the rules of 2026-12-27 (smallest good change; plain sentences;
build the generator, not the instance; animals judged with full skin). Tell them when they wake;
point them at [intent](intent.md).

## On hold by the owner's word

- The Champion's early-press cost; the Elementalist's "!" numbers; the damage table.
- Any new place for damage numbers.
- A gathering system; a character screen; monster training.

## Waiting on the owner

- Rate the ten stretches of narration, 1 (a slog) to 5 (a joy), with a few words why: [owner-rating-sheet-2026-12-28](../world/ops/owner-rating-sheet-2026-12-28.md) (`tell sheet --out FILE` regenerates it; on branch `claude/world-rig`). Their numbers are to be set beside the readers'. Two of the ten are stand-ins for First-hunt openings (no hunt tape exists).
- Where the hint bar sits (lower middle with overlap, above the fighter, or off the middle).
- Whether to re-bake the generator's committed table and the nine saved skins, which no longer
  match what the current code writes (see [creatures](creatures.md)).
- Whether the damage numbers now look right; the look of the medal discs; the Dual mage's fifth
  course as it stands; older small items listed at the end of
  [`status/coordinator.md`](../world/status/coordinator.md).

## Known faults nobody is on

- **The playable hour is not joined up:** the class choice is built on `claude/world-systems-camp` (not merged), nothing carries
  the player from it to the camp, and the chosen class is not saved; nothing is planned after the first hunt
  ([roadmap](roadmap.md)).
- The refilling pool of animals agreed 2026-12-24 was never started ([roadmap](roadmap.md)).
- The committed animal table and saved skins have drifted from the generator (above).
- `main`'s published page lacks the courses, camp, numbers and hints. The full page test has not
  been run on the line since the last merge to `main`.
- Of the `claude/world-systems-*` branches on the remote, only `-fifths` is live.

## Keeping this page true

Whoever merges an offer, pauses a stream, or receives a ruling edits this page in the same commit.
A lead that changes what its stream has built updates its subject page ([creatures](creatures.md),
[places](places.md), and so on) in the commit it offers.

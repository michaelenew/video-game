# Branches that hold work `main` does not

Scope: anyone picking the project up, on any host. Read with [outcomes](streams.md).
A branch missing from this page is either merged or older than this page. Checked
against `main` at `5e53ec3fa` on 2027-01-02 with
`git rev-list --count origin/main..origin/<branch>`. Whoever merges, parks or
abandons a branch edits its row in that commit.

## Live

| Branch | What it holds | State | Next |
| --- | --- | --- | --- |
| `codex/impact-recovery` | Knockdown and recovery (its brief is `docs/context/intent/recovery.md` on that branch): a heavy blow launches, the fighter can right themselves in the air or roll and jump from the ground. 13 commits, sim, view and tests. | In work. Starts from `5e53ec3fa`. | Its own review at 60 Hz as the brief lists, a fresh full gate, then independent play of a punish both ways. |
| `claude/combat-recovery` | Knockdown and recovery carried on: starts from the line with `codex/impact-recovery` merged in. | Opened 2027-01-02 for the [focused week](intent/focus-week.md). | Review, films both ways, gate, offer. |
| `claude/first-hour-fights` | Hand-tuning of the Underfall crossing fights and the first hunt. | Opened 2027-01-02. Baseline tables first. | Re-table when knockdown reaches the line. |
| `claude/first-hour-evidence` | Blind-walk baseline of the first hour, the rig's measures, the ten worst moments. | Opened 2027-01-02. | Findings page for the coordinator. |
| `claude/underfall-threat` | A more threatening Underfall: the pass breaker as a clock, a beast in the water, near-unbeatable guardians, a ledge fight on the climb ([owner's words](intent/first-hour-length.md)). | Opened 2027-01-02; first report (no building) awaited. | Offers to the coordinator. |
| `claude/camp-advancement` | The class earned by the first hunt as the Recruit: the yard, the shelf course above camp, one shared advancement animation, the way to the hunt ([owner's words](intent/first-hour-length.md)). | Opened 2027-01-02; first report (no building) awaited. | Offers to the coordinator. |
| `codex/strike-pose-probe` | One experiment on reusing strike poses within the crowded-home budget. | Kept out of the integrated pass on purpose ([handover](integration-handover.md)). | Decide: fold in or drop. |

## Dormant: read before building on, never merge whole

These predate the integrated pass and were superseded or parked. Their ideas may
still be wanted; their code is behind `main` by hundreds of commits.

- `claude/world-picture` (70 commits, Look's working log and offers; the seed pods reached `main` by another route).
- `claude/world-systems-*` other than those merged: `special`, `scene`, `recordings`, `taste-films`, `oneclick`, `firsthour`, `courses`, `courses-four`, `link`, `door`, `clicks`, `f`, `g`. Parked trials; `scene` is the paused first intro.
- `claude/world-shelf`, `claude/world-creatures`, `claude/world-creatures-body-route-1`: early tier and generator work.
- Everything dated October and November 2026 (`ccr-*`, `claude/<two-words>-*`): class and tool work from before the world build. Listed by `git for-each-ref --sort=-committerdate refs/remotes/origin`.

## Merged and safe to delete

Every `codex/*` branch other than the two above, and `claude/world-engine`,
`-first-hunt`, `-rig`, `-underfall`, `-systems-camp`, `-systems-morph`,
`-systems-messages`: all are ancestors of `main`.

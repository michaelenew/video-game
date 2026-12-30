# Fleet logs and branches

Historical snapshots of tasks and sessions only. [Standing roles](../coordinating.md#standing-responsibilities) apply regardless of assignment history.

## Seat logs (`docs/world/status/`)

| Log | Stream it holds | State at its last entry |
| --- | --- | --- |
| [coordinator.md](../../world/status/coordinator.md) | Merges into the line, the owner's orders, what was not checked. Long: search it, read the end. Its top table and queue are old. | Courses merged and on the line (2026-12-27). |
| [engine.md](../../world/status/engine.md) | Shared ground, performance, water, broken ground, page. | Parked intro work; load and cleanup (12-27). |
| [systems.md](../../world/status/systems.md) | The Novice, loot, the morph, and (per the coordinator log) abilities, courses and hit numbers. | Courses; its own "Running" section was not verified as current. |
| [creatures.md](../../world/status/creatures.md) | Generated creatures, fleshed bodies, the quarry. | First small hunt stopped (12-26). |
| [underfall.md](../../world/status/underfall.md) | The Underfall level, the bowl, the camp under the city wall. | Camp offered and merged; nothing running (12-27). |
| [look.md](../../world/status/look.md) | How everything is drawn and animated. | Valley drawn, hit looks, intro film (12-26). |
| [shelf.md](../../world/status/shelf.md) | The roof of the Underfall: plain, mountain, tower. | Crossing still called empty (12-23). |
| [rig.md](../../world/status/rig.md) | The playtest tool and testers. | Read its "Now" section (dated 12-20 to 22). |
| [attack-look.md](../../world/status/attack-look.md) | One hand-off: why `play` leaves the look on the floor after an attack. | Whether the rig mended it is not verified. |
| `rig-wip/` | Unfinished rig patches. | State not verified. |

Other fleet documents: [for-the-owner.md](../../world/for-the-owner.md) (questions awaiting the owner),
[decisions/](../../world/decisions) (calls with evidence), [backlog.md](../../world/backlog.md),
[wishes.md](../../world/wishes.md), [first-hour/direction.md](../../world/first-hour/direction.md) (the current goal),
[ops/first-measure.md](../../world/ops/first-measure.md) (where machine time goes).

## Unmerged work on `origin/claude/world-*` (counted 2026-12-27)

Count with `git log HEAD..origin/<branch> --oneline | wc -l`. A count includes merge commits and
says nothing about whether the content reached the line by another path. Branches not listed had
nothing ahead.

| Branch (`claude/world-...`) | Ahead | What it holds | State |
| --- | --- | --- | --- |
| `systems-fifths` | 17 | Fifth courses for the Reaver, Dual mage and others, with movement hints and films. | ON BRANCH |
| `first-hunt` | 28 | The first hunt animal: two fleshed generated rows, grown-skin pictures. | ON BRANCH |
| `creatures` | 11 | First small hunt as parked (one animal over the river, one attack). | ON BRANCH, parked |
| `picture` | 55 | Look's status and three more course-target marks, plus older history. | Partly ON BRANCH; rest not verified |
| `systems-special` | 12 | Parked damage-number extras. | Unmerged; not wanted as it is |
| `systems-scene` | 8 | The intro's in-game scene (`sim/src/scene.rs`). | ON BRANCH, PAUSED |
| `systems-choice` | 4 | Class choice at the camp. | ON BRANCH, PAUSED |
| `systems-firsthour` | 4 | First-hour plan and how courses are built. | State not verified |
| `systems-courses`, `-courses-four`, `-recordings`, `-taste-films` | 13, 9, 14, 1 | Earlier courses work and recordings. | The courses are on the line; leftovers not verified |
| `shelf` | 5 | A patch moving the bones on the bowl, status. | ON BRANCH |
| `systems-clicks` | 2 | Trial of click lessons. | Marked not for merging |
| `systems-oneclick` | 1 | A class with only some of its clicks. | Stopped part way |
| `systems-link` | 1 | Half a fix: a frozen page loses its connection time. | ON BRANCH, unfinished |
| `systems-door` | 2 | Survey of the first screens (docs only). | ON BRANCH |
| `systems-f`, `systems-g` | 4, 5 | Early Novice kit and effects-table work. | Probably superseded; not verified |
| `creatures-body-route-1` | 1 | A body-shape spike pushed by mistake. | SCRAP (owner may delete) |

Older `origin/claude/*` and `origin/ccr-*` branches from before the world build also show commits
ahead; they were not examined.

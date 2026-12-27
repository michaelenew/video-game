# What is inside `docs/world/`

Mostly a paper trail of numbered work rounds. A folder named with a word and a number (`climb27`, `look22`) is one round:
pictures, a short README of what was built and what was still wrong, sometimes an unapplied patch. The number says when,
not what is current. For what is true now, read the code, then the newest status note.

## Current enough to read

| Document | What it is |
| --- | --- |
| [first-hour/](../../world/first-hour/direction.md) | Newest direction: challenge courses, the camp, the plan to the first hunt (2026-12-26) |
| [bowl33](../../world/bowl33/README.md), [bowl32](../../world/bowl32/README.md), [bowl30](../../world/bowl30/README.md) | The bowl: faults, how to move mounds, the original plan |
| [status/](../../world/status/underfall.md) | One log a lead (`underfall`, `shelf`, `engine`, `look`, `systems`, `creatures`, `rig`, `coordinator`); long, grep them |
| [backlog.md](../../world/backlog.md) | Things the owner asked for that are not the current job (swimming, caves by simulation, animal marks, day and night) |
| [for-the-owner.md](../../world/for-the-owner.md) | Questions to the owner as of 2026-12-06; current ones are in [streams](../streams.md) |
| [decisions/](../../world/decisions/) | Numbered calls with options and evidence. 0001 to 0007 about places and premise, 01xx about creatures and systems. Several numbers are used twice |
| [budgets/](../../world/budgets/page.md) | Build time, frame cost, page size |
| [creatures/](../../world/creatures/generator/places.md) | Animals and the generator (another index page's subject) |
| [intro/](../../world/intro/script.md) | The intro scene's script and staging; PAUSED 2026-12-26 |

## Round folders, by group

| Group | What they are | Standing |
| --- | --- | --- |
| `bowl30`, `32`, `33` | The land above the pit | current |
| `climb17` to `29`, `climbout24`, `offer29`, `offer30` | The one-minute climb and getting out of water | 29 and offer30 newest; the rest are records |
| `course8`, `course9`, `foot10`, `foot11`, `line11`, `ease12`, `sides12`, `top13`, `top14`, `coil14`, `upper16`, `ledges21`, `perch15` | The braided jump course up the fall | records; `coil14` explains how the stone line is edited |
| `crag4` to `6`, `up4`, `mound6`, `hill18`, `hill20`, `hill27`, `rim17` | Crag, mound, builder's hill, hole's rim | records |
| `look14` to `look22` | The drawing lead's rounds | `look22` newest (bowl, camp, film) |
| `lip/`, `roof/`, `roof21`, `wall`, `trunks23`, `trunk25`, `trunk26`, `root24`, `water10`, `swimeye24` | One feature of the pit each | records; `roof21` and `trunk25` carry owner rulings or tables |
| `shelf-s0`, `shelf-r1` to `r4` | The pit roof's premise and lure rounds | PAUSED 2026-12-23 |
| `lures*.md`, `lures-*/`, `lures3*`, `stops*`, `fall-lures-*.md`, `fallgoal`, `trees4`, `trees5`, `col6`, `teem` | Trials of pulls and small places; most not in the game | records; evidence of what does not work |
| `playtests/`, `playbook/` | Blind and guided walk reports; how to play, written by players | evidence; blind testers never read the playbook |
| `first-hour/courses/` | Films of the challenge courses | current |

## Unmerged work touching places (checked 2026-12-27)

- `origin/claude/world-shelf`: 5 commits, documents and one unapplied patch (`docs/world/shelf-r4/bones-move.patch`, moving bones on the bowl).
- `origin/claude/world-picture`: many commits not on this line, including three more marks on course targets; contents not checked in full.
- `origin/claude/world-first-hunt` and `world-creatures`: the first small hunt over a river (creature work); not merged.

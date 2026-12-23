# Two pieces of work not yet on the line (2026-12-23)

Saved as patches because their branches were only in one session's container.

| file | what | applies on |
|---|---|---|
| `rock_4ab48ccf.patch.txt` | bred creatures keep out of rock (`breed/girth.rs`, `Place::out_of`, `tests/in_the_rock.rs`) | 8a5519c9 |
| `run_d434c24a.patch.txt` | the run: hunter and grazers on the Shelf (`shelf/open/run.rs`, `tests/shelf_run.rs`, `the-run.md`); pictures left out | 3f02e628 merged with claude/world-shelf 07a36ec0 |

`git checkout <base>`, a branch, `git apply <file>`, commit, then merge the line. What each still needs is in
`docs/world/status/creatures.md`, "NEXT WINDOW". Delete this folder when both are in.

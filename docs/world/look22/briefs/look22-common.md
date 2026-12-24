Read /home/user/video-game/target/look15-brief.md first: it binds you, but pictures now go in docs/world/look22/<job>/ and THREE workers share the build queue. Then CLAUDE.md where it bears on you. In force besides:
- No new uniform buffer on `Paint` or `still::Shaded` (the browser allows about a dozen a shader stage).
- A new flag, `SHOT_` or other environment variable, script or binary must be described in crates/manual/src/lib.rs, or the gate fails: `./scripts/test-all.py -p manual` takes seconds.
- Never raise a limit in a test to make it pass. Mend the thing, or report it.
- After a merge, look for conflict marks before you commit.
- Disk is tight (little: say so under 4 GB): keep at most two copies of the game in your worktree's target, and delete only files you made in this job.
- Builds through /home/user/video-game/target/look-queue.sh. ONE game running at a time a worker: four at once ran the machine out of memory twice.
- Pictures judged at the fighter's own camera first. Look at every picture yourself with Read.
- Commit in small steps. Do not push, open a PR, or run gate.sh.

QUEUE (lead, 08:10Z): the queue is for builds, tests and bakes only. Pictures and films run outside it, one game at a time a worker; never a whole round of pictures inside one hold of the queue.

PAGE LOAD (coordinator, every lead, 2026-12-24): anything that touches what is drawn is loaded once in the browser before it is handed over: `WEB_REBUILD=1 WEB_ROOM=0 WEB_QUERY='underfall&novice' ./scripts/web-smoke.sh <png>` through the queue, and the picture looked at.
The script's replay lines print "build <hash>": quote that hash, and it must be your commit's. Commit BEFORE the page load.
CHECK THE PAGE'S PICTURE UP CLOSE: crop the roof and the edges of what you changed and enlarge them three times. On 2026-12-24 a roof that passed every test showed dozens of white pinholes there.
A film or a set of stills six frames apart for anything that moves; a picture never seen is said to be never seen.

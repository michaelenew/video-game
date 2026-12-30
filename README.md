# video-game

**Before working on this game, read [what we want players to love](docs/design/intent.md).**
Every contributor must understand the vision, use initiative to realize it and protect it
when making tradeoffs. Brief contributors accordingly. Preserve fresh player perspectives
using the [playtest guidance](docs/context/operations/affinities.md).

**The top-level chat is the coordinator unless the owner assigns another role.** Read the [coordinator mandate](docs/context/coordinating.md) before acting. Enforce role coverage, independent review and sign-off. Pursue interest and quality autonomously. Only the owner may authorize a partial result.

**Every agent must read [AGENTS.md](AGENTS.md), the [Index](docs/context/README.md)
and [standing principles](docs/context/principles.md) first.** Record every important
fact, direction and decision in the repository, state its scope, link it from the Index
and commit it. This obligation belongs to every contributor, including reviewers.

Design notes live in [`docs/`](docs/README.md) — current design in [`docs/design/`](docs/design/README.md),
with the original Google Drive export archived alongside it.

To play on Windows or a Mac with nothing installed, download
[`play-windows.cmd`](https://github.com/michaelenew/video-game/releases/download/launcher/play-windows.cmd)
or [`play-macos.zip`](https://github.com/michaelenew/video-game/releases/download/launcher/play-macos.zip)
and double-click it (on a Mac, the `play-macos.command` inside). It installs
what is missing (the C++ build tools or Apple's Command Line Tools, Git, Rust),
clones the game into your home folder (or updates it), and runs it. Run it again
to update and play. The [release](https://github.com/michaelenew/video-game/releases/tag/launcher)
says what to click past the first time; `.github/workflows/launcher.yml` keeps it
current with `scripts/`.

Run it with `cargo run -p game`: with no settings it opens a front screen, where Play is a recruit
in the Underfall, and Courses, Hunts, Versus, friends' rooms, the valley and Settings are the other
entries; `cargo run -p game -- --help` lists everything
you can type. `--hunt` starts a hunt (`--hunt <creature>` for any creature that
is built, in its own arena, and `H` / `Shift+H` switch in game; a creature's
second mode is `--hunt <creature>-<mode>`, as `--hunt hornback-escort` is the
Hornback herd's crossing); `--arena range`
is a dev arena with one of everything. Beating a creature records its trophy
(kept beside your settings, or in the browser's storage) and offers it again
**tempered** — the same creature, cleverer — which `T` steps through and the
list on the right of the screen shows; `--temper <n>` starts at any temper
regardless ([`docs/design/world.md`](docs/design/world.md) §6). See
[`docs/design/arenas.md`](docs/design/arenas.md), and
[`docs/design/species.md`](docs/design/species.md) for adding a creature. `./crates/web/build-game.sh` builds the same thing as a web page —
see [`docs/design/web.md`](docs/design/web.md).

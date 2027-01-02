# Documents: what is written down, and which of it to trust

The repository holds several hundred Markdown documents. Specifications (`docs/design/`), a paper
trail of the world build (`docs/world/`), the 2016-2019 archive (`docs/archive/`) and a few README
files. Some are superseded or are records of one work round. This page says which to read; the pages under
[documents/](documents/design.md) give one line for every document or folder.

**How the states were judged** (2026-12-27): from each document's own front matter and dates, the
context pages ([intent](intent.md), [streams](streams.md) and the subject pages), and spot checks
of the code. No document was checked line by line. "State not verified" means exactly that.
**States:** CURRENT, SUPERSEDED (wholly or in part), HISTORY (a record of its date, not current truth),
STALE (what is wrong; owed a clean-up). Dates are 2026.

## The full catalogue

| Page | What it lists |
| --- | --- |
| [documents/design.md](documents/design.md) | Every specification in `docs/design/*.md`. |
| [documents/kits-creatures-plans.md](documents/kits-creatures-plans.md) | Class kits, the eleven hand-built creatures' pages, action plans, the gallery. |
| [documents/explorations.md](documents/explorations.md) | Every numbered exploration: the question, the conclusion, whether it was built. |
| [documents/world.md](documents/world.md) | `docs/world/`: the root files and every folder. |
| [documents/world-creatures.md](documents/world-creatures.md) | `docs/world/creatures/`: animals, the generator, magic. |
| [documents/other.md](documents/other.md) | Archive, preview, `rig/`, `art/`, root files, agent files. |

## If you read only ten documents

| # | Document | Why, and what to watch for |
| --- | --- | --- |
| 1 | [CLAUDE.md](../../CLAUDE.md) | The load-bearing rules, each with its test. |
| 2 | [context/README.md](README.md), with [intent](intent.md) and [streams](streams.md) | What the owner wants now and which work is open. |
| 3 | [plans/world-engagement.md](../design/plans/world-engagement.md) | The accepted world plan. §2g and the dated sections after it hold the owner's rulings; later beats earlier. §3 is the creature standard. |
| 4 | [first-hour/direction.md](../world/first-hour/direction.md) | What the new player's first hour is (12-26). |
| 5 | [design/intent.md](../design/intent.md) | What the game is for (10-17, extended to 12-23). |
| 6 | [design/delivery.md](../design/delivery.md) | How broad work is planned, checked and reported (D1-D7). |
| 7 | [design/level-design.md](../design/level-design.md) | The standard for a place (L1-L13). |
| 8 | [design/monster-design.md](../design/monster-design.md) | The standard for a creature (M1-M6). |
| 9 | [design/architecture.md](../design/architecture.md) | How the program is built and what a frame may cost. Long; go by section. |
| 10 | [status/coordinator.md](../world/status/coordinator.md) | The newest decisions and merges. Over 3,000 lines: grep it or read the end. |

Then the kit, creature or place page for the work in hand.

## Traps in the documents

| Document | The trap |
| --- | --- |
| [exploration/](../design/exploration/SUMMARY.md) numbering | 0005, 0016 and 0039 are each used twice, 0015 three times. Cite by file name. |
| [decisions/](../world/decisions/) numbering | 0001, 0002 and 0003 are each used several times. |
| [lead-brief.md](../world/lead-brief.md) | Later dated sections override earlier ones. For pace, take [intent](intent.md) §7. |
| [review.md](../design/review.md) numbers, [gallery](../design/gallery/README.md) pictures | Measured and taken 10-01, before most kit rewrites: measure again. |

## Rules of thumb

- A kit page beats a design page, and a later dated block beats the text under it (kits and
  `dual-mage.md` stack dated notes at the top).
- "Unplayed" in front matter means no person has judged it, not that it is unbuilt.
- A numbered folder (`climb27`, `look22`) is one work round, not current truth.
- When a document and the code disagree, one is wrong and both get fixed (CLAUDE.md).
- A new document gets a line on one of the catalogue pages in the same commit.
- **Design notes after Wyatt Cheng (candlesan)**: REFERENCE, given by the owner 2026-12-28. Difficulty as a feeling, the harpoon's stack of eight to ten effects, responsiveness over anticipation, boss lessons, playtests. [`design/references/cheng-design-notes.md`](../design/references/cheng-design-notes.md)
- **Advancement moments in other games**: REFERENCE, gathered 2027-01-02 for the Recruit's class choice. Job changes, item gets and boss rewards, their common parts and a checklist; most sources seen only as search summaries, no player quote verified. [`design/references/advancement-moments.md`](../design/references/advancement-moments.md)
- **Advancement moments in other games**: REFERENCE, gathered 2027-01-02 for the Recruit's class choice. Job changes, item gets and boss rewards, their common parts and a checklist; most sources seen only as search summaries, no player quote verified. [fight-numbers.md](../design/references/fight-numbers.md): Dark Souls, Elden Ring and Monster Hunter fights on the owner's six-number sheet (2027-01-02). PARTLY SOURCED: HP, attacks, DS1 and Elden Ring dodge frames and openings in words read on the wikis; no enemy frame data, no Monster Hunter page opened; dodges and lengths are estimates.

## Found by the component sweep, slice 1 (2027-01-02; reported by the catalogue workers, each a debt, not all verified)
- STALE: `docs/context/code/sim-world/breed.md` and `places.md` call the quarry "PAUSED with the intro"; the live `--ambush` hunt is built, only the film is paused (catalogue: `pass-breaker-monster`).
- STALE: the header of `crates/sim/src/breed/quarry.rs` says "one of the pool's four records"; the pool holds eight.
- STALE: `CLAUDE.md` gives the `World` snapshot cap as 26 KiB; [engine](engine.md) says it moved to 27 KiB on 2026-12-28.
- NOT DECIDED: `first-hour/intro-scene.md` line 3 says Story plays the recorded film; [places](places.md) and the code map say the intro is PAUSED; what "paused" covers is not reconciled (catalogue: `intro-cutscene`, state not verified).
- STALE: `places.md` says the Underfall's ground breaks only behind `--heave`, but `sim::heave` already runs in the wake (`crates/sim/src/heave/pit.rs`, `tests/underfall_pit.rs`).
- STALE: `places/underfall.md` lists `step_up.rs` in `underfall/`; the only `step_up` is `crates/play/tests/step_up.rs`, and the class is now earned at Harrowgate.
- NOT VERIFIED: `docs/design/defense.md` says `status: proposed` though guard and dodge are in the code; [creatures.md](creatures.md) still lists some first-hunt items as ON BRANCH `claude/world-first-hunt`.

# Documents: what is written down, and which of it to trust

The repository holds several hundred Markdown documents. Specifications (`docs/design/`), a paper
trail of the world build (`docs/world/`), the 2016-2019 archive (`docs/archive/`) and a few README
files. Many were true when written and are not now. This page says which to read; the pages under
[documents/](documents/design.md) give one line for every document or folder.

**How the states were judged** (2026-12-27): from each document's own front matter and dates, the
context pages ([intent](intent.md), [streams](streams.md) and the subject pages), and spot checks
of the code. No document was checked line by line. "State not verified" means exactly that.
**States:** CURRENT, PARTLY STALE (what part), SUPERSEDED BY, HISTORY. Dates are 2026.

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
| 1 | [CLAUDE.md](../../CLAUDE.md) | The load-bearing rules, each with its test. A few counts in it lag (below). |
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

## Documents known to mislead

| Document | What it says | What is true |
| --- | --- | --- |
| [design/README.md](../design/README.md) | The game starts in the valley, in Hearth; `opening.md` is listed as the opening; "eight crates". | A run with no settings opens the front screen, and Play is a recruit in the Underfall (`crates/game/src/front.rs`). The valley is scrap as a base (12-26). `crates/` holds fifteen. The map barely mentions the Underfall or the bred creatures. |
| [design/valley.md](../design/valley.md) | "The valley is where the game starts"; a run starts in Hearth. | Same as above. The valley is under the front screen's More. It is a parts bin (12-26). |
| `crates/manual/src/lib.rs` (about line 578, the valley's blurb) | "A run starts in Hearth". | The same file, about line 224, says the front screen's Play is a recruit in the Underfall. |
| [design/opening.md](../design/opening.md) | You wake in a prison cell; climb; first fight. | SUPERSEDED BY plan §2g and first-hour/direction. You are a recruit, not a prisoner (12-23). |
| [lead-brief.md](../world/lead-brief.md) | Early sections: pace rules of 12-06; the player wakes a prisoner (12-15 section). | Later dated sections override. Recruit, not prisoner (its own 12-23 section). Fleet pacing: take [intent](intent.md) §7. |
| [backlog.md](../world/backlog.md), [lures-brief.md](../world/lures-brief.md), [systems/brief-01](../world/systems/brief-01-novice-and-looting.md) | The prisoner premise. | Dropped 12-23. |
| [first-hour/plan.md](../world/first-hour/plan.md) | "Nothing of it is built"; you never fail a course. | Courses, camp and hints are BUILT (12-27), and courses do send you back. |
| [first-hour/harrow/README.md](../world/first-hour/harrow/README.md) | "Nothing is built". | The camp is built (`crates/sim/src/harrow/`, 12-27). |
| [intro/script.md](../world/intro/script.md) | "Nothing here is built". | Parts are built behind developer switches; the scene is PAUSED. See [intro-scene](first-hour/intro-scene.md). |
| [front-door/README.md](../world/front-door/README.md) | A plan; "nothing is built". | Built 12-24 and 12-25 ([front-door/built](../world/front-door/built/README.md)). |
| CLAUDE.md and [atlas.md](../design/atlas.md) | The valley is eighteen places (CLAUDE.md); 37 places (atlas.md). | Count not verified. A test comment (`crates/sim/tests/budget.rs`, about line 378) also says eighteen. |
| CLAUDE.md "The Underfall's dozen"; [generator/fights.md](../world/creatures/generator/fights.md) | A dozen bred kinds. | 33 Underfall kinds, four awake at once. CLAUDE.md's 448 bytes for the pool is last logged as 496 (cap 512). |
| [exploration/SUMMARY.md](../design/exploration/SUMMARY.md) | 0005 (sound) "Next: the sound crate"; 0046 "prototype only". | Sound was built 10-08 ([sound.md](../design/sound.md)). 0046's own head says steps 1 to 4 are drawn, behind `--heave`. |
| [exploration/](../design/exploration/SUMMARY.md) numbering | A number names one note. | 0005, 0016 and 0039 are each used twice, 0015 three times. Cite by file name. |
| [decisions/](../world/decisions/) numbering | The same. | 0001, 0002 and 0003 are each used several times. |
| [docs/world/README.md](../world/README.md) | Status files are "short, current". | They are long logs; only the newest entries are current. |
| [design/web.md](../design/web.md) "Rooms are two players" | | May be out of date (rooms take drop-ins in `crates/net`); not verified. |
| [rig/README.md](../../rig/README.md) | The session hook builds only `play`. | The hook now runs `warm.sh`. |
| [review.md](../design/review.md) `CLASS-*` findings, [gallery](../design/gallery/README.md) | How classes fare against creatures; pictures. | Measured and taken 10-01, before most kit rewrites; re-measure. |

## Rules of thumb

- A kit page beats a design page, and a later dated block beats the text under it (kits and
  `dual-mage.md` stack dated notes at the top).
- "Unplayed" in front matter means no person has judged it, not that it is unbuilt.
- A numbered folder (`climb27`, `look22`) is one work round, not current truth.
- When a document and the code disagree, one is wrong and both get fixed (CLAUDE.md).
- A new document gets a line on one of the catalogue pages in the same commit.

# Maintaining the index: the whole procedure

Read [standing principles](principles.md) first. Every agent records every important
direction, including decisions made during exploration or review. For each principle
give scope, source, date, rationale and verification. Mark superseded advice. Commit
direction even when it is the entire change. Verify that a new reader can find it
from the Index without chat history.

Every agent that changes this repository maintains `docs/context/`. Nobody is asked to; it is part
of the change, like formatting. The owner's words (2026-12-27): "The index should be 0 effort on my
part, self-contained instructions for maintenance, self-perpetuating by any agent that touches this
repo," and "one shared place to revise and update truths about the project."

## Scope every note

Owner direction, 2026-12-30. “Appropriate context for all notes always.”
Before writing, ask who needs the fact, what decision it changes, where it applies
and when it expires. Write for someone with a different team and toolchain.

- A role states a lasting responsibility. Keep assignments and examples of today's work out of it.
- A workstream describes a player outcome, constraints, open questions and evidence.
  It must survive a change of people, host, branch or tooling.
- Record a general rule once. Put narrower direction on the subject page and link to it.
  Quote only the part that carries project meaning. Resolve words like “this” in context.
- Put evidence in a dated review of the specific revision. Identify independent perspectives
  by function, the method used, its limitations, and what the finding changes. Keep raw
  logs, reviewer identities and temporary assignments in the review or handoff where needed.
- Keep reproducible tool requirements in the tool's guide. Keep local paths, process details,
  account constraints, resource allocations and one-off execution instructions out of project
  knowledge. Never promote a limit of the present environment into a game requirement.

If the note will stop making sense when this conversation ends, rewrite it at the right
scope or keep it out of the repository. Apply this check to every entry point and brief.

## When you start a task

1. Read [README.md](README.md), [intent.md](intent.md), [streams.md](streams.md).
2. Open the subject page for your task and follow its pointers. Do this **before** you search the
   code, design anything, or ask anyone to.
3. If the index is wrong or silent about something you then find, that is your first edit.

## Before you commit

Ask these five questions of your change. Each "yes" is an edit to the index **in the same commit**.

| Did you... | Then edit |
| --- | --- |
| build, finish, change, pause or remove something a person or an agent will use (a feature, a tool, a generator, a test, a place, a creature, a flag)? | its line on the subject page, with its STATE; add the line if there is none |
| learn something that would have saved you time (a trap, a limit, "this already exists", "this document is stale")? | one line where the next reader will look first |
| receive lasting owner direction about the game or development practice? | [intent.md](intent.md): date, their words; change any line it replaces, and fix or mark the documents it makes stale |
| start, pause, merge or finish a stream of work, or raise or settle a question for the owner? | [streams.md](streams.md) |
| agree something for later, or drop something planned? | [roadmap.md](roadmap.md) |

If all five are "no" (a typo, a refactor that moves nothing a pointer names), no edit is needed.
If you moved or renamed a file or item that the index points at, fix the pointer.

Then run `python3 scripts/check-context.py`. It fails on a pointer that leads nowhere, a page no
page links to, or a page over its length. `./scripts/gate.sh` runs it too.

## How to write an entry

- **One or two lines:** what the thing is in plain words; its STATE; a pointer. Add the command
  that runs it and its known trap if it has them.
- **STATE** is one of: BUILT (on the working line or `main`), ON BRANCH `name`, PAUSED, OWED,
  PROPOSED, NOT DECIDED, SCRAP, STALE (what is wrong; owed a clean-up). Add a date when you know it.
- **A pointer** is a relative markdown link to a document, or a backticked repository path with the
  name of the item (`crates/sim/src/aim.rs` `grounded_path`). Name the item, since line numbers drift.
- **Say what you did not verify** ("state not verified") rather than guess.
- **Change the line; do not append a second one.** The index states what is true now and nothing
  else. It is not a history: `git log -- docs/context` is the history of the project from
  2026-12-27 on, so the old line is simply replaced.
- Full sentences, plain words. No session ids, model names or personal details.

## The component catalogue

Owner direction, 2027-01-02 ([components](intent/components.md)): every meaningful piece is listed on its own,
with its own state, what it needs and what uses it, from the day it is made, whoever first needed it.
The catalogue is [components/README.md](components/README.md); the entries are in `components/<kind>.md`.

- **Before you build or design anything**, `python3 scripts/components.py find <word>` (try the words a
  thing might have gone by). If it is there, use it and name it in your own `needs` (a link is written once, on the user; there is no `used by`). `why <id>` shows what it
  needs and what uses it.
- **When you make a module or a meaningful piece** (a system, a creature, a place, a scene, a tool, a look, a
  sound, a rule, a table), **its entry is in the same commit**, with its own state. Its state is never copied
  from what first used it: a scene that is PAUSED says nothing about the systems inside it.
- **A new stream says what it stands on:** its entry has a `uses:` line of component ids (a workstream is an entry
  too, kind `stream`). Name every naming trap in `aka`.
- **What `needs` means:** "what a reader must know exists before building on or changing this piece: not everything the
  code touches" (the coordinator, 2027-01-02). It is selective, so a missing foundation module is not an error. Each
  listed link is true in one of two ways: a **code link** (a bare id: the entry's `.rs` files name the provider's
  module, which `check` verifies; if they reach it under a name its path does not give, put `- via: name` on the
  provider's entry) or a **design link** (`id (design: why; source)`, for a docs-only or OWED entry or a planned
  standing). An entry with code cannot list a bare id the code never names.
- **State changes are edits to that entry**, not to a second line on a subject page; a subject page keeps its
  narrative and points at the id.
- Run `python3 scripts/components.py gen` after editing entries (it rewrites the README list); `check-context.py`
  fails on a stale list, a missing kind, state or pointer, an id that does not resolve, and a stream with no `uses:`.
  **A top-level module (`crates/*/src/<name>`) that no entry covers is a hard failure** (from 2027-01-02, when the
  first sweep covered them all): the message says which file to put the entry in.

## How the index is shaped

- The top page, [README.md](README.md), has one line per page. A subject page has one or two lines
  per thing. When a section of a page passes about 40 lines, move it to a deeper page
  `docs/context/<subject>/<name>.md` and leave one line and a link. No page over 220 lines.
- A new subject gets a page and a line in the README. Every page must be linked from another.
- Detail lives in the document or code pointed to, never in the index.

## When git reports a conflict in the index

Two threads changed the same truth. **Do not keep both sides, and do not pick one unread.**

1. Read both lines and what each thread did.
2. If they are two facts (each thread built a different thing), write both as separate entries.
3. If they are two versions of one fact, find which is true now: check the code, the dates, and
   [intent.md](intent.md). If it is a difference of intent that the documents cannot settle, ask the
   owner, and until they answer write the line as NOT DECIDED with both readings.
4. Say in your report that the threads had diverged, on what, and how it was settled.

## The index is the current state, and stale things get cleaned up

The owner (2026-12-27): "The index should be about current state. If current state is outdated the
index can point to that, but the intent needs to be to clean up the current state. The index is not
a history."

- Do not record what used to be true, who changed their mind, or how something came to be. Record
  what is true now.
- When the repository itself is out of date (a document that describes a dropped premise, a comment
  that names a file that is gone, a count that is wrong), the index may say so in one line marked
  STALE with what is wrong, on [documents.md](documents.md) or the subject page. That line is a debt:
  whoever next works in that area fixes the document or code and deletes the line. Fix it yourself
  when it is small.
- Never leave a stale document standing because the index warns about it.

## When you find the index wrong

Fix it in your current change and say so in your report. If you cannot tell what is true, mark the
line "state not verified (date)" so the next reader does not trust it.

## Branches

The index on `main` is the shared copy. A branch edits its own copy; merging brings the edits
together. Merge the working line into a long-lived branch often, so its copy does not fall far
behind. Work that exists only on a branch is listed as ON BRANCH on the working line's copy by
whoever learns of it.

# Coordinating: how to take the coordinator's seat from nothing

Any agent may be asked to coordinate this project. This page is what that seat does, in the order
to do it. It assumes you have no memory of the project. Everything you need is under
`docs/context/`; if something you needed was missing, add it before you finish (see
[MAINTAINING.md](MAINTAINING.md)).

## 1. Get your bearings (about ten minutes of reading)

1. [README.md](README.md): the map of this index.
2. [intent.md](intent.md): what the owner wants. Their words outrank every other document.
3. [streams.md](streams.md): what is in flight, who holds it, what waits on the owner.
4. [roadmap.md](roadmap.md): what comes next, and what must not be started without the owner.
5. The subject page for whatever the owner has just asked about. Only then act.

When two documents disagree, the order of trust is: the owner's latest message, then
[intent.md](intent.md), then [streams.md](streams.md), then the subject pages, then the design
documents, then older logs. [documents.md](documents.md) lists the documents that are stale and
owed a clean-up; when one misleads you, fix the document, not only your reading of it.

## 2. What the seat is for

- **Turn the owner's words into work.** Quote them first, unchanged. Find what already exists in
  this index and point at it. Ask for the smallest change that is good.
- **Decide what you can.** Make reasonable, conservative calls, say you made them, and say what
  would change them. Ask the owner only what is theirs to decide (taste, direction, anything that
  cannot be undone, anything in [roadmap.md](roadmap.md) marked "not decided").
- **Show, do not describe.** Fetch every picture and film, look at it yourself, list its faults,
  and send the file to the owner. The owner cannot open paths on a branch.
- **Check and merge.** [operations.md](operations.md) has the checks and the merging practice.
- **Keep the index true.** Section 5 below.

## 3. Who does the work

The coordinator does not write the game. **Leads** each hold one stream on their own branch and
only steer; **workers** under them, on cheaper models, do the building. The roster, the branches
and the logs are in [streams.md](streams.md) and [operations.md](operations.md); how many may run
at once is the owner's latest word in [intent.md](intent.md) §7.

- To start a lead: give it [`docs/world/lead-brief.md`](../world/lead-brief.md), the owner's words
  for its task, and the index page for its subject.
- A lead offers a whole commit with what was checked and what was not. An offer with no picture for
  something a player sees, or that did not update this index, goes back.
- If there are no leads (you are alone in a session), do the same with subagents: one subject each,
  a written brief, and their pages or patches checked by you before they are committed.

## 4. Talking to the owner

- Plain, full sentences that say who does what: "I will send you the film when the lead has checked
  it." No clipped lines, no coined shorthand, no jargon without a line of grounding.
- Lead with what they asked for. Say plainly what was checked, what was not, and what is wrong.
- Never present a guess as a finding. If a picture is of boxes and not of the finished animal, say
  so before they have to ask.
- Never ask for work this index says is done. Never ask the owner a question this index answers.

## 5. The index is part of every task

- Direction from the owner goes into [intent.md](intent.md) in the same turn, with the date and
  their words. If it reverses something, change the old line; do not keep the old belief
  beside it. Git keeps what the index used to say.
- A stream starting, pausing, merging or finishing changes [streams.md](streams.md) in that commit.
- Anything built or found goes on its subject page. Anything agreed for later goes on
  [roadmap.md](roadmap.md).
- **Two threads that disagree will collide in git on the same lines of this index. That collision
  is the point.** Do not resolve it by keeping both lines or by taking "theirs": work out which
  statement is true now (ask the owner if it is a matter of intent), write that one line, and say
  in your report that the two threads had diverged and how you settled it.

## 6. Limits that have cost time before

- Usage is finite: stop at the shares in [intent.md](intent.md) §7; never poll the meter.
- One build at a time per machine; a build over ten minutes is reported.
- A permission check that refuses an action is not worked around; tell the owner.
- Nothing goes to `main` without the owner asking, and without the full checks in
  [operations.md](operations.md).

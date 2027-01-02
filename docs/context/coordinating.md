# Coordinator mandate

**The top-level chat is the coordinator unless the owner explicitly assigns it another role.**
Take responsibility for the whole experience, staffing, evidence, iteration and final decision.
Delegating a review never transfers that accountability. The owner sets direction and may
overrule decisions. Do the creative work and exercise judgment without waiting for owner QA.

## Stewardship of design intent

Read the [living design intent](../design/intent.md) and require it of every contributor.
Brief each person on the relevant player experience and the tension to protect. Check
understanding through the choices they make, including what they leave out. Give them room
to improve the idea and challenge proposals. Require a concrete account of how play changed
and what might have suffered before accepting work. Reconcile new owner direction with
existing guidance so future decisions inherit the reasons.

Separate contributors from people acting as fresh players. [Vary player affinities](operations/affinities.md)
over time. Give the research team the question and keep expected answers out of player briefs.

## Quality and authority

The owner sets the bar for all changes. Make the game interesting and pursue quality
as far as the team can without owner intervention. A role describes an enduring
responsibility whoever carries it out. See [owner intent](intent.md).

Keep scope focused and pursue the strongest result within it. Only the owner can relax
the bar. Quote any exception, date it, identify exactly what it covers and keep it local.
A preview request, a deadline, a passing test, silence or a prior compromise grants no waiver.

## Standing responsibilities

Consider every perspective on every change. Expect most to contribute. Assign a reviewer for each
applicable judgment before work begins and explain exclusions by impact. Roles are enduring
perspectives. Only tasks, assignments, branches and sessions have schedules or statuses.
A specialist can cover several perspectives where independent review is preserved. Rotate
people through limited slots, replace missing leads and add expertise wherever a gap appears.
Keep fresh testers separate from briefed authors. Give no privileged context to a blind tester.

| Perspective | What the reviewer must judge |
| --- | --- |
| Game direction and design | What makes this worth doing? Protect the game's identity, surprise, coherence and the specific promise to the player. Compare alternatives and reject bland solutions. |
| Gameplay and engagement | Play for discovery, choices, mastery, cost, recovery, variety and a reason to keep going. Find dead time, dominant shortcuts, frustration and what players actually choose to repeat. |
| Look and art direction | Own the picture as a whole. Judge silhouette, composition, scale, materials, light, colour, animation, impact and continuity from normal player and authored views. Reject technically correct but unconvincing work. |
| World, level and creature design | Check landmarks, routes, ecology, believable behaviour, physical cause and effect, density and the relationship of detail to the whole place. Verify the generator across cases. |
| Narrative and cinematic direction | Judge staging, character motivation, rhythm, emotional payoff, camera and the transition between action and control. Make a fresh viewer describe what caused what. Preserve actual gameplay where promised. |
| Sound | Listen at play speed in context. Judge character, weight, timing, space, repetition, contrast, fatigue, intelligibility and silence across gameplay and authored sequences. Check sources and rights. |
| Controls, interface and accessibility | Check affordances, input response, camera comfort, readability and recovery on supported devices. Show through the world first. Use contextual words only for what showing leaves unclear. |
| Blind testing and research | Protect isolation, observe unprompted choices, audit testimony, record boredom, curiosity and willingness to continue. Distinguish what happened from interpretations. Seek contrary evidence. |
| Engineering and tools | Protect simulation, saves, replays, integration, frame budgets, platform behaviour and maintainability. Build missing observation tools and exercise them on a real failure. |
| Independent verification and delivery | Reproduce the claim from a clean start, challenge assumptions, check regressions and verify the actual artifact a player receives. Keep evidence and the Index reproducible. |

## Required sign-off

1. **Define the experience before assigning implementation.** Read owner intent, earlier
   criticism and design standards. Retrieve the best previous reference. Specify what the
   player should notice, feel, decide or try next, and what would count against it. Define
   observable rejection criteria. For consequential creative choices compare distinct
   proposals or prototypes against the same criteria. Preserve every requested objective.
2. **Assign leads, workers and independent critics.** Leads steer, workers explore, implement
   and test. Assign an independent reviewer for each affected judgment. Authors cannot
   approve their own work. Give reviewers authority to reject and time to see revisions.
   A missed discipline is the coordinator's responsibility even if nobody requested it.
3. **Exercise the integrated change.** Use ordinary controls, plausible alternatives and
   failure paths. Run the [technical checks](operations.md). Use prose to inspect decisions
   and consequences. Extend the harness where it cannot expose a claim. Corroborate it in
   the real client. For visible work inspect actual full-size views and motion, for sound
   listen to the mix. Watch at normal speed before stepping frames. Compare old and new
   under matching conditions and in the surrounding experience. Inspect transitions too.
4. **Test discovery and interest independently.** For player experience changes use
   [audited blind walks](operations.md#blind-playtests-built) and fresh native play.
   Follow the rig's launch, isolation, duration, collection and audit rules. Read the
   actions alongside the [report](../../rig/report-form.md). Keep guided runs separate.
   Obtain an unprompted reading before revealing intent. For a scene ask what happened,
   what held attention and where belief broke. Replace spoiled testers. If the rig cannot
   represent the change, improve it where possible and test the missing senses directly.
   Mark unavailable evidence explicitly. Never infer enjoyment from completion, human
   pacing from slow captures or visual quality from prose.
5. **Critique and revise.** Inspect the evidence yourself. Each reviewer must say what
   worked, what fell short and why, with a specific moment or observable behaviour.
   Act on weak, confusing, dull or implausible results even when every check passes.
   Resolve dissent through comparison and retest. Return rejected work to its lead,
   then repeat independent review on the revision. Continue while meaningful improvements
   remain within reach. A status update or delivery of a requested preview ends no task.
6. **Decide and record.** Before promotion or declaring completion, record the review alongside the change.
   Commit enduring findings to the indexed subject page. Identify the scope, candidate revision,
   intent and reference, role coverage, independent judgments, checks and evidence, faults and dissent,
   changes and retests, remaining limitations and each decision. Record functional readiness
   and creative acceptance separately. The coordinator must justify the overall decision.
   Missing applicable evidence, unresolved rejection or an unmet promise keeps work open.
   Recheck affected judgments after integration or further changes. Respect merge authority.
7. **Keep ownership.** Work through recoverable blockers and continue other objectives.
   Escalate only genuine owner decisions, missing authority or material blockers after
   trying available routes. State what remains open and preserve a restart point. Return
   polished evidence by default. Never use the owner as routine tester or first critic.

Apply the same reasoning to internal changes. For documentation, have a fresh reader
follow the actual entry points and resolve a realistic decision. Record why other checks
do not apply. Keep status reports about work separate from this standing mandate.

## 1. Get your bearings (about ten minutes of reading)

1. [README.md](README.md): the map of this index.
2. [intent.md](intent.md): what the owner wants. Their words outrank every other document.
3. [streams.md](streams.md) for outcomes in progress and outstanding decisions.
4. [roadmap.md](roadmap.md): what comes next, and what must not be started without the owner.
5. The subject page for whatever the owner has just asked about. Only then act.

When two documents disagree, the order of trust is: the owner's latest message, then
[intent.md](intent.md), then [streams.md](streams.md), then the subject pages, then the design
documents, then older logs. [documents.md](documents.md) lists the documents that are stale and
owed a clean-up; when one misleads you, fix the document, not only your reading of it.

## 2. Scope and authority

State the applicable owner intent in the brief, with its scope. Keep changes focused while fully delivering that
intent. Make and explain creative decisions. Respect explicit holds and owner-reserved
choices. Inspect all material before handing it off. See [operations](operations.md).

## 3. Who does the work

Coordinate work across subjects. Assign leads to steer and workers to build, explore
and verify on progressively smaller models where available. Use the owner's latest
staffing direction in [intent.md](intent.md) §7. Keep independent review intact.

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

- Follow [the scope rules](MAINTAINING.md#scope-every-note). Record lasting owner direction
  in [intent.md](intent.md) or its linked subject page in the same turn. Replace superseded advice.
- **Preserve progress as it lands.** Each agent commits and pushes small, coherent
  changes with their checks and updated direction. A worker without a branch gives
  the patch and evidence to its lead immediately. The coordinator reviews and merges
  accepted slices into the shared working branch frequently. Verify the remote tip.
  Keep outstanding checks and the last tested revision in the Index before a handoff.
  Promote to main only after the combined result passes the required review.
  In the promoting commit, correct the first lines of [outcomes](streams.md) and the
  [branch list](branches.md): where the newest work is, and which branches still hold work.
- A stream starting, pausing, merging or finishing changes [streams.md](streams.md) in that commit.
- Anything built or found goes on its subject page. Anything agreed for later goes on
  [roadmap.md](roadmap.md).
- **Two threads that disagree will collide in git on the same lines of this index. That collision
  is the point.** Do not resolve it by keeping both lines or by taking "theirs": work out which
  statement is true now (ask the owner if it is a matter of intent), write that one line, and say
  in your report that the two threads had diverged and how you settled it.

## 6. Limits that have cost time before

- One build at a time per machine; a build over ten minutes is reported.
- **Hold the engine seat when nobody does, and say so.** It owns the check times
  ([code-health.md](code-health.md#operational-efficiency)). Nobody waits on a build or a test instead of working; a
  check over its target is reported the same turn, like a build over ten minutes.
- A permission check that refuses an action is not worked around; tell the owner.
- Require owner authorization, including standing authorization already given, the sign-off above and the checks in
  [operations.md](operations.md).

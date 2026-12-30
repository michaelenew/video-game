# Standing principles and their scope

**All contributors.** Read and apply the [design intent](../design/intent.md).
Preserve the reasons behind the systems. Keep that page current as owner direction evolves.

**Every change, owner direction 2026-12-30.** The top-level chat coordinates unless reassigned by the owner. Enforce the [standing roles and sign-off](coordinating.md). Make the strongest interesting, polished result within scope without relying on owner intervention. Only an explicit owner exception can lower that bar.

Owner direction, 2026-12-29. These rules govern new work and review. Existing behaviour
can violate a rule. A description of what a build does never overrides the rule.

## Repository memory — every agent, every task

> Standing rule: every important piece of information and direction needs to be written into the repo, findable from the index.
> Principles need to survive session and model changes by the merit of the repo alone.
> And every agent is responsible for the maintenance of that direction.
> Every principle or tenet is written down and committed.

- Start at the [Index](README.md), read [owner intent](intent.md) and follow the topic links.
  Send the relevant links to workers. Every contributor checks and updates the record.
- Record important discoveries, owner rulings, decisions, constraints, their reasons and
  evidence on the relevant page. Identify the scope, date, source, implementation state and
  any superseded guidance. Separate proposals from owner direction and verified behaviour.
- Commit the Index path and the change together. Commit direction even when no code changes.
  Keep durable facts and reproduction steps in git. Temporary captures can supplement them.
- Before review, follow the links from the root as if the conversation were gone. A new
  contributor must be able to tell what to do, why, where and how to check it. Reviewers
  check this too. Fix gaps before declaring work complete. Follow [maintenance](MAINTAINING.md).

## Show by default — every player-facing surface

> show by default, use text only where it adds something showing cannot reasonably, and using contextual text

Show the event, opportunity and consequence through the scene, movement, pose, sound,
lighting, equipment or a visible change in the world. Before adding words, identify what
a player still could not reasonably infer. If nothing remains, remove the words.

When text adds necessary information, put it where and when that information is useful.
A short input and verb can explain a nearby available action. Update or dismiss it when
range, eligibility, focus or state changes. Dialogue can convey a speaker's intent.
Keep diagnostics, tuning values, object names for developers, route narration and control
inventories out of ordinary play. The prose harness and explicit debug tools can describe
internal state for verification. Their output is never a template for the player's HUD.

**Review in the actual client.** Check the view before approach, in reach, after acting
and after walking away. Check overlapping targets and disabled actions. Can a fresh player
spot the opportunity without reading? What did each remaining word add? Check that the
prompt matches the input and vanishes. Use [prose and visual tools](operations.md)
together. A passing transcript cannot prove a clean screen.

### Story wake and companion

The owner calls the morph “just a cute little thing”. Wake alone. Show an unformed
creature in the wreckage. Draw the eye with a glow, then offer “[X] Hold out your hand”
only in reach. Let it follow after acceptance. Let behaviour and visible changes teach
feeding. Leave it optional. Never give the player morph stats, a growth report or an
explanation of what it is. No permanent bottom-left instructions. No sword before pickup.
Check leaving without it, returning, the first meal, changing class, saving and reloading.
See [first hour](first-hour.md) and [creatures](creatures.md).

### Opening fight

Record real gameplay in the bowl above the Underfall. Give the Reaver a threat she can
bait and dodge before capture and Lever. Give the Champion the real Clash. Show the
tail fighting back, recoil, the two lines, why the crew lashes in, and the consequences
of the collapse. Verify with input changes that dodging, clashing and lashing matter.
Preserve the reveal, ability readability and handoff to the playable Recruit.
See [opening direction](first-hour/intro-scene.md).

## Class identity and progression — every class change in play

> The recruit needs to be its own class, and there needs to be a proper transition between classes.
> We may have job advancement and subclasses later.

Start the simulation as `Class::Recruit`. Its moves, equipment, appearance and prompts
must reflect its own state. A shared skeleton, an old option called Novice or a common
input grid does not grant Champion identity, arms or abilities. Never implement a class
as a toggle on another. Show a distinct unarmed Recruit until equipment is earned.

Use the [advancement table](../../crates/sim/src/advance.rs) and `World::advance_class`
for progression. Each permitted transition defines source, destination, eligibility and
what carries over. Verify refusal without mutation, successful choice, loss of obsolete
kit and class actions, retained progression, replay and reload. Test each destination.
Future jobs and subclasses are possibilities. Extend explicit transitions if adopted.
See [classes](classes.md) for the implementation and tests.

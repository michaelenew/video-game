---
status: intent — the owner's, in the owner's words where possible
recorded: 2026-10-17
revised: 2026-12-30
---

# Design intent — what the game is for

**Required reading for everyone building or reviewing the game.** Start here when a
rule cannot settle a choice. The [Index](../context/README.md) leads to the systems,
current evidence and [owner decisions](../context/intent.md). A build describes what
exists today. This page describes what we want players to love.

The owner calls this a “you must love this idea” project. Take the initiative and
exercise the judgment of a small team making a game it wants to play. Understand why
the parts belong together. Pursue the most compelling version you can, challenge weak
work and cut distractions. Care includes restraint. Adding every attractive feature
from every influence would bury the game.

**How this evolves.** The owner’s 2026-12-30 direction expands the founding intent
of 2026-10-17. When that direction evolves, date the change here, explain which
decision it changes and reconcile the affected guidance through the Index. Keep
experiments, local assessments and unresolved design proposals on their subject
pages. Preserve the distinction between owner direction and our interpretations.

## 1 · The game in one sentence

**Taking powerful tools to overcome challenges greater than those tools.**

Three appeals, each borrowed from a different kind of game:

| | Like | What it means here |
| --- | --- | --- |
| **The draw** | A soulslike (Dark Souls, Elden Ring) | Real challenges, overcome, are the reward in themselves. Nothing has to be handed out for winning to feel like winning. |
| **The mastery arc** | A fighting game | Getting better is learning your character: its frames, its options, its matchups. The ceiling is the player, not the character sheet. |
| **The look and feel** | A high-level MMO fight | Spectacle. The character feels *powerful* — big effects, big movement, a kit that reads as strong. |

The tension between the second and third rows is the point: the tools are
strong, and the challenges are stronger still.

**No waste** (the owner, 2026-12-23): *"No redundant moves, no 'bigger is
different because it's bigger'. Differences in kind are how we express
differences in scale and advancement."* A new move, ability or stage earns its
place by doing something no other one does. A later thing is not the earlier
thing with larger numbers; it is a different kind of thing.

## 2 · Monster fights: soulslike

**Fair, but tough. Winning is a legitimate accomplishment**, reached with
dedication, skill, and sometimes cleverness.

What that already means in the design, and should keep meaning:

- *Fair* is the [bestiary](bestiary.md)'s contract — every threat telegraphed,
  every opening real, the harness measuring the reactable share. A loss should
  read as the player's, never the creature's cheat.
- *Tough* is a fight you do not win the first time and can see yourself winning.
- *Cleverness* is a second road to the same win: a use of the arena, a class
  interaction, an approach the creature was not built to expect. A clever win
  is a legitimate one, not an exploit to patch — unless it removes the fight.

## 3 · Mobility: a fighting game's fairness, and danger that feels larger than it is

Mobility challenges — the [jump courses](courses.md), the climbs, getting from
one place to another — are like fighting games: **fair, but always feeling more
dangerous than they actually are.**

**The failure this exists to prevent is a rage game.** A rage game (*Getting
Over It*, *Jump King*) makes a single mistake cost a long stretch of progress.
That is not the intent. Two rules keep it from happening:

1. **Mobility as a true challenge has measured loss.** A miss costs a little,
   and you can see how little before you try. The courses' checkpoints already
   work this way: a fall stands you on the last one, a short way back.
2. **Mobility with a major loss has to feel tougher than it really is.** Where
   a fall really does cost a lot, the margins are wider than they look — the
   gap reads long and is generously short, the ledge looks thin and is not.
   The fear is the experience; the punishment is rare.

**When mobility is a gate** — something that stands between the player and an
accomplishment or the next part of the world — the difficulty should mostly
come from *outside* the movement itself:

- a fight during or after the section;
- a time trial;
- or **short** sections of true, unforgiving peril. Short is the operative word.

## 4 · A character worth cultivating

Think of caring for a Chao in Sonic Adventure 2 Battle, growing a character in
Dark Souls or MapleStory, and especially living with a build in Ragnarok Online.
We want a player to look ahead for many hours, make choices they care about and
get better at using the character they made. Quickly completing a weapon bar,
as in the owner's experience of Guild Wars 2, would exhaust that anticipation.

**In the moment, the three clicks are the class.** Replace the basic attack with
a small, complete set of actions whose uses change with the situation. A mage
should want to use that core throughout a fight. A physical fighter should have
reasons to choose different sequences, timings and approaches. If one class
abandons its clicks and another repeats one string between cooldowns, we have
recreated the weakness of Ragnarok's basic attack.

Aim for the first-principles quality of chess. Give a beginner the basic controls
and, with enough insight and execution, they should be able to reason their way
past any adversary. Smash Bros., Dark Souls and Monster Hunter show how deep the
field can be. Keep luck from obscuring responsibility. Let players understand what
they could try differently, without having to memorize a table of commands or a
prescribed counter for each enemy. Deep mastery should be worth pursuing for its
own sake, long after the world runs out of new opponents.

**Across a fight, make strategy visible.** Imagine an ice wall dividing a pack,
buying a friend time, or accidentally cutting off the party's escape. Where it
stands and when it goes up can matter more than another damaging hit. This is
what the owner values in Ragnarok over fights that resolve mostly through damage
math. Make positioning, denial, utility, speed and damage compete for the player's
attention. The wall illustrates a choice. It does not prescribe a spell list.

**Across many hours, unlock new possibilities.** This is the long-term design.
The [current first job](../context/intent/first-job.md) grants only the core class.
The owner will decide when to introduce the ability layer.
The three clicks are tightly
interdependent. A small change to timing, reach or recovery can change the whole
class and its matchups. Protect that balance. Give the class a complete identity
before unlocks, then layer on [abilities](exploration/0041_the_ability_layer.md)
one at a time. Costs such as mana and cooldowns can buy room for a wider scale,
a different tactic and a more spectacular commitment than a repeatable exchange
could fairly sustain. Preserve useful choices while powers are available and
while they recover. Ask what a player can now do that they could not do yesterday.

The immediate reward is outplaying a threat. Over several encounters the player
finds combinations, learns matchups and shapes a build. Over many hours their
repertoire changes in kind. This is where we want more growth than Smash or
Monster Hunter offer, and more scope for mastery than Ragnarok offers. Resist
turning the whole future kit into a beginner's homework.

[Advancement](exploration/0039_class_advancement.md) is a real transition from
Recruit to a class. Further jobs and subclasses remain possible. The 2026-12-20
ability direction supersedes earlier proposals to put weapon progression on the
clicks. Equipment can gate or strengthen abilities. Bound numerical advantage so
grinding cannot bypass a test of skill. Specific unlock pacing and costs need play.

## 5 · Cinema that belongs to play

Bring the expressive class fantasy of Ragnarok and MapleStory into play itself.
Watch an encounter without labels. Can you tell who committed, what they changed
in the world, who took advantage and why it mattered? A great moment might be a
perfectly timed small movement. A rare ability might shatter the landscape. Give
each enough anticipation, consequence and recovery to feel fair. When every power
reads as a glowing ground circle, the spectacle has lost both identity and tactical
information. Show the action and what it does. Keep the opponent's answer readable.

**Movement belongs to the whole character.** A hunter capable of killing an ancient
horror should be able to hop a stair rail. Carry the freedom and ingenuity of a
platformer into the world and into combat. Ask what a high-level adventurer could
reach, cross or escape using the same physical vocabulary. Let players take a
route because they saw it and thought it might work. When a route fails, make the
physical reason intelligible. Preserve the danger and recoverability in §3.

## 6 · A world worth crossing

Give the player a life as a hunter in a conflict between humans and monsters,
in the spirit of The Sea Beast. The story offers a strong reason to take on a
challenge. Guide players until they see something they would rather investigate,
then let them go. Keep the thread available when they return. Plot details and
endings can evolve within that purpose.

Keep [challenge and fellowship](../context/intent/feel-and-fun.md) together.
Freedom to choose a destination can coexist with a demanding approach. A view
earned through a hard climb can mean more because of what it took to get there.

Early players climbed simply to find out what was above them. Build on that
impulse. A ridge can promise a view, then reveal a plausible ecology that changes
how the valley below makes sense. A beautiful sight can repay the climb. An
animal doing something unexpected can be worth following even when it drops
nothing and advances no quest. Watch where players linger, detour and return.

Use creature and terrain generators to make this scale possible. Improve the
generators when their ordinary output falls short. They must support distinctive
places and fights we compose deliberately **and** places nobody has individually
curated. Inspect ordinary samples for beauty, coherence and opportunities to play.
A technically traversable expanse can still be a tedious journey.

## 7 · A reason to keep mastering the character

Build for coordinated hunts against monsters and for high-skill competition
between players. Protect rollback, reproducible interactions and readable timing
under real network conditions. In a group, look for choices that change a friend's
options. The world eventually runs out of harder tests. Repeating a hunt better
or taking on a harder run can sustain mastery. Human opposition offers another
source of invention and counterplay. Bring the player's build knowledge and
creativity with them. Preserve fair competition and the established open
loadout fixed for a versus match. Investment should show in how people play.

## 8 · How to judge a change

Choose the tension that matters here. What did we make worth doing, and what
could it cost another part of the experience? A shortcut can reward exploration
while erasing a good fight. An impressive effect can hide the very opening a
player earned. Compare what people actually try before and after. Keep evidence
that contradicts the design. See [review responsibilities](../context/coordinating.md)
and [varying player affinities](../context/operations/affinities.md).

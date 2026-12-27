# The combat kernel and the classes, 2026-09-09 to 11-08

Back to [history](../history.md). What each kit is **today** is on [classes/kits](../classes/kits.md);
this page is the sequence, so a reader can tell which layer of a kit document is old.

## The founding decisions (09-09 to 09-11)

- The 2016-2019 notes were exported to [docs/archive](../../archive/README.md) and design restarted:
  [combat-kernel](../../design/combat-kernel.md) (no cooldowns, Smash-like commitment),
  [defense](../../design/defense.md) (universal dodge, shield block and parry),
  [ability-spec](../../design/ability-spec.md) (the class mechanic is the resource).
- Progression and equipment were **parked** until the classes exist ([parked](../../design/parked.md)): player
  skill is the progression; vertical power is corrosive; versus and gear do not mix.
- The Gatekeeper was retired for having no identity and an unworkable control scheme; the Bulwark replaced it
  ([gatekeeper-retirement](../../design/gatekeeper-retirement.md)). Statera was renamed Dual mage (09-10),
  Bellator renamed Champion (09-11).
- 09-10 and 09-11 built the float-free sim, rollback, the 3D prototype, the Oven (live tuning) and a generated help list.

## Rules settled by play (09-11 to 09-18)

- **Controls:** space always jumps and shift dodges (09-11); shift is one verb (09-16).
- **Camera and aim:** several camera models in two days ended in an orbit, with aim traced from the eye and
  **one aiming model nothing else may duplicate** (09-12; [aiming](../../design/aiming.md)). The aim ray goes
  through bodies (09-13).
- **Repeat lockout** (09-14): the one limiter, answering cheapest-move spam without being a cooldown.
- **Frame budgets** and no allocation (09-13); browser build on GitHub Pages (09-14).
- **Tried and undone:** the structure jump cut and the double structure jump's deletion, both reverted within a
  day (09-17, 09-18); a landing bonus, not built (09-13). Entries in [feel-log](../../design/feel-log.md).

## Second kits and a bot (09-23 to 10-02)

- 09-23: Blood mage v1 (grey health, essence pools), Dual mage two bars and wings, Reaver v2 (the shadow marks,
  hits cash), Bulwark v2 (the shield stores what it blocks).
- 09-26: sparring bot with late eyes; weight (impact freeze, knockback).
- 09-29, 09-30: the control budget counted ([0001](../../design/exploration/0001_control_budget.md)); Elementalist v2.
- 10-02: aim never treats the Elementalist's stones as ground.

## "Three clicks" and rework from play (10-09 to 10-21)

The first playtest led to one blueprint: **the button is the class's identity, the row is the situation**
([0007](../../design/exploration/0007_core_kits.md)). Each class was rebuilt, several more than once.

| Class | Versions, oldest to current | Why it changed |
| --- | --- | --- |
| Champion | three weapons (09-12), three-hit chain (09-14), momentum, Beat and Hold (10-12), one golden weapon (10-13) | Its reward sat at hit three, which almost never landed ([0015](../../design/exploration/0015_champion_momentum_and_the_charge.md)). |
| Elementalist | v1, v2 charges (09-30), three clicks (10-09), quality-of-life passes (10-18, 10-21) | Owner's direction after play ([0008](../../design/exploration/0008_elementalist_on_three_clicks.md)). |
| Shadow Reaver | v2 (09-23), three clicks (10-09), dual blades (10-10), marks and throws (10-12) | [0011](../../design/exploration/0011_shadow_reaver_on_three_clicks.md) is superseded by 0013, then [0014](../../design/exploration/0014_shadow_reaver_marks_and_throws.md); the shadow's leash is gone. |
| Blood mage | rebuild (09-12), v1 pools (09-23), three clicks (10-09), blaster (10-12), thralls and the Well (10-13), territory (10-18), the world bleeds (11-04 to 11-07) | 0009 was judged short and awkward; the blaster's snowball fed itself; territory was the owner's next direction. |
| Dual mage | one meter, two bars (09-23), every move a spell (10-09), spellbook (10-12), wing autos (10-13), razor edge (11-04 to 11-08) | Bars felt like a chore; her magic is now aimed at her and she dodges it onto them ([0037](../../design/exploration/0037_dual_mage_the_razor_edge.md)). |
| Bulwark | full kit (09-10), v2 (09-23), three clicks (10-10), then set aside (10-20, 10-21) | Least developed, poor movement. |

Superseded as a layer: [dual-mage-v2](../../design/dual-mage-v2.md), [shadow-reaver-v2](../../design/shadow-reaver-v2.md),
[blood-mage.md](../../design/blood-mage.md). Kit documents are layered newest first: read the top.

## Later, still about combat

- 12-20 ability layer ([0041](../../design/exploration/0041_the_ability_layer.md)); 12-22 concepts, with the
  owner's correction that late abilities mean big ([0042](../../design/exploration/0042_ability_concepts/README.md)).
- 12-23 the owner's problem, combat feels one-dimensional ("too Minecraft-y"):
  [0043](../../design/exploration/0043_the_minecraft_problem.md). Recorded there as untested.
- 12-26 one ability per class built for the intro fight, on no player button.

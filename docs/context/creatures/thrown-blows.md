# Thrown blows: every blow against every small kind

Measured 2027-01-02 on `claude/combat-recovery` (not committed when written), `BredThrownToughness` 2.2.
Rule and layout: [small animals are thrown](knockdown-by-kind.md#small-animals-are-thrown). Regenerate: `cargo run --release -p hunt --example thrown_by_kind` (`MATRIX`).

Score = `max(knockback, launch) x hitstun / 30` (m/s). A kind is thrown when the score reaches its threshold (held half a second).
Columns: vermin (1 9 10 11 12 16 27, threshold 2.00), then 18 (4.51), 21 (5.53), 22 (5.84), 13 (7.38), 17 (7.67), 6 (8.99), 20 (9.84), 30 (13.45).
Cell: `T` thrown, `.` not. Light = a class's ordinary click, its combo links and air strokes; heavy = a charged, finishing or ability blow. (A blow that grabs, or pushes nobody, is not a row.)

| Blow | Score | Vermin | 18 | 21 | 22 | 13 | 17 | 6 | 20 | 30 |
|---|---|---|---|---|---|---|---|---|---|---|
| Recruit bare hands / Champion Sword, Backcut | 1.40 | . | . | . | . | . | . | . | . | . |
| Rush slash, Sweep, Rend, autos, Cinder spray | 0.7 to 1.5 | . | . | . | . | . | . | . | . | . |
| Air sword (Recruit and Champion), Descent, Lance | 2.00 to 2.27 | T | . | . | . | . | . | . | . | . |
| Air spear | 2.33 | T | . | . | . | . | . | . | . | . |
| Air bolt, Reaped thorns | 2.40 | T | . | . | . | . | . | . | . | . |
| Bulwark Bash, Rebound | 2.61 | T | . | . | . | . | . | . | . | . |
| Reave (Reaver click 0) | 3.20 | T | . | . | . | . | . | . | . | . |
| **Spear thrust** (Recruit, Champion), Rising reap | 3.60 | T | . | . | . | . | . | . | . | . |
| Fire fountain | 4.00 | T | . | . | . | . | . | . | . | . |
| Rising rend (Blood mage air) | 4.20 | T | . | . | . | . | . | . | . | . |
| Upcut (3rd link sword), Guillotine | 4.40 | T | . | . | . | . | . | . | . | . |
| Unload, Annihilation | 4.80 | T | T | . | . | . | . | . | . | . |
| Pole drive, Lever | 5.13 to 5.33 | T | T | . | . | . | . | . | . | . |
| Landfall | 5.60 | T | T | T | . | . | . | . | . | . |
| Rush sweep | 6.07 | T | T | T | T | . | . | . | . | . |
| Black spike, Rising spike, Champion Air hammer | 7.80 | T | T | T | T | T | T | . | . | . |
| Skewer (2nd link spear) | 7.93 | T | T | T | T | T | T | . | . | . |
| **Maul / Champion hammer** | 8.67 | T | T | T | T | T | T | . | . | . |
| Uproot (2nd link maul) | 9.60 | T | T | T | T | T | T | T | . | . |
| Crescent, Shockwave, Fissure, Rising cut, Smite, Plunge, Twin lance, Battering ram | 10.2 to 11.2 | T | T | T | T | T | T | T | . | . |
| Earthbreaker | 12.67 | T | T | T | T | T | T | T | T | . |
| Bear, Meteor, Whirl, Gale, Fire pillar, Cataclysm, Repel, Gallows, Sentence, Slam, Judgement | 15 to 33 | T | T | T | T | T | T | T | T | T |

(Air hammer has a launch of -20: its impulse is the knockback 9.0. Kind 30 is thrown only from 13.45: Whirl, Bear, Meteor, Fire pillar and up.)

## Free blows: what a throw buys

Measured 2027-01-02 with `cargo run --release -p hunt --example thrown_free_blows` (attacker 2 m off, standing, same blow repeating).

- **Struck while down**: full damage. `damage_at` has nothing for `act == 4`: no guard, no multiplier (the first quarry's `FirstGuardShare` is for `FIRST_HUNT` only), `creature_worth(class, damage)` as for any bred creature. It can be hit in Air, Floor and Rise (its balls are where it is, `bred_swung_at`).
- **It is not re-thrown** (`Pool::throw` returns false for `act == THROWN`), so no loop. A blow while down does **not** extend or reset the lying window: the phases count down in `tumble`, which reads nothing of health or hits. It can be killed lying; the flinch cannot touch it.
- **Down time** (Air + Floor + Rise): kind 22 hammer 67 frames (27 + 26 + 14), Black spike 63, Fire pillar 86; kind 17 hammer 57; kind 13 55; kind 18 66; kind 21 63. The rise is 14 frames for all.
- **Frames from one blow to the next** (startup + active + recovery): Recruit spear 27, Champion sword 18, Champion hammer 50.
  Free blows that fall inside the down time, if they can reach: spear 2 (3 on a Fire pillar throw), sword 3 (4), hammer 1.
- **But it is flung away**: the hammer throw lands 2 to 3 m beyond where it stood (10 m for the Fire pillar, 0 for the Black spike, which lifts straight up), so an attacker 2 m off must step in; the
  realistic count is **one** free blow for the hammer, one or two for a spear that walks after it, and the sword does not throw anything fighting to start with.
- **More than two?** Only a sword or spear that runs after the animal (timing-wise 3 to 4), and only for blows that do not throw. If that should shrink, the smallest change is a dedicated knob on the *lying* window of a bred animal (the fighter's `ImpactProne` also moves the fighters), not built here.

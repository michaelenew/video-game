# A heavy blow should change the next decision

Owner direction, 2026-12-31. Applies to physical combat in hunts and
between players. Read with [fight feel](fight-feel.md), the
[combat kernel](../../design/combat-kernel.md) and the existing
[velocity and weight rules](../../design/stun.md).

A heavy blow should send a fighter off balance, carry them through the air
and put them on the ground. Give the attacker time to see the result,
decide whether to close the distance and commit to a punish. Leave the
defender a consequential decision. Draw on the deliberate punish timing
of Dark Souls and the freedom to recover in flight in Smash. Teach with
ordinary movement controls and the body on screen. The defender should
be able to tell when they can act again.

- Keep the rhythm of light exchanges. Reserve a fall for a blow with
  weight behind it. Hit sizes can span orders of magnitude. Keep launch
  distance and lost control playable even at the extremes. A small poke
  should still read as a poke late in a duel.
- Let heavier armour mitigate the reaction. A hunter who equips it should
  feel the difference in footing as well as in damage taken.
- Let the strength of the impact decide when a fighter can recover in
  midair and whether there is time to do so before landing. A strong enough
  hit should force a fall. Coming down prone should leave choices, including
  jumping and rolling away. Let waiting produce a natural return to play.
- Protect the three-click game. Use movement the player already knows,
  preserve a successful guard, parry or dodge and keep the layer of
  unlockable [abilities](first-job.md) withheld.

## Review the exchange at 60 Hz

Compare the same hit with no input, an early press, a deliberate air
recovery, a prone roll and a jump. Check when the attacker can reach
the landing point and which answer an early or late follow-up catches.
Compare another weight of armour and a lighter move on the same target.
Look for a visible wind-up, contact on the body, flight, settling and
weight transfer back into play. Reject a standing slide, input that
escapes the contact freeze, a free repeat launch that denies every
answer, or a camera that hides the next warning. Check a ledge, a wall
and water as well as flat ground. Record which of these actually ran.

### Repeat the first hunt's charge

Use the [Harrowgate exchange](../../../crates/hunt/examples/harrow_exchange.rs)
from the repository root. Save the control run, then change only the key
and its delay. Each tape gets played back and checked before it is saved.

```sh
./scripts/cargo.sh run --release -p hunt --example harrow_exchange -- --answer wait 0 Champion late 1 /tmp/wait.replay
```

The Champion takes the ordinary road after the grant. The late approach
keeps running through the warning. After the first damaging quarry contact,
keep tracking the animal and release movement. Replace `wait 0` with
`jump N` for one Space press or `roll N` for Shift and right together.
Zero means the very next input after contact. The trace is the world
**after** each step, so a window first visible at frame F after a hit at
frame H accepts an input at delay F − H. Its effect appears on frame F + 1.
Inspect `recovery`, `action`, height, vertical velocity, feet and hit freeze.
Use the time series to choose inputs. A landing on a slope and a landing
on flat ground can leave different opportunities.

The [Ridgeback comparison](../../design/feel-log.md#heavy-hits-and-the-first-fall)
records the first changed frame in each pinned hunt.

## State on `claude/combat-recovery` (2027-01-02)

Repeat launch: a fighter off a fall is *wary* until grounded and free; a blow then wounds but cannot floor them again. Measured by `crates/sim/tests/recovery_decisions.rs`; numbers in the [feel log](../../design/feel-log.md). Open: film, hunter numbers, ledge/wall/water.
Camera and window cue: `view/src/cue.rs`, `view/src/camera.rs` (floored), `game/src/recovery_cue.rs`; terrain and light-poke tests: `sim/tests/recovery_terrain.rs`. Blind review and what is mended: the [feel log](../../design/feel-log.md).

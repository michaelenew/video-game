# The pasture, the hunt and the crossings at 199d40d4e

The [combat standard](../intent/fight-feel.md) asks for fights worth
playing again. The owner's reference for the Recruit was the first
Underfall fight. A hunter in their first job should win by reading and
outmanoeuvring an animal whose behaviour makes sense in its home.

## What changed a decision

At [Harrowgate](../first-hour/pasture.md) a climb pays in a view of
feeding animals. Take the high line or the road. Practice and turning
back are real choices. Take the same three cuts on the near side in
[the two approaches](exchange.md#seeing-the-charge-from-the-side).
Moving before the horns come through earns 44 in the opening. Standing
in their way costs 350 and leaves time for 19. Keep the warning, the
step and the return to reach together in the film.

The gameplay reviewer originally rejected the generous escape under the
animal. At +2 and +3 metres and 9–13 ticks between presses, the Reaver
won 8/10 rushes with perfect aim, 7/10 pursuing with delayed aim. With
the kick under the returning club those results became 3/10 and 3/10.
The crouch and dipping forequarters start the warning. The leg can
still be partly occluded. The shin hits the recovering Champion at
1651 in the centre rush. The reviewer could see it move out and accepted
the change. Keep the [independent trials](hunt-review.md) alongside it.

In the 19-tick centre pursuit, stop at 1656. The old upper-leg hit at
1700 is gone. Continue for 12 frames and the right sole catches the
hunter at 1710. In 67 branches through the slam there were 14 foot
contacts and 13 hits from the ground on landing. Keeping still next to
the shoulder cost nothing. Check the drop on every live tick.

## How hard is it?

Run [the exchange](exchange.md) at centre and eight metres either side.
At seed 1 all 15 deliberate and all 15 counter attempts won. The
centre runs took these times at 60 ticks per second.

| Job | Deliberate | Waiting to counter | Damage in openings on counter / 379 |
| --- | ---: | ---: | ---: |
| Champion | 36.4 s | 30.2 s | 275 |
| Shadow Reaver | 31.0 s | 30.1 s | 353 |
| Elementalist | 19.8 s | 30.2 s | 333 |
| Blood Mage | 24.3 s | 33.0 s | 313 |
| Dual Mage | 28.1 s | 69.3 s | 342 |

Stepping without a dodge won 11/15. The beginner policy lost all 15.
Holding range with pillars lost all three. Direct rush won 2/15,
both Reavers surviving with 128 health. The two melee jobs won 7/32
rushes from eight starting lines at intervals of 14 and 19.
There is still room for an aggressive player to win on a good line.
These numbers measure repeatable decisions. They cannot tell us the
human win rate or prove every combination of opponents is escapable.

A weak spot remains. At +4 m the Blood Mage can keep pressing every
13–16 frames beside the ribs. At 14, sustaining through five kicks
leaves 124 HP. All five stamps miss. The same answers to a repeated
bait are legitimate, but this looks mechanical when the hunter hardly
moves. In separate experiments a forward step gave room to miss every
sweep. An extra close kick could repeat three times. Keep the escape and
sustain over either change. Revisit separation on contact if that
position becomes a preferred way to hunt.

## Fresh visits

The [observed rig](../operations/observed.md) matched 168, 168 and
300 exchanges from three independent walks. All started on the camp road
with ordinary jumps and used the prose and quick pictures. No one was
briefed about the hunt. The host could not enforce isolation. These walks
cannot establish how it feels to aim in real time or how clear the
native pictures are. The clock below counts simulated frames.

- The Blood Mage dodged at 10565, tried four spikes, missed and
  withdrew after being hurt in the next exchange. They explored beyond
  the lookout, returned to camp and used an upward scythe stroke to
  reach a quill at 35314. They wanted another outing for the companion,
  rather than another go at this animal. At 10748 the tool gave a
  misleading account of where the first 184 health went. Exclude that
  account from evidence of incoming damage.
- The Reaver watched the herd before trying to sneak up. A charge
  took 245 through a ward by 12317. The hunter dodged the next pass at
  12940, jumped a stamp and plunged at 13686, killed at 14143 and got
  the notch at 15569. They wanted another hunt for the experience of
  seeing the charge sail past after getting hit the first time.
- The Elementalist watched the animals for 14 seconds. They stepped
  clear of a charge at 16188, lost 350 trying to jump the next, dodged
  the quills, backed out of the club at 17520 and finished with fire
  pillar at 18077. They handed in at 19116. The fight felt worth
  the trip. They wanted a trail to another animal.

All three tested the closed gate. Practice targets were difficult to
read when the response to the wrong move resembled a miss. The player
could spend a long time trying to climb a bank. Carry those findings
into [camp design](../first-hour/pasture.md). Keep training optional.
An obvious next trail remains a question for the wider world.

## Coverage

- D2–D6, L1, L2, L3, L10 and L11. Design, world, staging and controls
  review covered approaching from camp, sight lines, the high route,
  retreat, training and collection. The owner asked the team to iterate
  through review before returning the fights for judgment (D1).
- M1, M3, M4 and M6. The gameplay, sound and look reviews used the same
  animals in prose, input comparisons, player-camera replays and close
  views. The [listening checks](../look-and-sound/hunt-listening.md)
  use events from the replays. Audio was rendered offline. The host
  has no playback device. A new class kit was outside this change (D7).
- Engineering checked both loaded and continuous Story runs with all
  five jobs. Each reproduced the state at camp arrival, victory, plate
  and notch, and replayed from the beginning. The Reaver skipped training.
  The other four took a lesson.

## Decision on the crossing

The independent look reviewer returned the original cuts. The small
spitter and the guard seemed to be one threat. The stamp appeared to
land beside the player. A second reviewer read the revised sequences
before seeing the notes and located both the raised hoof and the small
animal by the wheel. See [the paired tapes](../places/underfall-exchange.md).
The guard lifts before the drop at 4212. The first wet bead can still
be easy to miss, and the guard sometimes hides the spear tip up close.

I accept the revised encounters. The Reaver and Elementalist learned
different answers after a hit and wanted to hunt again. The first
warning at the ford is no longer the last decision. Stepping once
then standing cost 244 health. Circling again cost none. At the den
clearing the spitter first cost 20 on that encounter and nothing on
the guard. Rushing the pair cost 440. On the far shore, 170 fell to
29 on stepping off line. Each choice has an observable cause, a
payoff and a different next attempt. Keep the limits above beside the
numbers. The new floor footage comes from recorded inputs. Fresh
players reviewed the camp and hunt. We have no new isolated floor walks.

## Correcting the observation tool

Replaying the Blood Mage's exact commands with `play --hands` after
the [cost correction](../../../crates/play/tests/fight_words.rs) reaches
10748 with the same position, 816 health and a spike spray warning at
43/44. Black spike spent 50, 47, 45 and 42 health at offsets 4, 50, 96
and 142. No incoming hit. The earlier observer had no way to tell this.
Use [the tool notes](../../world/playbook/tools/play.md) when comparing
replies. This changes the harness only. A same-frame heal can still
mask part of a hit. A floor hazard that brings a Dual Mage down to one
health on a burn tick may shift one point between the two totals.


Find the game window recorder and the lake reflection check in the
[command manual](../../../crates/manual/src/lib.rs). Compare the controls
printed by a fresh manual and the browser panel with the second set of
keys in the client. An older cached version listed a fourth attack.

## Live tuning at the pasture

Under Bred creatures in the Oven, use `PastureWake` and `PastureSleep`
for the approach and retreat. Keep the herd awake over the crest and
asleep at practice. `GrazerLaneCentre` sets the half width of the line
on which either direction avoids the horns. There, a grazer turns
towards the nearer side. Outside it the animal stays on its own side.

Watch the third cut in the comparison when changing `FirstSag` and
`FirstGather`. Eleven frames down and seven up let the hunter see that
the opening is still there. The [recovery test](../../../crates/sim/tests/oven.rs)
varies those times on the same fixed-point pose that drives head contact.
The damage window is independent. On the last recovery frame the animal
must be ready to defend again.

## Pursuit and clearance recheck at 1584de542

Misses no longer refresh the chase. Of the 75 [approach
trials](hunt-review.md) across three lines, just one exchange changed.
On the Dual Mage counter at +8 m the same stamp took 136 at +778.
After the slam at +2675 the quarry bit at +2875. Previously a second
slam took 231 more. Both runs ended in a kill. Win counts stood.
All five jobs replayed from the wreck through the notch with matched
reloads. For the ten recorded comparisons the inputs and rendered
sound were identical. State checksums can change when a missed blow
stops buying pursuit time even if the next move is the same.

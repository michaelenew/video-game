# The guided route to a first kill

A timing baseline at `1fef620b1`. This starts at the Recruit's wake. The pilot knows the route, has practiced the first lesson and reacts to observed enemy movement after a delay. It deliberately walks into attacks until it falls, then fights. The clock is simulation time at 60 ticks a second. Each saved tape matched its final checksum after a second run from the beginning.

```sh
./scripts/cargo.sh run --release -p tell -- journey champion --save story.replay
./scripts/cargo.sh run --release -p tell -- journey dual --skip-lesson --save direct.replay
```

| Observed milestone | Champion | Dual mage |
| --- | ---: | ---: |
| First step at the waterfall | 101.4 s | 101.4 s |
| Standing on the roof | 156.8 s | 156.8 s |
| Accepted a class | 162.3 s | 162.6 s |
| First lesson done and back in camp | 176.3 s | Skipped |
| First windup | 179.2 s | 165.6 s |
| Defeat | 241.7 s | 228.1 s |
| First damaging blow after returning | 245.6 s | 232.7 s |
| Victory | 295.1 s | 278.8 s |
| Openings with a hit during the retry | 11 of 17 | 9 of 10 |
| Replay length including a second after victory | 17,765 frames | 16,790 frames |

## Where the time went

The [current route](../../../context/first-hour.md) leads out by the waterfall to the relief party, then to optional training and one hunt. Most of this pilot's time went into reaching and climbing the falls. That leaves only seconds of class deliberation. The Champion spent another 14 seconds including travel, starting the sword lesson, finishing and returning. The deliberate failure alone added a minute. A practiced run reaching the kill in under five minutes gives no evidence for an hour of play. A human may linger, miss jumps, train more or feed the morph. Record those choices and ask why.

The [small hunt outline](../../first-hour/first-hunt/outline.md) gives about a minute of fighting in a three-minute excursion. Both retries landed near that fight length. Harrowgate's field takes the place of the earlier meadow. Here the first charge came 2.9 seconds after the lesson, leaving little of the planned departure, sighting and approach. The win sets a persistent in-session state and changes the HUD. The proposed recovery of a loose plate, a notch in the token and a hunter returning to acknowledge the kill are absent from this flow. Decide which payoff survives the move to camp.

## Next human check

1. Start Story. Before giving directions, ask the player what attacked, who they were and where they intend to go.
2. Record the first time they find the waterfall, choose a route, fall and recover. Note whether either movement under the bank gets their attention. Do not tell them to wait.
3. Give them time to choose a hunter. Ask what changed and where they think they could practice. Check whether they find the teacher without assuming the lesson is required.
4. At the first warning, ask what they saw and what they tried. On a loss, observe whether they can find the animal again. After the kill, ask what reward they expected and what they would do next.
5. Quit and resume. Check class, companion, kit and hunt state in the actual build. Record elapsed time and any request for help separately from voluntary exploration.

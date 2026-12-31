# Observed walks

Use this diagnostic when a host can open a terminal but cannot restrict a fresh tester to the game tool. Follow [the blind rig](../../../rig/README.md) for isolated rounds. **Never label an observed walk blind or count it toward blind sign-off.** A transcript of terminal commands cannot prove what context or tools were available, what else was read, or which returned pictures were viewed.

## Reserve and run

Build release `play` from the revision under review. Record the revision and any local differences with the results. Use an idle checkout. The reservation tool creates a slot-start directory inside `rig`. Its pins are shared across rounds even with different log directories. Keep the checkout, executable and pins fixed through collection.

From the repository root, choose a fresh output directory and an absolute executable path. For example, to test the Recruit with the optional creature at the wreck, run

```sh
export BLIND_LOGS="$(mktemp -d)"
export PLAY_BIN="$PWD/target/release/play"
python3 -B rig/walks.py ready --root "$PWD" --hands underfall "recruit morph"
```

Use the same paths for every process. This reserves three slots. Ignore the printed dispatch examples for isolated testers. Launch a fresh tester without inherited conversation for each occupied slot, using a different number from 1 to 3. Send only the terminal invocation with the paths filled in and the following transport instructions. Keep intentions, hints and other reports out of the brief.

```sh
BLIND_LOGS="..." PLAY_BIN="..." python3 -B rig/observed.py run 1
```

> Open this command in a persistent interactive terminal. Treat that terminal as your sole game tool. Follow its printed brief and start line. Send one line per command and read through the session clock. View only PNGs returned by the game. When ready to report, send `:report` and wait for the reply. If invited, enter your report starting with REPORT and citing printed frame numbers as “frame 123”. Finish with `:end` on its own line.

## Collect and judge

After each terminal closes, collect its slot from the same environment. For slot 1 run

```sh
python3 -B rig/observed.py collect 1 "$BLIND_LOGS/results"
```

Keep the raw directory with the result. Do not use the isolated transcript collector. The adapter compares the brief and pin, executable digest, server tool list, calls, replies including clocks and returned PNG hashes. It uses the existing walk ending rules and neutral reminders, checks the command minimum and matches literal frame citations against returned frames. Failed or interrupted attempts stay incomplete. Preserve failures separately and use a fresh reservation for another attempt.

Review the report against actions, positions, hidden cues and images. Separate being in range of a cue from responding to it. Check unsupported claims, skipped questions, repetitive time filling, abandonment and what the player freely tried next. Keep contradictory evidence. The prose interface can teach controls or name things the client leaves implicit. Check those discoveries again in real client play. The rig's pictures cannot settle visual quality, sound, movement feel or cinematic timing. Route findings back to the relevant roles for changes and fresh tests.

The server copies hidden telemetry into the logged reply and separate `SIDE` records. The collector verifies the duplicated suffix before comparing visible replies. Both observation clocks (`t=123`) and game events (`ev f123`) can support frame citations. If a command times out, end the attempt. A delayed reply could be read as the answer to the next command. Preserve the record, investigate the slow action and set a longer `PLAY_TIMEOUT` in seconds for the next fresh run if appropriate.

## Starting on the camp road

Use `start harrowgate reaver` in `play` to rehearse a first hunt in
the same fresh camp as [native practice](../creatures/first-hunt.md).
Each first job is available. This bypasses the climb, class choice and
original companion history. Include a separate Story walk to judge
advancement and continuity. For a round, replace the reservation line above
with the following and give each tester only their usual terminal brief.

```sh
python3 -B rig/walks.py ready --root "$PWD" --hands harrowgate reaver champion elementalist
```

Compare where people choose to go, what they think a warning promises
and how they change their play after a hit. Match their reports to their
inputs and the poses at those frames. A textual description of an opening
can make it obvious even when the animation is hard to read. Review the
same exchange at normal speed in the game as well.

## Checking incoming damage

Keep magic costs separate from blows in an account of a fight. Use
`wake +cost` to stop at the first payment. See the [camp replay](../creatures/crossing-review.md#correcting-the-observation-tool)
for the case where the previous tool blamed a nearby animal. Keep the
original movement mode when replaying a walk. In particular, `go` with
automatic jumps can change which frame the hunter reaches the herd.

To reproduce [a payment during a charge](../../../crates/play/tests/fight_words.rs)
from a fresh `play` session, enter one command per line. Leave `wake` off
the run so the first sighting does not stop it.

```text
start harrowgate bloodmage
look 169 0
raw w 1278
wake +hit +cost
raw mmb 10 wake
fork r1:3
raw a+dodge 1
step 39
```

In the 2026-12-31 check with simulation `427433e1b`, the hunter stands in
the charge lane at frame 1278. At 1279 Black spike costs
50 and the quarry hits for 350, leaving 600 of 1000 HP. Both events
print. The payment wakes the command. Use `wake +hit -cost` to stop
on the hit instead. Hitstun replaces the casting action. The observer
can still name the spell when exactly one move with a health cost starts
its repeat lock. Without that evidence it says “your spell”.

The fork returns to 1278. One left dodge keeps all 1000 HP. At 1318
the hunter can act and the quarry is open behind them, 6.6 m away.
This checks the prose report. Judge the visible warning separately in play.

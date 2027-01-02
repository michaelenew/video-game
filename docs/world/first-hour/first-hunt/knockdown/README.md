# Knockdown film and stills (2027-01-02, `claude/combat-recovery`)

Scope: what a floored fighter looks like from their own camera, in the first hunt and between fighters. Back to [recovery](../../../../context/intent/recovery.md) and [first hunt](../../../../context/creatures/first-hunt.md). Judged in the [feel log](../../../../design/feel-log.md).

- Hunt, the charge floors a Champion who waits: `hunt_charge_wait_with_cue.mp4` (current) and `hunt_A_wait_key_1..6_*.jpg` (contact, flight hidden behind the animal's frill about 10 frames, flight, landed, window open with the ring, rising). `hunt_charge_wait_before_cue.mp4` is the first film, before the camera and ring, kept for comparison.
- Hunt, the same hit answered with a roll: `hunt_charge_roll.mp4`, `hunt_roll_key_5_rolling_f1360.jpg`.
- Between fighters, the Champion's hammer on a Champion, from the attacker's camera: `duel_hammer.mp4`, `duel_hammer_key_3_contact_f62.jpg`, `duel_hammer_key_5_prone_f92.jpg`.
- Recipe: `./scripts/cargo.sh run --release -p hunt --example harrow_exchange -- --answer wait 0 Champion late 1 X.replay`, then `DISPLAY=:91 WGPU_BACKEND=vulkan DEMO=0 SHOT_REC=1200,1400,4 SHOT_OUT=dir/A_wait "$(./scripts/game-bin.sh)" --replay X.replay --harrowgate --p1 champion`. The captured frame lags the simulation by about 4 frames.

Ring timing, frame by frame (997ffd1): the prone window opens on sim frame 1350 (`recovery=Prone { can_recover: true }` 1350 to 1369); the ring is first drawn in the image for 1351 (`hunt_ring_first_f1351.jpg`, one frame after the window opens, not six: the earlier six was the film's every-fourth-frame capture), widest at 1354, gone by 1370 (`hunt_ring_gone_f1370.jpg`). It is white to pale cyan and round on the ground round the feet; no amber mark is drawn in those frames (the charge's lane mark is amber). `hunt_charge_wait_ring_frames.mp4` is 1296 to 1400.

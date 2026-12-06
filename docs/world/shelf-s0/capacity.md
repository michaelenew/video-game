# Engine capacity, measured today (engine lead via the coordinator, 2026-12-06)
- Snapshot: 432 B spare of 26 KiB.
- A full creature: 216 B of snapshot, ~15-35 µs per frame; 2 at once.
- A small body: 60 B, ~1-1.5 µs; 32 at once, one species, one herd brain.
- One hunt per world.
- Animals that are a pure function of the frame number cost nothing in the snapshot and can be many.
- Frame budget: 347 µs per simulation advance (and rollback re-simulates up to 12 frames).
- Lifting these is the planned "many lives" work (rival designs being written, then spikes). Floors (walk on and under): no numbers yet.
- Other facts (critic_2): a Drift is one box between two stops as a function of the frame; carry_riders carries players only; vents are static cylinders of lift; no wind force exists.

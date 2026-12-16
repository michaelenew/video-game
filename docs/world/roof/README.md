# The Underfall's roof (2026-12-16)

Pictures from branch `roof`: `--underfall`, champion, `DEMO=0`, Xvfb and lavapipe,
`SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`. 1 is the default start view; 2 is
`SHOT_PITCH=1.1` from the spawn; 3 is `SHOT_AT=0,470,100 SHOT_FACE=90 SHOT_PITCH=0.8`;
4 is `SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; 5 is the same spot with
`SHOT_YAW=4.7124`. (Pictures 1-5 were taken with the back wall at z 1010; it is now
at 1150, which these views do not see.) The roof is drawn, for now, as plain rock
boxes (dark, blocky); the lid's own mesh is unchanged.

## Light, step 1 (Look developer, 2026-12-16)

Pictures `light1_*_before.png` / `_after.png`, from `--novice` (Xvfb, lavapipe, `DEMO=0`):
`open` is `SHOT_OPEN` from the Novice's start; `fight` is
`SHOT_AT=-20,100,100 SHOT_BRACKEN=-20,122,270 SHOT_YAW=1.57 SHOT_FRAME=60 SHOT_IDLE_EXTRA=100`
(the bank, the fighter and the Brackenmaw in frame); `newhole` is `SHOT_PITCH=1.1` from the
spawn; `fall` is `SHOT_AT=0,470,100 SHOT_FACE=90 SHOT_PITCH=0.8`; `middle` is
`SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; `terrace` is
`SHOT_AT=-40,78,100 SHOT_YAW=1.0 SHOT_PITCH=-0.2` (the wreck's plain).
`light1_walk_*` are two frames 7 m apart walking toward grass and trees
(`SHOT_AT=-20,92,100` and `-20,99,100`, `SHOT_YAW=1.0 SHOT_PITCH=-0.12`).

What the code does: `game::cave` turns the sun off (no illuminance, no shadow map)
while the simulation is in a roofed place (`look::cave::roofed`), dims the sky's fill
and the ambient to the cave's, and lends bodies a fill of their own colour; the
fog and clear colour are the cave's (`look::cave::air`) and the dome keeps the sky
for the holes. `game::lightwell` draws, for each of the roof's two holes
(`look::lightwell::holes`, from `sim::underfall::rent`), a pool of light on
the ground and water, a shaft of haze, and one spot light for what moves.
`cover.wgsl` no longer shrinks plants: a tuft or a plant is drawn whole or not
at all, by a hashed distance of its own (`look::cover::SHRINK` brings the old
sinking back).

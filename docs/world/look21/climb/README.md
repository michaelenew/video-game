# The climb's lights (2026-12-24)

Drawn by `crates/game/src/climblight.rs` and `light.wgsl`, colours in `crates/look/src/climb.rs`. All of it is read off the
snapshot (`World::lifts`, `Player::lit`, `drawn`). Films are at real speed (every fourth simulation frame, 15 a second), taken
with `SHOT_SLOW=1 SHOT_RENDER`, from the fighter's own camera.

- **Slabs**: a stone like the others with a broken seam of crystal in its own ragged edge, motes and thin rays rising; dim and
  breathing while it waits, bright under the feet, light streaming down while it rises.
- **Rests**: dark glass with an ember; the next one half lit, with a shaft of light that widens with distance; a lit one full,
  with its light inside the blades and a pool on the rock.
- **The catch**: the body is not drawn; a light goes to the rest with a thread along the way come, and gathers into the body.
- **The stones between two rests** glow faintly once the first rest is lit, the first brightest.

## What is still wrong, picture by picture

| picture | what is wrong |
| --- | --- |
| `slab_from_rest0_9m.jpg` | Against the fall's white the rays are nearly lost; the motes and the rim carry it. The rock is squarish: the solid is. |
| `slab_from_a_stone_18m.jpg` | The seam is thin from here; the motes do most of the saying. |
| `slab_riding.jpg` | The motes near the eye are large soft balls; the white fall behind washes the rays out. |
| `slab_rising_from_outside.jpg` | A camera no player has. The crystals under the slab are large. |
| `rest_lit_and_next_from_rest1.jpg` | The great lit crystal fills much of the view when the camera stands behind it; its shards are not solid. |
| `rests_next_and_beyond_from_below.jpg` | A camera no player has. Against the fall the next rest's shaft is faint. Taken before the shaft was widened with distance and before the light went into the lit crystal. |
| `rests_from_the_wake_ledge.jpg` | The shaft reads beside the fall, but looks a little like a third thread of water. Seven rests cannot be counted: rests 5 and 6 are inside the shaft above the roof, rest 0's ember is lost in the fall's foot. |
| `web_page_load.jpg` | The browser build (ab4ec1c, `underfall&novice`), loading clean; the debug panels on it are the dev page's. |
| `rests_from_the_shore.jpg` | Trees hide the foot of the climb; the shaft is short of the treetops by little. |
| `catch_streak.jpg` | Seen from behind, the streak is mostly a round light; only the thread says where it came from. |
| `catch_gathering.jpg` | The motes are square-edged against the stone at this size. |
| `rest0_looking_at_slab1.gif` | As the 9 m picture. |
| `ride_slab1_to_rest1.gif` | Starts with the slab already rising. The rest turns lit in one frame: the snapshot has no clock for "reached". |
| `fall_and_catch.gif` | For a few frames the eye is inside the rest's stone (a dark frame, then bare rock): `Player::pos` leads the camera through it. Engine's or the camera's, not worked round. |

## Brightness through the catch

Mean brightness of the film's frames, 0 to 1: 0.38 standing before the fall, 0.31 just before the catch, 0.17 to 0.26 while it
is light, a peak of 0.47 on arrival, then 0.37 standing again. The peak is the camera coming up out of the stone on to bare lit
rock with no light of the climb over the picture. Before the mend one frame reached 0.90.

Every speck now fades as the eye comes within three metres of its edge and is never larger than 17% of the screen's height to
its rim; every surface of light fades within 3.2 m of the eye.

## A thing found on the way

Bevy 0.16.1 does not upload a changed `MeshTag` by itself (`extract_meshes_for_gpu_building` does not ask after it). The lake's
glints, the beams of daylight and the ground cover's sway, which all keep time by the tag, stood still on a desktop. Two
pictures half a second apart now differ on all three (`lightwell::send`, about 26 entities marked a simulation frame from the
wake ledge, nothing allocated here).

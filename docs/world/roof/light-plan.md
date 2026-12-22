# Lighting the roofed Underfall: the plan (Look lead, 2026-12-16)

The owner's ruling: the Underfall is a roofed pit with two holes. Daylight
comes only down the fall's hole and the new one over the wreck. Everywhere
else the light is crystals growing irregularly from the ceiling, with leafy
growth clustered under them. This is the plan for the drawing half, written
before any worker starts, so the budget comes first ("performant before
complete").

Today, under the roof, the pit is lit as if open (`roof/4_pit_middle.png`):
the sun, the sky's ambient and the haze all reach everywhere. So the job is
to take the open sky's light away, and then put back exactly what the holes
and the crystals give.

## Order (agreed with the coordinator)

1. **Daylight from the two holes only; the pit no longer lit as open.**
2. **The crystals: their look and their light.**
3. **The roof drawn as rock, and the side walls as cave wall** (they read as
   snowy mountainsides now).
4. **The plants re-ruled under two holes** (`growth.rs` still reads the old
   rim through `rent::shade_front_z`).
5. **Fix first, alongside 1: no plant shrinks or regrows as you walk**
   (below).

## 1. Daylight through two holes

- **The sun stops lighting the pit.** Under the roof the directional sun is
  off, or held to the holes. A shadow map that covers a 1 km pit to catch a
  roof is the expensive way, and it blurs.
- **The holes are lit by what is cheap and exact:**
  - a shaft volume and a pool of light on the floor under each hole, from
    `rent::FALL_HOLE` and the new hole's outline (`look::lightwell`, moved
    off the old rent outline);
  - one spot light down each hole, with shadows only where its pool meets
    the fight.
- **The ambient becomes the cave's:**
  - low, and cool away from the holes;
  - the sky's colour only near the holes;
  - the haze is cave dark, not sky white.
- **The shade lifts are judged again.** `Palette::bounce` on the rock and the
  growth, and the fighter's ambient (queued), were tuned for an open sky.
  Under a roof the shade is the whole pit, and the crystals and the holes are
  the light. They are rejudged on the fighter and the creatures together
  from the fight camera, as before: the fighter reads as well as the
  Brackenmaw does.

## 2. The crystals

The table is `sim::underfall::crystals::table()`: 1265 clusters, 497 over
water. Each has `at`, `dir`, `size` 1..5, `seed` and `over_water`.

**1265 light sources cannot be 1265 lights.** The budget:

- **Drawn:** emissive crystal meshes, merged per chunk as the growth is, with
  a near form (faceted shards by seed) and a cheap far form (a few
  spikes). The emissive term needs no light to show.
- **Their light on the world, baked:** a crystal-light field computed once at
  load from the table (a sum of the clusters' falloff, on a coarse grid). It
  goes into the vertex colour lift of the ground, the rock and the growth,
  as `Palette::bounce` already rides in vertex alpha. That costs nothing per
  frame, and covers every one of the 1265.
- **Their light on what moves:** the fighter, the creatures and the herd
  can't use a baked lift. A small fixed pool of point lights (about 8) is
  given each frame to the clusters nearest the camera, with no shadows,
  and fades in and out as they change hands, never popping. Placing them
  allocates nothing (a fixed array).
- **Over water:** the field's colour is the same, and the water's own
  material gets a reflection term from the field. To be judged in a
  picture.
- **Leafy growth clusters under the lights:** that is the plants' rule (4),
  read from the same field. Thicker where the crystal light is, sparse in
  the dark.
- **Costs to measure** (alternating medians, lavapipe):
  - bare;
  - roof only;
  - roof plus holes;
  - plus crystals drawn;
  - plus the field;
  - plus the point-light pool.

  Each is measured at open, on the bank and at the terrace. A real GPU's
  clustered lights are the one unknown that lavapipe can't speak to.

## 3. The roof and walls as rock

- `underfall/roof.rs` (underside 134.7 m, top 190 m) draws as plain rock
  boxes, stepped in 4 m columns round the new hole. It gets a form like the
  ledge's: drawn whole from an outline, with a ragged underside, hanging
  stone and the crystals' sockets. Collision is unchanged.
- The side walls under the roof read as cave wall, not snowy mountain: the
  same beds and joints as the terraces, cooled and damp, lit by the field.

## 4. The plants under two holes

- `growth.rs`'s shade reads the holes, not the old rim, in the drawing.
- Leafy growth clusters under the crystals' field and in the holes' pools.
  The rest of the pit gets moss, fern and pale cave growth. Which plants grow
  where is the Underfall lead's table; their look is ours.

## 5. Fix: no plant shrinks or regrows as you walk

The owner: "plants that visibly shrink and regrow as you walk into range are
wrong for the first area ... the Underfall must not show it."

Two places do it today:
- the ground cover's near band sinks its tufts into the ground between 20
  and 32 m (`cover.wgsl`);
- the growth's near and far forms cross-fade by sinking (90-110 m for trees,
  28-36 m for low growth).

Both are seen as plants rising out of the ground as you walk.

The fix keeps every plant its full size at every distance:
- **The cover thins by hash, not by height.** Each tuft has its own distance,
  from its hash, beyond which it is not drawn, whole. The band thins as it
  goes out, the way real grass reads thinner far off, and no tuft changes
  size.
- **The growth swaps forms by a dithered cross-fade** (a screen-door by a
  per-plant hash over the band). The near and far forms share a silhouette,
  so the swap reads as nothing.
- The shrink technique stays in the code behind a switch, for the more magic
  place the owner wants it in later.
- The cost of `discard` in the prepass gets measured.

**As built (look/roof-light, 7fd00d7d):** a hashed swap in the vertex stage
rather than a screen-door: each tuft and each growth form is drawn whole or
not at all at its own hashed distance in the old band, and a hidden one is
sent to an off-screen point, so there is no `discard` and nothing to measure.
It holds in **every** place, not only the Underfall: "the first area" is all
the valley a player has met so far, and the sinking is kept only behind
`look::cover::SHRINK` (mirrored in `cover.wgsl`, held equal by a test) for
the magic place later. The mid band (not drawn, `MID_BAND = false`) takes
over at the near band's own hashed distance, so a tuft is never drawn twice.

**As built, step 2 (look/roof-light-2):** the fall reads as water (streaks on the sim's
frame, lit by its hole, the mist tamed), the crystals are drawn and light the ground, rock,
growth, roof and lake, a pool of 8 point lights lights what moves, the holes' throats are the
brightest rock, and the sky through them is bright with soft cloud and no specks.
`docs/world/roof/README.md` has the pictures and commands. Decisions:

- **The field is added in the paint shader, not carried in the vertex alpha.** The plan said the
  ambient gain in the vertex alpha. That needs every mesh builder (the land, the cover, the
  growth's twelve forms, the boxes) to carry a baked gain per vertex, and the baked grid is the
  same 256 x 256 numbers either way; one texture read in `paint.wgsl`, gated by a uniform
  (`Paint::glow`, zero in every other place), lights all of them at once and cannot be forgotten
  by the next form. Cost: one texture binding on every paint (7 and 8), which WebGL2's 16-unit
  limit may feel; `cargo check` for wasm passes, the page was not loaded.
- **The point lights light the skins only** (fighters, creatures, herd): the paint shader loops
  over directional lights alone, as it always has, so the still world takes the baked field.
- **The lake** is a standard material and cannot read the texture: in a roofed place it takes
  the field's colour as a constant emissive. It does not vary across the lake.

Cost, lavapipe release `--profile --novice`, three rounds alternating before (a2def350) and
after, median of the later frame-time readings, median of the three runs, ms a frame (noise
between runs of one binary is about +-10 %, so differences under that are not a result):

| view | before | crystals drawn | + field | + point lights |
| --- | --- | --- | --- | --- |
| open (`SHOT_OPEN`) | 417 | 328 | 335 | 332 |
| the bank (`SHOT_AT=-20,100,100 SHOT_YAW=1.57`) | 321 | 308 | 334 | 304 |
| the wreck's plain (`SHOT_AT=-40,78,100`) | 306 | 293 | 304 | 303 |

None of the three adds a cost this machine can tell from its noise. Open reads cheaper than before,
probably because the mist, the fall's haze shaft and the lit cloud meshes (blended, so paid for
in every pixel they cover) are smaller or gone; that was not isolated. A real GPU's clustered lights are the one unknown lavapipe cannot speak to.

Other arenas: a picture of `--arena pinewood` from before and after is pixel-identical outside
one small region at the top of the frame that differs between two runs of the same binary.

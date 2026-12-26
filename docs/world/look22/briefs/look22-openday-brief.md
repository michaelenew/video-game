# The bowl above the pit, as an open day

The Underfall lead has made the land (`crates/sim/src/underfall/bowl.rs`, plan and
pictures in `docs/world/bowl30/`): the real place the intro happens in, on the same
map as the pit, its ground at y 190 where the pit's is near 0. Today it is drawn
with the pit's own dark light, and the pit's crystals, trees, grass, lamps and
hunter are drawn over it. The owner has seen the film's bowl and said "I like the
current video", and wants "a similar level of visual polish to the underfall". So
the target is the film's bowl (`docs/world/intro/film1/land_a_start.jpg`,
`land_a_back.jpg`, `land_c_body_u05.jpg`), then better.

## How to stand in it
`BOWL_ALONE` in `crates/sim/src/underfall/bowl.rs`: set true to work, NEVER commit
it true. Then `--underfall --novice`; you stand at (-24, 574). `SHOT_AT=x,z`,
`SHOT_EYE=...`, `SHOT_YAW` for other places (crates/manual/src/lib.rs says how).

## The rule
There are two storeys on one map and they never show at once except through the two
holes. Which one is drawn is decided in ONE place from the drawn eye's height: over
160 the bowl, under it the pit (`Storey`, a resource written once a frame; Engine
will give the dividing height a name in sim: take it from there when it exists).
Everything that belongs to one storey asks it. No second test of a height anywhere.
The pit's picture must stay exactly what it is today: check with a picture before
and after from the pit's start.

## Steps, a commit and a picture each
1. `Storey`, and everything of the pit hidden from above: the roof and its crystals,
   mites, the vines and climb lights, the wild and bred growth, lamps, the columns,
   the wreck's fire, the hunter and their words, the loot marks. List in the report
   what you found and where. Hidden means not drawn and not worked on.
2. The day: sky, sun, fog, ambient and the ground's palette, from `crates/look` as
   every arena has them (`skies`, `palette`): one colour named, the rest derived.
   A clear late morning, long soft shadows, blue distance on the ridges, warm grass.
   No pit grading, no dark vignette, no motes.
3. The ground by what it is: meadow, trodden trail (`bowl::TRAIL`), river gravel and
   banks, bare rock where it is steep, scree at the foot, snow nowhere. By slope and
   by the tables, never by a texture. The rim's walls: ledged grey rock with green on
   the ledges, as the film's.
4. The river as moving water (`game`'s own water), white at the fords and at the lip.
5. The trees: `bowl::trees()` is the table, drawn as bare trunks. Give them crowns
   from the game's own tree forms: pines on the rim and ledges, broad ones in the
   groves on the floor; far ones as cheap shapes (`grove.rs` has levels).
6. Grass, tussocks, stones and flowers near the eye, by the same means as the pit's
   turf, in the day's colours; none on the trail, the rock or in the water.
7. The two holes from above: a ragged edge, brown broken earth, darkness with a
   faint blue light a long way down. Only their look; what is seen through them comes
   when Engine has joined the storeys.

## Rules
CLAUDE.md binds. Nothing in crates/sim (but the switch, uncommitted), play, net.
Colours only in crates/look. No new uniform buffers on Paint, no empty meshes, no
full-screen flashes. A new material kind goes in `game::warm`. The browser build must
type-check (`./scripts/cargo.sh check -p game --target wasm32-unknown-unknown`). The
frame's cost: print triangles for the bowl's view beside the pit's; stay under it.
Pictures by `./scripts/screenshot.sh` or `target/look-film.py`; at most one game
running; look at each yourself.

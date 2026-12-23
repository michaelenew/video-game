# The grown body in the game, for the Underfall's bred kinds: the plan

The owner, playing, 2026-12-23: the bred animals are "all still just glue blocks", and they die by
freezing and going brown. The better bodies exist (`bred.rs`, `grown.rs`, `anatomy.rs`) and were only
ever used offline. This puts them in the game.

## What a player gets
- **Near:** the grown body, one skin over the skeleton, in place of a box a part.
- **Far:** the same body in fewer points, then a speck with the same outline and colour.
- **Death:** the body falls and lies as a carcass; it does not stop dead in mid-air.
- A blow is tested against the same boxes as today. Nothing in the simulation changes.

## How
1. **Baked, never grown while playing.** A body takes about 3 s to grow, so it is grown offline and
   kept as a file a kind (`crates/game/assets/bred/`), loaded only in the Underfall, before the
   first frame. A test holds each file to its genome: a kind bred again without baking fails, and
   names the command. The tool that writes them is a test or an example, as the models' scripts are.
2. **One skinned mesh a creature**, its joints set each frame from the simulation's own boxes
   (`breed::world::boxes`), the way the Lakestilts do it (`game::waders`,
   docs/world/playbook/animal-look-and-motion.md). Four live slots, made once; no allocation in a frame.
3. **Three grids by distance**, with a gap coming back so it does not flicker. Start from the
   Lakestilts': full inside 14 m, a quarter to 60 m, a tenth beyond; no shadow past 40 m; our own
   culling box. Those took ten birds from +19 % to +3 %.
4. **Colour** by the palette rule already in the game (`look::brood::paint`), worked out when the
   file is baked or loaded, never in a frame. Eyes and the stone parts' windup glow stay.
5. **Drawn against solid, by test:** in several poses the drawn surface stays within a stated
   distance of its part's hit box, both ways. An attacking part is held hardest: a claw drawn
   where nothing hits, or hitting where nothing is drawn, is a lie to the player.
6. **Fallback:** a kind with no file is drawn as its boxes, so kinds can go in a few at a time.
7. **Warm:** the skinned layout is on `game::warm`'s list already (`SkinMaterial`); checked with `--profile`.

## Death: what is needed from the Creature lead
- the frame it died, or frames since, in the record, and how long the record lasts afterwards;
- which way the last blow pushed, if it is kept (else it falls to its own side, from its kind and slot);
- where a carcass lies after the record goes, and what says it has been cut open or eaten.
From those, drawing works out the fall as a pure function of the frame: legs give, the body drops on
its side by its own weight (a big one slower), settles, lies. Swarm members drop one by one.
A dormant kind at its home is the same mesh in its resting pose at the far or middle grid.

## First head (tonight)
One kind, in the game. Pictures at 5, 15 and 25 m beside its boxes; frame cost with four on screen,
runs alternated; the file's size and loading time. Then the other kinds in batches, each looked at,
then death, then dormant kinds, then swarm members.

## What this machine cannot say
It draws in software. A real graphics card must still measure: frame time with four awake near, the
shadow passes' share, and the browser on an ordinary laptop.

## Agreed with the Creature lead, 2026-12-23 21:29Z (being built on their side, not on the line yet)
- The fall is drawn only; a dead creature cannot be struck.
- `Live` gives frames since death (rises from 1, stops at its top, over 90), the place and heading held
  from the frame it died, and the last blow's push as a heading, else away from the nearest fighter.
- `world::boxes` gives the **standing** body on the frame it dies: the drawing blends from the last
  pose drawn while the fall begins.
- The last **two carcasses** stay (kind, place, heading) until a third death or the place is left:
  six drawn bodies in all, four live and two lying. No "cut open" or "eaten" yet.
- Dormant kinds: a function gives a resting `Live` at home, for `world::boxes`. How many in sight at
  once is being measured.
- No kind is to be bred again without notice; homes may move.
- Asked: the record's height when a body dies in water, on a slope or in the air.

### Their side written, 22:04Z (tests pass there; not gated, not on the line; they send the commit)
- `breed::world::Live::died()` (frames since, stops at `LAIN` = 600), `knocked()` (the heading, settled
  on the first frame after death), `stopped()` (the frame a swarm froze on), `Pool::lying(map_origin)`
  (the two carcasses as `Live`, clock at its end), `world::swarm_fallen`, `Monster::died()`.
- A plain fall exists to replace: `view::wild::fall` rolls the boxes on to their side.
- Hand-over to a carcass is to 10 cm and 1/256 of a turn (up to 5 cm off): ease over it, or it ticks.
- The carcass furthest from any fighter goes first.
- Height is the body's own. Nothing dies in mid-air. Ours to draw: a clinger lets go and drops; a
  swimmer rolls over, the light ones floating up, the heavy ones sinking to the bed.

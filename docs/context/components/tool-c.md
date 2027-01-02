# Components: tool (part c, design-document sweep)

Entries of kind `tool` that a design document describes and no other entry had; format in [the catalogue](README.md).

### character-builder
- is: The offline factory for the classes' character models: one builder script run headless under Blender turns a class spec of body, outfit and palette into its model file, which is built and never edited. Could support adding or restyling a class.
- aka: art, art/blender.sh, build.py, MakeHuman, Blender, wardrobe, glb, the character script, a character is a script not a file, Ridgeback and Galewing glb, forge, garment
- kind: tool
- state: BUILT; six classes built, no Bulwark model; needs the art tools installed, so not run here
- lives: `art/README.md`; `art/lib/character.py`; `art/lib/wardrobe.py`; `art/blender.sh`; `art/reaver/build.py`; `art/champion/build.py`; [0024 a character done properly](../../design/exploration/0024_a_character_done_properly.md); [cast look](../../design/cast-look.md)
- needs: setup-tools-script, skeleton-and-ik
- try: `art/blender.sh art/reaver/build.py --look target/art/look.png`

### gear-tier-samples
- is: A look to decide on, not a system: what basic, upgraded, epic and legendary armour and weapons would look like in the painted style. Could inform a gear decision if one is made.
- aka: gear tiers, armour tiers, basic upgraded epic legendary, gear ramp, equipment samples
- kind: tool
- state: PAUSED; owner asked for samples to see before deciding; gear is parked
- lives: `art/samples/gear_tiers.py`; [0026 gear tiers](../../design/exploration/0026_gear_tiers.md); [parked progression](../../design/parked.md)
- needs: character-builder
- try: `art/blender.sh art/samples/gear_tiers.py -- --tier 3` (overwrites champion.glb: `git checkout` it after)

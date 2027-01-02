# Components: tool (part c, design-document sweep)

Entries of kind `tool` that a design document describes and no other entry had; format in [the catalogue](README.md).

### character-builder
- is: the offline factory for the classes' skinned models: one Python builder (`art/lib/character.py`) run headless under Blender from MakeHuman's CC0 body, a class is a spec (body recipe, outfit, palette) and its clothes are cut with one set of tools (`wardrobe.py`); each writes `crates/game/assets/<class>.glb`, which is built and never edited
- aka: art, art/blender.sh, build.py, MakeHuman, Blender, wardrobe, glb, the character script, a character is a script not a file, Ridgeback and Galewing glb, forge, garment
- kind: tool
- state: BUILT (`art/lib/character.py` last touched 2026-12-31); classes built: Reaver, Champion, Elementalist, Blood mage, Dual mage, Recruit (no Bulwark model); needs `./scripts/setup-tools.sh art`, so not run here
- lives: `art/README.md`; `art/lib/character.py`; `art/lib/wardrobe.py`; `art/blender.sh`; `art/reaver/build.py`; `art/champion/build.py`; [0024 a character done properly](../../design/exploration/0024_a_character_done_properly.md); [cast look](../../design/cast-look.md)
- needs: setup-tools-script, skeleton-and-ik
- used by: class-models-drawn, painted-cast
- try: `art/blender.sh art/reaver/build.py --look target/art/look.png`

### gear-tier-samples
- is: a look to decide on, not a system: what basic, upgraded, epic and legendary armour and weapons would look like in the painted style, drawn by `art/samples/gear_tiers.py` from reference rules (every tier changes the look; the top tier is a look, not a number)
- aka: gear tiers, armour tiers, basic upgraded epic legendary, gear ramp, equipment samples
- kind: tool
- state: PAUSED (the owner asked for samples to see before making a call, 2026-10-22; gear is parked and the intent caps any gear ramp early; no decision recorded)
- lives: `art/samples/gear_tiers.py`; [0026 gear tiers](../../design/exploration/0026_gear_tiers.md); [parked progression](../../design/parked.md)
- needs: character-builder
- used by: (nothing)
- try: `art/blender.sh art/samples/gear_tiers.py -- --tier 3` (overwrites champion.glb: `git checkout` it after)

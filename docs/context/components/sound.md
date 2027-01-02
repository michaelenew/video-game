# Components: sound

### sound-voice
- is: The game's whole voice made from recipes, nothing recorded: blows by weight and material, telegraphs, growls, stone, fire, blood, wind and foley. Could give any new creature or ability a sound.
- aka: crates/sound, patches, synth, foley, the voice, sound design, Patch::render, no recordings
- kind: sound
- state: BUILT; the owner found the opening's effects poor, judge by ear
- lives: `crates/sound/src/lib.rs`; `crates/sound/src/patch.rs`; `crates/sound/src/synth.rs`; `crates/sound/src/foley.rs`; [sound design](../../design/sound.md); [sound page](../sound.md); [0005 sound, derived](../../design/exploration/0005_sound.md)
- needs: none
- try: `cargo run -p sound --example sheet`

### sound-cues
- is: Turns what changes in the world in one tick into sounds, shared by live play, replay and reports. Use it to make anything audible.
- aka: cue.rs, cues, the cue table, transition sounds, footsteps on material
- kind: sound
- state: BUILT; the camp fire rest's cue is OWED
- lives: `crates/sound/src/cue.rs`; `crates/game/src/sound.rs`
- needs: sound-voice
- try: `cargo run -p sound --example sheet`; `./scripts/test-all.py -p sound`

### sound-advancement-cue
- is: The rising sound played when a Recruit becomes a class, shared with the flash. Worth a look for other milestone cues.
- aka: Ascend, the advancement sound, level-up sound, became cue
- kind: sound
- state: BUILT; the owner judges it from the advancement films
- lives: `crates/sound/src/patch.rs`; `crates/sound/src/cue.rs`; `crates/sound/examples/advancement.rs`
- needs: sound-cues, sound-voice
- try: `cargo run -p sound --example advancement`

### sound-listening-check
- is: A repeatable way to check sound by listening: play the take eyes closed, trace the cue, compare old and new at the same level and count clipped peaks. Worth using for any sound change.
- aka: listening pass, opening listening, hunt listening, audition
- kind: sound
- state: PARTLY; written down, but no agent can judge timbre
- lives: [sound page](../sound.md); [opening listening](../look-and-sound/opening-listening.md); [hunt listening](../look-and-sound/hunt-listening.md)
- needs: sound-voice, sound-cues
- try: `cargo run -p sound --example opening_fx`

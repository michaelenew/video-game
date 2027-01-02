# Components: sound

### sound-voice
- is: the game's voice, derived: synthesis kit, instruments (blow by weight and material, telegraph as long as its startup, growl by throat, stone, fire, blood, wind, plough, splash) and contact/strain/fracture foley; nothing is recorded.
- aka: crates/sound, patches, synth, foley, the voice, sound design, Patch::render, no recordings
- kind: sound
- state: BUILT (last touched 2027-01-02); owner found the opening's effects poor across cuts (2026-12-29); what it sounds like needs ears, not a test
- lives: `crates/sound/src/lib.rs`; `crates/sound/src/patch.rs`; `crates/sound/src/synth.rs`; `crates/sound/src/foley.rs`; [sound design](../../design/sound.md); [sound page](../sound.md); [0005 sound, derived](../../design/exploration/0005_sound.md)
- needs: none
- used by: sound-cues, sound-advancement-cue, sound-sheet-tool, opening-sound
- try: `cargo run -p sound --example sheet`

### sound-cues
- is: what the simulation's transitions mean as sounds: the world diffed before and after one tick into a fixed list of cues (a patch and a place), shared by live play, replay and the fight report; the game only plays them.
- aka: cue.rs, cues, the cue table, transition sounds, footsteps on material
- kind: sound
- state: BUILT (last touched 2027-01-02); the camp fire rest's sound cue is OWED (streams.md)
- lives: `crates/sound/src/cue.rs`; `crates/game/src/sound.rs`
- needs: sound-voice
- used by: opening-sound, pass-breaker-gameplay, camp-fire-rest (conceptual: owed, fire.rs makes no cue yet)
- try: `cargo run -p sound --example sheet`; `./scripts/test-all.py -p sound`

### sound-advancement-cue
- is: the Ascend patch played when a Recruit becomes a class (`World::became`), shared with the flash.
- aka: Ascend, the advancement sound, level-up sound, became cue
- kind: sound
- state: BUILT 2027-01-02 (streams.md step D); the owner judges it from the advancement films with sound
- lives: `crates/sound/src/patch.rs`; `crates/sound/src/cue.rs`; `crates/sound/examples/advancement.rs`
- needs: sound-cues
- used by: class-advancement
- try: `cargo run -p sound --example advancement`

### sound-listening-check
- is: the repeatable listening check: play the existing take eyes closed, trace the cue to two adjacent simulation states, compare old and new at a common level, count voices and clipped peaks; records of what was heard.
- aka: listening pass, opening listening, hunt listening, audition
- kind: sound
- state: PARTLY: the method and records are written (sound.md, look-and-sound/*listening.md); no agent can audition timbre
- lives: [sound page](../sound.md); [opening listening](../look-and-sound/opening-listening.md); [hunt listening](../look-and-sound/hunt-listening.md)
- needs: sound-voice, sound-cues
- used by: opening-sound
- try: `cargo run -p sound --example opening_fx`

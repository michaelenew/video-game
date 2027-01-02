# Components: tool (part 2)

Entries of kind `tool`, continued from [tool.md](tool.md); format in [the catalogue](README.md).

### sound-sheet-tool
- is: renders the whole voice to WAVs and a sheet of spectrograms in about a second; plus advancement and opening-effect examples.
- aka: sound sheet, spectrograms, sound examples, listening check
- kind: tool
- state: BUILT (last touched 2027-01-02); a sheet cannot judge timbre: listen
- lives: `crates/sound/examples/sheet.rs`; `crates/sound/examples/advancement.rs`; `crates/sound/examples/opening_fx.rs`; [sound](../sound.md)
- needs: sound-voice
- used by: opening-sound
- try: `cargo run -p sound --example sheet`

### regions-ledger-tool
- is: the region ledger: checksums of confirmed frames per map region, watched the way a peer in the open world would; the simulation never reads it.
- aka: regions, region ledger, netcode ledger
- kind: tool
- state: BUILT (last touched 2027-01-02); spec `docs/design/regions.md`; not a place-making tool
- lives: `crates/regions/src/lib.rs`; [regions design](../../design/regions.md)
- needs: none
- used by: none, meadow-middle-tier (conceptual: held beside per its comments)
- try: `./scripts/test-all.py -p regions`

### component-catalogue-tool
- is: the catalogue lookup and gate: `find`, `why`, `gen`, `check`, plus `check-context.py` that fails on a dead pointer in the index.
- aka: components.py, check-context, the index check, find before you build
- kind: tool
- state: BUILT 2027-01-02
- lives: `scripts/components.py`; `scripts/check-context.py`; [components README](README.md)
- needs: none
- used by: none (every agent before building)
- try: `python3 scripts/components.py find plates`

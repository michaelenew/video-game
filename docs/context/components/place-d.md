# Components: place (part d, the camp's Span)

Entries of kind `place` for the camp's shelf course; format in [the catalogue](README.md).

### the-span
- is: a ruined stone viaduct standing free of the camp wall north of the training yard, a deck course (stair, a 12 m gap, decks D1 and D2 with a lane for trainees) that hunters train on and the Recruit can see but not cross until advanced; optional, off the lit-stake mainline
- aka: the Span, the shelf course above camp (NOT the Shelf tier), the camp shelf, the viaduct, the yard gap, S1 S2 D1 D2
- kind: place
- state: BUILT 2027-01-02 (stage 1: the boxes, the drawing and the tests; the trainees who cycle it are OWED, `camp-trainees`). The Recruit cannot cross, every mover can; the pad's east end is a comb too, because a plain 7 m face was climbed from the descent block by one wall jump (measured)
- lives: `crates/sim/src/harrow/span.rs`; `crates/sim/tests/harrow_span.rs`; `crates/sim/tests/span_gap.rs`; `crates/sim/tests/recruit_jump.rs`; [camp shelf plan](../../design/plans/camp-shelf.md) (sections 2 and 3: place and tables; section 10 what was built); [owner's words](../intent/first-hour-length.md)
- needs: harrowgate, harrowgate-training-yard (design: stands north of the yard and the through road, in its frame; docs/design/plans/camp-shelf.md), movement-envelope, bulwark-not-a-mover-rule
- try: `./scripts/test-all.py -p sim --only harrow_span,span_gap,recruit_jump`

# Components: place (part d, the camp's Span)

Entries of kind `place` for the camp's shelf course; format in [the catalogue](README.md).

### the-span
- is: a ruined stone viaduct standing free of the camp wall north of the training yard, a deck course (stair, a 12 m gap, decks D1 and D2 with a lane for trainees) that hunters train on and the Recruit can see but not cross until advanced; optional, off the lit-stake mainline
- aka: the Span, the shelf course above camp (NOT the Shelf tier), the camp shelf, the viaduct, the yard gap, S1 S2 D1 D2
- kind: place
- state: OWED (plan measured 2027-01-02; built so far only two tests, `crates/sim/tests/recruit_jump.rs` and `span_gap.rs`; tables planned in `harrow/span.rs` with a `Kind::Span` piece, not written)
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (sections 2 and 3: place and tables); [owner's words](../intent/first-hour-length.md)
- needs: harrowgate, harrowgate-training-yard, movement-envelope, bulwark-not-a-mover-rule
- used by: camp-span-and-trainees, recruit-course-up, camp-trainees
- try: `./scripts/test-all.py -p sim --only span_gap,recruit_jump`

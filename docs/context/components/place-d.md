# Components: place (part d, the camp's Span)

Entries of kind `place` for the camp's shelf course; format in [the catalogue](README.md).

### the-span
- is: A ruined stone viaduct free of the camp wall with a 12 m gap and two decks that hunters train on and the Recruit cannot cross until advanced. Could reward returning after advancing.
- aka: the Span, the shelf course above camp (NOT the Shelf tier), the camp shelf, the viaduct, the yard gap, S1 S2 D1 D2
- kind: place
- state: OWED; only two tests exist and the tables are not written
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (sections 2 and 3: place and tables); [owner's words](../intent/first-hour-length.md)
- needs: harrowgate, harrowgate-training-yard, movement-envelope, bulwark-not-a-mover-rule
- try: `./scripts/test-all.py -p sim --only span_gap,recruit_jump`

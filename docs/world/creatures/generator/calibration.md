# Calibration log: the owner's judgments of generated animals

The aim (the owner, 2026-12-27): "eventually the growing algorithm can produce the same quality as
the hand written creatures, so we need to record these hand tuning events to be used later to
calibrate."

This file is the data for that. Every time the owner (or a blind tester) judges a generated animal,
or a person tunes one by hand, add an entry. An entry is a measurement, not a story: which body,
what was seen, what was said, what was changed, and what in the generator would have had to be
different for it to come out that way unaided. Later these entries are what a rule, a gene or the
search's score is fitted against.

**Each entry:** date; the body (seed and index, or table row), with the genome values that matter;
the pictures (paths; grown skin only); the judgment in the judge's words; the hand change made, if
any, as numbers; the generator-side reading (which gene, rule, knob or score term this is evidence
for); whether the generator has since been changed to produce it (and the commit).

## Entries

### 2026-12-27 · the owner picks seed 33:5 from 18 fresh seeds and 33 Underfall rows
- **Body:** fresh seed 33:5: huge, hunt, charge, four legs, a frill; about 5 m, of which 4.5 m is body and tail;
  head box 0.6 m wide on a raised neck under a 1.9 m frill disc.
- **Seen as:** painted boxes in daylight (`ingame_sheet_daylight_2.jpg`, on branch `claude/world-first-hunt`,
  `docs/world/first-hour/first-hunt/`).
- **Judgment:** "Bottom left ... is my favorite. It's somewhere between a dinosaur and a mantis."
- **Reading:** thick legs under a heavy trunk, a raised neck, a long tail and one strong ornament beat every
  many-legged body on the sheets.

### 2026-12-27 · insects and spiders in open daylight
- **Bodies:** the many-thin-legged, table-bodied and segmented-log seeds (for example 11:2, 22:1, 22:3, 33:2, 33:3).
- **Judgment:** "remove some of the more buggy forms. They read strange in the open daylight on a plane. ... all
  the insect and arachnids feel repetitive more quickly than the others." Missing body types "with a lot of body
  interest": "lizards, crocadillians, moles, etc".
- **Reading:** evidence for a habitat term in the search (open country marks down many thin legs, segmented and
  limbless bodies) and for a variety measure that counts body types, not only outlines.

### 2026-12-27 · flesh makes the difference the owner remembered
- **Bodies:** U26 and U14 as boxes beside themselves grown (`fleshed_pair_boxes_vs_grown.jpg`); 33:5 without and
  with flesh by rule (`seed_33_5_flesh_rule_sheet.jpg`).
- **Judgment:** "this is much closer to what I remember than what we were doing before."
- **Reading:** flesh (muscle, belly, neck, muzzle) must be on for every generated body that is judged or shipped.

### 2026-12-27 · 33:5's frill and head
- **Body:** 33:5, grown, with flesh by rule. The flesh rule had turned the frill from a full disc round the head
  into two ear-like fans swept back.
- **Judgment:** "the 33:5 seed looks better with the frill all the way around. It reads more triceratops. You can
  add a heavier head."
- **Hand change:** to be filled in by whoever makes it: the frill's shape and the head's size, as numbers.
- **Reading:** a frill reads best as a full collar round the head (a ceratopsian's), not as fans; a hunter of
  this size wants a head heavier than the 0.6 m the genome gave it. Evidence for how the flesh rule treats a
  frill, and for a head-mass term tied to body size and diet.

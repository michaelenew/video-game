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
- **Hand change (numbers, stand path, 33:5 at 5 m):**
  - *Frill before:* the flesh rule (`flesh::frill`) replaced the plan's disc (half-extents 0.13 along x 0.95 wide 0.95 tall,
    a 1.9 m disc) with two boxes leaned back `BredFrillLean` 0.04 turns (14 degrees): a plate half 0.10 x 0.76 x 0.53
    (wide = plan width x `BredFrillWide` 0.80, tall = plan height x `BredFrillTall` 0.83, never more than
    `BredFrillCap` 2.66 x the trunk's half-width) and a root half 0.13 x 0.38 x 0.33. Seen from the side and front these
    read as two swept ear-like fans.
  - *Frill after:* the plan's disc is kept whole (0.13 x 0.95 x 0.95), all the way round the head. Rule
    `flesh::collared(g)`: `Crown::Frill`, and flesh by the gene (`menace.flesh`) or on the stand path, and not one of the
    24 FLESHED rows (they are identical); knob `BredCollar` (new, 1 = on, 0 = the fans; default 1).
  - *Head before:* head box half 0.38 long x 0.30 wide x 0.30 tall (0.76 x 0.61 x 0.61 m), muzzle half 0.35 x 0.18.
    *After:* head half 0.57 x 0.46 x 0.46 (1.14 x 0.92 x 0.92 m) by new knob `BredHeadHeavy` 1.5 (default 1.5, range 1 to 2),
    applied to the skull's `Cut::head` when collared; muzzle half 0.52 x 0.27, jaw half 0.64 (follow it). Chosen
    to land on the 0.9 m the coordinator asked for (0.9 to 1.0 m); only 1.5 was tried, so it is a guess, not a fit.
  - *Seen:* `seed_33_5_frill_head_before.jpg` and `seed_33_5_frill_head_after.jpg` (grown skin + flesh, side, front,
    three-quarter, fighter beside).
- **Reading:** a frill reads best as a full collar round the head (a ceratopsian's), not as fans; a hunter of
  this size wants a head heavier than the 0.6 m the genome gave it. For it to come out unaided: the flesh rule
  would have to keep a `Crown::Frill` disc whole when the body is large and the frill is wide against the head (the
  fans were a rule written for the 24 rows, where the frill hid the body from in front), and the genome would need a
  head-mass value tied to body length and diet (a 5 m hunter's head is about 0.9 m, 18 % of its length; the genome
  gave 0.6 m, 12 %). Evidence for a head-to-body ratio gene (or a flesh term) and for a `collar` branch of the frill
  rule.
- **Generator since changed to produce it:** yes, as a rule behind a knob, for frilled bodies that wear flesh by the
  gene or on the stand path (`flesh::collared`, `BredCollar`, `BredHeadHeavy`); the 24 rows are unchanged. The head
  weight is a constant multiplier for every collared body, not yet a function of size or diet (commit: the coordinator adds).

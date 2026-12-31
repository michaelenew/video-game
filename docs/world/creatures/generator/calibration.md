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

### 2026-12-30 · A horned collar against the sun

- **Body**. Seed 33:5, the [first hunt](../../../context/creatures/first-hunt.md), with a full frill, brow horns and plates. Compare the [head study](../../first-hour/first-hunt/seed_33_5_head_after10.jpg) with the first charge from the road in Harrowgate.
- **Independent reading before the change**. From the player's camera, at 640 × 360 the approaching animal read as a dark disc with an orange speck. Only as it passed could the viewer identify the horns and understand what struck them.
- **Rule for grown skins with horns and a frill**. A 0.23 fill proportional to pigment lifts the shadows. A render probe with the three baked meshes showed that fill alone left the horns hard to separate from the cheek. At mesh load the same coat's bone shows through at the tips (90%), along the worn rim (63%) and on the back of the frill (55%). The front stays dark between the rays. Fade the rays below the cheek where they crowded into a jagged line. No change to the genome, geometry or damage window.
- **Check in play**. [Replay a charge](../../../context/creatures/exchange.md). Look for pale points against a barred shield from the front, then the lighter reverse as the animal bows. Repeat from the flank with the light behind the hunter. The probe used approximate lighting and omitted the separate eyes. It cannot establish how the opening reads in motion.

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
- **Second hand change (the coordinator's critique: the frill hardly visible, head like a wolf's, front narrow), 33:5 at 5 m, boxes in metres:**
  - *Frill:* plan disc 0.25 x 1.91 x 1.91 (thickness x wide x tall). Fans (the old flesh rule): plate 0.20 x 1.52 x 1.05 and a root 0.25 x 0.76 x 0.66. First collar: the plan's disc, 0.25 thick, upright. Now: the plan's full 1.91 x 1.91 disc, 0.51 thick (a rim), centred 0.9 behind the skull and leaned back `BredCollarLean` 0.07 turns (25 degrees; 0.16 turns lay it across the head like a hat). The drawn collar is the box: the grown skin followed it (no contour of its own).
  - *Head:* plan 0.76 x 0.61 x 0.61 (long, wide, deep). First collar: 1.14 x 0.91 x 0.91. Now 1.14 x 0.91 x 1.10: `BredHeadHeavy` 1.5 and the new `BredHeadDeep` 1.2 on the deep side; muzzle 0.70 x 0.35 x 0.35 (fans) to 1.05 x 0.53 x 0.64; jaw 0.46 to 1.27 long.
  - *Neck and chest:* new knob `BredCollarBody` 1.2: neck 0.46 to 0.65 and 0.52 across (base and top), shoulders 1.05 x 0.94 (plan) to 1.42 x 1.70 wide and deep.
  - *Teeth:* none came from `anatomy_of` (the bred growing has no teeth: it paints the mouth as a line); a rule now adds two fangs (decoration, named `tusk`) to the front of a collared hunter's muzzle, each 0.14 x 0.14 x 0.34 m (new knob `BredFang` 0.5 of the head's height; 0 none), for jaw Teeth, Fangs or Maw.
  - *Seen:* `seed_33_5_frill_head_after2.jpg`.
- **Generator-side reading, surface score:** the surface search's threat term `head` marked a frill wider than the head
  down by 1/3 (written because a frill had hidden 33:5's head). The owner's judgment reversed it: that term is now
  nought for a frill (a collar stands behind the skull and the face shows), so the 24 surface bodies may carry one.
  First time a judgment changed a score term.
- **Generator since changed to produce it:** yes, as a rule behind a knob, for frilled bodies that wear flesh by the
  gene or on the stand path (`flesh::collared`, `BredCollar`, `BredHeadHeavy`); the 24 rows are unchanged. The head
  weight is a constant multiplier for every collared body, not yet a function of size or diet (commit: the coordinator adds).

### 2026-12-27 · the surface table's weapons saturated (generator-side finding, before the owner saw it)
- **Bodies:** the first 24 of `bred_surface.rs`.
- **Seen as:** the table's genes, not yet a picture: horns on 21 of 24, tusks 18, spines 16, a beak 12, two or more
  weapon kinds on 21.
- **Judgment:** the coordinator's: variety of body type is wanted (lizards, crocodilians, moles), not a table of the same armed beast.
- **Hand change:** the `weapons` term in `surface::threat` was a sum of every weapon kind; it is now the best single
  kind minus 1/6 for each further kind, and the table's variety key (at most four of one) includes tail and the weapon
  set. Weapon kinds are scored equally (one of any kind is full marks), a very long neck costs 1/4 of the head term and a sail on the back 1/5 of the build term (the sheet showed slab sails and giraffe necks). After: horns 5, tusks 8, spines 16, a beak 6, two or more kinds 11.
- **Reading:** a threat score that adds weapons rewards loading every gene; a score that saturates at one kind lets
  the other terms (head, legs, build) pick between bodies. Still open: nearly all 24 are four-legged, hooved, long
  tailed and large, because the search has no sprawling, low or digging body to find; that is a vocabulary gap
  (stance, limb tips, spine flexion), not a score one.

### 2026-12-27 · the first surface sheet (S00..S08, `grown_sheet_surface_1.jpg`): planks, blocks, small heads, one stance
- **Bodies:** S00 to S08 of the first surface table (24 bodies, flesh on); 22 of 24 were `Stance::Level`, four-legged, hooved or clawed, long-tailed, large.
- **Judgment (the coordinator's reading for the owner):** (1) S01, S03, S04, S06, S07 have a flat-sided board for a trunk with square corners; (2) S06 and S07 carry a square block on a stalk, S04 and S05 a log along the spine, S00 a slab hood: parts the skin does not grow into anything; (3) heads are small beaks on thin necks (S01, S03, S04): no jaw or teeth; only S05 and S00 have a head with weight; (4) S08 drew as painted boxes; (5) all nine share one stance: nothing low and wide, nothing heavy-shouldered, nothing digging. S05 is the best of the nine.
- **Hand change (generator rules; numbers):**
  - *Planks:* the surface search keeps only bodies with menace `narrow` <= 1 and `hump` <= 1 (the sheet's planks were `narrow` 2 or 3, which sets the trunk's width to 0.55 or 0.40 of the plan's and its length up 30 to 45 per cent). `spine_height` <= 2.
  - *Blocks:* `Back::Sail`, `Back::Burden`, `Crown::Crest` and `Crown::Feelers` are not kept (the skin has no contour for them: they stay boxes). The skin was not changed to grow them.
  - *Heads:* flesh by the gene now gives every hunter (jaw Teeth, Fangs or Maw, not one of the 24 rows) the heavy head, the thicker neck and chest (x1.2) and two fangs a collared head has: head 0.76 x 0.61 x 0.61 m to 1.14 x 0.91 x 1.10 m at 5 m. A constant, not yet a function of size and diet.
  - *S08:* it drew as `PAINTED BOXES` because `stand-line-up.sh` read `S08` (and `U08`, `U09`, `S09`) as an octal number and baked nothing for it; fixed (`10#`). The bake itself was fine (547,681 bytes). Not a generator fault; the U08 and U09 tiles of the Underfall sheets 1 and 2 are boxes for the same reason.
  - *Variety:* the archive holds one body per cell AND stance (level, upright, low-slung), and the table takes at most half level bodies: stances 22/0/2 level/upright/low before; 12/4/8 after. Weapon kinds counted: horns 21, tusks 18, spines 16, beak 12 (two or more kinds 21) at the start; horns 5, tusks 13, spines 1, beak 2 (two or more 5) now.
- **Reading:** the threat score alone picks one beast; variety and a round, solid trunk are not in it. Evidence (not tested in the skin) that (a) the skin's Barrel contour does not round a trunk box much deeper than wide (a flat-sided slab), so `narrow` is a gene to limit, or the contour to change; (b) back and crown kinds the skin does not grow must stay off any table a person looks at, or be grown; (c) the archive key needs a body-type axis (stance now; leg count, tail and trunk proportions next).

### 2026-12-27 · the re-shot surface sheet: tails, square trunks, a biped, teeth, S05's collar
- **Bodies:** S00 to S08 of the judged table (commit 4018e588); S02, S05, S06 named; 33:5 for the collar.
- **Judgment (the coordinator's reading for the owner):** tails end in a thick cut-off tube pointing up and back (S00, S05, S02); trunks of S03, S04, S06, S07 keep a box edge along the back and shoulder; S06 is an upright biped with a box torso; S02's hind end is an unformed lump on a thin leg; teeth show on none; S05's collar is what 33:5's should look like from the side.
- **Hand change (rules and numbers):**
  - *Tails:* the skin gave each of a tail's three boxes a Whip taper of its own (width 1.0 at the root of each, 0.18 at its end), so the chain was three tapers end to end and a `Club` tip a blunt block. `bred.rs` `contour_of` now gives them one chain (`Contour::span`): "tail" 0 to 0.40, "tail, middle" 0.40 to 0.75, "tail tip" 0.75 to 1.0, so the Whip's width runs 1.00 to 0.18 once, root to tip. The surface search no longer keeps a `TailTip::Club`.
  - *Trunks:* the skin's trunk boxes (haunch, barrel, shoulders, segment, rump, thorax) were a plain Barrel: its cross-section is the box's own ellipse pulled 0.3 toward a circle and nothing drawn in at the ends, so a deep box of a trunk is a can with flat caps and square corners where a deeper box meets a shallower one. They now use the Brackenmaw's rule (`brackenmaw.rs`): `Contour::of(Kind::Barrel).fat(0.55).rounded(0.9, 0.42)` (round 0.9, ends drawn in 0.42). This changes every bred body that is baked from now on; the nine committed `assets/bred/*.bred` files are stale against the builder already and are not re-baked, so their look is unchanged until the coordinator re-bakes them.
  - *S06:* the surface search no longer keeps `Stance::Upright` (the sheet's biped with a box torso). Stances are now level 12 and low-slung 12.
  - *Teeth:* the fangs I added were 0.14 x 0.14 x 0.34 m and are not visible: the skin's smooth union (`BLEND` 0.55 of the median part's thickness, 0.11 to 0.2 m here) absorbs a thing that thin into the jaw, and its colour is blended with the jaw's across the parts it weights. Made 1/6 of the head's length wide (0.19 m) and `BredFang` 0.9 of its height (0.9 m of a 1.1 m head), to be seen on the next sheet.
  - *Collar:* the collar was centred at the head's own height (box top 0.16 m over the head's top) because it was stood along the head's "up", which swings back on a raised head. S05 (old table): collar box 0.64 x 2.39 x 2.39, head 1.44 x 1.15 x 1.38, collar centre 0.51 m behind the head's centre and 0.63 m (0.91 of the head's half-height) above it, top 1.17 m over the head's top, lean 25 degrees. 33:5: collar 0.51 x 1.91 x 1.91, head 1.14 x 0.91 x 1.10; the ratio of collar size to head matches (1.73 vs 1.74). Rule: stood in the world's up, centre `BredCollarRise` 0.9 head half-heights over the skull's centre (new knob), tipped back `BredCollarLean` 0.07 turns. 33:5 collar centre y 3.08 to 3.35, box top 3.79 to 4.32 (drawn 3.84 to 4.36), top over the head's top 0.16 to 0.69 m. Not pushed past S05's ratio.
  - *Not done:* S02's unformed hind end (haunch and rump cut on a low-slung body) is not mended.
- **Reading:** (a) a skin rule for a trunk's roundness and a tail's taper was missing for bred bodies, though the hand-made creature had it (the Brackenmaw): evidence that a bred body should inherit the hand-made contours by part kind; (b) a collar must be placed in the body's frame (the world's up), not the head's; (c) a feature thinner than the skin's blend radius (a fang, a thin rim) vanishes; features need a minimum size of about the blend radius.

### 2026-12-27 · 33:5's collar again: "More like the original, spreading out wide"
- **Body:** 33:5 at 5 m, collar after the world-up placement (`seed_33_5_frill_head_after3.jpg`).
- **Judgment (the owner):** "More like the original, spreading out wide." The original is the box picture they chose (plan frill, 1.91 m disc, about three times the head's width face-on).
- **Measured (rest boxes and a baked mesh, side to side across the body):** plan, no flesh: collar box 1.91 wide, drawn 2.32 m (vertices that belong to the frill), head drawn 0.70 m: 3.3 times the head. After3: collar box 1.91 wide, drawn 1.89 m, head drawn 1.12 m (the head was made heavier: 0.61 to 0.91 box width): 1.7 times. The collar was not squeezed, turned edge-on or cut by the skin (its width axis was across the body, drawn = box); the ratio fell because the head grew 1.6 times and the collar did not.
- **Hand change (rule):** the collar's width is `BredCollarSpread` (new knob, 3.0) times its head's own width after the heavy-head cut, never less than the plan's: 0.457 x 3 = 1.37 half-width (2.74 m box, from 1.91). After4: box 2.74 wide, drawn 2.58 m, head drawn 1.12 m: 2.3 times the drawn head (2.8 times the head box's 0.91 m). Height stays the plan's 1.91 m, placed `BredCollarRise` 0.9 head half-heights over the skull; lean 0.07 turns. Pictures: `seed_33_5_frill_head_after4.jpg` (the original, painted boxes, is the fourth tile).
- **Reading:** a collar's size must be a function of its head's size (a ratio of about three), not an absolute copied from the plan: when a rule makes the head heavier the collar has to grow with it. Unaided, the generator would have had to take the collar's width and height from the plan as ratios of the head (collar width / head width about 3.3 in the plan), and the flesh rule would have had to keep that ratio when it scaled the head.

### 2026-12-27 · the first hunt's eyes and head (33:5, after4)
- **Body:** 33:5 at 5 m with the upright collar three times its head's width (`seed_33_5_frill_head_after4.jpg`).
- **Judgment (the owner):** "The first hunt needs its eyes fixed so they aren't on the frill and its head lowered. It's probably fine otherwise."
- **Eyes, measured:** the grown skin places an eye at the head box's centre plus 0.1 of its length forward, 0.16 of its depth up, and out sideways to where the skin is (`bredskin::eye_out`, a share of the box's width). It took the widest skin of ANY part near that place, so the 2.74 m collar standing just behind the skull was measured as the face: eye out 1.00 of the head box's width (on the collar's edge). Now only vertices belonging to the head's own part are read: 0.59 (on the face). Rule: an eye sits on the head's own skin, never on a part that stands near it.
- **Head, measured (rest boxes, 5 m body, y up):** shoulders top 3.05 m. Before: head centre 3.08 (0.03 above the shoulder top), head top 3.85. Now: head centre 2.73 (0.33 below the shoulder top), head top 3.47, muzzle forward. By a new knob `BredHeadCarry` 0.05 turns (18 degrees) taken off a collared head's neck pitch (`build.rs`, `flesh::collared`); 0.08 turns put the head at 2.49 m but pointed the muzzle at the ground like an elephant's, so 0.05 was kept.
- **Fangs:** hard-joined (the skin's `digits`, 0.05 m union, not the body's smooth blend of 0.11 to 0.2 m) at 0.5 of the head's height; not visible in the close views (`seed_33_5_teeth.jpg`). Cause not found: either the muzzle covers them or they are not reaching the skin. Open.
- **Reading:** the skin must read a feature's position from its own part, not from the nearest skin; a collared body's head needs a carriage rule (the genome raises it on a long neck: head centre level with the shoulder top).

### 2026-12-27 · 33:5's muzzle pointed at the sky (after5)
- **Body:** 33:5 at 5 m after the eyes and head-height fix (`seed_33_5_frill_head_after5.jpg`).
- **Judgment (the coordinator's reading for the owner):** the head's centre is lower but the muzzle points up at 20 to 30 degrees in every view: it reads as howling or sniffing the air, not as a head lowered.
- **Measured:** the head box's long axis was 26.6 degrees above horizontal (axis y 0.447) before; the neck's pitch carries the head up and the flesh rule's `level` and `look_ahead` only cut what is past a limit.
- **Hand change (rule):** a collared head's own pitch is set by `flesh::nose`: every part on the head's bone except the collar is turned to `BredHeadNose` below level along the way it already faces (new knob, 0.03 turns = 10.8 degrees nose-down; 0 turns the rule off). After: -10.8 degrees (axis y -0.187). Pictures: `seed_33_5_frill_head_after6.jpg`, `seed_33_5_head_after6.jpg`.
- **Reading:** a head's pitch is not the neck's: the genome gives a neck pitch and a head that follows it; a rule for a hunter's carriage has to set the head level or down on its own, as the hand-made creatures do.

### 2026-12-27 · 33:5 after6: frill vertical, horns, front-heavy
- **Body:** 33:5 at 5 m (`seed_33_5_frill_head_after6.jpg`).
- **Judgment (the owner):** "A little lower so the frill is vertical. This is a charging beast so give it horns. Its shoulders are large but its hind legs are smaller, like a buffalo or something that digs, implying it may (may) rear and slam too. Other than that, I think it looks fine for a first cut."
- **Hand change (rules and numbers, 33:5 at 5 m):**
  - *Frill vertical:* the collar plate's normal had y 0.426 (25.2 degrees back from vertical) from `BredCollarLean` 0.07 turns; the default is now 0 (the plate stands vertical in the world whatever the head's pitch): normal y 0.000. `BredHeadCarry` 0.05 to 0.063 turns (a little lower). The head's muzzle stays -10.8 degrees.
  - *Fang removed:* `BredFang` default 0 (the rule is off; the hanging lump was a single round-ended peg 0.19 x 0.34 m rooted at the muzzle front).
  - *Horns:* a collared body with no horn genes is given a brow pair by the builder (`build.rs`: horns 1, `horn_len` 2, `horn_rise` 2, `horn_out` 1): on the brow, forward, slightly out, each about 1.14 m long (a head length of the heavy head) and 0.15 m thick at the base, pointed and hard-joined in the skin (three capsules of decreasing radius, `grown.rs`), pale by their part name. The head's turn to its nose-down pitch now rotates horns with it (rigidly about the head's bone). Alternative: `BredNoseHorn` 1 adds a third horn on the nose (`seed_33_5_nosehorn.jpg`).
  - *Front-heavy build:* `stand::front_heavy` (dev knob `BredFrontHeavy` 1.0) for a frilled body: fore pairs' girth x 1.25 (0.621 to 0.776 of the body), hind pairs' length x 0.83 (0.341 to 0.284) and girth x 0.75 (0.670 to 0.503), and a menace `hump` of 2: the shoulders box is deeper and raised (its top 0.90 to 1.66 in the trunk's local frame), the haunch box lower (0.41 to -0.02), so the back slopes to the hips. The genes that carry it already exist (`limbs[station].length/girth`, `menace.hump`); only the setting is new, and it is applied to the stand pick, not to the genome table. For a generator to make it again, a "front-heavy charger" is hump 2 plus fore girth > hind girth by a third plus hind length < fore.
- **Reading:** the owner's charger is a body plan: horns on the brow, a collar standing up, shoulders over hips. A rule for movers that charge should set those together.
- **Owed (not built):** "may rear and slam": a possible move after the charge, in the fight's move list; see `surface.md`.

### 2026-12-28 · 33:5 after the owner's "tilt and horns only"
- **Body:** 33:5, grown, flesh by rule. After6 was the state the owner liked ("probably fine"); after7 added a front-heavy
  build (`BredFrontHeavy` 1.0) the owner never asked for, and the animal and its colour changed.
- **Judgment (the owner):** "All you were supposed to do was lower its head and frill, as in tilt them down, and add
  horns. This doesn't even look like the same animal ... one number tweak (head pitch) and a few minor inclusions for
  horns ... And no color change."
- **Hand change, as numbers:** `BredFrontHeavy` 1.0 to 0 (off); `BredHeadCarry` 0.05 to 0.063 turns (head centre
  about 0.10 m lower, 2.73 to 2.63 m); `BredCollarLean` 0.07 to 0 (the plate stands vertical); a brow pair of horns
  on a collared body with no horn genes (horns 1, `horn_len` 3, `horn_rise` 2, `horn_out` 1; about 1.72 m each, 0.4 of the
  head's half-size thick), pale and hard-joined; `BredFang` 0.
- **Reading:** a judgment about one trait must change only that trait: a body plan knob must never default on for a
  stood pick. The coat is derived from the genome's fingerprint, so any new gene recolours every animal: a generator
  fault to mend by rule later (the coat should come from the genes that mean colour or habitat, not from all of them).
  Until then `coat_of_genome` hashes the genome with the menace genes cleared.

# 0042 brief -- three abilities per class: early, mid, late

The lead's brief to the five class workers (2026-12-22). Read it whole before
starting.

## What the owner asked for

> Good looking concept art and theory crafting for 3 abilities per class. Aim
> for an early, mid, and late game ability. Think big Avatar the Last Airbender
> combos (full moon / avatar state / Sozen's comet) for later game. Think late
> game magic bosses for late game spells. Draw inspiration from MapleStory and
> Ragnarok Online for spells too. Think Dark Souls bosses for late game melee.

Inspiration means the *feeling and scale*, never a copy: no named spell, boss,
character, look or composition lifted from those games. Every ability is this
game's own, made from this class's own law.

## Read first

1. [`../0041_the_ability_layer.md`](../0041_the_ability_layer.md) -- the
   ability layer. **Its §2 (the owner's answers) is law.** The rest is
   direction.
2. Your class's documents (named in your prompt), and its section of
   [`../0039_class_advancement.md`](../0039_class_advancement.md).
3. [`../../cast-look.md`](../../cast-look.md) and `art/<class>/outfit.py` for
   how your class looks; [`../../README.md`](../../README.md) §1 for the frame.
4. Skim [`/CLAUDE.md`](../../../../CLAUDE.md)'s aiming table: the six ways an
   ability is pointed.

## The three tiers

- **Early** -- the first ability a player is given in the first class stage. Small
  enough to learn in one fight, and it *teaches* the tie to the clicks: a player
  who uses it well has learned something about the core loop. Today's `Q`/`E`
  beefed up are the template (0041 §2), and a fine source for this tier.
- **Mid** -- the subclass-stage plateau. It changes *how the class wants to
  play* for a while: a different objective for the clicks, a new rhythm.
- **Late** -- spectacle and power. Think the *scale* of Avatar's biggest moments
  (the full moon, the Avatar State, Sozen's comet): a fighter suddenly enormous, a
  sky changed. For spells, the screen a late-game magic boss fills; for melee, the
  weight and reach of a late Dark Souls boss's moves.

**Correction from the owner (2026-12-22):** conditions are *not* what makes an
ability late. "Conditions are a separate thing, and we can make abilities
conditional at any power level when thematic, engaging, and fun." A late
ability is late because it is big. A condition belongs on an ability of any
tier only where it earns its place. The world's magic clustered by place
remains one avenue among many.

## The rules every ability keeps

- **It ties back to the three clicks.** 0041 §3b's ties: refund, fed, anchored,
  shaped, opened. Prefer anchored, shaped and opened: they give the clicks a
  different *objective*, not just more fuel. Name the tie.
- **It names its currency** (0041 §3a): hits, time survived (a cooldown), things
  in the world, or a bar. The limiter is chosen for this ability's purpose.
- **Front-loaded unconditional power is rare, absent, or costly.** Abilities
  start a fight empty or nearly so unless you argue otherwise.
- **Readiness shows on the body**, not on a hotbar. Say how.
- **It is pointed by one of the six aim kinds** (grounded, skillshot, swing,
  behind, at the mechanic, racing). If none fits, say so plainly.
- **Versus is an open loadout fixed for the match.** Say what facing it is like.
- Creatures follow the classes' rules: a line on what a creature version would
  look like is welcome.

## Round 1 -- ideas (do this now)

Invent **at least three competing candidates per tier** (nine or more), as
different from each other as you can make them. Then **pick one per tier** and
say why. Per candidate, briefly:

- **Name**, and a one-line fantasy.
- **What it does**, in plain words and rough numbers (size, duration, limit).
- **Tie** to the clicks, **currency**, **aim kind**.
- **The picture**: what the screen looks like at its peak, in a sentence or two.
- **Facing it**: the counterplay, in versus and from a creature.

Write it to `docs/design/exploration/0042_ability_concepts/<class>.md`, plain
words, no jargon without a gloss, about 1500-2500 words. **No art yet. Do not
touch code, other documents, or git.** Then reply with a short summary: your
three picks and one line each, plus the strongest candidate you did *not* pick.

## Round 2 -- concept art (only when the lead says go)

The lead will review your picks and send changes. Then: one painted concept
illustration per picked ability, **1600 x 900**, saved as
`docs/design/exploration/0042_ability_concepts/<class>_<tier>.jpg`
(quality ~88, keep each under ~600 KB).

How to make them: draw on an HTML `<canvas>` (or SVG) in a single self-contained
HTML file kept beside the images as `<class>_<tier>.html`, and render it with
the pre-installed Playwright (`require('playwright')`, `chromium.launch()`,
viewport 1600 x 900, deviceScaleFactor 1), then convert to JPG (Python PIL is
installed). Do not install Playwright or download anything.

What "good looking" means here:

- **A painting, not a diagram.** Atmospheric sky and ground with depth (haze,
  value falling off with distance), a strong light source, rim light on the
  figure, additive glow for magic (`globalCompositeOperation = 'lighter'`),
  particles, motion streaks, layered translucent shapes. Many small strokes beat
  a few big flat fills. No text labels, arrows or UI on the picture.
- **Composition:** the peak moment, seen roughly from a third-person camera
  behind or beside the fighter. The fighter small against the effect where the
  ability is huge (late tier especially) to sell scale. A clear focal point,
  a dark/light read at thumbnail size.
- **The class's own look**: its palette and silhouette from `outfit.py` and
  `cast-look.md`, as a readable figure (silhouette with rim light is fine).
- **Look at your own render** (Read the JPG) and do at least two passes of
  improvement before you call it done. If it looks like clip art, it is not done.

Add to your `<class>.md` a section per picked ability with its image and a
caption, and reply with the image paths and one honest line per image on its
weakest point.

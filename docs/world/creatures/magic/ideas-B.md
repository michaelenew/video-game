# Magic in the body plan -- ideas B (fight and readability)

Status: ideation, not specification. Nothing here is built, and no genome
field exists yet. Written against [monster-design.md](../../../design/monster-design.md)
(M1-M6), the bestiary's fairness contract ([bestiary.md](../../../design/bestiary.md)),
and the player kits in [elementalist-v2](../../../design/elementalist-v2.md),
[blood-mage](../../../design/blood-mage.md),
[shadow-reaver-v2](../../../design/shadow-reaver-v2.md) and
[dual-mage-v2](../../../design/dual-mage-v2.md).

## The one line

**A creature's magic is read off its silhouette and its colour before it
acts, and the same school always means the same shape and the same hue.**
A player who has met one earth creature should recognise the next one from
across the arena, and know which of its three stamps to step off.

## What the code already gives us

- Genome parts that can carry a mark: `Crown` (`None`, `Horns`, `Crest`,
  `Feelers`, `Frill`), `Back` (`Plain`, `Ridge`, `Sacs`, `Burden`, `Sail`),
  `Hide` (`Skin`, `Fur`, `Plates`, `Shell`, `Chitin`, `Feathers`, `Slick`),
  `TailTip` (`Plain`, `Club`, `Blade`, `Sting`), `Jaw` (`Beak`, `Fangs`,
  `Mandibles`, `Maw`), and `Role` on each limb pair (`Walk`, `Strike`, `Both`,
  `Wing`). `Back::Sacs` already means "something soft that can be torn", which
  is the blood and fire throat sac almost for free.
- Colours the game already uses for these schools: `EMBER` (0.62, 0.24, 0.12)
  in the HUD and `[0.88, 0.42, 0.18]` in `stages.rs`; `BLOOD_EDGE` (0.55, 0.05,
  0.08) in `blades.rs`; `DARK` (0.58, 0.36, 0.95) and `LIGHT` (1.0, 0.89, 0.52)
  in the HUD; `SHADOW_TINT` (0.48, 0.40, 0.90) and `LIGHT_TINT` (1.0, 0.95, 0.80)
  in `main.rs`; the stone ramp in `crates/look/src/swatch.rs`; the crystal
  cyan (0.42, 0.82, 0.96) in `crates/look/src/crystal.rs`. Two of these are
  near-collisions (`DARK` and `SHADOW_TINT` are both violet), and this doc
  resolves that below.
- Effect textures that already exist: `fx::ember_texture`, `fx::blood_texture`,
  and the shadow-skin path in `main.rs`. A school's indicator should reuse one
  of these, not a new texture per creature.

## Rules for every school

**R1. One silhouette grammar per school.** Each school has a shape rule that
every indicator obeys, so that a new indicator still reads as that school.
Shapes are listed under each school below.

**R2. One hue per school, lit.** Judge every swatch through `palette::lit`, not
as albedo (the art direction's own rule). A school's hue appears only on its
magic. It never colours the body's plates, fur or shell, so the eye learns that
the glow is the threat.

**R3. Indicators are chosen, not decorated.** Each creature gets a school and,
from its body, a *set* of indicators: 4-5 distinct forms per school, and a
deterministic rule for which one a given body gets (see "choosing" under each
school). The rule is a function of the genome, so a rollback draws the same
body (`breed` is deterministic).

**R4. Every attack has a visible windup of at least a human reaction**
(bestiary: the floor, not a suggestion), and the windup is drawn on the part
that makes the attack. A stamp is seen in the leg before the ground moves. A
spit is seen in the sac before the spit.

**R5. The answer is named.** Each attack below states what the player does:
*dodge* (leave the line), *block* (a planted stone, a shield, a shadow to
stand behind), *cover* (a structure between), or *distance* (the reach of the
attack is past where the player stands). A school with no answer for one of its
attacks fails M2.

**R6. Visible on the ground, not only on the body.** Where a school's attack
has a reach or a path, that reach is laid on the floor for the windup: a line,
a ring, a cone of marks. The floor marker is part of the indicator; the
renderer's floor markers already exist for this (`aim::on_screen` is the
report's basis).

---

## Earth (stone, quake)

**Silhouette and colour.** Blocky, faceted, stacked. Plates that look quarried
rather than grown; shoulders that read as set stone. Colour: the stone ramp,
umber to grey, with a single pale-ochre fracture glow along seams. The ochre
is the only lit part; everything else is stone.

**Variety, five indicators:**
1. **Pauldron slabs** -- flat stone plates over each shoulder (the joint where a
   Strike limb meets the body).
2. **Broken-prism crown** -- a crown of faceted, split spikes in place of horns.
   Only when `Crown::Horns` is rolled.
3. **Seam-glow flank** -- ochre fault lines running down the flanks, on any
   Plates or Shell hide.
4. **Quarried back-slab** -- a flat stone slab on the back, on a body with
   `Back::Burden` or `Back::Ridge` (the ridge becomes stones).
5. **Stilt pads** -- stone-capped foot pads on the feet of a Walk or Both limb
   that is `Build::Column`, so a heavy body reads as planted.

**Choosing.** Strike limbs take pauldron slabs. Walk limbs on a body above
the median size take stilt pads; below it, they take nothing (a small body
with a glow flank is already enough). The crown indicator needs horns, so a
body with `Crown::None` uses the quarried back-slab instead. A body with
`Plates` hide uses seam-glow; a `Skin` or `Fur` body does not, and gets the
pauldron alone. This gives every earth body one indicator on the limbs and one
on the body, never more than two.

**Attacks.**
- **Quake stamp (Both limb).** Windup: the foot lifts and holds, the seams on
  that leg brighten over the windup. On the floor, a ochre line runs out from
  the foot toward the target, the length of the stamp's reach. Answer:
  *dodge*, step off the line (the line is the only danger, so it is a
  one-direction sidestep). Origin: the foot.
- **Thrown slab (Strike limb).** Windup: a limb cups a slab held against the
  pauldron, and the slab's seam glows. Flight is a visible arc whose apex is
  drawn on the floor as a shadow ring. Answer: *cover* behind a planted stone,
  or *distance* -- past the arc's far end. Origin: the shoulder.
- **Fault burst (ground attack, from `Burrow::Always`).** The ground swells
  along the creature's path under the floor (the drift pattern), and the
  surfacing point shows a seam crack opening for a beat before it bites. Answer:
  *dodge* the crack's direction, which the crack shows. Origin: the mouth.

**Behaviour.** Stays on the ground and walks heavy, with a long pause after
each stamp to re-plant (so the stamp is punishable). A slab-thrower backs off to
keep a planted stone between itself and the fighter, and throws from behind
it, which the fight teaches: it will not walk through a fighter's own cover.

---

## Air (gale, wing)

**Silhouette and colour.** Long, streamlined, with fans and vanes. Feathered
or membrane wings held out, a sail, a trailing vane. Colour: pale cyan-white
with a faint blue cast (the crystal cyan taken paler), and streaks that trail
off the edges. The streaks are the only moving part of the indicator.

**Variety, five indicators:**
1. **Feathered wing-fans** -- wing limbs (`Role::Wing`) fanned out at the tip.
2. **Sail back** -- `Back::Sail`, which is already the air school's shape.
3. **Gale crest** -- a crest of short feathers, on `Crown::Crest`.
4. **Vane tail** -- `TailTip::Blade` drawn as a flat vane that turns with the
   wind (it rotates toward the target during a dive windup).
5. **Bellows throat** -- a pale throat sac (`Back::Sacs` moved to the throat)
   that inflates before a gust.

**Choosing.** A body with a Wing pair takes wing-fans and nothing on its limbs.
A body without wings takes a vane tail (if it has a tail) and a gale crest (if
`Crown::Crest`). Only `Back::Sail` and the bellows are for bodies with neither
wings nor a crest. A body with `Feathers` hide gets the streak colour on its
flanks; other hides get none, so feathers and air never both spend the body.

**Attacks.**
- **Gust (bellows).** Windup: the throat sac swells over the windup, and the
  floor in front shows a cone of streaks. The cone is a push, not a damage
  area: it moves the fighter and pins them against walls. Answer: *cover* --
  stand behind any stone wider than the fighter; or *dodge* out of the cone's
  width, which is drawn. Origin: the throat.
- **Dive (Wing pair).** Windup: the creature rises and holds at height, and its
  shadow is drawn on the floor under it, moving onto the fighter. The shadow
  is the telegraph. Answer: *dodge* sideways out of the shadow's landing square
  before the drop begins; once it has landed, it is grounded for a beat. Origin:
  the wings.
- **Vortex (`Role::Wing` with a vane tail).** Windup: the vane turns through a
  full circle, and streaks ring the creature at its own height. The ring is the
  reach. Answer: *distance* -- stay out of the ring's radius, or *block*
  behind a structure if it is close. Origin: the tail.

**Behaviour.** Circles at range, above the fighter's line of sight, and stalks:
it does not close, it waits for the fighter to step into a gap. A gale creature
that has a wing pair will hover at a height the player can see the shadow of,
so its position is always readable from the ground.

---

## Fire (ember, cinder)

**Silhouette and colour.** Long, tapering, with a flame's taper toward the
tail and the throat. Vents along the flanks, a heat-shimmer around the horns.
Colour: `EMBER` (0.62, 0.24, 0.12) at the body, shading to the orange of
`stages.rs` (0.88, 0.42, 0.18) at the glow. The glow is always lit by the body's
own heat, so fire is the one school whose indicator is brighter than the body.

**Variety, five indicators:**
1. **Ember-vented flanks** -- slits along the flank that glow orange.
2. **Smouldering throat sac** -- `Back::Sacs` on the throat, which glows and
   swells before a spit.
3. **Heat-shimmer horns** -- on `Crown::Horns`, a shimmer above the horns.
4. **Cinder-shedding tail** -- `TailTip::Club` or `Sting` that sheds sparks as
   it moves.
5. **Cracked-hide glow** -- on `Plates` or `Chitin`, the seams glow.

**Choosing.** The throat sac only goes on a body with a throat (a Forward or a
Raised head). Horns and the cinder tail go together only when the body has a
tail that is not `Tail::None`; otherwise the horns take the shimmer alone. A
body with `Plates` or `Chitin` takes the cracked-hide glow. Flanks go on a
body with room: when the back has a `Sacs` or `Burden` load, the flanks are
kept clear so the load can be read.

**Attacks.**
- **Spit (throat sac).** Windup: the sac swells and glows over the windup. Its
  ground target is a small orange disc on the floor, which grows over the
  windup and marks where the spit lands. Answer: *dodge* out of the disc, or
  *block* with a planted stone. Origin: the throat.
- **Breath cone (the jaw).** Windup: the flank vents open one after another
  from front to back, and the floor in front is drawn with ember lines. The
  cone is the reach. Answer: *distance* -- stand past the cone's far end, or
  *cover* behind a stone. Origin: the mouth.
- **Flare (`Both` limb stamp, cinder tail).** Windup: the whole creature brightens
  and a ring is drawn on the floor. On the stamp, cinders fall in the ring, and
  the ring stays as a scorch for a few seconds (a hazard, not the hit). Answer:
  *dodge* out of the ring before the stamp. Origin: the foot.

**Behaviour.** Leaves scorch marks where it walks, and those marks persist and
read as the path it has taken. A fire creature that has been hit more often
brightens its flanks, so the player can see how close it is to its breath.

---

## Water (only if it fits)

Water is optional. It fits as the counter-school to fire, and as the school
for a Water-medium creature; without that role it adds a sixth colour the
player has to learn for little gain. If it is built, its vocabulary is:
**fluid and dripping**, with sheet-like fins, a gill frill (`Crown::Frill`), a
dripping tail, and a teal-to-deep-blue sheen (the crystal cyan taken darker).
Its indicators are a gill frill, sheet fins, a bubble crest, a dripping tail
and a sheen hide. Attacks: a **spray jet** (windup shown as the gills flaring,
a cone on the floor), an **undertow** (a pull shown as a current line on the
floor, answered by a sidestep or a planted stone), and a **surge** (a wave ring
from a dive, answer *distance*). Behaviour: submerges and surfaces, readable
because the sheen goes under the floor line.

---

## Light (gold, lens)

**Silhouette and colour.** Radial and symmetrical: halos, rays, facets that
catch. Colour: `LIGHT` (1.0, 0.89, 0.52) and `LIGHT_TINT` (1.0, 0.95, 0.80),
gold-white. Light is the only school whose indicator is a *flash* as well as a
glow, so its windup is the brightest thing on the screen.

**Variety, five indicators:**
1. **Halo crown** -- a flat ring of light behind the head (a `Crown::Frill`
   drawn as a ring rather than a plate).
2. **Facet hide** -- `Hide::Chitin` with the facets lit gold.
3. **Lantern sacs** -- `Back::Sacs` drawn as lit lanterns.
4. **Beam horns** -- `Crown::Horns` glowing from the tips.
5. **Ray feelers** -- `Crown::Feelers` with a gold tip on each stalk.

**Choosing.** Light takes the halo on any body with a head that has room above
it. A body with `Crown::Horns` takes beam horns; `Feelers` take ray tips. A
body with `Chitin` takes facets. Lantern sacs go on a body with a back load;
they are the only light indicator that can sit on the back, so a body with
both a load and a halo has the lanterns on the load and nothing on the back
besides.

**Attacks.**
- **Sunburst (halo).** Windup: the halo brightens and the rays are drawn on the
  floor outward from the creature. The flash comes at the end of the windup,
  and is bright enough to dazzle, so it is telegraphed by a visible build-up,
  not a sudden flash (M1). Answer: *distance* -- the rays are the reach; or
  *dodge* sideways out of the burst's ring. Origin: the halo.
- **Lance (beam horns).** Windup: a thin gold line is drawn on the floor from
  the horn tips toward the fighter, and it stays for the windup's length. The
  line is the path. Answer: *dodge* off the line, or *cover* behind a stone.
  Origin: the horn.
- **Motes (lantern sacs).** Windup: motes gather at the lanterns and drift out.
  They fall in a pattern, and the floor shows the landing circles before the
  fall. Answer: *dodge* out of the marked circles. Origin: the back.

**Behaviour.** Keeps its light between itself and the fighter, so it appears
from the glare. It wakes its halo as it notices the fighter, and a dimmer halo
means it is not yet aware. The halo's brightness is the awareness indicator,
which is readable from the far side of a place.

---

## Dark (violet-black, void)

**Silhouette and colour.** Shapes with holes: cut-out plates, absent eyes,
fins that look like gaps. Dark is drawn as *missing light*, not as a glowing
black. Colour: `DARK` (0.58, 0.36, 0.95), a violet, which goes near-black where
the void is. The void is a flat region of no light, not a colour.

**Variety, five indicators:**
1. **Void-cut plates** -- holes in `Plates` or `Shell`, drawn as flat dark
   discs in the hide.
2. **Ink fins** -- `Hide::Slick` or fins drawn as dark sheets.
3. **Eye cavities** -- black eye-sockets, drawn flat (no lit pupil).
4. **Shade crest** -- `Crown::Crest` drawn flat black with no highlight.
5. **Trailing smear** -- a dark trail from the tail tip (`TailTip::Blade`).

**Choosing.** Void-cut plates need `Plates` or `Shell`. Ink fins need a Wing
pair or a `Slick` hide. Eye cavities go on any body with a head: they are the
dark school's default, so a dark body always has one. A shade crest needs
`Crown::Crest`. A trailing smear needs a tail. A body takes at most two of
these, and the eye cavities count as one.

**Attacks.**
- **Eclipse (void-cut plates).** Windup: a dark disc is drawn on the floor
  around the creature, expanding over the windup, and the light inside the
  disc goes out (the floor loses its lit colour). It is a reach, not a hit.
  Answer: *distance* -- stand outside the disc's radius, which is drawn.
  Origin: the body.
- **Drain (jaw).** Windup: dark tendrils are drawn from the mouth toward the
  fighter, held for the windup. The tendrils are the path, and they are stopped
  by any solid thing between them and the creature. Answer: *cover* -- a stone
  between, which the tendril's own line makes visible. Origin: the mouth.
- **Lunge (Both limb, trailing smear).** Windup: the creature sinks into the
  dark, and the smear marks the path it will take to the fighter. Answer:
  *dodge* off the smear's line. Origin: the tail.

**Behaviour.** Hides in the unlit parts of a place and steps out of them: its
silhouette is visible only when it is in a lit area, so the player learns to
check the dark patches. It is the school whose *approach* is most dangerous,
and its readability comes from the eye cavities, not the attacks.

---

## Blood (crimson, weeping)

**Silhouette and colour.** Wet, soft, with seams that weep. Sacs, pouches, and
fine translucent veins across a fin. Colour: `BLOOD_EDGE` (0.55, 0.05, 0.08), a
dark crimson, and a brighter edge where it is wet. The drops are the moving
part.

**Variety, five indicators:**
1. **Weeping seams** -- seams on any `Plates`, `Shell` or `Chitin` hide that
   drip crimson.
2. **Clotted throat pouch** -- `Back::Sacs`, moved to the throat, as a bulging
   pouch.
3. **Veined fins** -- `Hide::Slick` or fins, with a crimson vein pattern.
4. **Spine blood-tips** -- `Back::Ridge` spines with a drop at each tip.
5. **Reaping blade tail** -- `TailTip::Blade`, with a crimson edge.

**Choosing.** A body with `Slick` or a fin takes veined fins. Seams need an
armoured hide. The throat pouch needs a throat. Spine tips need a ridge. The
reaping blade needs a tail. The pouch is the one indicator every blood body
has, if it has a throat: the blood school's default is that a creature that
bleeds has a place where the blood is kept.

**Attacks.**
- **Haemorrhage (jaw).** Windup: the jaw opens and the pouch swells. The bite,
  when it lands, leaves a trail of crimson drops on the floor. The trail is the
  marker: it is where the fighter bled, and stepping in it is the danger (a
  pool that pulls back to the creature). Answer: *dodge* the bite, or *cover*.
  Origin: the mouth.
- **Reap (`Blade` tail).** Windup: the tail is raised over the back (the
  `Raised` tail), and the blade's edge is drawn on the floor as a crimson arc.
  The arc is the reach. Answer: *distance* -- stand past the arc. Origin: the
  tail.
- **Pool (`Both` limb).** Windup: the foot presses a seam and a pool of crimson
  opens on the floor, in front of the creature, which grows over the windup.
  The pool does not hit; it pulls the creature's own blood back if the
  fighter stands in it. Answer: *dodge* out of the pool before it closes.
  Origin: the foot.

**Behaviour.** Heals from blood on the floor: where its hits have spilled
crimson, the creature draws it back, so a fight that has left pools is a fight
the creature is winning on the ground. Its pulse brightens as it loses blood,
and the brighter the pulse, the nearer the creature is to its Reap.

---

## Shadow (silhouette copies)

**Silhouette and colour.** Ghostly, displaced, copied. The shadow is always a
second outline, offset from the body, drawn in the violet of `SHADOW_TINT`
(0.48, 0.40, 0.90) at low alpha, and sometimes a second body. Shadow is the
school of the copy: its indicator is the *gap* between the body and its shadow,
and that gap is how the player reads it.

**Variety, five indicators:**
1. **Lagging limbs** -- one limb pair drawn as a shadow that lags behind the
   real limb (the shadow's limb is where the limb was).
2. **Ghost flank** -- a second flank outline offset from the body.
3. **Shadow skin** -- the hide drawn with a shadow-skin overlay, the path in
   `main.rs`.
4. **Detached tail** -- the tail shown as a separate shadow that drifts.
5. **Veil crest** -- `Crown::Feelers` drawn as shadows, with no body under them.

**Choosing.** Lagging limbs go on a body with a Walk or Both pair; a body with
no grounded limbs takes the ghost flank instead. The shadow skin goes on any
body with a hide. A detached tail needs a tail. Veil crest needs feelers. A body
takes two at most, and the ghost flank and the lagging limbs are never on
the same body (both read as a second body, which is the wrong message).

**Attacks.**
- **Stalk (shadow leads).** Windup: the shadow moves to the landing point first,
  and the creature follows, the lag being the telegraph. The shadow's place is
  where the strike lands. Answer: *dodge* -- move off the shadow's square
  before the creature arrives. Origin: the shadow.
- **Shadow bolt (ghost flank).** Windup: the ghost flank pulls back and a line
  is drawn from the ghost to the fighter. The bolt follows the line. Answer:
  *cover* behind a stone, or *dodge* off the line. Origin: the ghost.
- **Veil (decloak).** The creature vanishes from view, and its shadow stays
  where it was for a beat before it moves. The shadow is the telegraph for the
  next attack. Answer: *distance* -- or step out of the marked square before it
  reappears. Origin: the shadow.

**Behaviour.** Keeps out of the fighter's view. A shadow creature does not show
itself on screen, and reveals itself only when it is off-screen or behind a
fighter's back; the player learns to check the edges of the view. This is the
Veilstalker's behaviour (`aim::in_view`), and it must not be the only way a
shadow reads.

---

## Shape changing (the Champion's school)

**Silhouette and colour.** The outline is unstable. A limb is drawn with a
double outline (where it was and where it is), a plate re-hinges, and the hue
cycles between the other schools' colours. Colour: the body's own hide colour,
with a slow cycle through the school colours of its *current* form. Shape
changing has no colour of its own, which is the point: the change is the
indicator, and its colour is borrowed.

**Variety, five indicators:**
1. **Double-outline limb** -- one limb drawn with a ghost outline, showing its
   next shape.
2. **Re-hinging plate** -- a plate on the back that moves between two positions.
3. **Cycling crown** -- a crown whose hue cycles through the schools.
4. **Changing tail** -- a tail tip that changes shape (blade, club, sting)
   through the windup.
5. **Stance glow** -- the body's glow shifts from the old form to the new.

**Choosing.** A shape changer has one of the above per form (not per body): the
rule is that the indicator follows the form the creature is in, so a body with a
double-outline limb has a re-hinging plate only if it has changed form. A
form-change creature has at most two forms, so it has at most two of the
indicators; the rest of the body keeps its own school.

**Attacks.**
- **Morph strike (Walk to Strike).** Windup: the Walk limb's double outline
  draws the Strike shape over the windup. The strike is the new shape's attack.
  Answer: *dodge* -- the windup is the cue. Origin: the limb.
- **Reform (stance change).** Windup: the body's glow shifts from the old form to
  the new, over a beat. After the change the creature has the new form's
  attacks and nothing of the old. Answer: *distance* -- or wait out the change
  and take the new form's answer. Origin: the body.
- **Shifted swing (`Changing tail`).** Windup: the tail changes shape, drawn
  through the windup. The tail's final shape is its attack. Answer: depends on
  the final shape, which is why the shape must be shown before the swing.

**Behaviour.** Changes form when it loses a fraction of its health (the form is
a fight phase), and the change is announced by the stance glow. A changer shows
its form by its shape at all times, so the player never fights an unknown
attack.

---

## Combination rules

**C1. One primary school, one accent, at most.** A body carries one *primary*
school (its hue fills its main glow and its shape grammar sets its silhouette)
and at most one *accent* (a single indicator from a second school, in a
different region). Two primaries on one body is the thing that makes a creature
unreadable: the player cannot learn two grammars at once.

**C2. One school per body region.** Regions are: head (crown, eyes), throat
(sac, jaw), flanks, back, tail, limbs. A school takes a region and no other
school may use it. The accent takes a region the primary does not use.

**C3. The most a body may carry.** Three indicators at most, counted across all
schools: two from the primary and one from the accent. A shape changer counts
as one, because its indicator is its form. Anything past three is noise and
is refused by the rule that chooses indicators.

**C4. Clashes to refuse.** These pairs are refused, not tuned:
- **Fire and Water**: opposite hues on the same glow, and mechanically they
  cancel (steam). A player cannot tell which one is hitting them.
- **Light and Dark**: both are "the glow is the threat", with the same region
  claims (halo, eyes). The dark eye cavity is the light halo's negative, so the
  body reads as neither.
- **Shadow and Dark**: both are silhouette-only and both use the violet. A
  creature with both reads as a dark one with a copy, and the copy is lost.
- **Blood and Fire** as primary and accent on the same throat sac: both claim
  the orange-crimson range, and the sac is the one thing the player must watch.
  Allowed on different regions only.
- **Shape changing and Shadow**: both break the outline, so the player cannot
  tell which outline is real. Refused.

**C5. Pairs that work.** Earth and Air (a grounded stone body with wing-fan
accents) is readable because their grammars are opposite: faceted and planted
against streaked and fanned. Fire and Blood (blood on the throat, fire on the
flanks) is readable on two regions. Light and Earth (a gold halo on a stone
body) is the cleanest accent pair: one is a grammar of plates, the other of
rays.

**C6. The rule I would most want adopted:** a school is chosen by the body
first (what it has room for and what its limbs are), and the indicator is chosen
second, from that school's five. A creature's magic should be decided before
its attacks are, and its attacks should be drawn from the indicators it has.
The reverse (an attack chooses a school, then decorates the body) is how the
bestiary got creatures whose magic does not match their body.

---

## Open questions

- Whether the indicators are a new minor on the genome (`Gift`: school plus
  accent, rolled after the body), or a function of the existing parts. The
  second needs no new bytes but means every indicator is a chosen form of an
  existing part; the first needs one byte and is clearer.
- Whether a flash (Sunburst) is allowed at all. It is the one attack whose
  windup must be a build-up, not a cut, and M1 needs the windup read first.
- Whether Water is built. If it is, the sixth colour must be checked against
  the existing five with `palette::lit`.

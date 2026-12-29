# Course coverage: the old tutorials' concepts against today's challenge courses

Built 2026-12-27 from the hall tables (`crates/sim/src/tutorial/<class>.rs`, the truth), the manual
(`crates/manual/src/lib.rs`), the kits and the course tables. The owner wants the challenge courses to
become the class tutorials; a gap here is a concept no course teaches. Bulwark excluded. State:
PROPOSED new courses for the gaps are not built, and wait on the owner (see
[roadmap](../roadmap.md)). Back to [courses](courses.md).

## How to read the tables

Old tutorials = the hall tables `crates/sim/src/tutorial/<class>.rs` (the truth; `docs/design/tutorials.md` s3 is stale in places), the manual (`crates/manual/src/lib.rs`, the class sections) and the kit documents.
"Teaches" = a target's mark, or a hint, needs it in the good script. Tags in the course column:

- **M** = a target's mark requires it (`targetcourses.rs`). Only the Air, Held, Takeoff, Tap, Beat, Lit and crossed marks ask for anything beyond "that click".
- **H** = an on-screen hint (a `Hint`, `bare_hints`) names it, or a fall/time rule makes it the way across.
- **G** = no mark and no hint, but the target's height or gap is only reachable by it (my inference from heights, and from `hunt` `gestures`, which tries the spear jump for a target no jump reaches).
- **L** = only the course's one-line text says it.
- **S** = the good script does it; nothing asks for it (a walker or a "click plus something" runner can skip it).
- **none** = no course, not even as S.
- "key" = an ability key (Q, E, the Rush, the pole vault) or the Dual both-buttons move: barred from the basic four by the owner's rule, so none is the expected answer unless a hard/fifth course has been allowed it. No course on the line uses one.

Only M and H count as "teaches". G is a weak yes. L and S are "shown, not taught".

Bulwark excluded throughout.

---

## Champion

Courses: sword, hammer, spear, together, trial, crossing. Marks: sword/hammer/spear are `Any` except the hammer's eight studs (`HAMMER_HELD`); `together` has a post of [sword, sword, hammer] with an 80-frame mend; `trial` has beat marks, an air sword, a held hammer and a crossed target; `crossing` has an air sword, a spear across a 12 m gap (fall = send back) and a crossed target.

| concept | source | course that teaches it today |
| --- | --- | --- |
| Jump (hold Space for height) | tutorial room 1, manual | every course (high targets); no mark |
| Dodge (Shift + direction) | tutorial room 1 | none |
| Three-hit string: tap again as each swing ends | tutorial sword/hammer/spear rooms; manual "Keep swinging" | together (M: post needs sword, sword, hammer inside 80 frames), trial (M: in-turn posts). In sword/hammer/spear each target takes one blow, so S only |
| Every hit of the string can be any weapon (mix) | manual, kit | together (M), trial (M) |
| Hold = a finisher on the first/second hit: Crescent (sword), Shockwave (hammer), Repel (spear) | tutorial rooms; manual "Finishers" | hammer (M: 8 studs need a held hammer, any link) and trial (M: 5 held-hammer posts). Held sword or held spear: none |
| **Third attack held = grand finisher and its travel** (Thousand cuts run, Meteor leap, Heaven-piercer thrown, he follows) | tutorial "Hold on the third" in each room; manual "Finishers" | none as a mark. sword, hammer, spear: L ("hold the third ... to run on") and S (script holds it, its run carries him to target C); together: S (spear third held). `Mark::Held` is any link, so a held hammer on a first link also passes |
| Third-hit moves (Upcut, Earthbreaker unblockable, Whirl) | tutorial rooms | S only (script taps three); no mark |
| In the air: Space, let go, then click (air cut / slam / thrust) | tutorial rooms | trial (M: `SWORD_AIR`), crossing (M: `SWORD_AIR`). Air hammer and air spear: none. The sword/hammer/spear high targets are G |
| Takeoff, Space + click together: Rising cut, Uppercut | tutorial rooms | none |
| Takeoff with the spear = Pole drive = "the spear jump" | tutorial spear room | crossing (H + fall rule, the only way over the gap), trial (H, hint "Spear jump"). sword, hammer, spear, together: G (targets at 6.5 to 8 m) and L in spear's line |
| Jump, keep Space held, right click at the top: Pole drive in the air as a second jump, then the air spear | tutorial advanced room | none (the hint is the floor takeoff, Space + right click + W) |
| True link on the beat (press a moment after the swing ends) | tutorial advanced "on the beat"; kit | trial (M: six `Use::Beat` marks, one on a third hit) |
| True link on a third hit | tutorial | trial (M: post [sword, beat, beat]) |
| Momentum: fill it by mixing weapons and the beat; a finisher spends it | tutorial advanced "momentum"; manual | none (side effect only, no mark) |
| The clash: a finisher live meets a blow and wins | tutorial advanced "clash"; manual | none |
| Rush (E), attack out of a Rush, Rush out of a swing, shoulder, refund | tutorial E room and last advanced room; manual | none (key; barred from basic) |
| Pole vault (Rush, then right click at the floor) | tutorial advanced "pole vault" | none (key; barred from basic) |
| Premise: three weapons on three clicks, string, beat, momentum | tutorial room 1; manual blurb | L only (course lines) |
| Manual-only fine points: sword steps in as it swings, spear leaves you where you stand and goes over a crouch, hammer's third cannot be blocked, an aerial counts as a hit of the string ("ground, jump, third"), the string ends if you stop half a second | manual | none |

Course-only skill that is not an old-tutorial concept: avoid the crossed target (trial, crossing: M).

---

## Shadow Reaver

Courses: reave, tumble, shadow, mark_and_cut, gauntlet, tower. Marks: reave has left `Any`, `Air` (dive) and `Takeoff` (drive); tumble has middle `Any`, `Air` (fan) and `Takeoff` (tumble); shadow has right `Air` (whirl), left `Air`, left `Any`; mark_and_cut has posts [throw, throw, cut] with a 150-frame mend; gauntlet has right `Tap` (send), crossed target, tumble, marked post, dives, drives; tower has two drives, a tumble, a whirl in the air and a dive. The four basic courses show the hint "Send your shadow, then dash to it" (`bare_hints`); gauntlet and tower have it in their parts.

| concept | source | course that teaches it today |
| --- | --- | --- |
| Reave: left tap on the floor, a lunge | tutorial finishers room; manual | reave, gauntlet (M: left `Any`) |
| Plunge: left in the air, a dive | tutorial; manual | reave (M), shadow (M), gauntlet (M), tower (M) |
| Gallows: Space + left, a drive up | tutorial; manual | reave (M), gauntlet (M), tower (M, line "Use Space and the left button together") |
| Shuriken: middle tap on the floor | tutorial throws room | tumble (M), mark_and_cut (M), gauntlet (M), tower (M) |
| Fan: middle in the air (stall) | tutorial | tumble (M) |
| Tumble: Space + middle, her double jump | tutorial | tumble (M), gauntlet (M), tower (M) |
| Send the shadow (right tap, onto walkable floor) | tutorial shadow room | gauntlet (M: `SENT`), and as part of the dash hint in the other five (H) |
| Send it again to move it | tutorial | none |
| The shadow copies a swing (so one cut hits two targets) | tutorial | shadow (L; targets D and E sit 0.9 m apart so the script gets both with one cut, G at most). Nothing requires it |
| Whirl: right in the air | tutorial | shadow (M), tower (M) |
| Rising whirl: Space + right | tutorial | none |
| Walk onto the shadow to take it back with a burst | tutorial | none |
| Dash to the shadow: Shift + W with the crosshair on it | tutorial Q/E/dash room; manual | H in reave, tumble, shadow, mark_and_cut (bare hint), gauntlet (3 hints), tower (hint). Not required: the plain walker skips it and `Skill::Able` is allowed it |
| Dash to it from the air | tutorial | none |
| **Dash jump: Space in the last frames of the dash, a flip keeping most of its speed** | tutorial advanced "dash jump"; manual "Space, as a dash lands" | none required, no hint. S in reave, tumble, shadow, gauntlet parts one and three (the script presses Space straight after the dash, then dives or fans) |
| Tumble into Plunge in one jump | tutorial advanced | none (tower has tumble, then whirl in the air, then a dive after stepping off: close, not the same) |
| Marks: shadow blades mark, only the finishers cash them | tutorial advanced "marks"; manual | mark_and_cut (M: two throws, then the cut before it mends), gauntlet (M: marked post). The count (2 or more = half again, 5 = four times) is not taught |
| Cash all five | tutorial | none |
| Q Guillotine lotus; drag it by sending again | tutorial; manual | none (key) |
| E Executioner / Sentence | tutorial; manual | none (key) |
| Cut a recovery short with right click; early right click is buffered | tutorial advanced; manual | none |
| Manual-only: the Reave's tip sweet spot hits half again; the Plunge is held within 45 degrees of straight down; the Gallows' angle by where you look; the shadow comes home on its own after 3 s | manual | none |
| Premise: two bodies, marks, finishers | tutorial room 1; manual | L only |

Tap versus hold: the Reaver has no hold version of a click in the tutorial or the marks, so nothing to teach.

---

## Dual mage

Courses: dark, light, chain, both_hands, span. Marks: dark has left `Any`; light has right `Tap` and right `Held` (lance); chain has middle `Tap` and middle `Held` (ride); both_hands has posts [dark, light] with a 150-frame mend; span has left, right, middle `Held`, right `Held`, with a fall rule across the gap and two hints.

| concept | source | course that teaches it today |
| --- | --- | --- |
| Dark strike (left tap) on the floor | tutorial Dark room | dark (M), both_hands (M), span (M) |
| Dark strike in the air | tutorial | G in dark, light, both_hands (targets 3 to 6 m up); no mark |
| Hop: hold a direction while tapping a strike | tutorial; manual | dark (L: "Each one hops you the way you are walking", and G: heights), span (H: "Hop with the buttons in turn"), light (G) |
| Hop chain: alternate hands to get round the lockout | tutorial advanced | span (H, hint and gap), both_hands (M: posts need dark then light) |
| Rising hop (first hop of a jump rises like a second jump) | tutorial advanced; manual | G in dark/span (targets 5 to 6.4 m); no mark |
| Storm: hold left (needs a third of the dark bar) | tutorial | none |
| Light strike (right tap) | tutorial Light room | light (M), both_hands (M), span (M) |
| Lance: hold right (needs a third of the light bar, so land two strikes first) | tutorial | light (M, line says "When two have landed"), span (M) |
| Primed hold: hold straight after a strike lands skips the wind-up | tutorial advanced; manual | S in light (script holds right right after hops); nothing asks |
| Chain: middle tap | tutorial chain room | chain (M), span (L) |
| Yank: tap again while it is on them | tutorial | none |
| **Ride the chain: hold middle** | tutorial | chain (M x4, H in line), span (M + H "Jump, then ride the chain") |
| **Jump off the ride: Space as you arrive keeps the speed** | tutorial advanced "jump off the chain"; manual | none required, none hinted. S in chain (Space step after each held middle) and span (Space step after the ride, before the hop up the 5 m top). Whether the script presses it in the dash's last few frames is not confirmed. span's hint "Jump, then ride the chain" is a jump before the ride, a different thing |
| Bars: alternate hands so the two bars stay level | tutorial advanced "strike, then big one"; manual "The bars" | both_hands (M by order, and its line says it), span (hint) |
| Burn when the bars drift a third apart | tutorial; manual | none (not a mark) |
| Annihilation: left and right together (a way out) | tutorial both-clicks room; manual | none (barred by owner rule) |
| Spring away in the air; springs give back on a hit | tutorial advanced | none |
| Q Abyss, E Judgement, both on one spot, spend a bar to vent | tutorial; manual | none (keys) |
| Manual-only: landing a strike at its far end (the sweet spot) hits half again; wings show the bars | manual | none |
| Premise: two beings behind her, she dodges, it lands in front | tutorial room 1; manual | none |

Tap versus hold: light (tap vs lance) and chain (tap vs ride) both require both uses on the same button. Left's hold (storm) is not asked.

---

## Elementalist

Courses: stone, fire, wind, wildfire, ride. Marks: stone has left `Any` and left `Held`; fire has middle `Any` and middle `Air` (carpet); wind has right `Any` and right `Air` (gale); wildfire has right `Any`, right `Air`, and right `Lit` (a burning blow); ride has middle `Any`, right `Takeoff` (updraft, x2), right `Air`, right `Any`, a crossed target, a fall rule across the gap, and one hint.

| concept | source | course that teaches it today |
| --- | --- | --- |
| Raise a stone (left tap on the floor); up to three | tutorial earth room; manual | stone (M: floor-level targets need a stone under them). The three-stone cap: none |
| Hold left: Fissure races where you look | tutorial; manual | stone (M x3: `RACED`) |
| Earth jump: Space + left | tutorial; manual | S in stone only (jump and left are `Any`); no mark |
| Landfall: left in the air | tutorial | none |
| Fire pillar: middle tap, one at a time | tutorial fire room | fire (M: middle `Any`), wildfire, ride |
| Hold middle: Strike | tutorial | none |
| Fire carpet: middle in the air | tutorial; manual | fire (M x4: `CARPET`) |
| Fire fountain: Space + middle | tutorial | S in fire (script); no mark |
| Air ball, tap (small) | tutorial wind room | wind (M: right `Any`) |
| Hold right to grow the ball | tutorial; manual | wind (L: "hold to grow it"; S in script). The mark is `Any`, so a tap passes |
| Steer the ball with A and D; jump out and keep its speed | manual only | none |
| Gale: right in the air | tutorial; manual | wind (M), wildfire (M), ride (M) |
| Updraft: Space + right | tutorial; manual | ride (M x2, H, fall rule). Elsewhere S (fire, wind, wildfire scripts) |
| Updraft in the air, holding Space (stretches the jump, once a jump) | tutorial | S in ride script only; none by mark |
| Q kick a stone / flick a fireball; E Cataclysm | tutorial Q/E room; manual | none (keys) |
| Dodge through your own stone | tutorial; manual | none |
| **Structure jump** (stone raised under your feet, Space as it erupts) and the double | tutorial advanced; manual "Space + a click" | none. No course asks it and the script does not do it; the stone script's Space + left is the earth jump, not the structure jump |
| Exploding a stone (E), burning stone, shatter jump | tutorial advanced | none (E is a key) |
| Wind through fire: a burning Gale (also a ball or updraft touching fire) | tutorial advanced; manual | wildfire (M: five `Lit` targets; the course line says it) |
| Thermal: updraft out of your own carpet or fire | tutorial advanced; manual | none (ride and fire have a carpet and an updraft, but no mark joins them) |
| Push out of a recovery (Q right after a pillar) | tutorial advanced | none (key) |
| Manual-only: a stone clicked past an edge stays at your level; stones are solid and standable; fire on a stone lights it | manual | none |
| Premise: she builds terrain and fights with it | tutorial room 1 | none |

Tap versus hold: stone (tap vs hold) is the only M. Middle's hold (Strike) and right's grown ball are not asked.

---

## Blood mage

Courses: claw, spike, scythe, bleed_and_spike, climb. Marks: claw has left `Tap` and left `Held`; spike has middle `Tap` and middle `Takeoff`; scythe has right `Tap`, right `Held` (the cast) and right `Takeoff` (rising reap); bleed_and_spike has posts [sweep, spike] with a 150-frame mend; climb has all of those plus a fall rule on two parts. None of the five has a hint (`hints: &[]` everywhere), only part lines.

| concept | source | course that teaches it today |
| --- | --- | --- |
| Rend: left tap, strung to three, third heaviest | tutorial left room | claw (M x6: `RAKE`). The string of three: S (two quick rakes) |
| Red claw: hold left, the longer the hold the further it lands | tutorial; manual | claw (M x2: `CLAWED`; far targets, line "Hold it for longer to land the claw further away") |
| Rend in the air | tutorial | S in claw (script rakes from a jump); `RAKE` is a tap so it passes |
| Rising rend: Space + left (tapped, or held to leap far) | tutorial; manual | none |
| Black spike: middle tap on a pool (on bare ground it costs her own blood) | tutorial spike room; manual | spike (M x3), bleed_and_spike (M), climb (M) |
| A plant stands, lashes, is solid and standable; up to three | tutorial; manual | climb (the section line says "stand on its pool"); standing on it is not a mark |
| Rising spike: Space + middle, thrown up | tutorial; manual | spike (M x3), climb (M, line and fall rule) |
| Sweep: right tap, strung to three, cuts the floor so it bleeds | tutorial scythe room | scythe (M x3), bleed_and_spike (M), climb (M) |
| Third sweep | tutorial | S in scythe (three sweeps); no mark |
| Cast: hold right, the head on its chain | tutorial; manual | scythe (M x2: `CAST_OUT`), climb (M) |
| Sweep in the air | tutorial | none |
| Rising reap: Space + right | tutorial; manual | scythe (M x2), climb (M, line "rise with Space and the right button") |
| **Zip: the chain pulls her to the scythe's head** (left tap while the head is out, manual and tutorial) | tutorial "Zip"; manual; kit | none. No mark, no hint, no script step presses left while the head is out |
| Reel a fighter in (hold left), rip it out (let go part way), call the head home (right) | manual; kit | none. The script's second right press after a cast may be "call it home" (see unsure list) |
| Bleed, then spike: the cast's bite bleeds, a spike sets off the stains | tutorial advanced; manual | bleed_and_spike (M: sweep then spike on what it bled), climb (M part 2). The cast-bite version: none |
| Reap a plant: the scythe through your own plant throws its thorns | tutorial advanced; manual | none (climb's rising reap is not through a plant) |
| Drink a stain back by walking over it (grey health) | tutorial advanced; manual | none |
| Fight on your ground (+50% on a move begun on it) | tutorial advanced; manual | none |
| Swim: Shift on her ground; surface into a strong hit | tutorial; manual | none |
| Q Coagulate; E heart and thralls | tutorial; manual | none (keys) |
| Premise: whatever she cuts bleeds, grey health | tutorial room 1; manual | none |

Tap versus hold: claw (tap vs claw) and scythe (sweep vs cast) are M.

---

## The five mechanics the owner named

The owner's words are in [intent.md](../intent.md) section 5. The list reads class by class: Reaver, Elementalist, Champion, Blood mage, Dual mage. The owner confirmed "dash to scythe is the Blood mage".

| mechanic | class | course that teaches it today |
| --- | --- | --- |
| (a) Jump out of the dash | Reaver | `dash_jump` (BUILT): a 110-frame clock for a far post that only the dash jump beats; hint "Dash to your shadow, then jump as you arrive". On the line: none required (S in reave, tumble, shadow and gauntlet) |
| (b) Structure jump | Elementalist (a stone raised under your feet, Space as it rises, then the double) | `structure` (BUILT, rebuilt 2026-12-28): the double stone jump lands her on a tower 28 m up (the yard's tenth box, NE corner), where a broad target is struck by fire laid from the air; hint "Raise two stones, jump as they rise" (then the target's own blow hint). A stone, fissure or gale from the floor cannot do it (`crates/hunt/tests/structure_top.rs`). The stone script's Space + left is the earth jump, a different thing |
| (c) The third attack held | Champion | `finisher` (BUILT): the new mark `Use::Third` takes a held third link only, one post for each weapon; hint "Tap twice, then hold the sword/hammer/spear". On the line a held mark accepts a hold on any link |
| (d) Dash to scythe: the zip | Blood mage (left tap while the head is out; right calls the head home; the kit page says so) | `zip` (BUILT): a 12 m gap the zip crosses, a fall rule below it; hints "Cast the scythe, then tap the left button to zip" and "Press Space as you arrive". On the line: none |
| (e) Jump out of the chain, and its holds | Dual mage | `chain_jump` (BUILT): the jump off the ride, in its last 6 frames, to a post hung 7 m up; hint "Ride the chain, then jump as you arrive" with the Space key a filled cap: dim grey, pale cream in the lead, solid gold with a thick border while a press counts (stills `chain_jump_tile_*.png`). Each of the five is held to its mechanic by `crates/hunt/tests/withheld.rs` (the script with the taught input withheld does not finish). Holds: ride M in chain and span, lance M in light and span, storm none |

General fine points:

| fine point | Champion | Reaver | Dual | Elementalist | Blood |
| --- | --- | --- | --- | --- | --- |
| Tap versus hold of the same click | hammer, trial (hammer held); sword and spear held: none | no hold version | light (tap vs lance), chain (tap vs ride); storm none | stone (tap vs Fissure) | claw (rend vs claw), scythe (sweep vs cast) |
| Ground version versus air version | trial, crossing (air sword); rest none | reave, shadow, gauntlet, tower (dive); tumble (fan); shadow, tower (whirl) | none by mark (G by height) | fire (carpet), wind, wildfire, ride (gale); landfall none | none (air rend and air sweep pass as tap marks) |
| Standing jump-attack (Space + click together) | none (spear jump is G/H only) | reave, gauntlet, tower (drive); tumble, gauntlet, tower (tumble); rising whirl none | not in her kit as a takeoff | ride (updraft); earth jump, fountain none | spike, climb (rising spike); scythe, climb (rising reap); rising rend none |
| Beat / timing | trial (true link) | none | none | none | none |

---

## Not verified

- G entries (a target's height needs the move) are inferred from heights, not measured.
- Ideas, not built: a line of four targets that can all be hit from the top of a structure jump (perhaps in the fastest course); (the 54 m target and its marker are gone).

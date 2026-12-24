# The HUD: button tiles, and what was taken away

`docs/world/front-door/README.md`, section 3 and step 2 of section 4. Taken on
the software renderer with `DEMO=0`.

**Gone outside dev mode** (dev mode keeps all of it): the score except in a
versus match, the three-line readout at the bottom left, the kit's sentence,
and the recruit's two meters and `Hit:` pips.

**Added:** a tile a click along the bottom, each headed by a drawn mouse with
its button filled (a fourth, a key cap `E`, for the Champion's Rush), dimmed while the move is held
back, and one line over them: what can be taken, the salve held, the Blood
mage's stored spell, the Bulwark's weight, the launch figure in versus. The
words are the simulation's (`moves::clicks`, `Carry::click_words`).

| Picture | What is still wrong |
| --- | --- |
| [before-recruit](before-recruit.jpg) | the before: two empty meters, pips, a score, the kit sentence, the readout; no button named |
| [recruit-bare](recruit-bare.jpg) | stood 110 m from the wake ledge so that nobody is speaking; the wagon's cue is alone at the left, far from the tiles |
| [recruit-bare-480](recruit-bare-480.jpg) | the place's name and the wagon's cue crowd the middle of a small screen |
| [recruit-spear](recruit-spear.jpg) | the spear taken: nothing but the tile says so |
| [recruit-take](recruit-take.jpg) | beside the gear (the jerkin is the nearest piece); the light posts over the gear are louder than the line |
| [champion](champion.jpg) | the meters and `Hit:` pips are far from the tiles and unlabelled |
| [champion-480](champion-480.jpg) | clear of the tiles now; the meters stand beside the crosshair's left, mid-screen |
| [blood-mage](blood-mage.jpg) | its heart meter is a bare line at the left with no word |
| [blood-mage-480](blood-mage-480.jpg) | the same bare line, clear of the tiles |
| [creature-list](creature-list.jpg) | the list in columns beside "Everything else", taken with the HUD forced on: **a player alone never sees it**, since the stopped game now hides the whole HUD; it is dim over the pale sky; the menu window is egui's own face |

Also wrong everywhere: the tiles show the standing tap only, so a held button,
a jump attack, the air and the `Q`/`E` abilities are named nowhere (but
Rush). The Elementalist's, Reaver's, Dual mage's and Bulwark's tiles have no
picture.

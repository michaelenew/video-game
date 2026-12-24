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
| [recruit-spear](recruit-spear.jpg) | from before the drawn mouse (letters on the tiles); the spear taken |
| [recruit-take](recruit-take.jpg) | from before the drawn mouse; the light posts over the gear are louder than the line |
| [champion](champion.jpg) | the meters and `Hit:` pips are far from the tiles and unlabelled; `Hit:` crowds its first pip |
| [champion-480](champion-480.jpg) | **not fixed**: the `Hit:` pips still run into the first tile |
| [blood-mage](blood-mage.jpg) | from before the drawn mouse; its heart meter is a bare line at the left with no word |
| [blood-mage-480](blood-mage-480.jpg) | **not fixed**: the heart meter still crosses the first tile |

Also wrong everywhere: the tiles show the standing tap only, so a held button,
a jump attack, the air and the `Q`/`E` abilities are named nowhere (but
Rush). The Elementalist's, Reaver's, Dual mage's and Bulwark's tiles have no
picture.

# Offer: 0af43a2a (2026-12-24, 23:37Z): the climb starts straight at the fall

Blind walkers lost at the start were always lost toward the fall. So the way goes there: the
grass, two steps, the first rest and an 8 m lift, in one line (`../climb29/README.md`, places and tests).

**Checks.** Gate PASS, 732 s: 3,657 passed, 0 failed, 58 ignored; timing OK. Fresh browser build: replay `build 0af43a2`,
reproduces; the Underfall opens in the page, no error. Room check not run (`WEB_ROOM=0`).
**Clean climb by script** (at fe3458cf, before one low stone was made smaller): Novice and Champion 53.3 s, Blood mage 53.4,
Reaver 54.3, Elementalist 55.5, Dual mage 56.3.

**Pictures**, Novice, the player's camera, and what is wrong in each:

- `arrive.jpg`: the way is one stack under the fall. Wrong: a low mossy stone by the bank at the right can be taken for a
  step (without it a wader is stuck there: tried); the lift hides behind the first rest; flat stones on the lake at the left lead nowhere.
- `r0.jpg`: the lift dead ahead. Wrong: the picture lead's row of lights goes round the left rim, longer than the way.
- `../climb29/top.jpg`, the lift's top (taken before the final lights): the next rest is in view at the right. Wrong: the
  fall is still what is straight ahead.
- `r1.jpg`: the next stone, lit. No fault of the way's.
- `page.jpg`: the opening, in the browser.

**Still wrong.** Nobody has walked it blind (not before 26 Dec 01:00Z). The way turns 63 degrees at the second rest. The
Dual mage starting a metre to the left can miss on to a low lip. Caught looking away from the fall, the simulation's eye is
in the cliff for some frames; the drawn camera was not checked there.

**Changed beyond the places.** `catch.rs`: a slide down a wall over 20 m up counts as a fall (a jump at the fall from the lift's top costs
3 to 6 s; one class slid for 12). For Rig, with their yes: one assertion out of `play/tests/intents.rs`; `play/src/seam.rs` reads the first step from the table.

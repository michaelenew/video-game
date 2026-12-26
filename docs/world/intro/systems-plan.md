# The intro as a real fight: Systems' plan

2026-12-26. Before code. The scene is [`script.md`](script.md), scene 2; the staging is Look's film (`introfilm.rs`, `film1/flow3.mp4`). The rule is the owner's: **the film is camera work over an in-game scene**, and the fight is one that could be played later.

**Sizes today:** `World` is 25,888 bytes of its 26,624 cap, so **736 are free**. A step's budget is 347 us; costs below are guesses until measured, and each is measured as it lands.

## What each thing is

| Thing | Where it lives | Rests on | Bytes in the snapshot |
| --- | --- | --- | --- |
| The five abilities | **World**: one new row a class in the move table, and five new kinds of effect | the move table, `aim.rs`, the effect pool (96 slots, 44 the most ever used) | 0 |
| How one is pressed | **World**: a word on the wire (`Destination::Ability`). All 16 input buttons are taken; the word needs none, moves no recorded match, and is what `1`, `2`, `3` can send later | `Input::travel` | 0 |
| The hunters | **World**: seats 0 to 7 (the recruit, the five, two hands) | the eight seats there are | 0 |
| What they press | a **pure function** of the world and the scene's frame, seat by seat, as the sparring bot's is: nothing remembered | `aim::look_onto` | 0 |
| The clerk, the mule, the cage | **drawing only** | the dying hunter is drawn the same way | 0 |
| The cart | **World**: place, heading, speed, turn, how far open it is, which line is cut, who is lashed. Not a drift: a drift is a function of the frame alone, and this is dragged | its boxes are worked out from that record and raised into the terrain as a drift's are, so it is stood on, stopped by and aimed at like any solid | about 64 |
| Travelling and fighting form | **World**: one clock (0 closed, 1 open) in that record; the parts' places are read from it | | in the 64 |
| Riders | **World**: `carry_riders` for whoever stands on it; lashed is one bit a seat, and a lashed body is put at its place round the mast | `World::carry_riders` | 1, in the 64 |
| Two irons and their lines | **World**: loose, flying, or fast in which socket; the line paid out; whole or cut | a flying iron is an effect; the socket is the quarry's | about 24 each |
| The pull | **a rule**: a line longer than what is paid out pulls its two ends together; the flukes are drag. No rope is simulated | | 0 |
| The sag and the sway | **drawing only** | Look's film has both | 0 |
| The cameras, the words | **drawing only**, a function of the scene's frame and where the cart and fighters are | `voice.rs`; the orders in the pit | 0 |
| Into the pit | the game's own door: black, then the recruit's world opened as today | `front.rs`, the opening's cover | 0 |

**In all about 120 bytes of the 736, and the cart is there in every world** (empty, and out of the hash, so no recorded match moves). Frame cost expected: the cart's eight or so boxes in the terrain, as eight drifts are; nothing where there is no cart.

## The five, one a class

Each is one press and one big effect (the owner's rule for abilities, exploration 0042). Balance, cost and how it is earned are **later**, and the kit documents say so.

| Class | What it does | Aimed by |
| --- | --- | --- |
| Elementalist, **the Vise** | two rows of stone columns come up either side of a line and close on what is between: it is held. They stand a while and are solid, so the Champion can run up one | Grounded, kept at her level |
| Champion, **the Bear** | a slow overhead, and a bear of pale light standing over him swings with him: his own blow, then the paw's, several times his reach | Swing |
| Shadow Reaver, **the Lever** | across by her shadow to the body under the crosshair, the blade in, the crack wrenched wider, and off again | Skillshot, and where she lands is `aim::shadowstep_to`'s |
| Blood mage, **the Thorns** | spikes up out of the wound of the body she points at, from inside, holding it open | Skillshot, to the body on the line |
| Dual mage, **the Twin lance** | light and dark twisted round each other in one long thrust through everything on the line | Behind, as her lance is |

No seventh kind of aim is needed.

## The order

1. The word on the wire, and a way to film one move against a still target.
2. The five: Champion, Dual mage, Elementalist, Shadow Reaver, Blood mage. A film of each as it works.
3. The cart alone on flat ground: closed, opening, stood on, turned.
4. Irons, lines and the pull, on a stand-in for the quarry; then the lashing and the ride.
5. The crew's script, in the bowl, on the real quarry.
6. Cameras and words over it, taken from Look's film; then into the pit.

3 to 5 can be built before the bowl, the broken ground and the quarry are ready, on flat ground with a stand-in.

## What I need

- **Engine:** ground that lifts and breaks, asked through `Terrain` like everything else, so the cart and the fighters stand on it without a rule of their own. The land's height under the cart each frame. A yes to about 120 bytes. How many boxes may be raised at once (the columns and the cart share that list with the drifts).
- **Creature:** the quarry's tail as parts I can ask three things of: where a plate is, whether it is whole, cracked, open or off, and where the socket under it is. That it can be **held** for a second or two (the Vise) and then tears free. That it can **pull**: a speed and a heading a line can be made fast to.
- **Underfall:** the bowl with one clear run of 250 to 300 metres for the ride, and the place the ground breaks, over the pit.
- **Look:** the film's shapes for the cart, the bear and the stones, handed over as they are; and the cameras.

## Unsure

- **The columns as solid ground.** A column that comes up under or closes on a fighter has to push him out cleanly. If it cannot be done well they stop shots and hold the quarry, and he jumps from beside them.
- **The seats are full.** Eight seats is the recruit, the five and two more; "nine and the recruit" is said, so two or three hunters are drawn only.
- **Another player.** In a story played with friends, whose seats are the hunters'? Taken here as: the film is watched alone or together, and the seats go back as it ends.
- **A pinned creature that size.** Holding it is the creature's rule to allow, not the Vise's to force.
- **How far a script of presses can be trusted** when the quarry or the ground is retuned: it must be written as "go there, strike that", never as frames alone.
- The owner's other job for me, a struck fighter shown as a creature is, waits behind the abilities unless you say otherwise.

## Settled since (2026-12-26)

- **Bytes:** 128 for the cart, irons and lines (Engine). **Raised boxes:** shared, in the order what players made, the cart, the drifts, thrown earth. The deck itself is a height, not boxes ([`briefs/cart.md`](briefs/cart.md)).
- **Seats:** the recruit, the five and two more are fighters; the clerk and the rest are drawn (coordinator). A struck fighter shown as a creature is, is Look's.
- **The quarry** answers for its plates, its hold (five seconds at most) and its pull (21 m/s fresh, 6 spent); Creature builds the flat-ground stand-in and the irons wait for it (`docs/world/creatures/quarry/design.md`).
- **The lane** is 324 m, curving left, over the pit; the cart really falls through on to the wreck (Underfall).
- **The long body rises as one unbroken line,** its front running at 90 m/s, each place taking 2 s to come up, the ring closed in about 13 s (Creature, Engine and Underfall; the film's was 7.5). The crew's script follows **how much of the ring is up**, not a clock: the cart slows as the tail tires; at the first of it nobody but the clerk looks; by a quarter, heads turn one by one; by half, Maren has seen it: "Cut the lines"; then unlashing and axes, and the first line parts; as the ring closes the second will not, and the tail comes round.

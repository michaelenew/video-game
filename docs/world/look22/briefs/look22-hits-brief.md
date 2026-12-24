# A hit that is felt: the body shows it (a trial behind a switch)

Read /home/user/video-game/target/look22-common.md first. Pictures docs/world/look22/hits/. The owner, playing: "fighting well and missing every shot feel mostly the same until the thing dies." Three ways to answer were named; numbers on screen are another team's, this one is the way of Souls and Skyrim: the BODY shows it. Today only the Reaver's blows have a burst at the blade (crates/game/src/impact.rs); struck by any other class an animal shows nothing but its bar.

A THROWAWAY TRIAL, off by default: the page `?hits=body`, the desktop `--hits body` (crates/game/src/platform.rs reads both; describe it in crates/manual/src/lib.rs). With it off the game is pixel for pixel as it is.

For every class's blow AND thrown thing that lowers a creature's health (the Brackenmaw, the bred animals boxed and grown, swarms and critters if cheap):
1. THE BODY PALES: the struck animal's drawn body goes toward white for 3 to 6 frames, strongest where it was struck if that is cheap, by the blow's weight; never a full white silhouette for a light blow.
2. A SPRAY along the blow, out of the place it met the body: chips and sparks in the striker's own colour (stone and light; no blood), few and small for a light hit, many and far for a heavy one, falling and gone within half a second.
   Weight is one number, the sound's own (crates/sound/src/cue.rs: impact freeze and damage). Do not make a second one.
3. FLINCH: look first and tell the lead: the simulation has a flinch; can one SEE an animal flinch today at 6 m, struck light and struck heavy? With the switch on, if it is hardly seen, the drawn body may rock by a few degrees along the blow and come back within 10 frames (drawing only; the boxes it is hit as do not move, and at rest again it lies on them exactly).
4. A MISS looks different: nothing on the animal, no spray, only the blade's own air.
WHEN: only from the snapshot (health lower than the frame before is not in it: find what the simulation already keeps of a hit, as sound's cue does), so that a rollback neither doubles nor loses one. No allocation in a frame; anything new on game::warm.
Films at real speed from the fighter's camera, each with the switch off and on: nine fast hits (Reaver or Champion's quick blows), one heavy hit, three misses, and one thrown hit (Elementalist's stone). Judge with the sound off: with the switch on, could you count the hits without looking at the bar? COST a frame, measured, with nine hits in a second.

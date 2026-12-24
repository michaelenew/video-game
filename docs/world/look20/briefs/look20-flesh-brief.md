# Fleshed bodies 24 and 29, and seeing them move

Read /home/user/video-game/target/look20-common.md first; it binds you. Then docs/world/look18/grown/README.md and PLAN.md, docs/world/look19/PARKED.md item 2, and crates/game/src/{bredskin,bred}.rs, crates/sim/src/breed/build/flesh.rs (`FLESHED`). Worktree /home/user/video-game/.claude/worktrees/bodies, branch look20/flesh (Look's head, today's line in it). Display :44. Pictures docs/world/look20/flesh/.

Five kinds have grown bodies in the game: 4, 7, 17, 29, 31. The owner's complaint was "all still just glue blocks"; docs/world/look19/grown/four_fuller_15m.jpg is what is wanted.
1. ROW 24 fails `the_skin_stays_by_the_boxes_it_is_hit_as` by a little: hind.l and hind.r near the hip, 0.18 m of 3.5 m, 5.4 % against 5 %, in Shed, Conjure and BackKick. Most likely the thigh sits inside the new haunch and gets no skin of its own there. Mend the general rule; no limit moves.
2. ROW 29 with flesh (add 29 to `FLESHED`: this one line of sim is the Creature lead's and agreed; it goes out with its skin, in one commit) fails in Inflate at frame 50: hind.l.root, 0.87 m of 5.7 m from any skin, 15.3 % against 15 %. Find out whether that box swells with the trunk in the simulation. If it does not, that is the Creature lead's: say so with the numbers and leave 29 as it is in the game. If it does, mend the skin.
   After any change of a rule, every kind in `BAKED` passes again and is baked again.
3. SEE THEM MOVE. Nobody has watched these bodies walk or fight. For 7, 17, 24 and 29: a walk (one simulation frame a picture, 60 of them, put together at real speed) and a real fight against a fighter who fights back, from the fighter's own camera. Do feet slide, joints pinch, skin tear, haunches poke through? Mend what is ours. Small mp4s and sheets.
4. Colour, if time is left: 29's head is one solid yellow ball, louder than its face; every head wears the same dark mask (vary it by kind); 4 is chalk white. By general rule, in crates/look, judged lit.
5. The fall: a dead body rolls over stiff-legged (`view::wild::fall`). Make legs give and fold, the head and neck go down last, a heavy one slower; a clinger drops, a swimmer rolls over and floats or sinks by its size. A pure function of the record; nothing in sim.
Creature may send more fleshed rows later in this window: they come first when they do.
Report by 07:30Z (check `date -u`), or as soon as 1 to 3 are good, for they can go out alone.

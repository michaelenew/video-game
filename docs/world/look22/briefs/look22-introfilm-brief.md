# The intro cutscene, a first pass IN MOTION (one round; the week's meter is nearly spent, so few steps, no research tours)
Worktree /home/user/video-game/.claude/worktrees/stones, branch look22/introfilm (on the line d9e7072e). Read docs/world/intro/script.md
"Scene 2" there first (about 90 lines), then crates/game/src/shot.rs and how main.rs reads SHOT_EYE, SHOT_PRESS, SHOT_AT. Nothing else in full.
The owner: "a basic animation using the in game rendering. First pass doesn't need full detail, I just want to see it in motion", and
"in the proposed perspective (from what the recruit can see)".

THE FILM: 55 s (45 to 70), real speed, 960x540, 15 pictures a second. The camera is where the game's camera sits behind the recruit: on the
ground for beats 1 to 3 (recruit seen from behind, low and near), on the cart's deck for the ride, looking ahead past the engines, then
turned back and down as the ground rises. It never cuts away to a view the recruit could not have. Small shake in the ride and the break.

HOW IT IS BUILT
1. One new file crates/game/src/introfilm.rs behind a dev flag `--introfilm` (and one line in crates/manual). Nothing runs without the flag.
   Nothing in crates/sim, play, net, view, look. The whole scene is a function of one number, the film's time t in seconds, so any moment can
   be drawn on its own: `INTRO_FROM=<s> INTRO_TO=<s>` film a stretch (step the simulation up to it without drawing).
2. The fighters are the game's own, in the simulation (a World of the flag's own with as many as MAX_PLAYERS allows) with real moves by scripted
   inputs as SHOT_PRESS does; put them on their marks by writing their positions each frame, as SHOT_AT does. If there are more people in a
   beat than seats, change who a seat is between beats while it is out of the picture. The recruit is a Novice. NO BULWARK ANYWHERE.
   If a move will not land in the right place in two tries, draw its effect as a simple shape and say so.
3. Set pieces are plain meshes made once, moved by t: the ground (a wide plain of the game's own ground colours, broken trees, a torn trail);
   THE CART (about 14 x 5 m on skids; travelling form, then opening: two outriggers swing out and drop, flukes fold down, one engine rises,
   a second unfolds beside it, two line drums); THE TAIL (a chain of about 14 plated segments, thick as the cart is wide, 45 m showing, along
   a curve that moves with t); one PLATE that cracks, lifts and comes off; two IRONS and two LINES (taut, thick as an arm); stone columns if the
   real ones fail; a BEAR of pale see-through light over the Champion; THE BACK (a ridge of plates from edge to edge of the sight, rising, turf and
   trees sliding off). Use colours already in the game (stone, wood, iron, the violet and blue of the classes). Boxes and tapered prisms are
   fine; every mesh has vertices; outlines come by themselves.
4. The ride: move the plain, the trail, the furrows and the trees past a cart that stands still, or move the cart; whichever is less work. Earth
   thrown up behind the flukes, deck tilting, the tail running ahead on taut lines. It must feel FAST: 12 m/s or more, near things rushing by.

BEATS (seconds): 0-7 the tail comes up out of torn ground ahead, sweeping; everybody moves at once. 7-13 the cart opens, part by part, each part
heavy. 13-25 the five moves on one plate, about 2 s each, in the script's order; the plate comes off. 25-39 both irons, lines taut, the tail
tears free and runs, THE RIDE. 39-48 it slows, the lines point down, the ground rises on both sides, the back comes up; axes at the lines, one
parts. 48-55 the tail comes down across the way, the ground breaks, the cart goes over and falls, black. Then 1.5 s of the pit's real first
picture (a still from `--underfall --novice` joined on afterwards is fine). Speaker lines as plain subtitles only if egui text takes you ten
minutes; else leave them out.

ORDER OF WORK: (a) set pieces and camera, one still per beat (small, 640x360) and SEND ME that sheet with the hash: do not go on to polish before.
(b) motion and fighters; (c) film in three stretches at once (three displays), join with ffmpeg to mp4 (h264, yuv420p, under 12 MB).
target/look-film.py shows how a film is grabbed window by window; a better way here: SHOT-like saving of every 4th simulated frame with Bevy's
Screenshot (no egui needed) into numbered files.
RULES: build through /home/user/video-game/target/look-queue.sh ./scripts/cargo.sh build --release -p game (or scripts/game-bin.sh). Commit each step
that compiles (end the message with the two attribution lines of `git log -1`); do not push. Delete only what you made. Stop what you start.
Report in ten lines: hash, paths, what is a stand-in, what is wrong. Aim: stills in 35 minutes, film in 90.

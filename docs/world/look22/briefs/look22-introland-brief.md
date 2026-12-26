# The intro film's place, its torn ground and the one long body
You make one new file, crates/game/src/introland.rs, for the film whose code is crates/game/src/introfilm.rs (behind --introfilm). Read first:
/home/user/video-game/target/look22-introflow-brief.md, the last part ("THE OWNER'S SECOND NOTES") word for word: that is your job. Another worker is
changing introfilm.rs at the same time (how people and the cart move): do not restructure that file; your only lines in it are `mod`-level: one call in
`setup` and one in `draw`, marked `// introland`.
Worktree: /home/user/video-game/.claude/worktrees/summit, branch look22/introland (cut from the film's branch). Build through
/home/user/video-game/target/look-queue.sh ./scripts/game-bin.sh. Nothing in crates/sim, play, net, view, look.
WHAT IT GIVES (country coordinates in metres; +x is the way the cart is dragged; the film moves the whole country past the cart by one transform):
1. `ground(x, z) -> f32` and the bowl's mesh from it: a flat floor (exactly 0 within 45 m of the line z = 0 from x = -80 to x = 420, because people run on
   it), gently rolling beyond, rising into ridges and rock walls at the rim. Faceted, in the film's own greens and browns, rock grey, distance bluer.
   One notch, one river (a flat ribbon with a darker bed, 14 m wide, winding, bright), running beside the line at z = 55 to 70 and into a hole of 45 m
   across at about x = 330, z = 40. Trees in stands, not evenly. Made once at the start, never per frame. About 60,000 triangles at most in all.
2. `scars(t)`: the swell and the crack line before the tail breaks out at (18, 0), the burst hole with its raised torn lip and tipped slabs, a trench for
   each slam (a list of times and places the other worker fills in), the furrow behind the cart. They appear when it happens and stay. Big torn sheets
   and slabs, no spray of small blocks (the owner dislikes them).
3. `body(t, from: Vec3)`: the reveal, one unbroken plated body, as the notes say, starting at the tail's root wherever that is, u from 0 to 1 how far the
   wave has run. The ground in front of the wave humps; behind it the body stands out of torn turf. Its line is a smooth curve that is easy to follow from
   the deck; no part hidden behind another for long.
ORDER: (a) the bowl and river: two stills, one from behind the recruit at the start and one from the deck looking back; (b) the burst hole; (c) the body
at u = 0.2, 0.5, 1.0 from the deck. Save each with `/home/user/video-game/target/look-save2.sh "<what>"` at once (at least every ten minutes; it commits
and pushes; push in no other way), stills in docs/world/intro/film1/land_*.jpg, and tell me the path with SendMessage to "main". Few steps, no wide
reading. Every mesh has vertices. Stop what you start; delete only what you made. Report at the end in eight lines.

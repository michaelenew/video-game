# Shelf round 1: build brief (one builder, one bundle)

Build ALL EIGHT lures in `ideas_A.md` (A1 Tumble, A2 Bobbers, A3 Hanging
Stair, A4 Hawser) and `ideas_B.md` (S1 drover, S2 tussock mat, S3 peg, S4
welling) together on top of the Underfall's roof, cheaply, then get the
bundle walked blind. Binding: `brief.md` in this folder (the owner's wants
and the hard rules) and CLAUDE.md, including its "Building" section.

- **Where.** Your own module for the top (suggested `crates/sim/src/shelf/`),
  raised into the Underfall place the way `underfall/summit.rs` raises its
  rocks (find that hook; keep any change in an Underfall file to the one line
  that includes yours, and say so). Do NOT touch x > -36 or the sight from the
  spur tip (-11, 535) into the pit. The mountain PEAK and the boulders RISE
  live today only on `origin/claude/world-underfall` (`git show
  origin/claude/world-underfall:crates/sim/src/underfall/summit.rs`); they are
  moving to the Shelf, so put an equivalent mountain (same place, size, two
  horns) in your module. The Underfall lead deletes theirs when ours merges.
- **Resolve, do not redesign.** A1 and S2 overlap on the ground; S2 is the
  near ground, so move A1 a little to make room (start dense -- touching is
  fine, piling on is not). The two ideas name different magic schools (Air,
  Earth): build both as written; play decides.
- **Cheap.** Stand-in art (whatever the existing drawing gives boxes by
  material). Natural outlines as data, scatter by rule with knobs. Moving
  things are drifts (`sim::drift`, functions of the frame). A lure that
  proves too costly to build in a day is cut, written down, and the rest go on.
- **Tests, only for what traps or breaks:** every mover in `sim::class::MOVERS`
  walks from the exit (-24, 574) to each lure's foot and back out (nothing
  traps); no drift crushes or strands a rider; the spur sight is clear; the
  frame budget and no-allocation tests still pass. Build through
  `./scripts/cargo.sh`, `-p sim`, one cargo at a time; report any BUILD ALERT
  line.
- **Then play it blind.** Read `docs/world/playbook/tools/play.md` and
  `docs/world/status/rig.md` for the play tool. Start TWO blind walkers, one
  `haiku` and one `sonnet`, one after the other or together: each gets ONLY
  the play tool and this instruction -- "You have just climbed out of a deep
  pit by a waterfall. Explore for 20 minutes of game time; go wherever you
  want." -- starting at the exit, no source, no docs. Each ends with the
  report form (plan §4e: what I did with frame numbers, the moments, where I
  was lost or bored, "I wish I could", "it would be cool if", would I go on)
  and the two Q1 questions at pauses (what do you want to know now; where
  would you go to find out). Keep their reports verbatim.
- **Report** to `docs/world/shelf-r1/results.md`: a lures table (id, pull,
  challenge, reward, where, verdict per walker: went to / shrugged / missed,
  with frame numbers), the walkers' wishes verbatim, per model, what you cut
  while building and why, costs (step time, drifts, solids), and pictures
  from the exit if the picture scripts work (`scripts/game-bin.sh`, SHOT_AT).
  Commit on your worktree branch and tell me the branch and commit.

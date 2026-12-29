# What the owner said from 2026-12-28 on (later rulings)

Continues [`feel-and-fun.md`](feel-and-fun.md). The owner's words, dated, with the state of each.

## 1. Said 2026-12-28, later the same day

- **A mark where a move touches any surface.** The owner: "I want to copy
  something from doom. Our 'splashes' on a hit touching the ground read
  really well. They help calibrate the user to the range of their moves and
  it feels like the world is responding. We should do that for all moves on
  all surfaces, so that it isn't just limited to water." State: QUEUED,
  not built. Today only water answers (`view/src/splash.rs`,
  `sim/src/state/water_shots.rs`). MINE: this is about a move's own volume
  meeting the world, not a hit on a body, so "generic hit signs stay
  simple" is untouched.
- **Fewer saved states, more replay.** The owner: "If replay is fast enough
  we could keep fewer saved states and roll forward the few extra frames."
  State: TO MEASURE, nothing changed. The rollback library (ggrs 0.11) has
  this as a switch (sparse saving: keep only the last confirmed frame);
  the measurement owed is one save against one `advance` in
  `net/tests/budget.rs`. See `roadmap.md` section 3.
- **The first hunt is balanced for a class.** The owner: "First hunt is
  balanced for a class, not the recruit". The class is chosen at the top of
  the waterfall, before the hunt. So the Elementalist's 11 to 15 s kill and
  the Dual mage's fights left open at 120 s (`creatures/first-hunt.md`) are
  faults to mend, and the Recruit's table is not the measure. State: OWED.
- **Morph evolution: no words, zoom in and show it.** The owner, of the
  second pass (`docs/world/systems/morph-in-play/`): "'Bigger' and 'new
  head' aren't reading right. Just zoom in and show the change I think for
  morph evolution". So the callout word goes, and a feeding pulls the
  camera in on the morph while it changes. State: OWED (camera is Engine's).
- **Packs: more than four animals live, and a group feels like one kind.**
  The owner: "We need more than 4 animals live at once, and I want groups
  of individuals to feel similar. It's okay to have tweaks, sexual
  dimorphism, size dials, juvenials, and other post generation adjustments,
  but they should generally feel the same and can fight all together." So:
  the four-awake limit (`breed::world::Pool`, 512 B) is to be raised, a
  group is several individuals of ONE kind with after-generation variation
  (size, sex, young), and they fight as a group. This replaces "kin by
  role" knots. State: OWED; cost to be measured first (bytes, frame budget).
- **The bowl above the Underfall is the continuity work.** The owner: "The
  bowl above the underfall is the same as scene continuity work, or maybe a
  strict Superset thereof". One piece of work, not two.
- **The Shelf carries the attacker's marks.** The owner: "The shelf should
  have the markings of the thing that attacked you, insofar as that makes
  it rubble." So the Shelf is not rubbled for its own sake: it shows what
  the thing that hit the caravan did to it. State: OWED (Underfall).
- **The harpoon video.** The owner could not find it: "the channel is
  candlesan". To be looked for on that channel in the next research pass.
- **Show everything we can; tell only what showing cannot give.** The
  owner, 2026-12-28: "A new maxim to follow: we should show everything we
  can, until telling gives something showing cannot. The medals being
  shown, the morph evolution being shown are good examples where there's
  nothing to gain by telling. The numbers are a tell that there's no good
  way to show; 'how much' can't live anywhere but in a tell, so that's what
  we do. Similar with some of the teaching elements: we cannot reach
  through the screen to show a precise frame window, so we tell the player
  the first time we need them to do it." A rule for every stream: before a
  line of text goes on screen, say what it gives that a picture could not.
- **The first fights are paced by openings.** The owner: "I think the first
  fights should be paced by openings, since that's a mechanic they won't
  have encountered and should learn." State: in work on
  `claude/world-first-hunt` (`creatures/first-hunt.md`).
- **The monster collapsed the pass.** The owner: "The monster collapsed the
  pass." No barrier of magic: the Shelf's marks are broken rock only.

# Marks that are no plain click (Systems 18:34Z; my answers sent)
1. Use::Lit (claude/world-systems-courses-four 8673997): right click, a BURNING gust. Right button's face with a rim of standing flame blown to one side. Goes in the first set.
2. On the beat (gold): face with a gold band as his beat's HUD mark. Straw goes paler so gold is only this. Shine at the moment if the snapshot says so.
3. The WRONG one: an X of two charred planks with white ends, no face, no stack. The only X.
4. A section that shuts: gate comes down a tooth at a time, red near the end; targets: rope ring at the foot burns round like a fuse. Needs frames left and in all.
Why: docs/world/first-hour/courses-method.md on claude/world-systems-firsthour.

# The names, fixed (Systems 19:43Z and 19:51Z; pushed with the sections)
- The wrong target: `Mark::WRONG` (`using == Use::Never`, click None: test for it BEFORE None is read as straw).
- On the beat: `Mark::of(click, Use::Beat)`; shine when the crosshair's own ticks say the moment is now.
- A section's time: `World::section_time() -> Option<(u32 left, u32 all)>`; None when nothing runs out.
- Frames since the last counted blow: `World::target_since_blow(k) -> Option<u16>`: time the break-off from it, a third of a second.
- New variants break an exhaustive match on `Use`.

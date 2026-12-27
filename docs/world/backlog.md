# The owner's backlog

Things the owner has asked for that are not the current job. "Just put these on the
backlog and address them when it makes sense, don't pivot just to address all this
immediately" (2026-12-19). Each is in the owner's words, with whose it is. A lead takes
an item when its own work reaches it; the coordinator strikes it through when it is on
the line.

## From the 2026-12-19 play-through

The prisoner premise quoted in item 3 is dropped (2026-12-23: a recruit), and the cutscene is paused (2026-12-26).

1. **Bred creatures pop, do nothing, and crowd** (Creature). "generated creatures just
   kind of pop into and out of existence, don't do or take damage, and there are too
   many of them. I assume it's just because it's still under development". Note: the
   tests say they take and deal damage; the owner did not see it. Find out why in the
   real game before assuming it works.
2. **The morph should feel alive** (Systems). "The morph stands quite far away from me
   almost always. I want it to feel more like an alive thing, coming close when no
   danger is around, going and hiding when there is. I also fed it the brackenmaw
   trophy and nothing happened; I'd like it if something did happen."
3. **The caravan's wreck nearer the start; the opening cutscene** (Underfall; cutscene
   unassigned). "The wreckage of the caravan is far from where you start. In the end,
   the way this opens is a cutscene where you're a prisoner, something something, big
   earth thing attacks from underground (it's far too big to see all of it), the ground
   collapses, creating the cascade on which you start. So the caravan should be closer
   to where you are."
4. **A cave made by a simulation** (Underfall builds, Look draws). "The crystals on the
   ceiling highlight that the ceiling is quite flat and boring, and as a result the
   crystals don't actually look that good. I'd write some kind of sim for this cave to
   make it feel more cave like. Water dropping, pools forming, stalactites and -gmites.
   That saves you from hand crafting everything by hand and gives some kind of a
   "natural" basis, and we can then bake it and tweak it to be just right. It also
   means we have a template we can use in the future to make more caves or similar
   areas"
5. **The way up the waterfall** (Underfall). "The mound next to the waterfall wasn't
   quite what I'd envisioned. I pictured various sizes of stalagmites and boulders all
   clustered around the base of the waterfall, forming a path all the way to the top
   (then maybe the roots or parts of a tree take over, there are some floating stones
   to convey that reality of this world, etc). It's a magical-natural jump course that
   takes you up the waterfall. And it's okay if the waterfall itself isn't a pure drop
   from top to bottom, it can flow over roots and stones and such. I don't hate the
   mound to be clear, but if we're putting something clearly "creature made" like that
   we should have a planned reason for it."
6. **The rules of magic in the world itself** (design; Creature lead's magic document
   is the natural home, with Underfall and Look as readers). "I also think it'd be
   beneficial to think through the rules of the magical elements as we progress through
   this build. Obviously not every rock floats, but it's not an uncommon thing. I'm
   thinking of it kind of like magnetism. You can magickize natural elements, then
   they'll stay that way for a while and slowly lose their magickization over time. So
   you can find some rocks that are completely solid midair, and some that are kind of
   like a mostly deflated balloon that will bop around as you push them. Same with all
   the elements: fire can get magicked into sticking around or into odd shapes, you can
   make sustained jets of air (maybe that's what the updrafts are), the crystals on the
   ceiling glow by light magic (and it'd be a really cool touch if there were some
   corresponding dark magic to balance that out - so light and dark always come paired
   in this world), and there are probably some things (trees, maybe some stones, etc)
   that can change shape to match the champion's shape shifting. Blood and shadow magic
   seem inherently animal to me, so maybe they don't appear in nature, or maybe you can
   think of a compelling reason they belong as part of the world"

## Carried from earlier

- Body variety past boxes on sticks: curved backs, tapering, segments (Creature).
- The fall as a goal: 0 of 8 blind walks headed for it; no waterfall sound exists (Look,
  Underfall). Items 4 and 5 above and the "up, and just out of reach" principle are the
  owner's own answer to much of this.
- Why walkers stare at the floor in a fight: the spear's thrust, or how the rig points
  the look (Rig).
- Kit through Restart in a hunt or arena; morph through Hunt/Arena/Versus trips
  (Systems).

## Found by the fleet, 2026-12-19

- **Single slow frames at the great tree's foot** (Engine). Per-frame timing there shows
  single frames of 300-630 µs on the line itself, past the 347 µs budget; `budget.rs`
  takes the best of three 600-frame averages and cannot see them. Not caused by the bred
  creatures' rounds (line and head level). The Creature lead has a scratch per-frame timer
  it can commit as an ignored test.
- **A stone warning is delivered but not read** (Underfall, Creature, Look). Walkers answer
  every windup by dodging; stone's answer is where you stand, and nothing teaches it. Wants
  a first, low-stakes lesson near the start and a floor mark that reads as stone's own.

## From the owner, 2026-12-19 (later)

7. **Swimming and water creatures** (Engine for water movement; Creature for what lives
   in it). "Eventually we do need to flesh out swimming and water creatures too,
   especially if this first place is meant to have a substantial presence of water. It is
   very clearly unfinished to simply walk into the water with no resistance, and keep
   walking along the bed with normal land traversal movement". Until it exists, no route
   depends on walking a lake bed.
8. **Who built the spiral** (Underfall, with the Creature lead's stone school). The owner
   likes the ordered spiral up the mound by the fall and wonders "what kind of creature
   built it". It needs a maker and a few more signs of that maker.

9. **Animals leave marks** (the owner, 2026-12-19; Creature lead, when its turn comes):
   "worth looking into how we fold this into the procedural animals as a behavior and
   artifact. Digging dens or making mounds, webs, nests, scratch marks, etc are all marks
   that can make a place feel inhabited and alive." A look-into first, not a build: which
   body plans make which marks, where the marks go on the map, what they cost.

10. **Day and night in the animals' genomes** (the owner, 2026-12-19; Creature lead for the
    gene, Systems and Engine for the cycle itself, when it makes sense -- a direction, not
    an order to build now): "I am realizing we probably also want to fold nocturnal /
    diurnal behavior into the animals genomes. Eventually I think hunting animals becomes
    either the main system or a major subsystem, and a day night cycle helps with
    strategizing about how to approach one. A day or night expedition may have different
    risks, different monsters on the trek, different fight proper, or perhaps a stealth
    mode to get the eggs." Open questions for the look-into: what the clock is (it must
    live in the snapshot); what a sleeping animal is (the generator already has resting
    and waking by distance); how the roofed Underfall tells day from night (its two
    holes); whether stealth is a mode or just what a sleeping animal allows.

11. **The rig: intent from the tester, moment-to-moment control from a bot** (the owner,
    2026-12-20; Rig lead, next after Look): "I think what it lacks right now is second to
    second fine grain control. The AI can express intent but not moment to moment control
    efficiently. A bot is the opposite. I wonder if we ought to improve the bots moment to
    moment abilities, then give the AI a way to express at a high level what the bot
    should do. A general 'go here', fight or escape as intent. Then the bot side of the
    rig would be able to handle pathing, kick out to the AI if something unexpected
    happened, could do the jump courses, etc. ... Screenshots and short recordings should
    give enough for the agent to set intent and review to express feelings, even post
    facto ... and we could potentially do a 'many universes' split where the playtester
    can queue a spawn from a specific point with its revised intent if we want." The
    owner's reading of a walker that fell and stuck: partly a world issue (nothing should
    wedge) but more a harness issue (jumps are fine control an agent is not good at).
    Coordinator's notes for the look-into: the bot may only aim at what has been on the
    tester's screen, or it will hide the very thing the walks test (can a player see the
    way); the bot's skill should be a knob (a clumsy person to a perfect one) so many runs
    give a difficulty figure without an AI in the loop; the snapshot already makes a fork
    from any frame cheap.

- **First look gone dark?** (2026-12-21, for Look's next turn): the wake-spot picture in
  docs/world/playtests/round12-underfall/1 is near-black in the trees and ground, against
  docs/world/light12/a_open_after.jpg a day earlier; same capture command. Either the
  light changed on the line or the one captured frame catches the fall's flashing light
  on a dark beat. Find which; a first look must not depend on the beat.

12. **Build time** (the owner, 2026-12-21; in hand now, coordinator measuring, Engine lead
    to fix): "Latest round took most of 2.3 hours building. Build needs to be optimized,
    and there needs to be a recurring alert for build optimization when builds get over 10
    minutes." Standing rule from this: any single build or test-build over 10 minutes is
    reported as a build alert, and build optimisation is scheduled when one is.

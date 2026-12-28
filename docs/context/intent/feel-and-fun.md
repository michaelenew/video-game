# What the owner has ruled about feel, fun and failure

The owner's answer of 2026-12-28 to the research synthesis
([`docs/design/feel-and-engagement.md`](../../design/feel-and-engagement.md)), in their words. This page is
part of [intent](../intent.md): it is direction, newest ruling winning. The research is the evidence; **this
page is what this game does about it**, and where the two conflict on a matter of fact the owner said
"Follow the research where there is conflict, not my ideas." Where this page and a design document disagree,
one of them is wrong and both get fixed. What is built from it, and the weak places the game has today, are
listed at the top of the research page.

## 1. What the game is for

- **Challenge and fellowship come together, and they are the core.** "Fellowship and challenge come together
  here. The game is built on a core that fundamentally limits what it can hold for the sake of exacting player
  to player and multiplayer vs monster encounters."
- **The order of the kinds of fun is agreed** (Discovery, Challenge, Fantasy, Sensation, Expression, with
  Fellowship joined to Challenge): "I do agree with your list though on the ranking". It is "a nice little gut
  check, not something to act on". "I believe 'scale' and 'sensation' are very closely related here".
- **Challenge gates discovery; discovery does not win over it.** "I disagree with your 'discovery wins'. The
  challenge gating a discovery makes it all the more worthwhile." Jump sections exist for this: "a variation in
  the kind of challenge, and one that allows us to take the player over beautiful vistas (sensation) or show
  them the hint of what's next (exploration) ... all the while the player is solving the challenge that makes
  the end goal an achievement, not simply a thing worth having. The same should be true throughout: mechanical
  improvements or changes are earned in a moment of triumph after fair failures proving the worth of the
  promised thing (and if the moment of earning is punctuated by a beautiful view, more's the better)".
- **"This game needs failure. A challenging game without failure is not challenging."** The owner's reading of
  why players want it: "failure points at a goal worth achieving for its own sake. A hard thing is worth doing.
  It's not failure per se, but what the failure means."
- **Kinds of fun split by how many right answers they have.** "'exploration and wonder' would fall under
  options, whereas 'accomplishing a goal through skill' would fall under one option that is challenging to
  execute." Be "intentional about those moments": "too much room for interpretation can lead to ambiguity."
- **Many right answers, at least one guaranteed.** "I think this game must tend towards many right answers
  because of the grown creatures. Making sure there's at least one is a good practice."
- **"Boring happens iff there is no learning"** is doubted: "It feels too limited; surely there are kinds of
  fun that don't involve learning, but I could be wrong." (The coordinator's reading, MINE: it holds for
  Challenge and Discovery and fails for Sensation, Fellowship and pastime. Checked: [`juice-failure-calibration.md`](../../design/juice-failure-calibration.md) agrees.)
- **Feel is short and long.** "Feel is definitely a short and long term thing for our purposes." The owner's
  own earlier three layers "over-focused on the moment and action, but missed considering the outcomes or
  anything that carries over from moment to moment."

## 2. Commitment, controls and fairness

- **Fighting-game timings, and commitment is answered by the abilities.** "This game leans to commitment with
  fighter game timings instead of weighty dark souls timings." The plan, "subject to testing, feedback, and
  ideation": "Abilities should shift low level play to a choice about when to commit, because they're
  mechanically simple. High level play should tend towards a platform fighter on the main clicks, with the
  story punctuated and stage reshaped by large, heavy abilities. The committed set of moves is something we'll
  reward in damage early on and in strategic advantage late." "This game's identity must allow both expressions
  of commitment and cancelability with a clear relationship between them based on skill level."
- **Fair and punishing are axes, and get numbers.** "Attaching a number to those might be reasonable in
  addition to the qualitative descriptions" (seconds lost, frame-perfect tricks, tedious sections).
- **Every failure on a movement course is explainable, and so is the fix.** "Too early, too late, not far
  enough, etc need to be clear, and I think also the fix should be clear to avoid frustration. Where we expect
  trial and error to get the right combination, there needs to be a cushion."
- **Precision or leniency in the controls waits for playtesters.** "I haven't had many moments where I felt
  like 'I hit that!' but it didn't register ... This will become clear from playtesters." (So late-jump grace
  and corner nudges are NOT decided; nobody adds them unasked.)
- **Movement, spacing and feel might be one number.** "A number that gives a good correlation to the feel of
  the movement. I don't know to what extent that is worth pursuing, but ... it cuts at a lot of what we've
  worked through in the training courses." FLOATED: being researched (section 6).
- **Teaching without words is at a fine balance now.** "I like teaching without words or prompts. I think we do
  that for the most part, and the numbers system is no small part of that, but this is a game that has
  complexity that Mario does not ... There are parts of this game a player may straight up never know about
  unless someone tells them, like structure jumping."

## 3. Juice: the world answering the player

- **Juicing is its own subject, not the third side of tuning and streamlining.** "The juicing covers a lot of
  the issues we've had: the numbers feel, hit registry and adding knockback, hitstun, feedback animations on a
  hit that don't play on a miss, etc." It is "subtle differences that show the world is responding to you that
  add up to a good feeling. We have several: hitstun, numbers, damage, animations (yours and the adversary's),
  and probably some I'm missing." Worth "diving into: breakdowns of individual actions and why they feel good".
- **Freeze on hit is not to be touched for now.** "Freeze on hit is harder for us because this is an N player
  game. 7 frames of hitstun becomes 7 frames of vulnerability for your partners to gang up, so the effect is
  N-fold ... I like our current hit effects; I don't know we should touch this for now".
- **Why the "!" and the numbers are what they are** (the owner's reasons, recorded so nobody re-derives them):
  1. "it offers a way to see otherwise subtle damaging effects. The reaver's 1-4 marks are rightly small
     animations, but giving them their own hitstun or hit animation would be a balance problem."
  2. "an immediate way to engage with small changes in behavior effecting small but meaningful changes in
     damage. An on-tempo champion hit does more damage, but there is essentially 0 visual indicator without
     the number ... The number puts the fact they did something different and good right in their field of
     view".
  3. A balance between two traditions: old online role-playing games (MapleStory, Ragnarok Online) make the
     number "part of the reward (in your face, visual pleasing)", competitive games (League of Legends, Smash)
     "make it more optional". Here "all numbers are deterministic, and subtle but good behaviors are called out
     with a ! and/or a higher number, so you have immediate feedback about what you should be doing more of, a
     good visually pleasing feeling, and a clear and obvious way to calibrate what is mathematically better
     (once we get into builds and whatnot), and a consistent way to express 'you did damage' so that we don't
     have to think of a new play on animations showing impact every time we make a new monster."

## 4. Rewards, medals and advancement

- **Medals are feedback only, never gates.** "My proposal on the medals was never a reward as gates, they are
  feedback only. Completing a course at all is trivial, earning medals is optional." "I think it's okay if the
  game demands unusual precision for an optional reward". Failure that withholds "something purely extra and
  optional" is "a different system feeling-wise" from failure that is death.
- **Class advancement is progression as reward.** "the model is all MMOs (even recent final fantasy games) and
  I think it is tried and true. I think it differs because it is 'progression as reward', not 'reward as
  gate'."

## 5. Creatures

- **A creature's warning varies by its design.** "Some are big and committed, some are small and fast, and some
  are slow and small. We want a gradient; we also want genuine variety on the whole and overall difficulty
  while being fair. For the most part, I lean towards a monster's abilities should be bigger than most games,
  because our characters are faster than most games."

## 6. The rig (the game told in prose) and the research

- **Two things wanted of the rig. First, precision**: "Multiple agents should generally say a right thing. This
  is measurable; we should implement a spot checking practice that every so often multiple agents get the same
  thing and we expect correct outcomes each time." Where a split in reading is intended, "there would be more
  than 1 right answer", on purpose. (The second was not named; the same message says the rig reads "very
  mechanical right now ... a novel it is not", which the coordinator takes as the second: MINE.)
- **The net of the verbs is cheap**: "something an agent does internally by instruction, so it is cheap to
  build."
- **The narration covers the time between actions.** "I think your narration plan misses downtime and
  exploration ... The narration should also support the moments between action."
- **Calibrate against the owner first, other games second.** "Calibrating against my feedback or the feedback
  of playtesters I relay is the best calibration tool we have". "It would be worth calibrating against other
  popular games as well ... whatever approximations we do would be helpful (maybe there are browser games, or
  transcripts of playthroughs, or something). This would be especially useful for pacing."
- **The schools are not independent; reduce them.** "As a rule the schools seem not mutually orthogonal, and
  not generally linearly independent ... It is worth a stab at eigen-decomposing these schools into more
  fundamental underlying principles, though we will likely never invest the effort it would take to verify
  them; still worth it to have a crisp mental model that spans the same design space rather than 8 messy
  overlapping ideas." "finding any null space would be exceptionally useful as that is where a game's true
  freedom ought to lie."
- **The broader additions all have a place**: "All your additions have a place, you should scope and plan
  those." (The table "Broader than the rig stream" in the research page; the plan is owed: [roadmap](../roadmap.md).)
- **How to build it**: "we need to intelligently and judiciously apply it. We should build piecemeal starting
  with what is useful now so that we get immediate feedback about if what we're doing is working".
- **Where it sits**: "I want all this work front and center in the index with clear references elsewhere for
  how it guides intent and decisions, as well as internal examples of these principles applied or weak areas".
  "The immediate goal after that remains to polish the first hour of game play as much as possible, and if the
  most effective way to get there is to build more of the rig this research supports then that's a great
  stepping stone".

## 7. Said the same day about the first hour and what follows it

- **The morph is hard to miss** (2026-12-28): "I want the morph to be hard to miss. I want playtesters to
  interact with it. I want to see if there's an 'little guy' effect with it." Short term: "we just let the morph
  evolve slowly but with each step having a clear change without needing an egg start, and remove the egg prose
  from the game." Feeding gives "obvious but gradual change", and "some zoom in and focus or other way to
  emphasize the morph transforming immediately after the player feeds it a thing". A fault to fix: "Right now I
  can feed trophies before eggs, which iiuc does nothing and definitely contradicts the text in game." Eggs in
  the Underfall and how feeding works long term are backlog ([roadmap](../roadmap.md) 3). BUILT 2026-12-28 on a
  branch (no cage, no egg, a step a feeding): [morph-in-play](../../world/systems/morph-in-play.md).
- **Underfall animals come in species clusters, and the ledges at the start become collapsed rubble**: asked
  "related kinds grouped with open ground between, or several of one kind together?" and "the ledges where you
  wake, or the Shelf over the pit?", the owner answered "yes and yes". Read (MINE) as: both kinds of cluster,
  and the rubble is where you wake; the Shelf over the pit is asked again before it is touched.
- **After the first hour is polished**: "we'll want to work out the first cut abilities system and the intro
  cutscene along with all the support that needs, plus make sure abilities work well in pvp. These go hand in
  hand, and they're the second half of the promise of advancement (the clicks are the base, the abilities are
  the icing on top) ... 'you will get to do these cool things you saw in the cutscene, abilities are how'. I
  think this closes the loop on the promise we want to make in the intro: big characters, bigger monsters, real
  stakes, and getting to that point is a challenge worth surmounting. Also worth tackling for the intro are
  obvious holes in the continuity, like the trees not poking through the underfall's ceiling."
- **The waterfall hole's slowness goes unprofiled for now**: "the slowness is a hard edge for the backlog in a
  game pre-alpha". A rented machine with a real graphics card is a backlog idea: "me profiling isn't going to
  scale" ([roadmap](../roadmap.md) 3).
- **The size limit on the world's state is questioned, not changed**: "I am not mandating a change here. I want
  to know why the limit is what it is". Answered from [`architecture.md`](../../design/architecture.md) "The
  frame budget": the state is never sent to a peer; the cap is the cost of copying it every frame of a rollback.
- **Usage this week**: stop at 97%; "you don't need to drop to 1 lead". **Main**: "You can merge the full line to
  main provided you have reason to believe a human player would not be affected."

## Keeping this page true

A new ruling on any of these replaces the line here, with its date. A ruling that settles one of the FLOATED
items moves it out of section 2 or 6 into the section it belongs to.

## 8. Said 2026-12-28, later the same day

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

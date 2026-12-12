# After the hunt: what the player does once the Brackenmaw is down

2026-12-09. Written from the sim at `claude/world-creatures` c0700195 plus the
`headroom` clears; nothing here is built. Source of the wish: blind walk 7
(`docs/world/playtests/2026-12-08_underfall_blind_7.md`) -- "the end of a fight
said plainly 'it fled' or 'it fell'", "what do you want when it is dead".

## What the player is meant to do next

Killed, the Brackenmaw leaves the herd alone for good, and the player is meant
to feel they have taken the shore: the herd lifts its heads, comes back to its
water, and the wading goes on without a shadow in it -- the place can be
*watched* now, not only survived. Resting at its den (it went home hurt and
lives), the player is meant to know it is there and hurt, and to choose: finish
it while it sleeps, or leave it, knowing it will take again.

## What the sim does today

Measured on the Underfall with the whole herd in the world (`stock_whole`) and
the hunter's health set to 0 with a fighter beside it; 2,400 frames (40 s)
after.

- **`hunting()` is false and nothing is won.** The Underfall's herd is
  resident, and a hunter at its loop is the place's too (`World::resident`), so
  `hunting()` stays false after the kill. No `Phase::RoundOver`, no `hunt_won`,
  no `quiet()`, no `drop_trophies`, no `valley.credit`. The play tool's
  `Kind::Won` ("the hunt is won") is only raised from `RoundOver`, so it never
  fires here. The only line the tester gets is the generic `m0 <name> dead`
  (`Kind::Kill`, observe.rs), and only while the body is on screen.
- **The herd does not react to the hunter's death.** The pack's mood byte did not move and
  all ten animals alive and grazing for the whole 40 s. The lakestilts' startle
  and mourning code (`species/lakestilts/rules.rs`, `mind.rs`) is keyed to a
  *lakestilt* dying; `brackenmaw::killer_at` only names the hunter while it is
  alive. The morale knobs (`a death scatters them`, `a rout regroups`) are all
  zero in `lakestilts/tuned.rs`, and are about the herd's own dead.
- **The body stays, for ever.** The dead hunter is still `monsters[0]` (health
  0, `alive()` false) after 40 s; nothing removes it, and nothing times it out
  (`Knob::BodyLies` is only the *kill's* carcass, the young it dragged, and
  that one is in the herd's critters, not the hunter). How the renderer draws
  it was not checked.
- **Nothing brings it back.** The take rhythm (`take.rs`) belongs to a living
  hunter; with it dead there is no later take, in 40 s or after.
- **The den reads as nothing.** `brackenmaw::resting` (alive, at its den, to be
  found) is the only "finish it here" state; a dead one has no state at the den
  at all, and the Meadow does not know (`meadow.rs` asks the hunter only
  while it is `alive()` and hunting).
- **The thread** (`underfall/trail.rs`) is now cleared when it dies, so a dead
  hunter does not leave a trail to nowhere (this branch, test
  `a_hunter_that_dies_on_its_way_home_takes_its_thread_with_it`). Before, the
  marks stayed for ever.
- **Nothing in the place changes**: no cairn, no trophy on the floor (the
  trophy path is `hunt_won` only), no reward, no flag in `valley.beaten`.

## The gap, named

**Killing the Brackenmaw ends nothing: the sim has no "it fell" event for the
Underfall, and no consequence for the place.** The valley's whole vocabulary
for an ending (won -> quiet -> credit -> trophies -> a rested range) is tied to
`hunting()`, which the Underfall's resident herd deliberately turns off. What is
missing, in order of what the testers asked:

1. A plain line when it falls or goes home, for the play tool and the HUD
   (`Kind::Won`-like, or a new `Fell`), and the same for "it went home hurt"
   (the break-off is already a state, `going_home`, just never said).
2. A body that lies for a time and then goes (a knob like `BodyLies` for the
   hunter itself), so a dead hunter is a corpse and not a permanent slot.
3. The herd answering: heads up, regroup, return to the shallows, once.
4. A thing to take away -- trophies from `drop_trophies` -- and a credit
   (`valley.credit`), which means deciding whether the Brackenmaw's death is a
   hunt won on a place that is not a hunt.
5. Whether it comes back (a later hunter, a rested place), which is a design
   call, not a code one.

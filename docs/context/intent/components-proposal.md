# Proposal: the component catalogue (for the coordinator's agreement; nothing built yet)

**Scope:** the whole project and this index. **State: PROPOSED, 2027-01-02.** Answers the owner's direction in
[components](components.md). It changes no code and no existing page until agreed; step 2 is the sweep.

## What went wrong, as a search failure
`sim::heave` (plates of broken earth) was built on 2026-12-26 for the intro. Its only index line was
"PAUSED with the intro's scene", under *places*. Three things had to fail, and each is a design input:
its **state was inherited** from the scene that first used it (paused), it was **filed under its first user**,
and it had **no name a later reader would search for** ("plates", "ground that breaks", "shattered earth",
"heave" are four words for one thing). So the catalogue needs: a state of its own, an entry independent of any
user, and aliases. It also needs a cheap lookup, because the existing rule ("before you build, look it up here")
only works if looking it up finds it.

## (a) One entry
A component is the smallest piece that means something alone and that other work could use. It is listed when it
is made, by whoever makes it, whether or not a second user exists (the owner's own test: at the time the plates were
added their only user was the cinematic). One block per component, in plain markdown a script can read:

```
### heave-plates: Ground that breaks into plates
- is: the ground as plates in a map-fixed pattern; a body along a line lifts, tilts and settles them; riders ride, a braking plate throws, an edge is a ledge.
- aka: plates, heave, ground that breaks, shattered earth, broken earth
- kind: system            (system | creature | place | scene | tool | look | sound | rule | data)
- state: BUILT 2026-12-26 (its own; the words are MAINTAINING's: BUILT, ON BRANCH, PAUSED, OWED, PROPOSED, SCRAP, STALE)
- lives: `crates/sim/src/heave.rs`; `crates/view/src/heave.rs`; `crates/game/src/heave.rs`; [0046](../../design/exploration/0046_ground_that_breaks.md)
- needs: terrain, aim
- used by: intro-scene (BUILT use), pass-breaker-ground (OWED: not used yet)
- try: `cargo run -p game -- --heave`; tests `crates/sim/tests/heave*.rs`
```
`needs` names components. `used by` names components **and workstreams**, and may say a use is OWED: that is exactly
the plates' gap, now visible on the plates' own entry. A state is never copied from a user: a scene's PAUSED says
nothing about the systems inside it, which keep their own line.

## (b) Where it lives, and the one-line rule
`docs/context/components/README.md` (proposed): one line per component, grouped by kind, **generated** from the entries (name,
`is`, state). `docs/context/components/<kind>.md`: the entries (system, creature, place, scene, tool, look-and-sound,
rule), each page under 220 lines, split by family when it grows. `scripts/components.py` (proposed) reads them:
`find <word>` (searches name, aka and `is`), `why <id>` (needs, used by, both directions), `gen` (writes the README
lines and the reverse `used by` for components). **MAINTAINING.md's rule stays: change the line, do not append.** The
catalogue becomes the one place a component's STATE lives; a subject page keeps its narrative and points at the id
(`→ heave-plates`) instead of restating the state, so the two can never disagree. Streams (streams.md) gain one line
each, `uses:` a list of component ids, so a workstream page answers "what does this stand on" and a component page
answers "what stands on me". The existing [code map](../code/README.md) stays as the where-is-it map of modules; a
catalogue entry's `lives` is its pointer into it.

## (c) How it stays true without a person remembering
`scripts/check-context.py` (run by the gate) would fail on: an entry with no kind, no state word or no existing `lives`
pointer; a `needs`/`used by`/`uses:` naming an id that does not exist; a stream with no `uses:`; a **top-level module
(`crates/*/src/<x>`) that no entry's `lives` covers** (the fault that would have caught the plates: a new module cannot
land without being listed, in the commit that lands it); a generated README that is stale. It cannot judge whether a
state is *true* ("BUILT" on something broken): for that, a soft warning when a component's `lives` files have commits
newer than its `state` date (advisory, not a fault), and the sweep's spot check below. It also cannot force a *use* to
be listed; what it can do is make `scripts/components.py find` the named step before building ("look it up"), and make a
new stream's `uses:` line a fault to omit, so the question "what existing components does this stand on" is asked once,
at the start of every stream.

## (d) Worked example (drafted here in full; a reader from "pass breaker gameplay" reaches the plates in one step)
- **pass-breaker-gameplay** *(workstream, [first-hour/quarry.md](../first-hour/quarry.md))*: uses: pass-breaker-monster, heave-plates *(OWED)*, pass-breaker-ground, underfall-passes.
- **pass-breaker-monster** *(creature)*: is: the burrowing tail and its ambush; aka: the quarry, the burrower, the tail;
  state: BUILT (live ambush); lives: `crates/sim/src/breed/quarry.rs`, `crates/sim/src/burrow.rs`, `crates/game/src/quarry.rs`,
  [design](../../world/creatures/quarry/design.md); needs: heave-plates; used by: intro-scene, underfall-experience, pass-breaker-gameplay.
- **heave-plates** *(system)*: as in (a); used by: intro-scene, pass-breaker-monster, pass-breaker-ground *(OWED)*.
- **pass-breaker-ground** *(look, OWED)*: is: what the ground does under the monster; lives: `crates/game/src/bowl_ground.rs`,
  `bowl_holes.rs`; needs: heave-plates, drawn-soil-mesh; state: the smooth swell is BUILT but is the wrong thing (owner, 2027-01-02).
- **drawn-soil-mesh** *(look)*: is: the soil drawn as a mesh (`bowl_holes`, breakage); lives: `crates/game/src/bowl_ground.rs`;
  needs: heave-plates; state: BUILT; its own check: a fresh mesh handle per change (ground-break.md).
- **intro-cutscene** *(scene)*: is: the opening film as played; state: PAUSED; needs: intro-camera-work, pass-breaker-monster, heave-plates.
- **intro-camera-work** *(tool/look)*: is: the directed cameras and rehearsal shots; lives: `crates/view/src/rehearsal.rs`,
  `crates/game/src/introcut.rs`; state: PARTLY (new sweep and Vise shots built, directing unfinished).
- **underfall-passes** *(place)*: the Underfall's routes the monster cuts; lives: `crates/sim/src/underfall/`; state: BUILT;
  used by: underfall-experience, pass-breaker-gameplay.
- **underfall-experience** *(workstream)*: uses: underfall-passes, pass-breaker-monster, heave-plates.
So `why heave-plates` lists intro-scene, pass-breaker-monster, pass-breaker-ground (OWED), and `why pass-breaker-gameplay`
lists the plates in one line. (Ids, states and the passes' exact meaning above are my reading of the pages and code and are
checked in the sweep, not here; the paths were checked to exist.)

## (e) The sweep: how, and how long
Sources, by size: ~470 top-level entries in 15 crates (sim 82 modules in `lib.rs`, game 170, look 44, view 40, hunt 20, play
20, net 18, tell 28, anim 12, eye 13 ...; about 560,000 lines), 117 context pages (about 2,700 lines), ~70 design documents
and 54 explorations, 963 markdown files in all. Method: **start from the module lists and the crate-level `//!` headers and
the [code map](../code/README.md) (628 lines, already one line per module), group modules into components by what they are
for, then attach states and users from the context pages and the design and exploration numbers.** Slices for two workers
at a time, each committed on my branch and checked by `check-context.py`: 1 sim (rules, combat, classes), 2 sim (world,
places, Underfall, breed and the heave/quarry family), 3 game and view, 4 look, sound, anim, eye, tell, play, hunt, net,
tend, regions, manual, web, 5 design documents and explorations into `lives`, 6 streams.md and subject pages: `uses:` on
every stream and the subject pages' lines turned into pointers. About 200 to 300 entries (my estimate, not counted).
Each slice is about an hour of worker time; with two at a time, **three rounds, about 4 hours end to end**, then a
verification pass: an independent worker takes a tenth of the entries and checks state and users against `git log` and
the code, and any class of error found is swept for. The ids and the schema are fixed before the workers start, in a
template entry and a glossary of the kinds, so slices do not drift. Owed to you before step 2: your answers on the open
choices (names of kinds; whether `used by` may name a workstream's stream line or only its id; whether a soft warning is
enough for staleness or you want a hard rule); and a decision on what to do with entries that are real but unused (keep;
state BUILT, `used by` empty).

## Tried and not adopted: code links derived by the tool (2027-01-02)

The coordinator asked for code links to be derived from the code. A first version read each entry's `.rs` files for the
other entries' module names (`crate::x`, `x::`, `use x`). Result over the 351 entries: 6,810 links (about 24 an entry,
tests excluded), because the wide entries (a whole directory) touch most foundation modules and generic stems such as
`math` match everywhere; 195 of the 711 hand-written code links were not found at all (shared files, crate-name quirks).
A list of everything the code touches is true but is not what `needs` means. What stands instead: `needs` is hand-written
and selective; `python3 scripts/components.py links` checks each bare id against the code (soft); design links carry a
source. Not built: a hard check on hand-written code links, and a suggestion list of missing needs that leaves out the
foundation modules used by more than 25 entries. Both need the matcher to know a module from a word first.

## The proof: fresh readers with only the list pages (2027-01-02)

The owner's test ("demonstrably solve today's issue"): five fresh readers, each given only the ten `index-<kind>.md`
pages and one task, asked which existing pieces they would build on. All five picked what a knowing person would, first
time, with no description fixed after:
(a) the ground where a huge back crests out of the earth: `heave-plates`, `heave-plates-drawn`, `heave-scenery`, then
`pass-breaker-monster` and `burrow-surfacing`, and it named `land-mound` as the trap; (b) a finned animal that hunts
swimmers: found that `water-beast`, `underfall-water-beast` and `finned-water-beast-body` already exist, and built on
`lake-beast-loop`, `water-rules`, `hunt-water-fights`; (c) a camp character who points: `captain-gesture` first (the
task almost exactly), then `camp-trainees`, `harrowgate-camp`; (d) a floor mark that warns of a charge:
`floor-signs-telegraphs`, `first-hunt-animal`, `debug-overlay`, `windup-glint`; (e) a beginner course in the yard:
`first-cuts-course`, `harrowgate-training-yard`, `course-hud-and-targets`, `hunt-course-runners`.

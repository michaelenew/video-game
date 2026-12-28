---
status: design note; the Meadow (`crates/sim/src/meadow.rs`) was built after it, how closely it follows this is not verified
started: 2026-12-07
scope: the MIDDLE TIER only (animals further than about 150 m from every fighter), designed against the Underfall's herd. Animals fighting each other, far-tier persistence and more than one hunt at once are out of this slice (plan 3d lists them; they come after).
reads: docs/design/plans/world-engagement.md 3d; docs/world/engine-wip/manylives/ (facts, design A, design B, critique); docs/world/budgets/frame.md
supersedes: nothing
---

# 0039 · Many lives: the middle tier

Every number is marked **MEASURED** (with where it came from) or **ESTIMATE**
(with the arithmetic). An ESTIMATE is a bet the spike has to settle, not a fact.

## 1. The problem, in numbers

The game saves its whole state every frame and keeps about 14 copies, so that
it can rewind up to 12 frames when a remote player's input turns out to differ
from the guess ("rollback"). One rewind re-runs up to 12 frames of simulation.
Anything inside that state is paid for 12 times, in the moment the connection
is already struggling.

- The state is 26,192 B of a 26,624 B cap: **432 B spare** (MEASURED,
  `budget.rs:82`, facts.md).
- One simulation frame has **347 us** (MEASURED: `FRAME_NS/48`, frame.md); a
  rollback burst has about **4.17 ms** (ESTIMATE: a quarter of 16.7 ms, by the
  budget's own rule in CLAUDE.md).
- A valley chase with two creatures already costs 93-129 us in release after the
  terrain work (MEASURED, status/engine.md, noisy machine), out of 347.
- The Underfall's herd, 10 Lakestilts (waders) in one `Pack`, costs
  **14.9 us per frame** with nobody near (MEASURED, release median, status/engine.md;
  `crates/sim/tests/underfall_herd.rs` prints it). That is 1.49 us a wader
  (ARITHMETIC: 14.9 / 10).
- If every animal were simulated in full: 347 / 1.49 is about **233 animals**
  with nothing else happening (ARITHMETIC), and 12 x 14.9 = **179 us** of every
  burst goes on one herd nobody can see.

The herd on the Underfall is 335 m from the Lip's rail (MEASURED, a comment at
`underfall/mod.rs` `HERD_HOME`). From the Lip nobody can touch it for many
seconds, yet it is simulated as closely as a wader at your feet. That is the
waste the middle tier removes.

## 2. What near, middle and far mean

One test sorts an animal: **how far is the nearest fighter?** (Fighters, not
players: a bot, a spectator-less seat and a remote peer's body all count.)

| Tier | Distance to the nearest fighter | What it is | In the saved state? | Re-run on a rewind? |
| --- | --- | --- | --- | --- |
| **Near** | under 150 m (leaves at 210 m: see hysteresis below) | A real `Critter` or `Monster`, today's full simulation, drawn, hit, aimed at | yes | yes |
| **Middle** | 150 m out to about 500 m (ESTIMATE; sized by how many fit, see section 7) | A small *record*: where it stands, which way, how hurt, what it is doing. Moves by cheap rules, never touches a fighter | depends on the design | no, or hardly |
| **Far** | beyond that | Nothing stored: its place is a function of the frame number, as sleeping creatures already are (`valley/sight.rs`, MEASURED to exist; no identity yet) | a few bits (who is dead) | n/a |

Why **150 m**. A fighter's longest pointed reach is 25 m and the fastest thing
is a 90 m/s blink (design A, from 0018; ESTIMATE as to the blink). Within the
12-frame window a fighter can close 25 + 90 x 14/60 = **46 m** (ARITHMETIC,
design A section 3). 150 m is about 3x that, and it also covers the time an
animal needs to be turned from a record into a body before anyone can reach it.
Nothing a fighter does (a hit, a ray, a skillshot) reaches 150 m, so **a middle
animal cannot be touched**; it needs no hit test and `aim.rs` need not know
it exists. That removes the largest objection the critique raised against
design B (section 5), and it is the reason this note is scoped to the middle.

**Hysteresis.** A body promotes at 150 m and demotes at 210 m (1.4x), after it
has been at rest for 3 s, so one fighter walking along the edge cannot make an
animal flicker. (design A's rule; the numbers are ESTIMATES.)

**What "stepped cheaply" means.** A middle animal does not ask the terrain every
step, does not avoid its neighbours pair by pair (the near pack's
`keep_apart` is quadratic in 32 slots, `pack.rs:1703`, MEASURED location), and does
not read any fighter. It keeps a place in a herd's formation; the herd's
anchor walks the road the way `sight::wander` already does; the animal is drawn
at `anchor + its offset`. One sentence to ground it: this is what a flock
animation does, a row of cheap offsets round one thing that actually moves.

## 3. Moving between tiers (the hand-over)

Both directions must give both peers the same animal. The hard part is that
**the middle tier's input is the distance to a fighter, and a fighter's
position is a guess until its input is confirmed**.

**Far to middle** is free: the far function is pure, so materialising a record
from `(range, index, frame)` gives the same bytes anywhere.

**Middle to near (promotion).** The animal must become a real `Critter`, and a
`Pack` has memory a record lacks (`memo`, `per`, cooldowns). Do what
`begin_hunt` does today (MEASURED, `valley/open.rs:549`): muster the pack at
the positions drawn (`World::hunt_in`, then `sight::stand(frame)`), with
cooldowns zero and the animation clock set from `(frame + id*37)` so the herd
does not move in unison. The record's position, facing and health carry over.
This is approximate by design: a record that has lost a second of wading detail
does not need it back. What is required is **agreement**, not equality with a
simulation that never tiered.

**Near to middle (demotion).** Quantise the body to a record in the world, at
the frame the rule fires, and free the slot. Rules that stop damage from being
laundered: never demote a hurt body, a body mid-move, or one with a hit pending
(design B section 1).

**Determinism: how both peers agree.** Two rules, whichever design is chosen.

1. *Tier changes are decided from the saved state at one frame.* A rewind
   restores the same state and the same decision falls out of the same
   inputs. Peers never need to "agree" on a tier; they re-derive it.
2. *A middle animal's step reads no fighter.* It reads the frame number, its
   own record, its herd's row and the terrain. Fighters enter only through
   rule 1's distance test. This is the point that makes the tier cheap, and it
   is checkable: the step function's signature takes **no `World` and no
   players** (a type-level guarantee, ESTIMATE that it holds for every rule a
   herd needs; reactions to a hunter beyond 150 m are explicitly not
   supported: such an animal is promoted to near first).

Because of rule 2, **the confirmed-versus-predicted question mostly goes
away**: a middle animal's future does not depend on anyone's input, so a late
input cannot change it. What *can* differ is the promotion moment (rule 1).
Design 1 handles that by waiting for confirmation; design 2 handles it by
keeping everything in the saved state so a rewind redoes it.

## 4. Design 1, the Meadow (A): middle outside the saved state

*Source: design_A.md, scoped to a herd.* Middle records (24 B each) live in a
`Meadow` held by the session driver beside `regions::Ledger`, stepped **only
when a frame is confirmed**, strictly in order, on the confirmed world. They
are never re-simulated, because a confirmed frame is never rewound.

- **How the sim hears from it.** The only existing channel for outside,
  confirmed input is `advance_with(inputs, due)` (`state.rs:3251`, MEASURED), the one
  the crowd field already uses, with its tape in `regions::Ledger` (MEASURED,
  facts.md). A report made at confirmed frame C is delivered at **C + 14**
  (the 12-frame window plus 2 slack), read back from a fixed `[Option<Report>; 64]`
  tape, so a rewind re-reads identical bytes.
- **Peers confirm at different times** and that is harmless: Meadow(C) is a
  function of confirmed worlds up to C, which are identical everywhere
  (GGRS's existing contract). A peer that confirms early only holds the report
  longer; the delivery frame is fixed by C.
- **Cost, snapshot (ESTIMATE).** Scoped to one herd and no hunter: want-bits 2 B
  + outbox of demoted animals 10 x 20 B = 200 B + fed counter 8 B + pending 16 B
  + far kill table 108 B = **about 334 B**; fits in 432 B, leaves about 100 B.
  Without the kill table, about 226 B. No cap raise for this slice. At 256
  animals the Meadow itself is 6,144 B outside the snapshot and needs its own
  checkpoint message for a late joiner (below).
- **Cost, per frame (ESTIMATE).** Design A guessed 1 us per animal and updated a
  quarter of them each frame: 10 x 1 / 4 = 2.5 us, plus about 2 us to read
  the confirmed world = **4.5 us per confirmed frame**, against 14.9 us full.
  Saving about 10 us an advance. In a rewind: 0 extra, since confirmed
  frames are not re-run (the 12 x 14.9 = 179 us the herd would have cost
  in a burst is saved). At 256 animals: 256 / 4 x 1 = 64 us + 2 = **66 us**.
- **Allocation.** None: fixed arrays (24 B x 256, a 64-slot tape).
- **What could go wrong.**
  - *Desync it cannot see.* The Meadow is outside the checksum. A fold of every
    applied report into a hashed `fed: u64` and a digest beacon every 64 frames
    detects it in at most 64 + 14 frames (ESTIMATE, design A), which is a
    second, not a frame.
  - *Late join and group merge.* The whole `World` goes to a joiner as bytes
    (`send_world`, `lobby.rs:1349`, MEASURED location via critique); the Meadow is
    not in it. A new checkpoint message is needed and the critique found three
    code paths that send a world and would each need it. This is the biggest
    cost and the one most likely to sink the design.
  - *Slack of 2 frames* on the 14-frame delivery rule, with disconnects
    (confirmed frame jumps) and drop-in offsets unstudied.
  - *Replay.* A tape of inputs no longer reproduces a game unless the Meadow runs
    beside it; every driver that calls `advance_with` needs it.

## 5. Design 2, records in the saved state (B, input-free)

*Source: design_B.md as the critique's hybrid trims it.* A middle animal is a
**12-byte record** in the saved state (id, species, mood, offset from its herd
row as two `i16` in 1/32 m, facing, health fraction, a body slot), and a herd has
a **16-byte row** that does the expensive work once (the road, the terrain)
while members are offsets from it. Records are ticked in lumps: each ticks every
16 frames, staggered by `(frame + id) % 16`, using only `frame`, the row and
the terrain (rule 2).

- **Why this fits the middle tier.** The records are in the snapshot, so the
  checksum, late join, group merge and replay all work with no new
  machinery. The critique's objection (a record that can be hit must be on the
  aim scene, or a crosshair passes through a visible animal) applies at 25 m
  and not at 150 m, because nothing is hit there (section 2).
- **How the confirmed-only idea is met.** Not by waiting for confirmation, but by
  making confirmation irrelevant: a tick reads no fighter, so a rewound
  tick is the same tick. A rewind re-runs about 12/16 of a tick per
  record (ESTIMATE, section 6) rather than 12 full steps.
- **Cost, snapshot (ESTIMATE).** The herd: 10 x 12 + 16 (one row) = 136 B, plus a
  per-range dead mask for kills in `Journey` (18 x 4 B = 72 B, design B) =
  **about 208 B**, leaving about 224 B of 432 B. 33 records fit with no cap
  raise (ARITHMETIC: (432 - 2 rows x 16) / 12). For 256 records and 16 rows:
  256 x 12 + 16 x 16 + 72 = **3,400 B**, so the cap rises by about 3 KiB, to
  about 29.6 KiB (ARITHMETIC: 26,192 + 3,400). Every one of about 45 live copies
  (ring of 14 + ledger tape of 31, critique, ESTIMATE) grows by that: +150 KiB
  of memory traffic.
- **Cost, per frame (ESTIMATE).** Record tick 0.5 us (three times design B's
  0.15 us guess, to be safe), row tick 3 us (three times its 1 us). The herd:
  (10 x 0.5 + 3) / 16 = **0.5 us per frame**; a rewind of 12 frames costs
  12 x 0.5 = 6 us. At 256 records, 16 rows: (256 x 0.5 + 16 x 3) / 16 = **11 us
  per frame**, 12 x 11 = 132 us per burst (3% of 4.17 ms). Hashing: three
  `u32` writes a record, 10 records about 0.03 us (ESTIMATE at 1 ns a write).
- **Allocation.** None: a fixed table; the neighbour grid is on the stack and
  rebuilt each tick.
- **What could go wrong.**
  - *The cap.* 256 records need the cap raised (the owner's call, budget.rs:82).
    Without it, about 33.
  - *Two behaviours per species.* A coarse record rule and a full body brain,
    times thirty species (plan 3a). Mitigation: records use a small shared table
    (graze, follow the row, flee, stalk, go dark); only hunters and great ones
    carry their own brain.
  - *Promotion pops.* Quantisation (1/32 m, 10 Hz) looks mechanical close up and a
    body that appears one frame after a record disappears can jump. Hysteresis
    and the 150 m margin should hide it; the spike measures it.
  - *One species of body at a time*: `Critters` holds one species and the world
    has one `Pack` and one `Lore.owner` (MEASURED, facts.md). A second herd
    near a first stays a record, visibly. That limit belongs to the near tier
    and is untouched by this slice.

**Third option, rejected, so it is on the record:** simulate everything near
and raise the cap. 100 waders cost 149 us (ARITHMETIC: 100 x 1.49), 43% of an
advance, and 1,490 us per 12-frame burst; the Underfall's valley chase has only
about 220 us (347 - 127) of headroom left even after the terrain savings.

## 6. The two side by side

| | Design 1: Meadow (outside) | Design 2: records (inside) |
| --- | --- | --- |
| Snapshot, herd of 10 | about 334 B ESTIMATE | about 208 B ESTIMATE |
| Snapshot, 256 animals | about 330 B, plus 6,144 B beside it | about 3,400 B, cap +3 KiB |
| Per frame, herd of 10 | 4.5 us ESTIMATE (vs 14.9 us full, MEASURED) | 0.5 us ESTIMATE |
| Per frame, 256 animals | 66 us ESTIMATE | 11 us ESTIMATE |
| Added to a 12-frame burst | about 0 | 6 us (herd), 132 us (256), ESTIMATE |
| Allocation | none | none |
| Checksum sees it | only through `fed` and a beacon | yes, directly |
| Late join, merge, replay | new message and plumbing each | free |
| Biggest unknown | invisible desync, late join | the cap, and the pop on promotion |

Design 2 is cheaper in time and in new machinery; design 1 is cheaper in
bytes at scale and keeps the saved state small for good. **Neither number
that matters is measured**: the 1 us and 0.5 us per-animal costs are guesses.

## 7. The capacity question, and the spike that answers it

**The question.** *How many animals can be near, middle and far at once while a
simulation frame stays inside 347 us, a rewind burst inside 4.17 ms, the saved
state inside its cap and no frame allocates?* Today the answer is: near 2
creatures + 32 small bodies of one species (MEASURED, facts.md), middle 0, far
about 18 ranges x 1 unnamed herd. The slice's target (ESTIMATE, design A and B
agree within 2x): **near 2 + 32 (unchanged), middle 256, far 288 with identity.**
The spike fills in the middle number with a measurement and picks a design.

**What to build** (a throwaway in a worktree, never merged; not built yet): one
stub middle tier of each design, 10 waders first and then 256 stub animals,
inside the two-peer harness `crates/net` already has (`ggrs_glue`, loopback),
driving a scripted fighter who walks from the Underfall's Lip toward the herd
and away again, so that promotion and demotion happen many times.

**What to measure, with pass/fail.** All must hold for a design to pass.

1. *Agreement.* Two peers, input delay 0-12 frames, a forced rewind about every
   5 frames; **0 checksum mismatches over 20 seeds x 20,000 frames**, equal also
   to a no-network reference run. The run must have crossed at least 100
   promotions inside a rewind window. (design A's test, kept for both)
2. *The test can fail.* A deliberate mutation (design 1: step on the head
   world, not the confirmed one; design 2: let a tick read a fighter) must
   make test 1 fail. If it still passes the test is blind and the result is void.
3. *Late join.* A peer joining at a random frame must have identical middle
   state at its first frame (design 1: the Meadow digest; design 2: the
   world checksum). **Fails design 1 if no checkpoint can be made to match.**
4. *Cost, release, counting allocator as in `underfall_herd.rs`.* Herd of 10:
   mean `advance` at most **+5 us** over the same world with no herd (full sim
   is +14.9 us, MEASURED, so it must save two thirds). 256 animals: mean at most
   **+100 us** and a 12-frame burst including saves and checksums at most
   **+1 ms**. Zero allocations over 10,000 frames. These replace the ESTIMATES in
   section 6.
5. *Bytes.* `size_of::<World>()` at most 26,624 for the 10-animal build (no
   raise); the 256-animal figure recorded against section 5's 3,400 B (within
   20%).
6. *The pop.* On promotion the drawn position moves at most **0.5 m** between the
   frame before and the frame after (ESTIMATE threshold), over all hand-overs
   in the run; no hurt body is ever demoted.

**How the result decides.** If both pass 1-6, choose **design 2**: it has the
smaller blast radius (everything already in the snapshot is already tested by
the late-join and merge paths). If design 2 fails 4 because 256 records force a
raise the owner refuses, choose **design 1** and add its checkpoint to the
handover work. If design 1 fails 1-3, drop it. If neither passes 4, the
capacity question is answered with the smaller number each can reach, and the
plan's "dozens more alive further off" is the honest scale, not hundreds.

## 8. What is deliberately not here

- Animals acting on each other (a hunter taking a wader out of the herd). This
  slice needs the near tier only for that, and it is a separate note.
- Far-tier persistence beyond a dead mask, and what `calm()` should keep
  (`open.rs:628` discards monsters, pack, critters and lore today, MEASURED).
- Being reached by a `Travel` or a reframe from inside 150 m: an animal that is
  middle when a fighter appears next to it. Both designs need a forced-wake rule
  (promote on arrival); the spike's script should include it once.
- Any change to `aim.rs`, versus code or the frame budget. A middle animal is
  never aimed at, and every addition hashes only when set, the repository's
  idiom (`state.rs` digest), so no versus pin moves; the engine lead's versus
  check proves it.

## 9. Open questions

1. Is the cap the owner's to raise, and to what? (Only design 2 at 256 animals needs it.)
2. Is 150 m right, or should the near radius follow what a fighter can see on a
   place's own rim (the Underfall's herd is 335 m from the Lip)?
3. Should far animals ever die by themselves (predation)? A pure function cannot mutate.
4. Does the creature lead need a mood byte on the record, as design B assumed?
5. Must a middle herd flee a hunter at 200 m? That breaks rule 2 and forces the
   Meadow's lag or a near tier of 250 m.

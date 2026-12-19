# 0106 · Bodies are cut from families

**Options**, each measured on the Lakestilts adult and young by its own worker (notes/body-route-1..3.md): (1) extend the breeding builder (a neck chain, stilt legs, an age); (2) body families -- one hand-made skeleton and computed gait, species cut from it as small data entries; (3) hand-built per species, as the existing creatures were.

**Evidence.**
| | Route 1 breed | Route 2 family | Route 3 hand |
| --- | --- | --- | --- |
| Clock time to the first body | ~9 min | ~12-20 min (the family) | ~10 min |
| A second species | minutes, but within breed's shapes | **~3 min, one 42-line table, no new code** | mostly tables, new gait work per shape |
| Blind viewers (2), match to the page, of 10 | 3, 2 -- "a raptor / a horse, not a wader" | **8, 8** -- "a heron: S-neck, stilt legs, a readable drink, a young of its own shape" | 5, 5 -- stiff neck, blocky young |
| Sim cost, walking body | one branch | 1.4 µs (pose + rig), 0 alloc | ~2 µs, 0 alloc |
| Snapshot | 0 B | 0 B | 0 B |
Workers' own hour estimates (1.5-30 h) ran 10-100x over the clock times they measured; the schedule uses measured times.

**Call.** Route 2. Every body is cut from a family; a species no family fits becomes the first entry of a new family, never a one-off outside the system. The breeding builder stays what it is (the game's breeding system), not the world's body pipeline; route 1's code is not taken. Route 3's planted-foot fold and its cost test are folded into the family where they help. Families planned: about 7 (long-legged wader, low hunter, hoofed grazer, flier, crawler/burrower, great walker for the Strider, swimmer), small life in the critter table.

**What it makes a species cost.** Body: minutes of clock, ~0 marginal code. The rest is not body: moves, moods, the fight and the hunter's plan, sound, registry. Those are the next thing to time.

**Would change it.** A family that cannot reach a page's shape by data and keeps needing code per species.

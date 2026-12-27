# What building the Underfall taught, for any place and for the place generator

The owner (2026-12-27) wants a generator for places "leaning on the lessons of the underfall". It is OWED: nothing is
designed. The lessons were never gathered in one document; this page is that list, each line with where it was learned.
"Log" means [status/underfall.md](../../world/status/underfall.md) (search the words given).

## Start here

- [teeming-by-rule.md](../../world/teeming-by-rule.md): compares the Great Wood's generator with the Underfall's table, knob by knob. The closest thing to a generator design.
- [teem/README.md](../../world/teem/README.md): how one new kind of growth is added by a habit row and a density rule.
- [generator/places.md](../../world/creatures/generator/places.md): a place described as data for the creature generator.

## Shape of a place

- Start dense; add space only where things crowd. A 330 m walk to the first animals was far too long (log "Start dense"). Keep far things as sights only.
- Natural things have natural shapes: no box edges, no long straight runs, no even spacing (log "outline"; `ledge.rs` holds no straight run over 6 m).
- Even spacing reads as ruler-made (the Shelf's stair) and uniform noise reads as noise (the crystals: "a brownian noise generator"). Lay large structure first, then scatter along it ([roof21](../../world/roof21/README.md)).
- Stacked boxes read as built, whatever the rule that placed them (crag as a ziggurat; square stops). Raise the land itself and keep boxes for treads and broken blocks (log "ziggurat"; [mound6](../../world/mound6/README.md)).
- The ground wants grass, bushes, rocks and clutter, not just good terrain shape (`growth.rs` header).
- One interest per place; an ordered shape in random ground announces a maker, so use it sparingly (log "one interest per place").

## Play

- A pointer is not a wish: seeing the fall was not wanting it. A lure is a pull, an obstacle and an immediate reward that shows the next pull ([lures.md](../../world/lures.md), log "0 of 4").
- Anything hunting the player overrides every lure: test lures on a walk-only start as well (lures.md, "Round 1").
- Things 500 m out or unreadable from where players actually go are never seen (lures.md, verdicts).
- Testers head in straight lines and wade. Put the dry way and the visible first step on the line a walker actually takes (log "goto's straight line is wet").
- The first step of a climb must be plain and low; walkers leave within seconds if the next hop does not show (log "cleft", "first step").
- Height is reached with moves everyone has; size the required way to the weakest mover's jump and put bonus branches beyond it ([underfall-sections.md](../../world/underfall-sections.md) has the measured jump table).
- Every ledge can be grabbed.

## Checks worth keeping as generator rules (all exist as tests here)

| Property | Where |
| --- | --- |
| No place a body can walk into and not out of | `tests/no_traps.rs` |
| A way down is not enough: there is a way back to the start | `tests/no_traps.rs` `the_novice_can_get_back_to_where_it_came_to` |
| Every fall off a required way is cheap, from every edge, every mover | `tests/underfall_catch.rs`, `underfall_line_falls.rs` |
| Nothing tall stands in the camera's boom or on the sight line that matters | `tests/growth.rs` `the_lens_is_clear` |
| No thin post a body hangs on forever (reed stalks did) | `tests/no_traps.rs` `no_solid_on_the_underfall_is_a_post_a_body_can_hang_from` |
| Every mover can walk each promised way up and down | `tests/underfall*.rs`, `tests/fall_way.rs` |
| The whole generated table is one pinned hash | `tests/underfall_table.rs` |
| The camera passes along the route | `view` `camcheck` |

## Engine traps a generator must respect

- A very wide box is judged by the land under its middle: a roof slice 1.5 km wide counted as ground. Cut wide pieces up (log "1490").
- A mesh hung from a sliver box gets cut by the see-through-window paint; hang it from its broadest box (log "carrier"; `ledge::pieces`).
- Queries that touch more than 64 tiles return every box, so total box count can cost more than local density (log "MAX_TILES").
- Boxes thinner than about 24 cm once panicked the streamer (log "game::stream panics"; whether it still does is not verified).
- `land` is one height per point, so nothing can have a second floor except through `atlas::Upper`.
- Table build time is load time: the growth table went from 0.97 s to 0.40 s by skipping work per point and replacing a sort with a grid (log "builds in 0.40 s").
- Drawing cost: tall stems and round stones at full detail from far away were the cost; read a profile only after its counters settle (log "plateau").

## Judging

- Judge from the fighter's own camera, lit, and say what is still wrong. Pictures taken from a free camera oversold several rounds.
- Blind walks found what a green test suite did not (traps, unclimbable-looking walls, unread landmarks).

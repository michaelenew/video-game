# The moment of a hit: the owner's choices and the coordinator's mockups (2026-12-24)

The owner: "fighting well and missing every shot feel mostly the same until
the thing dies." These are stills drawn by the coordinator over one real
frame (`docs/world/bars/brackenmaw_5m.jpg`, the "just struck" panel). They
are mockups, not the game.

| picture | what | the owner's word |
| --- | --- | --- |
| [3_spray](3_spray.jpg) | the body shows it: flash, streak, ring, shards | "I like the animation ... a lot. That seems like the right vibe." "you nailed this mockup" "I can feel the impact of that image without motion so I know its good" |
| [5_both_thin](5_both_thin.jpg), [5b_quiet](5b_quiet.jpg) | that, with numbers and a thin bar | "That's my favorite." The bar: "just wide enough it's easily discernible but doesn't grab attention" |
| [7_ro_hop](7_ro_hop.jpg) | numbers as Ragnarok Online moves them | "Let's go RO"; "Your latest RO mockups is good". A broad arc was refused: "Arc too broad" |
| [9_moves](9_moves.jpg) | six kinds of blow, one grammar | proposed, not yet answered |

Built by Look (the body, a table in `crates/look`) and Systems (numbers,
bar, switch). Off by default until the owner has played it.

## The owner's rules of motion (2026-12-24, on 9_moves)

"I like these proposals as a first pass. Most will need to alter in the
future, but as a first cut this is good. As a rule, I think, lines need to
streak then fade following the actual blade path, and lightning needs to
dance. Rings should grow or shrink or move and fade depending on what makes
sense."

1. A line follows the path the blade really took, streaks in, then fades.
2. Lightning dances: redrawn while it lives, never one frozen fork.
3. A ring is never still: it grows, shrinks or travels, and fades.

## The owner, 2026-12-25: what a hit may look like

- "The parallelograms read bad everywhere. Over the top and ugly. Just remove them. We have lots of other indicators of a hit,
  those can carry the feeling": nothing is thrown by the generic hit.
- Of the crosshair's flash: "Make it more subtle, a subtle color change of the crosshairs would be better. Players that know what
  to look for have the information but it's not distracting."
- Of the Shadow Reaver's own ink spray (`crates/game/src/impact.rs`), having seen it: "Ink spray is fine to stay. **We keep the
  generic hit indicators relatively simple so they can live with more intricate and specific animations like that**."

So: what every hit shows (`look::hit`, the numbers, the bars, the crosshair) stays plain; richness belongs to a class's or a
move's own animation. A fighter struck and a creature struck look the same ("Combat looks the same both ways").

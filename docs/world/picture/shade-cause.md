# What casts the shade: three causes costed against the renderer (2026-12-06)

Asked by the coordinator after the Shelf lead's spike: the sun is fixed (`arenas/mod.rs:169`, about 61° up), so a fixed shelf casts a fixed shadow. A researcher read the renderer; nothing built, no pictures yet (the bench is not in). Sizes are estimates.

**In all three the band is drawn the same way**: the analytic shader term of shade-option-a/b. Sun shadows stop at ~150-200 m (one cascade on the browser), so no cause makes a real shadow reach across the basin. The cause only changes what drives the term and what is seen overhead.

| | (a) a moving sun | (b) a drifting island | (c) no caster |
| --- | --- | --- | --- |
| Breaks in the renderer | The baked still map redraws every ~3 s (`TURN` 0.86°, `still.rs:70,463`; 16 frames a redraw, double-buffered, no hitch); the dome's sun glow is baked into a 7k-vertex mesh rebuilt on change (`sky.rs:239`) -- must become a uniform; fog/ambient need a day-cycle blend (`Sky::toward`, `look/sky.rs:152`), today set only on a change of place (`sky.rs:229`); every place shares the one sun | Little: the sun stays fixed; the island is a body kept out of the still map; the wash's 450 m sky test must be raised or its underside is painted as sky | Nothing: one multiply after the fog in `paint.wgsl:576`, skin and the wash |
| Frame cost | ~0.1 ms CPU with the dome as a uniform; a bake tile ~9% of frames | One far body plus the band | ~60 ALU a fragment, 32 bytes a frame |
| Browser | Shadows swim at 7-10 m/s of edge speed; no shade past ~150 m without the band | Works; underside reads as a dark fogged mass | Works |
| Far view | Most coherent: sky, light and band agree | Most readable: the cause is in view -- but the body and the band must agree exactly | Reads as a band with no cause; the key light on figures disagrees with it |
| Work | 8-12 days | 8-10 days, mostly the far body (the far view first) | 3-5 days |

**(a)'s geometry.** An edge 330 m up throws its shadow 190 m out at 60°, 570 m at 30°, 1.2 km at 15°, 1.9 km at 10°. A place sees the band about once a day, so three an hour is a 15-20 minute day; the edge then moves 3-7 m/s. A full orbit has 10 minutes of night (shade everywhere or nowhere); avoiding it means a sun held above ~10° swinging on a tilted track -- a daylight sweep, not a day. It makes every place a time-of-day place.

**A point all three share**: with the sun fixed, (b) and (c) still leave the shelf's own fixed shadow (the ~34%) on the ground unless the picture simply does not draw it. That is a choice of the premise, not of the renderer.

**Picture lead's view (opinion until stills exist)**: (c) is the band's own spike and is needed under any cause, so it is built first and costs nothing to keep. (b) is the strongest picture if the far view can carry a huge body overhead -- which the far view must be able to do anyway for the Shelf and the Strider. (a) is the costliest and changes the character of every place; the renderer can do it, at 8-12 days.

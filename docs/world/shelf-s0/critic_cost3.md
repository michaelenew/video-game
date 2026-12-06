# Cost critique: X3a (Haul), X3b (Return), X3c (Moorings)

Against capacity.md (2 full creatures, 32 small bodies of one species, one hunt, 432 B spare) and the renderer facts in critic_cost.md. Shared and not scored: the island, the 3D-distance streaming fix (every worst view looks 350 m down). One shared correction: "Strider seen from the Shelf" is a cross-frame draw of a creature outside the loaded sim, new and medium in all three. It is on the S1 path for X3a (0:10, 9:00) and X3c (9:00), optional for X3b.

## 1. Simulation

All three have one Stooper kill at 6:00: fits the one hunt.

| | X3a Haul | X3b Return | X3c Moorings |
|---|---|---|---|
| Full creatures, first 10 min | Stooper, **Setter** (a real creature posed in its socket holding the carcass, 7:30), Hauler (3:00) = 3, **over by 1** | Stooper only. Stander (300 m, cloud) and the walking line (8:00) are drawn functions = **1** | Stooper only. Shearer is a distant blade at 10:00, scripted = **1** |
| Small species at once | mice + Combback (+ Pickers) = 2-3, over | skipper + Combback + mice = 2-3, over | mice + calf + grazers + Combback = 3, over |
| Moving platforms | Many hauled loads; animals riding loads are not supported (`carry_riders` is players only), so faked in the draw | chips only | chips; one lip lift |
| Snapshot | Motes settle on and lift off the still and fallen: event-driven, not a function of the frame. View-side state pops on rollback; in the snapshot it is an unbudgeted flag. | 0 B | The Spill's tick (lip lifts 1 m in 20 s after the Shearer's cut) is event-triggered, but a drift is a function of the frame alone. Needs a start frame, 4-8 B (fits), not "exists" |

Hour peak: X3a has Setter, Vane, Hauler, Warden and Stooper all around the Wall and Perch = 5 against 2. X3b has Shearer, Vane, Stooper and Warden = 4 listed, 2-3 live (the Shearer fight is on the Cast alone). X3c has 5 listed, 3-4 live at the Spill. Many lives must go from 2 to about 4 full creatures and from 1 to 3 species for the hour in all three. Only X3a needs any of it inside the first ten minutes.

Reveal scenes with many animals:
- **X3b (clutch of lights, minute 25).** The lights are drawn particles, and the line of adults (about 6-10) walks a ramp as a function of the frame with no collision: free in sim. The cost is posing skinned non-sim bodies from the frame: cheap, but it needs the view to do it. The player can clip through an adult: a visual flaw only.
- **X3a (Setter, 7:30).** Ship it as a scripted pose with no brain until the fight. The grab-and-hold-the-player move is a player-hold mechanic I could not find in the sim: new and large, but a fight, not S1.
- **X3c (beard lowering, about minute 40).** See drawing.

## 2. Drawing

- **X3a, Landing looking down.** The Heap is about 40 boxes, mist at 16, the Setter one 4,000-triangle mesh, the Throat column a card. Affordable on desktop and browser. Watch the Grates: open rib-grids over the basin are many thin boxes against the 64-box cap. The "rain of motes from above" has no count. Cap it.
- **X3b, the Cast at the reveal.** The cup below, a falling adult, a lights tail, the line, one Stander mesh, mist at 16. No shader term. Cheapest. One risk: "a column of wings rising in the Fallfield" is in the basin's frame 350 m away, so it is an impostor or a cross-frame draw.
- **X3c, third Window.** The basin through a 120 m hole, Hangs, bulbs, several mist sheets, belly overhead. The heaviest worst view and the most overdraw. It also adds the **beard**: at the drink stop the island comes down to 60 m over the Throat. That is a near, detailed braid mesh (not the 3,000-triangle far LOD), a LOD handoff, and it must stay out of the sun's cascades or it costs a shadow pass. Opaque, so overdraw is fine. The Shelf shade term stays cut to a fixed schedule, as before. Grass-at-the-roots is a small sway shader; the tremble is a camera effect (free).

No new pipeline if mist reuses the translucent standard. X3c's beard is a new mesh for `game::warm`.

## 3. Engine work (S1 = the ride up and the first ten minutes)

| Item | X3a | X3b | X3c | On S1 path |
|---|---|---|---|---|
| Clocked vent, phase by distance | new, small | new, small | new, small | all |
| 3D-distance streaming / basin LOD | planned | planned | planned | all |
| Strider drawn from the Shelf's frame | new, medium | new, medium, optional | new, medium | X3a, X3c(9:00) |
| Posing non-sim bodies by frame | new, medium (Setter, Haulers) | new, medium (line, adults) | none | X3a (7:30); X3b only distant (8:00) |
| Mote tag/settle state | new, medium, rollback question | drawn | drawn | X3a |
| Setter grab/hold | new, large | none | none | no (fight) |
| Beard near mesh + LOD | none | none | new, medium | no (min 40) |
| Event-driven lip lift | none | none | new, small | no (min 30) |
| Floors (Grates, Hangs, Windows) | planned, in the first ten | planned, later | planned, 9:00 | X3a, X3c |
| Many lives | needed in the first ten | not in the first ten | not in the first ten | X3a only |

## 4. Verdict

1. **X3b, cheapest.** The first ten minutes need 1 creature, no new shader, 0 B snapshot; the reveal (minute 25) is a scripted draw. Margin: one of two creature slots free, all 432 B spare. Small species is over; make skippers and mice drawn functions.
2. **X3c.** The ten minutes need 1 creature as well. It adds the beard mesh and the lip-lift start frame (4-8 B, 424 B spare left). Its worst view is the heaviest, but its reveal is at minute 40, off the S1 path.
3. **X3a, costliest where it counts.** Its reveal is at **7:30**, so a Setter, Haulers, loads that carry animals, state-driven motes and the Strider-from-above all land inside S1, and it is over by one creature unless scripted.

Single cut to each (biggest saving, reveal kept):
- **X3a:** the Setter and Hauler become scripted poses with no brains until the fight, and the mote lift at 0:10 is keyed to the frame, not to state. That is 1 creature and 0 B in the ten minutes. The notched arch in the Wall at 7:30 survives.
- **X3b:** author the adults, the fall and the lights tail as one function of the frame at the Cast, and show the 8:00 line only as a distant card. The reveal stays and the posing work is one ramp.
- **X3c:** put the lip lift on a fixed schedule with the Shearer's cut timed to it (0 B), and give the beard one detailed mesh used only in the 90 s stop, outside the cascades. The frayed braid over the stem top stays.

**Verdict: X3b is cheapest (1 creature, no new shader or snapshot, a pure-draw reveal), X3c second (beard and lip lift, but minute 40), X3a last (its 7:30 reveal puts a Setter, Haulers and state-driven motes inside S1).**

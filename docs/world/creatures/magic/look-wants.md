# What the stone magic wants from the Look lead

Nobody was contacted. This is the list of what the plain first drawing (`stone.md` section 5)
leaves to be done, in the order it would be noticed.

1. **The seams.** Today a stone indicator is a grey box that swells and goes orange. The design
   says "grey, with ember seams when lit" (`design.md` 2.1): the seams should be *lines* in the
   part's faces -- cracks that open and glow -- so a ridge reads as quarried stone with fire in it
   and a cold one reads as just rock. The tell is `look::magic::stone_tell(progress, live)`;
   a shader reading `progress` as a seam width is the place.
2. **Faceting.** The looks are boxes cut from a part (`organ::Look::style`). A faceted, stacked
   silhouette (chamfered, stepped, slightly off-axis, not a soft box) is the school's grammar
   (`design.md` 2.1 "language"): the ridge as a row of slabs, the plates as overlapping tiles, the
   club as a stack, the spades as heavy flat blades, the crusted forelimb as a fist of rock.
3. **The slab in the hand and in the air.** A box that grows and spins. It wants the same stone as
   the Elementalist's own stones (`paint.rs`: one material everything standing still is drawn in),
   a dust trail while it flies, and a landing: rock on the floor, a puff, and (when the world has
   a structure a creature raises) the stone that stays.
4. **The floor marks.** Stone uses the species' markers, amber and red. The player has learned
   those for bites; a stone attack might want a floor of its own: the Quake patch's shivering
   rubble (`main.rs` "low slabs and column rubble") for the stamp's disc, the Fissure's churning
   line for the crack, a shadow of the slab on the ground for the hurl, so that "the ground
   moves" reads before "the ground is marked". The marks must stay what the hit is
   (`view::wild::stone_marks` draws the cue's own numbers).
5. **The shiver.** Fighters on a stamp's disc who move are staggered. The disc could shake what
   is on it -- grit lifting, the creature's own feet planted -- and a fighter staggered by it
   needs the same flinch the Quake gives a player.
6. **The crack's scar** (when rough ground exists for creatures): the Fissure's beads along the
   line.
7. **Sound.** `crates/sound/src/cue.rs` has no cue for any creature's magic: a rumble that rises
   with the windup, a crack along the line, the slab's whistle and its landing.
8. **The accent.** A creature whose primary is another school and whose accent is stone wears a
   stone look and has no stone attack (its one conjure is the primary's). The look is drawn; the
   attack is a next round's.
9. **A colour call** (design section 6): ember orange is the stone's warm. The fire school will
   want it too; one of them takes amber and the other a redder, brighter ember, decided with both
   in front of you.

## The den mouth (marks, 2026-12-22)

`docs/world/creatures/marks/den_fresh_3m.png`: the fresh den reads at 3 m and is lost in the
grass by 8 m. Wants: clear the ground cover over a mark's footprint, and darken the spoil toward
earth (it lights nearer grey). The cold form has not been seen in a picture yet.

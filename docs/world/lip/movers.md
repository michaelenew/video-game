# The movers' numbers, for the way down (researcher, 2026-12-06)

From frametable, tuned.rs and the docs; the `envelope` play-through timed out,
so run speed, wall-jump rise and catch are from the Oven, not measured.

- **Full held jump** (MOVERS): Dual mage 6.0 m, Reaver 5.1, Elementalist 5.0,
  Blood mage 4.0, Champion 4.0 (`fightspace` J = 3.9 m). Short hop 1.0-1.5 m.
- **Jump length**: level leaps of 5.3-6.4 m at +0.5 m are plain for every mover
  (courses.md §1c). A 4-5 m level gap is a plain hop for all five.
- **Run** 7 m/s. **Ledge catch**: top 1.5-2.3 m over the feet; climb 0.8 s.
- **Wall jump**: rise ~0.9 x takeoff (~2.5 m Champion), push 9 m/s; two facing
  walls are a ladder (no decay); the same wall again needs 1 m of drop.
- **Fall damage**: free up to 9 m, then 25 a metre (health 1000). 20 m costs
  275, 30 m costs 525, 49 m or more kills. Height counts from the last thing
  stood on; a wall slide or an updraft shortens it.
- **Sizing**: drops 4-6 m for feel, never over 9 m without a wall beside it to
  slide; rises 5 m or less; gaps 4-5 m; a rest ledge before any harder hop.
  ~120 m of descent is ~20 drops, 60-80 s direct -- inside §2d's 1:00-3:00.
- **Camera**: ledges 8 m across; a chimney 4 m or more between faces; box walls
  1 m+ thick and 4 m+ broad keep the camera off (L3/L4).
- **Tests**: copy `tests/valley.rs` `every_class_climbs_a_crag` (a route is a
  Vec<Solid>; `pilot::jump` per pair for each of MOVERS).

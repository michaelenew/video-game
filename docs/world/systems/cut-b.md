# Cut B — the Novice who is lent things (looting is what you use up)

Worker B, 2026-12-16. Brief: `brief-01-novice-and-looting.md`. Start it with
`start underfall-b` (the other cut has its own name; the two coexist).

## The idea

**The Novice has one weapon and one answer: a sword on the left click, a
jump, a dodge. Everything else a class has is masked off.** The Champion's
body is what is under the mask, so the Novice moves like a person and fights
like one with a plain weapon -- and every button that does nothing is a button
a class has.

**What is in the wreck is lent, then spent.** A find does not make you
stronger for good; it hands one masked button back for a short while, and is
used up doing so:

| Find | What it does | How it ends |
| --- | --- | --- |
| Snapped drover's lance | Lends the **right click**, the Champion's Spear | 3 thrusts, or 20 s armed |
| Wheel-chock mallet | Lends the **middle click**, the Hammer | 2 swings, or 20 s |
| Hauling traces | Lends **E**, the Rush: one extra movement | 2 rushes, or 20 s |
| Resin pot | Mends 400 at once | gone when used |

**What you carry is two things.** The wreck holds six finds scattered over the
back of the Lip, 20 to 70 m from where you wake (behind you: you wake facing the drop); the pack holds two. A find is taken by walking onto it. You cannot take a
third: `drop` one first (it lies where you stood). Nothing is armed by being
carried: `use <n>` arms it and starts its clock, one armed at a time. So the
decisions are *which two*, and *when to light the one you chose*.

Going up stays jumping and dashing: the traces are the one find that helps
there, and they are spent doing it.

## What is built

- `sim::scavenge` (new, float-free, no allocation, no `World` bytes): the
  finds, the wreck's table (level data, offsets from where you wake), `Gear`
  (the pack and what is lent, held by the *game*, as the bag is -- the owner,
  2026-10-19) and `Gear::mask`, the Novice: it takes the frame's input and
  returns what the Novice may press. The mask runs before the tape records, so
  a walk replays from the tape's inputs.
- Seven new Oven knobs (family "Scraps"): pack size, how long a find stays lent,
  the three charge counts, the mend, and how near a find is taken from (2.5 m).
- `play`: `start underfall-b`; `obs` lists finds on the screen
  (`f0 lance d21.9 L24 @x,y,z`: within 6 m they are listed even below the screen's edge) and the pack in one line; commands `pack`,
  `use <n>`, `drop <n>`; `kit` says what is masked and what is lent.

## Principles at the level of the cut

Nothing here changes a class: the Novice is the Champion under a mask, the
masked buttons are the Champion's own real moves (so the aim model, the
frametable and the feel tests are untouched), and no versus code reads
`scavenge`.

## Left out, on purpose

- **Armour.** The brief asks for armour first; this cut has none, because a
  worn thing is kept, not used up, and this cut's claim is that looting is
  spending. A cut with armour is worker A's lean.
- The mend writes health directly from `play` (there is no input that carries
  "I used a pot"); a saved tape of a walk that drank one will not replay. The
  other three finds are pure input masks and replay exactly. A real build
  would give "use" a `Travel` word.
- The wreck is not drawn: finds exist as `play` lines only; the game crate
  draws nothing. Need for the picture lead.

## Played (self-walk through `play`, 2026-12-16)

    start underfall-b / look 270 / step 5   -> f0 lance d21.9 L24 @-30.0,3.8 y45.0 ... f4 resin pot d71.4
    do goto -30 3.8   -> ev +167 loot you pick up the lance (pack 1)
    do goto -5 -6.2   -> ev +212 loot you pick up the resin pot (pack 2)
    do goto 1 -34.2   -> ev +242 loot there is traces here, but the pack is full: drop one first
    use 1             -> the lance is lent to you: rmb is a spear thrust for 3 uses or 20s
    raw rmb 8 (x3)    -> the lance is used: 2 left / 1 left / used up and gone
    (down the ledges to the herd; the Brackenmaw lunges; hit -150 from a swing, hp 810)
    use 2             -> you use the resin: hp 810 -> 1000   (refused at full health: "you are not hurt")

Not achieved: a kill. The thrusts were thrown at a running lakestilt and a
pack of them under the Brackenmaw; none landed. Left the area only as far as
the plain under the Lip. The Novice's movement is the Champion's: walk 7.0
m/s, held jump 4.0 m high (full, 53 f), dodge 7.4 m in about 26 f; with the
traces lent, one Rush more.

# The Underfall's lake beast (kind 15)

Scope: the Underfall's fall pool, simulation only. Up: [the Underfall](underfall.md).

Owner, 2027-01-02: "swimming should be a nerve wracking moment, so perhaps there is something big and nasty in the water
that starts coming for you if you enter the water ... a calculated choice where you have to judge the distance to the water
thing vs your swim speed, and if you fall from the waterfall climb it becomes a real scary moment even though you don't die
right away." **BUILT in the simulation only** (no sound, no art, not yet seen in the game).

- **Who and where:** kind 15 (the spined charger of the lake's knot), moved from (36, 186) to `homes::BEAST_HOME` (-38, 552), the
  deep water west of the apron and the climb's axis. Kind 4 stays at the first ford; moving 4 breaks the ford fights and four tests
  (`underfall_land`, `bred_world` stomp, the exchange). Kind 15 is smaller than 4 (1.9 m); if a bigger body is wanted, swap
  `BEAST` and the `KNOT_HOMES` row and re-aim those tests.
- **Rules** (`crates/sim/src/breed/beast.rs`, knobs `BeastSees` 34 m, `BeastPace` 0.92, `BeastRound` 6 m, `BeastLap`, `BeastBite` 6x): awake it
  cruises a ring with its back out; it is given only **swimming** fighters within reach (no one on land, no carcass) and feels them
  whichever way it faces; it swims at 0.92 of a swimmer's pace (3.54 against 3.85 m/s), so going at once outswims it, but its
  rush lunges about 12 m; its kit's blows deal 6x: **312 a bite of a fighter's 1000** (pinned by `a_bite_is_a_third_of_a_fighters_health`; two bites leave 376, three 64); it never leaves deep water.
- **What a player meets:** it wakes within 45 m of its home; the apron's west edge is 39 m off, so it is seen cruising there. Measured
  (`the_bands_of_distance_and_heading`): a swimmer going straight away from 6 to 16 m, or 45 degrees off that, is never caught; one who swims
  toward or across its water is, as is one who hesitates 2 s or more inside 20 m. A fall at x -18, -12 or -6 (z 574) that swims at once is
  clear (closest 11 to 16 m); at x -24 (14 m from it) the first bite lands anyway. East of about x 0 the pool is asleep. The lunge (12 m)
  is left as it is: the owner's rule is distance against swim speed, and it never catches a swimmer who is leaving. Kind 15 stays listed in the lake knot (`homes::KNOTS`) only so its middle and the 70 m to the next knot are unchanged (`kin_lie_together_with_open_ground_between` fails without it); its home is in the pool. The middle pools have no beast.
- **Checks:** `crates/sim/tests/underfall_beast.rs`. Not verified: the look of it in the water, a person's read of the lunge's
  tell, the pool's effect on the apron being "quiet" ([Underfall fights](underfall.md#why-climb-before-the-fall): "leave the waterfall apron quiet").

